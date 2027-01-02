//! Words that a person types to an agent whose question is open, over the
//! fakes: they close nothing until the agent records them as the answer, by
//! its own command, naming the prompts that it takes them from
//! (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
//! Each scenario cites the clauses of the waits it holds.

use super::drive_store::wait_ended_at;
use super::hibernation::{patch_code, patch_hibernated};
use super::open_sessions::{asking, code, stops_short, taken, QUESTION};
use super::question_sets::{ask, refund};
use super::settling::fix_begun;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, Answering, KEEP_OPEN};
use flume_fakes::Plan;
use flume_seams::*;
use serde_json::json;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "typed answers: a typed answer that the agent records closes its question and its place's wait, the stage goes on in the same session, and a commit between the prompt and the record counts",
            cites: &["42", "25", "198"],
            run: a_typed_answer,
        },
        Scenario {
            name: "typed answers: a question back closes nothing, its words are kept nowhere, and the page's answer is taken after it",
            cites: &["42", "198"],
            run: a_question_back,
        },
        Scenario {
            name: "typed answers: a prompt that flume sent, one of another agent, one from before the question and one that the session does not hold are each refused with why, and the question stays open",
            cites: &["42"],
            run: prompts_that_are_no_answer,
        },
        Scenario {
            name: "typed answers: an answer to a set is held to it and to the words typed, and is kept as its picks, its words and its prompts",
            cites: &["42", "49"],
            run: a_set_answered,
        },
        Scenario {
            name: "typed answers: of the page's answer and a typed one, the first that flume took counts, the other is refused with it, and the agent gets one",
            cites: &["42", "49"],
            run: the_first_counts,
        },
        Scenario {
            name: "typed answers: an answer from the page goes through the channel of the agent's session, also while it works, and nothing is typed in its terminal",
            cites: &["42", "53"],
            run: the_page_answers_by_the_channel,
        },
        Scenario {
            name: "typed answers: an answer that the channel took and the session did not is not typed besides, and the question still takes one",
            cites: &["42", "53"],
            run: a_channel_that_holds_the_answer,
        },
        Scenario {
            name: "typed answers: a refused answer whose line turns up in the session while its question is open is the answer, given by who gave it and sent when it was posted, a commit since then counts, and a second answer is refused with it",
            cites: &["42", "25", "53", "198"],
            run: a_line_read_late,
        },
        Scenario {
            name: "typed answers: an agent that read a refused answer late and asks again has its first question answered, and asks a second",
            cites: &["41", "42", "53"],
            run: a_question_after_a_line_read_late,
        },
        Scenario {
            name: "typed answers: a refused answer whose line turns up after another answer was taken changes nothing",
            cites: &["42", "53"],
            run: a_line_read_after_another_answer,
        },
        Scenario {
            name: "typed answers: a refused answer whose line turns up after flume host started again is the answer still",
            cites: &["42", "53", "75"],
            run: a_line_read_after_a_restart,
        },
        Scenario {
            name: "typed answers: the event that an agent started says whether its session has an inbox, as its program's profile gives it, and a restart reads it back",
            cites: &["42", "53"],
            run: whether_a_session_has_an_inbox,
        },
        Scenario {
            name: "typed answers: an agent that sleeps on its question is woken with it open under the same key, and its typed answer is taken",
            cites: &["42", "198", "213"],
            run: a_sleeping_agent,
        },
        Scenario {
            name: "typed answers: each prompt that a person types starts the time that the agent is kept open anew",
            cites: &["32", "198"],
            run: typing_past_the_hour,
        },
        Scenario {
            name: "typed answers: an agent that committed while its question is open is sent back once, to record the answer or to ask again, and another question takes the place of the open one under a key of its own",
            cites: &["41", "42", "198"],
            run: a_commit_while_it_is_open,
        },
        Scenario {
            name: "typed answers: an agent that asks again once its place stalled on its first question is taken, the place waits on the new question since then and not stalled, its open wait names that question, and it stalls once more five minutes after",
            cites: &["41", "42", "130", "198"],
            run: a_question_after_a_stall,
        },
    ]
}

