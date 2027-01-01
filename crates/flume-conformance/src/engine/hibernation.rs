//! A stage whose kind hibernates it. It hibernates once its conversation
//! idles past its hibernate time, at its caller's word or at the end of
//! its keep-open wait. Its agent is ended and its session kept, and its
//! room and its account go free
//! (a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume).
//! It is resumed in its own session by its caller's resume, a message or
//! the answer it waits on
//! (a-resume-goes-on-with-the-hibernating-stages-own-session).

use super::account_pools::{account, fill_first_at_homes, home, pool, stops_at_limit};
use super::carried_conversations::{by_hand, resumed as resumes_session};
use super::open_sessions::{stops_short, QUESTION};
use super::standing_roles::{
    handovers_to_ops, message_ops, ops_hibernated, ops_talking, talk_of as ops_talk, OPS,
};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Act, Answer, Answering, Waits, KEEP_OPEN};
use flume_fakes::FakeAgent;
use flume_seams::*;
use std::sync::{Arc, Mutex};

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "hibernation: Nothing pending while asleep: two hours after talk hibernated, a watch's settle settles no place and asks the terminal and the agent program nothing of the place, and talk still reads hibernating",
            cites: &["212", "225"],
            run: nothing_pending_while_asleep,
        },
        Scenario {
            name: "hibernation: A conversation hibernated at its caller's word: its quiet agent is ended, and talk reads hibernating since then, why caller",
            cites: &["31", "212"],
            run: a_conversation_hibernated_at_its_callers_word,
        },
        Scenario {
            name: "hibernation: A working agent: a caller's unforced hibernate of a working talk agent is refused naming it not quiet, and a forced one ends it and talk reads hibernating",
            cites: &["31", "212"],
            run: a_working_agent,
        },
        Scenario {
            name: "hibernation: Refused: a hibernate of a fix, whose kind hibernates nothing, and of a place whose talk hibernates already, each refused naming the place, and nothing changes",
            cites: &["212"],
            run: refused_hibernates,
        },
        Scenario {
            name: "hibernation: Room freed: talk hibernates idle on a host at its bound, its starts unchanged and its end none, and another place's stage waiting for room starts",
            cites: &["48", "70", "212"],
            run: room_freed,
        },
        Scenario {
            name: "hibernation: An hour after the last turn: settles read talk quiet over an hour, and the settle at the hour ends its agent, talk hibernating since then, why idle, and the host's agents running drop by one",
            cites: &["70", "212", "S124"],
            run: an_hour_after_the_last_turn,
        },
        Scenario {
            name: "hibernation: A turn between two settles: talk read quiet at t, quiet again at t plus 50 minutes with its on-quiet settle, is not hibernated at t plus 70 minutes, and is at t plus 110",
            cites: &["44", "121", "212"],
            run: a_turn_between_two_settles,
        },
        Scenario {
            name: "hibernation: Asking, own work, a message: no settle hibernates a talk agent past its time while it asks, its own work runs or a message is handed to it, until none holds and it has been quiet its time again",
            cites: &["54", "90", "91", "212"],
            run: asking_own_work_a_tell_hold_a_settle_off,
        },
        Scenario {
            name: "hibernation: Zero never hibernates on idling: a launch giving talk.hibernate_after=0 leaves talk's quiet agent running for a day",
            cites: &["7", "212"],
            run: zero_never_hibernates_on_idling,
        },
        Scenario {
            name: "hibernation: A stage whose kind does not hibernate it: a conversation of a kind that declares no hibernate, quiet for a day, runs as a conversation does",
            cites: &["109", "212"],
            run: a_stage_whose_kind_does_not_hibernate_it,
        },
        Scenario {
            name: "hibernation: Two settles at once: two settles reading talk due at once close its agent once and record its hibernation once",
            cites: &["74", "75", "212"],
            run: two_settles_at_once,
        },
        Scenario {
            name: "hibernation: Asking, own work, a message: a caller's unforced hibernate of a talk agent asking, with its own work running, or being handed a message, is refused, and the message's mark is cleared once it ends",
            cites: &["54", "90", "91", "212"],
            run: asking_own_work_a_tell_refuse_a_callers_hibernate,
        },
        Scenario {
            name: "hibernation: A code stage kept open its hour: code of a kind that hibernates it stops short needing an answer, and a settle after the hour records its close hibernated, ends its agent and records it hibernated, why kept_open, code waiting on its answer",
            cites: &["42", "198", "212", "S125"],
            run: a_code_stage_kept_open_its_hour,
        },
        Scenario {
            name: "hibernation: Stopped once let go: the same code agent still works when its hour is over, and its caller's stop ends it before its exit is heard; flume host starts anew, and a later answer resumes nothing, also where the store refused once how the close ended",
            cites: &["39", "212", "213"],
            run: a_stop_of_an_agent_let_go,
        },
        Scenario {
            name: "hibernation: Stopped while it hibernates: a forced stop of talk, whose agent is closed for its hibernation and whose exit is not heard yet, is taken; talk reads stopped once flume host starts anew, and nothing of it is resumed",
            cites: &["39", "212", "213"],
            run: a_stop_of_a_stage_that_hibernates,
        },
        Scenario {
            name: "hibernation: Let go otherwise first: the same code agent's account spent within its hour lets it go by its account spent, not hibernated",
            cites: &["146", "198", "212"],
            run: let_go_otherwise_first,
        },
        Scenario {
            name: "hibernation: A bare resume: a caller's resume of a place whose talk hibernates starts talk:1.1, its prompt flume's words that its session resumes and what ran in it then has stopped, then the way to stop short, talk's starts still 1",
            cites: &["28", "213"],
            run: a_bare_resume,
        },
        Scenario {
            name: "hibernation: A resume of nothing hibernating: a caller's resume of a place whose talk runs is refused naming the place, and nothing changes",
            cites: &["213"],
            run: a_resume_of_nothing_hibernating,
        },
        Scenario {
            name: "hibernation: The hibernated account spent: talk hibernated under work-1, work-1 spent, and the place resumed takes work-2, which reaches the conversation, carrying it, the move said",
            cites: &["145", "213"],
            run: the_hibernated_account_spent,
        },
        Scenario {
            name: "hibernation: Waiting for room: a place resumed on a host at its bound waits for room with the resume's words, and starts its resume once room frees",
            cites: &["70", "213"],
            run: waiting_for_room,
        },
        Scenario {
            name: "hibernation: A process runs the conversation: a place resumed while a person runs the hibernated session by hand waits while the fake agent's live reads that process, status naming it, and resumes once none runs",
            cites: &["207", "213"],
            run: a_process_runs_the_conversation,
        },
        Scenario {
            name: "hibernation: Forty days hibernated: talk hibernated forty days ago, the fake agent's carry answering its transcript is gone, and the place messaged \"carry on\", talk's second start is fresh, its prompt talk's with flume's words that its conversation could not be carried before \"carry on\", status giving the resume not carried and why",
            cites: &["179", "213", "S127"],
            run: forty_days_hibernated,
        },
        Scenario {
            name: "hibernation: A resume never begun: a resumed agent that stops before it says it started is recorded so, and talk starts afresh with flume's words and the resume's, none at a bare resume, carrying nothing",
            cites: &["146", "213"],
            run: a_resume_never_begun,
        },
        Scenario {
            name: "hibernation: A message next morning: talk hibernated idle, and next morning its caller's message \"where were we?\" starts talk:1.1 on the account it ran under, resuming its session with the message's words, talk's starts still 1, the message answered with the place's status",
            cites: &["53", "213", "S124"],
            run: a_message_next_morning,
        },
        Scenario {
            name: "hibernation: an answer that resumes a hibernated code counts from the answer",
            cites: &["25", "110", "198", "213"],
            run: an_answer_that_resumes_counts_from_the_answer,
        },
        Scenario {
            name: "hibernation: The answer three hours later: code hibernated at the end of its keep-open time, and a message naming its stop-short's key three hours later is recorded on the stop-short and resumes code's session with the question then the answer, code delivering once its agent commits",
            cites: &["42", "198", "213", "S125"],
            run: the_answer_three_hours_later,
        },
        Scenario {
            name: "hibernation: Working past its limit from the resume: a code stage resumed two hours after it began, its agent working 20 minutes from the resume under a 30-minute limit, is not reported working past its limit",
            cites: &["118", "213"],
            run: working_past_its_limit_from_the_resume,
        },
        Scenario {
            name: "hibernation: Hibernating again: a resumed talk agent quiet for its hibernate time hibernates again, and its second resume's agent is talk:1.2",
            cites: &["212", "213"],
            run: hibernating_again,
        },
        Scenario {
            name: "hibernation: Spent after a resume: a code agent resumed by a message \"use notes.md\" stops at its account's usage limit with no account of its pool reaching its conversation, and code starts afresh with flume's words, then the start's, then \"use notes.md\"",
            cites: &["42", "146", "213"],
            run: spent_after_a_resume,
        },
        Scenario {
            name: "hibernation: A hibernating research place done: a caller's done of a place whose talk hibernates, its kind landing nothing, makes its work over with no agent closed through the terminal, and the next settle tidies it",
            cites: &["62", "114", "212"],
            run: a_hibernating_research_place_done,
        },
        Scenario {
            name: "hibernation: Two messages and an end while asleep: east/ops' talk hibernates, two messages and a fix's end come for east/ops, and one resume starts by delivery, its prompt the three as one batch each with its confirm then the way to stop short, each recorded handed once the prompt is received, status giving the resume by delivery",
            cites: &["43", "132", "213", "214"],
            run: two_messages_and_an_end_while_asleep,
        },
        Scenario {
            name: "hibernation: A resume that never began: east/ops' resume by delivery read never begun lets its claims go, records nothing handed, and the start after it carries the same batch",
            cites: &["146", "213", "214"],
            run: a_delivery_resume_that_never_began,
        },
        Scenario {
            name: "hibernation: Handed meanwhile: a message the resume by delivery waited for room for, collected by east/ops' inbox before the resume fills its prompt, leaves the resume's prompt flume's words for a bare resume then the way to stop short",
            cites: &["43", "213", "214"],
            run: handed_meanwhile,
        },
    ]
}

