//! Words that a person types to an agent whose question is open
//! (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
//!
//! Nothing that somebody types closes a question by itself. With each such
//! prompt the agent is told the three things that it can be, an answer, a
//! part of one or none, with the question's key and the prompt's, and the
//! time that it is kept open starts anew. The agent, which reads the words,
//! records them as the answer, naming the prompts that it takes it from.
//! flume reads those prompts' words itself, from the session on this
//! computer, and takes the answer only where the question is open, the
//! answer fits its form, and each prompt is a person's, whole, and came
//! after the question. The stage then goes on as after any other answer,
//! under the same start, and what its agent made since the first prompt
//! named counts.
//!
//! What stood when a prompt was typed, the branch's head, the time and
//! Boom's last entry, is noted in the place's own folder, under the prompt's
//! key and with none of its words
//! (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
//! No act that takes a signature is an answer here.
//!
//! An answer from elsewhere that flume posted to the session's inbox, and
//! refused since the session did not read it in time, still lies there. It is
//! noted beside, before it is posted, with who gave it and when it was sent.
//! Where its line turns up in the session while the question is open, that is
//! the answer, and flume records it then. Once the question is closed, a line
//! that turns up changes nothing.

use crate::acts::{asked, ended_by, given_words};
use crate::agent_acts::keep_open;
use crate::answer_takes::take_words;
use crate::machine::asks::requests::{being_taken, AnswerFound, PromptTyped};
use crate::open_sessions::{handed_words, open_question, Kept};
use crate::start::Starts;
use crate::{Answer, Engine};
use flume_seams::*;
use serde::{Deserialize, Serialize};

/// How much of a prompt's key names it to its agent.
const KEY: usize = 12;

/// The fewest characters of a prompt's key that name it.
const LEAST: usize = 8;

/// What flume notes of the newest question of one run, and of the prompts
/// that came to its agent since.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Notes {
    /// The question's key.
    #[serde(default)]
    question: String,
    /// What stood when it was asked.
    #[serde(default)]
    asked: Option<Ask>,
    /// Whether its agent was sent back for what it made while it is open.
    #[serde(default)]
    sent_back: bool,
    /// Whether its agent was told that an answer to it is being taken.
    #[serde(default)]
    told_taken: bool,
    /// Each prompt that a person typed since.
    #[serde(default)]
    typed: Vec<TypedNote>,
    /// The key of each prompt that flume typed into the session.
    #[serde(default)]
    sent: Vec<String>,
    /// Each answer to it that flume posted to the session's inbox, as its
    /// take held it, in the order in which they were posted.
    #[serde(default)]
    posted: Vec<AnswerClaim>,
}

impl Notes {
    /// These notes where they are of the question `question`, and else new
    /// ones of it, which keep what flume typed into the session.
    fn of(self, question: &str) -> Notes {
        if self.question == question {
            return self;
        }
        Notes {
            question: question.to_string(),
            sent: self.sent,
            ..Notes::default()
        }
    }
}

/// A prompt that a person typed, by its key, and what stood then.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct TypedNote {
    key: String,
    ask: Ask,
}

/// The file in `folder`, a place's own, that holds what flume notes of the
/// question of the run of `agent`, an identity as it is written, whichever
/// resume of it runs. It stands once the run asked one.
pub fn question_notes(folder: &str, agent: &str) -> String {
    let run = match agent.rsplit_once(':') {
        Some((before, start)) => {
            let start = start.split_once('.').map_or(start, |(start, _)| start);
            format!("{before}:{start}")
        }
        None => agent.to_string(),
    };
    format!("{folder}/questions/{}.json", run.replace('/', "%"))
}

