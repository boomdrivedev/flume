//! A question stands once, under one id, until it is answered, over the
//! fakes: a further end of its agent's turn ends no wait, the same question
//! asked again is the same question, another one takes its place and counts
//! as no answer, and an answer that comes to no question is told why
//! (each-wait-of-a-place-on-its-caller-is-one-question,
//! a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open).

use super::asking_back::made;
use super::open_sessions::{asking, code, stops_short, taken, QUESTION};
use super::question_moves::{
    answer_moves, answer_of, answered_done, answered_not_done, question, taken_now,
};
use super::question_sets::{ask, refund};
use super::settling::fix_begun;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, Answering, KEEP_OPEN};
use flume_seams::*;
use serde_json::{json, Value};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::JoinHandle;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "standing questions: an answered agent asks, and five seconds after asks the same again: its question keeps its id, its wait goes on, nothing is written, one answer is counted, and the answer given to that id is taken",
            cites: &["41", "42", "198"],
            run: the_same_question_twice,
        },
        Scenario {
            name: "standing questions: the end of its agent's turn, a settle and a restart of flume host between the two asks end no wait",
            cites: &["41", "42", "75"],
            run: what_ends_no_wait,
        },
        Scenario {
            name: "standing questions: a set asked again as it was is the same question, and one with another option takes its place",
            cites: &["41", "42"],
            run: a_set_twice,
        },
        Scenario {
            name: "standing questions: another question takes the place of the open one under an id of its own and counts as no answer, also after a restart, and an answer to the first is told that another took its place",
            cites: &["41", "42", "49"],
            run: another_question,
        },
        Scenario {
            name: "standing questions: what nobody sees makes no other question, another form of a letter and other white space, and a letter's case, a mark, an accent and a word each make one",
            cites: &["41", "42"],
            run: what_nobody_sees,
        },
        Scenario {
            name: "standing questions: a set asked again with its options in another order is the same question and keeps its order, and a stake, an advice, a file and an option less each make another",
            cites: &["41", "42"],
            run: a_set_in_another_order,
        },
        Scenario {
            name: "standing questions: a set asked again as one text is a question of its own, with no parts, also after a restart",
            cites: &["41", "42"],
            run: a_set_and_then_its_text,
        },
        Scenario {
            name: "standing questions: an answer to a replaced question is told that the one in its place was answered already",
            cites: &["42", "49"],
            run: answered_in_its_place,
        },
        Scenario {
            name: "standing questions: a log that an earlier flume wrote, which counted each replaced question as answered and asked the same twice, reads to the same numbers, and its open question takes its answer",
            cites: &["41", "42"],
            run: a_log_of_an_earlier_flume,
        },
        Scenario {
            name: "standing questions: the same question asked again after its place stalled stands, stalled since the first asking, and nothing is written",
            cites: &["41", "42"],
            run: the_same_after_a_stall,
        },
        Scenario {
            name: "standing questions: the same words asked after their answer are a question of their own, and the first keeps its answer",
            cites: &["41", "42", "198"],
            run: an_answer_between,
        },
        Scenario {
            name: "standing questions: while an answer is on its way, the same question and another are each refused with why, and the answer is recorded",
            cites: &["41", "42", "53"],
            run: an_answer_on_its_way,
        },
        Scenario {
            name: "standing questions: an agent that committed, read its answer and stops before flume recorded it is told that it is being taken, and the same question, asked then and recorded as answered meanwhile, is no new one",
            cites: &["41", "42", "53", "110"],
            run: an_answer_read_and_not_yet_recorded,
        },
        Scenario {
            name: "standing questions: an agent that commits three seconds after its answer and stops two seconds later, as the answer is recorded, is told that it is being taken, and the same question six seconds after makes no second one",
            cites: &["41", "42", "53", "110"],
            run: an_agent_quicker_than_the_record,
        },
        Scenario {
            name: "standing questions: an answer that its session had not read yet is still the answer once the agent asked the same again",
            cites: &["42", "53"],
            run: an_answer_read_after_the_second_ask,
        },
        Scenario {
            name: "standing questions: an agent let go by its time that works on, gets a message and asks the same again is kept open anew under the same id",
            cites: &["41", "42", "53", "198"],
            run: asked_again_past_its_time,
        },
    ]
}

