//! The caller's acts: retry, stop, drop, done, finish and message, none
//! ending an agent that is not quiet unless forced
//! (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).

use super::carried_conversations::{by_hand, retry_talk, talk, talking};
use super::decisions::until;
use super::role_waking::{configure, fix_for, planner_id, planner_run, runs, PLANNER};
use super::settling::{deliver_fix, fix_begun};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Act, Answer, Answering, Retry, ANSWER_BOUND, KEEP_OPEN};
use flume_fakes::{FakeClaimStore, Gate, Plan, FAKE_MACHINE};
use flume_seams::*;
use std::sync::{Arc, Mutex};

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "retry: A retry with words answers a hibernated agent: code of a kind that hibernates it ended short and hibernated at the end of its keep-open time, and its caller's retry with \"notes.md\" resumes its session, its starts unchanged, its prompt the question then \"notes.md\"",
            cites: &["42", "49", "213"],
            run: a_retry_with_words_answers_a_hibernated_agent,
        },
        Scenario {
            name: "message: A message to a hibernating stage: a message \"go on\" to a place whose talk hibernates is taken at once, and talk resumes with \"go on\" as its prompt",
            cites: &["53", "213"],
            run: a_message_to_a_hibernating_stage,
        },
        Scenario {
            name: "retry: A retry of a hibernating conversation: a caller's retry with no words of a place whose talk hibernates starts a fresh talk:2 resuming no conversation, its hibernation over",
            cites: &["49", "212"],
            run: a_retry_of_a_hibernating_conversation,
        },
        Scenario {
            name: "stop: A hibernating conversation stopped: a stop of a place whose talk hibernates is taken and talk reads stopped, and a message after it waits for the next session, nothing typed and nothing started",
            cites: &["51", "53", "212"],
            run: a_hibernating_conversation_stopped,
        },
        Scenario {
            name: "finish: A hibernating conversation finished: a finish of a place whose talk hibernates counts talk delivered, no agent closed through the terminal",
            cites: &["40", "109", "212"],
            run: a_hibernating_conversation_finished,
        },
        Scenario {
            name: "retry: a construct that ended short, its agent let go and ended, retried with words, starts afresh with the question and the answer",
            cites: &["S4", "49", "50", "42"],
            run: s4_retried_with_words,
        },
        Scenario {
            name: "stop: a working agent is stopped only forced, and the stage waits for a retry",
            cites: &["S20", "51", "31", "I2"],
            run: s20_a_working_agent_stopped,
        },
        Scenario {
            name: "retry: refused, forced or not, while the place's agent is live and its stage has begun, naming the agent and the stop that ends it first; once stopped, a retry starts the stage afresh",
            cites: &["49", "50", "51", "31", "35"],
            run: a_retry_of_a_begun_stage,
        },
        Scenario {
            name: "retry: a retry of a stage whose agent is live, kept open and quiet for its answer, ends that agent before its fresh agent opens, so the two never run side by side",
            cites: &["30", "49", "50"],
            run: a_retry_ends_the_live_agent_before_the_next_opens,
        },
        Scenario {
            name: "retry: a retry of a place whose work landed is refused naming it",
            cites: &["S21", "50", "63"],
            run: s21_a_retry_of_a_landed_place,
        },
        Scenario {
            name: "done: a fix cannot be done, and is dropped instead",
            cites: &["S26", "114", "52"],
            run: s26_done_on_a_fix,
        },
        Scenario {
            name: "drop: a fix whose code stopped short and whose branch holds a commit its base lacks is removed when dropped, its branch kept and named",
            cites: &["S9", "52", "64", "66", "67", "16", "I4"],
            run: s9_a_drop_that_keeps_the_branch,
        },
        Scenario {
            name: "message: one that comes while the agent asks waits with nothing typed, and one line tells the agent once it waits",
            cites: &["S6", "53", "54", "55", "I5"],
            run: s6_a_message_into_a_question_then_into_work,
        },
        Scenario {
            name: "message: one to an agent that works on is taken at once and typed never while it works, and one to an agent that ended waits for the next session",
            cites: &["54", "53"],
            run: a_message_past_its_bound,
        },
        Scenario {
            name: "retry: naming the submission submits the head and starts no agent",
            cites: &["S7", "49", "47", "70"],
            run: s7_a_refused_submission_retried,
        },
        Scenario {
            name: "finish: refused unforced while the agent works, then ends it and counts delivered",
            cites: &["109", "S23", "31"],
            run: finish_while_the_agent_works,
        },
        Scenario {
            name: "finish: a conversation whose agent stopped reads lost, and a finish ends it delivered",
            cites: &["45", "109", "40"],
            run: a_lost_conversation_finished,
        },
        Scenario {
            name: "finish: a fix's code that committed and then asked is finished: code reads delivered, its agent is asked nothing and ended, and the fix is submitted",
            cites: &["109", "24", "42", "47"],
            run: a_question_finished,
        },
        Scenario {
            name: "finish: a stage that asked, took an answer and asked again with nothing new is finished on the commit it made before the answer",
            cites: &["109", "25", "42"],
            run: a_question_finished_after_an_answer,
        },
        Scenario {
            name: "finish: the stage after one finished on its question starts, once the agent that asked has ended",
            cites: &["109", "40", "42"],
            run: a_finished_question_goes_on,
        },
        Scenario {
            name: "finish: a stage that asked is refused its finish by name with a task open, with a tracked file changed and with nothing made, and its question stands",
            cites: &["109", "24", "42"],
            run: a_question_with_something_missing,
        },
        Scenario {
            name: "finish: a fix's code that asked with nothing made, its caller saying that it owes nothing, ends finished and never delivered, its end naming who said so, and the place is over with nothing submitted",
            cites: &["109", "24", "42"],
            run: a_question_that_owes_nothing,
        },
        Scenario {
            name: "finish: a fix whose place stalled on code's first question, code having asked another, ends finished as one that owes nothing, its open wait ended and its place over as done",
            cites: &["109", "42", "130"],
            run: a_question_asked_again_that_owes_nothing,
        },
        Scenario {
            name: "finish: a stage that owes nothing goes on to the next from the head as it stands, after an answer too, and one whose deliverable exists ends delivered all the same",
            cites: &["109", "25", "40"],
            run: a_stage_that_owes_nothing_goes_on,
        },
        Scenario {
            name: "finish: a tracked file changed refuses the finish of a stage that owes nothing, forced or not",
            cites: &["109", "24"],
            run: owing_nothing_with_a_file_changed,
        },
        Scenario {
            name: "finish: an agent left alive by the finish of its stage that owes nothing is not sent back",
            cites: &["109", "31", "40"],
            run: owing_nothing_is_not_sent_back,
        },
        Scenario {
            name: "finish: refused while an answer is being taken, and the answer is recorded; an answer after a finish is refused with nothing typed",
            cites: &["109", "42", "53"],
            run: a_finish_and_an_answer_at_once,
        },
        Scenario {
            name: "finish: refused for a stage that delivers claims, and where versions of the place wait on the person",
            cites: &["109", "212"],
            run: a_question_with_claims,
        },
        Scenario {
            name: "finish: an agent that does not end at the finish of its question starts and submits nothing until a settle ends it",
            cites: &["109", "31", "40"],
            run: a_finished_agent_that_does_not_end,
        },
        Scenario {
            name: "retry: the first stage of a place whose readiness failed runs readiness again",
            cites: &["12", "49"],
            run: a_retry_after_readiness_failed,
        },
        Scenario {
            name: "stop: an end the agent did not take is reported a failure, never done",
            cites: &["31", "97", "98"],
            run: an_end_not_taken,
        },
        Scenario {
            name: "stop: with no watch kept, a stop ends its agent while another place's settle hangs at its submit, and opens no agent of a place that waits for room",
            cites: &["31", "51"],
            run: a_stop_while_another_place_settles,
        },
        Scenario {
            name: "stop: a stop ends its agent while a settle of its own place launches a role's run that hangs, and that settle starts nothing again",
            cites: &["31", "51"],
            run: a_stop_while_a_settle_opens_another_place,
        },
        Scenario {
            name: "held state: a stop and a retry at once leave one agent",
            cites: &["75", "30", "I2"],
            run: a_stop_and_a_retry_at_once,
        },
        Scenario {
            name: "held state: a drop repeated while the drop's end stands pending for its recipient is refused naming it and flume confirm, and ends and removes nothing more",
            cites: &["74", "52"],
            run: a_drop_repeated,
        },
        Scenario {
            name: "start: a settle and a retry starting one stage at once open one agent",
            cites: &["30", "75", "I2"],
            run: two_starts_at_once,
        },
        Scenario {
            name: "start: each start's identity names its start and is shared by none",
            cites: &["33", "48"],
            run: identities_never_shared,
        },
        Scenario {
            name: "retry: a lost talk's retry, unforced, while the agent the terminal brought back bare works in its pane and its session runs, is taken, says talk waits for its conversation to end naming the process, and closes and sends nothing",
            cites: &["49", "50", "77", "207"],
            run: a_bare_agent_at_work_in_a_lost_talks_pane,
        },
        Scenario {
            name: "retry: a lost talk's retry, forced, while its session runs in a pane of the caller's own, is taken and talk waits, flume closing nothing",
            cites: &["49", "207"],
            run: a_session_run_in_a_pane_flume_did_not_make,
        },
        Scenario {
            name: "answer: construct ended short needing an answer naming east/ops, its agent kept open for no time, and the run of east/ops retries construct naming the key stage/construct/1/ended-short with its words: a fresh agent starts with the question then the words, and status gives the end answered by east/ops, with when",
            cites: &["42", "49", "50", "56"],
            run: one_answer_taken_by_a_fresh_agent,
        },
        Scenario {
            name: "answer: the same stop-short's agent kept open, the run of east/ops retries construct naming its key within its time: the answer reaches that agent's session, no agent is ended or started, construct carries on under its first start, and status gives the end answered by east/ops, with when",
            cites: &["42", "49", "53", "198", "S93"],
            run: one_answer_taken_by_the_agent_kept_open,
        },
        Scenario {
            name: "answer: a retry from the pane ops naming the same key a minute later is refused naming east/ops, its words and when, and no agent is ended or started",
            cites: &["42", "49", "S93"],
            run: a_second_answer_to_the_same_question,
        },
        Scenario {
            name: "answer: a message from the pane ops naming the same key while the agent is still kept open is refused naming east/ops, its words and when, and nothing is typed",
            cites: &["42", "53", "54"],
            run: a_message_naming_an_answered_key,
        },
        Scenario {
            name: "answer: a second retry naming the same key, checked while the first answer is being handed to the agent kept open, is refused naming the answer being taken by east/ops, nothing of it typed, and the first is recorded with no claim left",
            cites: &["42", "53", "75"],
            run: two_answers_to_one_key_at_once,
        },
        Scenario {
            name: "answer: an answer the agent kept open does not take, as it does not wait for input within the hand's bound, is refused with nothing typed and lets its claim go, so a later answer naming the key is taken",
            cites: &["42", "53", "75"],
            run: an_answer_not_taken_lets_its_claim_go,
        },
        Scenario {
            name: "answer: an answer handed to the agent kept open is taken in one write naming this host, its command and its words before any word is typed; while the take holds, status gives it, who gives it, since when and when it lapses, the place waiting on no move of its caller's and not stalled",
            cites: &["42", "53", "56", "75", "130"],
            run: a_take_names_its_command_and_words,
        },
        Scenario {
            name: "answer: a take whose command ended after the agent kept open received its words is recorded at the next settle as the stop-short's answer, given by east/ops at the take's time, and status reads construct running under its first start, nothing more typed",
            cites: &["42", "53", "56", "75"],
            run: a_take_whose_command_ended_after_typing,
        },
        Scenario {
            name: "answer: a commit made once the agent took its answer counts though its take's command ended",
            cites: &["25", "42", "198"],
            run: a_commit_once_the_agent_took_its_answer,
        },
        Scenario {
            name: "answer: a take whose command ended before any word was typed is let go by the next answer naming the key, which is typed once and recorded",
            cites: &["42", "53", "75"],
            run: a_take_whose_command_ended_before_typing,
        },
        Scenario {
            name: "answer: a take whose command lives holds past the stall's bound: status gives it with no wait on the caller and no stall, no stall is delivered, the line reads answer being taken, and a second answer is refused naming who took it, since when and when it lapses",
            cites: &["42", "56", "75", "130"],
            run: a_holding_take_stalls_nothing,
        },
        Scenario {
            name: "answer: a take on another host holds though no command of its name lives here, until it lapses; the settle that reads it lapsed lets it go, and the place stalls at once",
            cites: &["42", "75", "130"],
            run: a_take_on_another_host_holds_until_it_lapses,
        },
        Scenario {
            name: "answer: construct, retried with an answer, delivers and code starts; a late retry naming construct's first stop-short's key is refused naming the move the place waits on now, none, and code goes on",
            cites: &["42", "49", "50"],
            run: an_answer_after_the_place_moved_on,
        },
        Scenario {
            name: "answer: construct's agent kept open takes an answer in its session and stops short again: the second stop-short's key is stage/construct/1/ended-short/1, a retry naming it is taken, and one naming stage/construct/1/ended-short is refused as answered",
            cites: &["42", "43", "49", "198"],
            run: a_second_stop_short_of_one_start,
        },
        Scenario {
            name: "answer: a caller's retry of a stage that ended short, with words and no key, is taken as before, and the end records the answer with no key named",
            cites: &["42", "49"],
            run: an_answer_with_no_key,
        },
        Scenario {
            name: "S93: a change launched in east from no session, its recipient east/operator, asks ops; the run of east/ops is woken, collects the question with its key and answers by the key before the place stalls, construct carrying on in its session; a second answer by the key is refused naming ops's and when, and east/operator is woken for none of it",
            cites: &["S93", "7", "28", "41", "42", "43", "49", "130", "132", "193", "198"],
            run: s93_a_question_for_ops_answered_once,
        },
    ]
}

