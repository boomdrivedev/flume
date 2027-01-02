//! The amendments of a unit's words: each kept with the unit's place in the
//! order that they came, given to each agent of the unit, and had by one
//! before the unit is submitted
//! (an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session,
//! a-changed-claim-reaches-work-in-flight-as-an-amendment).

use super::agent_settings::opened;
use super::base_places::spring;
use super::command_stages::{command_stage, MOVE};
use super::hibernation::{patch_code, stage_of, start_now, taken};
use super::role_waking::{asks, configure, fix_for, planner_id, planner_run};
use super::selected::{AMENDMENT_KEPT, AMENDMENT_RECEIVED};
use super::settling::deliver_fix;
use super::statecharts::{at, one, one_stage, settles, stops_short, ON_PASSED};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::amendments::{Amended, AmendmentAnswer, AwaitedBy, NotKept, Unanswered, WorkEnded};
use flume_core::{Answer, CollectedMessage, Retry, AMENDED};
use flume_fakes::{FakeAgent, Plan};
use flume_seams::*;

/// Every scenario of the amendments.
pub fn scenarios() -> Vec<Scenario<()>> {
    [
        kept(),
        running(),
        confirmed(),
        sessions(),
        delivered_waits(),
        later(),
        resumed(),
        resumes_nothing(),
        submission(),
        queue(),
        run_over(),
        status_of(),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// What a place keeps, and what it answers.
pub fn kept() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "amendments: two amendments are kept in the order that they came",
            cites: &["7", "102"],
            run: two_in_their_order,
        },
        Scenario {
            name: "amendments: the same amendment again gets the answer that it got",
            cites: &["7", "102"],
            run: the_same_again,
        },
        Scenario {
            name: "amendments: a place that landed or ended refuses one",
            cites: &["63", "102"],
            run: work_that_is_over,
        },
        Scenario {
            name: "amendments: a place that runs no agent of a unit refuses one",
            cites: &["7", "102"],
            run: a_place_of_no_unit,
        },
        Scenario {
            name: "amendments: one that follows an amendment never kept is not kept",
            cites: &["7", "102"],
            run: one_that_follows_none_kept,
        },
        Scenario {
            name: "amendments: a store that does not take the events keeps none",
            cites: &["102", "103"],
            run: a_store_that_is_behind,
        },
    ]
}

/// What a running agent gets.
pub fn running() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "amendments: a running agent gets it as a message at the end of its session",
            cites: &["43", "53", "54"],
            run: a_running_agent,
        },
        Scenario {
            name: "amendments: a running agent gets two in their order",
            cites: &["43", "54"],
            run: two_of_a_running_agent,
        },
        Scenario {
            name: "amendments: the longest amendment reaches a running agent whole",
            cites: &["43", "53"],
            run: the_longest,
        },
        Scenario {
            name: "amendments: words that name a path reach each agent as they were written",
            cites: &["43", "218"],
            run: words_with_a_path,
        },
        Scenario {
            name: "amendments: the same amendment again writes nothing",
            cites: &["7", "102"],
            run: writes_nothing_again,
        },
    ]
}

/// When an agent has an amendment.
pub fn confirmed() -> Vec<Scenario<()>> {
    vec![Scenario {
        name: "amendments: a message read and not confirmed gives the agent nothing",
        cites: &["43", "102"],
        run: read_and_not_confirmed,
    }]
}

/// What each agent of a place of several gets.
pub fn sessions() -> Vec<Scenario<()>> {
    vec![Scenario {
        name: "amendments: each of two sessions gets it",
        cites: &["43", "54"],
        run: each_of_two_sessions,
    }]
}

/// How long a delivered stage waits.
pub fn delivered_waits() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "amendments: a delivered stage waits for its agent to confirm one",
            cites: &["40", "43"],
            run: a_delivered_stage_waits,
        },
        Scenario {
            name: "amendments: a delivered stage waits no longer than its quiet limit",
            cites: &["40", "43"],
            run: waits_no_longer,
        },
    ]
}

/// What each agent that starts later gets.
pub fn later() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "amendments: two amendments of work that waits for room are in its first agent's prompt",
            cites: &["28", "102"],
            run: while_it_waits_for_room,
        },
        Scenario {
            name: "amendments: a place that is still made keeps an amendment",
            cites: &["28", "102"],
            run: while_it_is_made,
        },
        Scenario {
            name: "amendments: each later stage's agent gets it in its first prompt",
            cites: &["28"],
            run: each_later_stage,
        },
        Scenario {
            name: "amendments: a place with none has the prompt it had",
            cites: &["28"],
            run: a_place_with_none,
        },
        Scenario {
            name: "amendments: a start that never began has none",
            cites: &["28", "102"],
            run: a_start_that_never_began,
        },
        Scenario {
            name: "amendments: the brief and the standing prompt stay as they were",
            cites: &["28"],
            run: the_launch_stays,
        },
    ]
}

/// What a session that goes on gets.
pub fn resumed() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "amendments: a resume carries only what its session lacks",
            cites: &["212", "213"],
            run: what_its_session_lacks,
        },
        Scenario {
            name: "amendments: an amendment stands once in a prompt",
            cites: &["28", "43"],
            run: once_in_a_prompt,
        },
    ]
}

/// What an amendment neither answers nor resumes.
pub fn resumes_nothing() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name:
                "amendments: one that comes while the agent waits on an answer goes with the answer",
            cites: &["42", "53"],
            run: with_the_answer,
        },
        Scenario {
            name: "amendments: one that comes while the stage hibernates resumes nothing",
            cites: &["212", "214"],
            run: while_it_hibernates,
        },
        Scenario {
            name: "amendments: an unread message of one resumes nothing",
            cites: &["212", "214"],
            run: left_unread,
        },
    ]
}

/// What keeps work from the merge queue.
pub fn submission() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "amendments: one kept before the claim keeps the place from the merge queue",
            cites: &["66"],
            run: before_the_claim,
        },
        Scenario {
            name: "amendments: a retry of the submission alone is refused",
            cites: &["66"],
            run: the_submission_alone,
        },
        Scenario {
            name: "amendments: work with nothing to land waits for an agent to have one",
            cites: &["63", "66"],
            run: nothing_to_land,
        },
        Scenario {
            name: "amendments: a run that ended waits on its caller for one",
            cites: &["66", "176"],
            run: a_run_that_ended,
        },
        Scenario {
            name: "amendments: the retry that status names gives it to an agent and the place is submitted",
            cites: &["28", "66"],
            run: the_retry_that_status_names,
        },
        Scenario {
            name: "amendments: one that comes after a withdrawal waits on the retry of a stage",
            cites: &["66"],
            run: after_a_withdrawal,
        },
    ]
}

/// What becomes of one that comes to queued work.
pub fn queue() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "amendments: queued work can land without it, and the answer says so",
            cites: &["63", "66"],
            run: queued_work_lands,
        },
        Scenario {
            name: "amendments: queued work that fails gives it to the next agent",
            cites: &["66"],
            run: queued_work_fails,
        },
    ]
}

/// The one retry of a statechart's run that ended.
pub fn run_over() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "amendments: a statechart run that ended takes the retry that status names",
            cites: &["30", "176"],
            run: the_one_retry,
        },
        Scenario {
            name: "amendments: a retry of an earlier session of a run that ended is refused",
            cites: &["30", "176"],
            run: an_earlier_session,
        },
        Scenario {
            name: "amendments: a retried session of a run that ended waits on its caller where it stops short",
            cites: &["30", "176"],
            run: the_retried_stops_short,
        },
    ]
}

