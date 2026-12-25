//! A stage's run: one fresh agent, its prompt filled and delivered, and
//! its end read from its deliverable, its agent's stop-short or a
//! conversation's finish
//! (a-stage-ends-only-when-its-deliverable-exists-or-its-agent-stops-short).

use super::account_pools::{account, account_of, on, pool};
use super::settling::{construct_begun, fix_begun, write_change};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, Retry};
use flume_fakes::{Log, Plan};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "stage runs: a place left with a second stage waiting for room beside its current one starts the current one alone once room frees, the second's start refused and its wait ended, so one agent opens",
            cites: &["30", "70"],
            run: a_second_wait_beside_the_places_run,
        },
        Scenario {
            name: "stage runs: A hibernating conversation over a day: talk hibernates, its pane gone through the terminal, and settles over a day read it hibernating at each, never lost or stuck, asking the terminal nothing of its agent",
            cites: &["45", "212"],
            run: a_hibernating_conversation_over_a_day,
        },
        Scenario {
            name: "stage runs: A hibernating code stage: a caller hibernates code of a kind that hibernates it, settles past its quiet limit read it hibernating, never stuck, and another place waiting for room on a host at its bound starts",
            cites: &["44", "70", "212"],
            run: a_hibernating_code_stage,
        },
        Scenario {
            name: "stage runs: an agent waiting at its empty prompt is sent its prompt once, at the settle after its word is written",
            cites: &["35", "37", "38"],
            run: a_word_written_late,
        },
        Scenario {
            name:
                "prompt: the brief whole and the way to stop short, rendered with nothing started",
            cites: &["5", "28", "29", "119"],
            run: the_prompt_rendered,
        },
        Scenario {
            name: "prompt: a part with nothing to fill it leaves the stage refused naming it",
            cites: &["27"],
            run: a_part_with_nothing_to_fill_it,
        },
        Scenario {
            name: "prompt: Checks filled from the fake merge queue: a stage whose prompt asks for {{checks}} starts in a place on main with the merge queue's checks, queue-checks main, in its agent's prompt, and no call in the merge queue's log",
            cites: &["27", "13", "29"],
            run: checks_filled_from_the_fake_merge_queue,
        },
        Scenario {
            name: "prompt: No merge queue bound: a stage whose prompt asks for {{checks}}, of a kind that does not land, in a repository binding no merge queue, stands refused naming checks, and no agent is started",
            cites: &["27", "13"],
            run: no_merge_queue_bound,
        },
        Scenario {
            name: "prompt: a retry's words asked for and missing, then given",
            cites: &["S32", "27", "49"],
            run: s32_words_missing_then_given,
        },
        Scenario {
            name: "start: the agent's settings resolve launch over stage over flume's default",
            cites: &["32", "29", "107"],
            run: settings_resolved,
        },
        Scenario {
            name: "prompt: a slow start reads unknown, then a missed sending is sent once more",
            cites: &["S5", "35", "38", "I5"],
            run: s5_a_slow_start,
        },
        Scenario {
            name: "prompt: under a terminal that cannot send, the start carries the one sending",
            cites: &["38", "95"],
            run: a_terminal_that_cannot_send,
        },
        Scenario {
            name: "prompt: never sent into a question, nor sent once received",
            cites: &["37", "38", "90"],
            run: never_into_a_question,
        },
        Scenario {
            name:
                "end: tasks ticked over four commits deliver only at the head that ticks the last",
            cites: &["S2", "24", "40", "43", "56"],
            run: s2_tasks_ticked_over_four_commits,
        },
        Scenario {
            name: "end: facts are never paired across heads",
            cites: &["25", "S2"],
            run: facts_never_paired_across_heads,
        },
        Scenario {
            name: "end: an agent waiting on own work is neither ended nor stuck",
            cites: &["S3", "39", "40", "44", "91"],
            run: s3_waiting_on_own_work,
        },
        Scenario {
            name: "end: an agent flume cannot read is not quiet: a code agent whose state the terminal cannot read for an hour with nothing delivered is neither read stuck nor working past its limit, its line says `agent unread` and status names its state unread; once read waiting it is read quiet from then, and stuck at its limit",
            cites: &["31", "44", "118", "90"],
            run: an_agent_flume_cannot_read,
        },
        Scenario {
            name: "end: quiet past its limit with nothing delivered ends short in flume's words, its agent not ended, and an answer carries it on in its session",
            cites: &["S17", "44", "110", "I1", "42", "198"],
            run: s17_stuck,
        },
        Scenario {
            name: "end: a conversation is never stuck, and never ended by flume",
            cites: &["S23", "109", "18"],
            run: s23_a_conversation_over_an_hour,
        },
        Scenario {
            name:
                "end: an agent that stopped with nothing delivered reads lost, and no agent starts",
            cites: &["45", "48", "39"],
            run: lost,
        },
        Scenario {
            name: "end: an agent working past its limit is reported so, its stage never ended short, and not ended",
            cites: &["118", "31"],
            run: working_past_its_limit,
        },
        Scenario {
            name: "end: an agent whose own work cannot be read is not quiet, and status names it",
            cites: &["31", "93"],
            run: unknown_is_not_quiet,
        },
        Scenario {
            name:
                "end: each of the six forms delivers where it lives, made since the stage started",
            cites: &["24", "25", "123"],
            run: the_six_forms,
        },
        Scenario {
            name: "end: an answered stop-short delivers what its start committed, and the place is submitted (S131)",
            cites: &["25", "49", "111"],
            run: an_answered_stop_short_delivers,
        },
        Scenario {
            name: "end: an answered code agent that changes a file and goes quiet is kept at work",
            cites: &["25", "110", "198"],
            run: an_answered_agent_that_changes_a_file,
        },
        Scenario {
            name: "end: a report written before an answer is owed again after it",
            cites: &["24", "25", "110"],
            run: a_report_written_before_an_answer,
        },
        Scenario {
            name: "end: a report:{{state}}/notes.md is read at the path the prompt's {{report}} names, under the place's own folder and outside the place, and its stage delivers with it",
            cites: &["24", "25", "128"],
            run: a_report_in_the_places_own_folder,
        },
        Scenario {
            name: "end: a place held with a stage delivering report:notes.md, as an earlier flume launched it, delivers with the report inside the place",
            cites: &["21", "24"],
            run: a_place_launched_before_its_report_inside_it,
        },
        Scenario {
            name: "end: a commits deliverable counts only once no tracked file differs from the head",
            cites: &["25", "110"],
            run: a_tracked_file_left_changed,
        },
        Scenario {
            name: "end: a change written counts with a tracked file changed",
            cites: &["24", "25"],
            run: a_change_written_with_a_tracked_file_changed,
        },
        Scenario {
            name: "end: a retry of a stage that has delivered starts afresh, and is not delivered with no commit of its own",
            cites: &["25", "49", "110"],
            run: a_delivered_stages_retry_starts_afresh,
        },
        Scenario {
            name: "end: a stage written before it kept its count counts from its next start, as flume did",
            cites: &["25", "49"],
            run: a_stage_written_before_counts_from_its_next_start,
        },
        Scenario {
            name: "end: S131, a fix round whose agent makes no commit is not delivered, and the caller's retry of the submission submits the same head with no agent started",
            cites: &["25", "49", "112", "131", "S52"],
            run: a_fix_round_counts_only_what_follows,
        },
        Scenario {
            name: "end: the start after a spent account counts the spent agent's commit",
            cites: &["25", "129", "146"],
            run: the_start_after_a_spent_account,
        },
        Scenario {
            name: "end: a report an earlier start wrote delivers its stage at the retry",
            cites: &["24", "25", "49"],
            run: a_report_an_earlier_start_wrote,
        },
        Scenario {
            name: "end: a retry of construct leaves code's count, and code's next agent delivers on its first start's commit",
            cites: &["25", "49", "40"],
            run: a_retry_of_construct_leaves_codes_count,
        },
        Scenario {
            name: "stop-short: a construct stops short, and no code stage starts",
            cites: &["S4", "41", "42", "36", "92"],
            run: s4_a_construct_stops_short,
        },
        Scenario {
            name: "stop-short: one carrying another start's secret or identity is refused",
            cites: &["41", "33"],
            run: another_starts_secret,
        },
        Scenario {
            name: "stop-short: a place's prompt lists its own stream's roles by name, then every other stream's whole, each with its words, after every other part",
            cites: &["28", "41", "132", "193"],
            run: the_roles_a_place_may_name,
        },
        Scenario {
            name: "stop-short: a role's own run lists every role a source declares with words but its own",
            cites: &["28", "41", "132", "193"],
            run: a_roles_own_run_lists_the_others,
        },
        Scenario {
            name: "stop-short: where no source declares a role with words, the prompt lists none",
            cites: &["28", "41", "193"],
            run: no_roles_listed,
        },
        Scenario {
            name: "stop-short: a construct's prompt says stopping short is its one way to ask, and that it writes no card and no message to a person",
            cites: &["28", "41", "69", "72"],
            run: the_one_way_to_ask,
        },
        Scenario {
            name: "stop-short: a question naming its own stream's ops by the role alone stands pending for east/ops alone, which the settle wakes, and wakes not the place's recipient",
            cites: &["41", "43", "132", "193", "S93"],
            run: a_question_for_its_own_streams_ops,
        },
        Scenario {
            name: "stop-short: a question naming another stream's role by its address stands pending for it alone, its run woken in its own stream",
            cites: &["41", "43", "132", "143", "193"],
            run: a_question_for_another_streams_role,
        },
        Scenario {
            name: "stop-short: a name its prompt did not list is refused naming those it did, and the stage goes on",
            cites: &["41", "132"],
            run: a_name_outside_the_list,
        },
        Scenario {
            name: "stop-short: one naming no role goes to the place's recipients, as before",
            cites: &["41", "43"],
            run: no_address_named,
        },
        Scenario {
            name: "stop check: an agent that would stop with nothing made is sent back",
            cites: &["S24", "110", "115", "28"],
            run: s24_sent_back,
        },
        Scenario {
            name: "stop check: own work, a question or a conversation are not going quiet",
            cites: &["110", "S3", "S23"],
            run: not_going_quiet,
        },
        Scenario {
            name: "guard: an agent's submission refused is reported, and the stage goes on",
            cites: &["S25", "108", "116", "56", "71"],
            run: s25_an_agent_tries_to_submit,
        },
    ]
}