/// The research place `name`'s talk start `start`.
pub(super) fn talk_of(name: &str, start: u32) -> Identity {
    World::identity("research", name, "talk", start)
}

/// The patch place `name`'s code start `start`.
pub(super) fn patch_code(name: &str, start: u32) -> Identity {
    World::identity("patch", name, "code", start)
}

/// The research place `name` of the kind whose talk hibernates, launched
/// with no settings and begun.
pub(super) fn research(world: &World, name: &str) -> Result<PlaceId, String> {
    world.researching(launch("research", name, Some("weigh the options")))
}

/// The stage `stage` of the place `id` as its held state gives it.
pub(super) fn stage_of(world: &World, id: &PlaceId, stage: &str) -> Result<StageHeld, String> {
    world
        .held(id)
        .ok_or("no held state")?
        .stages
        .into_iter()
        .find(|held| held.name == stage)
        .ok_or_else(|| format!("no stage {stage}"))
}

/// The start the stage `stage` of the place `id` holds now.
pub(super) fn start_now(world: &World, id: &PlaceId, stage: &str) -> Result<StartHeld, String> {
    stage_of(world, id, stage)?
        .start
        .ok_or_else(|| format!("{stage} holds no start"))
}

/// The hibernation the start of the stage `stage` records.
pub(super) fn hibernation(
    world: &World,
    id: &PlaceId,
    stage: &str,
) -> Result<Option<HibernationHeld>, String> {
    Ok(start_now(world, id, stage)?.hibernated)
}

/// The agents the fake terminal was asked to close.
pub(super) fn closed(world: &World) -> Vec<String> {
    world.terminal.log.of("close")
}

pub(super) fn taken(answer: &Answer) -> Outcome {
    match answer.refusal() {
        Some(reason) => Err(format!("the act was refused: {reason}")),
        None => Ok(()),
    }
}

/// talk reads hibernating since `since` for `why`, its start not live and
/// its end none, its starts still `starts`.
pub(super) fn hibernating(
    world: &World,
    id: &PlaceId,
    since: Seconds,
    why: HibernatedBy,
    starts: u32,
) -> Outcome {
    let stage = stage_of(world, id, "talk")?;
    let start = stage.start.clone().ok_or("talk holds no start")?;
    ensure_eq!(
        (
            stage.state,
            stage.starts,
            stage.end.is_none(),
            !start.exited(),
            start.hibernated.map(|held| (held.since, held.why))
        ),
        (
            StageState::Hibernating,
            starts,
            true,
            false,
            Some((since, why))
        ),
        "talk's state, its starts, whether its end is none, whether its start is live, and its hibernation"
    );
    Ok(())
}

fn a_conversation_hibernated_at_its_callers_word(_: &()) -> Outcome {
    let world = World::new();
    let id = research(&world, "one")?;
    world.host.advance(10 * 60);
    let at = world.host.now();
    taken(&world.engine().hibernate(&id, false))?;
    ensure_eq!(
        closed(&world),
        vec![format!("close {}", talk_of("one", 1))],
        "the agents closed"
    );
    hibernating(&world, &id, at, HibernatedBy::Caller, 1)
}

fn a_working_agent(_: &()) -> Outcome {
    let world = World::new();
    let id = research(&world, "one")?;
    let talk = talk_of("one", 1);
    world.terminal.set_state(&talk, AgentState::Working);
    let reason = refused(&world.engine().hibernate(&id, false))?;
    ensure!(
        reason.contains(&talk.to_string()) && reason.contains("not quiet"),
        "the refusal names not the agent not quiet: {reason}"
    );
    ensure_eq!(closed(&world), Vec::<String>::new(), "the agents closed");
    ensure_eq!(
        (
            world.stage_state(&id, "talk"),
            hibernation(&world, &id, "talk")?
        ),
        (Some(StageState::Begun), None),
        "talk after the refusal"
    );
    let at = world.host.now();
    taken(&world.engine().hibernate(&id, true))?;
    ensure_eq!(
        closed(&world),
        vec![format!("close {talk}")],
        "the agents closed"
    );
    hibernating(&world, &id, at, HibernatedBy::Caller, 1)
}

fn refused_hibernates(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let fix = World::id("fix", "one");
    world.settle(&fix);
    let before = world.held(&fix);
    let reason = refused(&world.engine().hibernate(&fix, false))?;
    ensure!(
        reason.contains(&fix.to_string()) && reason.contains("does not hibernate"),
        "the refusal names not the place and that its kind does not hibernate its stage: {reason}"
    );
    ensure_eq!(world.held(&fix), before, "the fix after the refusal");
    let id = research(&world, "one")?;
    taken(&world.engine().hibernate(&id, false))?;
    let closes = closed(&world).len();
    let before = world.held(&id);
    let reason = refused(&world.engine().hibernate(&id, true))?;
    ensure!(
        reason.contains(&id.to_string()) && reason.contains("no live agent"),
        "the refusal names not the place and that it has no live agent: {reason}"
    );
    ensure_eq!(
        world.held(&id),
        before,
        "the research place after the refusal"
    );
    ensure_eq!(closed(&world).len(), closes, "the agents closed");
    Ok(())
}

fn room_freed(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(1));
    let id = research(&world, "one")?;
    world.settle(&id);
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    let two = World::id("fix", "two");
    world.settle(&two);
    ensure_eq!(
        world.stage_state(&two, "code"),
        Some(StageState::WaitingForRoom),
        "two's code while talk runs"
    );
    world.host.advance(HOUR);
    let at = world.host.now();
    world.settle(&id);
    hibernating(&world, &id, at, HibernatedBy::Idle, 1)?;
    ensure!(
        world
            .stage_state(&two, "code")
            .is_some_and(StageState::running),
        "two's code did not start in the room talk freed: {:?}",
        world.stage_state(&two, "code")
    );
    Ok(())
}

/// What a hibernate asked during a message answered, and the start's
/// mark that the message is being handed as it then stood.
type During = (Answer, Option<Seconds>);

