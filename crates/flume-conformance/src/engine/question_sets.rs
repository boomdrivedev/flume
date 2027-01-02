//! A question that an agent asks as a set of parts, over the fakes: the set
//! goes to the store beside its text, a member's picks are held to it before
//! anything is done, and the agent gets the answer once and whole
//! (a-question-has-one-form-in-each-store-and-on-each-page,
//! a-members-move-on-a-places-question-is-an-event-in-flumes-store). Each
//! scenario cites the clauses of the waits it holds.

use super::asking_back::made;
use super::question_moves::{
    answer_moves, answered_done, answered_not_done, asking_key, fix_asking, make_on, question,
    store_id,
};
use super::settling::fix_begun;
use super::world::World;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::machine::words::{holds_secret, Known};
use flume_core::{Answer, Answering, Retry};
use flume_seams::*;
use serde_json::{json, Value};

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "question sets: a stop-short asked as a set goes to the store with the set and its text, and reads alike after a restart",
            cites: &["41", "42", "130"],
            run: a_set_is_asked,
        },
        Scenario {
            name: "question sets: a set that the form refuses, that nobody could answer or that holds a path of the computer is refused with what to mend, and the stage goes on",
            cites: &["41"],
            run: a_set_refused,
        },
        Scenario {
            name: "question sets: a member's picks reach the agent once as one text, and the store keeps them as they are",
            cites: &["42", "49"],
            run: picks_reach_the_agent,
        },
        Scenario {
            name: "question sets: picks that do not fit the set are answered not done with why, change nothing, and the question still takes an answer",
            cites: &["42", "49"],
            run: picks_that_do_not_fit,
        },
        Scenario {
            name: "question sets: an answer in one text, a member's or a command's, is taken for a set as it is for a text, with no picks",
            cites: &["42", "49"],
            run: one_text_answers_a_set,
        },
        Scenario {
            name: "question sets: picks on a question asked in one text, or beside words, are answered not done",
            cites: &["42", "49"],
            run: picks_that_nothing_takes,
        },
        Scenario {
            name: "question sets: what a member signed is handed on whole: words that only look like a secret and a path reach the agent letter for letter, by parts and in one text, also after a restart, and the move they signed stays as it was",
            cites: &["42", "49"],
            run: signed_words_are_handed_on_whole,
        },
        Scenario {
            name: "question sets: a signed answer that a fresh agent carries is whole in its prompt, and the instructions of the retry and of the start have it cleaned",
            cites: &["42", "49"],
            run: a_carried_answers_instructions_are_cleaned,
        },
        Scenario {
            name: "question sets: an asking back with a sure secret in its words or in what was picked is refused with nothing recorded, and one that only looks like it has one is taken",
            cites: &["42", "49"],
            run: an_asking_back_is_looked_at_whole,
        },
        Scenario {
            name: "question sets: words typed to a command reach the agent whole, and the event of the answer has them cleaned",
            cites: &["42", "49"],
            run: typed_words_reach_the_agent_whole,
        },
        Scenario {
            name: "question sets: a member's answer, asking back or new words with a sure secret are answered not done, naming the part, the line and the length and never the value, and the question still takes an answer",
            cites: &["42", "49"],
            run: a_signed_secret_is_refused_as_it_is_taken,
        },
    ]
}

const MEMBER: &str = "member-7f3a";

pub(super) fn refund() -> Value {
    json!({ "questions": [
        {
            "id": "who", "text": "Who may give a refund over £500?", "answer": "one",
            "options": [
                { "id": "second", "label": "A second person",
                  "detail": "Anyone else on support says yes first." },
                { "id": "lead", "label": "The team's lead",
                  "detail": "The lead of support says yes first." }
            ]
        },
        {
            "id": "days", "text": "Within how many days?", "answer": "number",
            "least": 1, "most": 90, "unit": "days",
            "only_if": { "question": "who", "option": "second" }
        }
    ] })
}