fn the_prompt_rendered(_: &()) -> Outcome {
    let world = World::new();
    let brief = "Bump the pin to 2.4.1.\n\nKeep the lockfile — exactly as it stands.";
    world.stands_unready(REPOSITORY, "fix");
    launched(&world.engine.launch(&launch("fix", "one", Some(brief))))?;
    let calls = (
        world.terminal.log.calls().len(),
        world.store.log.count("write"),
        world.agent.log.count("command"),
    );
    let text = match world.engine.prompt(&World::id("fix", "one"), "code") {
        Answer::Prompt { text, .. } => text,
        other => return Err(format!("prompt answered {other:?}")),
    };
    ensure!(text.contains(brief), "the brief is not whole in {text}");
    let way = world
        .agent
        .stop_short(&World::identity("fix", "one", "code", 1));
    ensure!(
        text.contains("flume needs") && text.contains(&way),
        "the way to stop short is not in {text}"
    );
    ensure_eq!(
        (
            world.terminal.log.calls().len(),
            world.store.log.count("write"),
            world.agent.log.count("command"),
        ),
        calls,
        "calls a rendering made"
    );
    Ok(())
}

fn a_part_with_nothing_to_fill_it(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "notes",
            false,
            vec![stage(
                "write",
                Some(Deliverable::Commits),
                "write {{report}}",
            )],
        )],
    );
    let place = launched(&world.engine.launch(&launch("notes", "one", Some("x"))))?;
    ensure_eq!(place.stages[0].state, StageState::Refused, "the stage");
    ensure_eq!(
        place.stages[0].refused_part.as_deref(),
        Some("report"),
        "the part named"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    Ok(())
}

/// The kind `verify` of one stage, `check`, whose prompt asks for the
/// place's checks, landing where `lands`.
fn asking_for_checks(lands: bool) -> Kind {
    kind(
        "verify",
        lands,
        vec![stage(
            "check",
            Some(Deliverable::Commits),
            "Run {{checks}} once, in {{place}}.",
        )],
    )
}

fn checks_filled_from_the_fake_merge_queue(_: &()) -> Outcome {
    // The place's checks are its merge queue's, formed for its base and
    // never run (an-agent-checks-its-places-changes-with-the-merge-queues-own-command).
    let world = World::new();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![asking_for_checks(true)]);
    let id = World::id("verify", "one");
    let place = launched(&world.engine.launch(&launch("verify", "one", Some("x"))))?;
    ensure_eq!(place.stages[0].state, StageState::Begun, "the check stage");
    let prompt = world
        .prompt(&id, &World::identity("verify", "one", "check", 1))
        .ok_or("no prompt was sent")?;
    ensure!(
        prompt.contains("Run queue-checks main once, in "),
        "the merge queue's checks are not where the prompt asked for them: {prompt}"
    );
    let calls = world.queue.log.calls();
    ensure!(
        calls.iter().all(|call| !call.contains("checks")),
        "the merge queue logged a call for the checks: {calls:?}"
    );
    match world.engine.prompt(&id, "check") {
        Answer::Prompt { text, .. } => ensure!(
            text.contains("Run queue-checks main once, in "),
            "the rendered prompt holds not the checks: {text}"
        ),
        other => return Err(format!("prompt answered {other:?}")),
    }
    ensure_eq!(
        world.queue.log.calls(),
        calls,
        "the merge queue's log after the prompt was filled again"
    );
    Ok(())
}

fn no_merge_queue_bound(_: &()) -> Outcome {
    // Nothing fills the checks where the repository binds no merge queue,
    // so the stage stands refused naming them
    // (a-prompt-is-filled-whole-and-never-sent-with-a-blank).
    let world = World::new();
    world.kinds.set_binding(
        REPOSITORY,
        Binding {
            place: Some("trees".into()),
            change: Some("plans".into()),
            merge_queue: None,
            claims: None,
        },
    );
    world
        .kinds
        .set_kinds(REPOSITORY, vec![asking_for_checks(false)]);
    let place = launched(&world.engine.launch(&launch("verify", "one", Some("x"))))?;
    ensure_eq!(
        place.stages[0].state,
        StageState::Refused,
        "the check stage"
    );
    ensure_eq!(
        place.stages[0].refused_part.as_deref(),
        Some("checks"),
        "the part named"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    Ok(())
}

fn s32_words_missing_then_given(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "review",
            false,
            vec![stage(
                "review",
                Some(Deliverable::Commits),
                "Review against what the operator said: {{words}}",
            )],
        )],
    );
    let id = World::id("review", "one");
    let place = launched(&world.engine.launch(&launch("review", "one", Some("x"))))?;
    ensure_eq!(
        place.stages[0].state,
        StageState::Refused,
        "the review stage"
    );
    ensure_eq!(
        place.stages[0].refused_part.as_deref(),
        Some("words"),
        "the part"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    let answer = world.engine.retry(
        &id,
        Retry::Stage("review".into()),
        Some("check the error paths".into()),
        false,
    );
    ensure!(
        answer.refusal().is_none(),
        "the retry was refused: {answer:?}"
    );
    let review = World::identity("review", "one", "review", 1);
    ensure_eq!(
        world.stage_state(&id, "review"),
        Some(StageState::Begun),
        "the review stage, its agent sent its prompt by the retry"
    );
    ensure_eq!(world.terminal.sent_to(&review).len(), 1, "sendings");
    let prompt = world.prompt(&id, &review).ok_or("no prompt")?;
    ensure!(
        prompt.contains("check the error paths"),
        "the words are not in {prompt}"
    );
    Ok(())
}

fn settings_resolved(_: &()) -> Outcome {
    let world = World::new();
    let mut code = stage("code", Some(Deliverable::Commits), "{{brief}}");
    code.agents = vec![Settings {
        model: Some("small".into()),
        instructions: Some("keep it short".into()),
        ..Settings::default()
    }];
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("bump", false, vec![code])]);
    let mut bump = launch("bump", "one", Some("x"));
    bump.settings.insert(
        "code".into(),
        Settings {
            model: Some("large".into()),
            beside: Some("operator".into()),
            ..Settings::default()
        },
    );
    let place = launched(&world.engine.launch(&bump))?;
    let agent = place.agent.ok_or("no agent")?;
    ensure_eq!(agent.program, "agent", "the program");
    ensure_eq!(
        agent
            .settings
            .settings
            .model
            .as_ref()
            .and_then(PerProgram::one),
        Some("large"),
        "the model"
    );
    ensure_eq!(
        agent.settings.settings.instructions.as_deref(),
        Some("keep it short"),
        "the instructions"
    );
    let identity = World::identity("bump", "one", "code", 1);
    ensure_eq!(
        world.terminal.beside(&identity),
        Some("operator".to_string()),
        "where the agent runs"
    );
    let (command, _) = world.terminal.opened(&identity).ok_or("not opened")?;
    ensure!(
        command.args.contains(&"large".to_string()),
        "the command carries not the model: {command:?}"
    );
    Ok(())
}

fn s5_a_slow_start(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.comes_up(AgentState::Unknown);
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world
        .terminal
        .schedule(&code, world.host.now() + 240, AgentState::Waiting);
    world.agent.receives_at(&code, Some(2));
    for _ in 0..7 {
        world.engine().settle(Some(&id));
        ensure_eq!(
            world.stage_state(&id, "code"),
            Some(StageState::Started),
            "the code stage"
        );
        let status = match world.engine.status(Some(&id)) {
            Answer::Status { places, .. } => places,
            other => return Err(format!("status answered {other:?}")),
        };
        let agent = status[0].agent.clone().ok_or("no agent")?;
        ensure_eq!(agent.state, AgentState::Unknown, "the start");
        ensure_eq!(
            world.terminal.log.count("send"),
            0,
            "prompts sent before it waits"
        );
        world.host.advance(30);
    }
    world.host.advance(30);
    world.engine().settle(Some(&id));
    let prompt = world.prompt(&id, &code).ok_or("no prompt")?;
    ensure_eq!(
        world.terminal.sent_to(&code),
        vec![prompt.clone(), prompt],
        "the sendings"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the code stage"
    );
    Ok(())
}

/// stage-runs' "The prompt is typed once the word is read".
fn a_word_written_late(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_started(&code, Reading::No);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.engine().settle_every(60);
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            world.terminal.sent_to(&code)
        ),
        (Some(StageState::Starting), vec![]),
        "code with no word of its agent, and what the agent was sent"
    );
    world.agent.set_started(&code, Reading::Yes);
    world.host.advance(60);
    world.engine().settle_every(60);
    let prompt = world.prompt(&id, &code).ok_or("no prompt")?;
    ensure_eq!(
        world.terminal.sent_to(&code),
        vec![prompt.clone()],
        "the sendings at the settle after the word"
    );
    world.host.advance(60);
    world.engine().settle_every(60);
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            world.terminal.sent_to(&code)
        ),
        (Some(StageState::Begun), vec![prompt]),
        "code once its prompt is received, and the sendings"
    );
    Ok(())
}