fn asking_own_work_a_tell_refuse_a_callers_hibernate(_: &()) -> Outcome {
    let world = World::new();
    let id = research(&world, "one")?;
    let talk = talk_of("one", 1);
    world.agent.set_asking(&talk, Reading::Yes);
    let reason = refused(&world.engine().hibernate(&id, false))?;
    ensure!(
        reason.contains("not quiet"),
        "the refusal names not the agent asking: {reason}"
    );
    world.agent.set_asking(&talk, Reading::No);
    world.agent.set_own_work(&talk, Reading::Yes);
    let reason = refused(&world.engine().hibernate(&id, false))?;
    ensure!(
        reason.contains("not quiet"),
        "the refusal names not the agent's own work: {reason}"
    );
    world.agent.set_own_work(&talk, Reading::No);
    // A message at its address that its agent has not confirmed.
    let key = world.message(&id, "ops", "go on")?;
    let reason = refused(&world.engine().hibernate(&id, false))?;
    ensure!(
        reason.contains(&format!("has not confirmed {key}")) && reason.contains(&talk.to_string()),
        "the refusal names not the message unconfirmed: {reason}"
    );
    ensure_eq!(
        (world.stage_state(&id, "talk"), closed(&world).len()),
        (Some(StageState::Begun), 0),
        "talk, and the agents closed"
    );
    world.confirm_every(&world.address(&id)?);
    // An answer handed to the agent kept open for it while it works: the
    // caller's hibernate asked while it waits for the agent to take it.
    let secret = start_now(&world, &id, "talk")?.secret;
    let asked = world.engine.needs(
        &talk.to_string(),
        &secret.0,
        QUESTION,
        StopKind::NeedsAnswer,
    );
    ensure!(asked.refusal().is_none(), "the stop-short: {asked:?}");
    world.settle(&id);
    world.terminal.set_state(&talk, AgentState::Working);
    let during: Arc<Mutex<Option<During>>> = Arc::default();
    let into = during.clone();
    let other = world.engine();
    let (place, store, terminal, who) = (
        id.clone(),
        world.store.clone(),
        world.terminal.clone(),
        talk.clone(),
    );
    world.host.at_next_sleep(move || {
        // The agent is quiet while the hibernate is asked, so the mark
        // alone refuses it.
        terminal.set_state(&who, AgentState::Waiting);
        let answer = other.hibernate(&place, false);
        let mark = store.held(&place).and_then(|held| {
            held.stages
                .into_iter()
                .find_map(|stage| stage.start)
                .and_then(|start| start.handing)
        });
        *into.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some((answer, mark));
    });
    taken(
        &world
            .engine()
            .retry(&id, flume_core::Retry::Current, Some("go on".into()), false),
    )?;
    let (answer, mark) = during
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take()
        .ok_or("the hibernate was not asked during the answer")?;
    ensure!(mark.is_some(), "the start was not marked handing");
    let reason = refused(&answer)?;
    ensure!(
        reason.contains("an answer is being handed") && reason.contains(&talk.to_string()),
        "the refusal names not the answer being handed: {reason}"
    );
    ensure_eq!(
        (
            start_now(&world, &id, "talk")?.handing,
            world.stage_state(&id, "talk"),
            closed(&world).len()
        ),
        (None, Some(StageState::Begun), 0),
        "the mark once the answer was handed, talk, and the agents closed"
    );
    taken(&world.engine().hibernate(&id, false))
}

/// flume's own hibernate time, an hour.
const HOUR: Seconds = flume_core::HIBERNATE_AFTER;

/// The host's agents running, as status gives them.
fn running(world: &World) -> Result<u32, String> {
    match world.engine().status(None) {
        Answer::Status { host, .. } => Ok(host.running),
        other => Err(format!("status answered {other:?}")),
    }
}

/// Settles the place each `step` seconds until `until` seconds have
/// passed, each reading talk not yet hibernated.
fn settle_through(
    world: &World,
    id: &PlaceId,
    step: Seconds,
    until: Seconds,
    stage: &str,
) -> Outcome {
    let mut passed = 0;
    while passed + step <= until {
        world.host.advance(step);
        passed += step;
        world.settle(id);
        ensure!(
            world.stage_state(id, stage) != Some(StageState::Hibernating),
            "{stage} hibernated {passed} seconds on"
        );
    }
    Ok(())
}

fn an_hour_after_the_last_turn(_: &()) -> Outcome {
    let world = World::new();
    let id = research(&world, "one")?;
    world.settle(&id);
    ensure_eq!(running(&world)?, 1, "agents running while talk runs");
    settle_through(&world, &id, 10 * 60, HOUR - 10 * 60, "talk")?;
    world.host.advance(10 * 60);
    let at = world.host.now();
    world.settle(&id);
    ensure_eq!(
        closed(&world),
        vec![format!("close {}", talk_of("one", 1))],
        "the agents closed"
    );
    hibernating(&world, &id, at, HibernatedBy::Idle, 1)?;
    ensure_eq!(running(&world)?, 0, "agents running once talk hibernated");
    Ok(())
}

fn a_turn_between_two_settles(_: &()) -> Outcome {
    let world = World::new();
    let id = research(&world, "one")?;
    let talk = talk_of("one", 1);
    world.settle(&id);
    let t = world.host.now();
    ensure_eq!(
        start_now(&world, &id, "talk")?.first_quiet,
        Some(t),
        "talk's quiet from flume's first reading of it"
    );
    // A turn no settle reads: the agent works and is quiet again by the
    // time its own quiet starts a settle, at t plus 50 minutes.
    world.terminal.set_state(&talk, AgentState::Working);
    world.host.advance(50 * 60);
    world.terminal.set_state(&talk, AgentState::Waiting);
    taken(&world.engine().settle_on_quiet(&id))?;
    world.host.advance(20 * 60);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::Begun),
        "talk at t plus 70 minutes"
    );
    world.host.advance(40 * 60);
    world.settle(&id);
    hibernating(&world, &id, t + 110 * 60, HibernatedBy::Idle, 1)
}

fn asking_own_work_a_tell_hold_a_settle_off(_: &()) -> Outcome {
    let world = World::new();
    let id = research(&world, "one")?;
    let talk = talk_of("one", 1);
    world.settle(&id);
    for (what, set, clear) in [
        (
            "asking",
            Box::new(|world: &World, talk: &Identity| world.agent.set_asking(talk, Reading::Yes))
                as Box<dyn Fn(&World, &Identity)>,
            Box::new(|world: &World, talk: &Identity| world.agent.set_asking(talk, Reading::No))
                as Box<dyn Fn(&World, &Identity)>,
        ),
        (
            "its own work",
            Box::new(|world: &World, talk: &Identity| world.agent.set_own_work(talk, Reading::Yes)),
            Box::new(|world: &World, talk: &Identity| world.agent.set_own_work(talk, Reading::No)),
        ),
    ] {
        world.host.advance(HOUR - 60);
        set(&world, &talk);
        world.host.advance(60);
        world.settle(&id);
        ensure_eq!(
            (world.stage_state(&id, "talk"), closed(&world).len()),
            (Some(StageState::Begun), 0),
            format!("talk past its time while {what}")
        );
        world.host.advance(HOUR);
        world.settle(&id);
        ensure_eq!(
            world.stage_state(&id, "talk"),
            Some(StageState::Begun),
            format!("talk an hour on while {what}")
        );
        clear(&world, &talk);
        world.settle(&id);
        settle_through(&world, &id, 20 * 60, HOUR - 20 * 60, "talk")?;
    }
    // A message at its address that its agent has not confirmed: no settle
    // hibernates it, and once it is confirmed its quiet starts again.
    world.message(&id, "ops", "go on")?;
    settle_through(&world, &id, 20 * 60, 2 * HOUR, "talk")?;
    world.confirm_every(&world.address(&id)?);
    world.settle(&id);
    settle_through(&world, &id, 20 * 60, HOUR - 20 * 60, "talk")?;
    world.host.advance(20 * 60);
    let at = world.host.now();
    world.settle(&id);
    hibernating(&world, &id, at, HibernatedBy::Idle, 1)
}

fn zero_never_hibernates_on_idling(_: &()) -> Outcome {
    let world = World::new();
    let mut given = launch("research", "one", Some("weigh the options"));
    given
        .settings
        .insert("talk".into(), super::agent_settings::hibernates_after("0"));
    let id = world.researching(given)?;
    settle_through(&world, &id, HOUR, 24 * HOUR, "talk")?;
    ensure_eq!(
        (world.stage_state(&id, "talk"), closed(&world).len()),
        (Some(StageState::Begun), 0),
        "talk a day on"
    );
    Ok(())
}