fn taken(answer: &Answer) -> Outcome {
    match answer.refusal() {
        Some(reason) => Err(format!("the act was refused: {reason}")),
        None => Ok(()),
    }
}

fn s4_retried_with_words(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("change", "plan");
    launched(&world.engine.launch(&launch("change", "plan", Some("x"))))?;
    world.settle(&id);
    let first = World::identity("change", "plan", "construct", 1);
    let secret = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?
        .secret;
    taken(&world.engine.needs(
        &first.to_string(),
        &secret.0,
        "which design?",
        StopKind::NeedsAnswer,
    ))?;
    // Its agent kept open for the answer is let go by its time and ended
    // first, so the retry starts a fresh agent
    // (an-agent-that-needs-an-answer-is-kept-open-for-a-time).
    world.host.advance(KEEP_OPEN);
    world.settle(&id);
    let words = "The design agent says: the queue.";
    taken(&world.engine.retry(
        &id,
        Retry::Stage("construct".into()),
        Some(words.into()),
        false,
    ))?;
    ensure_eq!(
        world.terminal.log.of("close"),
        vec![format!("close {first}")],
        "the agent ended first"
    );
    let second = World::identity("change", "plan", "construct", 2);
    let prompt = world.prompt(&id, &second).ok_or("no fresh agent")?;
    let asked = format!("The question: which design?\n\nThe answer: {words}");
    ensure!(
        prompt.contains(&asked),
        "the question then the answer are not in {prompt}"
    );
    Ok(())
}

fn s20_a_working_agent_stopped(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    let work = World::identity("build", "one", "work", 1);
    world.terminal.set_state(&work, AgentState::Working);
    refused(&world.engine.stop(&id, false))?;
    ensure_eq!(world.terminal.log.count("close"), 0, "closes");
    taken(&world.engine.stop(&id, true))?;
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Stopped),
        "the stage"
    );
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Stopped),
        "the stage after a settle"
    );
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    taken(&world.engine.retry(&id, Retry::Current, None, false))?;
    ensure_eq!(world.terminal.log.count("open"), 2, "agents opened");
    Ok(())
}

fn a_retry_of_a_begun_stage(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    let work = World::identity("build", "one", "work", 1);
    for (state, force) in [(AgentState::Waiting, false), (AgentState::Working, true)] {
        world.terminal.set_state(&work, state);
        let reason = refused(&world.engine.retry(&id, Retry::Current, None, force))?;
        ensure!(
            reason.contains(&work.to_string()) && reason.contains(&format!("flume stop {id}")),
            "the refusal names not the agent and its stop: {reason}"
        );
    }
    ensure_eq!(world.terminal.log.count("close"), 0, "agents closed");
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Begun),
        "the stage"
    );
    world.terminal.set_state(&work, AgentState::Waiting);
    taken(&world.engine.stop(&id, false))?;
    taken(&world.engine.retry(&id, Retry::Current, None, false))?;
    ensure_eq!(world.terminal.log.count("open"), 2, "agents opened");
    Ok(())
}

/// caller-acts' "A retry of a stage whose agent is live": the place's one
/// run ends before the retry's fresh run opens
/// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
fn a_retry_ends_the_live_agent_before_the_next_opens(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    let first = World::identity("build", "one", "work", 1);
    let secret = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?
        .secret;
    taken(&world.engine.needs(
        &first.to_string(),
        &secret.0,
        "which parser?",
        StopKind::NeedsAnswer,
    ))?;
    world.terminal.set_state(&first, AgentState::Waiting);
    world.settle(&id);
    ensure!(
        world
            .held(&id)
            .and_then(|held| held.stages[0].start.clone())
            .is_some_and(|start| !start.exited()),
        "the asking agent was not kept open"
    );
    taken(&world.engine.retry(&id, Retry::Current, None, false))?;
    let second = World::identity("build", "one", "work", 2);
    let calls = world.terminal.log.calls();
    let closed = calls
        .iter()
        .position(|call| *call == format!("close {first}"))
        .ok_or("the kept agent was not closed")?;
    let opened = calls
        .iter()
        .position(|call| call.starts_with(&format!("open {second} ")))
        .ok_or("no fresh agent opened")?;
    ensure!(
        closed < opened,
        "the fresh agent opened before the kept one closed: {calls:?}"
    );
    ensure_eq!(world.terminal.log.count("open"), 2, "agents opened");
    Ok(())
}

fn s21_a_retry_of_a_landed_place(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&id);
    world.place.set_holds(
        &id.0,
        Holds {
            untracked: vec!["notes.txt".into()],
            ..Holds::default()
        },
    );
    world.commit("fix/one", &["fix.rs"]);
    world.settle(&id);
    ensure!(
        matches!(
            world.held(&id).map(|held| held.phase),
            Some(Phase::Over {
                over: Over::Landed { .. },
                ..
            })
        ),
        "the place did not land"
    );
    let reason = refused(
        &world
            .engine
            .retry(&id, Retry::Stage("code".into()), None, false),
    )?;
    ensure!(
        reason.contains(&id.0),
        "the refusal names not the place: {reason}"
    );
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    Ok(())
}

fn s26_done_on_a_fix(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&id);
    let reason = refused(&world.engine.done(&id, false))?;
    ensure!(
        reason.contains(&id.0),
        "the refusal names not the place: {reason}"
    );
    taken(&world.engine.drop_place(&id, false))?;
    ensure!(world.held(&id).is_none(), "the dropped place stands");
    Ok(())
}

fn s9_a_drop_that_keeps_the_branch(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let fix = launch("fix", "one", Some("x"));
    launched(&world.engine.launch(&fix))?;
    world.settle(&id);
    let start = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("the code stage has no start")?;
    taken(&world.engine.needs(
        &start.identity.to_string(),
        &start.secret.0,
        "Which parser?",
        StopKind::NeedsAnswer,
    ))?;
    let commit = world.commit("fix/one", &["fix.rs"]);
    let answer = world.engine.drop_place(&id, false);
    let tidy = match &answer {
        Answer::Acted {
            act: Act::Drop,
            tidy: Some(tidy),
            ..
        } => tidy.clone(),
        other => return Err(format!("the drop answered {other:?}")),
    };
    ensure_eq!(
        world.terminal.log.count("close"),
        1,
        "the quiet agent ended"
    );
    ensure_eq!(world.place.log.count("remove"), 1, "removes");
    ensure_eq!(tidy.removed, vec![id.clone()], "the places removed");
    ensure_eq!(tidy.branches_kept.len(), 1, "branches kept");
    ensure_eq!(tidy.branches_kept[0].branch, "fix/one", "the branch named");
    ensure!(
        tidy.branches_kept[0].commits.contains(&commit),
        "the commit is not named"
    );
    ensure!(
        world.git.branch_head(REPOSITORY, "fix/one").is_some(),
        "the branch is gone"
    );
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions");
    Ok(())
}

fn s6_a_message_into_a_question_then_into_work(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    let work = World::identity("build", "one", "work", 1);
    world.agent.set_asking(&work, Reading::Yes);
    let key = world.message(&id, "ops", "use the second")?;
    world.settle(&id);
    ensure_eq!(world.typed(&work).len(), 0, "lines typed into a question");
    world.agent.set_asking(&work, Reading::No);
    world.terminal.set_state(&work, AgentState::Working);
    world.settle(&id);
    ensure_eq!(world.typed(&work).len(), 0, "lines typed into work");
    let before = world.held(&id).ok_or("no place")?.stages;
    world.terminal.set_state(&work, AgentState::Waiting);
    world.settle(&id);
    ensure_eq!(
        world.typed(&work),
        vec![world.notice(&world.address(&id)?, &[&key])?],
        "the lines typed once the agent waits"
    );
    let states = |stages: &[StageHeld]| -> Vec<(StageState, u32)> {
        stages
            .iter()
            .map(|stage| (stage.state, stage.starts))
            .collect()
    };
    ensure_eq!(
        states(&world.held(&id).ok_or("no place")?.stages),
        states(&before),
        "the stages after a message"
    );
    Ok(())
}

