//! The rounds of a talk that goes on
//! (a-stages-end-takes-the-policy-auto-or-manual, its point 6). No answer in
//! the store of claims ends such a talk. Each settle of its place reads the
//! rounds on the place's origin, and a round that ended with a send back in it
//! reaches the talk's agent as one message with the person's words and notes,
//! which wakes a talk that hibernates. An accept or a drop changes the
//! versions alone, so it wakes nobody. It is kept in the same file until the
//! next words for the agent, which begin with it: a message, a send back, a
//! sent note or an answer. So it is with a stage of claims of an open
//! elaboration, whose round an accept ends and nothing else
//! (an-elaboration-stays-open-until-it-is-closed). While its agent works or
//! asks, its rounds are read here as a talk's are. While it sleeps or stands
//! still, [`crate::round`] takes the last round, and a round that ended
//! before that one is told by a message here.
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
use crate::round::{
    ends_by_its_round, stands_still, talk_sent_back_words, untold_words, waits_on_round,
};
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
    /// Each version that the place ever waited with for the person's round, by
    /// which a drop tells it from a draft. None before the first read of a
    /// talk with no deliverable: what stood there then is not known to be its
    /// agent's draft, so it counts as one that waited.
    waited: Option<Vec<String>>,
    /// The entry of the newest act of the last round that the stage took
    /// after a finish, none where it took none.
    taken: Option<u64>,
    /// The entry of the newest act that was kept for the agent, or told to it.
    heard: Option<u64>,
    /// When the newest of those acts was read.
    answered_at: Option<Seconds>,
    /// Each act that the agent was not told of, the oldest first.
    untold: Vec<RoundAct>,
    /// The acts that a retry gave a start of the stage, which are told once
    /// that start is made.
    given: Option<Given>,
    /// The acts that words on their way to the agent begin with.
    telling: Option<Telling>,
    /// What the last words that began with such acts were, and how they began,
    /// so that an answer that the agent reads late is known by them.
    began: Option<(String, String)>,
    /// The last send back that the agent is still to answer.
    owed: Option<AnswerOwed>,
    /// Why the last read could not run, none once one ran.
    unread: Option<String>,
    /// What came of the withdrawals of the close of its elaboration, none
    /// before they were asked.
    withdrawn: Option<Withdrawn>,
}

/// A send back that the agent of an open elaboration, or of a stage of claims,
/// was told of and is still to answer: by a new version, by a question, or by its own withdrawal of a
/// version that was sent back. One answer is enough for all of its notes
/// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct AnswerOwed {
    /// The entry of the send back.
    entry: u64,
    /// Boom's last entry as the agent was told: a version proposed up to it
    /// answers nothing, since its agent did not know the notes. None where it
    /// was not read, and then the send back's own entry counts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last: Option<u64>,
    /// When the agent was told of it.
    at: Seconds,
    /// The versions that were sent back.
    versions: Vec<String>,
    /// The words that told of it, which a retry gives again.
    words: String,
    /// The key of the message that told of it, none where a resume did.
    key: Option<String>,
}

/// What came of the withdrawals of a close: the words of what the claim store
/// did not take, none where nothing is owed.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Withdrawn {
    owed: Option<String>,
}

/// Acts that a retry's words give the next start of a stage. A start that is
/// refused tells its agent nothing, so they are untold until one is made.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Given {
    /// The stage's last start as the retry came.
    after: Identity,
    acts: Vec<RoundAct>,
}

/// Words on their way to a place's agent that begin with acts it was not told
/// of.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Telling {
    /// What the words are: a message's key, or [`answer_words`].
    of: String,
    acts: Vec<RoundAct>,
}

impl TalkRead {
    /// The acts that a retry gave a start of `held` that was not made since.
    fn unmade(&self, held: &HeldState) -> Vec<RoundAct> {
        let last = |of: &&Given| {
            let mut starts = held.stages.iter().filter_map(|stage| stage.start.as_ref());
            starts.any(|start| start.identity == of.after)
        };
        let given = self.given.as_ref().filter(last);
        given.map_or(vec![], |given| given.acts.clone())
    }
}

/// What [`Telling::of`] names an answer to the question `key` by.
pub(crate) fn answer_words(key: &EndKey) -> String {
    format!("answer {key}")
}

