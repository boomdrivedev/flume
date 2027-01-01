//! A person who asks back on an agent's question in place of an answer, and
//! the moves of version 10, over the fakes: the question ends with no answer,
//! its agent goes on with what was asked, and what it made still counts
//! (a-question-has-one-form-in-each-store-and-on-each-page,
//! flume-host-does-a-members-move-once-while-its-question-takes-it).

use super::proposing_stages::{
    concluding, draft_of, drafting, stage_of, talking_in, waits_on_its_round,
};
use super::question_moves::{
    answer_moves, answered_done, answered_not_done, asking_key, fix_asking, fix_idled, fix_lost,
    question, store_id, taken_now, MEMBER,
};
use super::question_sets::refund;
use super::world::World;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, Answering, Retry};
use flume_fakes::FakeClaimStore;
use flume_seams::*;
use serde_json::{json, Value};

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "question moves: a person asks back: conclude stops short with a set and ada asks back what the second one costs, so its session goes on, kept open or asleep, with those words and the question's id, the store holds one QuestionAskedBack with what was picked and no answer, and the question takes no move; picked of an option that the set does not have it is refused naming it, and on a stage that flume ended short itself it is refused",
            cites: &["41", "42", "49"],
            run: a_person_asks_back,
        },
        Scenario {
            name: "question moves: asking back moves no count: draft proposes a@1, stops short, is asked back and goes quiet with nothing more, so a@1 counts and draft waits on its round",
            cites: &["42"],
            run: asking_back_moves_no_count,
        },
        Scenario {
            name: "question moves: a set is asked again: conclude, asked back, asks its set again with a reply and the id of the question before, under an id of its own that takes an answer; and a set that follows a question that was answered, or one that is no question of the place, is refused naming follows",
            cites: &["41", "42"],
            run: a_set_is_asked_again,
        },
        Scenario {
            name: "question moves: each move of version 10: an answer, a retry, a drop and an ask, each on a question that takes it and read twice, are done once and answered done, the ask with a QuestionAskedBack by the member and what was picked; and an ask on a decision, on a wait and on a stage that flume ended short is answered not done",
            cites: &["42", "49"],
            run: each_move_of_version_10,
        },
        Scenario {
            name: "question moves: new words go along: an answer and an ask with the words of one signal reach the agent, then the words with their signal once; and a drop, a retry and an answer to a decision that carry some are answered not done, and the place goes on",
            cites: &["42", "49"],
            run: new_words_go_along,
        },
    ]
}

/// What ada asks back.
const ASKED: &str = "what does the second one cost";

fn by_ada() -> Answering {
    Answering {
        by: Some("ada".into()),
        ..Answering::default()
    }
}

fn answers(of: Value) -> Result<Answers, String> {
    serde_json::from_value(of).map_err(|why| why.to_string())
}

/// The agent of the stage at `index` of the place asks `set`.
pub(super) fn asks(
    world: &World,
    id: &PlaceId,
    index: usize,
    set: &Value,
) -> Result<Answer, String> {
    let held = world.held(id).ok_or("no held state")?;
    let start = held.stages[index].start.as_ref().ok_or("no start")?;
    let who = start.identity.to_string();
    let engine = world.engine();
    Ok(engine.needs_set(&who, &start.secret.0, &set.to_string(), None))
}

fn taken(answer: &Answer) -> Outcome {
    match answer.refusal() {
        Some(why) => Err(format!("refused: {why}")),
        None => Ok(()),
    }
}

/// Each `QuestionAskedBack` of the store.
fn asked_back(world: &World) -> Vec<Value> {
    let events = world.drive.events().into_iter();
    events
        .filter(|event| event.name() == "v10.QuestionAskedBack")
        .map(|event| event.args().clone())
        .collect()
}

/// How many answers to a stop-short the store holds.
fn answered(world: &World) -> usize {
    let events = world.drive.events().into_iter();
    let names = ["v10.AnswerReceived", "v10.QuestionAnswered"];
    events.filter(|event| names.contains(&event.name())).count()
}

/// The place's newest question of the stage `stage`, as the store holds it.
fn newest(world: &World, id: &PlaceId, stage: &str) -> Result<QuestionFacts, String> {
    let place = store_id(world, id)?;
    let stored = world.drive.place(&place)?.ok_or("no place in the store")?;
    let mut asked = stored.questions.into_iter().rev();
    asked
        .find(|asked| asked.stage.as_deref() == Some(stage))
        .ok_or_else(|| format!("no question of {stage}"))
}