fn a_stage_whose_kind_does_not_hibernate_it(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "chat",
            false,
            vec![stage("talk", None, "Talk {{name}} over.\n\n{{brief}}")],
        )],
    );
    launched(&world.engine.launch(&launch("chat", "one", Some("x"))))?;
    let id = World::id("chat", "one");
    world.settle(&id);
    settle_through(&world, &id, HOUR, 24 * HOUR, "talk")?;
    let start = start_now(&world, &id, "talk")?;
    ensure_eq!(
        (
            world.stage_state(&id, "talk"),
            closed(&world).len(),
            !start.exited(),
            start.hibernated
        ),
        (Some(StageState::Begun), 0, true, None),
        "talk a day on"
    );
    world.keeps(&id);
    taken(&world.engine().finish(&id, false))?;
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::Finished),
        "talk once its caller finished it"
    );
    Ok(())
}

fn two_settles_at_once(_: &()) -> Outcome {
    let world = World::new();
    let id = research(&world, "one")?;
    world.settle(&id);
    world.host.advance(HOUR);
    let at = world.host.now();
    let other = world.engine();
    let place = id.clone();
    world.store.before_next_write(move || {
        other.settle(Some(&place));
    });
    world.settle(&id);
    ensure_eq!(
        closed(&world),
        vec![format!("close {}", talk_of("one", 1))],
        "the agents closed"
    );
    hibernating(&world, &id, at, HibernatedBy::Idle, 1)
}

/// The patch place `name` whose code stopped short needing an answer at
/// the time given, settled, its agent kept open.
pub(super) fn patch_asking(world: &World, name: &str) -> Result<(PlaceId, Seconds), String> {
    patch_asking_unstalled(world, name, None)
}

/// The same, the place stalled only `stall_after` where it is given.
pub(super) fn patch_asking_unstalled(
    world: &World,
    name: &str,
    stall_after: Option<Seconds>,
) -> Result<(PlaceId, Seconds), String> {
    let id = world.patching_unstalled(name, stall_after)?;
    let at = stops_short(
        world,
        &id,
        0,
        &patch_code(name, 1),
        QUESTION,
        StopKind::NeedsAnswer,
    )?;
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::EndedShort),
        "code once it stopped short"
    );
    Ok((id, at))
}

/// The place waits on its caller's answer to `stage`, since `since`.
pub(super) fn waits_on_its_answer(
    world: &World,
    id: &PlaceId,
    stage: &str,
    since: Seconds,
) -> Outcome {
    let waiting = world
        .status(id)?
        .waiting_on
        .ok_or("the place waits on nobody")?;
    ensure_eq!(
        (
            waiting.act,
            waiting.stage.as_deref(),
            waiting.why,
            waiting.since
        ),
        (Act::Retry, Some(stage), Waits::Answer, Some(since)),
        "the move the place waits on"
    );
    Ok(())
}

fn a_code_stage_kept_open_its_hour(_: &()) -> Outcome {
    let world = World::new();
    let (id, at) = patch_asking(&world, "one")?;
    let who = patch_code("one", 1);
    world.host.advance(KEEP_OPEN);
    world.settle(&id);
    let then = at + KEEP_OPEN;
    let code = stage_of(&world, &id, "code")?;
    ensure_eq!(
        code.end.as_ref().and_then(|end| end.closed),
        Some(SessionClosed {
            at: then,
            by: ClosedBy::Hibernated,
            ended_at: Some(then),
            left_in_pane: false,
        }),
        "code's close"
    );
    ensure_eq!(
        closed(&world),
        vec![format!("close {who}")],
        "the agents closed"
    );
    let start = code.start.ok_or("code holds no start")?;
    ensure_eq!(
        (
            code.state,
            !start.exited(),
            start.hibernated.map(|held| (held.since, held.why))
        ),
        (
            StageState::EndedShort,
            false,
            Some((then, HibernatedBy::KeptOpen))
        ),
        "code's state, whether its start is live, and its hibernation"
    );
    waits_on_its_answer(&world, &id, "code", at)
}

fn a_stop_of_an_agent_let_go(_: &()) -> Outcome {
    // The store takes all of the stop, or refuses once what became of the
    // close that it asked for.
    stops_an_agent_let_go(None)?;
    stops_an_agent_let_go(Some("the store's disk is full"))
}

/// Stops the agent of a stage that was let go to hibernate, whose close's end
/// the store refuses once in `full` where it is given, and answers the stage
/// after its exit and a restart.
fn stops_an_agent_let_go(full: Option<&'static str>) -> Outcome {
    let world = World::new();
    let who = patch_code("one", 1);
    world.agent.set_session(&who, "s-1");
    let carried = Carry::Yes {
        session: "s-1".into(),
    };
    world.agent.carry_to(FakeAgent::LOGIN, carried);
    let (id, _) = patch_asking(&world, "one")?;
    world.terminal.set_state(&who, AgentState::Working);
    world.host.advance(KEEP_OPEN);
    world.settle(&id);
    let closed_by = |when: &str| -> Result<(ClosedBy, bool), String> {
        let end = stage_of(&world, &id, "code")?.end;
        let closed = end.and_then(|end| end.closed);
        let closed = closed.ok_or(format!("code has no close {when}"))?;
        Ok((closed.by, hibernation(&world, &id, "code")?.is_some()))
    };
    ensure_eq!(
        closed_by("once let go")?,
        (ClosedBy::Hibernated, true),
        "code's close and whether it hibernates, once let go"
    );
    world.terminal.hold_exit(&who);
    if let Some(full) = full {
        let drive = world.drive.clone();
        world
            .terminal
            .during_next_close(move || drive.refuse_next(full));
        let reason = refused(&world.engine().stop(&id, true))?;
        ensure!(reason.contains(full), "{reason}");
    } else {
        taken(&world.engine().stop(&id, true))?;
    }
    let stopped = (ClosedBy::Stopped, false);
    ensure_eq!(closed_by("once stopped")?, stopped, "once stopped");
    world.terminal.send_exit(&who, Exit::Gone);
    world.settle(&id);
    ensure_eq!(closed_by("after the exit")?, stopped, "after its exit");
    world.restart();
    world.settle(&id);
    ensure_eq!(closed_by("after a restart")?, stopped, "after a restart");
    let answering = Answering {
        key: Some(code_key()),
        ..Answering::default()
    };
    let reason = refused(&world.engine().message_answering(&id, "yes", &answering))?;
    ensure!(reason.contains("give the answer as a retry"), "{reason}");
    taken(&world.engine().message(&id, "yes"))?;
    world.settle(&id);
    ensure_eq!(
        (
            start_now(&world, &id, "code")?.identity,
            world.terminal.log.count("open")
        ),
        (who, 1),
        "code's start and the agents opened, once it was answered"
    );
    Ok(())
}

fn a_stop_of_a_stage_that_hibernates(_: &()) -> Outcome {
    let world = World::new();
    let id = research(&world, "one")?;
    let talk = talk_of("one", 1);
    world.terminal.hold_exit(&talk);
    taken(&world.engine().hibernate(&id, false))?;
    let stands = || -> Result<(Option<StageState>, bool), String> {
        let hibernates = hibernation(&world, &id, "talk")?.is_some();
        Ok((world.stage_state(&id, "talk"), hibernates))
    };
    ensure_eq!(
        stands()?,
        (Some(StageState::Begun), true),
        "talk before its agent's exit is heard, and whether it hibernates"
    );
    // Its terminal closed it, and flume reads it as running until its exit
    // is heard, so the stop is a forced one.
    taken(&world.engine().stop(&id, true))?;
    let stopped = (Some(StageState::Stopped), false);
    ensure_eq!(stands()?, stopped, "talk once stopped");
    world.terminal.send_exit(&talk, Exit::Gone);
    world.settle(&id);
    world.restart();
    world.settle(&id);
    ensure_eq!(stands()?, stopped, "talk after its exit and a restart");
    let reason = refused(&world.engine().resume(&id))?;
    ensure!(reason.contains("nothing to resume"), "{reason}");
    ensure_eq!(world.terminal.log.count("open"), 1, "the agents opened");
    Ok(())
}

fn let_go_otherwise_first(_: &()) -> Outcome {
    let world = World::new();
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("work-1", None), account("work-2", None)],
    );
    world.host.set_host_pool(Some("work"));
    let (id, at) = patch_asking(&world, "one")?;
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    let two = World::id("fix", "two");
    world.settle(&two);
    world.host.advance(20 * 60);
    stops_at_limit(&world, "two", 1, Some(at + 5 * 3600));
    world.settle(&two);
    world.settle(&id);
    let code = stage_of(&world, &id, "code")?;
    ensure_eq!(
        code.end
            .as_ref()
            .and_then(|end| end.closed)
            .map(|closed| closed.by),
        Some(ClosedBy::AccountSpent),
        "code's close"
    );
    ensure_eq!(
        code.start.and_then(|start| start.hibernated),
        None,
        "code's hibernation"
    );
    world.host.advance(KEEP_OPEN);
    world.settle(&id);
    ensure_eq!(
        hibernation(&world, &id, "code")?,
        None,
        "code's hibernation once its hour passed"
    );
    Ok(())
}