/// What status gives of the rounds of a place that go on by this module.
pub(crate) struct RoundsKept {
    pub waits: Vec<String>,
    pub answered_at: Option<Seconds>,
    pub untold: Vec<RoundAct>,
    /// The versions of the last send back that the agent is still to answer.
    pub unanswered: Vec<String>,
    pub unread: Option<String>,
    /// What the close of the elaboration still owes the claim store.
    pub owed: Option<String>,
}

/// Whether the stage at `index` delivers claims in an open elaboration. It is
/// that elaboration's talk: it goes on after each round, has no quiet limit and
/// no stop check, and flume never ends it on its own
/// (a-conversation-ends-only-on-its-callers-finish).
pub(crate) fn open_claims(held: &HeldState, index: usize) -> bool {
    held.declared(index).proposes() && !ends_by_its_round(held)
}

/// Whether the stage at `index` is a talk: one with no deliverable, or the
/// stage of claims of an open elaboration ([`open_claims`]).
pub(crate) fn talks(held: &HeldState, index: usize) -> bool {
    held.declared(index).talk() || open_claims(held, index)
}

/// Whether the stage at `index` is the talk of an open elaboration, which can
/// hold weeks of work: flume starts it anew only where its caller asks for that
/// once it was told that its session does not go on
/// (a-lost-stage-waits-for-its-caller).
pub(crate) fn elaborates(held: &HeldState, index: usize) -> bool {
    talks(held, index) && !ends_by_its_round(held)
}

/// Whether flume hibernates the stage at `index`: its kind says so, or it is
/// the talk of an open elaboration, which sleeps whatever its kind says
/// (an-elaborations-talk-hibernates-once-idle-past-its-prompt-caches-lifetime).
pub(crate) fn sleeps(held: &HeldState, index: usize) -> bool {
    held.declared(index).hibernates || elaborates(held, index)
}

/// The index of the talk of `held`, or of its stage of claims in an open
/// elaboration, that goes on and whose rounds a settle reads: it has started
/// and nothing finished it, whatever its agent does. None where a stage of the
/// place takes the rounds itself, as one that sleeps on its round does.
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
        (held.declared(index).talk() || open_claims(held, index)) && goes_on && !ended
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

/// Whether an act in `entry`, made at `at`, came after the entry of `stage`.
fn since_entry(stage: &StageHeld, entry: u64, at: Seconds) -> bool {
    stage.start.as_ref().is_some_and(|start| {
        let counted = start.counted();
        match counted.boom {
            Some(BoomEntry::Read { entry: began }) => entry > began,
            _ => at >= counted.at,
        }
    })
}

/// The index of the stage of claims of `held` that is its open elaboration's
/// talk and sleeps for its idling, or for the person's round.
pub(crate) fn sleeping_claims(held: &HeldState) -> Option<usize> {
    first_at(held, |held, index| {
        held.phase == Phase::Live
            && open_claims(held, index)
            && held.stages[index].state == StageState::Hibernating
    })
}

/// Whether the agent of the stage at `index` stopped with words of its own, a
/// question or work that it found, at `since` or later.
fn asked_since(held: &HeldState, index: usize, since: Seconds) -> bool {
    let name = &held.stages[index].name;
    held.ends.iter().any(|end| {
        let EndOf::Stage {
            stage,
            state: StageState::EndedShort,
            end: of,
            ..
        } = &end.of
        else {
            return false;
        };
        stage == name && end.read_at >= since && of.needs.is_some() && !of.is_flumes_own()
    })
}

/// The newest act of `acts` that sent something back.
fn newest_send_back(acts: &[RoundAct]) -> Option<&RoundAct> {
    let sent_back = RoundEnd::SentBack.word();
    acts.iter()
        .filter(|act| act.act == sent_back)
        .max_by_key(|act| act.entry)
}

/// The versions of the round that went on at the read before, as `known` or
/// the stage at `index`, which waited on it, keeps them.
fn waited_on(held: &HeldState, index: usize, known: &TalkRead) -> Vec<String> {
    let round = held.stages[index].round.as_ref();
    match round.filter(|_| known.waits.is_empty()) {
        Some(round) => round.waiting.clone(),
        None => known.waits.clone(),
    }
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
    let newest = newest_send_back(acts)?;
    let since = since_entry(stage, newest.entry, newest.at);
    (since && taken.is_none_or(|taken| newest.entry > taken)).then_some(newest)
}