/// The words tell the agent what was asked, that nothing is answered, the
/// question's `id` and how it asks again.
fn tells_of_the_asking(words: &str, id: &str) -> Outcome {
    for told in [ASKED, id, "Nothing is answered", "`replies`", "`follows`"] {
        ensure!(words.contains(told), "the words lack {told}: {words}");
    }
    Ok(())
}

fn a_person_asks_back(_: &()) -> Outcome {
    for sleeps in [false, true] {
        let world = World::new();
        let id = talking_in(&world, sleeps, None)?;
        taken(&asks(&world, &id, 1, &refund())?)?;
        world.settle(&id);
        if sleeps {
            world.host.advance(flume_core::KEEP_OPEN + 60);
            world.settle(&id);
        }
        let asked = newest(&world, &id, "conclude")?;
        let picked = answers(json!({ "who": { "options": ["second"] } }))?;
        let unknown = answers(json!({ "who": { "options": ["ceo"] } }))?;
        let ask = |picked: &Answers| {
            let stage = Some("conclude");
            let engine = world.engine();
            engine.ask_back(&id, stage, ASKED, Some(picked), &by_ada())
        };
        let refused = ask(&unknown);
        let why = refused.refusal().ok_or("an unknown option was taken")?;
        ensure!(why.contains("`ceo`"), "the refusal: {why}");
        ensure!(
            taken_now(&world, &id, &asked.key)?.contains(&"answer".to_string()),
            "the question stands no more"
        );
        taken(&ask(&picked))?;
        let who = stage_of(&world, &id, "conclude")?
            .start
            .ok_or("conclude holds no start")?
            .identity;
        ensure_eq!(
            (who.start, who.resume),
            (1, u32::from(sleeps)),
            "conclude's start and its resume"
        );
        let told = match sleeps {
            true => world.prompt(&id, &who).ok_or("no prompt of the resume")?,
            false => {
                let sent = world.terminal.sent_to(&who);
                let mut sent = sent.into_iter().filter(|sent| sent.contains(ASKED));
                let one = sent.next().ok_or("nothing was sent")?;
                ensure!(sent.next().is_none(), "the words were sent twice");
                one
            }
        };
        tells_of_the_asking(&told, &asked.id)?;
        let stored = asked_back(&world);
        ensure_eq!(stored.len(), 1, "the store's QuestionAskedBack");
        ensure_eq!(
            (
                &stored[0]["question_id"],
                &stored[0]["words"]["text"],
                &stored[0]["asked_by"],
                &stored[0]["picked"]["who"]["options"]
            ),
            (
                &json!(asked.id),
                &json!(ASKED),
                &json!("ada"),
                &json!(["second"])
            ),
            "the asking back"
        );
        ensure_eq!(answered(&world), 0, "the answers");
        ensure_eq!(
            taken_now(&world, &id, &asked.key)?,
            Vec::<String>::new(),
            "the moves that the question takes"
        );
        let again = ask(&picked);
        ensure!(again.refusal().is_some(), "a second asking back was taken");
        world.restarts_as_it_stood(&id)?;
    }
    let world = World::new();
    let id = fix_idled(&world, "one")?;
    let refused = world.engine().ask_back(&id, None, ASKED, None, &by_ada());
    let why = refused.refusal().ok_or("flume's own end was asked back")?;
    ensure!(why.contains("no agent asked"), "the refusal: {why}");
    ensure_eq!(asked_back(&world).len(), 0, "the store's QuestionAskedBack");
    Ok(())
}

fn asking_back_moves_no_count(_: &()) -> Outcome {
    let world = World::new();
    world.claim_store.give_sends(LOCAL_DRIVE, vec![], 40);
    let id = drafting(&world, false)?;
    let who = draft_of(1);
    world.claim_store.propose_in("a@1", 41);
    world.answers(&id, FakeClaimStore::waiting(&["a@1"]));
    world.claim_store.give_sends(LOCAL_DRIVE, vec![], 44);
    world.terminal.set_state(&who, AgentState::Working);
    taken(&asks(&world, &id, 0, &refund())?)?;
    world.terminal.set_state(&who, AgentState::Waiting);
    world.settle(&id);
    let before = stage_of(&world, &id, "draft")?.start.ok_or("no start")?;
    // The fake's agent is quiet again as soon as it read the words.
    world.host.advance(60);
    let at = world.host.now();
    taken(
        &world
            .engine()
            .ask_back(&id, Some("draft"), ASKED, None, &by_ada()),
    )?;
    let after = stage_of(&world, &id, "draft")?.start.ok_or("no start")?;
    ensure_eq!(after.asked, before.asked, "the ask that draft counts from");
    world.settle(&id);
    waits_on_its_round(&world, &id, at, 1)
}

