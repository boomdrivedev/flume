//! What one start of a stage was given, read again as it was sent: both
//! prompts of each session, and each message that its agent got later, with
//! each secret hidden
//! (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it,
//! no-tool-repeats-a-secret-or-a-private-name,
//! boom-keeps-written-words-whole-and-refuses-a-secret-before-a-key-signs).

use super::amendments::{amend, amendment, watched};
use super::question_moves::{answer_moves, answered_done, asking_key, fix_asking, make_on, MEMBER};
use super::question_sets::LOOKS_ALIKE;
use super::role_waking::{asks, fix_for};
use super::stage_context::{
    begins, code, commands, listing, plan_and_fix, prompt_of, repository, retried, sourced,
    standing, COMMAND, RULES,
};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, MessageKind, Retry, SessionGiven, StartGiven};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "given starts: each of two starts shows the source as its agent got it",
            cites: &["28"],
            run: a_source_that_changed_between,
        },
        Scenario {
            name: "given starts: a message and an answer after the start",
            cites: &["28", "53"],
            run: a_message_and_an_answer,
        },
        Scenario {
            name:
                "given starts: an amendment is a message of one start and in the prompt of the next",
            cites: &["28", "43"],
            run: an_amended_place,
        },
        Scenario {
            name:
                "given starts: a start of an older flume says that its standing prompt was not kept",
            cites: &["28"],
            run: a_start_of_an_older_flume,
        },
        Scenario {
            name: "given starts: each part of a prompt says where it came from",
            cites: &["28"],
            run: each_part_says_where_it_came_from,
        },
        Scenario {
            name: "given starts: a place let go of gives nothing",
            cites: &["28"],
            run: a_place_let_go_of,
        },
        Scenario {
            name: "given starts: a secret is hidden in what is shown and the agent got it whole",
            cites: &["28"],
            run: a_secret_is_hidden,
        },
        Scenario {
            name: "given starts: a member's signed words stand where they only look like a secret",
            cites: &["28", "42"],
            run: a_members_signed_words,
        },
    ]
}

/// What the start `n` of the code of the place `id` was given.
fn given(world: &World, id: &PlaceId, n: u32) -> Result<StartGiven, String> {
    match world.engine().start_given(id, "code", n) {
        Answer::Given(given) => Ok(given),
        other => Err(format!("the start {n} answered {other:?}")),
    }
}

/// The parts of the prompt `of` of `session`: each one's source, its version
/// and the text at its place.
fn read(session: &SessionGiven, of: PromptKind) -> Vec<(&str, Option<&str>, &str)> {
    let text = match of {
        PromptKind::Standing => session.standing.as_deref().unwrap_or_default(),
        PromptKind::Prompt => &session.text,
    };
    let parts = session.parts.iter().filter(|part| part.of == of);
    parts
        .map(|part| {
            let text = text.get(part.at.0..part.at.1).unwrap_or("no such place");
            (part.source.as_str(), part.version.as_deref(), text)
        })
        .collect()
}

fn a_source_that_changed_between(_: &()) -> Outcome {
    let world = plan_and_fix();
    let id = begins(&world, "plan", "one")?;
    world.settle(&id);
    let first = prompt_of(&world, &id, &code("plan", "one", 1))?;
    let changed = "# Other rules\n";
    world.place.set_answer(COMMAND, changed);
    world.host.advance(60);
    retried(&world, "one", 1, Some("Go on."))?;
    let second = prompt_of(&world, &id, &code("plan", "one", 2))?;
    let (ran, before) = (commands(&world), world.written());
    for (n, source, text) in [(1, RULES, first), (2, changed, second)] {
        let given = given(&world, &id, n)?;
        ensure_eq!(
            given.sessions.len(),
            1,
            format!("the sessions of start {n}")
        );
        let session = &given.sessions[0];
        ensure_eq!(
            session.standing.as_deref(),
            Some(source),
            format!("the standing prompt of start {n}")
        );
        ensure_eq!(session.text, text, format!("the prompt of start {n}"));
        ensure!(session.sent_at.is_some(), "start {n} was sent nothing");
        ensure!(!session.standing_not_kept, "start {n} kept none");
        ensure_eq!(
            read(session, PromptKind::Standing),
            vec![("boom", None, source)],
            format!("the parts of the standing prompt of start {n}")
        );
        ensure!(!given.secrets_hidden, "a secret was hidden: {given:?}");
    }
    let none = refused(&world.engine().start_given(&id, "code", 3))?;
    ensure!(none.contains("its last is 2"), "the refusal: {none}");
    ensure_eq!(commands(&world), ran, "the sources asked");
    ensure_eq!(world.written(), before, "what was written");
    Ok(())
}

