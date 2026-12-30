//! The rounds of a talk that goes on
//! (a-stages-end-takes-the-policy-auto-or-manual, its point 6). No answer in
//! the store of claims ends such a talk. Each settle of its place reads the
//! rounds on the place's origin, and a round that ended with a send back in it
//! reaches the talk's agent as one message with the person's words and notes,
//! which wakes a talk that hibernates. An accept or a drop changes the
//! versions alone, so it tells and wakes nobody.
//!
//! The message waits at the agent's address as any other, so it answers no
//! question that the agent asked
//! (a-message-reaches-its-agent-or-waits-and-never-answers-its-question). Its
//! key names the entry of the send back, so one that is read again, after a
//! restart of flume host too, is recorded once
//! (every-act-of-flume-is-safe-to-repeat).
//!
//! The store gives the last round of an origin alone, and none that ended
//! while a newer one waits. So the versions that wait are kept in a file of the
//! place's own folder, and one that waits no more and that the last round did
//! not close is asked for by itself. The file keeps the last round that the
//! stage took after a finish too, since a fresh start of the stage holds no
//! round.
//!
//! Once the caller finished the talk, its place waits on the round as
//! [`crate::round`] reads it.

use crate::chart::first_at;
use crate::message::{message_key, FLUME};
use crate::round::{stands_still, talk_sent_back_words, waits_on_round};
use crate::Engine;
use flume_seams::*;
use serde::{Deserialize, Serialize};

/// The file of a place's own folder that holds its [`TalkRead`]
/// (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
const TALK_READ: &str = "talk-round.json";

/// What a place's talk last read of the rounds on its origin.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct TalkRead {
    /// The versions of the round that went on, none where none did.
    waits: Vec<String>,
    /// The entry of the newest act of the last round that the stage took
    /// after a finish, none where it took none.
    taken: Option<u64>,
}

/// The index of the talk of `held` that goes on and whose rounds a settle
/// reads: it has started and its caller has not finished it, whatever its
/// agent does. None where a stage of the place takes the rounds itself.
pub(crate) fn open_talk(held: &HeldState) -> Option<usize> {
    if held.phase != Phase::Live || held.place.claims_origin.is_none() {
        return None;
    }
    let takes = |held: &HeldState, index| waits_on_round(held, index) || stands_still(held, index);
    if first_at(held, takes).is_some() {
        return None;
    }
    first_at(held, |held, index| {
        let stage = &held.stages[index];
        let ended = matches!(
            stage.state,
            StageState::NotReached | StageState::Delivered | StageState::Finished
        );
        // A finish that waits on the round claims the hibernation first.
        let finished = |start: &StartHeld| {
            let hibernated = start.hibernated.as_ref();
            hibernated.is_some_and(|hibernated| hibernated.why == HibernatedBy::Round)
        };
        let goes_on = stage.start.as_ref().is_some_and(|start| !finished(start));
        held.declared(index).talk() && goes_on && !ended
    })
}

/// What a read of an origin found since the read before it.
#[derive(Debug, PartialEq, Eq)]
struct RoundsRead {
    /// The acts of each round that ended, the oldest round first.
    ended: Vec<Vec<RoundAct>>,
    /// The versions of the round that goes on, none where none does.
    waits: Vec<String>,
}

/// The rounds that ended by `last`, the read of the origin, where `known` were
/// the versions of the round that went on at the read before; or the words of
/// a read that could not run.
fn rounds_ended(
    claims: &dyn ClaimStore,
    drive: &str,
    known: &[String],
    last: RoundRead,
) -> Result<RoundsRead, String> {
    let (waits, last) = match last {
        RoundRead::CouldNotRead { reason } => return Err(reason),
        RoundRead::Waiting { versions } => (versions, vec![]),
        RoundRead::Ended { acts, .. } => (vec![], acts),
    };
    let same_round = |waits: Vec<String>| {
        let mut versions = known.to_vec();
        versions.extend(waits.into_iter().filter(|version| !known.contains(version)));
        RoundsRead {
            ended: vec![],
            waits: versions,
        }
    };
    // A version that waited then and waits now kept its round open.
    if known.iter().any(|version| waits.contains(version)) {
        return Ok(same_round(waits));
    }
    let mut before: Vec<RoundAct> = vec![];
    for version in known {
        if last.iter().any(|act| act.versions.contains(version)) {
            continue;
        }
        let acts = match claims.round_on(version, drive) {
            RoundRead::CouldNotRead { reason } => return Err(reason),
            // A newer draft took its place, so its round goes on, unless that
            // draft is of another origin.
            RoundRead::Waiting { versions } => {
                if versions.iter().any(|version| waits.contains(version)) {
                    return Ok(same_round(waits));
                }
                continue;
            }
            RoundRead::Ended { acts, .. } => acts,
        };
        for act in acts {
            match before.iter_mut().find(|other| other.entry == act.entry) {
                Some(same) => {
                    for closed in act.versions {
                        if !same.versions.contains(&closed) {
                            same.versions.push(closed);
                        }
                    }
                }
                None => before.push(act),
            }
        }
    }
    // The last round's own acts, on a draft that a newer one replaced.
    before.retain(|act| !last.iter().any(|other| other.entry == act.entry));
    before.sort_by_key(|act| act.entry);
    if let Some(newest) = before.last().map(|act| act.entry) {
        // The round goes on where a version that waits now waited as the
        // newest of these acts came
        // (a-round-of-an-origin-ends-when-none-of-its-versions-waits).
        for version in &waits {
            if claims.proposed_in(version, drive)? < newest {
                return Ok(same_round(waits));
            }
        }
    }
    let ended = [before, last]
        .into_iter()
        .filter(|acts| !acts.is_empty())
        .collect();
    Ok(RoundsRead { ended, waits })
}

