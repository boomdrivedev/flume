//! flume host doing each message that a member sent to the agent of an open
//! elaboration, `v10.MemberMessageSent`, such as by "Go on". flume host reads
//! them as it reads the requests to close, so one that came while the computer
//! was off is done at its start
//! (rollway-keeps-each-elaborations-life-and-the-place-that-runs-it).
//!
//! An agent works from the message, so flume takes it only where a key that
//! stands for its member signed it. The computer's copy of the account's
//! ledger says so ([`Signature`]), which a core does not read: flume host
//! reads [`Engine::member_messages_open`], checks each, and gives what it
//! found to [`Engine::answer_member_messages`]. A message answers no question
//! (a-message-reaches-its-agent-or-waits-and-never-answers-its-question).

use crate::launch_ids::stands_by;
use crate::machine::words::of_host;
use crate::merge_requests::of_launch;
use crate::notes::said_words;
use crate::{Answer, Engine};
use flume_seams::*;
use std::collections::BTreeMap;

/// What the computer's copy of the account's ledger says of a message's
/// signature.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Signature {
    /// A key that stands now for the member signed the message whole.
    Holds,
    /// None did, or what was signed is not the message, with why.
    Fails(String),
    /// The copy cannot be read, with why, which says nothing of the message.
    Unread(String),
}

/// One run of the members' messages of a store: each message that this run
/// answered, by its id, the words of what could not be written, and each that
/// waits for a later run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MemberMessagesDone {
    pub answered: Vec<(String, MemberMessageAnswerFacts)>,
    pub refused: Vec<String>,
    pub left: Vec<String>,
}

/// Where a message goes.
enum Goes {
    /// To the agent of the open place, by its id.
    To(PlaceId),
    /// To nobody, with why.
    Nowhere(String),
    /// Not yet: its place is being made, or why it cannot be read.
    Later(Option<String>),
    /// To a place of another host, or to one that no store holds yet.
    Left,
}

impl Engine {
    /// The messages with no answer of flume's store of the drive `of` whose
    /// place is open here, so that their signatures are to be checked. Or why
    /// the store cannot be read.
    pub fn member_messages_open(&self, of: &str) -> Result<Vec<MemberMessageFacts>, String> {
        let (messages, places) = self.member_messages_unanswered(of)?;
        let open = |sent: &MemberMessageFacts| matches!(self.goes(of, &places, sent), Goes::To(_));
        Ok(messages.into_iter().filter(open).collect())
    }

    /// Does each message with no answer that flume's store of the drive `of`
    /// holds, in the store's settled order, and answers it under the host's id
    /// `host`. `signatures` holds what was found of each, by its id, and one
    /// that it does not name waits. A message of another host's place is left
    /// to it. Or why the store cannot be read.
    pub fn answer_member_messages(
        &self,
        of: &str,
        host: Option<&str>,
        signatures: &BTreeMap<String, Signature>,
    ) -> Result<MemberMessagesDone, String> {
        let (messages, places) = self.member_messages_unanswered(of)?;
        let mut done = MemberMessagesDone::default();
        for sent in messages {
            let told = match self.goes(of, &places, &sent) {
                Goes::Left => continue,
                Goes::Later(why) => {
                    if let Some(why) = why {
                        self.sent_waits(&sent, &why);
                    }
                    done.left.push(sent.id);
                    continue;
                }
                Goes::Nowhere(why) => Err(why),
                Goes::To(place) => match signatures.get(&sent.id) {
                    Some(Signature::Holds) => match self.tell_message(&place, &sent) {
                        Ok(told) => told,
                        Err(why) => {
                            self.sent_waits(&sent, &why);
                            done.left.push(sent.id);
                            continue;
                        }
                    },
                    Some(Signature::Fails(why)) => Err(why.clone()),
                    Some(Signature::Unread(why)) => {
                        let why = format!("the account's keys cannot be read: {why}");
                        self.sent_waits(&sent, &why);
                        done.left.push(sent.id);
                        continue;
                    }
                    None => {
                        done.left.push(sent.id);
                        continue;
                    }
                },
            };
            let answer = MemberMessageAnswerFacts {
                done: told.is_ok(),
                words: told.err().map(|why| of_host(&why, self.host.login("HOME"))),
                host: host.map(str::to_string),
                at: rfc3339_of(self.host.now()),
            };
            match self.drives.store(of).commit(&[answer.event(&sent.id)]) {
                Ok(_) => done.answered.push((sent.id, answer)),
                Err(why) => {
                    done.refused.push(format!(
                        "flume's store of the drive {of} refused the answer of the message {}: {why}",
                        sent.id
                    ));
                    done.left.push(sent.id);
                }
            }
        }
        Ok(done)
    }