/// The secret of the live start of the place's first stage.
fn secret(world: &World, id: &PlaceId) -> Result<String, String> {
    let held = world.held(id).ok_or("no held state")?;
    let start = held.stages[0].start.clone().ok_or("no start")?;
    Ok(start.secret.0)
}

/// A person types `words` to the agent `who`, its question open: the
/// prompt's key and what the agent is told with it.
fn types(
    world: &World,
    id: &PlaceId,
    who: &Identity,
    words: &str,
) -> Result<(String, Option<String>), String> {
    let at = world.host.now();
    let key = world.agent.holds_prompt(who, PromptBy::Keyboard, words, at);
    let told = world
        .engine()
        .prompt_typed(&who.to_string(), &secret(world, id)?, &key);
    Ok((key, told))
}

/// The agent `who` records the answer to `question` from `prompts`.
fn records(
    world: &World,
    id: &PlaceId,
    who: &Identity,
    question: &EndKey,
    prompts: &[&str],
    answers: Option<&str>,
) -> Result<Answer, String> {
    let prompts: Vec<String> = prompts.iter().map(|key| key.to_string()).collect();
    Ok(world.engine().answered(
        &who.to_string(),
        &secret(world, id)?,
        &question.to_string(),
        &prompts,
        answers,
    ))
}

/// The key of the first start's stop-short of code, its `answered`th.
fn key(answered: u32) -> EndKey {
    EndKey::Stage {
        stage: "code".into(),
        start: 1,
        state: StageState::EndedShort,
        answered,
    }
}

/// The answer that the stop-short `key` holds.
fn answer_to(world: &World, id: &PlaceId, key: &EndKey) -> Result<Option<AnswerHeld>, String> {
    let held = world.held(id).ok_or("no held state")?;
    let end = held.ends.into_iter().find(|end| end.of.end_key() == *key);
    end.map(|end| end.answer)
        .ok_or_else(|| format!("no end is {key}"))
}

/// The question `key` is open: nobody answered it, and the place waits.
fn open(world: &World, id: &PlaceId, key: &EndKey) -> Outcome {
    ensure_eq!(answer_to(world, id, key)?, None, "the question's answer");
    ensure_eq!(
        world.stage_state(id, "code"),
        Some(StageState::EndedShort),
        "code while its question is open"
    );
    ensure!(
        world.status(id)?.waiting_on.is_some(),
        "the place waits on nobody"
    );
    Ok(())
}

