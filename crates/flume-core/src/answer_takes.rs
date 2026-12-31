//! A take on a stop-short's answer
//! (a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open):
//! an answer claims its stop-short in one write before anything is typed
//! or started, naming the host and the command of flume's that took it,
//! by its process's id and start, and the answer's words, marks each
//! sending to the agent kept open on it before the words are sent, and
//! lets it go where the answer is not recorded. While a take holds, status
//! gives who took it, since when and when it lapses, and the place waits
//! on no move of its caller's and is never stalled
//! (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
//!
//! A command can end before it records the answer or lets the take go, as
//! one stopped under its caller's timeout does. The next settle of the
//! place, or the next answer, on the host the take was taken on settles a
//! take whose command no longer lives, reading the agent kept open: where
//! its words reached the agent, flume records them as the stop-short's
//! answer, given by the take's giver at the take's time, and the stage
//! goes on in that session; where nothing was sent, or the agent still
//! waits for input once a sending's receipt could be read, flume lets the
//! take go, and the next answer takes the stop-short. An answer is never
//! typed twice: an agent read neither way keeps its take until it lapses. A
//! take on another host, or on one whose machine gives no name, holds until
//! it lapses, and the settle that reads it lapsed lets it go.

use crate::acts::{given_words, waited_key};
use crate::machine::asks::requests::{TakeLetGo, TakeSettled, TakenAnswer};
use crate::open_sessions::{handed_words, Kept};
use crate::start::Starts;
use crate::{AnswerTake, Engine, RECEIVED_WITHIN};
use flume_seams::*;

/// The take on the answer to the stop-short the place waits on, with the
/// stop-short's key, while one stands in its held state; none otherwise
/// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
pub(crate) fn answer_take(held: &HeldState) -> Option<AnswerTake> {
    let key = waited_key(held)?;
    let take = held
        .ends
        .iter()
        .find(|end| end.of.end_key() == key)?
        .claim
        .clone()?;
    Some(AnswerTake {
        stop_short: key,
        take,
    })
}

/// A take in words, as a refusal and status give it: who gives it and
/// since when, the command and host that took it where it names them, and
/// when it lapses.
pub fn take_words(take: &AnswerClaim) -> String {
    let mut words = format!(
        "given by {} at {}",
        take.by.as_deref().unwrap_or(flume_seams::UNNAMED),
        take.at
    );
    match (&take.process, &take.host) {
        (Some(process), Some(host)) => {
            words.push_str(&format!(", taken by the command {process} on {host}"));
        }
        (Some(process), None) => words.push_str(&format!(", taken by the command {process}")),
        _ => {}
    }
    words.push_str(&format!(", and its take lapses at {}", take.until));
    words
}

/// Whether `held` is the take `took` wrote, its sendings marked on it or
/// not.
pub(crate) fn same_take(held: &AnswerClaim, took: &AnswerClaim) -> bool {
    AnswerClaim {
        sent: took.sent,
        ..held.clone()
    } == *took
}

/// Marks the take of the stop-short that the stage `identity` names
/// stopped with as sent at `now`, where `command` took it: the write that
/// precedes each sending of its words to the agent kept open.
pub(crate) fn mark_sent(held: &mut HeldState, identity: &Identity, command: &str, now: Seconds) {
    let Some(index) = held.index_of(identity) else {
        return;
    };
    let name = held.stages[index].name.clone();
    let Some(n) = held.stages[index].start.as_ref().map(|start| start.n) else {
        return;
    };
    for end in &mut held.ends {
        let ours = matches!(
            &end.of,
            EndOf::Stage { stage, start, state: StageState::EndedShort, .. }
                if *stage == name && *start == n
        );
        if let Some(take) = end
            .claim
            .as_mut()
            .filter(|take| ours && take.process.as_deref() == Some(command))
        {
            take.sent = Some(now);
        }
    }
}

/// What reading the agent kept open finds of a take's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reached {
    /// The words reached it, last sent at this time.
    Yes(Seconds),
    /// They did not, and never will from this take.
    No,
    /// Nothing reads it either way yet.
    Unread,
}