/// The code stage of the fix `id` asks `set`.
pub(super) fn ask(world: &World, id: &PlaceId, set: &Value) -> Result<Answer, String> {
    let start = world
        .held(id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("the code stage has no start")?;
    let (identity, secret) = (start.identity.to_string(), &start.secret.0);
    Ok(world
        .engine
        .needs_set(&identity, secret, &set.to_string(), None))
}

/// The fix `one`, its code stage stopped short asking [`refund`], settled.
fn asking(world: &World) -> Result<PlaceId, String> {
    let id = fix_begun(world, "one")?;
    let asked = ask(world, &id, &refund())?;
    ensure!(asked.refusal().is_none(), "the stop-short: {asked:?}");
    world.settle(&id);
    Ok(id)
}

/// [`pick_on`], on the stop-short of the code stage.
fn pick(
    world: &World,
    id: &PlaceId,
    answers: Value,
    words: Option<&str>,
    n: u8,
) -> Result<String, String> {
    pick_on(world, id, &asking_key().to_string(), answers, words, n)
}

/// A member's `answer` to the question of `id` whose key begins with `key`,
/// with `answers`, beside `words` where given, under an id of `n`: its id.
pub(super) fn pick_on(
    world: &World,
    id: &PlaceId,
    key: &str,
    answers: Value,
    words: Option<&str>,
    n: u8,
) -> Result<String, String> {
    let place = store_id(world, id)?;
    let asked = question(world, id, key)?;
    let stored = world.drive.place(&place)?.ok_or("no place in the store")?;
    let made = MoveFacts {
        id: format!("019ad3b0-1a00-7b11-8c22-3d44e55f60{n:02x}"),
        place,
        question: asked.id,
        r#move: "answer".into(),
        words: words.map(str::to_string),
        answers: Some(serde_json::from_value(answers).map_err(|why| why.to_string())?),
        by: MEMBER.into(),
        made_at: "2026-12-28T09:30:00Z".into(),
        answer: None,
        picked: None,
        said: vec![],
    };
    world.drive.commit(&[stored.made_event(&made)])?;
    Ok(made.id)
}

/// The end of the stop-short of `held`.
fn stop_short(held: &HeldState) -> Result<&EndHeld, String> {
    held.ends
        .iter()
        .find(|end| end.of.end_key() == asking_key())
        .ok_or_else(|| "no stop-short stands".to_string())
}

/// The place `id` as it reads after a restart: its ends as they stood, but
/// for the mark that a delivery is recorded. No event of the place says it,
/// since the drive's store holds the delivery itself
/// (each-event-of-a-place-holds-its-own-facts).
fn restarted(world: &World, id: &PlaceId) -> Result<HeldState, String> {
    let mut ends = world.held(id).ok_or("the place is gone")?.ends;
    for end in &mut ends {
        end.delivery_recorded = false;
    }
    world.restart();
    let held = world.held(id).ok_or("the place is gone")?;
    ensure_eq!(held.ends, ends, "the ends after a restart");
    Ok(held)
}

/// How often the stores hold the delivery of the stop-short, and how often a
/// notice named it.
fn told(world: &World) -> (usize, usize) {
    let key = asking_key().to_string();
    let recorded = world.deliveries().into_iter().filter(|event| {
        matches!(event, weir_delivery::Event::Delivery(delivery)
            if delivery.key().as_str().ends_with(&key))
    });
    let notices = world.terminal.every_notice().into_iter();
    let named = notices.filter(|(_, words)| words.contains(&key));
    (recorded.count(), named.count())
}

fn a_set_is_asked(_: &()) -> Outcome {
    let world = World::new();
    let id = asking(&world)?;
    let text = "1. Who may give a refund over £500? (pick one)\n\
                - A second person: Anyone else on support says yes first.\n\
                - The team's lead: The lead of support says yes first.\n\
                2. Within how many days? (a number of days, 1 to 90) (only with “A second person” in 1)";
    let asked = question(&world, &id, &asking_key().to_string())?;
    let set: QuestionSet = serde_json::from_value(refund()).map_err(|why| why.to_string())?;
    ensure_eq!(asked.words.as_deref(), Some(text), "the question's text");
    ensure_eq!(asked.set.as_ref(), Some(&set), "the store's set");
    ensure_eq!(
        asked.moves,
        ["answer", "retry", "drop", "ask"]
            .map(str::to_string)
            .to_vec(),
        "the question's moves"
    );
    let before = told(&world);
    ensure_eq!(before.0, 1, "the stop-short's deliveries");
    let held = restarted(&world, &id)?;
    let asks = stop_short(&held)?;
    let EndOf::Stage { end, .. } = &asks.of else {
        return Err("the stop-short is no stage's end".into());
    };
    ensure_eq!(end.set.as_ref(), Some(&set), "the end's set");
    ensure_eq!(
        held.stages[0].end.as_ref().and_then(|end| end.set.as_ref()),
        Some(&set),
        "the stage's end's set"
    );
    // The delivery is recorded once and noticed no second time
    // (a-delivery-is-recorded-once-per-key-and-never-changes).
    world.settle(&id);
    ensure_eq!(
        told(&world),
        before,
        "the stop-short's deliveries and notices after the restart"
    );
    Ok(())
}

fn a_set_refused(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let mut unnamed = refund();
    unnamed["questions"][1]["only_if"]["option"] = json!("nobody");
    let mut path = refund();
    path["questions"][0]["options"][0]["detail"] =
        json!("As /Users/someone/notes/refunds.md has it.");
    for (set, naming) in [
        (json!({ "questions": [] }), "/questions"),
        (unnamed, "`nobody`"),
        (path, "/questions/0/options/0/detail"),
    ] {
        let asked = ask(&world, &id, &set)?;
        let why = asked.refusal().ok_or("the set was taken")?;
        ensure!(
            why.contains(naming) && why.contains("nothing was recorded"),
            "the refusal names no {naming}: {why}"
        );
        ensure!(
            !why.contains("/Users/someone"),
            "the refusal holds the path: {why}"
        );
    }
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the code stage after the refusals"
    );
    // Mended, it is asked.
    let asked = ask(&world, &id, &refund())?;
    ensure!(asked.refusal().is_none(), "the mended set: {asked:?}");
    Ok(())
}