fn a_terminal_that_cannot_send(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.cannot_send();
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.receives_at(&code, None);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let (_, carried) = world.terminal.opened(&code).ok_or("not opened")?;
    ensure!(carried, "the start did not carry the prompt");
    world.engine.settle(Some(&id));
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::NeverBegun),
        "the code stage"
    );
    ensure_eq!(world.terminal.log.count("send"), 0, "sends");
    let other = World::id("fix", "two");
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    world.engine.settle(Some(&other));
    ensure_eq!(
        world.stage_state(&other, "code"),
        Some(StageState::Begun),
        "a carried prompt received"
    );
    Ok(())
}

fn never_into_a_question(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_asking(&code, Reading::Yes);
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure_eq!(
        world.terminal.log.count("send"),
        0,
        "sends into a question at the launch"
    );
    world.engine.settle(Some(&id));
    ensure_eq!(world.terminal.log.count("send"), 0, "sends into a question");
    world.agent.set_asking(&code, Reading::No);
    world.engine.settle(Some(&id));
    ensure_eq!(world.terminal.log.count("send"), 1, "sends");
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the code stage"
    );
    world.engine.settle(Some(&id));
    let other = World::id("fix", "two");
    let two = World::identity("fix", "two", "code", 1);
    world.agent.receives_at(&two, Some(0));
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    world.engine.settle(Some(&other));
    ensure!(
        world.terminal.sent_to(&two).is_empty(),
        "a received prompt was sent"
    );
    ensure_eq!(world.terminal.log.count("send"), 1, "sends in all");
    Ok(())
}

fn closes(log: &Log) -> usize {
    log.count("close")
}

fn s2_tasks_ticked_over_four_commits(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::TasksTicked), "one")?;
    let work = World::identity("build", "one", "work", 1);
    world.terminal.set_state(&work, AgentState::Working);
    world.tick("build/one", "one", 1, 5);
    world.tick("build/one", "one", 2, 5);
    world.settle(&id);
    let status = world.status(&id)?;
    let ticked = |status: &flume_core::PlaceStatus| {
        status
            .tasks
            .as_ref()
            .map(|tasks| (tasks.iter().filter(|task| task.ticked).count(), tasks.len()))
    };
    ensure_eq!(ticked(&status), Some((2, 5)), "the tasks ticked");
    ensure_eq!(status.delivered, Some(false), "delivered");
    world.tick("build/one", "one", 4, 5);
    let last = world.tick("build/one", "one", 5, 5);
    world.settle(&id);
    let status = world.status(&id)?;
    ensure_eq!(ticked(&status), Some((5, 5)), "the tasks ticked");
    ensure_eq!(status.delivered, Some(true), "delivered");
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Begun),
        "a working agent's stage"
    );
    world.terminal.set_state(&work, AgentState::Waiting);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Delivered),
        "the stage"
    );
    let end = world.status(&id)?.stages[0].end.clone().ok_or("no end")?;
    ensure_eq!(end.head, Some(last), "the head it delivered at");
    ensure_eq!(closes(&world.terminal.log), 1, "agents ended");
    Ok(())
}

fn facts_never_paired_across_heads(_: &()) -> Outcome {
    let world = World::new();
    let base = world.git.branch_head(REPOSITORY, "main").ok_or("main")?;
    let done = ChangeFacts {
        exists: true,
        planning_complete: true,
        tasks: vec![Task {
            text: "1.1".into(),
            ticked: true,
            group: None,
        }],
        archived: false,
        groups: vec![],
    };
    world.change.set(REPOSITORY, &base, "one", done);
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "build",
            false,
            vec![stage("work", Some(Deliverable::TasksTicked), "{{brief}}")],
        )],
    );
    let mut build = launch("build", "one", Some("x"));
    build.declaration = None;
    let id = World::id("build", "one");
    let answer = world.engine.launch(&build);
    if answer.refusal().is_some() {
        world
            .change
            .set(REPOSITORY, &base, "one", ChangeFacts::default());
        launched(&world.engine.launch(&build))?;
    }
    world.settle(&id);
    let work = World::identity("build", "one", "work", 1);
    world.terminal.set_state(&work, AgentState::Working);
    let unticked = world.tick("build/one", "one", 0, 1);
    world.git.set_branch(REPOSITORY, "build/one", &base);
    world.change.set(
        REPOSITORY,
        &base,
        "one",
        ChangeFacts {
            exists: true,
            planning_complete: true,
            tasks: vec![Task {
                text: "1.1".into(),
                ticked: true,
                group: None,
            }],
            archived: false,
            groups: vec![],
        },
    );
    world
        .git
        .move_after_reads(REPOSITORY, "build/one", 1, &unticked);
    world.history.log.clear();
    world.change.log.clear();
    let status = world.status(&id)?;
    ensure_eq!(
        status.head,
        Some(unticked.clone()),
        "the head the facts were read at"
    );
    ensure_eq!(status.delivered, Some(false), "delivered");
    ensure!(
        world
            .change
            .log
            .calls()
            .iter()
            .any(|call| call.contains(&unticked.0)),
        "the change was not read again at the new head: {:?}",
        world.change.log.calls()
    );
    Ok(())
}

fn s3_waiting_on_own_work(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::TasksTicked), "one")?;
    let work = World::identity("build", "one", "work", 1);
    world.tick("build/one", "one", 3, 3);
    world.agent.set_own_work(&work, Reading::Yes);
    for _ in 0..12 {
        world.host.advance(60);
        world.settle(&id);
        ensure_eq!(
            world.stage_state(&id, "work"),
            Some(StageState::Begun),
            "the stage"
        );
    }
    ensure_eq!(closes(&world.terminal.log), 0, "agents ended");
    world.agent.set_own_work(&work, Reading::No);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Delivered),
        "the stage"
    );
    Ok(())
}

/// An agent flume cannot read is not quiet, and flume says so rather
/// than reading it at work
/// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
fn an_agent_flume_cannot_read(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    world.agent.no_send_back();
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    let watch = |world: &World| {
        world.engine().settle_every(60);
    };
    world.terminal.set_state(&code, AgentState::Unknown);
    watch(&world);
    let unread_from = world.host.now();
    world.host.advance(60 * 60);
    watch(&world);
    let start = |world: &World| -> Result<StartHeld, String> {
        world
            .held(&id)
            .and_then(|held| held.stages[0].start.clone())
            .ok_or_else(|| "code has no start".to_string())
    };
    let unread = start(&world)?;
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            unread.first_quiet,
            unread.past_limit,
            unread.unread_since
        ),
        (Some(StageState::Begun), None, false, Some(unread_from)),
        "code, its first quiet reading, whether it works past its limit and since when it is unread, an hour on"
    );
    let status = world.status(&id)?;
    ensure_eq!(status.line.state, "agent unread", "the line's state");
    ensure!(
        status
            .cannot_read
            .iter()
            .any(|unread| unread == "the agent's state"),
        "status does not name the agent's state unread: {:?}",
        status.cannot_read
    );
    ensure_eq!(closes(&world.terminal.log), 0, "agents ended");
    world.terminal.set_state(&code, AgentState::Waiting);
    watch(&world);
    let quiet_from = world.host.now();
    let read = start(&world)?;
    ensure_eq!(
        (read.first_quiet, read.unread_since),
        (Some(quiet_from), None),
        "its first quiet reading and since when it is unread, once read waiting"
    );
    ensure_eq!(
        world.status(&id)?.line.state,
        "working",
        "the line's state once read"
    );
    world.host.advance(30 * 60);
    watch(&world);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::EndedShort),
        "code at its limit from its first quiet reading"
    );
    ensure_eq!(closes(&world.terminal.log), 0, "agents ended");
    Ok(())
}

fn s17_stuck(_: &()) -> Outcome {
    let world = World::new();
    world.agent.no_send_back();
    let id = world.begun("build", Some(Deliverable::TasksTicked), "one")?;
    let work = World::identity("build", "one", "work", 1);
    world.tick("build/one", "one", 2, 3);
    world.settle(&id);
    world.host.advance(29 * 60);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Begun),
        "the stage short of its limit"
    );
    world.host.advance(2 * 60);
    world.settle(&id);
    let status = world.status(&id)?;
    ensure_eq!(status.stages[0].state, StageState::EndedShort, "the stage");
    let words = status.stages[0]
        .end
        .as_ref()
        .and_then(|end| end.words.clone())
        .unwrap_or_default();
    ensure!(
        words.contains(&work.to_string()),
        "the stage's words name not the agent: {words}"
    );
    ensure_eq!(closes(&world.terminal.log), 0, "agents ended");
    let told = world.engine.retry(
        &id,
        Retry::Current,
        Some("the last task is the docs".into()),
        false,
    );
    ensure!(told.refusal().is_none(), "the answer was refused: {told:?}");
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Begun),
        "the woken stage"
    );
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    world.terminal.set_state(&work, AgentState::Working);
    world.settle(&id);
    world.tick("build/one", "one", 3, 3);
    world.terminal.set_state(&work, AgentState::Waiting);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Delivered),
        "the stage"
    );
    Ok(())
}

fn s23_a_conversation_over_an_hour(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("round", None, "one")?;
    let work = World::identity("round", "one", "work", 1);
    for minute in 0..60 {
        let state = if minute % 2 == 0 {
            AgentState::Waiting
        } else {
            AgentState::Working
        };
        world.terminal.set_state(&work, state);
        world.host.advance(60);
        world.settle(&id);
        ensure_eq!(
            world.stage_state(&id, "work"),
            Some(StageState::Begun),
            "the conversation"
        );
    }
    ensure_eq!(closes(&world.terminal.log), 0, "agents ended");
    world.terminal.set_state(&work, AgentState::Waiting);
    let finished = world.engine.finish(&id, false);
    ensure!(
        finished.refusal().is_none(),
        "the finish was refused: {finished:?}"
    );
    ensure_eq!(closes(&world.terminal.log), 1, "agents ended");
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Finished),
        "the conversation"
    );
    Ok(())
}