/// What status gives of the amendments.
pub fn status_of() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "amendments: status gives each amendment whole in the order kept",
            cites: &["56"],
            run: whole_in_status,
        },
        Scenario {
            name: "amendments: status gives the agents that have each and says that none has one",
            cites: &["56"],
            run: who_has_each,
        },
        Scenario {
            name:
                "amendments: a message of one left at a place that ended is no undelivered message",
            cites: &["53", "56"],
            run: left_at_its_end,
        },
    ]
}

/// The amendment `digit` of a unit, following the one of `follows`: its id
/// is the digit repeated, and its words name it.
pub fn amendment(digit: char, follows: Option<char>) -> Amendment {
    let id = |digit: char| digit.to_string().repeat(32);
    Amendment {
        id: id(digit),
        follows: follows.map(id),
        made_by: Some("4bf92f3577b34da6a3ce929d0e0e4736".into()),
        claims: vec![AmendedClaim {
            claim: "a-lock-is-one-files@5ae0c91b7d24".into(),
            replaces: "a-lock-is-one-files@4f0d6b7c8a91".into(),
        }],
        words: format!("Lock the file {digit}, and not its folder."),
        change: format!("Take the lock on the file {digit}."),
    }
}

/// What the place `id` answers to `given`.
fn told(world: &World, id: &PlaceId, given: &Amendment) -> Result<Amended, String> {
    let told = world.engine().amend(id, given);
    told.map_err(|why| format!("no answer: {}", why.words()))
}

/// Keeps `given` with the place `id`, whose work the merge queue has as
/// `queued` says.
pub(super) fn amend(world: &World, id: &PlaceId, given: &Amendment, queued: bool) -> Outcome {
    let told = told(world, id, given)?;
    let answer = AmendmentAnswer::Kept { queued };
    ensure_eq!(told.answer, answer, format!("the answer to {}", given.id));
    Ok(())
}

/// The amendments that the place `id` keeps, by their ids.
fn kept_at(world: &World, id: &PlaceId) -> Vec<Amendment> {
    let held = world.held(id);
    let kept = held.iter().flat_map(|held| &held.amendments);
    kept.map(|of| of.amendment.clone()).collect()
}

/// How many events of a kept amendment the store of `local` holds.
fn stored(world: &World) -> usize {
    let events = world.drive.events();
    let kept = events.iter().filter(|event| event.name() == AMENDMENT_KEPT);
    kept.count()
}

fn two_in_their_order(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_for(&world, "one", &["ops"])?;
    asks(&world, &id)?;
    let given = [amendment('a', None), amendment('b', Some('a'))];
    for each in &given {
        amend(&world, &id, each, false)?;
    }
    let events = world.drive.events();
    let ids = events.iter().filter_map(|event| match event {
        Event::AmendmentKept(of) => Some(of.amendment.id.to_string()),
        _ => None,
    });
    ensure_eq!(
        ids.collect::<Vec<_>>(),
        given.iter().map(|of| of.id.clone()).collect::<Vec<_>>(),
        "the events of the store"
    );
    world.restart();
    ensure_eq!(kept_at(&world, &id), given.to_vec(), "the place read back");
    Ok(())
}

fn the_same_again(_: &()) -> Outcome {
    // The first record of an id stands, and with it its answer, `queued`
    // among it, whatever words come with the id later.
    let world = watched();
    let id = fix_for(&world, "one", &["ops"])?;
    let first = amendment('a', None);
    let other = Amendment {
        words: "Other words.".into(),
        ..first.clone()
    };
    amend(&world, &id, &first, false)?;
    confirms(&world, &id)?;
    world.queue.plan_submits(vec![Plan::Hold]);
    deliver_fix(&world, &id);
    settles(&world, &id, 3);
    ensure_eq!(world.queue.log.count("submit"), 1, "the submissions");
    amend(&world, &id, &other, false)?;
    world.keeps(&id);
    world.queue.decide(REPOSITORY, "fix/one", Plan::Land);
    settles(&world, &id, 2);
    over(&world, &id)?;
    amend(&world, &id, &other, false)?;
    ensure_eq!(kept_at(&world, &id), vec![first], "the first record");
    ensure_eq!(stored(&world), 1, "the events of the store");
    Ok(())
}

fn work_that_is_over(_: &()) -> Outcome {
    for reason in [WorkEnded::Landed, WorkEnded::Ended] {
        let world = watched();
        let id = fix_for(&world, "one", &["ops"])?;
        world.keeps(&id);
        if reason == WorkEnded::Landed {
            deliver_fix(&world, &id);
            settles(&world, &id, 3);
        } else {
            taken(&world.engine().drop_place(&id, true))?;
        }
        over(&world, &id)?;
        let told = told(&world, &id, &amendment('a', None))?;
        ensure_eq!(told.answer, AmendmentAnswer::Refused { reason }, "it");
        ensure_eq!(
            stored(&world),
            0,
            format!("{reason:?}: the events of the store")
        );
    }
    Ok(())
}

fn a_place_of_no_unit(_: &()) -> Outcome {
    let refused = |world: &World, id: &PlaceId, part: &str| {
        let told = told(world, id, &amendment('a', None))?;
        let reason = NotKept::NoAgent;
        ensure_eq!(told.answer, AmendmentAnswer::NotKept { reason }, part);
        let why = told.why.unwrap_or_default();
        ensure!(why.contains(part), "the explanation: {why}");
        ensure_eq!(stored(world), 0, format!("{part}: the events of the store"));
        Ok(())
    };
    let world = World::new();
    let base = spring(&world)?;
    refused(&world, &base, "base place")?;

    let world = World::new();
    configure(&world, "Plan.", planner_run(None, None));
    launched_by_a_wake(&world)?;
    refused(&world, &planner_id(), "role's place")?;

    let world = World::new();
    let runs = CommandProgram::Repository(MOVE.into());
    let moves = command_stage(runs, &[], None);
    let commands = chart_kind("bump", COMMANDS_ALONE, vec![("main.move", moves)]);
    world.kinds.set_kinds(REPOSITORY, vec![commands]);
    world.stands_ready(REPOSITORY);
    launched(&world.engine.launch(&launch("bump", "one", Some("bump"))))?;
    refused(&world, &World::id("bump", "one"), "runs a command")
}

/// The planner's run, launched by a wake of its address.
fn launched_by_a_wake(world: &World) -> Outcome {
    match world.engine.wake("east/planner") {
        flume_core::Answer::Woken { .. } => Ok(()),
        other => Err(format!("the wake answered {other:?}")),
    }
}

/// A statechart whose one stage runs a command.
const COMMANDS_ALONE: &str = r#"
[kinds.bump]
version = 1
title = "Bump"
lands = true

[kinds.bump.regions.main]
initial = "move"

[kinds.bump.regions.main.states.move]
machine = "command"
transitions = [{ when = { final = "passed" }, to = "passed" }]

[kinds.bump.regions.main.states.passed]
final = true
"#;

fn one_that_follows_none_kept(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_for(&world, "one", &["ops"])?;
    let told = told(&world, &id, &amendment('b', Some('a')))?;
    let reason = NotKept::Follows;
    ensure_eq!(told.answer, AmendmentAnswer::NotKept { reason }, "b");
    amend(&world, &id, &amendment('c', None), false)?;
    ensure_eq!(stored(&world), 1, "the events of the store");
    Ok(())
}