/// Whether `key` is still the open question of the stage at `index` and may
/// take an answer at `now`; or why not, with the answer that it took or that
/// is being taken, so that its agent reads it.
pub(crate) fn still_open(
    held: &HeldState,
    index: usize,
    key: &EndKey,
    now: Seconds,
) -> Result<(), String> {
    let named = held.ends.iter().find(|end| end.of.end_key() == *key);
    if let Some(answer) = named.and_then(|end| end.answer.as_ref()) {
        return Err(format!(
            "the question {key} {} {} at {}, and one answer counts, the first. That answer: {}",
            ended_by(answer),
            answer.giver(),
            answer.at,
            answer.words
        ));
    }
    let Some(open) = open_question(held, index) else {
        return Err(format!("the question {key} is not open: you wait on none"));
    };
    let waits = open.of.end_key();
    if waits != *key {
        return Err(format!(
            "the question {key} is not open: you wait on the answer to {waits}"
        ));
    }
    if being_taken(open, &held.place.id, now).is_none() {
        return Ok(());
    }
    let take = open.claim.as_ref();
    let words = take.map(take_words).unwrap_or_default();
    let answer = take.and_then(|take| take.words.as_deref());
    Err(format!(
        "another answer to the question {key} is being taken, {words}, and one answer counts, the first. That answer: {}",
        answer.unwrap_or_default()
    ))
}

/// `text` with every run of white space one space.
fn collapsed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A key as its agent is told it.
fn short(key: &str) -> &str {
    key.get(..KEY).unwrap_or(key)
}

/// The words with a prompt `prompt` that a person typed while the question
/// `key` is open, one asked with a form where `set`.
fn three_ways(key: &str, prompt: &str, set: bool) -> String {
    let answers = match set {
        true => " --answers <file>",
        false => "",
    };
    let form = match set {
        true => " Give a pick, a number or words for each part in `<file>`, or `-` for standard input, as `flume answered --help` says. Words that you give for a part are the person's own, as they typed them.",
        false => " Give no words: flume takes the person's own.",
    };
    format!(
        "Your question {key} is open, and a person typed this prompt, {prompt}, in your terminal. It is one of three:\n\
         - It answers the question. Before any other work, record the answer: `flume answered {key} --prompt {prompt}{answers}`, with one more `--prompt <key>` for each other prompt that it is taken from.{form} flume reads the prompts itself, and your stage goes on once it took the answer.\n\
         - It answers a part of it. Say here what is still open. Record the answer once each part that must have one has one, naming every prompt.\n\
         - It answers nothing, such as a question back. Reply here. The question stays open, and nothing is recorded.\n\
         You never accept, send back or drop work, approve a plan or start work for a person: each takes their own signature. Where they ask for one, say that its button is on the page of this work."
    )
}