    /// Each message of the store with no answer, and the places to find theirs
    /// in, none read where no message waits.
    fn member_messages_unanswered(
        &self,
        of: &str,
    ) -> Result<(Vec<MemberMessageFacts>, Vec<PlaceFacts>), String> {
        let drive = &*self.drives.store(of);
        let unread = |why: String| format!("flume's store {} cannot be read: {why}", drive.id());
        let mut messages = drive.member_messages().map_err(unread)?;
        messages.retain(|sent| sent.answer.is_none());
        if messages.is_empty() {
            return Ok((messages, vec![]));
        }
        let places = drive.places().map_err(unread)?;
        Ok((messages, places))
    }

    /// Where the message `sent` of the drive `of` goes, its launch's place the
    /// one of `places` that the launch is known by.
    fn goes(&self, of: &str, places: &[PlaceFacts], sent: &MemberMessageFacts) -> Goes {
        let stored = places
            .iter()
            .filter(|facts| of_launch(facts, &sent.launch))
            .max_by_key(|facts| stands_by(facts));
        let Some(stored) = stored else {
            return Goes::Left;
        };
        let over = || {
            Goes::Nowhere(format!(
                "the work of the launch {} is over, so no agent gets the message",
                sent.launch
            ))
        };
        let held = match self.held_here(of, &stored.id) {
            Ok(Some(held)) => held,
            // A place whose work is over leaves this host, which answers for
            // it still.
            Ok(None) => {
                return match self.registered_here(of, &stored.id) {
                    Ok(true) => over(),
                    Ok(false) => Goes::Left,
                    Err(why) => Goes::Later(Some(why)),
                }
            }
            Err(why) => return Goes::Later(Some(why)),
        };
        if held.closed.is_some() {
            return Goes::Nowhere(format!(
                "the elaboration of the launch {} was closed, so no agent gets the message",
                sent.launch
            ));
        }
        match held.phase {
            Phase::Making { .. } => Goes::Later(None),
            Phase::Live if held.place.elaboration.is_none() => Goes::Nowhere(format!(
                "the launch {} runs no elaboration, so no agent gets the message",
                sent.launch
            )),
            Phase::Live => Goes::To(held.place.id.clone()),
            _ => over(),
        }
    }

    /// Records the message `sent` for the agent of `place`, once, and resumes
    /// the agent where it sleeps. The inner error is why it can never get it.
    /// The outer is why it does not get it now.
    fn tell_message(
        &self,
        place: &PlaceId,
        sent: &MemberMessageFacts,
    ) -> Result<Result<(), String>, String> {
        let own = Some(sent.words.as_str()).filter(|words| !words.is_empty());
        let said = Some(said_words(&sent.said)).filter(|said| !said.is_empty());
        let words: Vec<&str> = said.as_deref().into_iter().chain(own).collect();
        let words = words.join("\n\n");
        let refused = self.refused_secret(&format!("the message {}", sent.id), [words.as_str()]);
        if let Some(why) = refused.as_ref().and_then(Answer::refusal) {
            return Ok(Err(why.to_string()));
        }
        self.settle_acting(place);
        let Some(read) = self.store.read_or_why(place)? else {
            return Err(self.no_place(place));
        };
        let held = read.state;
        if held.closed.is_some() || held.phase != Phase::Live {
            return Err(format!("the place {place} moved before it got the message"));
        }
        let of = format!("member-{}", sent.id);
        self.tell_once(&held, &of, Some(&sent.by), &words)?;
        self.message_told(&held, &of);
        Ok(Ok(()))
    }

    /// Says once in flume's log that the message `sent` waits, and why.
    fn sent_waits(&self, sent: &MemberMessageFacts, why: &str) {
        let what = format!("the message {} to the launch {}", sent.id, sent.launch);
        if self.store.newly_waits(&what) {
            self.log(&format!("{what} waits: {why}"));
        }
    }
}