fn lost(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    let work = World::identity("build", "one", "work", 1);
    world.terminal.kill(&work);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Lost),
        "the stage"
    );
    world.settle(&id);
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    Ok(())
}

fn working_past_its_limit(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    let work = World::identity("build", "one", "work", 1);
    world.terminal.set_state(&work, AgentState::Working);
    world.host.advance(31 * 60);
    world.settle(&id);
    let agent = world.status(&id)?.agent.ok_or("no agent")?;
    ensure!(agent.past_limit, "the agent is not reported past its limit");
    ensure_eq!(closes(&world.terminal.log), 0, "agents ended");
    // A working agent is never ended short, however long it works.
    world.host.advance(30 * 60);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Begun),
        "the stage after an hour's work"
    );
    ensure_eq!(closes(&world.terminal.log), 0, "agents ended");
    world.commit("build/one", &["work.rs"]);
    world.settle(&id);
    let agent = world.status(&id)?.agent.ok_or("no agent")?;
    ensure!(!agent.past_limit, "a head move left it past its limit");
    Ok(())
}

fn unknown_is_not_quiet(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    let work = World::identity("build", "one", "work", 1);
    world.commit("build/one", &["work.rs"]);
    world.agent.set_own_work(&work, Reading::Unknown);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Begun),
        "the stage"
    );
    ensure_eq!(closes(&world.terminal.log), 0, "agents ended");
    let status = world.status(&id)?;
    ensure!(
        status
            .cannot_read
            .iter()
            .any(|what| what.contains("own work")),
        "status names not what it cannot read: {:?}",
        status.cannot_read
    );
    Ok(())
}

fn the_six_forms(_: &()) -> Outcome {
    let forms = [
        ("commits", Deliverable::Commits),
        ("written", Deliverable::ChangeWritten),
        ("ticked", Deliverable::TasksTicked),
        ("archived", Deliverable::ChangeArchived),
        (
            "report",
            Deliverable::Report {
                path: "{{state}}/conclusion.md".into(),
            },
        ),
        (
            "committed",
            Deliverable::CommittedReport {
                path: "notes/report.md".into(),
            },
        ),
    ];
    for (name, form) in forms {
        let world = World::new();
        let id = world.begun(name, Some(form.clone()), "one")?;
        let branch = format!("{name}/one");
        world.settle(&id);
        ensure_eq!(
            world.stage_state(&id, "work"),
            Some(StageState::Begun),
            name
        );
        match form {
            Deliverable::Commits => {
                world.commit(&branch, &["work.rs"]);
            }
            Deliverable::ChangeWritten => {
                let revision = world.commit(&branch, &["plans/one/design.md"]);
                world.change.set(
                    REPOSITORY,
                    &revision,
                    "one",
                    ChangeFacts {
                        exists: true,
                        planning_complete: true,
                        ..ChangeFacts::default()
                    },
                );
            }
            Deliverable::TasksTicked => {
                world.tick(&branch, "one", 1, 1);
            }
            Deliverable::ChangeArchived => {
                let revision = world.commit(&branch, &["plans/archive/one/tasks.md"]);
                world.change.set(
                    REPOSITORY,
                    &revision,
                    "one",
                    ChangeFacts {
                        archived: true,
                        ..ChangeFacts::default()
                    },
                );
            }
            Deliverable::Report { .. } => {
                world.host.advance(1);
                world
                    .host
                    .write_file(&format!("{}/conclusion.md", world.store.folder(&id)));
            }
            Deliverable::CommittedReport { .. } => {
                world.commit(&branch, &["notes/report.md"]);
            }
            Deliverable::Claims | Deliverable::Unreadable { .. } => {}
        }
        world.settle(&id);
        ensure_eq!(
            world.stage_state(&id, "work"),
            Some(StageState::Delivered),
            name
        );
    }
    Ok(())
}

/// The words a fix's code agent stops short with once its fix is
/// committed, and its caller's answer.
const COMMITTED_ASKS: &str = "The fix is committed. Should the old flag stay as an alias?";
const COMMITTED_ANSWER: &str = "Keep it as an alias for one release.";

/// The secret of the last start of the place's stage at `index`.
fn secret_of(world: &World, id: &PlaceId, index: usize) -> Result<Secret, String> {
    world
        .held(id)
        .and_then(|held| held.stages[index].start.clone())
        .map(|start| start.secret)
        .ok_or_else(|| format!("the stage at {index} never started"))
}

/// The stage at `index` of the place as held state gives it.
fn stage_held(world: &World, id: &PlaceId, index: usize) -> Result<StageHeld, String> {
    world
        .held(id)
        .map(|held| held.stages[index].clone())
        .ok_or_else(|| "the place is gone".into())
}

/// The start `at` of the place's stage at `index`, working, stops short
/// needing an answer with `words` and ends its turn, and a settle reads
/// it.
fn asks(world: &World, id: &PlaceId, at: &Identity, index: usize, words: &str) -> Outcome {
    world.terminal.set_state(at, AgentState::Working);
    let asked = world.engine.needs(
        &at.to_string(),
        &secret_of(world, id, index)?.0,
        words,
        StopKind::NeedsAnswer,
    );
    ensure!(
        asked.refusal().is_none(),
        "the stop-short was refused: {asked:?}"
    );
    world.terminal.set_state(at, AgentState::Waiting);
    world.settle(id);
    ensure_eq!(
        world.held(id).map(|held| held.stages[index].state),
        Some(StageState::EndedShort),
        "the stage once its agent asked"
    );
    Ok(())
}

/// The caller's retry of `stage` with `words`, once the agent that asked
/// is no longer kept open, so a fresh agent takes them.
fn retried(world: &World, id: &PlaceId, stage: &str, words: &str) -> Outcome {
    world.host.advance(flume_core::KEEP_OPEN);
    let retried = world
        .engine
        .retry(id, Retry::Stage(stage.into()), Some(words.into()), false);
    ensure!(
        retried.refusal().is_none(),
        "the retry was refused: {retried:?}"
    );
    Ok(())
}

/// The fix `one`, its submissions' outcomes `plans`, whose code agent
/// commits its fix and then stops short needing an answer, its caller
/// retrying code with the answer: the head the commit reached.
fn a_fix_answered_after_its_commit(
    world: &World,
    plans: Vec<Plan>,
) -> Result<(PlaceId, Revision), String> {
    world.queue.plan_submits(plans);
    let id = fix_begun(world, "one")?;
    let first = World::identity("fix", "one", "code", 1);
    world.terminal.set_state(&first, AgentState::Working);
    let head = world.commit("fix/one", &["fix.rs"]);
    asks(world, &id, &first, 0, COMMITTED_ASKS)?;
    retried(world, &id, "code", COMMITTED_ANSWER)?;
    Ok((id, head))
}

fn an_answered_stop_short_delivers(_: &()) -> Outcome {
    let world = World::new();
    let (id, head) = a_fix_answered_after_its_commit(&world, vec![Plan::Hold])?;
    world.settle(&id);
    a_retrys_start_holds_no_ask(&world, &id)?;
    ensure_eq!(
        world.terminal.log.count("open"),
        2,
        "agents opened: the one that asked and the retry's"
    );
    let code = stage_held(&world, &id, 0)?;
    ensure_eq!(
        code.state,
        StageState::Delivered,
        "code, its retry's agent making no commit"
    );
    ensure_eq!(
        code.end.and_then(|end| end.head),
        Some(head.clone()),
        "the head code delivered at, the first start's commit"
    );
    ensure_eq!(
        code.start
            .and_then(|start| start.counts)
            .map(|counts| counts.start),
        Some(1),
        "the start the retry counted from"
    );
    ensure_eq!(code.counts, None, "code's count once it delivered");
    ensure_eq!(
        world.queue.log.of("submit"),
        vec![format!("submit fix/one {head} main at 0")],
        "the submissions"
    );
    Ok(())
}

/// The retry's start of [`an_answered_stop_short_delivers`] holds no ask:
/// a retry's prompt is no ask.
fn a_retrys_start_holds_no_ask(world: &World, id: &PlaceId) -> Outcome {
    let start = stage_held(world, id, 0)?
        .start
        .ok_or("code holds no start")?;
    ensure_eq!(
        (start.n, start.asked),
        (2, None),
        "the retry's start and the ask it holds"
    );
    Ok(())
}

/// The place `id` holds `uncommitted`, each a file git tracks that differs
/// from the head, and `untracked`, as the fake place reads it.
fn holds(world: &World, id: &PlaceId, uncommitted: &[&str], untracked: &[&str]) -> Outcome {
    let location = world.held(id).ok_or("no held state")?.place.location;
    world.place.set_holds(
        &location,
        Holds {
            uncommitted: uncommitted.iter().map(|path| (*path).to_string()).collect(),
            untracked: untracked.iter().map(|path| (*path).to_string()).collect(),
            lock: None,
        },
    );
    Ok(())
}

/// The caller's answer to the agent `at` of the place's stage at `index`,
/// handed to it kept open: the stage begun again under the same start.
fn answered_in_session(world: &World, id: &PlaceId, at: &Identity, stage: &str) -> Outcome {
    let answered = world.engine.retry(
        id,
        Retry::Stage(stage.into()),
        Some(COMMITTED_ANSWER.into()),
        false,
    );
    ensure!(
        answered.refusal().is_none(),
        "the answer was refused: {answered:?}"
    );
    let start = world
        .held(id)
        .and_then(|held| held.stages.into_iter().find(|held| held.name == stage))
        .and_then(|stage| stage.start)
        .ok_or("the stage holds no start")?;
    ensure_eq!(
        (&start.identity, start.answered),
        (at, 1),
        "the start that took the answer, and its answers"
    );
    Ok(())
}