/// The newest send back of `acts`, where it came after the entry of `stage`
/// and after `taken`, the last round that the stage took: an earlier place of
/// the same name has the same origin, and a round that the stage waited on
/// after a finish resumed it already.
fn send_back<'a>(
    stage: &StageHeld,
    taken: Option<u64>,
    acts: &'a [RoundAct],
) -> Option<&'a RoundAct> {
    let sent_back = RoundEnd::SentBack.word();
    let newest = acts
        .iter()
        .filter(|act| act.act == sent_back)
        .max_by_key(|act| act.entry)?;
    let entry = stage.start.as_ref()?.counted();
    let since = match entry.boom {
        Some(BoomEntry::Read { entry }) => newest.entry > entry,
        _ => newest.at >= entry.at,
    };
    (since && taken.is_none_or(|taken| newest.entry > taken)).then_some(newest)
}

impl Engine {
    /// Reads the rounds of the place's talk that goes on, and records the
    /// message of each that ended with a send back, which the settle then hands
    /// to the talk's agent. A read that could not run, or a message that the
    /// store refused, leaves everything as it was for the next settle, and
    /// flume's log says why once.
    pub(crate) fn read_talks_rounds(&self, id: &PlaceId) {
        let Some(held) = self.store.read(id).map(|read| read.state) else {
            return;
        };
        let (Some(index), Some(origin)) = (open_talk(&held), held.place.claims_origin.as_deref())
        else {
            return;
        };
        if let Err(why) = self.tell_talk(&held, index) {
            if self.reading.says_once(&format!("{origin} {why}")) {
                self.log(&format!(
                    "the person's round on {origin} was not read whole for the talk of {id}, and is read again: {why}"
                ));
            }
            return;
        }
        self.store.wakes().round_goes_on(id);
    }

    /// [`Engine::read_talks_rounds`] for the talk at `index`, or why it is to be
    /// done again.
    fn tell_talk(&self, held: &HeldState, index: usize) -> Result<(), String> {
        let drive = &held.place.drive;
        let mut known = self.talk_read(&held.place.id);
        let round = held.stages[index].round.as_ref();
        let taken = round.and_then(|round| round.taken).max(known.taken);
        // Kept before anything is read, since the stage's next fresh start
        // holds no round.
        if taken != known.taken {
            known.taken = taken;
            self.keep_talk_read(&held.place.id, &known)?;
        }
        let bound = self.bound(&held.place)?;
        let last = self.round_of(held, &bound);
        let Some(claims) = &bound.claims else {
            return Err("its repository binds no claims profile".into());
        };
        let read = rounds_ended(claims.as_ref(), drive, &known.waits, last)?;
        for acts in &read.ended {
            self.tell_send_back(held, index, taken, acts)?;
        }
        // Kept only once each message is recorded, so none is lost between.
        if read.waits != known.waits {
            known.waits = read.waits;
            self.keep_talk_read(&held.place.id, &known)?;
        }
        Ok(())
    }

    /// What the talk of `id` last read, nothing where it read nothing yet.
    fn talk_read(&self, id: &PlaceId) -> TalkRead {
        let path = format!("{}/{TALK_READ}", self.store.folder(id));
        let text = self.store.read_file(id, &path);
        text.and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Keeps `read` as [`Engine::talk_read`] gives it.
    fn keep_talk_read(&self, id: &PlaceId, read: &TalkRead) -> Result<(), String> {
        let path = format!("{}/{TALK_READ}", self.store.folder(id));
        let text = serde_json::to_string(read).map_err(|why| why.to_string())?;
        self.store.write_file(id, &path, &text)
    }

    /// Records the message of the round that `acts` ended, at the
    /// address of the agent of the talk at `index`, where one of them sent
    /// something back after the round `taken` and the message is not recorded
    /// yet.
    fn tell_send_back(
        &self,
        held: &HeldState,
        index: usize,
        taken: Option<u64>,
        acts: &[RoundAct],
    ) -> Result<(), String> {
        let Some(newest) = send_back(&held.stages[index], taken, acts) else {
            return Ok(());
        };
        let Some(address) = Self::address_of(held) else {
            return Ok(());
        };
        let key = message_key(&address, &format!("round-{}", newest.entry));
        if self.read_store(HOST_STORE)?.holds(&key) {
            return Ok(());
        }
        let Some(by) = self.proposed_by(held) else {
            return Ok(());
        };
        let words = talk_sent_back_words(&by, acts);
        self.record_under(key, &address, Some(FLUME), &words)?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/talk_round.rs"]
mod tests;