fn a_store_that_is_behind(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_for(&world, "one", &["ops"])?;
    let before: Vec<u32> = VERSIONS.iter().copied().filter(|of| *of < 10).collect();
    world.drive.speak(&before);
    let events = world.drive.events();
    // The store stays behind through each ask and each settle, and the
    // agent works on.
    for _ in 0..2 {
        match world.engine().amend(&id, &amendment('a', None)) {
            Err(Unanswered::Fault(why)) => {
                ensure!(why.contains(LOCAL_DRIVE) && why.contains("10"), "{why}");
            }
            other => return Err(format!("the answer: {other:?}")),
        }
        settles(&world, &id, 2);
        let status = world.status(&id)?;
        ensure_eq!(status.amendments, vec![], "status's amendments");
        ensure_eq!(kept_at(&world, &id), vec![], "the amendments kept");
        ensure_eq!(world.drive.events(), events, "the events of the store");
        let state = world.stage_state(&id, "code");
        ensure_eq!(state, Some(StageState::Begun), "the code stage");
        ensure_eq!(world.terminal.log.count("open"), 1, "the agents opened");
        ensure_eq!(world.terminal.log.count("close"), 0, "the agents closed");
    }
    // Its next move is a write, which the store takes once it caught up.
    world.drive.speak(VERSIONS);
    world.queue.plan_submits(vec![Plan::Hold]);
    deliver_fix(&world, &id);
    settles(&world, &id, 3);
    ensure_eq!(world.queue.log.count("submit"), 1, "the place went on");
    Ok(())
}

/// A world a caller keeps watch over, so that each act settles nothing by
/// itself, whose agents' program takes a notice on its channel.
pub(super) fn watched() -> World {
    let world = World::new();
    world.keep_watch();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.agent.give_channel();
    world
}

/// The code start `start` of the fix `one`.
fn code(start: u32) -> Identity {
    World::identity("fix", "one", "code", start)
}

/// A fix whose agent works, amended with `a`.
fn amended_fix(world: &World) -> Result<PlaceId, String> {
    let id = fix_for(world, "one", &["ops"])?;
    amend(world, &id, &amendment('a', None), false)?;
    Ok(id)
}

/// The place `id`, its work over, is still held.
fn over(world: &World, id: &PlaceId) -> Outcome {
    let phase = world.held(id).ok_or("the host let go of the place")?.phase;
    ensure!(
        matches!(phase, Phase::Over { .. } | Phase::Tidied { .. }),
        "the place's phase: {phase:?}"
    );
    Ok(())
}

/// What the inbox of the place's agent gives.
fn inbox(world: &World, id: &PlaceId, confirms: bool) -> Result<Vec<CollectedMessage>, String> {
    let address = world.address(id)?;
    match world.engine().inbox(&address, None, confirms) {
        Answer::Inbox { messages, .. } => Ok(messages),
        other => Err(format!("the inbox answered {other:?}")),
    }
}

/// The place's agent reads its inbox and confirms what it gives, which holds
/// an amendment.
fn confirms(world: &World, id: &PlaceId) -> Outcome {
    let read = inbox(world, id, false)?;
    let newest = read.last().ok_or("the inbox gives no message")?;
    let address = world.address(id)?;
    taken(
        &world
            .engine()
            .confirm(&address, std::slice::from_ref(&newest.key)),
    )
}

/// Who has the amendment `digit`: each stage, run and way.
fn has(world: &World, id: &PlaceId, digit: char) -> Vec<(String, u32, AmendmentBy)> {
    let held = world.held(id);
    let kept = held.iter().flat_map(|held| &held.amendments);
    kept.filter(|of| of.amendment.id.starts_with(digit))
        .flat_map(|of| &of.receipts)
        .map(|of| (of.stage.clone(), of.start, of.by))
        .collect()
}

/// How many receipts of an amendment the store of `local` holds.
fn receipts(world: &World) -> usize {
    let events = world.drive.events();
    let of = events
        .iter()
        .filter(|event| event.name() == AMENDMENT_RECEIVED);
    of.count()
}

/// The messages at the address of the place's agent, by their keys.
fn messages(world: &World, id: &PlaceId) -> Result<Vec<String>, String> {
    let of = world.status(id)?.messages;
    Ok(of.into_iter().map(|of| of.key).collect())
}

/// `text` holds each part of `given`, once.
fn whole(text: &str, given: &Amendment) -> Outcome {
    let claims = given.claims.iter().flat_map(|of| [&of.claim, &of.replaces]);
    for part in [&given.id, &given.words, &given.change]
        .into_iter()
        .chain(claims)
    {
        ensure!(text.contains(part.as_str()), "it lacks {part}: {text}");
    }
    let times = text.matches(&given.words).count();
    ensure_eq!(times, 1, "how often it gives the words");
    Ok(())
}

/// `text` ends with `given` alone, whole and in order, after all else.
fn ends_with(text: &str, given: &[Amendment]) -> Outcome {
    let (_, ending) = text
        .split_once(AMENDED)
        .ok_or_else(|| format!("it ends with no amendment: {text}"))?;
    let mut parts = ending.split("Amendment ").skip(1);
    for each in given {
        let part = parts.next().ok_or("an amendment is missing")?;
        ensure!(part.starts_with(&each.id), "not {} next: {part}", each.id);
        whole(part, each)?;
        let last = part.trim_end().lines().last().unwrap_or_default();
        ensure!(
            last.contains(&each.claims[each.claims.len() - 1].replaces),
            "after {}: {last}",
            each.id
        );
    }
    ensure!(parts.next().is_none(), "one more amendment: {ending}");
    Ok(())
}

/// The prompt of the start `identity`.
fn prompt(world: &World, id: &PlaceId, identity: &Identity) -> Result<String, String> {
    world
        .prompt(id, identity)
        .ok_or_else(|| format!("no start is {identity}"))
}

fn a_running_agent(_: &()) -> Outcome {
    let world = watched();
    let id = amended_fix(&world)?;
    world.terminal.set_state(&code(1), AgentState::Working);
    settles(&world, &id, 2);
    ensure_eq!(world.agent.posted(&code(1)).len(), 1, "the notices");
    let read = inbox(&world, &id, false)?;
    ensure_eq!(read.len(), 1, "the messages");
    whole(&read[0].words, &amendment('a', None))?;
    ensure!(
        read[0].words.contains("answers no question"),
        "the message: {}",
        read[0].words
    );
    ensure_eq!(has(&world, &id, 'a'), vec![], "who has it before");
    confirms(&world, &id)?;
    ensure_eq!(
        has(&world, &id, 'a'),
        vec![("code".to_string(), 1, AmendmentBy::Message)],
        "who has it"
    );
    settles(&world, &id, 2);
    let start = start_now(&world, &id, "code")?;
    ensure_eq!((start.n, start.exited()), (1, false), "the agent");
    ensure_eq!(world.terminal.log.count("open"), 1, "the agents opened");
    ensure_eq!(world.agent.posted(&code(1)).len(), 1, "the notices after");
    Ok(())
}

fn two_of_a_running_agent(_: &()) -> Outcome {
    let world = watched();
    let id = amended_fix(&world)?;
    amend(&world, &id, &amendment('b', Some('a')), false)?;
    settles(&world, &id, 2);
    ensure_eq!(world.agent.posted(&code(1)).len(), 1, "the notices");
    let read = inbox(&world, &id, false)?;
    ensure_eq!(read.len(), 2, "the messages");
    whole(&read[0].words, &amendment('a', None))?;
    whole(&read[1].words, &amendment('b', Some('a')))?;
    // A confirm of the second covers the first.
    confirms(&world, &id)?;
    for digit in ['a', 'b'] {
        ensure_eq!(
            has(&world, &id, digit),
            vec![("code".to_string(), 1, AmendmentBy::Message)],
            format!("who has {digit}")
        );
    }
    Ok(())
}