/// The set of [`refund`] asked again, as it follows the question `id`.
fn again(id: &str) -> Value {
    let mut set = refund();
    set["replies"] = json!([{ "asked": ASKED, "words": "An hour of a second person a week." }]);
    set["follows"] = json!(id);
    set
}

fn a_set_is_asked_again(_: &()) -> Outcome {
    let world = World::new();
    let id = concluding(&world)?;
    taken(&asks(&world, &id, 1, &refund())?)?;
    world.settle(&id);
    let first = newest(&world, &id, "conclude")?;
    taken(&world.engine().ask_back(&id, None, ASKED, None, &by_ada()))?;
    taken(&asks(&world, &id, 1, &again(&first.id))?)?;
    world.settle(&id);
    let second = newest(&world, &id, "conclude")?;
    ensure!(
        second.id != first.id,
        "the set has the id of the one before"
    );
    let set = second.set.as_ref().ok_or("the question holds no set")?;
    ensure_eq!(
        (set.follows(), set.replies().next()),
        (
            Some(first.id.as_str()),
            Some((ASKED, "An hour of a second person a week."))
        ),
        "what the set follows, and its reply"
    );
    ensure!(
        taken_now(&world, &id, &second.key)?.contains(&"answer".to_string()),
        "the set asked again takes no answer"
    );
    // Status gives the reply with the question.
    let status = json!(world.status(&id)?).to_string();
    ensure!(
        status.contains("An hour of a second person a week."),
        "status gives no reply: {status}"
    );

    let stage = Retry::Stage("conclude".into());
    let words = Some("the second one".to_string());
    taken(&world.engine().retry(&id, stage, words, false))?;
    for (follows, why) in [
        (second.id.as_str(), "was answered"),
        (
            "019ad3b0-1a00-7b11-8c22-3d44e55f60ff",
            "no question of this place",
        ),
    ] {
        let asked = asks(&world, &id, 1, &again(follows))?;
        let refused = asked.refusal().ok_or("the set was asked")?;
        ensure!(
            refused.contains("`follows`") && refused.contains(why),
            "the refusal: {refused}"
        );
    }
    Ok(())
}

/// A member's move of version 10 on the question `key` of the place, as
/// `with` gives what it carries, under an id of `n`: its id.
pub(super) fn made(
    world: &World,
    id: &PlaceId,
    key: &str,
    r#move: &str,
    n: u8,
    with: impl Fn(&mut MoveFacts),
) -> Result<String, String> {
    let place = store_id(world, id)?;
    let stored = world.drive.place(&place)?.ok_or("no place in the store")?;
    let mut made = MoveFacts {
        id: format!("019b5400-1a00-7b11-8c22-3d44e55f60{n:02x}"),
        place,
        question: question(world, id, key)?.id,
        r#move: r#move.into(),
        words: None,
        answers: None,
        picked: None,
        said: vec![],
        by: MEMBER.into(),
        made_at: "2026-12-28T09:30:00Z".into(),
        answer: None,
    };
    with(&mut made);
    world.drive.commit(&[stored.made_event_v10(&made)])?;
    Ok(made.id)
}

/// flume host reads the moves of the store twice, with a restart between.
fn done_twice(world: &World) -> Outcome {
    answer_moves(world)?;
    world.restart();
    world.engine().answer_moves(LOCAL_DRIVE, None)?;
    Ok(())
}

/// How many events of the store have the name `name`.
fn count(world: &World, name: &str) -> usize {
    let events = world.drive.events();
    events.iter().filter(|event| event.name() == name).count()
}