fn a_message_and_an_answer(_: &()) -> Outcome {
    let world = watched();
    let id = fix_for(&world, "one", &["ops"])?;
    ensure_eq!(given(&world, &id, 1)?.messages, vec![], "before a message");
    world.host.advance(60);
    let sent = world.host.now();
    world.message(&id, "ops", "Hurry.\nThe release waits.")?;
    world.settle(&id);
    world.host.advance(60);
    world.reads(&world.address(&id)?);
    let messages = given(&world, &id, 1)?.messages;
    ensure_eq!(messages.len(), 1, "the messages");
    let message = &messages[0];
    ensure_eq!(
        (message.kind, message.at, message.from.as_deref()),
        (MessageKind::Message, sent, Some("ops")),
        "the message, its time and who sent it"
    );
    ensure_eq!(message.words, "Hurry.\nThe release waits.", "its words");
    ensure_eq!(message.read_at, Some(sent + 60), "when it was read");

    let world = World::new();
    world.keep_watch();
    let id = fix_for(&world, "one", &["ops"])?;
    asks(&world, &id)?;
    world.host.advance(60);
    let answered = world.engine().message(&id, "src/lock.rs");
    ensure!(answered.refusal().is_none(), "the answer: {answered:?}");
    let messages = given(&world, &id, 1)?.messages;
    let told: Vec<_> = messages
        .iter()
        .map(|message| (message.kind, message.words.as_str()))
        .collect();
    ensure_eq!(
        told,
        vec![(MessageKind::Answer, "src/lock.rs")],
        "the answer"
    );
    Ok(())
}

fn an_amended_place(_: &()) -> Outcome {
    let world = watched();
    let id = fix_for(&world, "one", &["ops"])?;
    world.host.advance(60);
    let amends = amendment('a', None);
    amend(&world, &id, &amends, false)?;
    world.settle(&id);
    world.reads(&world.address(&id)?);
    world.host.advance(60);
    world
        .terminal
        .set_state(&code("fix", "one", 1), AgentState::Stopped);
    let retry = world.engine().retry(&id, Retry::Current, None, true);
    ensure!(retry.refusal().is_none(), "the retry: {retry:?}");
    world.settle(&id);
    let first = given(&world, &id, 1)?;
    ensure!(
        !first.sessions[0].text.contains(&amends.words),
        "the first prompt holds it: {first:?}"
    );
    let kinds: Vec<_> = first.messages.iter().map(|message| message.kind).collect();
    ensure_eq!(kinds, vec![MessageKind::Amendment], "what came later");
    ensure!(
        first.messages[0].words.contains(&amends.words),
        "the amendment's words: {first:?}"
    );
    let second = given(&world, &id, 2)?;
    let parts = read(&second.sessions[0], PromptKind::Prompt);
    ensure!(
        parts.iter().any(|(source, version, text)| {
            (*source, *version) == ("amendment", Some(amends.id.as_str()))
                && text.contains(&amends.words)
        }),
        "no part of the next prompt is the amendment: {parts:?}"
    );
    ensure_eq!(second.messages, vec![], "the messages of the next start");
    Ok(())
}

fn a_start_of_an_older_flume(_: &()) -> Outcome {
    let world = plan_and_fix();
    let id = begins(&world, "plan", "one")?;
    world.settle(&id);
    let prompt = prompt_of(&world, &id, &code("plan", "one", 1))?;
    world.store.again(&id, |held| {
        if let Some(start) = &mut held.stages[0].start {
            start.standing = None;
            start.parts = vec![];
        }
    });
    let given = given(&world, &id, 1)?;
    let session = &given.sessions[0];
    ensure!(session.standing_not_kept, "it says that one was kept");
    ensure_eq!(session.standing, None, "its standing prompt");
    ensure_eq!(session.text, prompt, "its prompt");
    ensure_eq!(session.parts, vec![], "its parts");
    Ok(())
}