fn a_message_past_its_bound(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    let work = World::identity("build", "one", "work", 1);
    world.terminal.set_state(&work, AgentState::Working);
    let at = world.host.now();
    world.message(&id, "ops", "later")?;
    ensure_eq!(world.host.now(), at, "the clock once the message was taken");
    for _ in 0..3 {
        world.host.advance(5 * 60);
        world.settle(&id);
    }
    ensure_eq!(world.typed(&work).len(), 0, "lines typed into work");
    let none = World::new();
    let other = none.begun("build", Some(Deliverable::Commits), "two")?;
    let gone = World::identity("build", "two", "work", 1);
    none.terminal.kill(&gone);
    none.settle(&other);
    none.message(&other, "ops", "anyone?")?;
    none.settle(&other);
    let waits: Vec<Option<flume_core::MessageWaits>> = none
        .status(&other)?
        .messages
        .into_iter()
        .map(|message| message.waits)
        .collect();
    ensure_eq!(
        (waits, none.typed(&gone).len()),
        (vec![Some(flume_core::MessageWaits::NextSession)], 0),
        "what the message to an agent that ended waits on, and the lines typed"
    );
    Ok(())
}

fn s7_a_refused_submission_retried(_: &()) -> Outcome {
    let world = World::new();
    world
        .queue
        .plan_submits(vec![Plan::Refuse("the queue is closed".into())]);
    let fix = launch("fix", "one", Some("x"));
    launched(&world.engine.launch(&fix))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    world.commit("fix/one", &["fix.rs"]);
    world.settle(&id);
    ensure_eq!(world.queue.log.count("submit"), 1, "the refused submission");
    taken(&world.engine.retry(&id, Retry::Submission, None, false))?;
    ensure_eq!(world.queue.log.count("submit"), 2, "submissions");
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    Ok(())
}

fn finish_while_the_agent_works(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("round", None, "one")?;
    let work = World::identity("round", "one", "work", 1);
    world.terminal.set_state(&work, AgentState::Working);
    refused(&world.engine.finish(&id, false))?;
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Begun),
        "the conversation"
    );
    world.terminal.set_state(&work, AgentState::Waiting);
    world.keeps(&id);
    taken(&world.engine.finish(&id, false))?;
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Finished),
        "the conversation"
    );
    ensure!(StageState::Finished.ended(), "a finish is no end");
    ensure_eq!(world.terminal.log.count("close"), 1, "closes");
    Ok(())
}

fn a_lost_conversation_finished(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "round",
            false,
            vec![
                stage("talk", None, "{{brief}}"),
                stage("work", Some(Deliverable::Commits), "{{brief}}"),
            ],
        )],
    );
    launched(
        &world
            .engine
            .launch(&launch("round", "one", Some("talk it over"))),
    )?;
    let id = World::id("round", "one");
    world.settle(&id);
    let talk = World::identity("round", "one", "talk", 1);
    world.terminal.kill(&talk);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::Lost),
        "the conversation"
    );
    ensure_eq!(
        world.terminal.log.count("open"),
        1,
        "agents opened before the finish"
    );
    taken(&world.engine.finish(&id, false))?;
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::Finished),
        "the conversation"
    );
    ensure_eq!(world.terminal.log.count("close"), 0, "closes");
    ensure_eq!(
        world.terminal.log.count("open"),
        2,
        "agents opened after the finish"
    );
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Begun),
        "the stage after the conversation"
    );
    Ok(())
}

fn a_retry_after_readiness_failed(_: &()) -> Outcome {
    let world = World::new();
    world
        .place
        .set_readiness(REPOSITORY, &[("toolchain", false, "offline")]);
    launched(&world.engine.launch(&launch("change", "plan", Some("x"))))?;
    let id = World::id("change", "plan");
    taken(
        &world
            .engine
            .retry(&id, Retry::Stage("construct".into()), None, false),
    )?;
    ensure_eq!(world.place.log.count("ready"), 2, "readiness runs");
    ensure_eq!(
        world.stage_state(&id, "construct"),
        Some(StageState::WaitingOnReadiness),
        "construct"
    );
    world
        .place
        .set_readiness(REPOSITORY, &[("toolchain", true, "installed")]);
    taken(
        &world
            .engine
            .retry(&id, Retry::Stage("construct".into()), None, false),
    )?;
    ensure_eq!(world.place.log.count("ready"), 3, "readiness runs");
    ensure!(
        world
            .stage_state(&id, "construct")
            .is_some_and(StageState::running),
        "construct did not start"
    );
    taken(&world.engine.stop(&id, false))?;
    taken(
        &world
            .engine
            .retry(&id, Retry::Stage("construct".into()), None, false),
    )?;
    ensure_eq!(
        world.place.log.count("ready"),
        3,
        "readiness runs on a later retry"
    );
    Ok(())
}

fn an_end_not_taken(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    let work = World::identity("build", "one", "work", 1);
    world.terminal.refuse_close(&work);
    let reason = refused(&world.engine.stop(&id, true))?;
    ensure!(
        reason.contains("did not end"),
        "the refusal names no failure: {reason}"
    );
    ensure!(
        reason.contains(&format!("flume stop {id}")),
        "the refusal names not what to do: {reason}"
    );
    let status = world.status(&id)?;
    ensure!(!status.failures.is_empty(), "status reports no failure");
    ensure!(status.agent.is_some(), "the agent reads ended");
    Ok(())
}

/// Asks a stop of `id` once a call of `settles`, which runs beside it, waits
/// at `gate`, and opens the gate once the stop answered or did not. The fake
/// clock stands still. It gives the stop's answer, or that it waited too.
fn stopped_beside(
    world: &World,
    id: &PlaceId,
    gate: &Gate,
    settles: impl FnOnce() + Send,
) -> Outcome {
    std::thread::scope(|scope| {
        let settling = scope.spawn(settles);
        let hangs = until("the other place hangs", || gate.waiting() == 1);
        let stop = scope.spawn(|| world.engine().stop(id, true));
        let answered = hangs.and_then(|()| {
            until("the stop answers while the other place hangs", || {
                stop.is_finished()
            })
        });
        let still = gate.waiting();
        gate.open();
        let answer = stop.join().map_err(|_| "the stop panicked")?;
        settling.join().map_err(|_| "the settle panicked")?;
        answered?;
        ensure_eq!(still, 1, "the calls that hang once the stop answered");
        taken(&answer)
    })
}

fn a_stop_while_another_place_settles(_: &()) -> Outcome {
    let world = World::new();
    let one = fix_begun(&world, "one")?;
    let two = fix_begun(&world, "two")?;
    ensure!(world.engine.attended(), "a caller keeps watch");
    world.queue.plan_submits(vec![Plan::Hold]);
    deliver_fix(&world, &two);
    let gate = world.queue.hold_submits();
    stopped_beside(&world, &one, &gate, || {
        world.engine().settle(Some(&two));
    })?;
    ensure_eq!(
        world.stage_state(&one, "code"),
        Some(StageState::Stopped),
        "the stopped stage"
    );
    ensure_eq!(
        world
            .terminal
            .state(&World::identity("fix", "one", "code", 1)),
        AgentState::Stopped,
        "the stopped agent"
    );
    // A stop starts nothing that waits for room, and the next settle does.
    let world = World::new();
    world.host.set_bound(Some(1));
    let one = fix_begun(&world, "one")?;
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    world.host.set_bound(Some(2));
    let opened = world.terminal.log.count("open");
    taken(&world.engine().stop(&one, true))?;
    ensure_eq!(
        world.terminal.log.count("open"),
        opened,
        "the agents opened once the stop answered"
    );
    world.engine().settle(None);
    ensure_eq!(
        world.terminal.log.count("open"),
        opened + 1,
        "the agents opened once a settle ran"
    );
    Ok(())
}

fn a_stop_while_a_settle_opens_another_place(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    configure(
        &world,
        "Read what is pending for you.",
        planner_run(None, None),
    );
    let id = fix_for(&world, "one", &[PLANNER])?;
    let start = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?;
    let gate = world.place.hold_makes();
    stopped_beside(&world, &id, &gate, || {
        world.engine().needs(
            &start.identity.to_string(),
            &start.secret.0,
            "Which design?",
            StopKind::NeedsAnswer,
        );
        world.settle(&id);
    })?;
    ensure_eq!(
        world.terminal.state(&start.identity),
        AgentState::Stopped,
        "the stopped agent"
    );
    ensure_eq!(runs(&world), vec![planner_id()], "the run woken once");
    // Neither the settle that ran beside the stop nor a later one moves the
    // stage on or starts it again, and its question stands.
    world.settle(&id);
    let held = world.held(&id).ok_or("no place")?;
    ensure_eq!(held.stages[0].starts, 1, "the starts of the stage");
    ensure_eq!(
        held.stages[0].state,
        StageState::EndedShort,
        "the stage after the stop"
    );
    Ok(())
}

fn a_stop_and_a_retry_at_once(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    let other = world.engine();
    let retried = id.clone();
    world.store.before_next_write(move || {
        let _ = other.retry(&retried, Retry::Current, None, false);
    });
    let _ = world.engine.stop(&id, false);
    let held = world.held(&id).ok_or("no place")?;
    let live: Vec<&StartHeld> = held
        .stages
        .iter()
        .filter_map(|stage| stage.start.as_ref())
        .filter(|start| !start.exited())
        .collect();
    ensure!(live.len() <= 1, "two agents are held live");
    let running = [1, 2]
        .iter()
        .filter(|start| {
            world
                .terminal
                .state(&World::identity("build", "one", "work", **start))
                != AgentState::Stopped
        })
        .count();
    ensure!(running <= 1, "two agents run");
    let alone = matches!(held.stages[0].state, StageState::Stopped) && live.is_empty()
        || held.stages[0].starts == 2 && live.len() == 1;
    ensure!(
        alone,
        "the place is left as neither act alone leaves it: {:?}",
        held.stages[0]
    );
    Ok(())
}

fn a_drop_repeated(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    let first = world.engine.drop_place(&id, false);
    let (closes, removes) = (
        world.terminal.log.count("close"),
        world.place.log.count("remove"),
    );
    ensure_eq!(
        (closes, removes),
        (1, 1),
        "the first drop's closes and removes"
    );
    let second = world.engine.drop_place(&id, false);
    ensure!(
        matches!(&first, Answer::Acted { act: Act::Drop, place, .. } if place == &id),
        "the first drop answered {first:?}"
    );
    // The document kept for the drop's end stands pending for the caller,
    // so the repeat is refused naming it, as any drop of it is
    // (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    ensure!(
        second
            .refusal()
            .is_some_and(|reason| reason.contains(CALLER) && reason.contains("flume confirm")),
        "the repeat answered {second:?}"
    );
    ensure_eq!(
        (
            world.terminal.log.count("close"),
            world.place.log.count("remove")
        ),
        (closes, removes),
        "the repeat's closes and removes"
    );
    Ok(())
}