fn a_typed_answer(_: &()) -> Outcome {
    let world = World::new();
    // Its commit is delivered as the answer is recorded, and a landed place
    // would be gone.
    world.queue.plan_submits(vec![Plan::Hold]);
    let (id, _) = asking(&world, "one")?;
    let who = code("one", 1);
    let head = world.history.head(REPOSITORY, "fix/one");
    world.host.advance(60);
    let typed_at = world.host.now();
    let (prompt, told) = types(&world, &id, &who, "notes.md, and\nkeep the old one.")?;
    let told = told.ok_or("the agent was told nothing with the prompt")?;
    for said in [
        &*key(0).to_string(),
        &prompt[..12],
        "flume answered",
        "A question back",
        "its button is on the page",
    ] {
        let said = said.trim_start_matches("A ");
        ensure!(
            told.contains(said),
            "the agent is not told {said:?}: {told}"
        );
    }
    open(&world, &id, &key(0))?;
    // It commits before it records.
    world.commit("fix/one", &["log.rs"]);
    world.host.advance(30);
    let sent = world.terminal.sent_to(&who).len();
    let at = world.host.now();
    taken(&records(
        &world,
        &id,
        &who,
        &key(0),
        &[&prompt[..12]],
        None,
    )?)?;
    let machine = Host::machine(&*world.host);
    let answer = AnswerHeld {
        words: "notes.md, and\nkeep the old one.".into(),
        answers: None,
        act: Act::Message,
        at,
        session: Some(Handed {
            sent_at: typed_at,
            received_at: at,
        }),
        by: None,
        key: Some(key(0)),
        typed: Some(TypedHeld {
            host: (!machine.is_empty()).then_some(machine),
            prompts: vec![TypedPrompt {
                words: "notes.md, and\nkeep the old one.".into(),
                at: typed_at,
            }],
        }),
    };
    ensure_eq!(
        answer_to(&world, &id, &key(0))?,
        Some(answer),
        "the answer that the question holds"
    );
    let before = world.held(&id).ok_or("no held state")?;
    let start = before.stages[0].start.clone().ok_or("no start")?;
    ensure_eq!(
        (start.n, start.answered, before.stages[0].starts),
        (1, 1, 1),
        "code's start, its answers and its stage's starts"
    );
    let asked = start.last_ask();
    ensure_eq!(
        (asked.at, Some(asked.head)),
        (typed_at, head),
        "the stage's last ask, the prompt's time and the head at it"
    );
    ensure_eq!(
        world.terminal.sent_to(&who).len(),
        sent,
        "what flume typed to the agent"
    );
    ensure!(
        world.status(&id)?.waiting_on.is_none(),
        "the place still waits on its caller"
    );
    world.restarts_as_it_stood(&id)?;
    world.host.advance(60);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Delivered),
        "code, whose commit came after the prompt"
    );
    Ok(())
}

fn a_question_back(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asking(&world, "one")?;
    let who = code("one", 1);
    let words = "zebra crossings, which of the two do you mean?";
    let (_, told) = types(&world, &id, &who, words)?;
    ensure!(told.is_some(), "the agent was told nothing with the prompt");
    world.settle(&id);
    open(&world, &id, &key(0))?;
    // Nothing keeps what was typed and is no answer.
    let events = format!("{:?}", world.drive.events());
    ensure!(!events.contains("zebra"), "the store holds the words typed");
    let texts = world.store.every_text();
    ensure!(
        !texts.iter().any(|text| text.contains("zebra")),
        "the place's own folder holds the words typed"
    );
    taken(&world.engine().message_answering(
        &id,
        "notes.md",
        &Answering {
            key: Some(key(0)),
            by: Some("ops".into()),
            made: None,
            answers: None,
            asks_back: false,
            question: None,
        },
    ))?;
    let answer = answer_to(&world, &id, &key(0))?.ok_or("no answer")?;
    ensure_eq!(answer.words.as_str(), "notes.md", "the answer");
    Ok(())
}