/// The key of the first start's stop-short of code, its `n`th from 0.
fn key(n: u32) -> String {
    EndKey::Stage {
        stage: "code".into(),
        start: 1,
        state: StageState::EndedShort,
        answered: n,
    }
    .to_string()
}

/// The names of the drive's events of ends, questions and waits, in order.
fn told(world: &World) -> Vec<String> {
    let events = world.drive.events().into_iter();
    let told = events.map(|event| event.name().to_string()).filter(|name| {
        ["StageEnded", "QuestionAsked", "WaitStarted", "WaitEnded"]
            .iter()
            .any(|of| name.ends_with(&format!(".{of}")))
    });
    told.collect()
}

/// The answers that each end of a run counts, in order.
fn counted(world: &World) -> Vec<i64> {
    let events = world.drive.events().into_iter();
    let counts = events.filter_map(|event| match event {
        Event::V10StageEnded(of) => Some(*of.answer_count),
        _ => None,
    });
    counts.collect()
}

/// `member` answers the question `id` of the place's key `key` by a move.
fn member_answers(
    world: &World,
    id: &PlaceId,
    key: &str,
    words: &str,
    n: u8,
) -> Result<String, String> {
    let move_id = made(world, id, key, "answer", n, |made| {
        made.words = Some(words.into());
    })?;
    answer_moves(world)?;
    Ok(move_id)
}

/// The place waits on the question `key`, since `since`, which takes an
/// answer, and its stage stands ended short.
fn waits_on(world: &World, id: &PlaceId, key: &str, since: Seconds) -> Outcome {
    ensure_eq!(
        world.stage_state(id, "code"),
        Some(StageState::EndedShort),
        "code while its question is open"
    );
    let on = world.status(id)?.waiting_on;
    ensure_eq!(
        on.and_then(|on| on.since),
        Some(since),
        "since when the place waits"
    );
    ensure!(
        taken_now(world, id, key)?.contains(&"answer".to_string()),
        "the question {key} takes no answer"
    );
    Ok(())
}

/// The move `id` was answered not done, by words for a person: that another
/// question took its question's place, each of `naming`, and no key.
fn refused_for(world: &World, id: &str, naming: &[&str]) -> Outcome {
    answered_not_done(world, id, &["another question"])?;
    answered_not_done(world, id, naming)?;
    let words = answer_of(world, id)?.words.unwrap_or_default();
    ensure!(!words.contains("ended-short"), "it names a key: {words}");
    Ok(())
}

fn the_same_question_twice(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asking(&world, "one")?;
    let who = code("one", 1);
    world.host.advance(60);
    let first = member_answers(&world, &id, &key(0), "notes.md", 1)?;
    answered_done(&world, &first)?;
    world.host.advance(41);
    let words = "And its text?";
    let at = stops_short(&world, &id, 0, &who, words, StopKind::NeedsAnswer)?;
    let before = told(&world);
    let asked = question(&world, &id, &key(1))?.id;
    world.host.advance(5);
    stops_short(&world, &id, 0, &who, words, StopKind::NeedsAnswer)?;
    world.settle(&id);
    ensure_eq!(told(&world), before, "the ends, questions and waits told");
    ensure_eq!(counted(&world), [0, 1], "the answers that each end counts");
    ensure_eq!(question(&world, &id, &key(1))?.id, asked, "the question");
    waits_on(&world, &id, &key(1), at)?;
    let second = member_answers(&world, &id, &key(1), "The log's.", 2)?;
    answered_done(&world, &second)?;
    ensure!(
        world.status(&id)?.waiting_on.is_none(),
        "the place still waits"
    );
    Ok(())
}

