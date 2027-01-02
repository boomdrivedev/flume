//! What one start of a stage was given, read again as it was sent: the
//! standing prompt and the first prompt of each of its sessions, and each
//! message that its agent got later.
//!
//! Nothing is kept for it alone. The files that the start's own events name
//! hold both prompts whole, in the place's own folder, where the computer's
//! user alone reads them, and they go with that folder
//! (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
//! No source is asked again, so a text stands as the agent got it, whatever
//! its source says now. What is shown hides each secret, and the files keep
//! the whole (no-tool-repeats-a-secret-or-a-private-name).

use crate::joined::EventsTold;
use crate::machine::files::{ResumeFile, StartFile};
use crate::machine::state::{at, text, Reads};
use crate::machine::words::{hiding, Known};
use crate::message::{is_message_key, sent};
use crate::{Answer, Engine};
use flume_events::{v10, Event};
use flume_seams::*;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// What a reader is told where a secret is hidden.
pub const SECRETS_HIDDEN: &str = "Secrets are hidden here. The agent got the whole text.";

/// What the start `start` of the stage `stage` was given.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartGiven {
    pub place: PlaceId,
    pub stage: String,
    pub start: u32,
    /// Whether `<secret>` stands for a secret in any text here, which the
    /// agent got whole.
    pub secrets_hidden: bool,
    /// The start's first session, then each resume of it.
    pub sessions: Vec<SessionGiven>,
    /// Each message that its agent got after its prompt, in the order of
    /// their times.
    pub messages: Vec<MessageGiven>,
}

/// What one session of a start was given as it began.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionGiven {
    /// 0 for the start's first session, and the resume's number for another.
    pub resume: u32,
    pub started_at: Seconds,
    /// The standing prompt that the agent's program took apart from the
    /// prompt. None where there was none, and where `text` begins with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub standing: Option<String>,
    /// Whether an older Flume made the start and kept nothing of its standing
    /// prompt, so that nobody can say what it was.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub standing_not_kept: bool,
    /// The first prompt.
    pub text: String,
    /// When the prompt was first sent, none where it never was.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sent_at: Option<Seconds>,
}

/// What a message to an agent is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MessageKind {
    /// A message at the address of the place's agent.
    Message,
    /// An amendment of the unit.
    Amendment,
    /// The answer to its question, handed to its open session.
    Answer,
    /// What a person typed in its terminal and the agent took as the answer
    /// to its question.
    Typed,
}

/// A message that an agent got after its prompt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MessageGiven {
    pub kind: MessageKind,
    /// When it was sent.
    pub at: Seconds,
    /// Who sent it, none where nobody is named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    pub words: String,
    /// When the agent read its words. None where it was told that the message
    /// waits and has not read it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_at: Option<Seconds>,
}

/// Hides the secrets of each text that is shown, and remembers whether it
/// hid one.
struct Hiding {
    known: Known,
    hidden: bool,
}

impl Hiding {
    /// `words` as they are shown, `signed` where a member signed them.
    fn shown(&mut self, words: &str, signed: bool) -> String {
        let shown = hiding(words, &self.known, signed);
        self.hidden |= shown.hidden;
        shown.words
    }
}

/// The run of a start: its event, each resume of it, and what was sent.
struct RunTold<'a> {
    started: &'a v10::StageStarted,
    resumes: Vec<&'a v10::SessionResumed>,
    sent: Vec<&'a v10::PromptSent>,
    answers: Vec<&'a v10::AnswerReceived>,
    /// When the place's next run started, none where none did.
    until: Option<Seconds>,
}