fn an_answered_agent_that_changes_a_file(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_begun(&world, "one")?;
    let first = World::identity("fix", "one", "code", 1);
    world.terminal.set_state(&first, AgentState::Working);
    let asked_at = world.commit("fix/one", &["fix.rs"]);
    asks(&world, &id, &first, 0, COMMITTED_ASKS)?;
    answered_in_session(&world, &id, &first, "code")?;
    holds(&world, &id, &["lock.rs"], &[])?;
    world.terminal.set_state(&first, AgentState::Waiting);
    world.settle(&id);
    let code = stage_held(&world, &id, 0)?;
    ensure_eq!(
        (code.state, code.start.as_ref().map(|start| start.n)),
        (StageState::Begun, Some(1)),
        "code, answered with lock.rs changed and no commit since, and its start"
    );
    let words = stop_words(&world, &first).ok_or("the agent was not sent back")?;
    ensure!(
        words.contains("commits")
            && words.contains("since the answer it took")
            && words.contains(&asked_at.0),
        "the words name not a commit past the head at the answer, {asked_at}: {words}"
    );
    ensure!(
        words.contains("flume needs"),
        "the words name not the way to stop short: {words}"
    );
    let head = world.commit("fix/one", &["lock.rs"]);
    holds(&world, &id, &[], &[])?;
    world.settle(&id);
    let code = stage_held(&world, &id, 0)?;
    ensure_eq!(
        (code.state, code.end.and_then(|end| end.head)),
        (StageState::Delivered, Some(head)),
        "code once its agent committed lock.rs, and the head it delivered at"
    );
    Ok(())
}

fn a_report_written_before_an_answer(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun(
        "report",
        Some(Deliverable::Report {
            path: "{{state}}/notes.md".into(),
        }),
        "one",
    )?;
    let work = World::identity("report", "one", "work", 1);
    let path = format!("{}/notes.md", world.store.folder(&id));
    world.terminal.set_state(&work, AgentState::Working);
    world.host.advance(1);
    world.host.write_file(&path);
    world.host.advance(1);
    asks(
        &world,
        &id,
        &work,
        0,
        "The notes are written. Should they name each test?",
    )?;
    answered_in_session(&world, &id, &work, "work")?;
    world.terminal.set_state(&work, AgentState::Waiting);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Begun),
        "work, answered and writing nothing since"
    );
    let words = stop_words(&world, &work).ok_or("the agent was not sent back")?;
    ensure!(
        words.contains(&path) && words.contains("since the answer it took"),
        "the words name not the report since the answer: {words}"
    );
    world.host.advance(1);
    world.host.write_file(&path);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "work"),
        Some(StageState::Delivered),
        "work once its agent wrote the report again, uncommitted"
    );
    Ok(())
}

/// stage-runs' "A report in the place's own folder": the prompt's
/// `{{report}}` names the path under the place's own folder, outside the
/// place, where the stage reads its report
/// (a-steps-report-is-written-where-no-gate-reads).
fn a_report_in_the_places_own_folder(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "notes",
            false,
            vec![stage(
                "write",
                Some(Deliverable::Report {
                    path: "{{state}}/notes.md".into(),
                }),
                "write {{report}}",
            )],
        )],
    );
    launched(&world.engine.launch(&launch("notes", "one", Some("x"))))?;
    let id = World::id("notes", "one");
    let write = World::identity("notes", "one", "write", 1);
    let prompt = world.prompt(&id, &write).ok_or("no prompt was sent")?;
    let path = prompt
        .lines()
        .next()
        .and_then(|line| line.strip_prefix("write "))
        .ok_or_else(|| format!("the prompt names no report: {prompt}"))?
        .to_string();
    let location = world.held(&id).ok_or("no held state")?.place.location;
    ensure_eq!(
        path,
        format!("{}/notes.md", world.store.folder(&id)),
        "the path {{report}} names"
    );
    ensure!(
        !path.starts_with(&format!("{location}/")),
        "the report lies inside the place {location}: {path}"
    );
    world.terminal.set_state(&write, AgentState::Working);
    world.host.advance(1);
    world.host.write_file(&path);
    world.terminal.set_state(&write, AgentState::Waiting);
    world.settle(&id);
    let held = stage_held(&world, &id, 0)?;
    ensure_eq!(
        (held.state, held.end.and_then(|end| end.report)),
        (StageState::Delivered, Some(path)),
        "write once its agent wrote the report, and the report it delivered"
    );
    Ok(())
}

/// stage-runs' "A place launched before, its report inside it": a place
/// keeps its kind as its launch read it, so a held stage that delivers a
/// report inside the place, as an earlier flume launched it, reads it there
/// (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
fn a_place_launched_before_its_report_inside_it(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun(
        "notes",
        Some(Deliverable::Report {
            path: "{{state}}/notes.md".into(),
        }),
        "one",
    )?;
    // Its held state as an earlier flume launched it, its report inside
    // the place.
    let mut before = world.held(&id).ok_or("no held state")?;
    before.place.kind.stages[0].deliverables = vec![Deliverable::Report {
        path: "notes.md".into(),
    }];
    let path = format!("{}/notes.md", before.place.location);
    world.store.put(&id, before);
    let work = World::identity("notes", "one", "work", 1);
    world.terminal.set_state(&work, AgentState::Working);
    world.host.advance(1);
    world.host.write_file(&path);
    world.terminal.set_state(&work, AgentState::Waiting);
    world.settle(&id);
    let held = stage_held(&world, &id, 0)?;
    ensure_eq!(
        (held.state, held.end.and_then(|end| end.report)),
        (StageState::Delivered, Some(path)),
        "work once its agent wrote notes.md in the place, and the report it delivered"
    );
    Ok(())
}

fn a_tracked_file_left_changed(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_begun(&world, "one")?;
    let code = World::identity("fix", "one", "code", 1);
    let head = world.commit("fix/one", &["fix.rs"]);
    holds(&world, &id, &["lock.rs"], &[])?;
    world.terminal.set_state(&code, AgentState::Waiting);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code, committed with lock.rs changed"
    );
    let words = stop_words(&world, &code).ok_or("the agent was not sent back")?;
    ensure!(
        words.contains("lock.rs") && words.contains("commit or restore"),
        "the words name not lock.rs to commit or restore: {words}"
    );
    holds(&world, &id, &[], &[])?;
    world.settle(&id);
    let held = stage_held(&world, &id, 0)?;
    ensure_eq!(
        (held.state, held.end.and_then(|end| end.head)),
        (StageState::Delivered, Some(head)),
        "code once the place holds nothing uncommitted, and the head it delivered at"
    );
    // An untracked file holds nothing.
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_begun(&world, "two")?;
    let head = world.commit("fix/two", &["fix.rs"]);
    holds(&world, &id, &[], &["notes.txt"])?;
    world.settle(&id);
    let held = stage_held(&world, &id, 0)?;
    ensure_eq!(
        (held.state, held.end.and_then(|end| end.head)),
        (StageState::Delivered, Some(head)),
        "code, committed with notes.txt untracked, and the head it delivered at"
    );
    Ok(())
}

fn a_change_written_with_a_tracked_file_changed(_: &()) -> Outcome {
    let world = World::new();
    let id = construct_begun(&world, "one")?;
    write_change(&world, "one");
    holds(&world, &id, &["README.md"], &[])?;
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "construct"),
        Some(StageState::Delivered),
        "construct, its change written and README.md changed"
    );
    Ok(())
}

fn a_delivered_stages_retry_starts_afresh(_: &()) -> Outcome {
    let world = World::new();
    world.has_wait("change", &["code"]);
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )?;
    let id = World::id("change", "plan");
    world.settle(&id);
    write_change(&world, "plan");
    world.settle(&id);
    let construct = stage_held(&world, &id, 0)?;
    ensure_eq!(construct.state, StageState::Delivered, "construct");
    ensure_eq!(
        construct.counts,
        None,
        "construct's count once it delivered"
    );
    let retried = world.engine.retry(
        &id,
        Retry::Stage("construct".into()),
        Some("Weigh the log beside the queue.".into()),
        false,
    );
    ensure!(
        retried.refusal().is_none(),
        "the retry was refused: {retried:?}"
    );
    world.settle(&id);
    let again = World::identity("change", "plan", "construct", 2);
    let construct = stage_held(&world, &id, 0)?;
    ensure_eq!(
        construct.state,
        StageState::Begun,
        "construct's retry, its agent making no commit"
    );
    ensure_eq!(
        construct.start.and_then(|start| start.counts),
        None,
        "the retry's start counts from itself"
    );
    ensure_eq!(
        construct.counts.map(|counts| counts.start),
        Some(2),
        "construct's count, begun at its retry"
    );
    let words = stop_words(&world, &again).ok_or("the agent was not sent back")?;
    ensure!(
        words.contains("change written") && words.contains("since the stage started"),
        "the words name not the change it lacks: {words}"
    );
    Ok(())
}

fn a_stage_written_before_counts_from_its_next_start(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let id = fix_begun(&world, "one")?;
    let first = World::identity("fix", "one", "code", 1);
    world.terminal.set_state(&first, AgentState::Working);
    world.commit("fix/one", &["fix.rs"]);
    asks(&world, &id, &first, 0, COMMITTED_ASKS)?;
    // The document as a flume before stages kept their count wrote it.
    let read = world.store.versioned(&id).ok_or("no held state")?;
    let mut json = serde_json::to_value(&read.state).map_err(|error| error.to_string())?;
    let code = &mut json["stages"][0];
    code.as_object_mut().ok_or("a stage")?.remove("counts");
    code["start"]
        .as_object_mut()
        .ok_or("a start")?
        .remove("counts");
    let before: HeldState = serde_json::from_value(json).map_err(|error| error.to_string())?;
    ensure_eq!(before.stages[0].counts, None, "code's count written before");
    ensure!(
        matches!(
            world.store.write(&id, Some(read.version), Some(&before)),
            Written::Written { .. }
        ),
        "the earlier held state was not written"
    );
    retried(&world, &id, "code", COMMITTED_ANSWER)?;
    world.settle(&id);
    let code = stage_held(&world, &id, 0)?;
    ensure_eq!(
        code.state,
        StageState::Begun,
        "code, counting from the retry's start"
    );
    ensure_eq!(
        (
            code.counts.map(|counts| counts.start),
            code.start.and_then(|start| start.counts)
        ),
        (Some(2), None),
        "code's count and its retry's"
    );
    let second = World::identity("fix", "one", "code", 2);
    let words = stop_words(&world, &second).ok_or("the agent was not sent back")?;
    ensure!(
        words.contains("commits"),
        "the words name not commits: {words}"
    );
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions");
    Ok(())
}