fn the_longest(_: &()) -> Outcome {
    let world = watched();
    let id = fix_for(&world, "one", &["ops"])?;
    let claim = |n: u32, version: &str| format!("a-lock-is-one-files-{n}@{version}");
    let claims = (1..=3).map(|n| AmendedClaim {
        claim: claim(n, "5ae0c91b7d24"),
        replaces: claim(n, "4f0d6b7c8a91"),
    });
    let longest = Amendment {
        claims: claims.collect(),
        words: "words é ".repeat(1000),
        change: "change ".repeat(1142) + "it all",
        ..amendment('a', None)
    };
    ensure_eq!(longest.words.chars().count(), 8000, "the words");
    ensure_eq!(longest.change.chars().count(), 8000, "the change");
    amend(&world, &id, &longest, false)?;
    world.settle(&id);
    let read = inbox(&world, &id, false)?;
    ensure_eq!(read.len(), 1, "the messages");
    whole(&read[0].words, &longest)
}

fn words_with_a_path(_: &()) -> Outcome {
    // The running agent gets the paths in its message, the next stage's in
    // its prompt, and no signal and no line of flume's log holds them.
    let world = watched();
    let id = three_begun(&world, launch("three", "one", Some("the work")))?;
    let given = Amendment {
        words: "Read /home/ann/heron.md,\n  then ~/heron/a\tand file:///srv/heron.".into(),
        change: format!("Move {REPOSITORY}/heron.rs to /home/ann/heron/b."),
        ..amendment('a', None)
    };
    amend(&world, &id, &given, false)?;
    ensure_eq!(kept_at(&world, &id), vec![given.clone()], "what is kept");
    world.settle(&id);
    let read = inbox(&world, &id, false)?;
    ensure_eq!(read.len(), 1, "the messages");
    whole(&read[0].words, &given)?;
    confirms(&world, &id)?;
    goes_on(&world, &id);
    let build = World::identity("three", "one", "build", 1);
    ends_with(&prompt(&world, &id, &build)?, &[given])?;
    let signals = world.telemetry.signals();
    ensure!(!signals.is_empty(), "no signal was sent");
    let signals = signals.iter().map(|signal| format!("{signal:?}"));
    for said in signals.chain(world.host.logged.calls()) {
        ensure!(!said.contains("heron"), "it holds the words: {said}");
    }
    Ok(())
}

fn writes_nothing_again(_: &()) -> Outcome {
    let world = watched();
    let id = amended_fix(&world)?;
    world.settle(&id);
    let before = world.written();
    let other = Amendment {
        words: "Other words.".into(),
        ..amendment('a', None)
    };
    amend(&world, &id, &other, false)?;
    ensure_eq!(world.written(), before, "what was written");
    settles(&world, &id, 2);
    ensure_eq!(kept_at(&world, &id), vec![amendment('a', None)], "it");
    ensure_eq!(stored(&world), 1, "the events of the store");
    ensure_eq!(messages(&world, &id)?.len(), 1, "the messages");
    ensure_eq!(world.agent.posted(&code(1)).len(), 1, "the notices");
    Ok(())
}

fn read_and_not_confirmed(_: &()) -> Outcome {
    let world = watched();
    let id = amended_fix(&world)?;
    world.settle(&id);
    ensure_eq!(inbox(&world, &id, false)?.len(), 1, "the messages");
    settles(&world, &id, 2);
    ensure_eq!(has(&world, &id, 'a'), vec![], "who has it once read");
    ensure_eq!(receipts(&world), 0, "the receipts once read");
    confirms(&world, &id)?;
    world.settle(&id);
    let by_message = vec![("code".to_string(), 1, AmendmentBy::Message)];
    ensure_eq!(has(&world, &id, 'a'), by_message, "who has it");
    ensure_eq!(receipts(&world), 1, "the receipts");
    // flume host stops between the confirm and the receipt.
    amend(&world, &id, &amendment('b', Some('a')), false)?;
    world.settle(&id);
    world
        .drive
        .refuse_holding(AMENDMENT_RECEIVED, Some("flume host stops here"));
    confirms(&world, &id)?;
    ensure_eq!(has(&world, &id, 'b'), vec![], "who has b at the stop");
    world.drive.refuse_holding(AMENDMENT_RECEIVED, None);
    world.restart();
    world.settle(&id);
    ensure_eq!(has(&world, &id, 'b'), by_message, "who has b");
    ensure_eq!(receipts(&world), 2, "the receipts of both");
    Ok(())
}

fn each_of_two_sessions(_: &()) -> Outcome {
    let world = watched();
    let kind = one(&one_stage(true, "stage", ON_PASSED), listed(2));
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    launched(&world.engine().launch(&launch("one", "a", Some("the work"))))?;
    let id = World::id("one", "a");
    settles(&world, &id, 2);
    let sessions = ["main.work#1/1", "main.work#1/2"];
    let who = sessions.map(|session| World::identity("one", "a", session, 1));
    amend(&world, &id, &amendment('a', None), false)?;
    settles(&world, &id, 2);
    let posted = || {
        who.clone()
            .map(|agent| world.agent.posted(&agent).len())
            .to_vec()
    };
    ensure_eq!(posted(), vec![1, 0], "the notices before a confirm");
    let read = inbox(&world, &id, false)?;
    ensure_eq!(read.len(), 1, "the messages before a confirm");
    ensure!(read[0].words.contains(sessions[0]), "{}", read[0].words);
    confirms(&world, &id)?;
    settles(&world, &id, 2);
    ensure_eq!(posted(), vec![1, 1], "the notices after the first confirm");
    let read = inbox(&world, &id, false)?;
    let words = read.last().map(|of| of.words.clone()).unwrap_or_default();
    ensure!(words.contains(sessions[1]), "the second's message: {words}");
    confirms(&world, &id)?;
    let of = |session: &str| (session.to_string(), 1, AmendmentBy::Message);
    ensure_eq!(has(&world, &id, 'a'), sessions.map(of).to_vec(), "who");
    let status = world.status(&id)?;
    ensure_eq!(status.amendments_held[0].agents.len(), 2, "status's agents");
    Ok(())
}

/// A kind of three agent stages in a row, each delivering commits, which
/// lands.
fn three() -> Kind {
    let of = |name: &str| {
        let text = "Work on {{name}}.\n\n{{#words}}{{words}}\n\n{{/words}}{{needs}}";
        stage(name, Some(Deliverable::Commits), text)
    };
    kind("three", true, vec![of("plan"), of("build"), of("check")])
}

/// The place `one` of the kind [`three`], launched as `given` and its first
/// agent begun.
fn three_begun(world: &World, given: Launch) -> Result<PlaceId, String> {
    world.kinds.set_kinds(REPOSITORY, vec![three()]);
    launched(&world.engine().launch(&given))?;
    let id = World::id("three", "one");
    settles(world, &id, 2);
    Ok(id)
}

/// The agent of the current stage commits and the place goes on.
fn goes_on(world: &World, id: &PlaceId) {
    world.commit("three/one", &["work.rs"]);
    settles(world, id, 3);
}