fn prompts_that_are_no_answer(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let who = code("one", 1);
    let now = world.host.now();
    let start = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone());
    let sent = start.ok_or("no start")?.prompt.text;
    let holds = |by, words: &str, at| world.agent.holds_prompt(&who, by, words, at);
    let early = holds(PromptBy::Keyboard, "Use notes.md, I think.", now);
    world.host.advance(60);
    stops_short(&world, &id, 0, &who, QUESTION, StopKind::NeedsAnswer)?;
    world.settle(&id);
    world.host.advance(60);
    let now = world.host.now();
    let ours = holds(PromptBy::Keyboard, &sent, now);
    let other = holds(PromptBy::Other, "Use notes.md, says a task.", now);
    let good = holds(PromptBy::Keyboard, "notes.md", now);
    let told = world
        .engine()
        .prompt_typed(&who.to_string(), &secret(&world, &id)?, &ours);
    ensure_eq!(told, None, "what comes with a prompt that flume sent");
    let refusals: [(&[&str], &str); 6] = [
        (&[&ours], "flume sent"),
        (&[&other], "another agent or a task"),
        (&[&early], "before the question"),
        (&["0123456789ab"], "holds no prompt"),
        (&[&good, &early], "before the question"),
        (&[], "name each prompt"),
    ];
    for (prompts, naming) in refusals {
        let why = refused(&records(&world, &id, &who, &key(0), prompts, None)?)?;
        ensure!(
            why.contains(naming),
            "the refusal says no {naming:?}: {why}"
        );
        open(&world, &id, &key(0))?;
    }
    let many: Vec<String> = (0..=500)
        .map(|n| holds(PromptBy::Keyboard, &format!("notes.md, part {n}"), now))
        .collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let why = refused(&records(&world, &id, &who, &key(0), &many, None)?)?;
    ensure!(why.contains("at most 500"), "of too many prompts: {why}");
    open(&world, &id, &key(0))?;
    let why = refused(&records(&world, &id, &who, &key(3), &[&good], None)?)?;
    ensure!(why.contains("no question"), "of another question: {why}");
    let why = refused(&records(&world, &id, &who, &key(0), &[&good], Some("{}"))?)?;
    ensure!(why.contains("asked in words"), "with answers: {why}");
    let stranger = world.engine().answered(
        &who.to_string(),
        "not its secret",
        &key(0).to_string(),
        std::slice::from_ref(&good),
        None,
    );
    ensure!(refused(&stranger)?.contains("secret"), "{stranger:?}");
    open(&world, &id, &key(0))?;
    // A computer's name that no event holds is shortened, and costs no answer.
    world.host.set_machine(&"n".repeat(201));
    taken(&records(&world, &id, &who, &key(0), &[&good], None)?)?;
    let typed = answer_to(&world, &id, &key(0))?.and_then(|answer| answer.typed);
    let host = typed.and_then(|typed| typed.host).ok_or("no computer")?;
    ensure!(host.chars().count() <= 200, "the computer's name: {host}");
    Ok(())
}