/// flume's words at a bare resume.
pub(super) const WOKEN: &str = "Your session hibernated and resumes here, with its conversation as it stood. Anything you had running in it then has stopped: read the place again before you carry on.";

/// The research place `name`'s talk start `start`, its `resume`th resume.
pub(super) fn talk_resumed(name: &str, start: u32, resume: u32) -> Identity {
    Identity {
        resume,
        ..talk_of(name, start)
    }
}

/// The research place `name` begun, its talk's first start's word naming
/// the session `s-1`, which the login environment's configuration home
/// reaches, hibernated at its caller's word; the time it hibernated.
pub(super) fn hibernated_talk(world: &World, name: &str) -> Result<(PlaceId, Seconds), String> {
    world.agent.set_session(&talk_of(name, 1), "s-1");
    world.agent.carry_to(
        FakeAgent::LOGIN,
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    let id = research(world, name)?;
    let at = world.host.now();
    taken(&world.engine().hibernate(&id, false))?;
    hibernating(world, &id, at, HibernatedBy::Caller, 1)?;
    Ok((id, at))
}

/// The prompt a resume is sent: `words`, then the way to stop short as
/// the fake agent gives it for `identity`.
pub(super) fn resume_prompt(world: &World, identity: &Identity, words: &str) -> String {
    format!(
        "{words}\n\n{}",
        flume_core::way_to_stop_short(world.agent.as_ref(), identity)
    )
}

/// talk's current start is `identity`, resumed by `by` with `words`, its
/// stage's starts still `starts`, carrying the session `s-1` of its start
/// `from`.
pub(super) fn resumed_as(
    world: &World,
    id: &PlaceId,
    identity: &Identity,
    by: ResumedBy,
    words: &str,
    starts: u32,
) -> Outcome {
    let stage = stage_of(world, id, "talk")?;
    let start = stage.start.clone().ok_or("talk holds no start")?;
    ensure_eq!(
        (&start.identity, start.n, stage.starts, !start.exited()),
        (identity, identity.start, starts, true),
        "talk's start, its number, the stage's starts and whether it is live"
    );
    let resume = start.resumes.last().ok_or("talk's start holds no resume")?;
    let kept = matches!(by, ResumedBy::Answer).then_some(words);
    // A message that resumes the stage is carried whole from its agent's
    // address, where it waits.
    let given = match by {
        ResumedBy::Message => {
            let address = world.address(id)?;
            let key = world
                .owing()
                .in_order()
                .filter(|delivery| {
                    delivery.key.contains(&address) && delivery.message.ends_with(words)
                })
                .last()
                .map(|delivery| delivery.key.clone())
                .ok_or("no message of the resume's words at the address")?;
            world.carried(&key, &address)?
        }
        _ => words.to_string(),
    };
    ensure_eq!(
        (
            &resume.identity,
            resume.by,
            resume.words.as_deref(),
            resume.conversation.carried,
            resume.conversation.cause
        ),
        (identity, by, kept, true, CarryCause::Hibernated),
        "talk's last resume"
    );
    ensure_eq!(
        (
            start.start_record.session.as_deref(),
            resumes_session(world, identity)?
        ),
        (Some("s-1"), Some("s-1".to_string())),
        "the session talk's resume's record names and its command resumes"
    );
    ensure_eq!(
        world.prompt(id, identity),
        Some(resume_prompt(world, identity, &given)),
        "the resume's prompt"
    );
    Ok(())
}

fn a_bare_resume(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = hibernated_talk(&world, "one")?;
    world.host.advance(3 * HOUR);
    taken(&world.engine().resume(&id))?;
    let resumed = talk_resumed("one", 1, 1);
    resumed_as(&world, &id, &resumed, ResumedBy::Caller, WOKEN, 1)?;
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::Begun),
        "talk once resumed"
    );
    Ok(())
}

fn a_resume_of_nothing_hibernating(_: &()) -> Outcome {
    let world = World::new();
    let id = research(&world, "one")?;
    let before = world.held(&id);
    let opens = world.terminal.log.count("open");
    let reason = refused(&world.engine().resume(&id))?;
    ensure!(
        reason.contains(&id.to_string()),
        "the refusal names not the place: {reason}"
    );
    ensure_eq!(
        (world.held(&id), world.terminal.log.count("open")),
        (before, opens),
        "the place and the agents opened after the refusal"
    );
    Ok(())
}

fn the_hibernated_account_spent(_: &()) -> Outcome {
    let world = World::new();
    fill_first_at_homes(&world);
    world.agent.carry_to(
        &home("work-2"),
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    world.agent.set_session(&talk_of("one", 1), "s-1");
    let id = research(&world, "one")?;
    ensure_eq!(
        super::account_pools::account_of(&world, &id, "talk"),
        super::account_pools::on("work", "work-1"),
        "talk's account"
    );
    taken(&world.engine().hibernate(&id, false))?;
    ensure_eq!(
        hibernation(&world, &id, "talk")?.and_then(|held| held.account),
        Some("work-1".to_string()),
        "the account talk hibernated under"
    );
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    let two = World::id("fix", "two");
    world.settle(&two);
    stops_at_limit(&world, "two", 1, Some(world.host.now() + 5 * HOUR));
    world.settle(&two);
    taken(&world.engine().resume(&id))?;
    let resumed = talk_resumed("one", 1, 1);
    resumed_as(&world, &id, &resumed, ResumedBy::Caller, WOKEN, 1)?;
    ensure_eq!(
        super::account_pools::account_of(&world, &id, "talk"),
        super::account_pools::on("work", "work-2"),
        "the account talk's resume runs on"
    );
    let held = world.held(&id).ok_or("no held state")?;
    ensure!(
        held.moves.iter().any(|moved| moved.from == "work-1"
            && moved.to == "work-2"
            && moved.on
                == MoveOn::Stage {
                    stage: "talk".into()
                }
            && moved.carried == Some(true)),
        "no move of talk from work-1 to work-2 carrying its conversation: {:?}",
        held.moves
    );
    Ok(())
}

fn waiting_for_room(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = hibernated_talk(&world, "one")?;
    world.host.set_bound(Some(1));
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    let two = World::id("fix", "two");
    world.settle(&two);
    ensure_eq!(
        world.stage_state(&two, "code"),
        Some(StageState::Begun),
        "two's code"
    );
    taken(&world.engine().resume(&id))?;
    let talk = stage_of(&world, &id, "talk")?;
    let room = talk.room.ok_or("talk waits for no room")?;
    ensure_eq!(
        (
            talk.state,
            room.words.as_deref(),
            room.carry.map(|carry| (carry.start, carry.cause))
        ),
        (
            StageState::WaitingForRoom,
            Some(WOKEN),
            Some((talk_of("one", 1), CarryCause::Hibernated))
        ),
        "talk while the host is at its bound"
    );
    world
        .terminal
        .kill(&World::identity("fix", "two", "code", 1));
    world.engine().settle(None);
    resumed_as(
        &world,
        &id,
        &talk_resumed("one", 1, 1),
        ResumedBy::Caller,
        WOKEN,
        1,
    )
}

fn a_process_runs_the_conversation(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = hibernated_talk(&world, "one")?;
    world.agent.live_runs("s-1", &[by_hand()]);
    taken(&world.engine().resume(&id))?;
    let talk = stage_of(&world, &id, "talk")?;
    ensure_eq!(
        (
            talk.state,
            talk.room.map(|room| room.live),
            world.terminal.opened(&talk_resumed("one", 1, 1)).is_some()
        ),
        (StageState::WaitingForRoom, Some(vec![by_hand()]), false),
        "talk while a person runs its session"
    );
    let status = world.status(&id)?;
    let named = serde_json::to_string(&status).map_err(|error| error.to_string())?;
    ensure!(
        named.contains("4242"),
        "status names not the process that runs talk's session: {named}"
    );
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::WaitingForRoom),
        "talk at a settle while the process runs"
    );
    world.agent.live_ended("s-1");
    world.settle(&id);
    resumed_as(
        &world,
        &id,
        &talk_resumed("one", 1, 1),
        ResumedBy::Caller,
        WOKEN,
        1,
    )
}

