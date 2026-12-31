//! The wait by place and the inbox, through which each end reaches its
//! recipients (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
//! A wait names a place and its stage or its submission, and the
//! recipient it waits as. It answers at once with the newest end of that
//! stage's current start or that submission pending for the recipient,
//! and records it delivered by the wait. It answers an end already
//! delivered as a read, and delivers nothing again. Otherwise it follows
//! the host's state until such an end comes or its timeout passes. While
//! a caller keeps watch over the host, the wait reads the store alone,
//! and the caller's settles move the place. While none does, the wait
//! settles the places where something is pending before each reading
//! after its first, whatever terminal the host binds, as every acting
//! command does (a-settle-reads-only-the-places-where-something-is-pending).
//! The first reading answers at once an end that stands pending before a
//! settle could deliver it by notice and tidy its place away. The inbox
//! gives every end pending for a recipient, of every place on the host,
//! a tidied place's kept document among them. When it names a place, it
//! gives those of the documents status reads under that name alone. It
//! records each end delivered to the recipient in the same write that
//! reads it, so two inboxes at once deliver each end once
//! (flume-host-decides-each-places-events-in-turn). A recipient that no
//! pane holds collects its ends so, a drop's or a done's among them
//! (flume-keeps-only-the-live-state-of-its-places). A recipient's default
//! is the caller's environment's, else the address of the agent of the
//! place the command runs in, a role's or the place's own, else the
//! address the standing agent the command runs in holds, else
//! the calling session as the terminal names it, as a launch's
//! (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).

use crate::held::stop_short_waited;
use crate::joined::SharedState;
use crate::{
    end_words, to_role, Answer, Collected, DeliveryRead, EndRead, EndStatus, Engine, NotHanded,
    StoreUnread, WaitingPlace,
};
use flume_seams::limits::Address;
use flume_seams::*;
use std::collections::BTreeMap;

/// How often a wait reads the host's state again.
pub const WAIT_POLL: Seconds = 2;

/// What a wait waits on: a stage's current start, or the submission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WaitFor {
    Stage(String),
    Submission,
}

impl Engine {
    /// The recipient a command that takes one acts as where it names
    /// none, in order: the caller's environment's; else the address of the
    /// agent of the place `here` names, the role's where that place is a
    /// role's run and the place's own otherwise
    /// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice);
    /// else the
    /// address a source gives the standing agent the command runs in,
    /// where the command's pane holds exactly one, and the refusal,
    /// naming the agent, each address sorted, and `--recipient`, where it
    /// holds several; else the calling session as the first terminal the
    /// host binds that names one names it; else none
    /// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
    pub fn recipient(&self, here: Option<&PlaceId>) -> Result<Option<String>, String> {
        if let Some(recipient) = self.recipient_set()? {
            return Ok(Some(recipient));
        }
        if let Some((address, _)) = self.address_here(here) {
            return Ok(Some(address));
        }
        if let Some(address) = self.standing_here(self.standing())?.address()? {
            return Ok(Some(address));
        }
        self.caller_session()
    }

    /// Who gives an answer or asks for a stop, as its event names them: the
    /// recipient that the command acts as. It only says who asked, so it
    /// refuses nothing: a name that no event could hold is cleaned and
    /// shortened, and none is given where none is read.
    pub fn giver(&self, here: Option<&PlaceId>) -> Option<String> {
        let named = match self.host.recipient() {
            Some(named) => Some(self.addressed(&named).unwrap_or(named)),
            None => self.recipient(here).ok().flatten(),
        };
        named.map(|named| Address::told(&named).to_string())
    }

    /// Waits on the place's stage or submission as `recipient`, for up to
    /// `timeout` where one is given. When no caller keeps watch, each
    /// reading after the first follows a settle of the places where
    /// something is pending, which hands on no reading of the host
    /// (a-settle-reads-only-the-places-where-something-is-pending).
    pub fn wait(
        &self,
        place: &PlaceId,
        of: &WaitFor,
        recipient: &str,
        timeout: Option<Seconds>,
        confirms: bool,
    ) -> Answer {
        let watched = !self.attended();
        let deadline = timeout.map(|timeout| self.host.now().saturating_add(timeout));
        loop {
            match self.waited(place, of, recipient, confirms) {
                Err(reason) => return Answer::refused(reason),
                Ok(Some(answer)) => return answer,
                Ok(None) => {}
            }
            if !watched {
                self.settle_pending();
                match self.waited(place, of, recipient, confirms) {
                    Err(reason) => return Answer::refused(reason),
                    Ok(Some(answer)) => return answer,
                    Ok(None) => {}
                }
            }
            let now = self.host.now();
            let pause = match deadline {
                Some(deadline) if now >= deadline => {
                    return Answer::Waited {
                        place: place.clone(),
                        recipient: recipient.into(),
                        end: None,
                        delivered: false,
                        left_owed: vec![],
                    }
                }
                Some(deadline) => WAIT_POLL.min(deadline - now),
                None => WAIT_POLL,
            };
            self.host.sleep(pause);
        }
    }