fn a_set_answered(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let who = code("one", 1);
    let asked = ask(&world, &id, &refund())?;
    taken(&asked)?;
    world.settle(&id);
    world.host.advance(60);
    let first = types(&world, &id, &who, "A second person, I think.")?.0;
    world.host.advance(60);
    let second = types(&world, &id, &who, "On a weekend it is the lead. 14 days.")?.0;
    let refusals = [
        (None, "--answers"),
        (Some("[1"), "form"),
        (Some(r#"{"who":{"options":["nobody"]}}"#), "who"),
        (
            Some(
                r#"{"who":{"options":["second"],"words":"Always the lead."},"days":{"number":14}}"#,
            ),
            "are not in the prompts named",
        ),
    ];
    for (answers, naming) in refusals {
        let given = records(&world, &id, &who, &key(0), &[&first, &second], answers)?;
        let why = refused(&given)?;
        ensure!(
            why.contains(naming),
            "the refusal says no {naming:?}: {why}"
        );
        open(&world, &id, &key(0))?;
    }
    let picks = json!({
        "who": { "options": ["second"], "words": "On a weekend it is  the lead." },
        "days": { "number": 14 }
    });
    taken(&records(
        &world,
        &id,
        &who,
        &key(0),
        &[&second, &first],
        Some(&picks.to_string()),
    )?)?;
    let answer = answer_to(&world, &id, &key(0))?.ok_or("no answer")?;
    let picks: Answers = serde_json::from_value(picks).map_err(|why| why.to_string())?;
    ensure_eq!(answer.answers, Some(picks), "the picks");
    ensure!(
        answer.words.contains("Within how many days? 14 days."),
        "the answer's text: {}",
        answer.words
    );
    let typed = answer.typed.ok_or("no prompts")?.prompts;
    let words: Vec<&str> = typed.iter().map(|prompt| prompt.words.as_str()).collect();
    ensure_eq!(
        words,
        [
            "A second person, I think.",
            "On a weekend it is the lead. 14 days."
        ],
        "the prompts, in the order in which they were typed"
    );
    Ok(())
}

fn the_first_counts(_: &()) -> Outcome {
    // The page's first.
    let world = World::new();
    let (id, _) = asking(&world, "one")?;
    let who = code("one", 1);
    let (prompt, _) = types(&world, &id, &who, "log.md")?;
    let answering = Answering {
        key: Some(key(0)),
        by: Some("ops".into()),
        made: None,
        answers: None,
        asks_back: false,
        question: None,
    };
    let page = |world: &World| {
        world
            .engine()
            .message_answering(&id, "notes.md", &answering)
    };
    taken(&page(&world))?;
    let why = refused(&records(&world, &id, &who, &key(0), &[&prompt], None)?)?;
    ensure!(
        why.contains("notes.md") && why.contains("ops"),
        "the typed answer's refusal gives not the page's: {why}"
    );
    let got = |world: &World| {
        let mut sent = world.terminal.sent_to(&who);
        sent.retain(|sent| sent.contains("The answer:"));
        sent.len()
    };
    ensure_eq!(got(&world), 1, "the answers the agent got");
    // The typed one first.
    let world = World::new();
    asking(&world, "one")?;
    let (prompt, _) = types(&world, &id, &who, "log.md")?;
    taken(&records(&world, &id, &who, &key(0), &[&prompt], None)?)?;
    let why = refused(&page(&world))?;
    ensure!(why.contains("log.md"), "the page's refusal: {why}");
    ensure_eq!(got(&world), 0, "the answers typed to the agent");
    let answer = answer_to(&world, &id, &key(0))?.ok_or("no answer")?;
    ensure_eq!(answer.words.as_str(), "log.md", "the answer that counts");
    Ok(())
}

fn the_page_answers_by_the_channel(_: &()) -> Outcome {
    let world = World::new();
    world.agent.give_channel();
    let (id, _) = asking(&world, "one")?;
    let who = code("one", 1);
    let sent = world.terminal.sent_to(&who);
    // It replies to a person who types there.
    world.terminal.set_state(&who, AgentState::Working);
    taken(&world.engine().message(&id, "notes.md"))?;
    let words = format!("The question: {QUESTION}\n\nThe answer: notes.md");
    let mut posted = world.agent.posted(&who);
    posted.retain(|line| line.contains("The answer:"));
    ensure_eq!(posted, [words], "the lines its channel took");
    ensure_eq!(
        world.terminal.sent_to(&who),
        sent,
        "what was typed in its terminal"
    );
    let answer = answer_to(&world, &id, &key(0))?.ok_or("no answer")?;
    ensure_eq!(answer.words.as_str(), "notes.md", "the answer");
    Ok(())
}

fn a_channel_that_holds_the_answer(_: &()) -> Outcome {
    let world = World::new();
    world.agent.give_channel();
    let (id, _) = asking(&world, "one")?;
    let who = code("one", 1);
    world.agent.takes_no_post(&who);
    let sent = world.terminal.sent_to(&who);
    let why = refused(&world.engine().message(&id, "notes.md"))?;
    ensure!(why.contains("did not receive"), "the refusal: {why}");
    ensure_eq!(
        world.terminal.sent_to(&who),
        sent,
        "what was typed in its terminal"
    );
    open(&world, &id, &key(0))
}

/// A code agent whose question is open, to whose session `ops` answered
/// `notes.md` a minute after: its inbox took the line, the session did not,
/// and the answer was refused. The place and when the line was posted.
fn an_answer_left_in_the_inbox(world: &World) -> Result<(PlaceId, Seconds), String> {
    world.agent.give_channel();
    let (id, _) = asking(world, "one")?;
    let who = code("one", 1);
    world.agent.takes_no_post(&who);
    world.host.advance(60);
    let sent_at = world.host.now();
    let why = refused(&answers(world, &id, "ops", "notes.md"))?;
    ensure!(why.contains("did not receive"), "the refusal: {why}");
    world.settle(&id);
    open(world, &id, &key(0))?;
    Ok((id, sent_at))
}

/// `by` answers the first question of the place with `words`, from elsewhere.
fn answers(world: &World, id: &PlaceId, by: &str, words: &str) -> Answer {
    let answering = Answering {
        key: Some(key(0)),
        by: Some(by.into()),
        made: None,
        answers: None,
        asks_back: false,
        question: None,
    };
    world.engine().message_answering(id, words, &answering)
}

/// The first question of the place holds the answer that `ops` gave and
/// flume posted at `sent_at`, and its agent goes on in the same start.
fn holds_the_late_answer(world: &World, id: &PlaceId, sent_at: Seconds) -> Outcome {
    let answer = answer_to(world, id, &key(0))?.ok_or("no answer")?;
    ensure_eq!(
        (answer.words.as_str(), answer.by.as_deref()),
        ("notes.md", Some("ops")),
        "the answer and who gave it"
    );
    ensure_eq!(
        answer.session.map(|session| session.sent_at),
        Some(sent_at),
        "when it was sent"
    );
    let stage = world.held(id).ok_or("no held state")?.stages[0].clone();
    ensure_eq!(
        (stage.starts, stage.start.map(|start| start.answered)),
        (1, Some(1)),
        "code's starts and the answers that its start took"
    );
    Ok(())
}

fn a_line_read_late(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    let (id, sent_at) = an_answer_left_in_the_inbox(&world)?;
    let who = code("one", 1);
    let typed = world.terminal.sent_to(&who);
    world.agent.takes_its_posts(&who);
    // It works by the answer before a settle looks.
    world.commit("fix/one", &["log.rs"]);
    let why = refused(&answers(&world, &id, "ada", "log.md"))?;
    ensure!(!why.contains("did not receive"), "the refusal: {why}");
    holds_the_late_answer(&world, &id, sent_at)?;
    let mut posted = world.agent.posted(&who);
    posted.retain(|line| line.contains("The answer:"));
    ensure_eq!(posted.len(), 1, "the answers posted to it");
    ensure_eq!(
        world.terminal.sent_to(&who),
        typed,
        "what was typed in its terminal"
    );
    world.host.advance(60);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Delivered),
        "code, whose commit came after the line was posted"
    );
    Ok(())
}