/// flume's words for a fresh start after a resume that could not carry
/// its conversation.
pub(super) const HIBERNATED_WORDS: &str = "The stage's earlier agent hibernated, and its conversation could not be carried, so this agent starts the stage afresh. What it committed is on the place's branch and what it left is in the place: read them and carry the stage on from there.";

/// talk's current start is its fresh start `n` after its start 1
/// hibernated, its prompt talk's with flume's words then `words` where the
/// resume gave any, resuming nothing, its conversation not carried for
/// `why`.
pub(super) fn afresh_after_hibernated(
    world: &World,
    id: &PlaceId,
    n: u32,
    words: Option<&str>,
    why: &str,
) -> Outcome {
    let stage = stage_of(world, id, "talk")?;
    let start = stage.start.clone().ok_or("talk holds no start")?;
    let fresh = talk_of("one", n);
    ensure_eq!(
        (
            &start.identity,
            stage.starts,
            start.resumes.is_empty(),
            start.start_record.session.clone(),
            resumes_session(world, &fresh)?
        ),
        (&fresh, n, true, None, None),
        "talk's fresh start, its starts, its resumes and the session it resumes"
    );
    ensure_eq!(
        start.conversation,
        Some(Conversation {
            from: 1,
            cause: CarryCause::Hibernated,
            carried: false,
            why: Some(why.to_string()),
        }),
        "talk's fresh start's conversation"
    );
    let given = match words {
        Some(words) => format!("\n\nA message to {}:\n{words}\n", world.address(id)?),
        None => String::new(),
    };
    ensure!(
        start
            .prompt
            .text
            .starts_with("Talk one over.\n\nweigh the options\n\n")
            && start.prompt.text.contains(HIBERNATED_WORDS)
            && start.prompt.text.contains(&given),
        "the fresh start's prompt is not talk's with flume's words before the resume's: {}",
        start.prompt.text
    );
    Ok(())
}

fn forty_days_hibernated(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = hibernated_talk(&world, "one")?;
    world.host.advance(40 * 24 * HOUR);
    let gone = "its transcript is gone, cleaned after thirty days";
    world
        .agent
        .carry_to(FakeAgent::LOGIN, Carry::No { why: gone.into() });
    taken(&world.engine().message(&id, "carry on"))?;
    afresh_after_hibernated(&world, &id, 2, Some("carry on"), gone)?;
    let agent = world.status(&id)?.agent.ok_or("status gives no agent")?;
    ensure_eq!(
        agent.conversation,
        Some(Conversation {
            from: 1,
            cause: CarryCause::Hibernated,
            carried: false,
            why: Some(gone.into()),
        }),
        "the conversation status gives"
    );
    Ok(())
}

fn a_resume_never_begun(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = hibernated_talk(&world, "one")?;
    world.agent.carried_starts_end();
    taken(&world.engine().resume(&id))?;
    world.settle(&id);
    let held = world.held(&id).ok_or("no held state")?;
    let why = held
        .uncarried
        .iter()
        .find(|read| read.stage == "talk" && read.start == 1)
        .map(|read| read.words.clone())
        .ok_or_else(|| {
            format!(
                "talk's resume was not recorded as not begun: {:?}",
                held.uncarried
            )
        })?;
    ensure!(
        why.contains("ended before it said it started"),
        "what the record says happened: {why}"
    );
    ensure!(
        !start_now(&world, &id, "talk")?.prompt.text.contains(WOKEN),
        "the fresh start was given a bare resume's words"
    );
    afresh_after_hibernated(&world, &id, 2, None, &why)
}

fn a_message_next_morning(_: &()) -> Outcome {
    let world = World::new();
    fill_first_at_homes(&world);
    world.agent.carry_to(
        &home("work-1"),
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    world.agent.set_session(&talk_of("one", 1), "s-1");
    let id = research(&world, "one")?;
    world.settle(&id);
    world.host.advance(HOUR);
    let at = world.host.now();
    world.settle(&id);
    hibernating(&world, &id, at, HibernatedBy::Idle, 1)?;
    world.host.advance(14 * HOUR);
    let answered = world.engine().message(&id, "where were we?");
    match &answered {
        Answer::Acted {
            act: Act::Message,
            status: Some(status),
            ..
        } if status.place == id => {}
        other => return Err(format!("the message answered {other:?}")),
    }
    resumed_as(
        &world,
        &id,
        &talk_resumed("one", 1, 1),
        ResumedBy::Message,
        "where were we?",
        1,
    )?;
    ensure_eq!(
        super::account_pools::account_of(&world, &id, "talk"),
        super::account_pools::on("work", "work-1"),
        "the account talk's resume runs on"
    );
    Ok(())
}

/// The key of the patch place's code's first stop-short.
fn code_key() -> EndKey {
    EndKey::Stage {
        stage: "code".into(),
        start: 1,
        state: StageState::EndedShort,
        answered: 0,
    }
}

/// The patch place `name`, its code's first start's word naming the
/// session `s-1`, which the login environment's configuration home
/// reaches, stopped short needing an answer and hibernated at the end of
/// its keep-open time; the time it stopped short.
pub(super) fn patch_hibernated(world: &World, name: &str) -> Result<(PlaceId, Seconds), String> {
    world.agent.set_session(&patch_code(name, 1), "s-1");
    world.agent.carry_to(
        FakeAgent::LOGIN,
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    let (id, at) = patch_asking(world, name)?;
    world.host.advance(KEEP_OPEN);
    world.settle(&id);
    ensure_eq!(
        hibernation(world, &id, "code")?.map(|held| held.why),
        Some(HibernatedBy::KeptOpen),
        "code's hibernation"
    );
    Ok((id, at))
}

/// code's current start is its first start's resume `1.<resume>`, given
/// the question then `answer` as its words, the stage's starts still 1,
/// resuming `s-1`.
pub(super) fn code_resumed(world: &World, id: &PlaceId, resume: u32, answer: &str) -> Outcome {
    let resumed = Identity {
        resume,
        ..patch_code("one", 1)
    };
    let stage = stage_of(world, id, "code")?;
    let start = stage.start.clone().ok_or("code holds no start")?;
    ensure_eq!(
        (&start.identity, start.n, stage.starts, !start.exited()),
        (&resumed, 1, 1, true),
        "code's start, its number, the stage's starts and whether it is live"
    );
    let words = format!("The question: {QUESTION}\n\nThe answer: {answer}");
    ensure_eq!(
        (
            start
                .resumes
                .last()
                .map(|resume| (resume.by, resume.words.clone())),
            start.start_record.session.as_deref()
        ),
        (Some((ResumedBy::Answer, Some(words.clone()))), Some("s-1")),
        "code's resume and the session it resumes"
    );
    ensure_eq!(
        world.prompt(id, &resumed),
        Some(resume_prompt(world, &resumed, &words)),
        "the resume's prompt"
    );
    Ok(())
}

fn the_answer_three_hours_later(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = patch_hibernated(&world, "one")?;
    world.host.advance(3 * HOUR);
    let at = world.host.now();
    let answering = Answering {
        key: Some(code_key()),
        by: Some("ops".into()),
        made: None,
        answers: None,
        asks_back: false,
        question: None,
    };
    taken(
        &world
            .engine()
            .message_answering(&id, "use notes.md", &answering),
    )?;
    let held = world.held(&id).ok_or("no held state")?;
    let answer = held
        .ends
        .iter()
        .find(|end| end.of.end_key() == code_key())
        .and_then(|end| end.answer.clone())
        .ok_or("no answer recorded on code's stop-short")?;
    ensure_eq!(
        (
            answer.words.as_str(),
            answer.act,
            answer.by.as_deref(),
            answer.key,
            answer.at,
            answer.session
        ),
        (
            "use notes.md",
            Act::Message,
            Some("ops"),
            Some(code_key()),
            at,
            None
        ),
        "the answer on code's stop-short"
    );
    code_resumed(&world, &id, 1, "use notes.md")?;
    world.settle(&id);
    world.commit("patch/one", &["notes.md"]);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Delivered),
        "code once its resumed agent committed"
    );
    Ok(())
}

