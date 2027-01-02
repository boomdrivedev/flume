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
use crate::parted::{ANSWER, MESSAGE};
use crate::{Answer, Engine};
use flume_events::{v10, Event, MoveFacts};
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
    /// The parts of both, in their order, each with its source, that
    /// source's version where it has one, and its place in the text as it is
    /// shown here. None where an older Flume made the start and kept none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts: Vec<PartHeld>,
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
    /// The answers and the messages of the place that a member signed.
    signed: Vec<String>,
    hidden: bool,
}

impl Hiding {
    /// `words` as they are shown, `signed` where a member signed them.
    fn shown(&mut self, words: &str, signed: bool) -> String {
        let whole = [(0, words.len())];
        let signed = if signed { &whole[..] } else { &[] };
        let shown = hiding(words, &self.known, signed);
        self.hidden |= shown.hidden;
        shown.words
    }

    /// The prompt `words` as it is shown, and its `parts` at their places
    /// there. What only looks like a secret stands in an answer and in a
    /// message that a member signed, and nowhere else.
    fn shown_parts(&mut self, words: &str, parts: &[PartHeld]) -> (String, Vec<PartHeld>) {
        let read = |part: &PartHeld| words.get(part.at.0..part.at.1);
        let signed: Vec<(usize, usize)> = parts
            .iter()
            .filter(|part| [ANSWER, MESSAGE].contains(&part.source.as_str()))
            .filter(|part| read(part).is_some_and(|text| self.signed.iter().any(|of| of == text)))
            .map(|part| part.at)
            .collect();
        let shown = hiding(words, &self.known, &signed);
        self.hidden |= shown.hidden;
        let parts = parts
            .iter()
            .filter(|part| read(part).is_some())
            .filter_map(|part| {
                let at = shown.place(part.at)?;
                Some(PartHeld { at, ..part.clone() })
            })
            .collect();
        (shown.words, parts)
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
        // The moves of members that the store holds.
        let facts = self.drives.store(&told.drive).place(&told.id)?;
        let moves = facts.map(|facts| facts.moves).unwrap_or_default();
        let mut hides = Hiding {
            known: self.known_words(&held),
            signed: self.signed_words(&held, &moves),
            hidden: false,
        };
        let sessions = self.sessions_given(&told, &run, &mut hides)?;
        let messages = self.messages_given(&held, &told, &run, &moves, &mut hides)?;
        Ok(StartGiven {
            place: place.clone(),
            stage: stage.to_string(),
            start: n,
            secrets_hidden: hides.hidden,
            sessions,
            messages,
        })
    }

    /// The words of each answer and each message of the place `held` that a
    /// member signed.
    fn signed_words(&self, held: &HeldState, moves: &[MoveFacts]) -> Vec<String> {
        let address = Self::address_of(held);
        let owing = self.owing();
        let messages = owing
            .in_order()
            .filter(|delivery| is_message_key(&delivery.key) && of_a_member(&delivery.key))
            .filter(|delivery| {
                let address = address.as_ref();
                address.is_some_and(|address| delivery.readers.contains(address))
            })
            .map(|delivery| sent(&delivery.message).1);
        let answers = moves.iter().filter_map(|made| made.words.clone());
        messages.chain(answers).collect()
    }