fn picks_reach_the_agent(_: &()) -> Outcome {
    let world = World::new();
    let id = asking(&world)?;
    let picks = json!({
        "who": { "options": ["second"], "words": "On a weekend, the lead." },
        "days": { "number": 14 }
    });
    let made = pick(&world, &id, picks.clone(), None, 1)?;
    answer_moves(&world)?;
    let text = "Who may give a refund over £500? A second person. On a weekend, the lead.\n\
                Within how many days? 14 days.";
    let asked = question(&world, &id, &asking_key().to_string())?;
    let answer = asked.answer.ok_or("the question holds no answer")?;
    let picks: Answers = serde_json::from_value(picks).map_err(|why| why.to_string())?;
    ensure_eq!(answer.words.as_str(), text, "the answer's text");
    ensure_eq!(answer.by.as_deref(), Some(MEMBER), "who gave it");
    ensure_eq!(answer.answers.as_ref(), Some(&picks), "the store's picks");
    let stored = world.drive.place(&store_id(&world, &id)?)?;
    let done = stored
        .as_ref()
        .and_then(|place| place.move_of(&made))
        .and_then(|made| made.answer.as_ref())
        .map(|answer| (answer.done, answer.words.clone()));
    ensure_eq!(done, Some((true, None)), "the move's answer");
    // The agent kept open for the answer gets it whole, and once.
    let agent = World::identity("fix", "one", "code", 1);
    let mut sent = world.terminal.sent_to(&agent);
    sent.retain(|sent| sent.contains(text));
    ensure_eq!(sent.len(), 1, format!("the answers sent: {sent:?}"));
    let before = world.held(&id).ok_or("the place is gone")?;
    ensure_eq!(
        stop_short(&before)?
            .answer
            .as_ref()
            .and_then(|answer| answer.answers.as_ref()),
        Some(&picks),
        "the stop-short's picks"
    );
    restarted(&world, &id)?;
    Ok(())
}