fn an_answer_that_resumes_counts_from_the_answer(_: &()) -> Outcome {
    let world = World::new();
    world.agent.set_session(&patch_code("one", 1), "s-1");
    world.agent.carry_to(
        FakeAgent::LOGIN,
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    let id = world.patching("one")?;
    world
        .terminal
        .set_state(&patch_code("one", 1), AgentState::Working);
    let asked_at = world.commit("patch/one", &["patch.rs"]);
    stops_short(
        &world,
        &id,
        0,
        &patch_code("one", 1),
        QUESTION,
        StopKind::NeedsAnswer,
    )?;
    world
        .terminal
        .set_state(&patch_code("one", 1), AgentState::Waiting);
    world.settle(&id);
    world.host.advance(KEEP_OPEN);
    world.settle(&id);
    ensure_eq!(
        hibernation(&world, &id, "code")?.map(|held| held.why),
        Some(HibernatedBy::KeptOpen),
        "code's hibernation"
    );
    world.host.advance(HOUR);
    let at = world.host.now();
    let answering = Answering {
        key: Some(code_key()),
        by: Some("ops".into()),
        made: None,
        answers: None,
        asks_back: false,
        question: None,
    };
    taken(
        &world
            .engine()
            .message_answering(&id, "use notes.md", &answering),
    )?;
    code_resumed(&world, &id, 1, "use notes.md")?;
    let resumed = Identity {
        resume: 1,
        ..patch_code("one", 1)
    };
    world.terminal.set_state(&resumed, AgentState::Waiting);
    world.settle(&id);
    let start = start_now(&world, &id, "code")?;
    ensure_eq!(
        (
            world.stage_state(&id, "code"),
            &start.identity,
            start.asked.as_ref().map(|ask| (ask.at, ask.head.clone()))
        ),
        (
            Some(StageState::Begun),
            &resumed,
            Some((at, asked_at.clone()))
        ),
        "code, resumed on its answer and making no commit, its start and the ask it took"
    );
    ensure_eq!(
        start.last_ask().head,
        asked_at.clone(),
        "the head code's last ask holds"
    );
    let words = match world.engine().stop_check(&resumed.to_string()) {
        Answer::StopCheck { words } => words,
        other => return Err(format!("the stop check answered {other:?}")),
    }
    .ok_or("the resumed agent was not sent back")?;
    ensure!(
        words.contains("since the answer it took") && words.contains(&asked_at.0),
        "the words name not a commit past the head at the answer, {asked_at}: {words}"
    );
    Ok(())
}

/// The patch place `name` begun, its code's first start's word naming the
/// session `s-1`, which the login environment's configuration home
/// reaches.
fn patch_carrying(world: &World, name: &str) -> Result<PlaceId, String> {
    world.agent.set_session(&patch_code(name, 1), "s-1");
    world.agent.carry_to(
        FakeAgent::LOGIN,
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    world.patching(name)
}

fn working_past_its_limit_from_the_resume(_: &()) -> Outcome {
    let world = World::new();
    let id = patch_carrying(&world, "one")?;
    world.host.advance(10 * 60);
    taken(&world.engine().hibernate(&id, false))?;
    world.host.advance(2 * HOUR - 10 * 60);
    taken(&world.engine().resume(&id))?;
    let resumed = Identity {
        resume: 1,
        ..patch_code("one", 1)
    };
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code once resumed"
    );
    world.terminal.set_state(&resumed, AgentState::Working);
    world.host.advance(20 * 60);
    world.settle(&id);
    let start = start_now(&world, &id, "code")?;
    ensure_eq!(
        (&start.identity, start.past_limit),
        (&resumed, false),
        "code's resumed start and whether it works past its limit"
    );
    world.host.advance(15 * 60);
    world.settle(&id);
    ensure!(
        start_now(&world, &id, "code")?.past_limit,
        "code was not reported working past its limit 35 minutes after its resume"
    );
    Ok(())
}

fn hibernating_again(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = hibernated_talk(&world, "one")?;
    taken(&world.engine().message(&id, "go on"))?;
    let first = talk_resumed("one", 1, 1);
    world.settle(&id);
    ensure_eq!(
        (
            start_now(&world, &id, "talk")?.identity,
            world.stage_state(&id, "talk")
        ),
        (first.clone(), Some(StageState::Begun)),
        "talk's first resume"
    );
    world.settle(&id);
    world.confirm_every(&world.address(&id)?);
    world.settle(&id);
    world.host.advance(HOUR);
    let at = world.host.now();
    world.settle(&id);
    ensure_eq!(
        (
            world.stage_state(&id, "talk"),
            hibernation(&world, &id, "talk")?.map(|held| (held.since, held.why))
        ),
        (
            Some(StageState::Hibernating),
            Some((at, HibernatedBy::Idle))
        ),
        "talk an hour after its resume"
    );
    ensure!(
        closed(&world).contains(&format!("close {first}")),
        "talk's first resume's agent was not closed: {:?}",
        closed(&world)
    );
    taken(&world.engine().message(&id, "and now?"))?;
    resumed_as(
        &world,
        &id,
        &talk_resumed("one", 1, 2),
        ResumedBy::Message,
        "and now?",
        1,
    )?;
    let resumes = start_now(&world, &id, "talk")?.resumes;
    ensure_eq!(
        resumes
            .iter()
            .map(|resume| (resume.identity.to_string(), resume.words.clone()))
            .collect::<Vec<_>>(),
        vec![
            (first.to_string(), None),
            (talk_resumed("one", 1, 2).to_string(), None)
        ],
        "talk's resumes"
    );
    Ok(())
}

fn spent_after_a_resume(_: &()) -> Outcome {
    let world = World::new();
    fill_first_at_homes(&world);
    world.agent.carry_to(
        &home("work-1"),
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    world.agent.set_session(&patch_code("one", 1), "s-1");
    let id = world.patching("one")?;
    taken(&world.engine().hibernate(&id, false))?;
    world.host.advance(HOUR);
    taken(&world.engine().message(&id, "use notes.md"))?;
    let resumed = Identity {
        resume: 1,
        ..patch_code("one", 1)
    };
    world.settle(&id);
    ensure_eq!(
        start_now(&world, &id, "code")?.identity,
        resumed.clone(),
        "code's resumed start"
    );
    world.agent.set_spent(
        &resumed,
        Spent::Yes {
            until: Some(world.host.now() + 5 * HOUR),
            words: "a usage limit this test writes".into(),
        },
    );
    world.settle(&id);
    let start = start_now(&world, &id, "code")?;
    ensure_eq!(
        (start.identity, start.resumes.is_empty()),
        (patch_code("one", 2), true),
        "code's start after its resumed agent was spent"
    );
    let spent = "The stage's earlier agent stopped at its account's usage limit, and this agent starts the stage afresh. What it committed is on the place's branch and what it left is in the place: read them and carry the stage on from there.";
    ensure!(
        start.prompt.text.contains(&format!(
            "{spent}\n\nA message to {}:\nuse notes.md\n",
            world.address(&id)?
        )),
        "code's fresh start's prompt is not flume's words then the message: {}",
        start.prompt.text
    );
    Ok(())
}

/// A place whose talk hibernates waits on its caller's resume, a message
/// or its answer alone, so nothing is pending on it: a watch's settle
/// reads none of it (a-settle-reads-only-the-places-where-something-is-pending).
fn nothing_pending_while_asleep(_: &()) -> Outcome {
    let world = World::new();
    let (id, at) = hibernated_talk(&world, "one")?;
    world.host.advance(2 * 60 * 60);
    world.terminal.log.clear();
    world.agent.log.clear();
    match world.engine.settle_every(120) {
        Answer::Settled { places, .. } => ensure!(
            !places.contains(&id),
            "the watch's settle settled {id}: {places:?}"
        ),
        other => return Err(format!("the watch's settle answered {other:?}")),
    }
    let asked = [world.terminal.log.calls(), world.agent.log.calls()].concat();
    ensure!(
        !asked.iter().any(|call| call.contains("research--one")),
        "the watch's settle asked of the place: {asked:?}"
    );
    hibernating(&world, &id, at, HibernatedBy::Caller, 1)
}

fn a_hibernating_research_place_done(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = hibernated_talk(&world, "one")?;
    let closes = closed(&world).len();
    let answer = world.engine().done(&id, false);
    taken(&answer)?;
    ensure_eq!(closed(&world).len(), closes, "the agents closed");
    world.settle(&id);
    let phase = world.held(&id).map(|held| held.phase);
    ensure!(
        matches!(phase, None | Some(Phase::Tidied { .. })),
        "the place once settled after its done: {phase:?}"
    );
    ensure!(
        !world.place.log.of("remove").is_empty(),
        "the place was not removed: {:?}",
        world.place.log.calls()
    );
    Ok(())
}

/// east/ops' talk hibernated, a fix for `recipients` holding the host's
/// one room, so a resume waits for room: the fix.
fn the_room_held(world: &World, recipients: &[&str]) -> Result<PlaceId, String> {
    let busy = super::role_waking::fix_for(world, "busy", recipients)?;
    world.host.set_bound(Some(1));
    Ok(busy)
}

fn two_messages_and_an_end_while_asleep(_: &()) -> Outcome {
    let world = World::new();
    let id = ops_hibernated(&world)?;
    let busy = the_room_held(&world, &[OPS])?;
    let first = message_ops(&world, "First, the release.")?;
    let second = message_ops(&world, "Second, the notes.")?;
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::WaitingForRoom),
        "talk once messaged on a full host"
    );
    super::settling::deliver_fix(&world, &busy);
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    world.settle(&busy);
    world.settle(&id);
    let resumed = Identity {
        resume: 1,
        ..ops_talk(1)
    };
    let start = start_now(&world, &id, "talk")?;
    ensure_eq!(&start.identity, &resumed, "talk's start");
    let resume = start.resumes.last().ok_or("talk's start holds no resume")?;
    ensure_eq!(
        (resume.by, resume.words.as_deref()),
        (ResumedBy::Delivery, None),
        "talk's resume"
    );
    let prompt = &start.prompt.text;
    let way = flume_core::way_to_stop_short(world.agent.as_ref(), &resumed);
    let release = prompt.find("First, the release.");
    let notes = prompt.find("Second, the notes.");
    let delivered = prompt.find("fix--busy");
    ensure!(
        release < notes && notes < delivered && release.is_some(),
        "the batch's items in order: {prompt}"
    );
    ensure_eq!(
        prompt.matches("flume confirm").count(),
        3,
        "the confirms the prompt gives"
    );
    ensure!(
        prompt.find(&way) > delivered,
        "the way to stop short after the batch: {prompt}"
    );
    world.settle(&id);
    let end = world
        .delivery_key("fix--busy", "stage/code/1/delivered")
        .ok_or("no delivery of the fix's end")?;
    for key in [&first, &second, &end] {
        ensure_eq!(
            handovers_to_ops(&world, key),
            1,
            "{key}'s hand-overs to east/ops"
        );
    }
    let status = world.status(&id)?;
    ensure_eq!(
        status.stages[0].resumes.last().map(|resume| resume.by),
        Some(ResumedBy::Delivery),
        "the resume status gives"
    );
    ensure_eq!(
        world.terminal.notices(OPS),
        Vec::<String>::new(),
        "notices typed to east/ops"
    );
    Ok(())
}