fn two_starts_at_once(_: &()) -> Outcome {
    let world = World::new();
    world.engine.settle_every(30);
    let id = World::id("change", "plan");
    launched(&world.engine.launch(&launch("change", "plan", Some("x"))))?;
    world.settle(&id);
    let mut held = world.held(&id).ok_or("no place")?;
    // construct delivered at its head, its agent gone, and code not begun.
    let now = world.host.now();
    let construct = &mut held.stages[0];
    let start = construct.start.as_mut().ok_or("construct has no start")?;
    start.observed = Some(Observed {
        observation: Observation::Exited { exit: Exit::Ended },
        at: now,
    });
    let end = StageEnd {
        head: Some(start.last_head.clone()),
        ..StageEnd::default()
    };
    let of = EndOf::Stage {
        stage: construct.name.clone(),
        start: start.n,
        state: StageState::Delivered,
        quiet_from: None,
        answered: 0,
        end: Box::new(end.clone()),
    };
    construct.state = StageState::Delivered;
    construct.since = Some(now);
    construct.counts = None;
    construct.end = Some(end);
    held.ends.push(end_read(of, now));
    world
        .terminal
        .kill(&World::identity("change", "plan", "construct", 1));
    world.seed(&id, held);
    let other = world.engine();
    let retried = id.clone();
    let host = world.host.clone();
    let retry = Arc::new(Mutex::new(None));
    let handle = retry.clone();
    // The retry, mid-settle, either reaches the room or, settling its
    // place first under the watch, waits for the settle that runs, and
    // for that settle alone (flume-host-decides-each-places-events-in-turn).
    world.store.before_next_write(move || {
        let rooms = host.log.count("room");
        let thread = std::thread::spawn(move || {
            let _ = other.retry(&retried, Retry::Stage("code".into()), None, false);
        });
        while host.log.count("room") == rooms && host.settles_waiting() == 0 {
            std::thread::yield_now();
        }
        *handle
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(thread);
    });
    world.settle(&id);
    let thread = retry
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take();
    if let Some(thread) = thread {
        thread.join().map_err(|_| "the retry panicked")?;
    }
    let code = World::identity("change", "plan", "code", 1);
    ensure_eq!(
        world
            .terminal
            .log
            .of("open")
            .iter()
            .filter(|open| open.contains(":code:"))
            .count(),
        1,
        "code agents opened"
    );
    ensure!(
        world.terminal.state(&code) != AgentState::Stopped,
        "no code agent runs"
    );
    Ok(())
}

fn identities_never_shared(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    for start in 1..=2 {
        world
            .terminal
            .kill(&World::identity("build", "one", "work", start));
        world.settle(&id);
        taken(&world.engine.retry(&id, Retry::Current, None, false))?;
    }
    let opened: Vec<String> = world.terminal.log.of("open");
    ensure_eq!(opened.len(), 3, "starts");
    for (start, open) in opened.iter().enumerate() {
        let identity = World::identity("build", "one", "work", start as u32 + 1);
        ensure!(
            open.contains(&format!("{identity} ")),
            "the start {} opened as {open}",
            start + 1
        );
    }
    let held = world.held(&id).ok_or("no place")?;
    ensure_eq!(held.stages[0].starts, 3, "the stage's starts");
    Ok(())
}

fn a_bare_agent_at_work_in_a_lost_talks_pane(_: &()) -> Outcome {
    let world = World::new();
    let id = talking(&world)?;
    world.restart();
    world.terminal.forget_all();
    world.agent.bring_back_bare(&talk(1));
    world.terminal.set_state(&talk(1), AgentState::Working);
    world.engine().settle(None);
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::Lost),
        "talk with its agent brought back bare"
    );
    world.agent.live_runs("s-1", &[by_hand()]);
    let sent = world.terminal.log.count("send");
    let status = retry_talk(&world, &id, None, false)?;
    let waiting = status
        .waits_on_session
        .ok_or("the retry's answer says talk waits on nothing")?;
    ensure_eq!(
        (waiting.stage.as_str(), waiting.processes),
        ("talk", vec![by_hand()]),
        "what the retry's answer says talk waits on"
    );
    ensure_eq!(
        (
            world.terminal.log.count("close"),
            world.terminal.log.count("send"),
            world.stage_state(&id, "talk")
        ),
        (0, sent, Some(StageState::WaitingForRoom)),
        "the agents closed, the sendings and talk after the retry"
    );
    Ok(())
}

fn a_session_run_in_a_pane_flume_did_not_make(_: &()) -> Outcome {
    let world = World::new();
    let id = talking(&world)?;
    world.terminal.kill(&talk(1));
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::Lost),
        "talk once its agent was killed"
    );
    let place = world.held(&id).ok_or("no held state")?.place.place_ref();
    world.terminal.person_pane(&place, "w1:p9");
    world.agent.live_runs("s-1", &[by_hand()]);
    retry_talk(&world, &id, None, true)?;
    world.settle(&id);
    ensure_eq!(
        (
            world.terminal.log.count("close"),
            world.stage_state(&id, "talk")
        ),
        (0, Some(StageState::WaitingForRoom)),
        "the agents closed and talk after a forced retry"
    );
    Ok(())
}

/// The question construct asks `east/ops` in the answer scenarios.
pub const ASKED: &str = "Which queue's settings are live in east?";

/// The answer `east/ops` gives it.
pub const READ: &str = "east runs the queue at 2.4, as deployed.";

/// The key of construct's first start ended short after `answered`
/// answers in its session.
pub fn construct_key(answered: u32) -> EndKey {
    EndKey::Stage {
        stage: "construct".into(),
        start: 1,
        state: StageState::EndedShort,
        answered,
    }
}

/// construct's start `start` of the change `plan`.
fn construct(start: u32) -> Identity {
    World::identity("change", "plan", "construct", start)
}

/// An answer naming `key`, given by `by`.
fn answering(key: Option<EndKey>, by: &str) -> Answering {
    Answering {
        key,
        by: Some(by.into()),
        made: None,
        answers: None,
        asks_back: false,
        question: None,
    }
}

/// The question then the answer, as a retry's prompt and an answer handed
/// to a session give them.
fn asked(answer: &str) -> String {
    format!("The question: {ASKED}\n\nThe answer: {answer}")
}

/// The change `plan` in `east` whose construct stopped short needing an
/// answer, naming `ops`, and was settled, its agent kept open for the
/// launch's `keep_open` where one is given; the place and when it stopped
/// short.
pub fn asks_ops(world: &World, keep_open: Option<&str>) -> Result<(PlaceId, Seconds), String> {
    let (id, identity, secret) = super::stage_runs::construct_in_east_kept(world, keep_open)?;
    let at = world.host.now();
    taken(&world.engine.needs_to(
        &identity,
        &secret,
        ASKED,
        StopKind::NeedsAnswer,
        Some("ops"),
    ))?;
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "construct"),
        Some(StageState::EndedShort),
        "construct once it stopped short"
    );
    Ok((id, at))
}

/// The answer the end keyed `key` holds, as status gives it, with the key
/// status gives that end.
fn answer_on(world: &World, id: &PlaceId, key: &EndKey) -> Result<Option<AnswerHeld>, String> {
    let status = world.status(id)?;
    let end = status
        .ends
        .iter()
        .find(|end| end.key == *key)
        .ok_or_else(|| format!("status gives no end keyed {key}"))?;
    Ok(end.end.answer.clone())
}

/// The agents of the change `plan` opened and closed, as the terminal's
/// log gives them.
fn plans_agents(world: &World) -> Vec<String> {
    world
        .terminal
        .log
        .calls()
        .into_iter()
        .filter(|call| {
            (call.starts_with("open") || call.starts_with("close")) && call.contains("change--plan")
        })
        .collect()
}

/// The answer `east/ops` gave by `act` at `at`, naming the key `key`,
/// handed to a session at `at` where `session`, as held state records it.
fn by_ops(act: Act, at: Seconds, key: Option<EndKey>, session: bool) -> AnswerHeld {
    AnswerHeld {
        words: READ.into(),
        act,
        at,
        session: session.then_some(Handed {
            sent_at: at,
            received_at: at,
        }),
        by: Some("east/ops".into()),
        key,
        answers: None,
        typed: None,
    }
}

/// The run of `east/ops` answered construct's stop-short by a retry naming
/// its key at `at`, construct's agent kept open taking it in its session:
/// the place, and when.
pub fn answered_by_ops(world: &World) -> Result<(PlaceId, Seconds), String> {
    let (id, _) = asks_ops(world, None)?;
    world.host.advance(10 * 60);
    let at = world.host.now();
    taken(&world.engine.retry_answering(
        &id,
        Retry::Stage("construct".into()),
        Some(READ.into()),
        false,
        &answering(Some(construct_key(0)), "east/ops"),
    ))?;
    Ok((id, at))
}

/// A refusal of a second answer to construct's first stop-short: it names
/// `east/ops`, its words and when it was taken.
fn names_ops_answer(reason: &str, at: Seconds) -> Outcome {
    ensure!(
        reason.contains("east/ops") && reason.contains(READ) && reason.contains(&at.to_string()),
        "the refusal names not east/ops, its words and when: {reason}"
    );
    Ok(())
}

fn one_answer_taken_by_a_fresh_agent(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asks_ops(&world, Some("0"))?;
    let at = world.host.now();
    taken(&world.engine.retry_answering(
        &id,
        Retry::Stage("construct".into()),
        Some(READ.into()),
        false,
        &answering(Some(construct_key(0)), "east/ops"),
    ))?;
    let prompt = world
        .prompt(&id, &construct(2))
        .ok_or("no fresh agent of construct")?;
    ensure!(
        prompt.contains(&asked(READ)),
        "the question then the answer are not in {prompt}"
    );
    ensure_eq!(
        answer_on(&world, &id, &construct_key(0))?,
        Some(by_ops(Act::Retry, at, Some(construct_key(0)), false)),
        "the answer the stop-short's end holds"
    );
    Ok(())
}

fn one_answer_taken_by_the_agent_kept_open(_: &()) -> Outcome {
    let world = World::new();
    let (id, at) = answered_by_ops(&world)?;
    ensure_eq!(
        world.terminal.sent_to(&construct(1)).last().cloned(),
        Some(asked(READ)),
        "the last words construct's agent was sent"
    );
    ensure_eq!(
        plans_agents(&world),
        vec![format!("open {} {id}", construct(1))],
        "the place's agents opened and closed"
    );
    let held = world.held(&id).ok_or("no held state")?;
    let stage = &held.stages[0];
    ensure_eq!(
        (stage.state, stage.start.as_ref().map(|start| start.n)),
        (StageState::Begun, Some(1)),
        "construct and its start"
    );
    ensure_eq!(
        answer_on(&world, &id, &construct_key(0))?,
        Some(by_ops(Act::Retry, at, Some(construct_key(0)), true)),
        "the answer the stop-short's end holds"
    );
    Ok(())
}