    /// One reading of a wait: its answer where an end of what it waits on
    /// stands, none while one may still come, or the refusal saying why
    /// none will.
    fn waited(
        &self,
        place: &PlaceId,
        of: &WaitFor,
        recipient: &str,
        confirms: bool,
    ) -> Result<Option<Answer>, String> {
        let Some(held) = self.document(place) else {
            return Err(self.no_place(place));
        };
        let Some(key) = newest(&held, of)? else {
            let over = !matches!(held.phase, Phase::Live | Phase::Making { .. });
            if over {
                return Err(format!(
                    "the work of the place {place} is over, and {} has no end to answer",
                    what(of)
                ));
            }
            return Ok(None);
        };
        let mut owing = self.owing();
        let Some(end) = held.ends.iter().find(|end| end.of.key() == key) else {
            return Ok(None);
        };
        let mut delivered = false;
        // Only a delivery the store of the place's drive holds is handed
        // over; an end whose store holds none is answered owed with no key
        // (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
        if end.pending_to(&held.place, &owing, recipient) {
            if let Some(delivery) = end
                .delivery(&held.place, &owing)
                .map(|delivery| delivery.key.clone())
            {
                let now = self.host.now();
                match self
                    .hand_over(&[delivery], recipient, DeliveredBy::Wait, now, confirms)
                    .pop()
                {
                    Some(Ok(handed)) => delivered = handed,
                    Some(Err(why)) => return Err(why),
                    None => {}
                }
                owing = self.owing();
            }
        }
        let status = EndStatus::of(end, &held.place, &owing);
        let left_owed = match &status.delivery {
            Some(key)
                if confirms
                    && delivered
                    && !status
                        .confirmed
                        .iter()
                        .any(|confirmed| confirmed.recipient == recipient) =>
            {
                vec![key.clone()]
            }
            _ => vec![],
        };
        Ok(Some(Answer::Waited {
            place: place.clone(),
            recipient: recipient.into(),
            end: Some(status),
            delivered,
            left_owed,
        }))
    }

    /// The document a wait reads for the place: of those its name reads,
    /// its live one, else the newest kept for its pending ends once it was
    /// tidied (flume-keeps-only-the-live-state-of-its-places).
    fn document(&self, place: &PlaceId) -> Option<SharedState> {
        self.documents_of(place)
            .into_iter()
            .max_by_key(|held| match held.phase {
                Phase::Tidied { at, .. } => at,
                _ => Seconds::MAX,
            })
    }

    /// Collects every end pending for `recipient` of every place on the
    /// host, or, where `place` names one, of the documents status reads
    /// under its name alone, each recorded delivered by the inbox in the
    /// write that reads it, and gives every place of those that waits on
    /// its caller and on `recipient`, marking nothing for it; refused,
    /// marking nothing, where no document stands under the name. An act
    /// on places, so while no caller keeps watch it settles every place
    /// first; a name's documents are read before that settle, so it
    /// collects what the name read and nothing a settle tidied since, a
    /// document it removed giving nothing. A store it could not read is
    /// named with why, and so is each delivery it read and could not hand
    /// over
    /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    pub fn inbox(&self, recipient: &str, place: Option<&PlaceId>, confirms: bool) -> Answer {
        self.inbox_by(recipient, place, DeliveredBy::Inbox, confirms)
    }