fn a_question_after_a_line_read_late(_: &()) -> Outcome {
    let world = World::new();
    let (id, sent_at) = an_answer_left_in_the_inbox(&world)?;
    let who = code("one", 1);
    world.agent.takes_its_posts(&who);
    stops_short(
        &world,
        &id,
        0,
        &who,
        "And which folder?",
        StopKind::NeedsAnswer,
    )?;
    holds_the_late_answer(&world, &id, sent_at)?;
    open(&world, &id, &key(1))
}

fn a_line_read_after_another_answer(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = an_answer_left_in_the_inbox(&world)?;
    let who = code("one", 1);
    let (prompt, _) = types(&world, &id, &who, "log.md")?;
    taken(&records(&world, &id, &who, &key(0), &[&prompt], None)?)?;
    let before = world.held(&id).ok_or("no held state")?;
    world.agent.takes_its_posts(&who);
    world.settle(&id);
    let after = world.held(&id).ok_or("no held state")?;
    ensure_eq!(after.ends, before.ends, "the place's ends");
    let answered = |held: &HeldState| held.stages[0].start.as_ref().map(|start| start.answered);
    ensure_eq!(answered(&after), Some(1), "the answers that it took");
    let answer = answer_to(&world, &id, &key(0))?.ok_or("no answer")?;
    ensure_eq!(answer.words.as_str(), "log.md", "the answer that counts");
    Ok(())
}

fn a_line_read_after_a_restart(_: &()) -> Outcome {
    let world = World::new();
    let (id, sent_at) = an_answer_left_in_the_inbox(&world)?;
    world.restart();
    world.settle(&id);
    open(&world, &id, &key(0))?;
    world.agent.takes_its_posts(&code("one", 1));
    world.settle(&id);
    holds_the_late_answer(&world, &id, sent_at)?;
    world.restart();
    holds_the_late_answer(&world, &id, sent_at)
}