fn a_delivery_resume_that_never_began(_: &()) -> Outcome {
    let world = World::new();
    let id = ops_hibernated(&world)?;
    world.agent.carried_starts_end();
    let key = message_ops(&world, "Are you there?")?;
    ensure_eq!(handovers_to_ops(&world, &key), 0, "hand-overs once resumed");
    world.settle(&id);
    let held = world.held(&id).ok_or("no held state")?;
    ensure!(
        held.uncarried
            .iter()
            .any(|read| read.stage == "talk" && read.start == 1),
        "talk's resume was not read never begun: {:?}",
        held.uncarried
    );
    let start = start_now(&world, &id, "talk")?;
    ensure_eq!(start.identity, ops_talk(2), "the start after the resume");
    ensure!(
        start.prompt.text.contains("Are you there?"),
        "the fresh start's prompt carries not the batch: {}",
        start.prompt.text
    );
    world.settle(&id);
    ensure_eq!(
        handovers_to_ops(&world, &key),
        1,
        "hand-overs once the fresh start took the batch"
    );
    let resumed = Identity {
        resume: 1,
        ..ops_talk(1)
    }
    .to_string();
    let claims = flume_seams::Claims::read(&*world.claims)?;
    ensure!(
        claims
            .iter()
            .all(|claim| claim.start.as_deref() != Some(resumed.as_str())),
        "the resume's claims stand: {claims:?}"
    );
    Ok(())
}

fn handed_meanwhile(_: &()) -> Outcome {
    let world = World::new();
    let id = ops_hibernated(&world)?;
    let busy = the_room_held(&world, &["operator"])?;
    let key = message_ops(&world, "First, the release.")?;
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::WaitingForRoom),
        "talk once messaged on a full host"
    );
    world.engine().inbox(OPS, None, false);
    ensure_eq!(handovers_to_ops(&world, &key), 1, "hand-overs by the inbox");
    taken(&world.engine().stop(&busy, true))?;
    world.settle(&id);
    let resumed = Identity {
        resume: 1,
        ..ops_talk(1)
    };
    let start = start_now(&world, &id, "talk")?;
    ensure_eq!(&start.identity, &resumed, "talk's start");
    ensure!(
        start
            .prompt
            .text
            .starts_with(&resume_prompt(&world, &resumed, WOKEN)),
        "the resume's prompt: {}",
        start.prompt.text
    );
    ensure!(
        !start.prompt.text.contains("First, the release."),
        "the resume's prompt carries a message handed meanwhile"
    );
    ensure_eq!(handovers_to_ops(&world, &key), 1, "hand-overs once resumed");
    Ok(())
}

pub(super) fn a_hibernated_agent_waiting_on_its_answer(_: &()) -> Outcome {
    let world = World::new();
    let id = ops_talking(&world)?;
    stops_short(
        &world,
        &id,
        0,
        &ops_talk(1),
        QUESTION,
        StopKind::NeedsAnswer,
    )?;
    world.settle(&id);
    world.host.advance(KEEP_OPEN);
    world.settle(&id);
    let talk = stage_of(&world, &id, "talk")?;
    ensure_eq!(
        (
            talk.state,
            talk.start
                .and_then(|start| start.hibernated)
                .map(|held| held.why)
        ),
        (StageState::EndedShort, Some(HibernatedBy::KeptOpen)),
        "talk once kept open its time"
    );
    let opens = world.terminal.log.count("open");
    let key = message_ops(&world, "A note for later.")?;
    world.settle(&id);
    ensure_eq!(
        (
            world.stage_state(&id, "talk"),
            world.terminal.log.count("open"),
            handovers_to_ops(&world, &key)
        ),
        (Some(StageState::EndedShort), opens, 0),
        "talk, the agents opened and the message's hand-overs once messaged"
    );
    taken(&world.engine().message(&id, "Ship it."))?;
    let start = start_now(&world, &id, "talk")?;
    ensure_eq!(
        start.resumes.last().map(|resume| resume.by),
        Some(ResumedBy::Answer),
        "what resumed talk"
    );
    let item = world.carried(&key, OPS)?;
    ensure!(
        start.prompt.text.starts_with(&format!(
            "The question: {QUESTION}\n\nThe answer: Ship it.\n\n{item}"
        )),
        "the answer's resume's prompt: {}",
        start.prompt.text
    );
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(
        world.handovers(&key),
        vec![(OPS.to_string(), DeliveredBy::SessionStart)],
        "the message's hand-overs once the prompt was received"
    );
    Ok(())
}

pub(super) fn a_batch_the_terminal_could_not_hand(_: &()) -> Outcome {
    let world = World::new();
    world.agent.give_channel();
    let id = ops_talking(&world)?;
    world
        .agent
        .channel_not_reached(&ops_talk(1), Some("no socket is there"));
    let key = message_ops(&world, "A note for later.")?;
    settle_through(&world, &id, 10 * 60, 2 * HOUR, "talk")?;
    ensure_eq!(
        (world.typed(&ops_talk(1)).len(), world.handovers(&key)),
        (0, vec![]),
        "the lines typed into talk's pane and the message's hand-overs"
    );
    world.engine().inbox(OPS, None, true);
    settle_through(&world, &id, 10 * 60, HOUR - 10 * 60, "talk")?;
    world.host.advance(20 * 60);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::Hibernating),
        "talk once quiet its hibernate time again"
    );
    Ok(())
}