impl RunTold<'_> {
    /// The start `n` of `stage` among `events`.
    fn of<'a>(events: &'a [Event], stage: &str, n: u32) -> Option<RunTold<'a>> {
        let (from, started) = events.iter().enumerate().rev().find_map(|(from, event)| {
            let Event::V10StageStarted(of) = event else {
                return None;
            };
            (*of.stage == *stage && *of.run_number == i64::from(n)).then_some((from, of))
        })?;
        let mut run = RunTold {
            started,
            resumes: vec![],
            sent: vec![],
            answers: vec![],
            until: None,
        };
        let id = started.run_id.as_str();
        for event in &events[from + 1..] {
            match event {
                Event::V10StageStarted(of) => {
                    run.until.get_or_insert(at(&of.at));
                }
                Event::SessionResumed(of) if *of.run_id == *id => run.resumes.push(of),
                Event::PromptSent(of) if *of.run_id == *id => run.sent.push(of),
                Event::AnswerReceived(of) if *of.run_id == *id => run.answers.push(of),
                _ => {}
            }
        }
        Some(run)
    }

    /// Whether `time` is of the run, and not before it or of a later one.
    fn holds(&self, time: Seconds) -> bool {
        time >= at(&self.started.at) && self.until.is_none_or(|until| time < until)
    }
}

/// The JSON of the material `file` as `T`.
fn json<T: DeserializeOwned>(files: &dyn Reads, file: &str) -> Option<T> {
    serde_json::from_str(&files.file(file)?).ok()
}

impl Engine {
    /// What the start `n` of `stage` in `place` was given, as it was sent.
    /// It asks no source and writes nothing.
    pub fn start_given(&self, place: &PlaceId, stage: &str, n: u32) -> Answer {
        match self.given_to(place, stage, n) {
            Ok(given) => Answer::Given(given),
            Err(why) => Answer::refused(why),
        }
    }

    fn given_to(&self, place: &PlaceId, stage: &str, n: u32) -> Result<StartGiven, String> {
        let held = match self.store.read(place) {
            Some(read) => read.state,
            None => return Err(self.no_place(place)),
        };
        if matches!(held.phase, Phase::Tidied { .. }) {
            return Err(format!(
                "the place {place} was tidied, and what its agents were given went with it"
            ));
        }
        let Some(at_stage) = held.stages.iter().find(|held| held.name == stage) else {
            return Err(format!("the place {place} has no stage {stage}"));
        };
        let told = self.store.events_told(place)?;
        let told = told.ok_or_else(|| self.no_place(place))?;
        let Some(run) = RunTold::of(&told.events, stage, n) else {
            return Err(match at_stage.starts {
                0 => format!("the stage {stage} of {place} has not started"),
                last if (1..=last).contains(&n) => format!(
                    "flume holds nothing of what the start {n} of the stage {stage} of {place} was given: an older Flume made it"
                ),
                last => format!(
                    "the stage {stage} of {place} has no start {n}: its last is {last}"
                ),
            });
        };
        if *run.started.runs_command {
            return Err(format!(
                "the start {n} of the stage {stage} ran a command, and no agent was given a prompt"
            ));
        }
        let mut hides = Hiding {
            known: self.known_words(&held),
            hidden: false,
        };
        let sessions = self.sessions_given(&told, &run, &mut hides)?;
        let messages = self.messages_given(&held, &told, &run, &mut hides)?;
        Ok(StartGiven {
            place: place.clone(),
            stage: stage.to_string(),
            start: n,
            secrets_hidden: hides.hidden,
            sessions,
            messages,
        })
    }

    /// The start's first session and each resume of it. Both prompts hold
    /// texts that no member signed, so what only looks like a secret is
    /// hidden in them too.
    fn sessions_given(
        &self,
        told: &EventsTold,
        run: &RunTold,
        hides: &mut Hiding,
    ) -> Result<Vec<SessionGiven>, String> {
        let files: &dyn Reads = &told.materials;
        let mut made: Vec<(u32, Seconds, Option<StartFile>)> =
            vec![(0, at(&run.started.at), json(files, &run.started.start_file))];
        made.extend(run.resumes.iter().map(|of| {
            let file = json(files, &of.start_file).map(|file: ResumeFile| file.start);
            let resume = u32::try_from(*of.resume_number).unwrap_or(u32::MAX);
            (resume, at(&of.at), file)
        }));
        let mut sessions = vec![];
        for (resume, started_at, file) in made {
            let file = file.ok_or("what the start was given does not read")?;
            let sent = run
                .sent
                .iter()
                .find(|of| *of.resume_number == i64::from(resume));
            let text = sent
                .and_then(|of| files.file(&of.prompt_file))
                .unwrap_or(file.prompt);
            // A program with no way to take a standing prompt has it at the
            // head of its first prompt.
            let takes = self
                .agent(&file.program)
                .is_none_or(|agent| agent.parts().builds(Part::Instructions));
            let standing = file.standing.as_ref().and_then(|of| of.text.as_deref());
            sessions.push(SessionGiven {
                resume,
                started_at,
                standing: standing
                    .filter(|_| takes)
                    .map(|standing| hides.shown(standing, false)),
                standing_not_kept: file.standing.is_none(),
                text: hides.shown(&text, false),
                sent_at: sent.map(|of| at(&of.at)),
            });
        }
        told.materials.whole()?;
        Ok(sessions)
    }