fn a_fix_round_counts_only_what_follows(_: &()) -> Outcome {
    let world = World::new();
    let failed = "check test-x failed";
    let (id, head) =
        a_fix_answered_after_its_commit(&world, vec![Plan::Fail(failed.into()), Plan::Hold])?;
    world.settle(&id);
    let round = World::identity("fix", "one", "code", 3);
    let prompt = world
        .prompt(&id, &round)
        .ok_or("the fix round did not start code")?;
    ensure!(prompt.contains(failed), "{failed} is not in {prompt}");
    world.settle(&id);
    let code = stage_held(&world, &id, 0)?;
    ensure_eq!(
        code.state,
        StageState::Begun,
        "code, the fix round's agent making no commit"
    );
    ensure_eq!(
        (
            code.counts.map(|counts| (counts.start, counts.head)),
            code.start.and_then(|start| start.counts)
        ),
        (Some((3, head.clone())), None),
        "code's count, begun afresh at the fix round"
    );
    let words = stop_words(&world, &round).ok_or("the agent was not sent back")?;
    ensure!(
        words.contains("commits"),
        "the words name not the commit it lacks: {words}"
    );
    asks(
        &world,
        &id,
        &round,
        0,
        "test-x fails on the base too; the fix stands. Submit it again?",
    )?;
    let opened = world.terminal.log.count("open");
    let retried = world.engine.retry(&id, Retry::Submission, None, false);
    ensure!(
        retried.refusal().is_none(),
        "the retry of the submission was refused: {retried:?}"
    );
    let submitted = format!("submit fix/one {head} main at 0");
    ensure_eq!(
        world.queue.log.of("submit"),
        vec![submitted.clone(), submitted],
        "the submissions, each at the head the first start's commit reached"
    );
    ensure_eq!(
        world.terminal.log.count("open"),
        opened,
        "agents opened by the retry of the submission"
    );
    Ok(())
}

fn the_start_after_a_spent_account(_: &()) -> Outcome {
    let world = World::new();
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("work-1", None), account("work-2", None)],
    );
    world.host.set_host_pool(Some("work"));
    world.queue.plan_submits(vec![Plan::Hold]);
    // A stage that makes a preview besides its commits, so the spent
    // agent's commit alone does not deliver it.
    let mut code = stage(
        "code",
        Some(Deliverable::Commits),
        "{{brief}}\n\nRecord what you made at {{made}}.",
    );
    code.makes = vec!["preview".into()];
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("spike", true, vec![code])]);
    launched(&world.engine.launch(&launch("spike", "one", Some("try it"))))?;
    let id = World::id("spike", "one");
    world.settle(&id);
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-1"),
        "code's first start"
    );
    let head = world.commit("spike/one", &["spike.rs"]);
    world.agent.set_spent(
        &World::identity("spike", "one", "code", 1),
        Spent::Yes {
            until: Some(world.host.now() + 3600),
            words: "a usage limit this test writes".into(),
        },
    );
    world.settle(&id);
    world.settle(&id);
    let code = stage_held(&world, &id, 0)?;
    let next = code.start.ok_or("code never started")?;
    ensure_eq!(
        (next.n, !next.exited(), code.state),
        (2, true, StageState::Begun),
        "code's next start"
    );
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-2"),
        "the account of code's next start"
    );
    // The next agent records the preview the spent agent committed, and
    // makes no commit.
    let line = format!(
        r#"{{"name":"preview","what":"preview","branch":"spike/one","revision":"{}"}}"#,
        head.0
    );
    world.store.record_made(&id, &line);
    world.settle(&id);
    let code = stage_held(&world, &id, 0)?;
    ensure_eq!(
        code.state,
        StageState::Delivered,
        "code, its next agent making no commit"
    );
    ensure_eq!(
        code.end.and_then(|end| end.head),
        Some(head.clone()),
        "the head code delivered at, the spent agent's commit"
    );
    ensure_eq!(
        code.start
            .and_then(|start| start.counts)
            .map(|counts| counts.start),
        Some(1),
        "the start code's next start counted from"
    );
    ensure_eq!(
        world.queue.log.of("submit"),
        vec![format!("submit spike/one {head} main at 0")],
        "the submissions"
    );
    Ok(())
}

fn a_report_an_earlier_start_wrote(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun(
        "notes",
        Some(Deliverable::Report {
            path: "{{state}}/conclusion.md".into(),
        }),
        "one",
    )?;
    let first = World::identity("notes", "one", "work", 1);
    world.terminal.set_state(&first, AgentState::Working);
    world.host.advance(1);
    let report = format!("{}/conclusion.md", world.store.folder(&id));
    world.host.write_file(&report);
    asks(
        &world,
        &id,
        &first,
        0,
        "The report is written. Should it weigh the old queue too?",
    )?;
    retried(&world, &id, "work", "Leave the old queue out.")?;
    world.settle(&id);
    ensure_eq!(
        world.terminal.log.count("open"),
        2,
        "agents opened: the one that asked and the retry's"
    );
    let work = stage_held(&world, &id, 0)?;
    ensure_eq!(
        work.state,
        StageState::Delivered,
        "the stage, its retry's agent leaving the report as it stands"
    );
    ensure_eq!(
        work.end.and_then(|end| end.report),
        Some(report),
        "the report it delivered"
    );
    Ok(())
}

fn a_retry_of_construct_leaves_codes_count(_: &()) -> Outcome {
    let world = World::new();
    let id = construct_begun(&world, "plan")?;
    write_change(&world, "plan");
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    let code = World::identity("change", "plan", "code", 1);
    world.terminal.set_state(&code, AgentState::Working);
    world.tick("change/plan", "plan", 1, 1);
    asks(
        &world,
        &id,
        &code,
        1,
        "Every task is ticked. Should the design say why the log was left out?",
    )?;
    retried(&world, &id, "construct", "Yes: say why in the design.")?;
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "construct"),
        Some(StageState::Begun),
        "construct's retry"
    );
    ensure_eq!(
        stage_held(&world, &id, 1)?
            .counts
            .map(|counts| counts.start),
        Some(1),
        "code's count while construct runs again"
    );
    // Construct's agent commits a change to the design, every task left
    // ticked, and delivers.
    let revision = world.commit("change/plan", &["plans/plan/design.md"]);
    world.change.set(
        REPOSITORY,
        &revision,
        "plan",
        ChangeFacts {
            exists: true,
            planning_complete: true,
            tasks: vec![Task {
                text: "1.1 do it".into(),
                ticked: true,
                group: None,
            }],
            archived: false,
            groups: vec![],
        },
    );
    world.settle(&id);
    world.settle(&id);
    let code = stage_held(&world, &id, 1)?;
    ensure_eq!(
        code.state,
        StageState::Delivered,
        "code, its next agent making no commit"
    );
    ensure_eq!(
        code.start
            .as_ref()
            .map(|start| (start.n, start.counts.as_ref().map(|counts| counts.start))),
        Some((2, Some(1))),
        "code's next start and the start it counted from"
    );
    ensure_eq!(
        code.end.and_then(|end| end.head),
        Some(revision),
        "the head code delivered at"
    );
    ensure!(
        world
            .stage_state(&id, "verify")
            .is_some_and(StageState::running),
        "verify did not start"
    );
    Ok(())
}

fn s4_a_construct_stops_short(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("change", "plan");
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("one of two designs"))),
    )?;
    world.settle(&id);
    let construct = World::identity("change", "plan", "construct", 1);
    let secret = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?
        .secret;
    let words = "Which design does the brief mean: the queue,\nor the log? Both fit.";
    let answer = world.engine.needs(
        &construct.to_string(),
        &secret.0,
        words,
        StopKind::NeedsAnswer,
    );
    ensure!(
        answer.refusal().is_none(),
        "the stop-short was refused: {answer:?}"
    );
    world.settle(&id);
    let status = world.status(&id)?;
    ensure_eq!(status.stages[0].state, StageState::EndedShort, "construct");
    ensure_eq!(status.stages[1].state, StageState::NotReached, "code");
    ensure_eq!(
        status.stages[0].end.clone().and_then(|end| end.words),
        Some(words.to_string()),
        "the words status gives"
    );
    ensure_eq!(
        status.stages[0].end.clone().and_then(|end| end.needs),
        Some(StopKind::NeedsAnswer),
        "the kind of stop-short status gives"
    );
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    Ok(())
}

fn another_starts_secret(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    let first = World::identity("build", "one", "work", 1);
    let old = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?
        .secret;
    world.terminal.kill(&first);
    world.settle(&id);
    ensure!(
        world
            .engine
            .retry(&id, Retry::Current, None, false)
            .refusal()
            .is_none(),
        "the retry was refused"
    );
    let second = World::identity("build", "one", "work", 2);
    let new = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?
        .secret;
    refused(
        &world
            .engine
            .needs(&second.to_string(), &old.0, "stop", StopKind::NeedsAnswer),
    )?;
    refused(
        &world
            .engine
            .needs(&first.to_string(), &old.0, "stop", StopKind::FoundWork),
    )?;
    ensure!(
        world
            .stage_state(&id, "work")
            .is_some_and(StageState::running),
        "a refused stop-short ended the stage"
    );
    ensure!(
        world
            .engine
            .needs(&second.to_string(), &new.0, "stop", StopKind::NeedsAnswer)
            .refusal()
            .is_none(),
        "the current start's stop-short was refused"
    );
    Ok(())
}