fn what_ends_no_wait(_: &()) -> Outcome {
    let world = World::new();
    let (id, at) = asking(&world, "one")?;
    let who = code("one", 1);
    let before = told(&world);
    let asked = question(&world, &id, &key(0))?.id;
    let again = |world: &World| -> Outcome {
        world.host.advance(5);
        stops_short(world, &id, 0, &who, QUESTION, StopKind::NeedsAnswer)?;
        ensure_eq!(told(world), before, "the ends, questions and waits told");
        ensure_eq!(question(world, &id, &key(0))?.id, asked, "the question");
        waits_on(world, &id, &key(0), at)
    };
    // Its turn ends, which asks the stop check, and its quiet is settled.
    for _ in 0..2 {
        let stop = world.engine().stop_check(&who.to_string());
        ensure!(
            matches!(stop, Answer::StopCheck { words: None }),
            "the stop check sent it back: {stop:?}"
        );
        world.settle(&id);
    }
    again(&world)?;
    world.restarts_as_it_stood(&id)?;
    world.settle(&id);
    again(&world)?;
    world.restarts_as_it_stood(&id)?;
    let answer = member_answers(&world, &id, &key(0), "notes.md", 1)?;
    answered_done(&world, &answer)
}

fn a_set_twice(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    taken(&ask(&world, &id, &refund())?)?;
    let before = told(&world);
    world.host.advance(5);
    taken(&ask(&world, &id, &refund())?)?;
    ensure_eq!(told(&world), before, "what the same set told");
    world.restarts_as_it_stood(&id)?;
    taken(&ask(&world, &id, &refund())?)?;
    ensure_eq!(told(&world), before, "what it told after a restart");
    // Another option, and then a part under another id, which no text says.
    let mut other = refund();
    other["questions"][0]["options"][1]["label"] = json!("The head of support");
    world.host.advance(5);
    taken(&ask(&world, &id, &other)?)?;
    // The world reads the place beside the engine that took this one.
    waits_on(&world, &id, &key(1), world.host.now())?;
    world.restarts_as_it_stood(&id)?;
    other["questions"][0]["options"][1]["id"] = json!("head");
    world.host.advance(5);
    taken(&ask(&world, &id, &other)?)?;
    waits_on(&world, &id, &key(2), world.host.now())?;
    ensure_eq!(
        counted(&world),
        [0, 0, 0],
        "the answers that each end counts"
    );
    world.restarts_as_it_stood(&id)
}

fn another_question(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asking(&world, "one")?;
    let who = code("one", 1);
    let first = question(&world, &id, &key(0))?.id;
    world.host.advance(5);
    let other = "And its text?";
    let at = stops_short(&world, &id, 0, &who, other, StopKind::NeedsAnswer)?;
    world.settle(&id);
    let second = question(&world, &id, &key(1))?.id;
    ensure!(first != second, "the other question has the first's id");
    ensure_eq!(counted(&world), [0, 0], "the answers that each end counts");
    waits_on(&world, &id, &key(1), at)?;
    world.restarts_as_it_stood(&id)?;
    let answering = Answering {
        key: Some(key(0).parse()?),
        by: Some("ops".into()),
        ..Answering::default()
    };
    let engine = world.engine();
    let why = refused(&engine.message_answering(&id, "notes.md", &answering))?;
    for named in ["another question", other] {
        ensure!(why.contains(named), "the refusal names no {named}: {why}");
    }
    ensure!(!why.contains("ended-short"), "it names a key: {why}");
    let late = member_answers(&world, &id, &key(0), "notes.md", 1)?;
    refused_for(&world, &late, &[other, "waits for its answer"])?;
    waits_on(&world, &id, &key(1), at)?;
    let answer = member_answers(&world, &id, &key(1), "The log's.", 2)?;
    answered_done(&world, &answer)?;
    world.host.advance(60);
    let third = "Under which name?";
    let at = stops_short(&world, &id, 0, &who, third, StopKind::NeedsAnswer)?;
    world.settle(&id);
    ensure_eq!(
        counted(&world),
        [0, 0, 1],
        "the answers that each end counts after one answer"
    );
    waits_on(&world, &id, &key(2), at)?;
    world.restarts_as_it_stood(&id)
}

fn what_nobody_sees(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let who = code("one", 1);
    let asks = |words: &str| stops_short(&world, &id, 0, &who, words, StopKind::NeedsAnswer);
    let first = asks("Is it the caf\u{e9}'s list?\n\nOr the log's?")?;
    let before = told(&world);
    for same in [
        "Is it the cafe\u{301}'s list?\n\nOr the log's?",
        "  Is it  the caf\u{e9}'s\u{a0}list?\r\nOr the log's? \n",
    ] {
        world.host.advance(5);
        asks(same)?;
        ensure_eq!(told(&world), before, format!("what {same:?} told"));
        waits_on(&world, &id, &key(0), first)?;
    }
    let mut n = 0;
    for other in [
        "Is it the Caf\u{e9}'s list?\n\nOr the log's?",
        "Is it the Caf\u{e9}'s list?\n\nOr the log's.",
        "Is it the Cafe's list?\n\nOr the log's.",
        "Is it the Cafe's own list?\n\nOr the log's.",
    ] {
        world.host.advance(5);
        let at = asks(other)?;
        n += 1;
        waits_on(&world, &id, &key(n), at)?;
    }
    world.restarts_as_it_stood(&id)
}