    /// Each message that the run's agent got after its prompt: those at the
    /// address of the place's agent that it was told of, and each answer
    /// handed to its session. What a prompt carried stands in the prompt, and
    /// is none of them.
    fn messages_given(
        &self,
        held: &HeldState,
        told: &EventsTold,
        run: &RunTold,
        hides: &mut Hiding,
    ) -> Result<Vec<MessageGiven>, String> {
        let mut messages = vec![];
        let address = Self::address_of(held);
        let owing = self.owing();
        let at_address = owing
            .in_order()
            .filter(|delivery| is_message_key(&delivery.key));
        for delivery in at_address {
            let handed: Vec<&Delivery> = delivery
                .handovers
                .iter()
                .filter(|of| Some(&of.recipient) == address.as_ref() && run.holds(of.at))
                .collect();
            let in_prompt = handed.iter().any(|of| of.by == DeliveredBy::SessionStart);
            if handed.is_empty() || in_prompt {
                continue;
            }
            let (from, words) = sent(&delivery.message);
            let amends = crate::amendments::of_message(&delivery.key).is_some();
            messages.push(MessageGiven {
                kind: match amends {
                    true => MessageKind::Amendment,
                    false => MessageKind::Message,
                },
                at: delivery.recorded_at,
                from,
                words: hides.shown(&words, of_a_member(&delivery.key)),
                read_at: handed
                    .iter()
                    .find(|of| of.by != DeliveredBy::Notice)
                    .map(|of| of.at),
            });
        }
        // The moves of members that the store holds, read only for an answer.
        let moves = match run.answers.is_empty() {
            true => vec![],
            false => {
                let facts = self.drives.store(&told.drive).place(&told.id)?;
                facts.map(|facts| facts.moves).unwrap_or_default()
            }
        };
        for answer in &run.answers {
            let received = at(&answer.at);
            if let Some(typed) = &answer.typed {
                messages.extend(typed.prompts.iter().map(|prompt| {
                    let words = text(&told.materials, &prompt.text);
                    MessageGiven {
                        kind: MessageKind::Typed,
                        at: at(&prompt.typed_at),
                        from: None,
                        words: hides.shown(&words, false),
                        read_at: Some(at(&prompt.typed_at)),
                    }
                }));
                continue;
            }
            // One with no time of its sending went in a prompt.
            let Some(sent_at) = answer.sent_at.0.as_deref().map(at) else {
                continue;
            };
            let signed = moves.iter().any(|made| {
                made.question == *answer.question_id
                    && made.r#move == "answer"
                    && answer.answered_by.0.as_deref() == Some(made.by.as_str())
            });
            let words = text(&told.materials, &answer.answer_text);
            messages.push(MessageGiven {
                kind: MessageKind::Answer,
                at: sent_at,
                from: answer.answered_by.0.clone(),
                words: hides.shown(&words, signed),
                read_at: Some(received),
            });
        }
        told.materials.whole()?;
        messages.sort_by_key(|message| message.at);
        Ok(messages)
    }
}

/// Whether the message under `key` holds words that a member signed, whose
/// signature flume host checked before it recorded them: one that they sent
/// to an elaboration, or the new words that came with their move.
fn of_a_member(key: &str) -> bool {
    let token = key.rsplit('/').next().unwrap_or_default();
    token.starts_with("member-") || token.starts_with("said-")
}