fn a_delivered_stage_waits(_: &()) -> Outcome {
    let world = watched();
    let id = fix_for(&world, "one", &["ops"])?;
    world.queue.plan_submits(vec![Plan::Hold]);
    deliver_fix(&world, &id);
    amend(&world, &id, &amendment('a', None), false)?;
    settles(&world, &id, 3);
    ensure_eq!(world.terminal.log.count("close"), 0, "closes before");
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions before");
    inbox(&world, &id, false)?;
    let head = world.commit("fix/one", &["lock.rs"]);
    confirms(&world, &id)?;
    settles(&world, &id, 3);
    ensure_eq!(world.terminal.log.count("close"), 1, "the closes");
    let entries = world.queue.submissions(REPOSITORY, "fix/one");
    let heads: Vec<_> = entries.iter().map(|entry| entry.head.clone()).collect();
    ensure_eq!(heads, vec![Some(head)], "what was submitted");
    ensure_eq!(world.terminal.log.count("open"), 1, "the agents opened");
    Ok(())
}

fn waits_no_longer(_: &()) -> Outcome {
    let world = watched();
    let id = three_begun(&world, launch("three", "one", Some("the work")))?;
    world.commit("three/one", &["work.rs"]);
    amend(&world, &id, &amendment('a', None), false)?;
    settles(&world, &id, 2);
    world.host.advance(flume_core::QUIET_LIMIT - 1);
    settles(&world, &id, 2);
    ensure_eq!(world.terminal.log.count("close"), 0, "closes within it");
    world.host.advance(2);
    settles(&world, &id, 3);
    let state = world.stage_state(&id, "plan");
    ensure_eq!(state, Some(StageState::Delivered), "plan");
    let next = World::identity("three", "one", "build", 1);
    ends_with(&prompt(&world, &id, &next)?, &[amendment('a', None)])?;

    // A stage that no agent stage follows leaves the place to its caller.
    let world = watched();
    let id = fix_for(&world, "one", &["ops"])?;
    deliver_fix(&world, &id);
    amend(&world, &id, &amendment('a', None), false)?;
    settles(&world, &id, 2);
    world.host.advance(flume_core::QUIET_LIMIT + 1);
    settles(&world, &id, 3);
    let state = world.stage_state(&id, "code");
    ensure_eq!(state, Some(StageState::Delivered), "code");
    waits_for_a_retry(&world, &id, "code", 'a')
}

/// The place waits on its caller for the retry of `stage`, which gives the
/// amendment `digit` to an agent, and the merge queue was asked for nothing.
fn waits_for_a_retry(world: &World, id: &PlaceId, stage: &str, digit: char) -> Outcome {
    let status = world.status(id)?;
    let waiting = status.waiting_on.ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage.as_deref(), waiting.why),
        (Act::Retry, Some(stage), Waits::Amendment),
        "what the place waits on"
    );
    let words = waiting.words.unwrap_or_default();
    let command = format!("flume retry {id} --stage {stage}");
    let named = digit.to_string().repeat(32);
    ensure!(
        words.contains(&command) && words.contains(&named),
        "the words of the wait: {words}"
    );
    let last = status.amendments_held.last().and_then(|of| of.waits_for);
    ensure_eq!(last, Some(AwaitedBy::Retry), "what the amendment waits for");
    ensure_eq!(status.phase, Phase::Live, "the place's phase");
    Ok(())
}

/// The top region of the place's statechart holds the state `state`.
fn stands_at(world: &World, id: &PlaceId, state: &str) -> Outcome {
    let main = at(world, id, "main");
    ensure_eq!(main, Some(state.to_string()), "main");
    Ok(())
}

/// The retry of `stage` that status names.
fn retries(world: &World, id: &PlaceId, stage: &str) -> Answer {
    let stage = Retry::Stage(stage.into());
    world.engine().retry(id, stage, None, false)
}

/// The fix `two`, whose first stage waits for room, since the fix `one` holds
/// the host's one seat.
fn waits_for_room(world: &World) -> Result<(PlaceId, PlaceId), String> {
    world.host.set_bound(Some(1));
    let one = fix_for(world, "one", &["ops"])?;
    world.terminal.set_state(&code(1), AgentState::Working);
    launched(
        &world
            .engine()
            .launch(&launch("fix", "two", Some("mend it"))),
    )?;
    let two = World::id("fix", "two");
    world.settle(&two);
    let state = world.stage_state(&two, "code");
    ensure_eq!(state, Some(StageState::WaitingForRoom), "two's code");
    Ok((one, two))
}

/// Room comes free, and the fix `two` starts.
fn room_comes(world: &World, (one, two): &(PlaceId, PlaceId)) -> Outcome {
    taken(&world.engine().drop_place(one, true))?;
    world.engine().settle(None);
    settles(world, two, 2);
    Ok(())
}

fn while_it_waits_for_room(_: &()) -> Outcome {
    let world = watched();
    let places = waits_for_room(&world)?;
    let two = &places.1;
    let given = [amendment('a', None), amendment('b', Some('a'))];
    for each in &given {
        amend(&world, two, each, false)?;
    }
    let waits = world.status(two)?.amendments_held;
    let waits: Vec<_> = waits.iter().map(|of| of.waits_for).collect();
    let next = Some(AwaitedBy::NextAgent);
    ensure_eq!(waits, vec![next, next], "what they wait for");
    room_comes(&world, &places)?;
    ensure_eq!(messages(&world, two)?, Vec::<String>::new(), "messages");
    let agent = World::identity("fix", "two", "code", 1);
    ends_with(&prompt(&world, two, &agent)?, &given)?;
    for digit in ['a', 'b'] {
        ensure_eq!(
            has(&world, two, digit),
            vec![("code".to_string(), 1, AmendmentBy::Prompt)],
            format!("who has {digit}")
        );
    }
    Ok(())
}

fn while_it_is_made(_: &()) -> Outcome {
    let world = watched();
    let gate = world.place.hold_makes();
    let id = World::id("fix", "one");
    let (made, kept) = std::thread::scope(|scope| {
        let asked = launch("fix", "one", Some("mend it"));
        let engine = world.engine();
        let made = scope.spawn(move || engine.launch(&asked));
        while gate.waiting() == 0 && !made.is_finished() {
            std::thread::yield_now();
        }
        let kept = amend(&world, &id, &amendment('a', None), false);
        gate.open();
        (made.join(), kept)
    });
    kept?;
    launched(&made.map_err(|_| "the launch panicked")?)?;
    settles(&world, &id, 2);
    ends_with(&prompt(&world, &id, &code(1))?, &[amendment('a', None)])?;
    let by_prompt = vec![("code".to_string(), 1, AmendmentBy::Prompt)];
    ensure_eq!(has(&world, &id, 'a'), by_prompt, "who has it");
    Ok(())
}

fn each_later_stage(_: &()) -> Outcome {
    let world = watched();
    let id = three_begun(&world, launch("three", "one", Some("the work")))?;
    amend(&world, &id, &amendment('a', None), false)?;
    world.settle(&id);
    confirms(&world, &id)?;
    for stage in ["build", "check"] {
        goes_on(&world, &id);
        let agent = World::identity("three", "one", stage, 1);
        ends_with(&prompt(&world, &id, &agent)?, &[amendment('a', None)])?;
    }
    let of = |stage: &str, by| (stage.to_string(), 1, by);
    ensure_eq!(
        has(&world, &id, 'a'),
        vec![
            of("plan", AmendmentBy::Message),
            of("build", AmendmentBy::Prompt),
            of("check", AmendmentBy::Prompt),
        ],
        "who has it"
    );
    Ok(())
}