fn a_set_in_another_order(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let first = refund();
    taken(&ask(&world, &id, &first)?)?;
    let before = told(&world);
    let held = question(&world, &id, &key(0))?.set;
    let options = |set: &mut Value, change: &dyn Fn(&mut Vec<Value>)| {
        change(set["questions"][0]["options"].as_array_mut().unwrap());
    };
    let mut turned = refund();
    options(&mut turned, &|of| of.reverse());
    turned["questions"][0]["options"][0]["detail"] = json!("The lead  of support says yes first. ");
    world.host.advance(5);
    taken(&ask(&world, &id, &turned)?)?;
    ensure_eq!(told(&world), before, "what the turned set told");
    ensure_eq!(question(&world, &id, &key(0))?.set, held, "the open set");
    world.restarts_as_it_stood(&id)?;
    taken(&ask(&world, &id, &turned)?)?;
    ensure_eq!(told(&world), before, "what it told after a restart");
    let mut stake = refund();
    stake["questions"][0]["options"][0]["stakes"] =
        json!({ "kind": "money", "words": "It costs money." });
    let mut advice = refund();
    advice["questions"][0]["advice"] = json!({ "option": "lead", "why": "One person knows." });
    let mut file = refund();
    file["questions"][0]["options"][0]["shows"] = json!("second.html");
    let mut less = refund();
    options(&mut less, &|of| of.truncate(1));
    for (n, other) in (1..).zip([stake, advice, file, less]) {
        world.host.advance(5);
        taken(&ask(&world, &id, &other)?)?;
        waits_on(&world, &id, &key(n), world.host.now())?;
    }
    world.restarts_as_it_stood(&id)
}

fn a_set_and_then_its_text(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    taken(&ask(&world, &id, &refund())?)?;
    let first = question(&world, &id, &key(0))?;
    let text = first.words.ok_or("the set has no text")?;
    world.host.advance(5);
    let who = code("one", 1);
    let at = stops_short(&world, &id, 0, &who, &text, StopKind::NeedsAnswer)?;
    waits_on(&world, &id, &key(1), at)?;
    world.restarts_as_it_stood(&id)?;
    ensure!(
        question(&world, &id, &key(0))?.set == first.set,
        "the first question lost its parts"
    );
    ensure!(
        question(&world, &id, &key(1))?.set.is_none(),
        "the one text has the set's parts"
    );
    // And the set once more, which its text does not stand for.
    world.host.advance(5);
    taken(&ask(&world, &id, &refund())?)?;
    waits_on(&world, &id, &key(2), world.host.now())?;
    world.restarts_as_it_stood(&id)
}

fn answered_in_its_place(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asking(&world, "one")?;
    let who = code("one", 1);
    for other in ["And its text?\nThe log has two.", "And which log?"] {
        world.host.advance(5);
        stops_short(&world, &id, 0, &who, other, StopKind::NeedsAnswer)?;
    }
    // What stands in the place of the first is the last that was asked.
    let late = member_answers(&world, &id, &key(0), "notes.md", 1)?;
    refused_for(&world, &late, &["And which log?", "waits for its answer"])?;
    let answer = member_answers(&world, &id, &key(2), "The log's.", 2)?;
    answered_done(&world, &answer)?;
    for (n, of) in [(3, key(0)), (4, key(1))] {
        let late = member_answers(&world, &id, &of, "notes.md", n)?;
        refused_for(&world, &late, &["And which log?", "answered already"])?;
    }
    // A question asked since took the place of none of them.
    world.host.advance(60);
    let since = "Under which name?";
    stops_short(&world, &id, 0, &who, since, StopKind::NeedsAnswer)?;
    let late = member_answers(&world, &id, &key(0), "notes.md", 5)?;
    refused_for(&world, &late, &["And which log?", "answered already"])
}