fn picks_that_do_not_fit(_: &()) -> Outcome {
    let world = World::new();
    let id = asking(&world)?;
    let before = world.held(&id);
    let second = |days: Value| json!({ "who": { "options": ["second"] }, "days": days });
    let mut n = 0;
    for (picks, naming) in [
        (json!({}), "`who` must be answered"),
        (json!({ "who": { "options": ["ceo"] } }), "no option `ceo`"),
        (
            json!({ "who": { "options": ["second"] } }),
            "`days` must be answered",
        ),
        (second(json!({ "number": 91 })), "limits of 1 to 90"),
        (second(json!({})), "`days` has an answer that holds nothing"),
        (
            json!({ "who": { "words": " \n" } }),
            "`who` has an answer that holds nothing",
        ),
        (
            json!({ "who": { "options": ["lead"] }, "days": { "number": 2 } }),
            "asked only with an option",
        ),
        (
            json!({ "who": { "options": ["lead"] }, "why": { "words": "x" } }),
            "no question `why`",
        ),
    ] {
        n += 1;
        let made = pick(&world, &id, picks, None, n)?;
        answer_moves(&world)?;
        answered_not_done(&world, &made, &[naming, "not taken"])?;
    }
    // One text of only white space answers no set either.
    let key = asking_key().to_string();
    let made = make_on(&world, &id, &key, "answer", Some(" \n"), n + 1)?;
    answer_moves(&world)?;
    answered_not_done(&world, &made, &["only white space"])?;
    ensure_eq!(world.held(&id), before, "the place after the refused picks");
    // The question still takes an answer, the person's own words alone too.
    pick(
        &world,
        &id,
        json!({ "who": { "words": "Nobody." } }),
        None,
        n + 2,
    )?;
    answer_moves(&world)?;
    let asked = question(&world, &id, &asking_key().to_string())?;
    ensure_eq!(
        asked.answer.map(|answer| answer.words),
        Some(
            "Who may give a refund over £500? Nobody.\nWithin how many days? Not asked."
                .to_string()
        ),
        "the answer"
    );
    Ok(())
}

fn one_text_answers_a_set(_: &()) -> Outcome {
    let words = "A second person, within two weeks.";
    for member in [true, false] {
        let world = World::new();
        let id = asking(&world)?;
        if member {
            make_on(
                &world,
                &id,
                &asking_key().to_string(),
                "answer",
                Some(words),
                1,
            )?;
            answer_moves(&world)?;
        } else {
            let retried = world.engine.retry_answering(
                &id,
                Retry::Stage("code".into()),
                Some(words.into()),
                false,
                &Answering {
                    key: Some(asking_key()),
                    by: Some("design".into()),
                    ..Answering::default()
                },
            );
            ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
        }
        let asked = question(&world, &id, &asking_key().to_string())?;
        let answer = asked.answer.ok_or("the question holds no answer")?;
        ensure_eq!(
            (answer.words.as_str(), answer.answers),
            (words, None),
            "the answer"
        );
    }
    Ok(())
}

fn picks_that_nothing_takes(_: &()) -> Outcome {
    let who = json!({ "who": { "options": ["lead"] } });
    // The question was asked in one text.
    let world = World::new();
    let id = fix_asking(&world, "one")?;
    let made = pick(&world, &id, who.clone(), None, 1)?;
    answer_moves(&world)?;
    answered_not_done(&world, &made, &["one text", "answered in words"])?;
    // The answer is said twice.
    let world = World::new();
    let id = asking(&world)?;
    let made = pick(&world, &id, who, Some("The lead."), 1)?;
    answer_moves(&world)?;
    answered_not_done(&world, &made, &["said once"])?;
    ensure!(
        question(&world, &id, &asking_key().to_string())?
            .answer
            .is_none(),
        "the question holds an answer"
    );
    Ok(())
}

/// A person's sentence with a name that only looks like a secret, and with a
/// path of a computer.
pub(super) const LOOKS_ALIKE: &str =
    "The key is 3rd-Party-Logins2-And-TheRestOfThem99, as /home/ann/notes/keys.md says.\n  Keep  both.";