fn a_place_with_none(_: &()) -> Outcome {
    let world = watched();
    let id = three_begun(&world, launch("three", "one", Some("the work")))?;
    let first = World::identity("three", "one", "plan", 1);
    let way = flume_core::way_to_stop_short(world.agent.as_ref(), &first);
    ensure_eq!(
        prompt(&world, &id, &first)?,
        format!("Work on one.\n\n{way}"),
        "the prompt"
    );
    ensure_eq!(world.status(&id)?.amendments, vec![], "the amendments");
    Ok(())
}

fn a_start_that_never_began(_: &()) -> Outcome {
    let world = watched();
    let places = waits_for_room(&world)?;
    let two = &places.1;
    amend(&world, two, &amendment('a', None), false)?;
    let first = World::identity("fix", "two", "code", 1);
    world.agent.receives_at(&first, None);
    room_comes(&world, &places)?;
    ends_with(&prompt(&world, two, &first)?, &[amendment('a', None)])?;
    for _ in 0..10 {
        world.host.advance(60);
        world.settle(two);
    }
    let state = world.stage_state(two, "code");
    ensure_eq!(state, Some(StageState::NeverBegun), "code");
    ensure_eq!(receipts(&world), 0, "the receipts of the first");
    taken(&world.engine().retry(two, Retry::Current, None, true))?;
    settles(&world, two, 2);
    let by_prompt = vec![("code".to_string(), 2, AmendmentBy::Prompt)];
    ensure_eq!(has(&world, two, 'a'), by_prompt, "who has it");
    ensure_eq!(receipts(&world), 1, "the receipts");
    Ok(())
}

/// The brief of a place of the kind [`three`], and the standing prompts of its
/// first two agents, which it runs `amended` or not.
fn launch_of(amended: bool) -> Result<(Option<String>, Vec<String>), String> {
    let world = watched();
    let mut given = launch("three", "one", Some("the work"));
    given.every_stage.instructions = Some("Be brief.".into());
    let id = three_begun(&world, given)?;
    if amended {
        amend(&world, &id, &amendment('a', None), false)?;
        world.settle(&id);
        confirms(&world, &id)?;
        world.settle(&id);
        let start = start_now(&world, &id, "plan")?;
        ensure_eq!((start.n, start.exited()), (1, false), "the first agent");
    }
    goes_on(&world, &id);
    let mut standing = vec![];
    for stage in ["plan", "build"] {
        let args = opened(&world, &World::identity("three", "one", stage, 1))?.args;
        let named = args.iter().position(|arg| arg == "--instructions");
        let text = named.and_then(|named| args.get(named + 1));
        standing.push(text.ok_or("no standing prompt")?.clone());
    }
    Ok((world.status(&id)?.brief, standing))
}

fn the_launch_stays(_: &()) -> Outcome {
    ensure_eq!(launch_of(true)?, launch_of(false)?, "an amended place's");
    Ok(())
}

/// The patch `one`, whose code hibernates and resumes its session.
fn patch(world: &World) -> Result<PlaceId, String> {
    world.agent.set_session(&patch_code("one", 1), "s-1");
    let session = "s-1".into();
    world
        .agent
        .carry_to(FakeAgent::LOGIN, Carry::Yes { session });
    world.patching("one")
}

/// The code start of the patch `one` that is its first resume.
fn patch_resumed() -> Identity {
    Identity {
        resume: 1,
        ..patch_code("one", 1)
    }
}

fn what_its_session_lacks(_: &()) -> Outcome {
    let world = watched();
    let id = patch(&world)?;
    amend(&world, &id, &amendment('a', None), false)?;
    world.settle(&id);
    confirms(&world, &id)?;
    taken(&world.engine().hibernate(&id, false))?;
    let second = amendment('b', Some('a'));
    amend(&world, &id, &second, false)?;
    world.message(&id, "ops", "go on")?;
    settles(&world, &id, 2);
    let text = prompt(&world, &id, &patch_resumed())?;
    ends_with(&text, &[second])?;
    ensure!(!text.contains("the file a"), "the resume's prompt: {text}");
    ensure_eq!(has(&world, &id, 'b').len(), 1, "who has the second");
    Ok(())
}

fn once_in_a_prompt(_: &()) -> Outcome {
    let world = watched();
    let id = amended_fix(&world)?;
    world.settle(&id);
    let key = messages(&world, &id)?.pop().ok_or("no message")?;
    taken(&world.engine().stop(&id, true))?;
    taken(&world.engine().retry(&id, Retry::Current, None, true))?;
    let text = prompt(&world, &id, &code(2))?;
    ends_with(&text, &[amendment('a', None)])?;
    ensure_eq!(text.matches("Lock the file a").count(), 1, "the words");
    let confirm = flume_core::confirm_command(&world.address(&id)?, &[&key]);
    ensure!(text.contains(&confirm), "no {confirm} in {text}");
    settles(&world, &id, 2);
    let by_prompt = vec![("code".to_string(), 2, AmendmentBy::Prompt)];
    ensure_eq!(has(&world, &id, 'a'), by_prompt, "who has it");
    Ok(())
}

fn with_the_answer(_: &()) -> Outcome {
    // Its agent's program gives no channel, so an answer is typed.
    let world = World::new();
    world.keep_watch();
    let id = fix_for(&world, "one", &["ops"])?;
    asks(&world, &id)?;
    let sent = world.terminal.sent_to(&code(1)).len();
    amend(&world, &id, &amendment('a', None), false)?;
    settles(&world, &id, 2);
    ensure_eq!(world.terminal.sent_to(&code(1)).len(), sent, "typed before");
    ensure_eq!(world.agent.posted(&code(1)).len(), 0, "posted before");
    ensure_eq!(messages(&world, &id)?, Vec::<String>::new(), "messages");
    let status = world.status(&id)?;
    let waiting = status.waiting_on.map(|waiting| waiting.why);
    ensure_eq!(waiting, Some(Waits::Answer), "what the place waits on");
    let waits = status.amendments_held[0].waits_for;
    ensure_eq!(
        waits,
        Some(AwaitedBy::Answer),
        "what the amendment waits for"
    );
    taken(&world.engine().message(&id, "src/lock.rs"))?;
    let typed = world.terminal.sent_to(&code(1));
    ensure_eq!(typed.len(), sent + 1, "the sendings");
    let last = &typed[sent];
    let asked = "The question: Which file holds the bug?\n\nThe answer: src/lock.rs\n\n";
    ensure!(last.starts_with(asked), "the words typed: {last}");
    ends_with(last, &[amendment('a', None)])?;
    let by_prompt = vec![("code".to_string(), 1, AmendmentBy::Prompt)];
    ensure_eq!(has(&world, &id, 'a'), by_prompt, "who has it");
    settles(&world, &id, 2);
    ensure_eq!(
        messages(&world, &id)?,
        Vec::<String>::new(),
        "messages after"
    );
    Ok(())
}

fn while_it_hibernates(_: &()) -> Outcome {
    let world = watched();
    let id = patch(&world)?;
    taken(&world.engine().hibernate(&id, false))?;
    amend(&world, &id, &amendment('a', None), false)?;
    settles(&world, &id, 2);
    world.engine().settle(None);
    ensure_eq!(world.terminal.log.count("open"), 1, "the agents opened");
    ensure_eq!(messages(&world, &id)?, Vec::<String>::new(), "messages");
    let state = stage_of(&world, &id, "code")?.state;
    ensure_eq!(state, StageState::Hibernating, "code");
    let waits = world.status(&id)?.amendments_held[0].waits_for;
    ensure_eq!(waits, Some(AwaitedBy::Resume), "what it waits for");
    Ok(())
}