fn a_log_of_an_earlier_flume(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asking(&world, "one")?;
    let who = code("one", 1);
    world.host.advance(60);
    let first = member_answers(&world, &id, &key(0), "notes.md", 1)?;
    answered_done(&world, &first)?;
    world.host.advance(41);
    let (words, twice) = ("And its text?", "And its text, once more?");
    stops_short(&world, &id, 0, &who, words, StopKind::NeedsAnswer)?;
    world.host.advance(5);
    let at = stops_short(&world, &id, 0, &who, twice, StopKind::NeedsAnswer)?;
    world.settle(&id);
    let asked = question(&world, &id, &key(2))?.id;
    // The earlier flume counted each end of the run before this one, and took
    // the same words for another question.
    world.drive.write_as_earlier(|event| {
        let args = event.args().to_string().replace(twice, words);
        let mut args: Value = serde_json::from_str(&args).expect("the event's JSON");
        if event.name() == "v10.StageEnded" {
            args["answer_count"] = json!(args["end_number"].as_i64().unwrap_or_default() - 1);
        }
        Event::read(event.name(), args).expect("the event as the earlier flume wrote it")
    });
    world.restart();
    ensure_eq!(counted(&world), [0, 1, 2], "what the earlier flume counted");
    ensure_eq!(question(&world, &id, &key(2))?.id, asked, "the question");
    waits_on(&world, &id, &key(2), at)?;
    let before = told(&world);
    stops_short(&world, &id, 0, &who, words, StopKind::NeedsAnswer)?;
    ensure_eq!(told(&world), before, "what the same question told");
    let late = member_answers(&world, &id, &key(1), "The log's.", 2)?;
    refused_for(&world, &late, &[words, "waits for its answer"])?;
    let answer = member_answers(&world, &id, &key(2), "The log's.", 3)?;
    answered_done(&world, &answer)?;
    world.host.advance(60);
    let next = "Under which name?";
    let at = stops_short(&world, &id, 0, &who, next, StopKind::NeedsAnswer)?;
    waits_on(&world, &id, &key(3), at)?;
    ensure_eq!(counted(&world), [0, 1, 2, 2], "the answers counted since");
    world.restarts_as_it_stood(&id)
}

fn the_same_after_a_stall(_: &()) -> Outcome {
    let world = World::new();
    let (id, at) = asking(&world, "one")?;
    world.host.advance(STALL_AFTER);
    world.settle(&id);
    ensure!(world.status(&id)?.stalled, "the place is not stalled");
    let before = world.drive.events().len();
    world.host.advance(60);
    let who = code("one", 1);
    stops_short(&world, &id, 0, &who, QUESTION, StopKind::NeedsAnswer)?;
    world.settle(&id);
    ensure_eq!(
        world.drive.events().len(),
        before,
        "the events of the drive"
    );
    ensure!(
        world.status(&id)?.stalled,
        "the same question took the stall back"
    );
    waits_on(&world, &id, &key(0), at)?;
    world.restarts_as_it_stood(&id)?;
    let answer = member_answers(&world, &id, &key(0), "notes.md", 1)?;
    answered_done(&world, &answer)?;
    ensure!(!world.status(&id)?.stalled, "the place is stalled still");
    Ok(())
}

fn an_answer_between(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asking(&world, "one")?;
    let who = code("one", 1);
    world.host.advance(5);
    let first = member_answers(&world, &id, &key(0), "notes.md", 1)?;
    answered_done(&world, &first)?;
    let at = stops_short(&world, &id, 0, &who, QUESTION, StopKind::NeedsAnswer)?;
    world.settle(&id);
    waits_on(&world, &id, &key(1), at)?;
    let held = question(&world, &id, &key(0))?.answer;
    ensure_eq!(
        held.map(|answer| answer.words),
        Some("notes.md".to_string()),
        "the first question's answer"
    );
    ensure_eq!(counted(&world), [0, 1], "the answers that each end counts");
    world.restarts_as_it_stood(&id)
}