impl Engine {
    /// Whether the close of the elaboration of `id` withdrew all that waited.
    pub(crate) fn withdrew_at_the_close(&self, id: &PlaceId) -> bool {
        let withdrawn = self.talk_read(id).withdrawn;
        withdrawn.is_some_and(|withdrawn| withdrawn.owed.is_none())
    }

    /// Keeps what the close of the elaboration of `id` still owes the claim
    /// store, none where it owes nothing.
    pub(crate) fn keep_withdrawn(&self, id: &PlaceId, owed: Option<String>) {
        let withdrawn = Some(Withdrawn { owed });
        if let Err(why) = self.change_talk_read(id, |read| read.withdrawn = withdrawn) {
            self.log(&why);
        }
    }

    /// Reads the rounds of the place's talk that goes on, and records the
    /// message of each that ended with a send back, which the settle then hands
    /// to the talk's agent. A read that could not run, or a message that the
    /// store refused, leaves everything as it was for the next settle, and
    /// flume's log says why once.
    pub(crate) fn read_talks_rounds(&self, id: &PlaceId) {
        let Some(held) = self.store.read(id).map(|read| read.state) else {
            return;
        };
        let Some(index) = open_talk(&held) else {
            return;
        };
        if let Err(why) = self.tell_talk(&held, index) {
            self.rounds_unread(&held, &why);
            return;
        }
        self.rounds_read(&held);
        self.store.wakes().round_goes_on(id);
    }

    /// [`Engine::read_talks_rounds`] for the talk at `index`, or why it is to be
    /// done again.
    fn tell_talk(&self, held: &HeldState, index: usize) -> Result<(), String> {
        let drive = &held.place.drive;
        let id = &held.place.id;
        let mut known = self.talk_read(id);
        let round = held.stages[index].round.as_ref();
        let taken = round.and_then(|round| round.taken).max(known.taken);
        // Kept before anything is read, since the stage's next fresh start
        // holds no round.
        if taken != known.taken {
            known.taken = taken;
            self.change_talk_read(id, |read| read.taken = taken)?;
        }
        let bound = self.bound(&held.place)?;
        let last = self.round_of(held, &bound);
        let Some(claims) = &bound.claims else {
            return Err("its repository binds no claims profile".into());
        };
        let waited = waited_on(held, index, &known);
        let read = rounds_ended(claims.as_ref(), drive, &waited, last.clone())?;
        for acts in &read.ended {
            self.tell_send_back(held, index, taken, acts)?;
            self.keep_untold(held, index, acts)?;
        }
        // Kept only once each message is recorded, so none is lost between.
        if read.waits != known.waits {
            self.change_talk_read(id, |known| known.waits = read.waits)?;
        }
        self.keep_waited(held, index)?;
        // The end of a stage of claims reads it anew ([`Engine::owes_an_answer`]).
        if held.declared(index).talk() {
            self.owes_an_answer(held, index, claims.as_ref(), &last)?;
        }
        Ok(())
    }

    /// Keeps which versions the talk with no deliverable at `index` waits with:
    /// each that waits in the claim store once its agent is quiet.
    fn keep_waited(&self, held: &HeldState, index: usize) -> Result<(), String> {
        let id = &held.place.id;
        let known = self.talk_read(id);
        if held.place.elaboration.is_none() || !held.declared(index).talk() {
            return Ok(());
        }
        if known.waited.is_none() {
            return self.waited_with(id, &known.waits);
        }
        let stage = &held.stages[index];
        let quiet = || {
            stage.state == StageState::Hibernating
                || stage.start.as_ref().is_some_and(|start| {
                    stage.state.running() && self.read_agent(id, start).quiet()
                })
        };
        if known.waits.is_empty() || !quiet() {
            return Ok(());
        }
        self.waited_with(id, &known.waits)
    }

