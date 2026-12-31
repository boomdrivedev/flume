//! The talk of an open elaboration that waits for its person as long as they
//! need: its questions out for half an hour and for a night, their answer or a
//! message of theirs, and a session that is gone. An agent that hangs with no
//! question out still ends short
//! (an-elaborations-talk-hibernates-once-idle-past-its-prompt-caches-lifetime,
//! an-agent-that-needs-an-answer-is-kept-open-for-a-time,
//! a-message-reaches-its-agent-or-waits-and-never-answers-its-question).

use super::asking_back::asks;
use super::elaborations::{concluding, does_messages, launch_of, sent, GO_ON};
use super::open_sessions::stops_short;
use super::proposing_stages::{
    conclude_of, draft_of, drafting_in, paper, stage_of, studying_in, talking_in, ELABORATION,
    WHICH_STORE,
};
use super::question_moves::{answer_moves, answered_done, question, taken_now};
use super::question_sets::pick_on;
use super::world::World;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, Answering, ElaborationStands, Signature, KEEP_OPEN};
use flume_fakes::FakeAgent;
use flume_seams::*;
use serde_json::{json, Value};

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "waiting talks: three questions out for a night: the talk of an open elaboration, delivering claims and in another run nothing, asks a set of three; 31 minutes later its question is open and its agent kept open, and 9 hours later it sleeps, holds no room, and status gives since when it waits and on whose answer; flume host started again, the answer goes on in the same session",
            cites: &["41", "42", "212", "213"],
            run: three_questions_for_a_night,
        },
        Scenario {
            name: "waiting talks: a computer that starts again within the hour: the talk's agent, kept open for its answer, is gone with the computer; the question stands 9 hours later, and the answer goes on in the same session",
            cites: &["42", "49"],
            run: a_computer_that_starts_again,
        },
        Scenario {
            name: "waiting talks: an agent that hangs beside it: gather of the same elaboration, which delivers commits, is quiet for 31 minutes with nothing made and no question out, and ends short in flume's words",
            cites: &["41"],
            run: an_agent_that_hangs,
        },
        Scenario {
            name: "waiting talks: a session that is gone: the talk had a message, a question with its answer and a version that waits, and sleeps on its second question; its transcript is gone as the answer comes, so a new agent starts, its prompt what was said so far in order, each once, then the answer, and its record keeps its own words alone",
            cites: &["42", "179", "213"],
            run: a_session_that_is_gone,
        },
        Scenario {
            name: "waiting talks: a member's message to a talk that sleeps on its question: sent while it sleeps, and in another run while its agent was kept open, it wakes the same session once, the question open; and the answer after it goes on there",
            cites: &["42", "212", "213"],
            run: a_message_to_a_talk_that_asks,
        },
    ]
}

/// Three questions as one set.
fn three() -> Value {
    json!({ "questions": [
        { "id": "who", "text": "Who may give a refund?", "answer": "one",
          "options": [
              { "id": "lead", "label": "The team's lead", "detail": "The lead says yes first." },
              { "id": "all", "label": "Everyone on support", "detail": "Nobody is asked first." }
          ] },
        { "id": "days", "text": "Within how many days?", "answer": "number",
          "least": 1, "most": 90, "unit": "days" },
        { "id": "how", "text": "How is it paid?", "answer": "one",
          "options": [
              { "id": "card", "label": "To the same card", "detail": "It takes three days." },
              { "id": "cash", "label": "In cash", "detail": "It is paid at the till." }
          ] }
    ] })
}

fn taken(answer: &Answer) -> Outcome {
    match answer.refusal() {
        Some(why) => Err(format!("refused: {why}")),
        None => Ok(()),
    }
}

/// The host's agents running, as status gives them.
fn running(world: &World) -> Result<u32, String> {
    match world.engine().status(None) {
        Answer::Status { host, .. } => Ok(host.running),
        other => Err(format!("status answered {other:?}")),
    }
}

/// The talk of an open elaboration begun, one of claims where `claims`, its
/// session s-1: its place, its stage, the stage's index and its agent.
fn talk(world: &World, claims: bool) -> Result<(PlaceId, &'static str, usize, Identity), String> {
    if !claims {
        let id = talking_in(world, false, Some(ELABORATION))?;
        return Ok((id, "conclude", 1, conclude_of(1)));
    }
    let session = "s-1".to_string();
    world.agent.set_session(&draft_of(1), &session);
    world
        .agent
        .carry_to(FakeAgent::LOGIN, Carry::Yes { session });
    let id = drafting_in(world, paper(false), Some(ELABORATION))?;
    Ok((id, "draft", 0, draft_of(1)))
}

/// The key of the newest question of `stage`.
fn key_of(world: &World, id: &PlaceId, stage: &str) -> Result<String, String> {
    let held = world.held(id).ok_or("no held state")?;
    let mut ends = held.ends.iter().rev();
    let asked = ends.find(|end| matches!(&end.of, EndOf::Stage { stage: of, .. } if of == stage));
    Ok(asked.ok_or("no question")?.of.end_key().to_string())
}