fn an_answer_on_its_way(_: &()) -> Outcome {
    for words in [QUESTION, "And its text?"] {
        let world = World::new();
        let (id, _) = asking(&world, "one")?;
        let who = code("one", 1).to_string();
        let start = world
            .held(&id)
            .and_then(|held| held.stages[0].start.clone())
            .ok_or("no start")?;
        let before = told(&world).len();
        let (engine, asked) = (world.engine(), Arc::new(Mutex::new(None)));
        let (heard, terminal, asker) = (asked.clone(), world.terminal.clone(), code("one", 1));
        // The answer waits while its agent works, which asks in that turn.
        world.terminal.set_state(&asker, AgentState::Working);
        world.host.at_next_sleep(move || {
            let answer = engine.needs(&who, &start.secret.0, words, StopKind::NeedsAnswer);
            *heard.lock().unwrap() = Some(answer.refusal().map(str::to_string));
            terminal.set_state(&asker, AgentState::Waiting);
        });
        let answering = Answering {
            by: Some("ops".into()),
            ..Answering::default()
        };
        let given = world
            .engine()
            .message_answering(&id, "notes.md", &answering);
        taken(&given)?;
        let why = asked
            .lock()
            .unwrap()
            .take()
            .ok_or("the agent asked nothing")?;
        let why = why.ok_or(format!("asking {words:?} was not refused"))?;
        ensure!(why.contains("is being taken"), "the refusal: {why}");
        let held = question(&world, &id, &key(0))?.answer;
        ensure_eq!(
            held.map(|answer| answer.words),
            Some("notes.md".to_string()),
            "the question's answer"
        );
        ensure_eq!(
            told(&world)[before..],
            ["v10.WaitEnded".to_string()],
            "what was told since the question"
        );
    }
    Ok(())
}

/// `ops` answers the place's question with `notes.md` through its agent's
/// channel, in a command of its own, which stands five seconds after the post,
/// about to look whether the session read it. The command, and what lets it
/// look.
fn answer_posted(
    world: &World,
    id: &PlaceId,
) -> Result<(JoinHandle<Answer>, mpsc::Sender<()>), String> {
    let (posted, is_posted) = mpsc::channel();
    let (look, looks) = mpsc::channel();
    world.host.at_next_sleep(move || {
        let _ = posted.send(());
        let _ = looks.recv();
    });
    let (engine, place) = (world.engine(), id.clone());
    let giving = std::thread::spawn(move || {
        let answering = Answering {
            by: Some("ops".into()),
            ..Answering::default()
        };
        engine.message_answering(&place, "notes.md", &answering)
    });
    is_posted
        .recv()
        .map_err(|_| "the answer waited for nothing")?;
    Ok((giving, look))
}

fn an_answer_read_and_not_yet_recorded(_: &()) -> Outcome {
    let world = World::new();
    world.agent.give_channel();
    let (id, _) = asking(&world, "one")?;
    let who = code("one", 1);
    let secret = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?
        .secret
        .0;
    let before = told(&world).len();
    world.agent.takes_no_post(&who);
    // It committed before the answer, so its stage owes more after it.
    world.commit("fix/one", &["log.rs"]);
    world.host.advance(60);
    let (giving, look) = answer_posted(&world, &id)?;
    // The agent reads it and would stop, both before then.
    world.agent.takes_its_posts(&who);
    let stop = || match world.engine().stop_check(&who.to_string()) {
        Answer::StopCheck { words } => Ok(words),
        other => Err(format!("the stop check answered {other:?}")),
    };
    let (first, second) = (stop(), stop());
    // It asks the same all the same. The answer is recorded while flume looks.
    let giving = Arc::new(Mutex::new(Some(giving)));
    let given = Arc::new(Mutex::new(None));
    let record = {
        let (giving, given) = (giving.clone(), given.clone());
        move || {
            let _ = look.send(());
            if let Some(giving) = giving.lock().unwrap().take() {
                *given.lock().unwrap() = giving.join().ok();
            }
        }
    };
    world.host.at_next_sleep(record.clone());
    let again = world
        .engine()
        .needs(&who.to_string(), &secret, QUESTION, StopKind::NeedsAnswer);
    record();
    taken(&given.lock().unwrap().take().ok_or("no answer was given")?)?;
    let first = first?.ok_or("the first stop was let through")?;
    for (named, holds) in [("is being taken", true), ("no answer to it", false)] {
        ensure!(
            first.contains(named) == holds,
            "the stop check's words: {first}"
        );
    }
    ensure_eq!(second?, None, "the stop after it was told");
    let why = refused(&again)?;
    ensure!(why.contains("was answered"), "the refusal: {why}");
    ensure_eq!(
        told(&world)[before..],
        ["v10.WaitEnded".to_string()],
        "what was told since the question"
    );
    let held = question(&world, &id, &key(0))?.answer;
    ensure_eq!(
        held.map(|answer| answer.words),
        Some("notes.md".to_string()),
        "the question's answer"
    );
    world.restarts_as_it_stood(&id)
}