    /// The inbox, each end it gives handed over `by` its way, and
    /// confirmed on receipt where `confirms`
    /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    fn inbox_by(
        &self,
        recipient: &str,
        place: Option<&PlaceId>,
        by: DeliveredBy,
        confirms: bool,
    ) -> Answer {
        let named: Option<Vec<PlaceId>> = match place {
            Some(id) => {
                let named: Vec<PlaceId> = self
                    .documents_of(id)
                    .into_iter()
                    .map(|held| held.place.id.clone())
                    .collect();
                if named.is_empty() {
                    return Answer::refused(self.no_place(id));
                }
                Some(named)
            }
            None => None,
        };
        self.settle_attended();
        let documents: Vec<SharedState> = match named {
            Some(ids) => ids
                .iter()
                .filter_map(|id| self.store.read(id))
                .map(|read| read.state)
                .collect(),
            None => self
                .store
                .read_every()
                .into_iter()
                .map(|read| read.state)
                .collect(),
        };
        let owing = self.owing();
        let mut waiting = vec![];
        let mut pending: Vec<(&HeldState, &EndHeld, Option<String>)> = vec![];
        for held in &documents {
            waiting.extend(waits_on(held, recipient));
            for end in &held.ends {
                if !end.pending_to(&held.place, &owing, recipient) {
                    continue;
                }
                // An end whose store holds no delivery of it, as one of a
                // store that speaks no version of deliveries or cannot be
                // read, is given owed with no key and handed nothing
                // (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
                let delivery = end
                    .delivery(&held.place, &owing)
                    .map(|delivery| delivery.key.clone());
                pending.push((held, end, delivery));
            }
        }
        let owed_messages = match place {
            Some(_) => vec![],
            None => Self::messages_owed(&owing, recipient),
        };
        // The ends and the messages are handed over in one write, which
        // confirms on receipt the run they make from the recipient's
        // position
        // (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
        let keys: Vec<String> = pending
            .iter()
            .filter_map(|(_, _, key)| key.clone())
            .chain(
                owed_messages
                    .iter()
                    .map(|(delivery, _)| delivery.key.clone()),
            )
            .collect();
        let mut handed = if keys.is_empty() {
            vec![]
        } else {
            self.hand_over(&keys, recipient, by, self.host.now(), confirms)
        };
        let keyed = pending.iter().filter(|(_, _, key)| key.is_some()).count();
        let handed_messages = handed.split_off(keyed.min(handed.len()));
        let mut handed_ends = handed.into_iter();
        let owing_before = owing.clone();
        let owing = if keys.is_empty() { owing } else { self.owing() };
        let expired_before: Vec<bool> = pending
            .iter()
            .map(|(held, end, _)| {
                end.delivery(&held.place, &owing_before)
                    .is_some_and(|delivery| {
                        delivery
                            .owed
                            .iter()
                            .any(|owed| owed.recipient == recipient && owed.expired)
                    })
            })
            .collect();
        let mut ends = vec![];
        let mut not_handed: Vec<NotHanded> = vec![];
        for ((held, end, key), expired) in pending.into_iter().zip(expired_before) {
            if let Some(key) = key {
                match handed_ends.next() {
                    Some(Ok(true)) => {}
                    Some(Ok(false)) | None => continue,
                    Some(Err(why)) => {
                        self.log(&format!(
                            "an end of {} was not handed to {recipient} by the inbox: {why}",
                            held.place.id
                        ));
                        not_handed.push(NotHanded::of(key, &why));
                        continue;
                    }
                }
            }
            let place = &held.place;
            let status = EndStatus::of(end, place, &owing);
            let confirmed = status
                .confirmed
                .iter()
                .any(|confirmed| confirmed.recipient == recipient);
            ends.push(Collected {
                place: PlaceId::new(place.location.clone()),
                kind: place.kind.name.clone(),
                name: place.name.clone(),
                end: status,
                confirmed,
                expired,
            });
        }
        let mut messages = vec![];
        for ((delivery, expired), handed) in owed_messages.into_iter().zip(handed_messages) {
            match handed {
                Ok(true) => {}
                Ok(false) => continue,
                Err(why) => {
                    self.log(&format!(
                        "the message {} was not handed to {recipient} by the inbox: {why}",
                        delivery.key
                    ));
                    not_handed.push(NotHanded::of(delivery.key, &why));
                    continue;
                }
            }
            messages.push(self.collected_message(delivery, expired, recipient, &owing));
        }
        let mut left_owed: Vec<(usize, String)> = vec![];
        if confirms {
            let number = |key: &str| {
                owing
                    .order
                    .iter()
                    .position(|held| held == key)
                    .unwrap_or(usize::MAX)
            };
            for collected in ends.iter().filter(|collected| !collected.confirmed) {
                if let Some(key) = &collected.end.delivery {
                    left_owed.push((number(key), key.clone()));
                }
            }
            for message in messages.iter().filter(|message| !message.confirmed) {
                left_owed.push((number(&message.key), message.key.clone()));
            }
            left_owed.sort();
        }
        Answer::Inbox {
            recipient: recipient.into(),
            ends,
            waiting,
            messages,
            left_owed: left_owed.into_iter().map(|(_, key)| key).collect(),
            not_handed,
            cannot_read: stores_unread(&[&owing_before, &owing]),
        }
    }
}