fn each_part_says_where_it_came_from(_: &()) -> Outcome {
    let (goals, style) = ("# Goals\n\nEach page is quick.\n", "Be brief.");
    let mut kind = listing("plan", Some(["goals", "brief"].map(named).to_vec()));
    kind.version = 7;
    kind.stages[0].standing = Some("Plan it first.".into());
    let world = sourced(vec![kind]);
    let mut asked = Launch {
        goals: Some(goals.into()),
        ..launch("plan", "one", Some("Mend the parser."))
    };
    asked.every_stage.instructions = Some(style.into());
    launched(&world.engine().launch(&asked))?;
    let id = World::id("plan", "one");
    world.settle(&id);
    retried(&world, "one", 1, Some("Go on."))?;
    let given = given(&world, &id, 2)?;
    let session = &given.sessions[0];
    ensure_eq!(
        read(session, PromptKind::Standing),
        vec![
            ("goals", None, goals),
            ("brief", None, "Mend the parser."),
            ("kind", Some("7"), "Plan it first."),
            ("settings", None, style),
        ],
        "the parts of the standing prompt"
    );
    let parts = read(session, PromptKind::Prompt);
    ensure_eq!(
        parts[..2],
        [
            ("kind", Some("7"), "Do one.\n\n"),
            ("words", None, "Go on.")
        ],
        "the first parts of the prompt"
    );
    let last = parts.last().map(|(source, ..)| *source);
    ensure_eq!(last, Some("flume"), "the way to stop short");
    Ok(())
}

fn named(entry: &str) -> ContextEntry {
    ContextEntry::Name(entry.into())
}

fn a_place_let_go_of(_: &()) -> Outcome {
    let world = World::new();
    let id = world.begun("notes", Some(Deliverable::Commits), "one")?;
    let stage = world.held(&id).ok_or("no place")?.stages[0].name.clone();
    let stood = world.engine().start_given(&id, &stage, 1);
    ensure!(matches!(stood, Answer::Given(_)), "it gave {stood:?}");
    world.engine.done(&id, true);
    world.engine.tidy(None);
    let gone = world.engine().start_given(&id, &stage, 1);
    ensure!(gone.refusal().is_some(), "it still gives {gone:?}");
    Ok(())
}

fn a_secret_is_hidden(_: &()) -> Outcome {
    let token = ["ghp_", "0123456789abcdefghijABCDEFGHIJ012345"].concat();
    let printed = format!("The token is {token} now.\n{LOOKS_ALIKE}");
    let world = sourced(vec![listing("plan", Some(vec![repository()]))]);
    world.place.set_answer(COMMAND, &printed);
    let id = begins(&world, "plan", "one")?;
    world.settle(&id);
    ensure_eq!(
        standing(&world, &code("plan", "one", 1))?,
        Some(printed),
        "what the agent got"
    );
    let answer = world.engine().start_given(&id, "code", 1);
    let said = answer.to_json();
    ensure!(!said.contains(&token), "the secret stands: {said}");
    ensure!(
        !said.contains("TheRestOfThem99"),
        "what looks like a secret stands: {said}"
    );
    let given = given(&world, &id, 1)?;
    ensure!(given.secrets_hidden, "it says that it hides none");
    let shown = given.sessions[0].standing.as_deref().unwrap_or_default();
    ensure!(
        shown.starts_with("The token is <secret> now.\n"),
        "what stands around the secret: {shown}"
    );
    ensure!(
        shown.contains("/home/ann/notes/keys.md"),
        "a path is hidden: {shown}"
    );
    Ok(())
}

fn a_members_signed_words(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    let id = fix_asking(&world, "one")?;
    let key = asking_key().to_string();
    let made = make_on(&world, &id, &key, "answer", Some(LOOKS_ALIKE), 1)?;
    answer_moves(&world)?;
    answered_done(&world, &made)?;
    let messages = given(&world, &id, 1)?.messages;
    ensure_eq!(messages.len(), 1, "the messages");
    ensure_eq!(
        (messages[0].kind, messages[0].from.as_deref()),
        (MessageKind::Answer, Some(MEMBER)),
        "the answer and who gave it"
    );
    ensure_eq!(messages[0].words, LOOKS_ALIKE, "the words that they signed");
    Ok(())
}