fn whether_a_session_has_an_inbox(_: &()) -> Outcome {
    for inbox in [true, false] {
        let world = World::new();
        if inbox {
            world.agent.give_channel();
        }
        let id = fix_begun(&world, "one")?;
        let said: Vec<_> = world
            .drive
            .events()
            .into_iter()
            .filter_map(|event| match event {
                Event::AgentStarted(of) => Some(of.inbox),
                _ => None,
            })
            .collect();
        ensure_eq!(said, [Some(inbox)], "what the start's event says");
        world.restart();
        let held = world.held(&id).ok_or("no held state")?;
        ensure_eq!(
            held.stages[0].start.as_ref().and_then(|start| start.inbox),
            Some(inbox),
            "what the start holds after a restart"
        );
    }
    Ok(())
}

fn a_sleeping_agent(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = patch_hibernated(&world, "one")?;
    world.host.advance(3 * 60 * 60);
    taken(&world.engine().resume(&id))?;
    world.settle(&id);
    let who = Identity {
        resume: 1,
        ..patch_code("one", 1)
    };
    open(&world, &id, &key(0))?;
    let held = world.held(&id).ok_or("no held state")?;
    let end = held.stages[0].end.clone().ok_or("no end")?;
    ensure!(
        end.closed.is_none() && end.open_until >= Some(world.host.now()),
        "the woken agent is not kept open: {end:?}"
    );
    let asks = held
        .ends
        .iter()
        .filter(|end| matches!(&end.of, EndOf::Stage { stage, .. } if stage == "code"));
    ensure_eq!(asks.count(), 1, "the questions of code");
    let prompt = world.prompt(&id, &who).ok_or("the resume has no prompt")?;
    ensure!(
        prompt.contains(QUESTION) && prompt.contains("nobody has answered"),
        "the resume's prompt: {prompt}"
    );
    world.restarts_as_it_stood(&id)?;
    world.host.advance(60);
    let (prompt, told) = types(&world, &id, &who, "notes.md")?;
    ensure!(told.is_some(), "the agent was told nothing with the prompt");
    taken(&records(&world, &id, &who, &key(0), &[&prompt], None)?)?;
    let answer = answer_to(&world, &id, &key(0))?.ok_or("no answer")?;
    ensure_eq!(answer.words.as_str(), "notes.md", "the answer");
    ensure_eq!(
        world.held(&id).map(|held| held.stages[0].starts),
        Some(1),
        "code's starts"
    );
    Ok(())
}

fn typing_past_the_hour(_: &()) -> Outcome {
    let world = World::new();
    let (id, at) = asking(&world, "one")?;
    let who = code("one", 1);
    let until = |world: &World| -> Result<Option<Seconds>, String> {
        let held = world.held(&id).ok_or("no held state")?;
        Ok(held.stages[0].end.as_ref().and_then(|end| end.open_until))
    };
    ensure_eq!(until(&world)?, Some(at + KEEP_OPEN), "its first hour");
    for typed in 1..=3 {
        world.host.advance(KEEP_OPEN - 60);
        types(&world, &id, &who, &format!("And what of file {typed}?"))?;
        ensure_eq!(
            until(&world)?,
            Some(world.host.now() + KEEP_OPEN),
            format!("its hour after prompt {typed}")
        );
        world.settle(&id);
        open(&world, &id, &key(0))?;
    }
    ensure_eq!(world.terminal.log.count("close"), 0, "the agents closed");
    world.restart();
    world.host.advance(KEEP_OPEN);
    world.settle(&id);
    ensure_eq!(
        world.terminal.log.count("close"),
        1,
        "the agents closed an hour after the last prompt"
    );
    Ok(())
}

/// A question that is not [`QUESTION`].
const ANOTHER: &str = "I committed the log under docs. Is that its folder?";