impl NotHanded {
    /// The delivery under `key` with `why` its hand-over was refused, less
    /// the key the refusal begins with.
    fn of(key: String, why: &str) -> NotHanded {
        let why = why
            .strip_prefix(key.as_str())
            .and_then(|why| why.strip_prefix(": "))
            .unwrap_or(why)
            .to_string();
        NotHanded { key, why }
    }
}

/// Each store that any of `readings` could not read, once, with why as the
/// first of them gives it: the list of the drives first, then by drive.
fn stores_unread(readings: &[&Owing]) -> Vec<StoreUnread> {
    let mut unread: BTreeMap<Option<String>, String> = BTreeMap::new();
    for reading in readings {
        let drives = reading.drives_unread.iter().map(|why| (None, why));
        let stores = reading
            .unread
            .iter()
            .map(|(drive, why)| (Some(drive.clone()), why));
        for (drive, why) in drives.chain(stores) {
            unread.entry(drive).or_insert_with(|| why.clone());
        }
    }
    unread
        .into_iter()
        .map(|(drive, why)| StoreUnread { drive, why })
        .collect()
}

impl Engine {
    /// The read past a position of `recipient`, a reader that keeps its
    /// own, in the store of `drive`, which may be left out on a host that
    /// serves one drive: every delivery of that store naming it whose
    /// number lies past `after`, in order, through weir's `read_after` over
    /// one reading of the store's delivery events, each with its number,
    /// its key and its message, and an end whole while a document of its
    /// place stands; and the number of the store's last event read. It
    /// settles nothing and writes nothing: no hand-over, no position, no
    /// confirm. With no drive named on a host that serves more than one,
    /// it is refused naming `--drive` and each drive
    /// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
    /// a-reader-keeps-its-own-position).
    pub fn read_after(&self, recipient: &str, drive: Option<&str>, after: u64) -> Answer {
        let drive = match self.reader_drive(drive) {
            Ok(drive) => drive,
            Err(why) => return Answer::refused(why),
        };
        let store = match self.read_store(&drive) {
            Ok(store) => store,
            Err(why) => return Answer::refused(why),
        };
        let read = match weir_delivery::read_after(store.settled(), after, Some(recipient)) {
            Ok(read) => read,
            Err(refusal) => {
                return Answer::refused(format!(
                    "the deliveries of the drive {drive}'s store were not read past {after} for \
                     {recipient}: {refusal}"
                ))
            }
        };
        let owing = self.owing();
        let documents: Vec<SharedState> = self
            .store
            .read_every()
            .into_iter()
            .map(|read| read.state)
            .collect();
        let end_of = |key: &str| {
            documents.iter().find_map(|held| {
                let end = held
                    .ends
                    .iter()
                    .find(|end| held.place.delivery_key(&end.of).as_deref() == Some(key))?;
                Some(EndRead {
                    place: PlaceId::new(held.place.location.clone()),
                    kind: held.place.kind.name.clone(),
                    name: held.place.name.clone(),
                    drive: drive.clone(),
                    end: EndStatus::of(end, &held.place, &owing),
                })
            })
        };
        let deliveries = read
            .deliveries
            .iter()
            .map(|numbered| {
                let key = numbered.event.key().to_string();
                DeliveryRead {
                    drive: drive.clone(),
                    number: numbered.number.get(),
                    message: crate::message::shown(&key, &numbered.event.message().to_string()),
                    end: end_of(&key),
                    key,
                }
            })
            .collect();
        Answer::ReadAfter {
            recipient: recipient.into(),
            drive,
            after,
            deliveries,
            last: read.last,
        }
    }

    /// The drive whose store a read past a reader's own position reads:
    /// `drive` where the reader names one, else the host's one drive; why
    /// where it names none on a host that serves more than one, naming
    /// `--drive` and each drive, or where the drives cannot be read
    /// (a-reader-keeps-its-own-position).
    pub(crate) fn reader_drive(&self, drive: Option<&str>) -> Result<String, String> {
        self.one_drive(drive, "--after reads past a position in one drive's store")
    }

    /// `drive` where the caller names one, else the host's one drive; where
    /// it names none on a host that serves more than one, a refusal of
    /// `what`, which needs one drive's store, naming `--drive` and each
    /// drive, and why where the drives cannot be read.
    pub(crate) fn one_drive(&self, drive: Option<&str>, what: &str) -> Result<String, String> {
        if let Some(drive) = drive {
            return Ok(drive.to_string());
        }
        let drives = self.drives.drives()?;
        match drives.as_slice() {
            [drive] => Ok(drive.clone()),
            _ => Err(format!(
                "{what}, and this host serves {}: name one with --drive",
                crate::answer::and_list(&drives)
            )),
        }
    }