fn signed_words_are_handed_on_whole(_: &()) -> Outcome {
    ensure!(
        holds_secret(LOOKS_ALIKE, &Known::default())
            && !limits::sure_secret(LOOKS_ALIKE, &Known::default()),
        "the sentence looks like no secret, or is one"
    );
    for by_parts in [true, false] {
        let world = World::new();
        let id = asking(&world)?;
        let made = match by_parts {
            true => pick(
                &world,
                &id,
                json!({ "who": { "options": ["lead"], "words": LOOKS_ALIKE } }),
                None,
                1,
            )?,
            false => make_on(
                &world,
                &id,
                &asking_key().to_string(),
                "answer",
                Some(LOOKS_ALIKE),
                1,
            )?,
        };
        let signed = |world: &World| -> Result<MoveFacts, String> {
            let stored = world.drive.place(&store_id(world, &id)?)?;
            let of = stored.as_ref().and_then(|place| place.move_of(&made));
            let of = of.ok_or("the store holds no such move")?;
            Ok(MoveFacts {
                answer: None,
                ..of.clone()
            })
        };
        let before = signed(&world)?;
        answer_moves(&world)?;
        answered_done(&world, &made)?;
        let agent = World::identity("fix", "one", "code", 1);
        let sent = world.terminal.sent_to(&agent);
        ensure!(
            sent.iter().any(|sent| sent.contains(LOOKS_ALIKE)),
            "the agent did not get the words as they were signed: {sent:?}"
        );
        ensure_eq!(signed(&world)?, before, "the move as it was signed");
        let told = answers_told(&world);
        ensure_eq!(told.len(), 1, "the events of the answer");
        ensure_eq!(
            told[0].contains("/home/ann") && told[0].contains("3rd-Party-Logins2"),
            limits::FORMS_KEEP_WHAT_A_PERSON_GAVE,
            "whether the event holds the words as they were given"
        );
        let held = restarted(&world, &id)?;
        let answer = stop_short(&held)?.answer.as_ref();
        ensure!(
            answer.is_some_and(|answer| answer.words.contains(LOOKS_ALIKE)),
            "the answer after a restart: {answer:?}"
        );
    }
    Ok(())
}

fn a_carried_answers_instructions_are_cleaned(_: &()) -> Outcome {
    let world = World::new();
    let id = asking(&world)?;
    // The agent kept open is let go, so a fresh one carries the answer.
    world.host.advance(flume_core::KEEP_OPEN);
    world.settle(&id);
    let key = asking_key().to_string();
    let made = make_on(&world, &id, &key, "answer", Some(LOOKS_ALIKE), 1)?;
    answer_moves(&world)?;
    answered_done(&world, &made)?;
    let fresh = World::identity("fix", "one", "code", 2);
    let prompt = world.prompt(&id, &fresh).ok_or("no fresh agent")?;
    ensure!(
        prompt.contains(LOOKS_ALIKE),
        "the words are not whole in {prompt}"
    );
    let events = world.drive.events();
    for name in ["v10.RetryRequested", "v10.StageStarted"] {
        let of = events.iter().rev().find(|event| event.name() == name);
        let args = of.ok_or_else(|| format!("no {name}"))?.args();
        let said = args["instructions"]["text"].as_str().unwrap_or_default();
        ensure!(
            said.contains("<secret>") && said.contains("<path>"),
            "the instructions of {name}: {args}"
        );
        ensure!(
            !args.to_string().contains("3rd-Party-Logins2"),
            "{name} holds the name"
        );
    }
    Ok(())
}

fn an_asking_back_is_looked_at_whole(_: &()) -> Outcome {
    let token = ["ghp_", "0123456789abcdefghijABCDEFGHIJ012345"].concat();
    let secret = format!("The lead.\nUse {token} for it.");
    let world = World::new();
    let id = asking(&world)?;
    let before = world.held(&id);
    let asks = |words: &str, part: &str| -> Result<Answer, String> {
        let picked = json!({ "who": { "options": ["lead"], "words": part } });
        let picked: Answers = serde_json::from_value(picked).map_err(|why| why.to_string())?;
        let by = Answering::default();
        Ok(world
            .engine()
            .ask_back(&id, Some("code"), words, Some(&picked), &by))
    };
    for (words, part) in [("What does it cost?", &*secret), (&*secret, "Yes.")] {
        let refused = asks(words, part)?;
        let why = refused.refusal().ok_or("a secret was taken")?;
        let length = format!("in line 2, {} characters long", token.len());
        ensure!(
            why.contains(&length) && !why.contains(&token),
            "the refusal: {why}"
        );
        ensure_eq!(world.held(&id), before, "the place after the refusal");
    }
    let taken = asks(LOOKS_ALIKE, LOOKS_ALIKE)?;
    ensure!(taken.refusal().is_none(), "a likeness: {taken:?}");
    Ok(())
}