fn a_second_answer_to_the_same_question(_: &()) -> Outcome {
    let world = World::new();
    let (id, at) = answered_by_ops(&world)?;
    world.host.advance(60);
    let sent = world.terminal.sent_to(&construct(1)).len();
    let reason = refused(&world.engine.retry_answering(
        &id,
        Retry::Stage("construct".into()),
        Some("2.3".into()),
        false,
        &answering(Some(construct_key(0)), "ops"),
    ))?;
    names_ops_answer(&reason, at)?;
    ensure_eq!(
        (
            plans_agents(&world).len(),
            world.terminal.sent_to(&construct(1)).len()
        ),
        (1, sent),
        "the place's agents opened and closed, and the words sent to construct's agent"
    );
    ensure_eq!(
        answer_on(&world, &id, &construct_key(0))?,
        Some(by_ops(Act::Retry, at, Some(construct_key(0)), true)),
        "the answer the stop-short's end holds"
    );
    Ok(())
}

fn a_message_naming_an_answered_key(_: &()) -> Outcome {
    let world = World::new();
    let (id, at) = answered_by_ops(&world)?;
    world.host.advance(60);
    let sent = world.terminal.sent_to(&construct(1)).len();
    let reason = refused(&world.engine.message_answering(
        &id,
        "2.3",
        &answering(Some(construct_key(0)), "ops"),
    ))?;
    names_ops_answer(&reason, at)?;
    ensure_eq!(
        world.terminal.sent_to(&construct(1)).len(),
        sent,
        "the words sent to construct's agent"
    );
    Ok(())
}

/// The claim on construct's first stop-short, as its end holds it.
fn claim_on(world: &World, id: &PlaceId) -> Result<Option<AnswerClaim>, String> {
    let held = world.held(id).ok_or("no held state")?;
    Ok(held
        .ends
        .iter()
        .find(|end| end.of.end_key() == construct_key(0))
        .ok_or("no end keyed stage/construct/1/ended-short")?
        .claim
        .clone())
}

/// Two answers to one key at once: `east/ops`'s answer is claimed on the
/// stop-short before it is handed, so `ops`'s, whose key is checked while
/// the agent has not yet waited for the first, finds the claim and is
/// refused with nothing typed. An answer is taken once, and only while
/// the place waits on that stop-short
/// (flume-host-does-a-members-move-once-while-its-question-takes-it).
fn two_answers_to_one_key_at_once(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asks_ops(&world, None)?;
    world.host.advance(10 * 60);
    let at = world.host.now();
    world.terminal.set_state(&construct(1), AgentState::Working);
    let sent = world.terminal.sent_to(&construct(1)).len();
    let second: Arc<Mutex<Option<Answer>>> = Arc::default();
    let (other, place, into, terminal) = (
        world.engine(),
        id.clone(),
        second.clone(),
        world.terminal.clone(),
    );
    world.host.at_next_sleep(move || {
        let answer = other.retry_answering(
            &place,
            Retry::Stage("construct".into()),
            Some("2.3".into()),
            false,
            &answering(Some(construct_key(0)), "ops"),
        );
        *into.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(answer);
        terminal.set_state(&construct(1), AgentState::Waiting);
    });
    taken(&world.engine.retry_answering(
        &id,
        Retry::Stage("construct".into()),
        Some(READ.into()),
        false,
        &answering(Some(construct_key(0)), "east/ops"),
    ))?;
    let second = second
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take()
        .ok_or("the second answer was not given during the first's hand")?;
    let reason = refused(&second)?;
    ensure!(
        reason.contains("is being taken") && reason.contains("east/ops"),
        "the refusal names not the answer being taken by east/ops: {reason}"
    );
    ensure_eq!(
        world.terminal.sent_to(&construct(1))[sent..].to_vec(),
        vec![asked(READ)],
        "the words sent to construct's agent during the two answers"
    );
    let answer = answer_on(&world, &id, &construct_key(0))?.ok_or("no answer recorded")?;
    ensure_eq!(
        (
            answer.words.as_str(),
            answer.by.as_deref(),
            answer.key,
            answer.at,
            answer.session.is_some()
        ),
        (READ, Some("east/ops"), Some(construct_key(0)), at, true),
        "the answer the stop-short's end holds"
    );
    ensure_eq!(claim_on(&world, &id)?, None, "the claim once recorded");
    Ok(())
}

/// An answer not taken: the agent kept open does not wait for input
/// within the hand's bound, so the hand types nothing and the answer is
/// refused. Its claim is let go, and the next answer naming the key is
/// taken.
fn an_answer_not_taken_lets_its_claim_go(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asks_ops(&world, None)?;
    world.host.advance(10 * 60);
    world.terminal.set_state(&construct(1), AgentState::Working);
    let reason = refused(&world.engine.retry_answering(
        &id,
        Retry::Stage("construct".into()),
        Some("2.3".into()),
        false,
        &answering(Some(construct_key(0)), "ops"),
    ))?;
    ensure!(
        reason.contains("nothing was typed"),
        "the refusal says not that nothing was typed: {reason}"
    );
    ensure_eq!(claim_on(&world, &id)?, None, "the claim once refused");
    ensure_eq!(
        answer_on(&world, &id, &construct_key(0))?,
        None,
        "the answer the stop-short's end holds once refused"
    );
    world.terminal.set_state(&construct(1), AgentState::Waiting);
    world.host.advance(60);
    let at = world.host.now();
    taken(&world.engine.retry_answering(
        &id,
        Retry::Stage("construct".into()),
        Some(READ.into()),
        false,
        &answering(Some(construct_key(0)), "east/ops"),
    ))?;
    ensure_eq!(
        answer_on(&world, &id, &construct_key(0))?,
        Some(by_ops(Act::Retry, at, Some(construct_key(0)), true)),
        "the answer the stop-short's end holds"
    );
    Ok(())
}

/// The take `east/ops`'s retry with [`READ`] leaves on construct's first
/// stop-short, handed to its agent kept open, taken at `at` on `host` by
/// the command `process`, its words last sent at `sent`. Its ask is at the
/// head that change/plan has now.
fn take_by_ops(
    world: &World,
    at: Seconds,
    host: &str,
    process: &str,
    sent: Option<Seconds>,
) -> Result<AnswerClaim, String> {
    let head = world
        .git
        .branch_head(REPOSITORY, "change/plan")
        .ok_or("change/plan stands not")?;
    Ok(AnswerClaim {
        amendments: vec![],
        by: Some("east/ops".into()),
        key: Some(construct_key(0)),
        at,
        until: at + ANSWER_BOUND + 5 * 60,
        host: Some(host.into()),
        process: Some(process.into()),
        words: Some(READ.into()),
        act: Some(Act::Retry),
        handed: true,
        sent,
        ask: Some(Ask {
            at,
            head,
            made_from: 0,
            boom: None,
        }),
        answers: None,
    })
}

/// A command of flume's that no longer lives on the fake host.
const ENDED: &str = "command-0";

/// Leaves `take` on construct's first stop-short, as a command that took
/// it and ended before it recorded the answer or let it go leaves it.
fn leave_take(world: &World, id: &PlaceId, take: AnswerClaim) -> Outcome {
    let mut held = world.held(id).ok_or("no held state")?;
    held.ends
        .iter_mut()
        .find(|end| end.of.end_key() == construct_key(0))
        .ok_or("no end keyed stage/construct/1/ended-short")?
        .claim = Some(take);
    world.store.put(id, held);
    Ok(())
}

/// The take east/ops's answer makes is written before a word is typed:
/// while its hand waits for the agent kept open to wait, the end holds it
/// naming the fake host, this command, its words, its act and the ask it
/// makes, nothing sent; status gives it, and the place neither waits on its caller nor
/// stalls. Once the agent waits, the answer is typed and recorded, and
/// the take goes.
fn a_take_names_its_command_and_words(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asks_ops(&world, None)?;
    world.host.advance(10 * 60);
    let at = world.host.now();
    world.terminal.set_state(&construct(1), AgentState::Working);
    let seen: Arc<Mutex<Option<flume_core::PlaceStatus>>> = Arc::default();
    let (other, place, into, terminal) = (
        world.engine(),
        id.clone(),
        seen.clone(),
        world.terminal.clone(),
    );
    world.host.at_next_sleep(move || {
        if let Answer::Status { mut places, .. } = other.status(Some(&place)) {
            *into.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = places.pop();
        }
        terminal.set_state(&construct(1), AgentState::Waiting);
    });
    taken(&world.engine.retry_answering(
        &id,
        Retry::Stage("construct".into()),
        Some(READ.into()),
        false,
        &answering(Some(construct_key(0)), "east/ops"),
    ))?;
    let during = seen
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take()
        .ok_or("no status was read during the hand")?;
    let take = take_by_ops(&world, at, FAKE_MACHINE, &world.host.command(), None)?;
    ensure_eq!(
        during
            .answer_take
            .as_ref()
            .map(|taken| (&taken.stop_short, &taken.take)),
        Some((&construct_key(0), &take)),
        "the take status gives while the hand waits"
    );
    ensure_eq!(
        (
            during.waiting_on.is_some(),
            during.stalled,
            during.line.state.as_str()
        ),
        (false, false, "answer being taken"),
        "the place's wait on its caller, its stall and its state while the take holds"
    );
    ensure_eq!(
        world.terminal.sent_to(&construct(1)).last().cloned(),
        Some(asked(READ)),
        "the last words construct's agent was sent"
    );
    ensure_eq!(claim_on(&world, &id)?, None, "the take once recorded");
    let status = world.status(&id)?;
    ensure_eq!(
        status.answer_take,
        None,
        "the take status gives once recorded"
    );
    Ok(())
}

/// A take whose command ended once its words reached the agent kept open,
/// which works on them: the next settle records them as the stop-short's
/// answer, east/ops's at the take's time, and construct runs on under its
/// first start, nothing typed again.
fn a_take_whose_command_ended_after_typing(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asks_ops(&world, None)?;
    world.host.advance(10 * 60);
    let at = world.host.now();
    let take = take_by_ops(&world, at, FAKE_MACHINE, ENDED, Some(at))?;
    leave_take(&world, &id, take)?;
    flume_seams::Terminal::send(world.terminal.as_ref(), &construct(1), &asked(READ));
    world.terminal.set_state(&construct(1), AgentState::Working);
    let sent = world.terminal.sent_to(&construct(1)).len();
    world.host.advance(30);
    world.settle(&id);
    let answer = answer_on(&world, &id, &construct_key(0))?.ok_or("no answer recorded")?;
    ensure_eq!(
        (
            answer.words.as_str(),
            answer.act,
            answer.at,
            answer.by.as_deref(),
            answer.key.as_ref(),
            answer.session.map(|handed| handed.sent_at)
        ),
        (
            READ,
            Act::Retry,
            at,
            Some("east/ops"),
            Some(&construct_key(0)),
            Some(at)
        ),
        "the answer the stop-short's end holds"
    );
    ensure_eq!(claim_on(&world, &id)?, None, "the take once settled");
    let status = world.status(&id)?;
    let stage = status
        .stages
        .iter()
        .find(|stage| stage.name == "construct")
        .ok_or("status gives no construct")?;
    ensure_eq!(
        (
            stage.state,
            status.agent.as_ref().map(|agent| agent.identity.clone()),
            status.waiting_on.is_some(),
            status.stalled
        ),
        (
            StageState::Begun,
            Some(construct(1).to_string()),
            false,
            false
        ),
        "construct, its agent, and the place's wait on its caller once the take is settled"
    );
    ensure_eq!(
        world.terminal.sent_to(&construct(1)).len(),
        sent,
        "the words sent to construct's agent"
    );
    Ok(())
}