    /// The inbox run as the calling session the terminal names, never as
    /// the caller's environment's recipient or a role's run's address, so a
    /// person's session never takes a role's ends. None where no terminal
    /// the host binds names one, as under the printed command.
    pub fn session_inbox(&self) -> Result<Option<Answer>, String> {
        let session = self.caller_session()?;
        Ok(session.map(|session| self.inbox_by(&session, None, DeliveredBy::SessionStart, true)))
    }
}

/// The words a session flume did not start is given at its start, as its
/// added context, from the inbox it ran there: each end the inbox
/// collected, and each place that waits on the session with the
/// question, its key, its agent kept open and until when, and the two
/// ways on: answer it with the key, by a retry or, while its agent is kept
/// open, a message; or leave it to the answerer
/// behind its stream at its stall; and, beside those, each delivery it
/// could not hand over and each store it could not read. None where the
/// inbox gives nothing, a store unread or not, as where flume does not
/// answer
/// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
pub fn session_words(answer: &Answer) -> Option<String> {
    let Answer::Inbox {
        recipient,
        ends,
        waiting,
        messages,
        not_handed,
        cannot_read,
        ..
    } = answer
    else {
        return None;
    };
    if ends.is_empty() && waiting.is_empty() && messages.is_empty() && not_handed.is_empty() {
        return None;
    }
    let mut lines = vec![format!(
        "flume, at this session's start: what waits on it, {recipient}, from `flume inbox`."
    )];
    if !ends.is_empty() {
        lines.push(String::new());
        lines.push("Ends delivered to this session now:".into());
        for collected in ends {
            let short = format!("{}--{}", collected.kind, collected.name);
            lines.push(format!(
                "- {short} {} [{}]; read: flume status {short}",
                end_words(&collected.end.end.of),
                collected.end.key
            ));
        }
    }
    if !messages.is_empty() {
        lines.push(String::new());
        lines.push("Messages delivered to this session now:".into());
        for message in messages {
            let from = message.from.as_deref().unwrap_or("no one named");
            lines.push(format!(
                "- from {from} [{}]: {}",
                message.key, message.words
            ));
        }
    }
    let unread = unread_lines(recipient, not_handed, cannot_read);
    if !unread.is_empty() {
        lines.push(String::new());
        lines.extend(unread);
    }
    for place in waiting {
        lines.push(String::new());
        lines.extend(waiting_words(place));
    }
    Some(lines.join("\n"))
}

/// What an inbox for `recipient` says it could not give: a line for each
/// delivery it could not hand over, and one for each store it could not
/// read; none where it gave all that is owed
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
pub fn unread_lines(
    recipient: &str,
    not_handed: &[NotHanded],
    cannot_read: &[StoreUnread],
) -> Vec<String> {
    let left = not_handed.iter().map(|left| {
        format!(
            "not handed over, and owed to {recipient} still: [{}]: {}",
            left.key, left.why
        )
    });
    let unread = cannot_read.iter().map(|store| {
        format!(
            "more may be owed to {recipient} than this inbox gives: {}",
            store.why
        )
    });
    left.chain(unread).collect()
}