impl Engine {
    fn notes_of(&self, id: &PlaceId, identity: &Identity) -> Notes {
        let path = question_notes(&self.store.folder(id), &identity.to_string());
        let text = self.store.read_file(id, &path);
        text.and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    fn keep_notes(&self, id: &PlaceId, identity: &Identity, notes: &Notes) {
        let path = question_notes(&self.store.folder(id), &identity.to_string());
        let text = serde_json::to_string(notes).unwrap_or_default();
        if let Err(why) = self.store.write_file(id, &path, &text) {
            self.log(&format!(
                "what flume notes of the question of {identity} was not written: {why}"
            ));
        }
    }

    /// Notes the question that the agent under `identity` just asked, and
    /// what stands now, which its commits and versions are read against.
    pub(crate) fn note_question(&self, id: &PlaceId, identity: &Identity) {
        let Some(held) = self.store.read(id).map(|read| read.state) else {
            return;
        };
        let Some(index) = held.index_of(identity) else {
            return;
        };
        let Some(end) = open_question(&held, index) else {
            return;
        };
        let notes = Notes {
            question: end.of.end_key().to_string(),
            asked: Some(self.ask_now(&held, index)),
            sent: self.notes_of(id, identity).sent,
            ..Notes::default()
        };
        self.keep_notes(id, identity, &notes);
    }

    /// Notes `words`, which flume is about to type into the session of
    /// `start`, where its agent has a question open, so that they are never
    /// read as a person's.
    pub(crate) fn note_sent(&self, id: &PlaceId, start: &StartHeld, words: &str) {
        let key = self
            .agent(&start.program)
            .and_then(|agent| agent.prompt_key(words));
        let held = self.store.read(id).map(|read| read.state);
        let open = held.is_some_and(|held| {
            let index = held.index_of(&start.identity);
            index.is_some_and(|index| open_question(&held, index).is_some())
        });
        let Some(key) = key.filter(|_| open) else {
            return;
        };
        let mut notes = self.notes_of(id, &start.identity);
        if !notes.sent.contains(&key) {
            notes.sent.push(key);
            self.keep_notes(id, &start.identity, &notes);
        }
    }

    /// Notes the answer that this command takes and is about to post to the
    /// inbox of the session of `start`, so that its line is known where it
    /// turns up there only after the answer was refused. Nothing for words
    /// that answer no question.
    pub(crate) fn note_posted(&self, id: &PlaceId, start: &StartHeld) {
        let Some(held) = self.store.read(id).map(|read| read.state) else {
            return;
        };
        let index = held.index_of(&start.identity);
        let open = index.and_then(|index| open_question(&held, index));
        let command = self.host.command();
        let Some((end, take)) = open.and_then(|end| {
            let take = end.claim.as_ref()?;
            let ours = take.handed && take.process.as_deref() == Some(command.as_str());
            ours.then_some((end, take))
        }) else {
            return;
        };
        let question = end.of.end_key().to_string();
        let mut notes = self.notes_of(id, &start.identity).of(&question);
        notes.posted.push(take.clone());
        self.keep_notes(id, &start.identity, &notes);
    }

    /// Records, as the answer to each question of the place that is open and
    /// that no other answer is being taken for, the first answer posted to
    /// its session whose line turned up there after it was refused: with who
    /// gave it and when it was sent, counted from what stood then. True when
    /// it recorded one
    /// (a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open).
    pub(crate) fn take_late(&self, id: &PlaceId) -> bool {
        let Some(held) = self.store.read(id).map(|read| read.state) else {
            return false;
        };
        let mut wrote = false;
        for index in 0..held.stages.len() {
            let Some(found) = self.late_answer(&held, index) else {
                continue;
            };
            let key = found.key.clone();
            match self.ask_or_why(id, found) {
                Ok(Some(Ok(()))) => wrote = true,
                // Another write moved the question on, or its agent ended.
                Ok(_) => {}
                Err(why) => self.log(&format!(
                    "the answer to the question {key}, which its agent read late, was not recorded: {why}"
                )),
            }
        }
        wrote
    }

    /// The answer that the session of the stage at `index` read late, where
    /// its question is open and it read one.
    fn late_answer(&self, held: &HeldState, index: usize) -> Option<AnswerFound> {
        let end = open_question(held, index)?;
        let kept = Kept::at(held, Some(index))?;
        let key = end.of.end_key();
        still_open(held, index, &key, self.host.now()).ok()?;
        let start = held.stages[index].start.as_ref()?;
        let id = &held.place.id;
        let notes = self.notes_of(id, &start.identity);
        if notes.question != key.to_string() || notes.posted.is_empty() {
            return None;
        }
        let agent = self.agent(&start.program)?;
        let folder = self.store.folder(id);
        let question = match &end.of {
            EndOf::Stage { end, .. } => end.words.as_deref().unwrap_or_default(),
            _ => return None,
        };
        let (take, sent_at) = notes.posted.iter().find_map(|take| {
            let sent = take.sent?;
            let act = take.act.unwrap_or(Act::Message);
            let words = given_words(held, &key, act, take.words.as_deref()?);
            let line = handed_words(held, question, &words, &take.amendments);
            let line = self.as_sent(id, &key, line);
            let took = agent.took(&folder, &start.identity, &line, sent);
            matches!(took, Received::Received { .. }).then_some((take, sent))
        })?;
        let now = self.host.now();
        Some(AnswerFound {
            kept,
            key,
            answer: AnswerHeld {
                words: take.words.clone()?,
                answers: take.answers.clone(),
                act: take.act.unwrap_or(Act::Message),
                at: now,
                session: Some(Handed {
                    sent_at,
                    received_at: now,
                }),
                by: take.by.clone(),
                key: take.key.clone(),
                typed: None,
            },
            ask: take
                .ask
                .clone()
                .unwrap_or_else(|| self.ask_now(held, index)),
            amendments: take.amendments.clone(),
        })
    }

    /// The key of each prompt that flume sent the agent of the stage at
    /// `index`: its start's, each answer that it was handed or that is being
    /// handed, and each that `notes` hold.
    fn sent_keys(&self, held: &HeldState, index: usize, notes: &Notes) -> Vec<String> {
        let stage = &held.stages[index];
        let mut keys = notes.sent.clone();
        let Some(start) = &stage.start else {
            return keys;
        };
        let Some(agent) = self.agent(&start.program) else {
            return keys;
        };
        keys.extend(agent.prompt_key(&start.prompt.text));
        for end in &held.ends {
            let EndOf::Stage {
                stage: name,
                start: n,
                end: ended,
                ..
            } = &end.of
            else {
                continue;
            };
            if *name != stage.name || *n != start.n {
                continue;
            }
            let question = ended.words.as_deref().unwrap_or_default();
            let answer = end.answer.as_ref().filter(|answer| answer.typed.is_none());
            let answer = answer.map(|answer| (answer.act, answer.words.as_str()));
            let taking = end.claim.as_ref().and_then(|take| {
                let act = take.act.unwrap_or(Act::Retry);
                Some((act, take.words.as_deref()?))
            });
            for (act, words) in answer.into_iter().chain(taking) {
                let words = given_words(held, &end.of.end_key(), act, words);
                let line = asked(question, &words);
                keys.extend(agent.prompt_key(&line));
                let sent = self.as_sent(&held.place.id, &end.of.end_key(), line);
                keys.extend(agent.prompt_key(&sent));
            }
        }
        keys
    }

    /// The agent of the live current start `identity`, given only with its
    /// start's secret, took the prompt whose key is `key`: where its
    /// question is open and flume sent no such prompt, a person typed it.
    /// The time that it is kept open starts anew, what stands now is noted
    /// with the prompt, and it answers what its agent is told with it; none
    /// for any other prompt
    /// (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
    pub fn prompt_typed(&self, identity: &str, secret: &str, key: &str) -> Option<String> {
        let (held, index) = self.current_start(identity)?;
        let start = held.stages[index].start.as_ref()?;
        if start.secret.0 != secret {
            return None;
        }
        let end = open_question(&held, index)?;
        // One whose terminal hands it no answer is kept open for none.
        let kept = Kept::at(&held, Some(index));
        if kept.is_none() && !held.stages[index].state.running() {
            return None;
        }
        let id = &held.place.id;
        let question = end.of.end_key().to_string();
        let mut notes = self.notes_of(id, &start.identity).of(&question);
        if self
            .sent_keys(&held, index, &notes)
            .iter()
            .any(|sent| sent == key)
        {
            // The prompt that woke it is no start's any more once it sleeps
            // and wakes again.
            if !notes.sent.iter().any(|sent| sent == key) {
                notes.sent.push(key.to_string());
                self.keep_notes(id, &start.identity, &notes);
            }
            return None;
        }
        // The same words typed twice are one key, and the first counts.
        if !notes.typed.iter().any(|typed| typed.key == key) {
            notes.typed.push(TypedNote {
                key: key.to_string(),
                ask: self.ask_now(&held, index),
            });
            self.keep_notes(id, &start.identity, &notes);
        }
        if let Some(kept) = kept {
            let typed = PromptTyped {
                kept,
                keep_open: keep_open(start),
            };
            if let Err(why) = self.ask_or_why(id, typed) {
                self.log(&format!(
                    "the time that {identity} is kept open did not start anew: {why}"
                ));
            }
        }
        let set = matches!(&end.of, EndOf::Stage { end, .. } if end.set.is_some());
        Some(three_ways(&question, short(key), set))
    }

    /// The agent of the live current start `identity`, given its start's
    /// `secret`, records what a person typed to it as the answer to its open
    /// question `question`, taken from the prompts that `prompts` name by
    /// their keys. `answers`, the JSON of a pick, a number or words for each
    /// part, is given where the question was asked with a form, and never
    /// where it was asked in words, whose answer is the prompts' own.
    /// Refused, with why, where the question is not open, an answer does not
    /// fit its form, or a prompt is not a person's, not in the session, or
    /// from before the question; the question then stays open
    /// (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
    pub fn answered(
        &self,
        identity: &str,
        secret: &str,
        question: &str,
        prompts: &[String],
        answers: Option<&str>,
    ) -> Answer {
        self.settle_attended();
        let nobody = || {
            Answer::refused(format!(
                "no live agent of a place's current stage is {identity}"
            ))
        };
        let Some((held, _)) = self.current_start(identity) else {
            return nobody();
        };
        self.settle_takes(&held.place.id);
        let Some((held, index)) = self.current_start(identity) else {
            return nobody();
        };
        let start = held.stages[index].start.as_ref().expect("a live start");
        if start.secret.0 != secret {
            return Answer::refused(format!("the secret is not {identity}'s start's"));
        }
        match self.typed_answer(&held, index, start, question, prompts, answers) {
            Ok(typed) => {
                let id = &held.place.id;
                match self.ask_or_why(id, typed) {
                    Ok(Some(Ok(()))) => {
                        self.settle_place(id);
                        self.acted(Act::Message, id)
                    }
                    Ok(Some(Err(why))) => Answer::refused(why),
                    Ok(None) => Answer::refused(self.no_place(id)),
                    Err(why) => Answer::refused(format!(
                        "the answer to the question {question} was not recorded: {why}"
                    )),
                }
            }
            Err(why) => Answer::refused(why),
        }
    }

    /// The write that records the answer, or why nothing is recorded.
    fn typed_answer(
        &self,
        held: &HeldState,
        index: usize,
        start: &StartHeld,
        question: &str,
        prompts: &[String],
        answers: Option<&str>,
    ) -> Result<AnswerFound, String> {
        let asked = held
            .ends
            .iter()
            .find(|end| end.of.end_key().to_string() == question);
        let Some(end) = asked else {
            return Err(match open_question(held, index) {
                Some(open) => format!(
                    "you asked no question {question}: you wait on the answer to {}",
                    open.of.end_key()
                ),
                None => format!("you asked no question {question}, and you wait on none"),
            });
        };
        let key = end.of.end_key();
        still_open(held, index, &key, self.host.now())?;
        let Some(kept) = Kept::at(held, Some(index)) else {
            return Err(format!(
                "the question {key} takes no answer from this session now: it is still being woken, or it was not kept open for one. Nothing was recorded; record the answer again in a moment"
            ));
        };
        let notes = self.notes_of(&held.place.id, &start.identity);
        let took = self.named_prompts(held, index, start, end.read_at, prompts, &notes)?;
        let said: Vec<String> = took
            .iter()
            .map(|prompt| prompt.words.trim().to_string())
            .collect();
        let set = match &end.of {
            EndOf::Stage { end, .. } => end.set.as_ref(),
            _ => None,
        };
        let (words, answers) = match (set, answers) {
            (None, None) => (said.join("\n\n"), None),
            (None, Some(_)) => {
                return Err(format!(
                    "the question {key} was asked in words, so its answer is what the person typed: leave out --answers, and flume reads the prompts"
                ))
            }
            (Some(_), None) => {
                return Err(format!(
                    "the question {key} was asked with a form: give --answers with a pick, a number or words for each part, as `flume answered --help` says"
                ))
            }
            (Some(set), Some(given)) => {
                let answers: Answers = serde_json::from_str(given)
                    .map_err(|why| format!("the answers are not in their form: {why}"))?;
                set.takes(&answers)?;
                let typed: Vec<String> = said.iter().map(|said| collapsed(said)).collect();
                for (part, words) in answers.words() {
                    let words = collapsed(words);
                    if !typed.iter().any(|typed| typed.contains(&words)) {
                        return Err(format!(
                            "the words given for `{part}` are not in the prompts named: give the person's own words as they typed them, or name the prompt that holds them"
                        ));
                    }
                }
                (set.answer_text(&answers), Some(answers))
            }
        };
        let what = format!("the answer to the question {key}");
        for words in said.iter().chain([&words]) {
            if let Some(Answer::Refused { refusal }) = self.refused_secret(&what, [words.as_str()])
            {
                return Err(refusal.reason);
            }
        }
        let first = &took[0];
        let noted = notes
            .typed
            .iter()
            .find(|typed| notes.question == question && typed.key == first.key);
        // A prompt that no hook told flume of counts from when it is
        // recorded.
        let ask = match noted {
            Some(typed) => typed.ask.clone(),
            None => self.ask_now(held, index),
        };
        let machine = self.host.machine();
        let known = self.known_words(held);
        let now = self.host.now();
        let answer = AnswerHeld {
            words,
            answers: answers.map(|answers| {
                answers.with_words(|words| limits::Words::or_nothing(words, &known).as_str().into())
            }),
            act: Act::Message,
            at: now,
            session: Some(Handed {
                sent_at: took
                    .iter()
                    .filter_map(|prompt| prompt.at)
                    .max()
                    .unwrap_or(now),
                received_at: now,
            }),
            by: None,
            key: Some(key.clone()),
            typed: Some(TypedHeld {
                host: (!machine.is_empty()).then(|| limits::Name::told(&machine).to_string()),
                prompts: took
                    .iter()
                    .zip(said)
                    .map(|(prompt, words)| TypedPrompt {
                        words,
                        at: prompt.at.unwrap_or(now),
                    })
                    .collect(),
            }),
        };
        Ok(AnswerFound {
            kept,
            key,
            answer,
            ask,
            amendments: vec![],
        })
    }

    /// The prompts of the session of `start` that `named` name, whole, in the
    /// order in which they were typed, one at least; or why one of them is no
    /// person's words that came after the question, asked at `asked_at`, or
    /// that they are more than one answer holds.
    fn named_prompts(
        &self,
        held: &HeldState,
        index: usize,
        start: &StartHeld,
        asked_at: Seconds,
        named: &[String],
        notes: &Notes,
    ) -> Result<Vec<PromptHeld>, String> {
        if named.is_empty() {
            return Err(
                "name each prompt that the answer is taken from, by the key that came with it"
                    .into(),
            );
        }
        let folder = self.store.folder(&held.place.id);
        let every = self
            .agent(&start.program)
            .and_then(|agent| agent.prompts(&folder, &start.identity))
            .ok_or("flume cannot read the prompts of this session, so nothing was recorded")?;
        let sent = self.sent_keys(held, index, notes);
        let mut took: Vec<PromptHeld> = vec![];
        for name in named {
            let ours: Vec<&PromptHeld> = every
                .iter()
                .filter(|prompt| name.len() >= LEAST && prompt.key.starts_with(name.as_str()))
                .collect();
            let Some(one) = ours.first() else {
                return Err(format!(
                    "this session holds no prompt {name}, whole, so nothing was recorded: name a prompt by the key that came with it"
                ));
            };
            if sent.contains(&one.key) {
                return Err(format!(
                    "flume sent the prompt {name} itself, so it is no person's answer, and nothing was recorded"
                ));
            }
            let typed: Vec<&PromptHeld> = ours
                .into_iter()
                .filter(|prompt| prompt.by == PromptBy::Keyboard)
                .collect();
            if typed.is_empty() {
                return Err(format!(
                    "the prompt {name} came from another agent or a task, so it is no person's answer, and nothing was recorded"
                ));
            }
            let since = |prompt: &&PromptHeld| prompt.at.is_some_and(|at| at >= asked_at);
            let Some(prompt) = typed.into_iter().find(since) else {
                return Err(format!(
                    "the prompt {name} came before the question, so it is no answer to it, and nothing was recorded"
                ));
            };
            if !took.iter().any(|took| took.key == prompt.key) {
                took.push(prompt.clone());
            }
        }
        took.sort_by_key(|prompt| prompt.at);
        limits::List::whole("--prompt", took).map(limits::List::into_vec)
    }

    /// What the stop check says to an agent that committed, or proposed a
    /// version, while its question is open, once for each question: record
    /// the answer, or ask again; or, while an answer to it is being taken,
    /// which its agent can have read before flume records it, to ask nothing;
    /// none otherwise
    /// (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
    pub(crate) fn open_words(&self, held: &HeldState, index: usize) -> Option<String> {
        let start = held.stages[index].start.as_ref()?;
        Kept::at(held, Some(index))?;
        let open = open_question(held, index)?;
        let question = open.of.end_key().to_string();
        let id = &held.place.id;
        let taken = being_taken(open, id, self.host.now()).is_some();
        let mut notes = self.notes_of(id, &start.identity);
        if notes.question != question || notes.sent_back {
            return None;
        }
        let asked = notes.asked.clone()?;
        let made = self.made_while_open(held, index, &asked)?;
        if taken {
            let told = std::mem::replace(&mut notes.told_taken, true);
            self.keep_notes(id, &start.identity, &notes);
            return (!told).then(|| format!(
                "An answer to your question {question} is being taken, so record none and do not ask again. Where you have read it here, finish what it asks of you. Where you have not, stop: it comes to you here."
            ));
        }
        let agent = self.agent(&start.program)?;
        notes.sent_back = true;
        self.keep_notes(id, &start.identity, &notes);
        let typed: Vec<&str> = notes.typed.iter().map(|typed| short(&typed.key)).collect();
        let typed = match typed.is_empty() {
            true => "Nobody typed anything here since you asked.".to_string(),
            false => format!(
                "The prompts that a person typed since you asked: {}.",
                typed.join(", ")
            ),
        };
        Some(format!(
            "You {made} while your question {question} is open, and no answer to it is recorded. {typed} Where they answered it, record the answer: `flume answered {question} --prompt <key>`, as `flume answered --help` says. Where they did not, ask again: the same words keep this question open, and another question takes its place: {}",
            agent.stop_short(&start.identity)
        ))
    }

    /// What the agent of the stage at `index` made since its question, asked
    /// as `asked` has it, in the stop check's words; none where it made
    /// nothing.
    fn made_while_open(&self, held: &HeldState, index: usize, asked: &Ask) -> Option<&'static str> {
        let place = &held.place;
        let head = self.history.head(&place.repository, &place.branch);
        let moved = head.is_some_and(|head| !head.0.is_empty() && head != asked.head);
        if moved && !asked.head.0.is_empty() {
            return Some("committed");
        }
        if !held.declared(index).proposes() {
            return None;
        }
        // A version counts as made since the question where the stage would
        // deliver by it, had the question been its last ask.
        let mut since = held.clone();
        since.stages[index].start.as_mut()?.asked = Some(asked.clone());
        let bound = self.bound(place).ok()?;
        self.facts(&since, &bound, Some(index))
            .deliverable
            .then_some("proposed a version")
    }
}