fn left_unread(_: &()) -> Outcome {
    let world = watched();
    let id = patch(&world)?;
    amend(&world, &id, &amendment('a', None), false)?;
    ensure_eq!(messages(&world, &id)?.len(), 1, "the messages");
    taken(&world.engine().hibernate(&id, true))?;
    settles(&world, &id, 2);
    world.engine().settle(None);
    ensure_eq!(world.terminal.log.count("open"), 1, "the agents opened");
    let state = stage_of(&world, &id, "code")?.state;
    ensure_eq!(state, StageState::Hibernating, "code");
    world.message(&id, "ops", "go on")?;
    settles(&world, &id, 2);
    let text = prompt(&world, &id, &patch_resumed())?;
    ends_with(&text, &[amendment('a', None)])
}

/// Keeps the amendment `a` with `id` as its next agent is closed, once that
/// agent can take no message any more and before its stage ends.
fn amend_at_the_close(world: &World, id: &PlaceId) {
    let (engine, id) = (world.engine(), id.clone());
    world.terminal.during_next_close(move || {
        let _ = engine.amend(&id, &amendment('a', None));
    });
}

/// A fix whose last agent ended before it had the amendment `a`.
fn ended_without_it(world: &World) -> Result<PlaceId, String> {
    let id = fix_for(world, "one", &["ops"])?;
    world.queue.plan_submits(vec![Plan::Hold, Plan::Hold]);
    deliver_fix(world, &id);
    amend_at_the_close(world, &id);
    settles(world, &id, 3);
    ensure_eq!(stored(world), 1, "the amendments kept");
    Ok(id)
}

fn before_the_claim(_: &()) -> Outcome {
    let world = watched();
    let id = ended_without_it(&world)?;
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions");
    waits_for_a_retry(&world, &id, "code", 'a')
}

fn the_submission_alone(_: &()) -> Outcome {
    let world = watched();
    let id = ended_without_it(&world)?;
    let retried = world.engine().retry(&id, Retry::Submission, None, true);
    let reason = refused(&retried)?;
    ensure!(
        reason.contains(&"a".repeat(32))
            && reason.contains(&format!("flume retry {id} --stage code")),
        "the refusal: {reason}"
    );
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions");
    waits_for_a_retry(&world, &id, "code", 'a')
}

fn nothing_to_land(_: &()) -> Outcome {
    let world = watched();
    let id = fix_for(&world, "one", &["ops"])?;
    asks(&world, &id)?;
    amend(&world, &id, &amendment('a', None), false)?;
    taken(&world.engine().finish_owing_nothing(&id, false))?;
    settles(&world, &id, 4);
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions");
    waits_for_a_retry(&world, &id, "code", 'a')
}

fn a_run_that_ended(_: &()) -> Outcome {
    for lands in [true, false] {
        let world = watched();
        let kind = ends_by_itself(one(&one_stage(lands, "stage", ON_PASSED), listed(1)));
        world.kinds.set_kinds(REPOSITORY, vec![kind]);
        launched(&world.engine().launch(&launch("one", "a", Some("the work"))))?;
        let id = World::id("one", "a");
        settles(&world, &id, 2);
        world.commit("one/a", &["work.rs"]);
        amend_at_the_close(&world, &id);
        settles(&world, &id, 4);
        stands_at(&world, &id, "done")?;
        ensure_eq!(world.queue.log.count("submit"), 0, "submissions");
        waits_for_a_retry(&world, &id, "main.work#1/1", 'a')?;
    }
    Ok(())
}

fn the_retry_that_status_names(_: &()) -> Outcome {
    let world = watched();
    let id = ended_without_it(&world)?;
    taken(&retries(&world, &id, "code"))?;
    ends_with(&prompt(&world, &id, &code(2))?, &[amendment('a', None)])?;
    settles(&world, &id, 2);
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions before");
    world.commit("fix/one", &["lock.rs"]);
    settles(&world, &id, 4);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    let by_prompt = vec![("code".to_string(), 2, AmendmentBy::Prompt)];
    ensure_eq!(has(&world, &id, 'a'), by_prompt, "who has it");
    Ok(())
}

/// The fix `one` submitted, its submission held in the merge queue.
fn queued_fix(world: &World) -> Result<PlaceId, String> {
    let id = fix_for(world, "one", &["ops"])?;
    world.queue.plan_submits(vec![Plan::Hold, Plan::Hold]);
    deliver_fix(world, &id);
    settles(world, &id, 3);
    ensure_eq!(world.queue.log.count("submit"), 1, "the submissions");
    Ok(id)
}

fn after_a_withdrawal(_: &()) -> Outcome {
    let world = watched();
    let id = queued_fix(&world)?;
    world.queue.decide(REPOSITORY, "fix/one", Plan::Withdraw);
    settles(&world, &id, 2);
    let waiting = world.status(&id)?.waiting_on.ok_or("it waits on nobody")?;
    ensure!(waiting.why != Waits::Amendment, "the wait: {waiting:?}");
    amend(&world, &id, &amendment('a', None), false)?;
    settles(&world, &id, 2);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    waits_for_a_retry(&world, &id, "code", 'a')
}

fn queued_work_lands(_: &()) -> Outcome {
    let world = watched();
    let id = queued_fix(&world)?;
    world.keeps(&id);
    amend(&world, &id, &amendment('a', None), true)?;
    settles(&world, &id, 2);
    let held = world.status(&id)?.amendments_held;
    ensure_eq!(
        (held[0].queued, held[0].waits_for),
        (true, Some(AwaitedBy::MergeQueue)),
        "status of it"
    );
    let entries = world.queue.submissions(REPOSITORY, "fix/one");
    let withdrawn = |entry: &&Submission| entry.state == SubmissionState::Withdrawn;
    ensure_eq!(entries.iter().filter(withdrawn).count(), 0, "withdrawals");
    world.queue.decide(REPOSITORY, "fix/one", Plan::Land);
    settles(&world, &id, 2);
    over(&world, &id)?;
    let ended = world.held(&id).and_then(|held| world.ended(&held));
    ensure_eq!(ended.as_deref(), Some("landed"), "the place's end");
    Ok(())
}

fn queued_work_fails(_: &()) -> Outcome {
    let world = watched();
    let id = queued_fix(&world)?;
    amend(&world, &id, &amendment('a', None), true)?;
    let failed = Plan::Fail("check test-x failed".into());
    world.queue.decide(REPOSITORY, "fix/one", failed);
    settles(&world, &id, 3);
    ends_with(&prompt(&world, &id, &code(2))?, &[amendment('a', None)])?;
    world.commit("fix/one", &["lock.rs"]);
    settles(&world, &id, 4);
    ensure_eq!(world.queue.log.count("submit"), 2, "the submissions");
    Ok(())
}

/// A statechart of three agent stages in a row, which lands.
const IN_A_ROW: &str = r#"
[kinds.row]
version = 1
title = "In a row"
lands = true

[kinds.row.regions.main]
initial = "plan"

[kinds.row.regions.main.states.plan]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "build" }]

[kinds.row.regions.main.states.build]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "check" }]

[kinds.row.regions.main.states.check]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "done" }]