fn a_commit_while_it_is_open(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = asking(&world, "one")?;
    let who = code("one", 1);
    let stop = |world: &World| match world.engine().stop_check(&who.to_string()) {
        Answer::StopCheck { words } => Ok(words),
        other => Err(format!("the stop check answered {other:?}")),
    };
    ensure_eq!(stop(&world)?, None, "the stop with nothing made");
    world.host.advance(60);
    let (prompt, _) = types(&world, &id, &who, "notes.md")?;
    world.commit("fix/one", &["log.rs"]);
    let words = stop(&world)?.ok_or("the stop was let through")?;
    for said in ["You committed", &key(0).to_string(), &prompt[..12]] {
        ensure!(words.contains(said), "the words say no {said:?}: {words}");
    }
    ensure_eq!(stop(&world)?, None, "the stop after it was sent back");
    open(&world, &id, &key(0))?;
    // It asks again, in the same words, which is the question that is open.
    world.host.advance(60);
    stops_short(&world, &id, 0, &who, QUESTION, StopKind::NeedsAnswer)?;
    world.settle(&id);
    open(&world, &id, &key(0))?;
    // It asks another question.
    stops_short(&world, &id, 0, &who, ANOTHER, StopKind::NeedsAnswer)?;
    world.settle(&id);
    open(&world, &id, &key(1))?;
    ensure_eq!(answer_to(&world, &id, &key(0))?, None, "the first question");
    let waits = world.status(&id)?.waiting_on.and_then(|on| on.since);
    ensure_eq!(waits, Some(world.host.now()), "since when the place waits");
    let why = refused(&records(&world, &id, &who, &key(0), &[&prompt], None)?)?;
    ensure!(why.contains(&key(1).to_string()), "the refusal: {why}");
    world.restarts_as_it_stood(&id)?;
    world.host.advance(60);
    let (prompt, _) = types(&world, &id, &who, "It is notes.md.")?;
    taken(&records(&world, &id, &who, &key(1), &[&prompt], None)?)?;
    Ok(())
}

fn a_question_after_a_stall(_: &()) -> Outcome {
    let world = World::new();
    let (id, first) = asking(&world, "one")?;
    let stalls = |world: &World| -> Result<Vec<Seconds>, String> {
        let held = world.held(&id).ok_or("no held state")?;
        let since = held.ends.iter().filter_map(|end| match &end.of {
            EndOf::Stall { since, .. } => Some(*since),
            _ => None,
        });
        Ok(since.collect())
    };
    world.host.advance(STALL_AFTER);
    world.settle(&id);
    ensure!(world.status(&id)?.stalled, "the place is not stalled");
    ensure_eq!(stalls(&world)?, [first], "the stalls on the first question");
    world.host.advance(60);
    let who = code("one", 1);
    let again = stops_short(&world, &id, 0, &who, ANOTHER, StopKind::NeedsAnswer)?;
    world.settle(&id);
    open(&world, &id, &key(1))?;
    let status = world.status(&id)?;
    ensure_eq!(
        (status.waiting_on.and_then(|on| on.since), status.stalled),
        (Some(again), false),
        "since when the place waits, and whether it is stalled"
    );
    ensure_eq!(
        question_waited_on(&world),
        Some(key(1).to_string()),
        "the question that the open wait names"
    );
    world.restarts_as_it_stood(&id)?;
    world.host.advance(STALL_AFTER);
    world.settle(&id);
    ensure!(
        world.status(&id)?.stalled,
        "the place is not stalled on its second question"
    );
    ensure_eq!(stalls(&world)?, [first, again], "the stalls on both");
    Ok(())
}

/// The key of the question that the one open wait on a person names, as the
/// drive's store holds it; none where no wait is open or it names none.
fn question_waited_on(world: &World) -> Option<String> {
    let events = world.drive.events();
    let asked = events.iter().rev().find_map(|event| match event {
        Event::WaitStarted(began)
            if wait_ended_at(&events, &began.wait_id.to_string()).is_none() =>
        {
            began.question_id.0.clone()
        }
        _ => None,
    })?;
    events.iter().find_map(|event| match event {
        Event::V10QuestionAsked(of) if of.question_id.to_string() == asked => {
            Some(of.question_key.to_string())
        }
        _ => None,
    })
}