    /// Keeps that the place `id` waited with `versions` for the person's round.
    pub(crate) fn waited_with(&self, id: &PlaceId, versions: &[String]) -> Result<(), String> {
        let known = self.talk_read(id).waited;
        let new = |version: &&String| {
            let known = known.as_ref();
            known.is_none_or(|known| !known.contains(*version))
        };
        let new: Vec<String> = versions.iter().filter(new).cloned().collect();
        if new.is_empty() && known.is_some() {
            return Ok(());
        }
        self.change_talk_read(id, |read| {
            read.waited.get_or_insert_with(Vec::new).extend(new);
        })
    }

    /// Those of `versions`, which wait in the claim store, that are drafts of
    /// the place `held`, whose elaboration is open: its agent proposed them and
    /// the place never waited with them for the person's round
    /// (a-waiting-proposal-is-a-card-on-the-rail). It is told by what flume
    /// holds of that round. One that flume cannot tell is no draft, as one that
    /// came before the stage's entry, which an earlier place proposed. Or why
    /// the claim store cannot be read.
    pub(crate) fn drafts_of(
        &self,
        held: &HeldState,
        claims: &dyn ClaimStore,
        versions: &[String],
    ) -> Result<Vec<String>, String> {
        let stages = held.stages.iter().enumerate().rev();
        let mut talks = stages.filter_map(|(index, stage)| {
            let declared = held.declared(index);
            let start = stage.start.as_ref()?;
            (declared.talk() || declared.proposes()).then_some((declared, stage, start))
        });
        let Some((declared, stage, start)) = talks.next() else {
            return Ok(vec![]);
        };
        // The place waits on the person with all that stands there.
        let on_round = |of: &HibernationHeld| of.why == HibernatedBy::Round;
        if start.hibernated.as_ref().is_some_and(on_round) {
            return Ok(vec![]);
        }
        let mut waited = self.talk_read(&held.place.id).waited;
        let began = match (declared.proposes(), start.counted().boom) {
            (true, Some(BoomEntry::Read { entry })) => {
                waited.get_or_insert_with(Vec::new);
                Some(entry)
            }
            (true, _) => return Ok(vec![]),
            (false, _) => None,
        };
        let Some(waited) = waited else {
            return Ok(vec![]);
        };
        let round = stage.round.as_ref();
        let mut drafts = vec![];
        for version in versions {
            let on_the_round = round.is_some_and(|round| round.waiting.contains(version));
            if on_the_round || waited.contains(version) {
                continue;
            }
            if let Some(began) = began {
                if claims.proposed_in(version, &held.place.drive)? <= began {
                    continue;
                }
            }
            drafts.push(version.clone());
        }
        Ok(drafts)
    }

    /// Keeps that the agent of `held` owes an answer to the newest send back of
    /// `acts`, which `words` tell it of, by the message `key` or by a resume.
    /// A talk owes one only in an open elaboration, a stage of claims in each
    /// place.
    pub(crate) fn owe_an_answer(
        &self,
        held: &HeldState,
        acts: &[RoundAct],
        words: &str,
        key: Option<&str>,
    ) -> Result<(), String> {
        let proposes = |held: &HeldState, index| held.declared(index).proposes();
        let owes = held.closed.is_none()
            && (held.place.elaboration.is_some() || first_at(held, proposes).is_some());
        let Some(newest) = newest_send_back(acts).filter(|_| owes) else {
            return Ok(());
        };
        let sent_back = |act: &&RoundAct| act.act == newest.act;
        let versions = acts.iter().filter(sent_back);
        let last = match self.last_boom_entry(held) {
            Some(BoomEntry::Read { entry }) => Some(entry),
            _ => None,
        };
        let owed = AnswerOwed {
            entry: newest.entry,
            last,
            at: self.host.now(),
            versions: versions.flat_map(|act| act.versions.clone()).collect(),
            words: words.to_string(),
            key: key.map(Into::into),
        };
        self.change_talk_read(&held.place.id, |read| read.owed = Some(owed))
    }