/// A take whose command ended once its words reached the agent kept open,
/// the agent committing its change, planning complete, before the next
/// settle: that settle records the answer, the start's last ask the take's,
/// at the head before the commit, and construct delivers at the commit
/// once its agent is quiet.
fn a_commit_once_the_agent_took_its_answer(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asks_ops(&world, None)?;
    world.host.advance(10 * 60);
    let at = world.host.now();
    let take = take_by_ops(&world, at, FAKE_MACHINE, ENDED, Some(at))?;
    let ask = take.ask.clone().ok_or("the take makes no ask")?;
    leave_take(&world, &id, take)?;
    flume_seams::Terminal::send(world.terminal.as_ref(), &construct(1), &asked(READ));
    world.terminal.set_state(&construct(1), AgentState::Working);
    world.host.advance(30);
    super::settling::write_change(&world, "plan");
    let head = world
        .git
        .branch_head(REPOSITORY, "change/plan")
        .ok_or("change/plan stands not")?;
    world.settle(&id);
    ensure!(
        answer_on(&world, &id, &construct_key(0))?.is_some(),
        "no answer recorded"
    );
    let start = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("construct holds no start")?;
    ensure_eq!(
        (start.n, start.last_ask().head),
        (1, ask.head),
        "construct's start and the head its last ask holds"
    );
    world.terminal.set_state(&construct(1), AgentState::Waiting);
    world.settle(&id);
    let held = world.held(&id).ok_or("no held state")?;
    ensure_eq!(
        (
            held.stages[0].state,
            held.stages[0].end.as_ref().and_then(|end| end.head.clone())
        ),
        (StageState::Delivered, Some(head)),
        "construct once its agent is quiet, and the head it delivered at"
    );
    Ok(())
}

/// A take whose command ended before it typed a word: the agent kept open
/// still waits, and the next answer naming the key lets the take go, takes
/// the stop-short, types its words once and records them as ops's.
fn a_take_whose_command_ended_before_typing(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asks_ops(&world, None)?;
    world.host.advance(10 * 60);
    let at = world.host.now();
    let take = take_by_ops(&world, at, FAKE_MACHINE, ENDED, None)?;
    leave_take(&world, &id, take)?;
    let sent = world.terminal.sent_to(&construct(1)).len();
    world.host.advance(60);
    let again = world.host.now();
    taken(&world.engine.retry_answering(
        &id,
        Retry::Stage("construct".into()),
        Some("2.3".into()),
        false,
        &answering(Some(construct_key(0)), "ops"),
    ))?;
    ensure_eq!(
        world.terminal.sent_to(&construct(1))[sent..].to_vec(),
        vec![asked("2.3")],
        "the words sent to construct's agent"
    );
    let answer = answer_on(&world, &id, &construct_key(0))?.ok_or("no answer recorded")?;
    ensure_eq!(
        (answer.words.as_str(), answer.by.as_deref(), answer.at),
        ("2.3", Some("ops"), again),
        "the answer the stop-short's end holds"
    );
    ensure_eq!(claim_on(&world, &id)?, None, "the take once recorded");
    Ok(())
}

/// A take whose command lives, past the five minutes after which a place
/// waiting on its caller stalls: the settle records no stall, status gives
/// the take, no wait on the caller and no stall, the line reads `answer
/// being taken`, and a second answer is refused naming the take's giver,
/// since when and when it lapses, nothing typed.
fn a_holding_take_stalls_nothing(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asks_ops(&world, None)?;
    world.host.advance(60);
    let at = world.host.now();
    let command = world.host.another_command();
    let take = take_by_ops(&world, at, FAKE_MACHINE, &command, Some(at))?;
    leave_take(&world, &id, take.clone())?;
    world.terminal.set_state(&construct(1), AgentState::Working);
    world.host.advance(6 * 60);
    world.settle(&id);
    let held = world.held(&id).ok_or("no held state")?;
    ensure!(
        !held
            .ends
            .iter()
            .any(|end| matches!(end.of, EndOf::Stall { .. })),
        "a stall was recorded while the take holds"
    );
    let status = world.status(&id)?;
    ensure_eq!(
        (
            status.answer_take.map(|taken| taken.take),
            status.waiting_on.is_some(),
            status.stalled,
            status.line.state.as_str()
        ),
        (Some(take.clone()), false, false, "answer being taken"),
        "the take, the wait on the caller, the stall and the state status gives"
    );
    let sent = world.terminal.sent_to(&construct(1)).len();
    let reason = refused(&world.engine.retry_answering(
        &id,
        Retry::Stage("construct".into()),
        Some("2.3".into()),
        false,
        &answering(Some(construct_key(0)), "ops"),
    ))?;
    ensure!(
        reason.contains("is being taken")
            && reason.contains(&format!("given by east/ops at {at}"))
            && reason.contains(&format!("taken by the command {command} on {FAKE_MACHINE}"))
            && reason.contains(&format!("lapses at {}", take.until)),
        "the refusal names not who took the answer, since when and when it lapses: {reason}"
    );
    ensure_eq!(
        world.terminal.sent_to(&construct(1)).len(),
        sent,
        "the words sent to construct's agent"
    );
    Ok(())
}

/// A take on another host: no command of its name lives here, and the
/// settle leaves it until it lapses; the settle that reads it lapsed lets
/// it go, and the place, waiting on its caller since its stop-short, stalls
/// at once.
fn a_take_on_another_host_holds_until_it_lapses(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asks_ops(&world, None)?;
    world.host.advance(60);
    let at = world.host.now();
    let take = take_by_ops(&world, at, "elsewhere", ENDED, Some(at))?;
    leave_take(&world, &id, take.clone())?;
    world.terminal.set_state(&construct(1), AgentState::Waiting);
    world.host.advance(6 * 60);
    world.settle(&id);
    ensure_eq!(
        claim_on(&world, &id)?,
        Some(take.clone()),
        "the take before it lapses"
    );
    let stalls = |world: &World| -> Result<usize, String> {
        Ok(world
            .held(&id)
            .ok_or("no held state")?
            .ends
            .iter()
            .filter(|end| matches!(end.of, EndOf::Stall { .. }))
            .count())
    };
    ensure_eq!(stalls(&world)?, 0, "the stalls before the take lapses");
    world.host.advance(take.until - world.host.now());
    world.settle(&id);
    ensure_eq!(claim_on(&world, &id)?, None, "the take once lapsed");
    ensure_eq!(stalls(&world)?, 1, "the stalls once the take lapsed");
    let status = world.status(&id)?;
    ensure_eq!(
        (status.waiting_on.is_some(), status.stalled),
        (true, true),
        "the wait on the caller and the stall status gives"
    );
    Ok(())
}

fn an_answer_after_the_place_moved_on(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = answered_by_ops(&world)?;
    super::settling::write_change(&world, "plan");
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "construct"),
        Some(StageState::Delivered),
        "construct"
    );
    let code = World::identity("change", "plan", "code", 1);
    ensure!(
        world
            .stage_state(&id, "code")
            .is_some_and(StageState::running),
        "code did not start"
    );
    let reason = refused(&world.engine.retry_answering(
        &id,
        Retry::Stage("construct".into()),
        Some("late".into()),
        false,
        &answering(Some(construct_key(0)), "ops"),
    ))?;
    ensure!(
        reason.contains("waits on no move of its caller's now"),
        "the refusal names not the move the place waits on now: {reason}"
    );
    ensure!(
        world
            .stage_state(&id, "code")
            .is_some_and(StageState::running),
        "code did not go on"
    );
    ensure!(
        !plans_agents(&world).contains(&format!("close {code}")),
        "code's agent was closed"
    );
    Ok(())
}

fn a_second_stop_short_of_one_start(_: &()) -> Outcome {
    let world = World::new();
    let (id, at) = answered_by_ops(&world)?;
    world.host.advance(5 * 60);
    let secret = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?
        .secret;
    taken(&world.engine.needs_to(
        &construct(1).to_string(),
        &secret.0,
        "And west's?",
        StopKind::NeedsAnswer,
        Some("ops"),
    ))?;
    world.settle(&id);
    ensure!(
        answer_on(&world, &id, &construct_key(1))?.is_none(),
        "the second stop-short is answered already"
    );
    ensure_eq!(
        construct_key(1).to_string(),
        "stage/construct/1/ended-short/1",
        "the second stop-short's key"
    );
    let reason = refused(&world.engine.retry_answering(
        &id,
        Retry::Stage("construct".into()),
        Some("2.3".into()),
        false,
        &answering(Some(construct_key(0)), "ops"),
    ))?;
    names_ops_answer(&reason, at)?;
    let second = world.host.now();
    taken(&world.engine.retry_answering(
        &id,
        Retry::Stage("construct".into()),
        Some(READ.into()),
        false,
        &answering(Some(construct_key(1)), "east/ops"),
    ))?;
    ensure_eq!(
        answer_on(&world, &id, &construct_key(1))?,
        Some(by_ops(Act::Retry, second, Some(construct_key(1)), true)),
        "the answer the second stop-short's end holds"
    );
    Ok(())
}

fn an_answer_with_no_key(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asks_ops(&world, Some("0"))?;
    let at = world.host.now();
    taken(&world.engine.retry(
        &id,
        Retry::Stage("construct".into()),
        Some(READ.into()),
        false,
    ))?;
    let prompt = world
        .prompt(&id, &construct(2))
        .ok_or("no fresh agent of construct")?;
    ensure!(
        prompt.contains(&asked(READ)),
        "the question then the answer are not in {prompt}"
    );
    ensure_eq!(
        answer_on(&world, &id, &construct_key(0))?,
        Some(AnswerHeld {
            words: READ.into(),
            act: Act::Retry,
            at,
            session: None,
            by: None,
            key: None,
            answers: None,
            typed: None,
        }),
        "the answer the stop-short's end holds, no key named"
    );
    Ok(())
}