/// The words of each answer that the drive's store has an event of.
fn answers_told(world: &World) -> Vec<String> {
    let events = world.drive.events();
    let answers = events
        .iter()
        .filter(|event| event.name() == "v10.AnswerReceived");
    answers.map(|event| event.args().to_string()).collect()
}

fn typed_words_reach_the_agent_whole(_: &()) -> Outcome {
    for retries in [true, false] {
        let world = World::new();
        let id = asking(&world)?;
        let engine = world.engine();
        let answer = match retries {
            true => engine.retry(
                &id,
                Retry::Stage("code".into()),
                Some(LOOKS_ALIKE.into()),
                false,
            ),
            false => engine.message(&id, LOOKS_ALIKE),
        };
        ensure!(answer.refusal().is_none(), "the typed answer: {answer:?}");
        let agent = World::identity("fix", "one", "code", 1);
        let sent = world.terminal.sent_to(&agent);
        ensure!(
            sent.iter().any(|sent| sent.contains(LOOKS_ALIKE)),
            "the agent did not get the words as they were typed: {sent:?}"
        );
        let told = answers_told(&world);
        ensure_eq!(told.len(), 1, "the events of the answer");
        for event in world.drive.events() {
            let said = event.args().to_string();
            ensure!(
                !said.contains("/home/ann") && !said.contains("3rd-Party-Logins2"),
                "an event holds what was typed: {said}"
            );
        }
    }
    Ok(())
}

fn a_signed_secret_is_refused_as_it_is_taken(_: &()) -> Outcome {
    let token = ["ghp_", "0123456789abcdefghijABCDEFGHIJ012345"].concat();
    let secret = format!("On a weekend, the lead.\nUse {token} for it.");
    let length = format!("in line 2, {} characters long", token.len());
    let world = World::new();
    let id = asking(&world)?;
    let key = asking_key().to_string();
    let before = world.held(&id);
    let lead = |words: &str| json!({ "who": { "options": ["lead"], "words": words } });
    let signal = || SaidFacts {
        signal: "palette/dlv-1#1".into(),
        words: secret.clone(),
    };
    let picked: Answers = serde_json::from_value(lead(&secret)).map_err(|why| why.to_string())?;
    let clean: Answers = serde_json::from_value(lead("Yes.")).map_err(|why| why.to_string())?;
    let moves = [
        (pick(&world, &id, lead(&secret), None, 1)?, "`who`"),
        (
            make_on(&world, &id, &key, "answer", Some(&secret), 2)?,
            "the answer",
        ),
        (
            made(&world, &id, &key, "answer", 3, |made| {
                made.answers = Some(clean.clone());
                made.said = vec![signal()];
            })?,
            "the new words",
        ),
        (
            made(&world, &id, &key, "ask", 4, |made| {
                made.words = Some("What does it cost?".into());
                made.picked = Some(picked.clone());
            })?,
            "`who`",
        ),
    ];
    let private = [
        "-----BEGIN PRIVATE",
        " KEY-----\nMIIBVgIBADANBgkqhkiG9w0BAQEFAASC",
    ]
    .concat();
    let holds_key = make_on(&world, &id, &key, "answer", Some(&private), 6)?;
    answer_moves(&world)?;
    answered_not_done(
        &world,
        &holds_key,
        &["the answer", "hold a secret", "still takes an answer"],
    )?;
    for (made, naming) in &moves {
        answered_not_done(
            &world,
            made,
            &[naming, "hold a secret", &length, "still takes an answer"],
        )?;
    }
    let stored = world.drive.place(&store_id(&world, &id)?)?;
    for (made, _) in &moves {
        let answer = stored.as_ref().and_then(|place| place.move_of(made));
        let words = answer.and_then(|made| made.answer.as_ref()?.words.clone());
        ensure!(
            !words.unwrap_or_default().contains(&token),
            "the move's answer repeats the secret"
        );
    }
    ensure_eq!(world.held(&id), before, "the place after the refused moves");
    let made = pick(&world, &id, lead("It is where the keys are kept."), None, 5)?;
    answer_moves(&world)?;
    answered_done(&world, &made)
}