    /// Whether the agent of the stage at `index` was told of a send back that
    /// it answered by nothing, where `last` is the read of its origin. An
    /// answer that is found is kept, so nothing is owed from then on.
    pub(crate) fn owes_an_answer(
        &self,
        held: &HeldState,
        index: usize,
        claims: &dyn ClaimStore,
        last: &RoundRead,
    ) -> Result<bool, String> {
        let id = &held.place.id;
        let Some(owed) = self.talk_read(id).owed else {
            return Ok(false);
        };
        let answered = asked_since(held, index, owed.at)
            || match last {
                RoundRead::CouldNotRead { reason } => return Err(reason.clone()),
                RoundRead::Waiting { versions } => {
                    let told = owed.last.max(Some(owed.entry));
                    let mut newer = false;
                    for version in versions {
                        newer |= Some(claims.proposed_in(version, &held.place.drive)?) > told;
                    }
                    newer
                }
                RoundRead::Ended { acts, .. } => acts.iter().any(|act| act.entry > owed.entry),
            }
            || self.withdrew(held, claims, &owed)?;
        if answered {
            self.change_talk_read(id, |read| read.owed = None)?;
        }
        Ok(!answered)
    }

    /// Whether the agent itself withdrew a version of the send back `owed`
    /// since.
    fn withdrew(
        &self,
        held: &HeldState,
        claims: &dyn ClaimStore,
        owed: &AnswerOwed,
    ) -> Result<bool, String> {
        for version in &owed.versions {
            match claims.round_on(version, &held.place.drive) {
                RoundRead::CouldNotRead { reason } => return Err(reason),
                RoundRead::Waiting { .. } => {}
                RoundRead::Ended { acts, .. } => {
                    let its_own = |act: &RoundAct| act.act == "withdrawn" && act.person.is_none();
                    if acts
                        .iter()
                        .any(|act| its_own(act) && act.entry > owed.entry)
                    {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }

    /// Whether the agent of the stage at `index` ended its turn with an answer
    /// still owed, by the read `last` of its origin: it was told of the send
    /// back, and no message waits at its address.
    pub(crate) fn stopped_unanswered(
        &self,
        held: &HeldState,
        index: usize,
        claims: &dyn ClaimStore,
        last: &RoundRead,
    ) -> Result<bool, String> {
        let read = self.talk_read(&held.place.id);
        let round = held.stages[index].round.as_ref();
        let heard = read.heard.max(round.and_then(|round| round.taken));
        let told = read.owed.is_some_and(|owed| Some(owed.entry) <= heard);
        Ok(
            told && self.owes_an_answer(held, index, claims, last)?
                && self.waits_at(held).is_none(),
        )
    }

    /// Whether an agent of the place `held` still owes an answer to a send
    /// back.
    pub(crate) fn answer_owed(&self, held: &HeldState) -> bool {
        held.closed.is_none() && self.talk_read(&held.place.id).owed.is_some()
    }

    /// The words of the send back that the agent of `held` still owes an
    /// answer to, for a session that is started again; none where they wait at
    /// its address still, since each start is given those.
    pub(crate) fn notes_owed(&self, held: &HeldState) -> Option<String> {
        let read = self.talk_read(&held.place.id);
        let owed = read.owed.filter(|_| held.closed.is_none())?;
        let waits = owed.key.as_ref().is_some_and(|key| {
            let address = Self::address_of(held);
            let owing = self.owing();
            let of = |address: &String| {
                let waiting = crate::deliveries::unconfirmed(&owing, address);
                waiting.iter().any(|delivery| delivery.key == *key)
            };
            address.as_ref().is_some_and(of)
        });
        (!waits).then_some(owed.words)
    }

    /// Sends the agent of the open talk at `index`, which is quiet, the notes
    /// that it did not answer once more, with `words` after them: the message's
    /// key. None where nothing is owed or its agent works, and for any other
    /// stage.
    pub(crate) fn tell_again(
        &self,
        held: &HeldState,
        index: usize,
        words: Option<&str>,
    ) -> Result<Option<String>, String> {
        let goes_on = open_talk(held) == Some(index) || sleeping_claims(held) == Some(index);
        if !goes_on {
            return Ok(None);
        }
        let stage = &held.stages[index];
        let quiet = stage.state == StageState::Hibernating
            || stage.start.as_ref().is_some_and(|start| {
                stage.state.running()
                    && !start.exited()
                    && self.read_agent(&held.place.id, start).quiet()
            });
        let (Some(address), Some(notes)) = (
            Self::address_of(held),
            self.notes_owed(held).filter(|_| quiet),
        ) else {
            return Ok(None);
        };
        let told = crate::start::then_words(notes, words);
        let key = self.new_message_key(&address)?;
        let key = self.record_for_agent(held, key, &address, Some(FLUME), &told)?;
        self.change_talk_read(&held.place.id, |read| {
            if let Some(owed) = &mut read.owed {
                owed.key = Some(key.clone());
            }
        })?;
        Ok(Some(key))
    }

    /// Tells the agent of the stage of claims at `index` of an open
    /// elaboration, which sleeps or stands still, of each round that ended
    /// before `last`, the read of its origin: a send back by a message, which
    /// wakes it, and an answer with its next words. `last`, where it ended, is
    /// the stage's own to take. Or why it is to be done again.
    pub(crate) fn tell_earlier_rounds(
        &self,
        held: &HeldState,
        index: usize,
        claims: Option<&dyn ClaimStore>,
        last: &RoundRead,
    ) -> Result<(), String> {
        let Some(claims) = claims.filter(|_| open_claims(held, index)) else {
            return Ok(());
        };
        let known = self.talk_read(&held.place.id);
        let round = held.stages[index].round.as_ref();
        let taken = round.and_then(|round| round.taken).max(known.taken);
        let waited = waited_on(held, index, &known);
        let mut read = rounds_ended(claims, &held.place.drive, &waited, last.clone())?;
        let ended = matches!(last, RoundRead::Ended { acts, .. } if !acts.is_empty());
        if ended {
            read.ended.pop();
        }
        for acts in &read.ended {
            self.tell_send_back(held, index, taken, acts)?;
            self.keep_untold(held, index, acts)?;
        }
        // The versions of a round that the stage is still to take stay known.
        if !ended && read.waits != known.waits {
            self.change_talk_read(&held.place.id, |known| known.waits = read.waits)?;
        }
        Ok(())
    }

    /// Whether the agent of the stage at `index` was told of the newest send
    /// back of `acts` already: by a message while it worked or asked, or by the
    /// resume that took the round.
    pub(crate) fn told_send_back(&self, held: &HeldState, index: usize, acts: &[RoundAct]) -> bool {
        let round = held.stages[index].round.as_ref();
        let taken = round.and_then(|round| round.taken);
        let heard = self.talk_read(&held.place.id).heard.max(taken);
        newest_send_back(acts).is_some_and(|newest| Some(newest.entry) <= heard)
    }

    /// What the talk of `id` last read, nothing where it read nothing yet.
    fn talk_read(&self, id: &PlaceId) -> TalkRead {
        let path = format!("{}/{TALK_READ}", self.store.folder(id));
        let text = self.store.read_file(id, &path);
        text.and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// The versions that the talk of `id` last read waiting for the person.
    pub(crate) fn versions_waiting(&self, id: &PlaceId) -> Vec<String> {
        self.talk_read(id).waits
    }

    /// The key of the message that told the agent of `id` of the notes that it
    /// still owes an answer to; none where it owes none, or a resume told it.
    pub(crate) fn owed_message(&self, id: &PlaceId) -> Option<String> {
        self.talk_read(id).owed?.key
    }

    /// Makes `change` of what [`Engine::talk_read`] gives, one change of a
    /// place at a time, and writes it where it changed something.
    fn change_talk_read<T>(
        &self,
        id: &PlaceId,
        change: impl FnOnce(&mut TalkRead) -> T,
    ) -> Result<T, String> {
        let turn = PlaceId::new(format!("talk {id}"));
        let _turn = self.host.settle_lock(&turn, true);
        let was = self.talk_read(id);
        let mut read = was.clone();
        let told = change(&mut read);
        if read != was {
            let path = format!("{}/{TALK_READ}", self.store.folder(id));
            let text = serde_json::to_string(&read).map_err(|why| why.to_string())?;
            self.store.write_file(id, &path, &text)?;
        }
        Ok(told)
    }

    /// Keeps why the rounds of `held` could not be read, which flume's log
    /// says once.
    pub(crate) fn rounds_unread(&self, held: &HeldState, why: &str) {
        let id = &held.place.id;
        let origin = held.place.claims_origin.as_deref().unwrap_or_default();
        if self.reading.says_once(&format!("{origin} {why}")) {
            self.log(&format!(
                "the person's round on {origin} was not read whole for the agent of {id}, and is read again: {why}"
            ));
        }
        let kept = self.change_talk_read(id, |read| read.unread = Some(why.to_string()));
        if let Err(why) = kept {
            self.log(&why);
        }
    }

    /// The rounds of `held` were read, so no words of a read stand.
    pub(crate) fn rounds_read(&self, held: &HeldState) {
        if let Err(why) = self.change_talk_read(&held.place.id, |read| read.unread = None) {
            self.log(&why);
        }
    }

    /// Keeps each of `acts`, those of a round that ended, that the agent of
    /// the stage at `index` is still to hear of: each that accepted, rejected,
    /// dropped or withdrew something since the stage's entry, once. The words
    /// of a round that sent something back give each of its acts, so none of
    /// them is kept.
    pub(crate) fn keep_untold(
        &self,
        held: &HeldState,
        index: usize,
        acts: &[RoundAct],
    ) -> Result<(), String> {
        let stage = &held.stages[index];
        let now = self.host.now();
        let taken = stage.round.as_ref().and_then(|round| round.taken);
        let told = acts.iter().any(|act| act.act == RoundEnd::SentBack.word());
        self.change_talk_read(&held.place.id, |read| {
            let newest = acts.iter().map(|act| act.entry).max();
            let heard = read.heard.max(taken).max(read.taken);
            if newest <= heard {
                return;
            }
            let known = |act: &&RoundAct| {
                let kind = ["accepted", "rejected", "dropped", "withdrawn"];
                Some(act.entry) > heard
                    && kind.contains(&act.act.as_str())
                    && since_entry(stage, act.entry, act.at)
            };
            let new: Vec<RoundAct> = acts.iter().filter(known).cloned().collect();
            read.heard = newest;
            if new.is_empty() {
                return;
            }
            read.answered_at = Some(now);
            if !told {
                read.untold.extend(new);
            }
        })
    }

    /// Each act that the agent of `held` is still to hear of, the oldest first:
    /// those that a retry gave a start which was not made among them.
    pub(crate) fn untold(&self, held: &HeldState) -> Vec<RoundAct> {
        let read = self.talk_read(&held.place.id);
        read.unmade(held).into_iter().chain(read.untold).collect()
    }

    /// Keeps that a retry gives `acts` to the next start of the stage that
    /// `after` was the last start of. They are told once that start is made.
    pub(crate) fn given_to_a_start(&self, id: &PlaceId, after: &Identity, acts: &[RoundAct]) {
        let given = |act: &RoundAct| acts.iter().any(|other| other.entry == act.entry);
        let kept = self.change_talk_read(id, |read| {
            read.untold.retain(|act| !given(act));
            read.given = Some(Given {
                after: after.clone(),
                acts: acts.to_vec(),
            });
        });
        if let Err(why) = kept {
            self.log(&why);
        }
    }

    /// The words of a resume told the agent of `id` of `acts`, so none of them
    /// is kept to be told.
    pub(crate) fn told_in_a_resume(&self, id: &PlaceId, acts: &[RoundAct]) {
        let told = |act: &RoundAct| acts.iter().any(|other| other.entry == act.entry);
        let kept = self.change_talk_read(id, |read| read.untold.retain(|act| !told(act)));
        if let Err(why) = kept {
            self.log(&why);
        }
    }

    /// Sends the agent of the place `held` the words `words`, named by `of`, by
    /// `send`, which takes them as they are to be sent: they begin with each
    /// act that the agent was not told of. The acts are told once `send`
    /// answers. Where it does not, they wait for the next words. A stop of
    /// flume in between leaves them on their way, and [`Engine::went`]
    /// reads whether they went.
    pub(crate) fn telling<T>(
        &self,
        held: &HeldState,
        of: &str,
        words: &str,
        send: impl FnOnce(&str) -> Result<T, String>,
    ) -> Result<T, String> {
        let id = &held.place.id;
        if held.place.claims_origin.is_none() {
            return send(words);
        }
        // A place that reads no round has no such file.
        if self.talk_read(id) == TalkRead::default() {
            return send(words);
        }
        let went = self.went(held)?;
        // The claim store is asked what names the round only where an act is to
        // be told, so no other words wait for it.
        let tells = {
            let read = self.talk_read(id);
            !read.untold.is_empty() || read.telling.is_some()
        };
        let origin = if tells {
            self.round_named(held)
        } else {
            Default::default()
        };
        let begin = self.change_talk_read(id, |read| {
            match (read.telling.take(), went) {
                (Some(telling), Some(false)) => {
                    read.untold.splice(0..0, telling.acts).for_each(drop)
                }
                // One that still goes is not told twice.
                (telling @ Some(_), None) => {
                    read.telling = telling;
                    return None;
                }
                _ => {}
            }
            let acts = std::mem::take(&mut read.untold);
            if acts.is_empty() {
                return None;
            }
            if !tells {
                // It came since, and the next words tell it.
                read.untold = acts;
                return None;
            }
            let begin = untold_words(&origin, &acts);
            let of = of.to_string();
            read.began = Some((of.clone(), begin.clone()));
            read.telling = Some(Telling { of, acts });
            Some(begin)
        })?;
        let Some(begin) = begin else {
            return send(words);
        };
        let sent = send(&format!("{begin}\n\n{words}"));
        self.change_talk_read(id, |read| {
            if read.telling.as_ref().is_none_or(|telling| telling.of != of) {
                return;
            }
            let telling = read.telling.take().filter(|_| sent.is_err());
            let acts = telling.map_or(vec![], |telling| telling.acts);
            read.untold.splice(0..0, acts);
        })?;
        sent
    }

    /// Whether the words on their way to the agent of `held` went: true where
    /// their message is recorded, or their question has its answer, and none
    /// where the answer is still being taken.
    fn went(&self, held: &HeldState) -> Result<Option<bool>, String> {
        let Some(telling) = self.talk_read(&held.place.id).telling else {
            return Ok(Some(true));
        };
        let answer = held
            .ends
            .iter()
            .find(|end| answer_words(&end.of.end_key()) == telling.of);
        if let Some(end) = answer {
            return Ok(match (&end.answer, &end.claim) {
                (Some(_), _) => Some(true),
                (None, Some(_)) => None,
                (None, None) => Some(false),
            });
        }
        Ok(Some(self.read_store(HOST_STORE)?.holds(&telling.of)))
    }

    /// `line`, the answer to `key`, as it was sent: beginning with the acts
    /// that its agent was told of with it.
    pub(crate) fn as_sent(&self, id: &PlaceId, key: &EndKey, line: String) -> String {
        match self.talk_read(id).began {
            Some((of, begin)) if of == answer_words(key) => format!("{begin}\n\n{line}"),
            _ => line,
        }
    }

    /// What the place `held` keeps of its rounds, as status gives it.
    pub(crate) fn rounds_kept(&self, held: &HeldState) -> RoundsKept {
        let read = self.talk_read(&held.place.id);
        let unmade = read.unmade(held);
        let going = match self.went(held) {
            Ok(Some(true)) => vec![],
            _ => read.telling.map_or(vec![], |telling| telling.acts),
        };
        RoundsKept {
            waits: read.waits,
            answered_at: read.answered_at,
            untold: going.into_iter().chain(unmade).chain(read.untold).collect(),
            unanswered: read.owed.map_or(vec![], |owed| owed.versions),
            unread: read.unread,
            owed: read.withdrawn.and_then(|withdrawn| withdrawn.owed),
        }
    }

    /// Records the message `words` from `from` for the agent of `held` at
    /// `address`, under `key`, beginning with each act that the agent was not
    /// told of.
    pub(crate) fn record_for_agent(
        &self,
        held: &HeldState,
        key: String,
        address: &str,
        from: Option<&str>,
        words: &str,
    ) -> Result<String, String> {
        let of = key.clone();
        self.telling(held, &of, words, |words| {
            self.record_under(key, address, from, words)
        })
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
        let by = self.proposed_by(held)?;
        let words = talk_sent_back_words(&by, acts);
        // Kept first, so that a stop between the two forgets no answer owed.
        self.owe_an_answer(held, acts, &words, Some(&key))?;
        self.record_for_agent(held, key, &address, Some(FLUME), &words)?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "tests/talk_round.rs"]
mod tests;