/// `stage` waits on its question `key` alone, its agent let go by `closed`, and
/// flume ended nothing of it.
fn stands_asking(
    world: &World,
    id: &PlaceId,
    stage: &str,
    key: &str,
    closed: Option<ClosedBy>,
) -> Outcome {
    let of = stage_of(world, id, stage)?;
    let end = of.end.ok_or("the stage has no end")?;
    ensure_eq!(
        (
            of.state,
            of.starts,
            end.needs,
            end.idle_since,
            end.closed.map(|closed| closed.by),
        ),
        (
            StageState::EndedShort,
            1,
            Some(StopKind::NeedsAnswer),
            None,
            closed,
        ),
        format!("{stage}'s state, its starts, what it needs and how its agent was let go")
    );
    ensure_eq!(key_of(world, id, stage)?, key.to_string(), "its question");
    ensure!(
        taken_now(world, id, key)?.contains(&"answer".to_string()),
        "the question takes no answer"
    );
    Ok(())
}

fn three_questions_for_a_night(_: &()) -> Outcome {
    for claims in [true, false] {
        let world = World::new();
        let (id, stage, index, who) = talk(&world, claims)?;
        let asked_at = world.host.now();
        taken(&asks(&world, &id, index, &three())?)?;
        world.terminal.set_state(&who, AgentState::Waiting);
        world.settle(&id);
        let key = key_of(&world, &id, stage)?;

        world.host.advance(31 * 60);
        world.settle(&id);
        stands_asking(&world, &id, stage, &key, None)?;

        world.host.advance(9 * 60 * 60);
        world.settle(&id);
        world.settle(&id);
        stands_asking(&world, &id, stage, &key, Some(ClosedBy::Hibernated))?;
        ensure_eq!(running(&world)?, 0, "the agents that hold room");
        let status = world.status(&id)?;
        let on = status.waiting_on.ok_or("status names no wait")?;
        let of = status.elaboration.ok_or("status names no elaboration")?;
        ensure_eq!(
            (on.why, on.stage.as_deref(), on.since, of.stands, of.since),
            (
                Waits::Answer,
                Some(stage),
                Some(asked_at),
                ElaborationStands::Waits,
                Some(asked_at),
            ),
            "what the talk waits on, and since when"
        );

        world.restarts_as_it_stood(&id)?;
        let picks = json!({
            "who": { "options": ["lead"] },
            "days": { "number": 30 },
            "how": { "options": ["cash"] },
        });
        let made = pick_on(&world, &id, &key, picks, None, 1)?;
        answer_moves(&world)?;
        answered_done(&world, &made)?;
        let start = stage_of(&world, &id, stage)?.start.ok_or("no start")?;
        ensure_eq!(
            (
                start.identity.start,
                start.identity.resume,
                start.start_record.session.as_deref(),
            ),
            (1, 1, Some("s-1")),
            format!("{stage}'s start, its resume and its session")
        );
        let prompt = world.prompt(&id, &start.identity).ok_or("no prompt")?;
        for answer in ["The team's lead", "30 days", "In cash"] {
            ensure!(prompt.contains(answer), "it lacks {answer}: {prompt}");
        }
    }
    Ok(())
}

fn a_computer_that_starts_again(_: &()) -> Outcome {
    for claims in [true, false] {
        let world = World::new();
        let (id, stage, index, who) = talk(&world, claims)?;
        stops_short(&world, &id, index, &who, WHICH_STORE, StopKind::NeedsAnswer)?;
        world.settle(&id);
        let key = key_of(&world, &id, stage)?;
        world.host.advance(10 * 60);
        world.terminal.forget_all();
        world.restart();
        world.settle(&id);
        world.host.advance(9 * 60 * 60);
        world.settle(&id);
        stands_asking(&world, &id, stage, &key, Some(ClosedBy::AgentEnded))?;

        let words = Some("the host's store".to_string());
        let current = flume_core::Retry::Current;
        taken(&world.engine().retry(&id, current, words, false))?;
        let start = stage_of(&world, &id, stage)?.start.ok_or("no start")?;
        ensure_eq!(
            start.start_record.session.as_deref(),
            Some("s-1"),
            format!("the session of {stage}'s start")
        );
        let prompt = world.prompt(&id, &start.identity).ok_or("no prompt")?;
        super::kept_words::in_order(&prompt, &[WHICH_STORE, "the host's store"])?;
    }
    Ok(())
}

fn an_agent_that_hangs(_: &()) -> Outcome {
    let world = World::new();
    world.agent.no_send_back();
    let id = studying_in(&world, Some(ELABORATION))?;
    world.settle(&id);
    world.host.advance(31 * 60);
    world.settle(&id);
    let gather = stage_of(&world, &id, "gather")?;
    ensure_eq!(
        (
            gather.state,
            gather.end.is_some_and(|end| end.idle_since.is_some()),
        ),
        (StageState::EndedShort, true),
        "gather's state, and whether flume ended it for its quiet agent"
    );
    Ok(())
}