fn each_move_of_version_10(_: &()) -> Outcome {
    let key = asking_key().to_string();

    let world = World::new();
    let id = fix_asking(&world, "one")?;
    let answer = made(&world, &id, &key, "answer", 1, |made| {
        made.words = Some("local".into());
    })?;
    done_twice(&world)?;
    answered_done(&world, &answer)?;
    let asked = question(&world, &id, &key)?;
    ensure_eq!(
        asked.answer.map(|answer| (answer.words, answer.by)),
        Some(("local".to_string(), Some(MEMBER.to_string()))),
        "the question's answer"
    );

    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let retry = made(&world, &id, "wait/lost/code/", "retry", 1, |_| ())?;
    done_twice(&world)?;
    answered_done(&world, &retry)?;
    ensure_eq!(count(&world, "v10.RetryRequested"), 1, "the retries");

    let world = World::new();
    let id = fix_lost(&world, "one")?;
    let place = store_id(&world, &id)?;
    let drop = made(&world, &id, "wait/lost/code/", "drop", 1, |_| ())?;
    done_twice(&world)?;
    answered_done(&world, &drop)?;
    let ended = world.drive.place(&place)?.and_then(|place| place.ended);
    ensure_eq!(
        ended.map(|ended| ended.outcome),
        Some("dropped".to_string()),
        "the place's end"
    );

    let world = World::new();
    let id = super::settling::fix_begun(&world, "one")?;
    taken(&asks(&world, &id, 0, &refund())?)?;
    world.settle(&id);
    let picked = answers(json!({ "who": { "options": ["second"] } }))?;
    let ask = made(&world, &id, &key, "ask", 1, |made| {
        made.words = Some(ASKED.into());
        made.picked = Some(picked.clone());
    })?;
    done_twice(&world)?;
    answered_done(&world, &ask)?;
    ensure_eq!(asked_back(&world).len(), 1, "the store's QuestionAskedBack");
    let asked = question(&world, &id, &key)?;
    let back = asked.asked_back.ok_or("the question was not asked back")?;
    ensure_eq!(
        (back.words.as_str(), back.by.as_deref(), &back.picked),
        (ASKED, Some(MEMBER), &picked),
        "what was asked back"
    );
    ensure!(asked.answer.is_none(), "the question holds an answer");

    asked_where_no_agent_did()
}

/// A decision, a wait and a stage that flume ended short take no `ask`.
fn asked_where_no_agent_did() -> Outcome {
    let world = World::new();
    let decision = super::statecharts::to_decision(&world)?;
    let lost = World::new();
    let waits = fix_lost(&lost, "one")?;
    let own = World::new();
    let idled = fix_idled(&own, "one")?;
    let idle = asking_key().to_string();
    for (world, id, key) in [
        (&world, &decision, "main#1"),
        (&lost, &waits, "wait/lost/code/"),
        (&own, &idled, idle.as_str()),
    ] {
        let moves = question(world, id, key)?.moves;
        ensure!(!moves.contains(&"ask".to_string()), "{key} takes {moves:?}");
        let ask = made(world, id, key, "ask", 1, |made| {
            made.words = Some(ASKED.into());
        })?;
        answer_moves(world)?;
        answered_not_done(world, &ask, &["ask"])?;
        ensure_eq!(asked_back(world).len(), 0, "the store's QuestionAskedBack");
    }
    Ok(())
}

/// The words of one signal, as a move carries them.
fn said() -> Vec<SaidFacts> {
    vec![SaidFacts {
        signal: "2026-12-29-design-1f2e3d4c#2".into(),
        words: "A refund is money back on the card.".into(),
    }]
}

fn new_words_go_along(_: &()) -> Outcome {
    let key = asking_key().to_string();
    for r#move in ["answer", "ask"] {
        let world = World::new();
        let id = fix_asking(&world, "one")?;
        let went = made(&world, &id, &key, r#move, 1, |made| {
            made.words = Some("the second".into());
            made.said = said();
        })?;
        done_twice(&world)?;
        answered_done(&world, &went)?;
        let who = World::identity("fix", "one", "code", 1);
        let sent = world.terminal.sent_to(&who);
        ensure!(
            sent.iter().any(|sent| sent.contains("the second")),
            "the agent did not get the {}: {sent:?}",
            r#move
        );
        let at = format!("message/{}/", world.address(&id)?);
        let owing = world.owing();
        let messages: Vec<&String> = owing
            .deliveries
            .keys()
            .filter(|key| key.starts_with(&at))
            .collect();
        ensure_eq!(messages.len(), 1, "the messages to the agent");
        let words = super::proposing_stages::words_of(&world, messages[0])?;
        let said = &said()[0];
        ensure!(
            words.contains(&said.signal) && words.contains(&said.words),
            "the message: {words}"
        );
    }

    let decided = World::new();
    let decision = super::statecharts::to_decision(&decided)?;
    let lost = World::new();
    let waits = fix_lost(&lost, "one")?;
    let wait = "wait/lost/code/";
    for (world, id, key, r#move, words, n) in [
        (&lost, &waits, wait, "drop", None, 1),
        (&lost, &waits, wait, "retry", None, 2),
        (&decided, &decision, "main#1", "answer", Some("retry"), 3),
    ] {
        let before = world.held(id).ok_or("no held state")?.phase;
        let went = made(world, id, key, r#move, n, |made| {
            made.words = words.map(str::to_string);
            made.said = said();
        })?;
        answer_moves(world)?;
        answered_not_done(world, &went, &["new words"])?;
        let after = world.held(id).ok_or("the place is gone")?.phase;
        ensure_eq!(after, before, "the place's phase");
        ensure!(
            !question(world, id, key)?.moves.is_empty(),
            "no move stands"
        );
    }
    Ok(())
}