/// The engine's part of a question for ops answered once: no session and
/// no recipient named, the place's recipient is `east/operator`, standing
/// behind `east`. Construct asks `ops`, whose run is woken in `east`,
/// collects the question with its key, holds the waiting move and answers
/// by the key within the hour, as the run's own command's recipient names
/// it. Construct carries on in its session. A second answer by the key a
/// minute later is refused naming ops's and when, and no run of
/// `east/operator` is launched.
fn s93_a_question_for_ops_answered_once(_: &()) -> Outcome {
    let world = World::new();
    super::launching::from_no_session(&world);
    let (id, _) = asks_ops(&world, None)?;
    ensure_eq!(
        world.held(&id).ok_or("no place")?.place.recipients,
        vec!["east/operator".to_string()],
        "the place's recipients"
    );
    let ops = World::id("turn", "east-ops");
    ensure_eq!(
        world.held(&ops).and_then(|held| held.role),
        Some("east/ops".to_string()),
        "the run woken for east/ops"
    );
    // The run collects before its notice lands, as a run whose start
    // collects does.
    world.keep_watch();
    let Answer::Inbox { ends, .. } = world.engine.inbox("east/ops", None, true) else {
        return Err("the inbox did not answer".into());
    };
    ensure_eq!(
        ends.iter()
            .map(|collected| (
                collected.place.clone(),
                collected.end.key.clone(),
                match &collected.end.end.of {
                    EndOf::Stage { end, .. } => end.words.clone(),
                    _ => None,
                }
            ))
            .collect::<Vec<_>>(),
        vec![(id.clone(), construct_key(0), Some(ASKED.to_string()))],
        "what the run of east/ops collected: the place, the key and the question"
    );
    world.host.advance(4 * 60);
    let by = world
        .engine
        .recipient(Some(&ops))?
        .ok_or("the run's command names no recipient")?;
    ensure_eq!(by.as_str(), "east/ops", "the run's command's recipient");
    let at = world.host.now();
    taken(&world.engine.retry_answering(
        &id,
        Retry::Stage("construct".into()),
        Some(READ.into()),
        false,
        &Answering {
            key: Some(construct_key(0)),
            by: Some(by),
            made: None,
            answers: None,
            asks_back: false,
            question: None,
        },
    ))?;
    ensure_eq!(
        world.terminal.sent_to(&construct(1)).last().cloned(),
        Some(asked(READ)),
        "the last words construct's agent was sent"
    );
    ensure_eq!(
        (
            world.stage_state(&id, "construct"),
            plans_agents(&world).len()
        ),
        (Some(StageState::Begun), 1),
        "construct, carrying on under its first start, and the place's agents opened and closed"
    );
    ensure_eq!(
        answer_on(&world, &id, &construct_key(0))?,
        Some(by_ops(Act::Retry, at, Some(construct_key(0)), true)),
        "the answer status gives on the stop-short"
    );
    world.host.advance(60);
    let reason = refused(&world.engine.retry_answering(
        &id,
        Retry::Stage("construct".into()),
        Some("2.3".into()),
        false,
        &answering(Some(construct_key(0)), "pane-7"),
    ))?;
    names_ops_answer(&reason, at)?;
    world.engine().settle(None);
    ensure!(
        world.held(&World::id("turn", "east-operator")).is_none(),
        "a run of east/operator was woken"
    );
    Ok(())
}

fn a_retry_with_words_answers_a_hibernated_agent(_: &()) -> Outcome {
    use super::hibernation::{code_resumed, patch_hibernated};
    let world = World::new();
    let (id, _) = patch_hibernated(&world, "one")?;
    world.host.advance(30 * 60);
    taken(&world.engine().retry(
        &id,
        Retry::Stage("code".into()),
        Some("notes.md".into()),
        false,
    ))?;
    code_resumed(&world, &id, 1, "notes.md")
}

fn a_message_to_a_hibernating_stage(_: &()) -> Outcome {
    use super::hibernation::{hibernated_talk, resumed_as, talk_resumed};
    let world = World::new();
    let (id, _) = hibernated_talk(&world, "one")?;
    match world.engine().message(&id, "go on") {
        Answer::Acted {
            act: Act::Message,
            status: Some(_),
            ..
        } => {}
        other => return Err(format!("the message answered {other:?}")),
    }
    resumed_as(
        &world,
        &id,
        &talk_resumed("one", 1, 1),
        ResumedBy::Message,
        "go on",
        1,
    )
}

fn a_retry_of_a_hibernating_conversation(_: &()) -> Outcome {
    use super::hibernation::{hibernated_talk, start_now, talk_of};
    let world = World::new();
    let (id, _) = hibernated_talk(&world, "one")?;
    let carries = world.agent.log.count("carry");
    taken(&world.engine().retry(&id, Retry::Current, None, false))?;
    let start = start_now(&world, &id, "talk")?;
    ensure_eq!(
        (
            start.identity,
            start.hibernated,
            start.resumes.is_empty(),
            start.conversation,
            start.start_record.session,
            world.agent.log.count("carry")
        ),
        (talk_of("one", 2), None, true, None, None, carries),
        "talk's start after the retry, its hibernation, its resumes, its conversation, the session it resumes and the carries asked"
    );
    ensure!(
        world
            .stage_state(&id, "talk")
            .is_some_and(StageState::running),
        "talk after the retry: {:?}",
        world.stage_state(&id, "talk")
    );
    Ok(())
}

fn a_hibernating_conversation_stopped(_: &()) -> Outcome {
    use super::hibernation::{hibernated_talk, start_now, talk_of};
    let world = World::new();
    let (id, _) = hibernated_talk(&world, "one")?;
    let closes = world.terminal.log.count("close");
    taken(&world.engine().stop(&id, false))?;
    ensure_eq!(
        (
            world.stage_state(&id, "talk"),
            start_now(&world, &id, "talk")?.hibernated,
            world.terminal.log.count("close")
        ),
        (Some(StageState::Stopped), None, closes),
        "talk once stopped, its hibernation and the agents closed"
    );
    let (opens, sent) = (
        world.terminal.log.count("open"),
        world.terminal.sent_to(&talk_of("one", 1)).len(),
    );
    let key = world.message(&id, "ops", "go on")?;
    world.settle(&id);
    ensure_eq!(world.handovers(&key), vec![], "the message's hand-overs");
    ensure_eq!(
        (
            world.terminal.log.count("open"),
            world.terminal.sent_to(&talk_of("one", 1)).len(),
            world.stage_state(&id, "talk")
        ),
        (opens, sent, Some(StageState::Stopped)),
        "the agents opened, the words sent and talk after the message"
    );
    Ok(())
}

fn a_hibernating_conversation_finished(_: &()) -> Outcome {
    use super::hibernation::hibernated_talk;
    let world = World::new();
    let (id, _) = hibernated_talk(&world, "one")?;
    let closes = world.terminal.log.count("close");
    world.keeps(&id);
    taken(&world.engine().finish(&id, false))?;
    ensure_eq!(
        (
            world.stage_state(&id, "talk"),
            world.terminal.log.count("close")
        ),
        (Some(StageState::Finished), closes),
        "talk once finished, and the agents closed"
    );
    Ok(())
}

/// The agent `who` of the place's stage at `index`, working as it runs
/// `flume needs`, stops short with [`ASKED`] and ends its turn, and a settle
/// reads it, its agent kept open. An agent that is quiet once its deliverable
/// exists has delivered, and asks nothing.
fn asks(world: &World, id: &PlaceId, index: usize, who: &Identity) -> Outcome {
    world.terminal.set_state(who, AgentState::Working);
    super::open_sessions::stops_short(world, id, index, who, ASKED, StopKind::NeedsAnswer)?;
    world.terminal.set_state(who, AgentState::Waiting);
    world.settle(id);
    ensure_eq!(
        world.held(id).map(|held| held.stages[index].state),
        Some(StageState::EndedShort),
        "the stage once its agent asked"
    );
    Ok(())
}

/// The finishes that the store of the world's drive holds.
fn finishes(world: &World) -> usize {
    let events = world.drive.events();
    let asked = |event: &&Event| matches!(event, Event::FinishRequested(_));
    events.iter().filter(asked).count()
}

/// The fix `one` whose code committed and then asked.
fn committed_and_asking(world: &World) -> Result<(PlaceId, Identity), String> {
    let id = fix_begun(world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    deliver_fix(world, &id);
    asks(world, &id, 0, &code)?;
    Ok((id, code))
}

fn a_question_finished(_: &()) -> Outcome {
    let world = World::new();
    // A submission that lands at once ends the place within the finish.
    world.queue.plan_submits(vec![Plan::Hold]);
    let (id, code) = committed_and_asking(&world)?;
    let sent = world.terminal.sent_to(&code).len();
    ensure_eq!(world.queue.log.count("submit"), 0, "submits before it");
    taken(&world.engine.finish(&id, false))?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Delivered),
        "code once finished"
    );
    ensure_eq!(
        (
            world.terminal.sent_to(&code).len(),
            world.terminal.log.count("close"),
            world.terminal.log.count("open"),
            world.queue.log.count("submit"),
            finishes(&world),
        ),
        (sent, 1, 1, 1, 1),
        "the words sent to the agent, the closes, the opens, the submits and the finishes in the store"
    );
    let held = world.held(&id).ok_or("no held state")?;
    ensure!(
        held.ends.iter().all(|end| end.answer.is_none()),
        "the finish is recorded as an answer: {:?}",
        held.ends
    );
    // Once the fix landed and its place is gone, the drive's store still
    // says how code and the place ended.
    world.queue.decide(REPOSITORY, "fix/one", Plan::Land);
    world.settle(&id);
    ensure_eq!(
        (
            world.held(&id).is_none(),
            world.ended(&held),
            world
                .delivery_key("fix--one", "stage/code/1/delivered")
                .is_some(),
        ),
        (true, Some("landed".to_string()), true),
        "whether the place is gone, its end and code's delivery in the store"
    );
    Ok(())
}

fn a_question_finished_after_an_answer(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let (id, code) = committed_and_asking(&world)?;
    taken(
        &world
            .engine
            .retry(&id, Retry::Stage("code".into()), Some(READ.into()), false),
    )?;
    asks(&world, &id, 0, &code)?;
    taken(&world.engine.finish(&id, false))?;
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            world.queue.log.count("submit")
        ),
        (Some(StageState::Delivered), 1),
        "code once finished, and the submits"
    );
    Ok(())
}

fn a_finished_question_goes_on(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "round",
            false,
            vec![
                stage("build", Some(Deliverable::Commits), "{{brief}}"),
                stage("check", Some(Deliverable::Commits), "{{brief}}"),
            ],
        )],
    );
    launched(&world.engine.launch(&launch("round", "one", Some("x"))))?;
    let id = World::id("round", "one");
    world.settle(&id);
    world.commit("round/one", &["a.rs"]);
    let build = World::identity("round", "one", "build", 1);
    asks(&world, &id, 0, &build)?;
    taken(&world.engine.finish(&id, false))?;
    ensure_eq!(
        (
            world.stage_state(&id, "build"),
            world
                .stage_state(&id, "check")
                .is_some_and(StageState::running),
            world.terminal.log.count("open"),
        ),
        (Some(StageState::Delivered), true, 2),
        "build, whether check runs, and the agents opened"
    );
    Ok(())
}

/// The finish of the place is refused naming each of `named`, and its
/// question stands: nothing ended, and no finish is in the store.
fn finish_refused(world: &World, id: &PlaceId, named: &[&str]) -> Outcome {
    let reason = refused(&world.engine.finish(id, false))?;
    for name in named {
        ensure!(
            reason.contains(name),
            "the refusal names not {name}: {reason}"
        );
    }
    ensure_eq!(
        (
            world.held(id).map(|held| held.stages[0].state),
            world.terminal.log.count("close"),
            finishes(world),
        ),
        (Some(StageState::EndedShort), 0, 0),
        "the stage, the closes and the finishes in the store after the refusal"
    );
    Ok(())
}