impl Engine {
    /// Settles each take on a stop-short's answer of the place that no
    /// longer holds, in one write each by compare-and-set: one taken on
    /// this host by a command that no longer lives, from the agent kept
    /// open, recorded as the stop-short's answer where its words reached
    /// the agent and let go where they did not; and one past the time it
    /// holds until, let go. An answer that no take holds any more, whose
    /// posted line turned up in the session since, is recorded
    /// ([`Engine::take_late`]). True when it wrote.
    pub(crate) fn settle_takes(&self, id: &PlaceId) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        let now = self.host.now();
        let machine = self.host.machine();
        let mut wrote = false;
        for end in &held.ends {
            let Some(take) = &end.claim else {
                continue;
            };
            let key = end.of.end_key();
            let here = !machine.is_empty() && take.host.as_deref() == Some(machine.as_str());
            let ended = here
                && take
                    .process
                    .as_deref()
                    .is_some_and(|process| !self.host.alive(process));
            if ended && self.settle_ended(id, &held, &key, take) {
                wrote = true;
            } else if now >= take.until {
                wrote |= self.let_take_go(id, &key, take);
            }
        }
        // One that was let go, now or before, may lie in the session's inbox
        // still.
        self.take_late(id) || wrote
    }

    /// Settles `take`, whose command ended, on the stop-short `key`: a take
    /// whose words a fresh agent or a resume carries is let go, since the
    /// write that records them starts it; one handed to the agent kept open
    /// is read there. A take never sent is let go, and a sent one is recorded where the agent's own record
    /// read the words received, or, where its profile builds no such
    /// record, the agent works or asks, and let go where the agent ended,
    /// or still waits once a sending's receipt could be read. The write
    /// that settles it clears the start's mark of a hand. True when it
    /// wrote; false, the take left, where nothing reads the agent yet.
    fn settle_ended(
        &self,
        id: &PlaceId,
        held: &HeldState,
        key: &EndKey,
        take: &AnswerClaim,
    ) -> bool {
        let now = self.host.now();
        let mut handed = handed_start(held, key, take);
        if let Some((.., words)) = &mut handed {
            *words = self.as_sent(id, key, std::mem::take(words));
        }
        let reached = match &handed {
            None => Reached::No,
            Some((_, start, words)) => match take.sent {
                None => Reached::No,
                Some(sent) => self.take_reached(id, start, words, sent),
            },
        };
        if reached == Reached::Unread {
            return false;
        }
        let kept = handed
            .as_ref()
            .and_then(|(index, ..)| Kept::at(held, Some(*index)));
        // A take handed to the agent kept open holds the ask its answer
        // makes, read before its words were typed
        // (a-deliverable-counts-only-when-made-since-its-stages-last-ask).
        let ask = take.ask.clone();
        let sent = match reached {
            Reached::Yes(sent) => Some(sent),
            Reached::No | Reached::Unread => None,
        };
        let answer = match (sent, kept, ask) {
            (Some(sent), Some(kept), Some(ask)) => Some(TakenAnswer { sent, kept, ask }),
            _ => None,
        };
        self.ask(
            id,
            TakeSettled {
                key: key.clone(),
                take: take.clone(),
                handed: handed.map(|(index, start, _)| (index, start.identity)),
                answer,
                read_at: now,
            },
        )
        .unwrap_or(false)
    }

    /// Whether the words `words`, last sent at `sent`, reached the agent
    /// of `start`, as [`Engine::settle_ended`] reads them.
    fn take_reached(&self, id: &PlaceId, start: &StartHeld, words: &str, sent: Seconds) -> Reached {
        let agent = self.agent(&start.program);
        let folder = self.store.folder(id);
        let recorded = agent
            .as_deref()
            .filter(|agent| agent.parts().builds(Part::Received));
        if let Some(agent) = recorded {
            if let Received::Received { .. } = agent.received(&folder, &start.identity, words) {
                return Reached::Yes(sent);
            }
        }
        let took = agent
            .as_deref()
            .map(|agent| agent.took(&folder, &start.identity, words, sent));
        if let Some(Received::Received { .. }) = took {
            return Reached::Yes(sent);
        }
        if start.exited() {
            return Reached::No;
        }
        let state = self.state_of(agent.as_deref(), id, start);
        let left = matches!(state, AgentState::Working | AgentState::Asking);
        if recorded.is_none() && left {
            return Reached::Yes(sent);
        }
        let readable = self.host.now() >= sent + RECEIVED_WITHIN;
        match state {
            AgentState::Stopped => Reached::No,
            _ if !readable => Reached::Unread,
            AgentState::Unknown if recorded.is_none() => Reached::Unread,
            _ => Reached::No,
        }
    }

    /// Lets `take` on the stop-short `key` go, where it still stands as
    /// read; true when it wrote.
    fn let_take_go(&self, id: &PlaceId, key: &EndKey, take: &AnswerClaim) -> bool {
        self.ask(
            id,
            TakeLetGo {
                key: key.clone(),
                take: take.clone(),
            },
        )
        .unwrap_or(false)
    }
}

/// For a take whose words are handed to the agent kept open, the stage of
/// the stop-short `key` by its index, the start that stopped short, and
/// the words a hand sends it, the question then the answer; none for a
/// take a fresh agent or a resume carries, or where the stage's start is
/// no longer that start.
fn handed_start(
    held: &HeldState,
    key: &EndKey,
    take: &AnswerClaim,
) -> Option<(usize, StartHeld, String)> {
    let EndKey::Stage { stage, start, .. } = key else {
        return None;
    };
    if !take.handed {
        return None;
    }
    let index = held.stages.iter().position(|held| held.name == *stage)?;
    let stage = &held.stages[index];
    let begun = stage.start.as_ref().filter(|begun| begun.n == *start)?;
    let question = stage
        .end
        .as_ref()
        .and_then(|end| end.words.as_deref())
        .unwrap_or_default();
    let words = take.words.as_deref().unwrap_or_default();
    let words = given_words(held, key, take.act.unwrap_or(Act::Retry), words);
    let words = handed_words(held, question, &words, &take.amendments);
    Some((index, begun.clone(), words))
}