/// The roles acme declares, each with its words of what it answers.
const ROLES: [(&str, &str); 4] = [
    ("east/design", "a decision the design has not made"),
    ("east/ops", "a reading of east's live systems"),
    ("east/planner", "the work's scope and order"),
    ("west/ops", "a reading of west's live systems"),
];

/// The words that open the list of roles a stop-short may name.
const LISTED: &str = "Where your words are for one of these roles";

/// The scratch host declares the streams `east` and `west`, and acme,
/// its kind `turn` locked, declares a run of it for each of [`ROLES`]
/// with its words.
pub fn east_and_west(world: &World) {
    let run = |answers: &str| RoleRun {
        answers: Some(answers.into()),
        ..super::role_waking::planner_run(None, None)
    };
    super::role_waking::configure_at(
        world,
        "west/ops",
        "Answer what is pending for you.",
        run(ROLES[3].1),
    );
    world.host.set_stream("east", Some(Stream::default()));
    for (address, answers) in ROLES {
        world.host.set_role(address, Some(run(answers)));
    }
}

/// The prompt the place's first stage started with, and the addresses
/// its start recorded a stop-short may name.
fn first_start(world: &World, id: &PlaceId) -> Result<(String, Vec<String>), String> {
    let start = world
        .held(id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?;
    Ok((start.prompt.text, start.may_name))
}

/// Where each of `names`, as a list's line gives it with its words,
/// stands in `text`, in order, or the first that is not there.
fn listed_in_order(text: &str, names: &[(&str, &str)]) -> Outcome {
    let mut from = text.find(LISTED).ok_or("no roles are listed")?;
    for (name, words) in names {
        let line = format!("- `{name}`: {words}");
        let at = text[from..]
            .find(&line)
            .ok_or_else(|| format!("{line} is not listed after the last in {text}"))?;
        from += at + line.len();
    }
    Ok(())
}

/// A place of the stream's work: a fix in `east` naming `east/planner`
/// lists `design`, `ops` and `planner` by the role alone, then `west/ops`
/// whole, each with its words, last in its prompt, after the way to stop
/// short. Its start records the four addresses whole
/// (each-prompt-gives-its-agent-the-one-way-to-stop-short).
fn the_roles_a_place_may_name(_: &()) -> Outcome {
    let world = World::new();
    east_and_west(&world);
    let mut fix = launch("fix", "one", Some("mend it"));
    fix.stream = Some("east".into());
    fix.recipients = vec!["east/planner".into()];
    launched(&world.engine.launch(&fix))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    let (text, may_name) = first_start(&world, &id)?;
    listed_in_order(
        &text,
        &[
            ("design", ROLES[0].1),
            ("ops", ROLES[1].1),
            ("planner", ROLES[2].1),
            ("west/ops", ROLES[3].1),
        ],
    )?;
    let way = flume_core::way_to_stop_short(
        world.agent.as_ref(),
        &World::identity("fix", "one", "code", 1),
    );
    let (at_way, at_list) = (
        text.find(&way).ok_or("no way to stop short")?,
        text.find(LISTED).ok_or("no list")?,
    );
    ensure!(at_way < at_list, "the list stands before the way: {text}");
    ensure!(
        text.trim_end().ends_with(ROLES[3].1),
        "the list is not the prompt's last part: {text}"
    );
    ensure!(
        text.contains(&world.agent.stop_short_to()),
        "the list does not say how to name a role: {text}"
    );
    ensure_eq!(
        may_name,
        vec![
            "east/design".to_string(),
            "east/ops".into(),
            "east/planner".into(),
            "west/ops".into()
        ],
        "the addresses the start may name"
    );
    let rendered = match world.engine.prompt(&id, "code") {
        Answer::Prompt { text, .. } => text,
        other => return Err(format!("prompt answered {other:?}")),
    };
    listed_in_order(
        &rendered,
        &[("design", ROLES[0].1), ("west/ops", ROLES[3].1)],
    )
}

/// A role's own run: the run of `east/ops`, woken, lists `design` and
/// `planner`, then `west/ops`, and not `ops`.
fn a_roles_own_run_lists_the_others(_: &()) -> Outcome {
    let world = World::new();
    east_and_west(&world);
    ensure!(
        world.engine.wake("east/ops").refusal().is_none(),
        "the wake of east/ops was refused"
    );
    let id = World::id("turn", "east-ops");
    world.settle(&id);
    let (text, may_name) = first_start(&world, &id)?;
    listed_in_order(
        &text,
        &[
            ("design", ROLES[0].1),
            ("planner", ROLES[2].1),
            ("west/ops", ROLES[3].1),
        ],
    )?;
    ensure!(
        !text.contains("- `ops`"),
        "the run lists its own role: {text}"
    );
    ensure_eq!(
        may_name,
        vec![
            "east/design".to_string(),
            "east/planner".into(),
            "west/ops".into()
        ],
        "the addresses the run may name"
    );
    Ok(())
}

/// No roles: a fix whose recipient is the caller's pane, where the one
/// role a source declares gives no words of what it answers, lists no
/// role, and its start records none.
fn no_roles_listed(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_role(
        "default/reviewer",
        Some(super::role_waking::planner_run(None, None)),
    );
    launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    let (text, may_name) = first_start(&world, &id)?;
    ensure!(!text.contains(LISTED), "roles are listed: {text}");
    ensure!(
        !text.contains("reviewer"),
        "a role with no words is named: {text}"
    );
    ensure_eq!(may_name, Vec::<String>::new(), "the addresses it may name");
    Ok(())
}

/// A change's construct: its way to stop short says the agent asks by it
/// alone and writes no card and no message to a person, with roles listed
/// or none (flume-tells-no-person-anything-by-itself).
fn the_one_way_to_ask(_: &()) -> Outcome {
    for listed in [false, true] {
        let world = World::new();
        let mut change = launch("change", "plan", Some("one of two designs"));
        if listed {
            east_and_west(&world);
            change.stream = Some("east".into());
            change.recipients = vec!["east/planner".into()];
        }
        launched(&world.engine.launch(&change))?;
        let id = World::id("change", "plan");
        world.settle(&id);
        let (text, _) = first_start(&world, &id)?;
        ensure!(
            text.contains(flume_core::ONE_WAY_TO_ASK),
            "the construct is not told it asks by stopping short alone ({}): {text}",
            if listed { "roles listed" } else { "no roles" }
        );
        ensure!(
            flume_core::ONE_WAY_TO_ASK.contains("no card and no message to a person"),
            "the words do not say it writes no card and no message"
        );
        ensure_eq!(text.contains(LISTED), listed, "the roles listed");
    }
    Ok(())
}

/// A change `plan` launched in `east` for `east/operator`, standing
/// behind the stream, under [`east_and_west`]'s roles, and begun: the
/// place, and its construct's identity and secret.
fn construct_in_east(world: &World) -> Result<(PlaceId, String, String), String> {
    construct_in_east_kept(world, None)
}

/// As [`construct_in_east`], construct's agent kept open for an answer
/// for the launch's `keep_open` where one is given.
pub fn construct_in_east_kept(
    world: &World,
    keep_open: Option<&str>,
) -> Result<(PlaceId, String, String), String> {
    east_and_west(world);
    world.host.set_role(
        "east/operator",
        Some(RoleRun {
            answerer: true,
            ..super::role_waking::planner_run(None, None)
        }),
    );
    let mut change = launch("change", "plan", Some("one of two designs"));
    change.stream = Some("east".into());
    change.recipients = vec!["east/operator".into()];
    if let Some(keep_open) = keep_open {
        change.settings.insert(
            "construct".into(),
            super::agent_settings::kept_open(keep_open),
        );
    }
    launched(&world.engine.launch(&change))?;
    let id = World::id("change", "plan");
    world.settle(&id);
    let start = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?;
    Ok((id, start.identity.to_string(), start.secret.0))
}

/// The recipients the place's newest end stands pending for.
fn pending_for(world: &World, id: &PlaceId) -> Result<Vec<String>, String> {
    let held = world.held(id).ok_or("no place")?;
    let end = held.ends.last().ok_or("no end")?;
    Ok(end.pending(&held.place, &world.owing()))
}

/// The places of every role's run on the host, each with its stream.
fn role_runs(world: &World) -> Vec<(String, String)> {
    world
        .store
        .places()
        .into_iter()
        .filter_map(|id| world.held(&id))
        .filter_map(|held| held.role.clone().map(|role| (role, held.place.stream.name)))
        .collect()
}

/// A question for its own stream's ops: the construct of a place in
/// `east`, whose recipient is `east/operator`, stops short naming `ops`.
/// The stage ends short, its end stands pending for `east/ops` alone,
/// status gives that address, the settle wakes `east/ops`, and no run of
/// `east/operator` is launched.
fn a_question_for_its_own_streams_ops(_: &()) -> Outcome {
    let world = World::new();
    let (id, construct, secret) = construct_in_east(&world)?;
    let words = "Which queue does east run in production?";
    let answer = world.engine.needs_to(
        &construct,
        &secret,
        words,
        StopKind::NeedsAnswer,
        Some("ops"),
    );
    ensure!(
        answer.refusal().is_none(),
        "the stop-short was refused: {answer:?}"
    );
    ensure_eq!(
        world.stage_state(&id, "construct"),
        Some(StageState::EndedShort),
        "construct"
    );
    ensure_eq!(
        pending_for(&world, &id)?,
        vec!["east/ops".to_string()],
        "the end's recipients"
    );
    let status = world.status(&id)?;
    ensure_eq!(
        status.stages[0].end.clone().and_then(|end| end.addressee),
        Some("east/ops".to_string()),
        "the address status gives"
    );
    world.settle(&id);
    ensure_eq!(
        role_runs(&world),
        vec![("east/ops".to_string(), "east".to_string())],
        "the runs woken"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::NotReached),
        "code"
    );
    Ok(())
}