/// One waiting place in [`session_words`]: what it waits on and since
/// when, the question by its key, its agent kept open or let go, its hold,
/// and the ways on.
fn waiting_words(place: &WaitingPlace) -> Vec<String> {
    let short = format!("{}--{}", place.kind, place.name);
    let on = &place.waiting_on;
    let brief = place
        .brief
        .as_ref()
        .map(|brief| format!(" ({brief})"))
        .unwrap_or_default();
    let since = on
        .since
        .map(|since| format!(" since {since}"))
        .unwrap_or_default();
    let mut lines = vec![format!(
        "{short}{brief}, in the stream {}, waits on {}{since}.",
        place.stream,
        on.move_words()
    )];
    match &place.stop_short {
        Some(stop_short) => {
            let needs = match stop_short.needs {
                Some(StopKind::FoundWork) => "found work",
                _ => "needs an answer",
            };
            let role = stop_short
                .addressee
                .as_ref()
                .map(|addressee| format!(", {}", to_role(stop_short.needs, addressee)))
                .unwrap_or_default();
            lines.push(format!("Its stop-short {} {needs}{role}:", stop_short.key));
            let words = stop_short.words.as_deref().unwrap_or("(no words)");
            lines.extend(words.lines().map(|line| format!("  {line}")));
        }
        None => {
            if let Some(words) = &on.words {
                lines.push(format!("Its words: {words}"));
            }
        }
    }
    if let Some(until) = on.open_until {
        lines.push(format!(
            "Its agent is kept open for the answer until {until}."
        ));
    } else if let Some(closed) = &on.closed {
        lines.push(format!(
            "Its agent kept open for the answer was let go at {}; a retry starts a fresh agent with the question and the answer.",
            closed.at
        ));
    }
    lines.push("Ways on:".into());
    let answers = place
        .stop_short
        .as_ref()
        .filter(|_| on.why == Waits::Answer);
    match (answers, on.act, on.stage.as_deref()) {
        (Some(stop_short), _, Some(stage)) => {
            lines.push(format!(
                "- answer it, naming its key: flume retry {short} --stage {stage} --answers {} --words \"<answer>\"",
                stop_short.key
            ));
            if on.open_until.is_some() {
                lines.push(format!(
                    "  or, while its agent is kept open: flume message {short} --answers {} \"<answer>\"",
                    stop_short.key
                ));
            }
            if place.finishes {
                lines.push(format!(
                    "- where what stands is right as it is: flume finish {short}"
                ));
            }
        }
        (_, Act::Done, _) => lines.push(format!("- make the move: flume done {short}")),
        (_, Act::Finish, _) => lines.push(format!("- make the move: flume finish {short}")),
        (_, Act::Answer, _) => {
            lines.push("- make the move: answer the dialog in its agent's own pane".into());
        }
        (_, _, Some(stage)) => {
            lines.push(format!(
                "- make the move: flume retry {short} --stage {stage}"
            ));
        }
        (_, _, None) => {
            lines.push(format!("- make the move: flume retry {short} --submission"));
        }
    }
    lines.push("- leave it: once it stalls, the answerer behind its stream has it.".into());
    lines
}

/// The place `held` as the inbox gives it waiting on `recipient`: where it
/// waits on its caller, no take on its stop-short's answer holding, and
/// `recipient` is a recipient of it, was named by
/// the stop-short the move answers, or was given a stall of the move as the
/// answerer behind its stream; none otherwise
/// (the-answerer-behind-a-stream-gets-each-stall-of-its-places).
fn waits_on(held: &HeldState, recipient: &str) -> Option<WaitingPlace> {
    if crate::answer_takes::answer_take(held).is_some() {
        return None;
    }
    let on = &held.waiting.as_ref()?.on;
    let place = &held.place;
    let stop_short = stop_short_waited(held, on);
    let named = stop_short
        .as_ref()
        .and_then(|stop_short| stop_short.addressee.as_deref())
        == Some(recipient);
    // A stall of this move, not of one the place made before it: its
    // since is the move's.
    let answered = held.ends.iter().any(|end| {
        matches!(
            &end.of,
            EndOf::Stall { since, answerer: Some(answerer), .. }
                if answerer == recipient && on.since.is_none_or(|from| *since >= from)
        )
    });
    let reached = place.recipients.iter().any(|named| named == recipient);
    if !(reached || named || answered) {
        return None;
    }
    Some(WaitingPlace {
        place: PlaceId::new(place.location.clone()),
        kind: place.kind.name.clone(),
        name: place.name.clone(),
        stream: place.stream.name.clone(),
        brief: place.brief_line().map(str::to_string),
        waiting_on: on.clone(),
        finishes: stop_short.is_some()
            && on
                .stage
                .as_deref()
                .is_some_and(|stage| crate::ends::finishes(held, stage)),
        stop_short,
    })
}

/// The key of the newest end of what a wait waits on: of the stage's
/// current start since the last answer it took in its session, or of the
/// place's current submission, an earlier one's and a held branch's never
/// answering it, or that the place ended with nothing left to submit; none where it has
/// none yet, refused where
/// the place has no such stage or its kind does not land.
fn newest(held: &HeldState, of: &WaitFor) -> Result<Option<String>, String> {
    let place = &held.place.id;
    let ends = &held.ends;
    let found = match of {
        WaitFor::Stage(name) => {
            let Some(stage) = held.stages.iter().find(|stage| &stage.name == name) else {
                return Err(format!("the place {place} has no stage {name}"));
            };
            // An end of the current start read after the last answer it
            // took in its session: a wait after an answer never answers the
            // stop-short that answer answered.
            let (start, answered) = stage
                .start
                .as_ref()
                .map_or((stage.starts, 0), |start| (start.n, start.answered));
            ends.iter().rev().find(|end| {
                matches!(
                    &end.of,
                    EndOf::Stage { stage, start: n, answered: count, .. }
                        if stage == name && *n == start && *count == answered
                )
            })
        }
        WaitFor::Submission => {
            if !held.place.kind.lands {
                return Err(format!(
                    "the kind {} does not land, so the place {place} has no submission",
                    held.place.kind.name
                ));
            }
            let submit = held.submission.submits;
            ends.iter().rev().find(|end| match &end.of {
                EndOf::Submission {
                    submit: n, earlier, ..
                } => !earlier && *n == submit,
                EndOf::Nothing { .. } => true,
                _ => false,
            })
        }
    };
    Ok(found.map(|end| end.of.key()))
}