[kinds.row.regions.main.states.done]
final = true
"#;

/// The newest session of the run of [`IN_A_ROW`].
const LAST: &str = "main.check#1/1";

/// The place `one` of [`IN_A_ROW`], its run ended and its last agent gone
/// before it had the amendment `a`.
fn run_ended(world: &World) -> Result<PlaceId, String> {
    let of = |path: &'static str| {
        let work = chart_stage(listed(1), Deliverable::Commits, "Work on {{brief}}.");
        (path, work)
    };
    let stages = vec![of("main.plan"), of("main.build"), of("main.check")];
    let row = chart_kind("row", IN_A_ROW, stages);
    world.kinds.set_kinds(REPOSITORY, vec![row]);
    launched(
        &world
            .engine()
            .launch(&launch("row", "one", Some("the work"))),
    )?;
    let id = World::id("row", "one");
    world.queue.plan_submits(vec![Plan::Hold]);
    settles(world, &id, 2);
    for next in ["build", "check", "done"] {
        world.commit("row/one", &["work.rs"]);
        if next == "done" {
            amend_at_the_close(world, &id);
        }
        settles(world, &id, 4);
        stands_at(world, &id, next)?;
    }
    Ok(id)
}

fn the_one_retry(_: &()) -> Outcome {
    let world = watched();
    let id = run_ended(&world)?;
    waits_for_a_retry(&world, &id, LAST, 'a')?;
    let opened = world.terminal.log.count("open");
    taken(&retries(&world, &id, LAST))?;
    let agent = World::identity("row", "one", LAST, 2);
    ends_with(&prompt(&world, &id, &agent)?, &[amendment('a', None)])?;
    settles(&world, &id, 3);
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions before");
    stands_at(&world, &id, "done")?;
    world.commit("row/one", &["lock.rs"]);
    settles(&world, &id, 4);
    stands_at(&world, &id, "done")?;
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    ensure_eq!(
        world.terminal.log.count("open"),
        opened + 1,
        "agents opened"
    );
    Ok(())
}

fn an_earlier_session(_: &()) -> Outcome {
    let world = watched();
    let id = run_ended(&world)?;
    let opened = world.terminal.log.count("open");
    let reason = refused(&retries(&world, &id, "main.plan#1/1"))?;
    ensure!(
        reason.contains(&format!("flume retry {id} --stage {LAST}")),
        "the refusal: {reason}"
    );
    settles(&world, &id, 2);
    ensure_eq!(world.terminal.log.count("open"), opened, "agents opened");
    waits_for_a_retry(&world, &id, LAST, 'a')
}

fn the_retried_stops_short(_: &()) -> Outcome {
    let world = watched();
    let id = run_ended(&world)?;
    taken(&retries(&world, &id, LAST))?;
    settles(&world, &id, 2);
    let words = "the build misses a case";
    stops_short(&world, ("row", "one"), LAST, words, StopKind::FoundWork)?;
    settles(&world, &id, 4);
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions");
    stands_at(&world, &id, "done")?;
    let waiting = world.status(&id)?.waiting_on.ok_or("it waits on nobody")?;
    let said = waiting.words.unwrap_or_default();
    ensure_eq!(
        waiting.stage.as_deref(),
        Some(LAST),
        "the stage it waits on"
    );
    ensure!(said.contains(words), "the words of the wait: {said}");
    Ok(())
}

fn whole_in_status(_: &()) -> Outcome {
    let world = watched();
    let id = fix_for(&world, "one", &["ops"])?;
    let given = vec![amendment('a', None), amendment('b', Some('a'))];
    for each in &given {
        amend(&world, &id, each, false)?;
    }
    let reads = |part: &str| {
        let status = world.status(&id)?;
        ensure_eq!(status.amendments, given, format!("{part}: the amendments"));
        let ids = status.amendments_held.iter().map(|of| &of.amendment_id);
        let named: Vec<&String> = given.iter().map(|of| &of.id).collect();
        ensure_eq!(
            ids.collect::<Vec<_>>(),
            named,
            format!("{part}: who has each")
        );
        // Each stands in an event of the store as status gives it, which
        // holds the published form.
        let events = world.drive.events();
        let kept = events.iter().filter(|event| event.name() == AMENDMENT_KEPT);
        for (event, each) in kept.zip(&status.amendments) {
            event.check().map_err(|why| why.to_string())?;
            let event = serde_json::to_value(event).map_err(|why| why.to_string())?;
            let each = serde_json::to_value(each).map_err(|why| why.to_string())?;
            ensure_eq!(event["args"]["amendment"], each, format!("{part}: it"));
        }
        ensure_eq!(stored(&world), 2, format!("{part}: the events"));
        Ok(())
    };
    reads("running")?;
    world.settle(&id);
    confirms(&world, &id)?;
    world.keeps(&id);
    deliver_fix(&world, &id);
    settles(&world, &id, 3);
    over(&world, &id)?;
    reads("landed")
}

fn who_has_each(_: &()) -> Outcome {
    let world = watched();
    let id = three_begun(&world, launch("three", "one", Some("the work")))?;
    amend(&world, &id, &amendment('a', None), false)?;
    world.settle(&id);
    confirms(&world, &id)?;
    goes_on(&world, &id);
    amend(&world, &id, &amendment('b', Some('a')), false)?;
    let held = world.status(&id)?.amendments_held;
    let agents = |of: usize| -> Vec<(String, u32, AmendmentBy)> {
        let agents = held[of].agents.iter();
        agents.map(|of| (of.stage.clone(), of.run, of.by)).collect()
    };
    ensure_eq!(
        agents(0),
        vec![
            ("plan".to_string(), 1, AmendmentBy::Message),
            ("build".to_string(), 1, AmendmentBy::Prompt),
        ],
        "the agents that have the first"
    );
    ensure_eq!(held[0].waits_for, None, "what the first waits for");
    ensure_eq!(agents(1), vec![], "the agents that have the second");
    let confirm = Some(AwaitedBy::Confirm);
    ensure_eq!(held[1].waits_for, confirm, "what the second waits for");
    Ok(())
}

fn left_at_its_end(_: &()) -> Outcome {
    let world = watched();
    let id = fix_for(&world, "one", &["ops"])?;
    amend(&world, &id, &amendment('a', None), false)?;
    ensure_eq!(messages(&world, &id)?.len(), 1, "the messages");
    let head = world.commit("fix/one", &["fix.rs"]);
    // A hand lands the place's own branch while the message stands.
    world.queue.hand_landing(REPOSITORY, "fix/one", "main");
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "fix/one"),
        Some(head),
        "it"
    );
    // No landing ends the work while the agent runs.
    let stopped = world.engine().stop(&id, true);
    ensure!(stopped.refusal().is_none(), "the stop: {stopped:?}");
    settles(&world, &id, 3);
    world.confirm_every("ops");
    world.engine().settle(None);
    world.engine().settle(None);
    ensure!(world.held(&id).is_none(), "the place is still held");
    match world.engine().status(None) {
        Answer::Status { host, .. } => {
            ensure_eq!(host.undelivered, vec![], "what is undelivered");
        }
        other => return Err(format!("status answered {other:?}")),
    }
    let left = world.deliveries().into_iter().filter(|event| match event {
        weir_delivery::Event::Delivery(of) => of.key().as_str().contains("left"),
        _ => false,
    });
    ensure_eq!(left.count(), 0, "what a sender was told");
    ensure_eq!(stored(&world), 1, "the amendments that the store gives");
    Ok(())
}