fn an_agent_quicker_than_the_record(_: &()) -> Outcome {
    let world = World::new();
    world.agent.give_channel();
    let (id, _) = asking(&world, "one")?;
    let who = code("one", 1);
    let start = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?;
    world.host.advance(60);
    let pressed = world.host.now();
    world.agent.takes_no_post(&who);
    let (giving, look) = answer_posted(&world, &id)?;
    let waited = world.host.now() - pressed;
    // It read the answer as it was posted, and committed by it.
    world.agent.takes_its_posts(&who);
    world.commit("fix/one", &["log.rs"]);
    let stop = world.engine().stop_check(&who.to_string());
    let _ = look.send(());
    taken(&giving.join().map_err(|_| "the answer's command panicked")?)?;
    ensure_eq!(waited, 5, "the seconds from the press to the stop check");
    let Answer::StopCheck { words: Some(words) } = stop else {
        return Err(format!("the stop check answered {stop:?}"));
    };
    ensure!(
        words.contains("is being taken") && words.contains("do not ask again"),
        "the stop check's words: {words}"
    );
    world.host.advance(6);
    let needs = StopKind::NeedsAnswer;
    let again = world
        .engine()
        .needs(&who.to_string(), &start.secret.0, QUESTION, needs);
    refused(&again)?;
    let asked = told(&world);
    let asked = asked.iter().filter(|name| *name == "v10.QuestionAsked");
    ensure_eq!(asked.count(), 1, "the questions asked");
    Ok(())
}

fn an_answer_read_after_the_second_ask(_: &()) -> Outcome {
    let world = World::new();
    world.agent.give_channel();
    let (id, _) = asking(&world, "one")?;
    let who = code("one", 1);
    world.agent.takes_no_post(&who);
    world.host.advance(60);
    let why = refused(&world.engine().message(&id, "notes.md"))?;
    ensure!(why.contains("did not receive"), "the refusal: {why}");
    stops_short(&world, &id, 0, &who, QUESTION, StopKind::NeedsAnswer)?;
    world.agent.takes_its_posts(&who);
    world.settle(&id);
    let held = question(&world, &id, &key(0))?.answer;
    ensure_eq!(
        held.map(|answer| answer.words),
        Some("notes.md".to_string()),
        "the question's answer"
    );
    Ok(())
}

fn asked_again_past_its_time(_: &()) -> Outcome {
    let world = World::new();
    let (id, at) = asking(&world, "one")?;
    let who = code("one", 1);
    let asked = question(&world, &id, &key(0))?.id;
    world.terminal.set_state(&who, AgentState::Working);
    world.host.advance(KEEP_OPEN);
    world.settle(&id);
    let end = |world: &World| world.held(&id).and_then(|held| held.stages[0].end.clone());
    let closed = end(&world).ok_or("no end")?.closed;
    ensure!(closed.is_some(), "the agent was not let go by its time");
    let before = told(&world);
    world.message(&id, "ada", "The shop closes at noon.")?;
    world.host.advance(5);
    let again = stops_short(&world, &id, 0, &who, QUESTION, StopKind::NeedsAnswer)?;
    let stands = end(&world).ok_or("no end")?;
    ensure_eq!(
        (stands.closed, stands.open_until),
        (None, Some(again + KEEP_OPEN)),
        "whether the agent is let go, and until when it is kept open"
    );
    ensure_eq!(told(&world), before, "the ends, questions and waits told");
    ensure_eq!(question(&world, &id, &key(0))?.id, asked, "the question");
    waits_on(&world, &id, &key(0), at)?;
    world.restarts_as_it_stood(&id)
}