fn a_question_with_something_missing(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::TasksTicked), "one")?;
    let work = World::identity("build", "one", "work", 1);
    world.tick("build/one", "one", 1, 2);
    asks(&world, &id, 0, &work)?;
    finish_refused(&world, &id, &["work", "tasks ticked", "1.2 task"])?;
    world.tick("build/one", "one", 2, 2);
    let location = world.held(&id).ok_or("no held state")?.place.location;
    let holds = |uncommitted: Vec<String>| Holds {
        uncommitted,
        untracked: vec!["scratch.md".into()],
        lock: None,
    };
    world
        .place
        .set_holds(&location, holds(vec!["notes.md".into()]));
    finish_refused(&world, &id, &["uncommitted", "notes.md"])?;
    // A file that git does not track holds nothing back.
    world.place.set_holds(&location, holds(vec![]));
    taken(&world.engine.finish(&id, false))?;
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Finished),
        "work, a manual stage, once nothing is missing"
    );

    let world = World::new();
    let id = fix_begun(&world, "one")?;
    asks(&world, &id, 0, &World::identity("fix", "one", "code", 1))?;
    finish_refused(
        &world,
        &id,
        &["code", "commits", "fix/one", "--owes-nothing"],
    )
}

/// The words of the end of a stage that `ops` said owes nothing.
const OWED_NOTHING: &str = "no deliverable was made: ops said that this stage owes nothing";

fn a_question_that_owes_nothing(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_recipient(Some("ops"));
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    asks(&world, &id, 0, &code)?;
    let sent = world.terminal.sent_to(&code).len();
    let held = world.held(&id).ok_or("no held state")?;
    taken(&world.engine.finish_owing_nothing(&id, false))?;
    let events = world.drive.events();
    let ended: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            Event::V10StageEnded(of) => Some((
                event.args()["outcome"].clone(),
                of.closing_message
                    .as_ref()
                    .map(|words| words.text.to_string()),
            )),
            _ => None,
        })
        .collect();
    let (outcome, words) = ended.last().ok_or("no end of code in the store")?;
    ensure_eq!(outcome, "finished", "code's outcome in the store");
    ensure_eq!(
        words.as_deref(),
        Some(OWED_NOTHING),
        "the words that code's end closes with"
    );
    let by: Vec<_> = events
        .iter()
        .filter(|event| matches!(event, Event::FinishRequested(_)))
        .map(|event| event.args()["requested_by"].clone())
        .collect();
    ensure_eq!(by, ["ops"], "who asked for each finish in the store");
    ensure!(
        world
            .delivery_key("fix--one", "stage/code/1/delivered")
            .is_none(),
        "code's end is recorded as delivered"
    );
    world.settle(&id);
    ensure_eq!(
        (
            world.terminal.sent_to(&code).len(),
            world.queue.log.count("submit"),
            world.ended(&held),
        ),
        (sent, 0, Some("done".to_string())),
        "the words sent to the agent, the submits and the place's end"
    );
    Ok(())
}

fn a_question_asked_again_that_owes_nothing(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    asks(&world, &id, 0, &code)?;
    world.host.advance(STALL_AFTER);
    world.settle(&id);
    ensure!(world.status(&id)?.stalled, "the place is not stalled");
    world.host.advance(60);
    let other = "And which log?";
    super::open_sessions::stops_short(&world, &id, 0, &code, other, StopKind::NeedsAnswer)?;
    world.settle(&id);
    ensure!(
        !world.status(&id)?.stalled,
        "the place is stalled on code's second question"
    );
    let held = world.held(&id).ok_or("no held state")?;
    taken(&world.engine.finish_owing_nothing(&id, false))?;
    world.settle(&id);
    ensure_eq!(
        world.ended(&held),
        Some("done".to_string()),
        "the place's end"
    );
    let events = world.drive.events();
    let outcomes: Vec<_> = events
        .iter()
        .filter(|event| matches!(event, Event::V10StageEnded(_)))
        .map(|event| event.args()["outcome"].clone())
        .collect();
    ensure_eq!(
        outcomes.last().and_then(|outcome| outcome.as_str()),
        Some("finished"),
        "code's last end in the store"
    );
    let open: Vec<String> = events
        .iter()
        .filter_map(|event| match event {
            Event::WaitStarted(began) => Some(began.wait_id.to_string()),
            _ => None,
        })
        .filter(|wait| super::drive_store::wait_ended_at(&events, wait).is_none())
        .collect();
    ensure_eq!(open, Vec::<String>::new(), "the waits that stand open");
    Ok(())
}

fn a_stage_that_owes_nothing_goes_on(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_recipient(Some("ops"));
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "round",
            false,
            vec![
                stage("build", Some(Deliverable::Commits), "{{brief}}"),
                stage("check", Some(Deliverable::Commits), "{{brief}}"),
            ],
        )],
    );
    launched(&world.engine.launch(&launch("round", "one", Some("x"))))?;
    let id = World::id("round", "one");
    world.settle(&id);
    let build = World::identity("round", "one", "build", 1);
    asks(&world, &id, 0, &build)?;
    taken(
        &world
            .engine
            .retry(&id, Retry::Stage("build".into()), Some(READ.into()), false),
    )?;
    asks(&world, &id, 0, &build)?;
    let head = world.git.branch_head(REPOSITORY, "round/one");
    taken(&world.engine.finish_owing_nothing(&id, false))?;
    let held = world.held(&id).ok_or("no held state")?;
    let end = held.stages[0].end.as_ref().ok_or("build has no end")?;
    ensure_eq!(
        (
            held.stages[0].state,
            end.words.as_deref(),
            held.stages[1].state.running(),
            world.git.branch_head(REPOSITORY, "round/one"),
        ),
        (StageState::Finished, Some(OWED_NOTHING), true, head),
        "build, its end's words, whether check runs, and the branch's head"
    );

    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let (id, _) = committed_and_asking(&world)?;
    taken(&world.engine.finish_owing_nothing(&id, false))?;
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            world.queue.log.count("submit")
        ),
        (Some(StageState::Delivered), 1),
        "code that committed, and the submits"
    );
    Ok(())
}

fn owing_nothing_with_a_file_changed(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    asks(&world, &id, 0, &World::identity("fix", "one", "code", 1))?;
    let location = world.held(&id).ok_or("no held state")?.place.location;
    world.place.set_holds(
        &location,
        Holds {
            uncommitted: vec!["notes.md".into()],
            untracked: vec![],
            lock: None,
        },
    );
    for force in [false, true] {
        let reason = refused(&world.engine.finish_owing_nothing(&id, force))?;
        ensure!(
            reason.contains("uncommitted") && reason.contains("notes.md"),
            "the refusal names not the file: {reason}"
        );
    }
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            world.terminal.log.count("close"),
            finishes(&world),
        ),
        (Some(StageState::EndedShort), 0, 0),
        "code, the closes and the finishes in the store after the refusals"
    );
    Ok(())
}

fn owing_nothing_is_not_sent_back(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    asks(&world, &id, 0, &code)?;
    world.terminal.refuse_close(&code);
    let reason = refused(&world.engine.finish_owing_nothing(&id, false))?;
    ensure!(
        reason.contains("is finished") && reason.contains("did not end"),
        "the refusal says not what stands: {reason}"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Finished),
        "code while its agent lives"
    );
    let check = world.engine.stop_check(&code.to_string());
    ensure!(
        matches!(&check, Answer::StopCheck { words: None }),
        "the agent is sent back: {check:?}"
    );
    Ok(())
}

fn a_finish_and_an_answer_at_once(_: &()) -> Outcome {
    // The answer first: its take holds while its words are handed.
    let world = World::new();
    let (id, code) = committed_and_asking(&world)?;
    world.terminal.set_state(&code, AgentState::Working);
    let finish: Arc<Mutex<Option<Answer>>> = Arc::default();
    let (other, place, into, terminal, who) = (
        world.engine(),
        id.clone(),
        finish.clone(),
        world.terminal.clone(),
        code.clone(),
    );
    world.host.at_next_sleep(move || {
        let answer = other.finish(&place, true);
        *into.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(answer);
        terminal.set_state(&who, AgentState::Waiting);
    });
    taken(
        &world
            .engine
            .retry(&id, Retry::Stage("code".into()), Some(READ.into()), false),
    )?;
    let finish = finish
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take()
        .ok_or("the finish was not asked during the answer's hand")?;
    let reason = refused(&finish)?;
    ensure!(
        reason.contains("is being taken"),
        "the refusal names not the answer being taken: {reason}"
    );
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            world.terminal.log.count("close"),
            finishes(&world)
        ),
        (Some(StageState::Begun), 0, 0),
        "code once answered, the closes and the finishes in the store"
    );

    // The finish first: the answer names a question that is over.
    let world = World::new();
    let (id, code) = committed_and_asking(&world)?;
    let sent = world.terminal.sent_to(&code).len();
    taken(&world.engine.finish(&id, false))?;
    let key = EndKey::Stage {
        stage: "code".into(),
        start: 1,
        state: StageState::EndedShort,
        answered: 0,
    };
    refused(&world.engine.retry_answering(
        &id,
        Retry::Stage("code".into()),
        Some(READ.into()),
        false,
        &answering(Some(key), "ops"),
    ))?;
    ensure_eq!(
        (
            world.terminal.sent_to(&code).len(),
            world.terminal.log.count("open")
        ),
        (sent, 1),
        "the words sent to code's agent, and the agents opened"
    );
    Ok(())
}

fn a_question_with_claims(_: &()) -> Outcome {
    use super::proposing_stages::{draft_of, drafting, studying};
    let world = World::new();
    let id = drafting(&world, false)?;
    asks(&world, &id, 0, &draft_of(1))?;
    finish_refused(&world, &id, &["draft", "delivers claims"])?;

    let world = World::new();
    let id = studying(&world)?;
    world.commit("study/cache", &["gather.md"]);
    asks(
        &world,
        &id,
        0,
        &World::identity("study", "cache", "gather", 1),
    )?;
    world.answers(&id, FakeClaimStore::waiting(&["n@1"]));
    finish_refused(&world, &id, &["gather", "n@1"])
}

fn a_finished_agent_that_does_not_end(_: &()) -> Outcome {
    let world = World::new();
    let (id, code) = committed_and_asking(&world)?;
    world.terminal.refuse_close(&code);
    let reason = refused(&world.engine.finish(&id, false))?;
    ensure!(
        reason.contains("is finished") && reason.contains("did not end"),
        "the refusal says not what stands: {reason}"
    );
    world.settle(&id);
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            world.queue.log.count("submit")
        ),
        (Some(StageState::Delivered), 0),
        "code, and the submits while its agent lives"
    );
    world.terminal.allow_close(&code);
    world.settle(&id);
    ensure_eq!(
        world.queue.log.count("submit"),
        1,
        "the submits once a settle ended the agent"
    );
    Ok(())
}