    /// The start's first session and each resume of it. What only looks like a
    /// secret is hidden in each prompt but in the parts that a member signed,
    /// so a prompt with no parts counts as signed by nobody.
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
                .unwrap_or_else(|| file.prompt.clone());
            let of = |kind: PromptKind| -> Vec<PartHeld> {
                let parts = file.parts.iter().filter(|part| part.of == kind);
                parts.cloned().collect()
            };
            // A part is a place in the prompt that the start was made with.
            let parts = match text == file.prompt {
                true => of(PromptKind::Prompt),
                false => vec![],
            };
            // A program with no way to take a standing prompt has it at the
            // head of its first prompt.
            let takes = self
                .agent(&file.program)
                .is_none_or(|agent| agent.parts().builds(Part::Instructions));
            let standing = file.standing.as_ref().and_then(|of| of.text.as_deref());
            let standing = standing
                .filter(|_| takes)
                .map(|standing| hides.shown_parts(standing, &of(PromptKind::Standing)));
            let (standing, mut all) = standing.unzip();
            let (text, parts) = hides.shown_parts(&text, &parts);
            all.get_or_insert_with(Vec::new).extend(parts);
            sessions.push(SessionGiven {
                resume,
                started_at,
                standing,
                standing_not_kept: file.standing.is_none(),
                text,
                parts: all.unwrap_or_default(),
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
        moves: &[MoveFacts],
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
            // The delivery of an amendment only points to it, and the inbox
            // gave the agent the amendment whole.
            let (from, words) = sent(&delivery.message);
            let words = match &address {
                Some(address) => self.whole_words(address, &delivery.key, words),
                None => words,
            };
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

#[cfg(test)]
mod tests {
    use super::*;

    /// command-line's "The parts of a prompt and an older flume": what a
    /// flume that knows nothing of parts reads of a start's file.
    #[derive(Debug, Default, PartialEq, Deserialize)]
    #[serde(default)]
    struct OlderStartFile {
        program: String,
        standing: Option<StandingHeld>,
        prompt: String,
        amendments: Vec<String>,
    }

    #[test]
    fn an_older_flume_reads_a_starts_file_with_parts_as_before() {
        let without = StartFile {
            program: "agent".into(),
            standing: Some(StandingHeld {
                text: Some("Every rule.".into()),
            }),
            prompt: "Mend it.".into(),
            ..StartFile::default()
        };
        let with = StartFile {
            parts: vec![PartHeld {
                of: PromptKind::Prompt,
                source: "kind".into(),
                version: Some("3".into()),
                at: (0, 8),
            }],
            ..without.clone()
        };
        let (older, newer) = (json_of(&without), json_of(&with));
        assert!(older.get("parts").is_none(), "{older}");
        assert!(newer.get("parts").is_some(), "{newer}");
        let read = |file: &serde_json::Value| {
            serde_json::from_value::<OlderStartFile>(file.clone()).expect("the older form reads it")
        };
        assert_eq!(read(&newer), read(&older));
        assert_eq!(read(&newer).prompt, "Mend it.");
        let back: StartFile = serde_json::from_value(older).expect("a file with no parts");
        assert_eq!(back, without);
        let back: StartFile = serde_json::from_value(newer).expect("a file with parts");
        assert_eq!(back, with);
    }

    fn json_of(file: &StartFile) -> serde_json::Value {
        serde_json::to_value(file).expect("written")
    }

    #[test]
    fn what_looks_like_a_secret_stands_in_a_signed_part_alone() {
        let run = "3rd-Party-Logins2-And-TheRestOfThem99";
        let words = format!("Use {run}\n\n{run}");
        let first = "Use ".len() + run.len();
        let part = |source: &str, at| PartHeld {
            of: PromptKind::Prompt,
            source: source.into(),
            version: None,
            at,
        };
        let parts = [
            part("kind", (0, first)),
            part(ANSWER, (first + 2, words.len())),
        ];
        let shown = |signed: Vec<String>, parts: &[PartHeld]| {
            let mut hides = Hiding {
                known: Known::default(),
                signed,
                hidden: false,
            };
            let (text, parts) = hides.shown_parts(&words, parts);
            let read = parts
                .iter()
                .map(|part| text[part.at.0..part.at.1].to_string());
            let read: Vec<String> = read.collect();
            (text, read, hides.hidden)
        };
        let (text, read, hidden) = shown(vec![run.into()], &parts);
        assert!(hidden);
        assert_eq!(text, format!("Use <secret>\n\n{run}"));
        assert_eq!(read, ["Use <secret>", run]);
        for (signed, parts) in [(vec![], &parts[..]), (vec![run.to_string()], &parts[..0])] {
            let (text, ..) = shown(signed, parts);
            assert_eq!(text, "Use <secret>\n\n<secret>");
        }
    }
}