/// A question for another stream's role: the construct of a place in
/// `east` stops short naming `west/ops`, which its list gave. Its end
/// stands pending for `west/ops` alone, and the settle wakes `west/ops`,
/// whose run runs in `west`.
fn a_question_for_another_streams_role(_: &()) -> Outcome {
    let world = World::new();
    let (id, construct, secret) = construct_in_east(&world)?;
    let answer = world.engine.needs_to(
        &construct,
        &secret,
        "Is west's queue on 2.4?",
        StopKind::NeedsAnswer,
        Some("west/ops"),
    );
    ensure!(
        answer.refusal().is_none(),
        "the stop-short was refused: {answer:?}"
    );
    ensure_eq!(
        pending_for(&world, &id)?,
        vec!["west/ops".to_string()],
        "the end's recipients"
    );
    world.settle(&id);
    ensure_eq!(
        role_runs(&world),
        vec![("west/ops".to_string(), "west".to_string())],
        "the runs woken"
    );
    Ok(())
}

/// A name outside the list: a stop-short naming `south/ops` or
/// `reviewer`, neither listed, is refused naming the roles and addresses
/// it may name, and the stage goes on. One naming `ops` where its prompt
/// listed no role is refused saying so.
fn a_name_outside_the_list(_: &()) -> Outcome {
    let world = World::new();
    let (id, construct, secret) = construct_in_east(&world)?;
    for name in ["south/ops", "reviewer"] {
        let reason = refused(&world.engine.needs_to(
            &construct,
            &secret,
            "who?",
            StopKind::NeedsAnswer,
            Some(name),
        ))?;
        for listed in ["`design`", "`ops`", "`planner`", "`west/ops`", name] {
            ensure!(
                reason.contains(listed),
                "the refusal of {name} does not name {listed}: {reason}"
            );
        }
        ensure!(
            world
                .stage_state(&id, "construct")
                .is_some_and(StageState::running),
            "a refused stop-short naming {name} ended the stage"
        );
    }
    let bare = World::new();
    launched(&bare.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    let fix = World::id("fix", "one");
    bare.settle(&fix);
    let start = bare
        .held(&fix)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?;
    let reason = refused(&bare.engine.needs_to(
        &start.identity.to_string(),
        &start.secret.0,
        "who?",
        StopKind::NeedsAnswer,
        Some("ops"),
    ))?;
    ensure!(
        reason.contains("listed no role"),
        "the refusal where none was listed: {reason}"
    );
    ensure!(
        bare.stage_state(&fix, "code")
            .is_some_and(StageState::running),
        "a refused stop-short ended the fix's stage"
    );
    Ok(())
}

/// No address named: the construct stops short naming none, and its end
/// stands pending for the place's recipient, `east/operator`, as before.
fn no_address_named(_: &()) -> Outcome {
    let world = World::new();
    let (id, construct, secret) = construct_in_east(&world)?;
    let answer = world
        .engine
        .needs(&construct, &secret, "which design?", StopKind::NeedsAnswer);
    ensure!(
        answer.refusal().is_none(),
        "the stop-short was refused: {answer:?}"
    );
    ensure_eq!(
        pending_for(&world, &id)?,
        vec!["east/operator".to_string()],
        "the end's recipients"
    );
    ensure_eq!(
        world.status(&id)?.stages[0]
            .end
            .clone()
            .and_then(|end| end.addressee),
        None,
        "the address status gives"
    );
    Ok(())
}

fn stop_words(world: &World, identity: &Identity) -> Option<String> {
    match world.engine.stop_check(&identity.to_string()) {
        Answer::StopCheck { words } => words,
        _ => None,
    }
}

fn s24_sent_back(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    let fix = launch("fix", "one", Some("x"));
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    launched(&world.engine.launch(&fix))?;
    world.settle(&id);
    let code = World::identity("fix", "one", "code", 1);
    let words = stop_words(&world, &code).ok_or("the agent was not sent back")?;
    ensure!(
        words.contains("commits"),
        "the words name not commits: {words}"
    );
    ensure!(
        words.contains("flume needs"),
        "the words name not the way to stop short: {words}"
    );
    world.commit("fix/one", &["fix.rs"]);
    ensure_eq!(
        stop_words(&world, &code),
        None,
        "the stop check once delivered"
    );
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Delivered),
        "the code stage"
    );
    Ok(())
}

fn not_going_quiet(_: &()) -> Outcome {
    let world = World::new();
    world.begun("build", Some(Deliverable::Commits), "one")?;
    let work = World::identity("build", "one", "work", 1);
    world.agent.set_own_work(&work, Reading::Yes);
    ensure_eq!(
        stop_words(&world, &work),
        None,
        "the stop check with own work"
    );
    world.agent.set_own_work(&work, Reading::No);
    world.agent.set_asking(&work, Reading::Yes);
    ensure_eq!(
        stop_words(&world, &work),
        None,
        "the stop check with a question open"
    );
    world.agent.set_asking(&work, Reading::No);
    ensure!(
        stop_words(&world, &work).is_some(),
        "an agent with nothing made was not sent back"
    );
    let other = World::new();
    other.begun("round", None, "one")?;
    let round = World::identity("round", "one", "work", 1);
    ensure_eq!(
        stop_words(&other, &round),
        None,
        "the stop check of a conversation"
    );
    Ok(())
}

fn s25_an_agent_tries_to_submit(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&id);
    let code = World::identity("fix", "one", "code", 1);
    world
        .agent
        .refuse_act(&code, "a submission of fix/one to the merge queue");
    world.settle(&id);
    let status = world.status(&id)?;
    ensure!(
        status
            .refused_acts
            .iter()
            .any(|act| act.contains("submission")),
        "status reports no refusal: {:?}",
        status.refused_acts
    );
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions");
    ensure_eq!(status.stages[0].state, StageState::Begun, "the code stage");
    Ok(())
}

fn a_hibernating_conversation_over_a_day(_: &()) -> Outcome {
    let world = World::new();
    let id = world.researching(launch("research", "one", Some("weigh it")))?;
    let talk = World::identity("research", "one", "talk", 1);
    if let Some(reason) = world.engine().hibernate(&id, false).refusal() {
        return Err(format!("the hibernate was refused: {reason}"));
    }
    world.terminal.kill(&talk);
    let asked = |world: &World| {
        world
            .terminal
            .log
            .calls()
            .into_iter()
            .filter(|call| call.contains(&talk.to_string()))
            .count()
    };
    let before = asked(&world);
    for _ in 0..24 {
        world.host.advance(60 * 60);
        world.settle(&id);
        ensure_eq!(
            world.stage_state(&id, "talk"),
            Some(StageState::Hibernating),
            "talk at each settle"
        );
        ensure!(
            world.status(&id)?.waiting_on.is_none(),
            "a hibernating talk waits on its caller"
        );
    }
    ensure_eq!(asked(&world), before, "calls on talk's agent over the day");
    Ok(())
}

fn a_hibernating_code_stage(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(1));
    let id = world.patching("one")?;
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    let two = World::id("fix", "two");
    world.settle(&two);
    ensure_eq!(
        world.stage_state(&two, "code"),
        Some(StageState::WaitingForRoom),
        "two's code while one's code runs"
    );
    if let Some(reason) = world.engine().hibernate(&id, false).refusal() {
        return Err(format!("the hibernate was refused: {reason}"));
    }
    for _ in 0..4 {
        world.host.advance(flume_core::QUIET_LIMIT);
        world.settle(&id);
        let code = world.held(&id).ok_or("no held state")?.stages.remove(0);
        ensure_eq!(
            (code.state, code.end.is_none()),
            (StageState::Hibernating, true),
            "one's code at each settle past its quiet limit"
        );
    }
    ensure!(
        world
            .stage_state(&two, "code")
            .is_some_and(StageState::running),
        "two's code did not start in the room one's code freed: {:?}",
        world.stage_state(&two, "code")
    );
    Ok(())
}

/// stage-runs' "A second run beside the place's one": a place of two
/// stages, `a` then `b`, left with `b` waiting for room beside its current
/// `a`, as a flume before the rule could leave one. Once room frees, `a`
/// starts alone; `b`'s start is refused, its wait ended and its words gone
/// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
fn a_second_wait_beside_the_places_run(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "ab",
            false,
            vec![
                stage("a", Some(Deliverable::Commits), "A."),
                stage("b", Some(Deliverable::Commits), "B. {{words}}"),
            ],
        )],
    );
    world.host.set_bound(Some(0));
    launched(&world.engine.launch(&launch("ab", "one", Some("x"))))?;
    let id = World::id("ab", "one");
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "a"),
        Some(StageState::WaitingForRoom),
        "a on a full host"
    );
    let mut held = world.held(&id).ok_or("the place holds no state")?;
    held.stages[1].state = StageState::WaitingForRoom;
    // Ahead of a in the queue, so its start is asked first.
    held.stages[1].room = Some(RoomWait {
        order: 0,
        words: Some("Stale words.".into()),
        ..RoomWait::default()
    });
    world.seed(&id, held);
    world.host.set_bound(None);
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    let held = world.held(&id).ok_or("the place holds no state")?;
    ensure!(
        held.stages[0]
            .start
            .as_ref()
            .is_some_and(|start| !start.exited()),
        "a did not start: {:?}",
        held.stages[0].state
    );
    ensure_eq!(
        (held.stages[1].state, held.stages[1].room.clone()),
        (StageState::NotReached, None),
        "b once a started"
    );
    ensure_eq!(held.current, Some(0), "the current stage");
    Ok(())
}