fn a_session_that_is_gone(_: &()) -> Outcome {
    const SHOP: &str = "The shop closes at noon.";
    const HOW_LONG: &str = "How long is a line of the log kept?";
    let world = World::new();
    let (id, stage, index, who) = talk(&world, false)?;
    world.message(&id, "ada", SHOP)?;
    world.confirm_every(&world.address(&id)?);
    world.host.advance(60);
    let needs = StopKind::NeedsAnswer;
    stops_short(&world, &id, index, &who, WHICH_STORE, needs)?;
    world.settle(&id);
    world.host.advance(60);
    let by = Answering {
        by: Some("ada".into()),
        ..Answering::default()
    };
    let engine = world.engine();
    taken(&engine.message_answering(&id, "the host's store", &by))?;
    world.answers(&id, flume_fakes::FakeClaimStore::waiting(&["n@1"]));
    world.settle(&id);
    world.host.advance(60);
    stops_short(&world, &id, index, &who, HOW_LONG, needs)?;
    world.terminal.set_state(&who, AgentState::Waiting);
    world.settle(&id);
    world.host.advance(KEEP_OPEN);
    world.settle(&id);
    let key = key_of(&world, &id, stage)?;
    stands_asking(&world, &id, stage, &key, Some(ClosedBy::Hibernated))?;

    let gone = "its transcript is gone, cleaned after thirty days";
    world
        .agent
        .carry_to(FakeAgent::LOGIN, Carry::No { why: gone.into() });
    taken(&world.engine().message_answering(&id, "a year", &by))?;
    world.settle(&id);
    let start = stage_of(&world, &id, stage)?.start.ok_or("no start")?;
    ensure_eq!(
        (&start.identity, start.start_record.session.as_deref()),
        (&conclude_of(2), None),
        "the new agent, and the session that it goes on with"
    );
    let prompt = world.prompt(&id, &start.identity).ok_or("no prompt")?;
    super::kept_words::in_order(
        &prompt,
        &[
            SHOP,
            WHICH_STORE,
            "the host's store",
            "n@1",
            HOW_LONG,
            "a year",
        ],
    )?;
    let kept = start.words.unwrap_or_default();
    ensure!(
        kept.contains("a year") && !kept.contains(WHICH_STORE),
        "the words that the start's record keeps: {kept}"
    );
    Ok(())
}

fn a_message_to_a_talk_that_asks(_: &()) -> Outcome {
    for asleep in [true, false] {
        let world = World::new();
        let id = concluding(&world)?;
        let launch = launch_of(&world, &id)?;
        let who = conclude_of(1);
        stops_short(&world, &id, 1, &who, WHICH_STORE, StopKind::NeedsAnswer)?;
        world.terminal.set_state(&who, AgentState::Waiting);
        world.settle(&id);
        let key = key_of(&world, &id, "conclude")?;
        let sleeps = |world: &World| -> Outcome {
            world.host.advance(KEEP_OPEN);
            world.settle(&id);
            Ok(())
        };
        if asleep {
            sleeps(&world)?;
            stands_asking(&world, &id, "conclude", &key, Some(ClosedBy::Hibernated))?;
        }
        world.drive.commit(&[sent(GO_ON, &launch)?])?;
        let done = does_messages(&world, &Signature::Holds)?;
        ensure_eq!(done.answered.len(), 1, "the messages answered");
        if !asleep {
            stands_asking(&world, &id, "conclude", &key, None)?;
            sleeps(&world)?;
        }
        world.engine().settle(None);
        world.engine().settle(None);

        let start = stage_of(&world, &id, "conclude")?.start.ok_or("no start")?;
        ensure_eq!(
            (
                start.identity.start,
                start.identity.resume,
                start.start_record.session.as_deref(),
            ),
            (1, 1, Some("s-1")),
            format!("conclude's start, its resume and its session, asleep: {asleep}")
        );
        let prompt = world.prompt(&id, &start.identity).ok_or("no prompt")?;
        super::kept_words::in_order(
            &prompt,
            &[
                WHICH_STORE,
                "The shop closes at noon.",
                "Go on with what a page shows.",
            ],
        )?;
        ensure_eq!(question(&world, &id, &key)?.answer, None, "the answer");
        stands_asking(&world, &id, "conclude", &key, None)?;

        // It sleeps again, and the message that it read wakes it no more.
        world
            .terminal
            .set_state(&start.identity, AgentState::Waiting);
        world.settle(&id);
        world.host.advance(KEEP_OPEN);
        world.settle(&id);
        world.engine().settle(None);
        stands_asking(&world, &id, "conclude", &key, Some(ClosedBy::Hibernated))?;

        let words = Some("the host's store".to_string());
        let current = flume_core::Retry::Current;
        taken(&world.engine().retry(&id, current, words, false))?;
        let start = stage_of(&world, &id, "conclude")?.start.ok_or("no start")?;
        ensure_eq!(
            (
                start.identity.start,
                start.identity.resume,
                start.start_record.session.as_deref(),
            ),
            (1, 2, Some("s-1")),
            "conclude's start once it is answered, its resume and its session"
        );
    }
    Ok(())
}