/// What a wait waits on, in words.
fn what(of: &WaitFor) -> String {
    match of {
        WaitFor::Stage(stage) => format!("its stage {stage}"),
        WaitFor::Submission => "its submission".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Defaults;
    use flume_fakes::*;
    use serde_json::{json, to_value};
    use std::sync::Arc;

    #[test]
    fn an_agents_default_recipient_is_its_places_address() {
        // message-delivery's "Each place's agent has an address": the
        // place `$FLUME_PLACE` names, after `$FLUME_RECIPIENT` and before
        // the terminal's session
        // (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
        let host = Arc::new(FakeHost::default());
        let terminal = Arc::new(FakeTerminal::new(host.clone()));
        terminal.set_session(Some("pane"));
        let local = Arc::new(FakeDriveStore::default());
        let drives = Arc::new(FakeDriveStores::with_local(local));
        let kept = crate::kept::Kept::new(FakeStore::default(), drives.clone(), host.clone());
        let store = Arc::new(kept);
        let engine = Engine::new(
            Arc::new(FakeResolver::new(Arc::new(FakeKinds::default()))),
            terminal,
            store.clone(),
            drives,
            Arc::new(FakeHistory::new(FakeGit::new())),
            host.clone(),
            Defaults {
                settings: Settings::default(),
                send_backs: 2,
            },
        );
        let place = |name: &str, token: &str, role: Option<&str>, lands: bool| {
            let mut place = crate::tests::record(Binding::default());
            place.id = PlaceId::new(format!("/r/places/fix--{name}"));
            place.location = place.id.0.clone();
            place.name = name.into();
            place.token = Some(token.into());
            // A kind that lands and has no stages is a base place's.
            place.kind.lands = lands;
            let held: HeldState = serde_json::from_value(json!({
                "place": to_value(&place).unwrap(),
                "phase": to_value(Phase::Live).unwrap(),
                "readiness": to_value(Readiness::default()).unwrap(),
                "stages": [],
                "current": null,
                "submission": to_value(SubmissionHeld::default()).unwrap(),
                "failures": [],
                "moves": [],
                "unsettled": [],
                "role": role,
            }))
            .unwrap();
            store.put(&place.id, held);
            place.id
        };
        let fix = place("one", "0a1b2c3d", None, false);
        let run = place("two", "0a1b2c3e", Some("east/ops"), false);
        let base = place("four", "0a1b2c3f", None, true);
        let gone = PlaceId::new("/r/places/fix--gone");
        let as_of = |here: Option<&PlaceId>| engine.recipient(here).unwrap();
        assert_eq!(as_of(Some(&fix)).unwrap(), "place/fix--one/0a1b2c3d");
        assert_eq!(as_of(Some(&run)).unwrap(), "east/ops");
        for here in [Some(&base), Some(&gone), None] {
            assert_eq!(as_of(here).unwrap(), "pane");
        }
        host.set_recipient(Some("ops"));
        for here in [Some(&fix), Some(&run), None] {
            assert_eq!(as_of(here).unwrap(), "ops");
        }
    }

    /// Who gives an answer is named as its event can hold it, with no path of
    /// the computer and no secret, and no such name refuses the answer.
    #[test]
    fn an_answers_giver_is_named_as_its_event_holds_it() {
        let host = Arc::new(FakeHost::default());
        let terminal = Arc::new(FakeTerminal::new(host.clone()));
        let pane = "term:w1:p2@0a1b2c3d";
        terminal.set_session(Some(pane));
        let engine = Engine::new(
            Arc::new(FakeResolver::new(Arc::new(FakeKinds::default()))),
            terminal,
            Arc::new(FakeStore::default()),
            Arc::new(FakeDriveStores::default()),
            Arc::new(FakeHistory::new(FakeGit::new())),
            host.clone(),
            Defaults {
                settings: Settings::default(),
                send_backs: 2,
            },
        );
        assert_eq!(engine.recipient(None), Ok(Some(pane.into())));
        assert_eq!(engine.giver(None).as_deref(), Some(pane));
        host.set_recipient(Some("ops"));
        assert_eq!(engine.giver(None).as_deref(), Some("ops"));
        let token = ["ghp_", "0123456789abcdefghijABCDEFGHIJ012345"].concat();
        for unfit in [
            "/Users/someone/ops",
            "ops at /Users/someone/ops",
            "two\nlines",
            &format!("ops with {token}"),
            &"o".repeat(201),
        ] {
            host.set_recipient(Some(unfit));
            let given = engine.giver(None).expect("a name");
            assert_ne!(given, unfit);
            assert!(Address::asked("the giver", &given).is_ok(), "{given}");
        }
    }

    #[test]
    fn a_sessions_words_hand_found_work_to_its_role() {
        // A place that waits on a stop-short that found work gives the role
        // it named as handed the words, not asked.
        let answer = Answer::Inbox {
            recipient: "east/ops".into(),
            ends: vec![],
            waiting: vec![WaitingPlace {
                place: PlaceId::new("/d/places/1/change--plan"),
                kind: "change".into(),
                name: "plan".into(),
                stream: "east".into(),
                brief: None,
                waiting_on: WaitingOn {
                    act: Act::Retry,
                    stage: Some("construct".into()),
                    why: Waits::Answer,
                    since: Some(100),
                    words: Some("The plan misreads the queue.".into()),
                    open_until: None,
                    closed: None,
                    cut_off_by: None,
                },
                stop_short: Some(StopShortWaited {
                    words: Some("The plan misreads the queue.".into()),
                    needs: Some(StopKind::FoundWork),
                    key: "stage/construct/1/ended-short".parse().unwrap(),
                    addressee: Some("east/ops".into()),
                }),
                finishes: false,
            }],
            messages: vec![],
            left_owed: vec![],
            not_handed: vec![],
            cannot_read: vec![],
        };
        let words = session_words(&answer).expect("the session's words");
        assert!(
            words.lines().any(|line| line
                == "Its stop-short stage/construct/1/ended-short found work, handed to east/ops:"),
            "{words}"
        );
        assert!(!words.contains("asking"), "{words}");
    }

    /// end-delivery's "A wait during a hold".
    #[test]
    fn a_wait_on_the_submission_passes_a_held_branch() {
        let mut held = crate::telemetry::tests::held();
        held.place.kind.lands = true;
        held.submission.submits = 1;
        let end = |of| EndHeld {
            of,
            read_at: 100,
            delivery_recorded: false,
            answer: None,
            claim: None,
        };
        held.ends = vec![end(EndOf::BranchHeld {
            branch: "main".into(),
            check: "root:format".into(),
            file: "src/lib.rs".into(),
            since: 90,
        })];
        assert_eq!(newest(&held, &WaitFor::Submission), Ok(None));
        held.ends.push(end(EndOf::Submission {
            submit: 1,
            verdict: Verdict::Landed {
                commit: flume_fakes::commit(9),
                place_removed: false,
                branch_removed: false,
            },
            earlier: false,
        }));
        held.ends.rotate_left(1);
        assert_eq!(
            newest(&held, &WaitFor::Submission),
            Ok(Some("submission 1 landed".into())),
            "the landing, though the held branch's end was read after it"
        );
    }

    /// end-delivery's "A wait on the submission waits on the last one".
    #[test]
    fn a_wait_on_the_submission_passes_an_earlier_ones_end() {
        let mut held = crate::telemetry::tests::held();
        held.place.kind.lands = true;
        // The end is told by the write that claims the next submit, whose
        // count still names the earlier one.
        let failed = |earlier| EndHeld {
            of: EndOf::Submission {
                submit: 1,
                verdict: Verdict::Failed {
                    words: "test x failed".into(),
                },
                earlier,
            },
            read_at: 100,
            delivery_recorded: false,
            answer: None,
            claim: None,
        };
        held.ends = vec![failed(true)];
        for submits in [1, 2] {
            held.submission.submits = submits;
            assert_eq!(newest(&held, &WaitFor::Submission), Ok(None), "{submits}");
        }
        held.submission.submits = 1;
        held.ends = vec![failed(false)];
        assert_eq!(
            newest(&held, &WaitFor::Submission),
            Ok(Some("submission 1 failed".into())),
            "the last one's own end"
        );
    }
}
