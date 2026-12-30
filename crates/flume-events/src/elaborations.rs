//! What flume's store gives of an elaboration beside its places: each
//! request to close one, the fold of `v10.ElaborationCloseRequested`, and
//! each message that a member sends to its agent, the fold of
//! `v10.MemberMessageSent` and `v10.MemberMessageAnswered`
//! (rollway-keeps-each-elaborations-life-and-the-place-that-runs-it,
//! every-act-of-flume-is-safe-to-repeat).

use crate::places::word;
use crate::{v10, Event};
use serde::{Deserialize, Serialize};

/// The two facts of a close: whether the stages of the place's kind that
/// come after the talk run, and the newest entry of the claim store's log
/// when the elaboration closed, or 0. A note opens the elaboration again
/// only where the entry that sent it is a higher number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloseFacts {
    pub runs_later_stages: bool,
    pub boom_entry: i64,
}

impl From<&v10::FinishRequestedClose> for CloseFacts {
    fn from(of: &v10::FinishRequestedClose) -> CloseFacts {
        CloseFacts {
            runs_later_stages: *of.runs_later_stages,
            boom_entry: of.boom_entry,
        }
    }
}

/// A request to close an elaboration, by a launch of it. The first request
/// of a launch counts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloseRequestFacts {
    pub launch: String,
    pub close: CloseFacts,
    /// The member who closed it, by their id. None where its intents or its
    /// kind did.
    pub by: Option<String>,
    pub at: String,
}

/// The first request to close of each launch that `events` name, in the
/// store's order.
pub fn close_requests_of<'a>(
    events: impl IntoIterator<Item = &'a Event>,
) -> Vec<CloseRequestFacts> {
    let mut requests: Vec<CloseRequestFacts> = vec![];
    for event in events {
        let Event::ElaborationCloseRequested(asked) = event else {
            continue;
        };
        if requests.iter().any(|held| held.launch == asked.launch_id.0) {
            continue;
        }
        requests.push(CloseRequestFacts {
            launch: asked.launch_id.0.clone(),
            close: CloseFacts {
                runs_later_stages: *asked.runs_later_stages,
                boom_entry: asked.boom_entry,
            },
            by: asked.requested_by.clone(),
            at: asked.at.0.clone(),
        });
    }
    requests
}

/// New words that a member hands on to an agent, by the signal that holds
/// them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SaidFacts {
    pub signal: String,
    pub words: String,
}

impl From<&v10::SaidItem> for SaidFacts {
    fn from(of: &v10::SaidItem) -> SaidFacts {
        SaidFacts {
            signal: of.signal.clone(),
            words: of.words.clone(),
        }
    }
}

/// The one signature of a member's message, over the statement that they
/// signed: DSSE's envelope as the event holds it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedFacts {
    pub payload_type: String,
    /// The statement's bytes, in standard base64.
    pub payload: String,
    /// The signing key's fingerprint.
    pub key: String,
    /// The signature, in standard base64.
    pub signature: String,
}

/// flume's answer to a member's message: whether it keeps the message for
/// the agent, why not, the host, and when.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemberMessageAnswerFacts {
    pub done: bool,
    pub words: Option<String>,
    pub host: Option<String>,
    pub at: String,
}

impl MemberMessageAnswerFacts {
    /// `v10.MemberMessageAnswered` of the message `id`.
    pub fn event(&self, id: &str) -> Event {
        v10::MemberMessageAnswered {
            message_id: v10::MessageId(id.to_string()),
            done: self.done,
            words: self.words.clone(),
            host: self.host.clone(),
            at: v10::Time(self.at.clone()),
        }
        .into()
    }
}

/// A member's message to the agent of an open elaboration, with flume's
/// first answer to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemberMessageFacts {
    pub id: String,
    /// The launch that runs the elaboration.
    pub launch: String,
    pub said: Vec<SaidFacts>,
    /// What the member adds, or empty.
    pub words: String,
    pub by: String,
    /// None where the event holds no signature, which its form refuses.
    pub signed: Option<SignedFacts>,
    pub at: String,
    pub answer: Option<MemberMessageAnswerFacts>,
}

/// Each message of a member that `events` hold, in the store's order: the
/// first of its id, with the first answer to it.
pub fn member_messages_of<'a>(
    events: impl IntoIterator<Item = &'a Event>,
) -> Vec<MemberMessageFacts> {
    let mut messages: Vec<MemberMessageFacts> = vec![];
    for event in events {
        match event {
            Event::MemberMessageSent(sent)
                if !messages.iter().any(|held| held.id == sent.message_id.0) =>
            {
                let envelope = &sent.envelope;
                let signed = envelope.signatures.first().map(|by| SignedFacts {
                    payload_type: word(&envelope.payload_type),
                    payload: envelope.payload.clone(),
                    key: by.keyid.clone(),
                    signature: by.sig.clone(),
                });
                messages.push(MemberMessageFacts {
                    id: sent.message_id.0.clone(),
                    launch: sent.launch_id.0.clone(),
                    said: sent.said.iter().map(SaidFacts::from).collect(),
                    words: sent.words.clone(),
                    by: sent.by.clone(),
                    signed,
                    at: sent.at.0.clone(),
                    answer: None,
                });
            }
            Event::MemberMessageAnswered(answered) => {
                let of = messages
                    .iter_mut()
                    .find(|held| held.id == answered.message_id.0);
                let Some(of) = of else { continue };
                of.answer.get_or_insert_with(|| MemberMessageAnswerFacts {
                    done: answered.done,
                    words: answered.words.clone(),
                    host: answered.host.clone(),
                    at: answered.at.0.clone(),
                });
            }
            _ => {}
        }
    }
    messages
}
