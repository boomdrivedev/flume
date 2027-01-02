//! A message to a role's address
//! (a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch).
//! A message's target is a role's address when it is `<stream>/<role>`,
//! each part a word and neither `.` nor `..`. Otherwise it is a place, as
//! every command names one. A message to an address that one source of
//! the host declares, with a run, a standing agent or carried, is
//! recorded at once through weir's `record` as a delivery of flume's store
//! of the host, `flume_host`, which belongs to no drive
//! (a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host,
//! a-hosts-own-bookkeeping-stays-apart-from-every-drive). Its
//! key is `message/<stream>/<role>/<token>`, its one reader is the
//! address, and its message is a first line naming who sent it and then
//! the words. It expires after `[host] ends_expire`. The act then wakes
//! the address's run, when its source gives it one and none is live or
//! waiting for room, as a settle's wake does. It answers at once, with no
//! bound: the message is pending until the address's session takes it
//! and confirms it
//! (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
//! The act refuses, naming why and recording nothing, an address that no
//! source declares or two declare, whose stream the host does not
//! declare, or whose entry is at fault. It refuses an answer's key with an
//! address the same way.

use crate::base::base_place;
use crate::deliveries::{
    is_owed, last_notice, next_notice, noticed_at, read_by, time, token, unread, AgentRead,
};
use crate::ends::{confirm_command, cut, NOTICE_BRIEF};
use crate::joined::SharedState;
use crate::open_sessions::waits_on_answer;
use crate::start::Starts;
use crate::{Answer, Answering, CollectedMessage, Engine, Found, Woke};
use crate::{
    MessageState, MessageWaits, MessageWaitsUntil, PendingMessage, StandingFound,
    UndeliveredMessage,
};
use flume_seams::*;
use weir_delivery::Recorded;

/// Whether `target` names a role's address, `<stream>/<role>` with each
/// part a word as an address's is and neither `.` nor `..`, and not a
/// place; `./east/planner` names a place's location.
pub fn names_an_address(target: &str) -> bool {
    is_address(target) && target.split('/').all(|part| part != "." && part != "..")
}

/// A message's delivery key: `message`, the address and the message's
/// token joined by `/`, which never begins as an end's does, since a
/// place's name always holds `--`.
pub fn message_key(address: &str, token: &str) -> String {
    format!("message/{address}/{token}")
}

/// Whether `key` is a message's delivery key.
pub fn is_message_key(key: &str) -> bool {
    key.starts_with("message/")
}

/// A message's words as a reader is shown them: a first line naming who sent
/// it, `<from> messages <address>:`, or `A message to <address>:` when the
/// sending command reads no one, then the words as given on the lines after
/// it.
pub fn message_words(address: &str, from: Option<&str>, words: &str) -> String {
    let first = match from {
        Some(from) => format!("{from} messages {address}:"),
        None => format!("A message to {address}:"),
    };
    format!("{first}\n{words}")
}

/// A message's words as its delivery holds them: who sent it on a first line,
/// `<from> messages:`, since a delivery has no field for the sender, or
/// `A message:`, then the words as given. The address stands in the
/// delivery's key and among its readers, and not here.
pub fn stored_words(from: Option<&str>, words: &str) -> String {
    match from {
        Some(from) => format!("{from}{SENDS}\n{words}"),
        None => format!("A message:\n{words}"),
    }
}

/// What follows the sender on a stored message's first line.
const SENDS: &str = " messages:";

/// The message that the delivery under `key` holds as `message`, as a reader
/// is shown it; an end's as it is recorded.
pub fn shown(key: &str, message: &str) -> String {
    let of = key.strip_prefix("message/");
    match of.and_then(|of| of.rsplit_once('/')) {
        Some((address, _)) => {
            let (from, words) = sent(message);
            message_words(address, from.as_deref(), &words)
        }
        None => message.to_string(),
    }
}

/// Who sent a message, when its first line names one, and its words, as
/// its delivery's message holds them.
pub fn sent(message: &str) -> (Option<String>, String) {
    let (first, words) = message.split_once('\n').unwrap_or((message, ""));
    let from = first.strip_suffix(SENDS).map(str::to_string);
    (from, words.to_string())
}

/// The sender a message of flume's own names.
pub(crate) const FLUME: &str = "flume";

/// The first line of a message's or a question's `words`, cut as a notice
/// cuts it.
pub(crate) fn first_line(words: &str) -> String {
    cut(words.lines().next().unwrap_or_default(), NOTICE_BRIEF)
}

/// Each message of `owing` unconfirmed at the address of a place's agent,
/// with that address, in the order they were recorded. An amendment's is none
/// of them: the store holds the amendment and who has it, and no one sent it.
pub(crate) fn left_at_places(owing: &Owing) -> impl Iterator<Item = (&str, &EndDelivery)> {
    owing
        .in_order()
        .filter(|delivery| is_message_key(&delivery.key))
        .filter(|delivery| crate::amendments::of_message(&delivery.key).is_none())
        .flat_map(|delivery| {
            delivery
                .readers
                .iter()
                .filter(|reader| place_of(reader).is_some() && is_owed(delivery, reader))
                .map(move |reader| (reader.as_str(), delivery))
        })
}

/// Whether a place of `every` whose work is not over has its agent at
/// `address`.
pub(crate) fn stands_at(every: &[SharedState], address: &str) -> bool {
    every
        .iter()
        .filter(|held| matches!(held.phase, Phase::Making { .. } | Phase::Live))
        .any(|held| Engine::address_of(held).as_deref() == Some(address))
}

/// How the place whose agent had `address` ended, in words: from its
/// document where one stands, and otherwise from the key of the end that
/// the log keeps of it.
fn how_ended(every: &[SharedState], owing: &Owing, address: &str) -> &'static str {
    let word = |over: &Over| match over {
        Over::Landed { .. } => "landed",
        Over::Dropped => "was dropped",
        Over::Done => "was done",
    };
    let held = every
        .iter()
        .filter(|held| held.place.address().as_deref() == Some(address))
        .find_map(|held| match &held.phase {
            Phase::Over { over, .. } | Phase::Gone { over, .. } | Phase::Tidied { over, .. } => {
                Some(word(over))
            }
            _ => None,
        });
    if let Some(held) = held {
        return held;
    }
    let of = address.strip_prefix("place/").unwrap_or(address);
    let ended = |end: &str| {
        owing
            .deliveries
            .keys()
            .filter_map(|key| key.strip_prefix(of)?.strip_prefix('/'))
            .any(|key| key == end || (key.starts_with("submission/") && key.ends_with(end)))
    };
    if ended("over/dropped") {
        "was dropped"
    } else if ended("over/done") {
        "was done"
    } else if ended("/landed") {
        "landed"
    } else {
        "ended"
    }
}

impl Engine {
    /// The address of the agent of the place `held`: the role's alone,
    /// where the place is a role's, so what waits for the role is in one
    /// inbox, and otherwise the place's own, which the token its launch
    /// drew keeps apart from every other launch of its name; none for a
    /// base place, which runs no agent
    /// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
    pub(crate) fn address_of(held: &HeldState) -> Option<String> {
        if held.role.is_some() {
            return held.role.clone();
        }
        if base_place(&held.place.kind) {
            return None;
        }
        held.place.address()
    }

    /// The address of the agent of the place that `here` names, as
    /// [`Engine::address_of`] gives it, with whether it is a role's: what
    /// a command that runs in the place acts as; none where no place
    /// stands there.
    pub(crate) fn address_here(&self, here: Option<&PlaceId>) -> Option<(String, bool)> {
        let held = self.store.read(here?)?.state;
        if matches!(held.phase, Phase::Tidied { .. }) {
            return None;
        }
        Some((Self::address_of(&held)?, held.role.is_some()))
    }

    /// Every message owed to `recipient` as `owing` reads the stores'
    /// deliveries, in the order they were recorded, each with whether it
    /// is expired for it.
    pub(crate) fn messages_owed(owing: &Owing, recipient: &str) -> Vec<(EndDelivery, bool)> {
        owing
            .in_order()
            .filter(|delivery| is_message_key(&delivery.key))
            .filter_map(|delivery| {
                let owed = delivery
                    .owed
                    .iter()
                    .find(|owed| owed.recipient == recipient)?;
                Some((delivery.clone(), owed.expired))
            })
            .collect()
    }

    /// When the last notice that covered `delivery` was posted to
    /// `recipient`: the host's time of it while the delivery is unread, and
    /// otherwise its hand-over by `notice`, as the log holds it; none where
    /// no notice covered it.
    pub(crate) fn last_noticed(
        &self,
        delivery: &EndDelivery,
        recipient: &str,
        owing: &Owing,
    ) -> Option<Seconds> {
        let first = noticed_at(delivery, recipient)?;
        if !is_owed(delivery, recipient) || read_by(delivery, recipient).is_some() {
            return Some(first);
        }
        let times = self.notice_times(recipient);
        last_notice(&unread(owing, recipient), recipient, times.as_ref())
            .map(|last| last.at)
            .or(Some(first))
    }

    /// Each message at `address`, in the order recorded, the confirmed
    /// among them, as status gives it, where `held` is the place whose
    /// agent has the address and `standing` what a terminal found of a
    /// standing agent there. `agent` is what was read of that place's agent,
    /// which is read now where it is none
    /// (a-message-reaches-its-agent-or-waits-and-never-answers-its-question).
    pub(crate) fn messages_at(
        &self,
        address: &str,
        held: Option<&HeldState>,
        agent: Option<AgentRead>,
        standing: Option<&StandingFound>,
        owing: &Owing,
    ) -> Vec<PendingMessage> {
        let mut waits = None;
        owing
            .in_order()
            .filter(|delivery| is_message_key(&delivery.key))
            .filter(|delivery| delivery.readers.iter().any(|reader| reader == address))
            .map(|delivery| {
                let (from, words) = sent(&delivery.message);
                let confirmed = delivery
                    .confirmed
                    .iter()
                    .find(|confirmed| confirmed.recipient == address);
                let read = read_by(delivery, address).cloned();
                let first = noticed_at(delivery, address)
                    .into_iter()
                    .chain(read.as_ref().map(|read| read.at))
                    .min();
                let (state, since) = match (confirmed, first) {
                    (Some(confirmed), _) => (MessageState::Confirmed, confirmed.at),
                    (None, Some(first)) => (MessageState::Noticed, first),
                    (None, None) => (MessageState::Waiting, delivery.recorded_at),
                };
                PendingMessage {
                    key: delivery.key.clone(),
                    from,
                    at: delivery.recorded_at,
                    line: words.lines().next().unwrap_or_default().to_string(),
                    handovers: delivery
                        .handovers
                        .iter()
                        .filter(|handover| handover.recipient == address)
                        .cloned()
                        .collect(),
                    expired: delivery
                        .owed
                        .iter()
                        .any(|owed| owed.recipient == address && owed.expired),
                    state,
                    since,
                    noticed_at: self.last_noticed(delivery, address, owing),
                    read,
                    waits: (state == MessageState::Waiting).then(|| {
                        *waits.get_or_insert_with(|| {
                            self.message_waits(address, held, agent, standing, owing)
                        })
                    }),
                    waits_until: (state != MessageState::Confirmed)
                        .then_some(MessageWaitsUntil::Confirmed),
                }
            })
            .collect()
    }

    /// What a message at `address` that no notice covered waits on now, as
    /// a settle reads the same: `held` the place whose agent has the
    /// address, `agent` what was read of its agent, and `standing` what a
    /// terminal found of a standing agent there.
    fn message_waits(
        &self,
        address: &str,
        held: Option<&HeldState>,
        agent: Option<AgentRead>,
        standing: Option<&StandingFound>,
        owing: &Owing,
    ) -> MessageWaits {
        let unread = unread(owing, address);
        let last = last_notice(&unread, address, self.notice_times(address).as_ref());
        let next = last
            .as_ref()
            .map(|last| next_notice(&unread, address, last))
            .filter(|at| *at > self.host.now());
        let by_agent = |waits: bool, asks: bool| match (asks, waits) {
            (true, _) => MessageWaits::Question,
            (_, true) => MessageWaits::NextSettle,
            _ => MessageWaits::Work,
        };
        if let Some(found) = standing {
            return match (found, next) {
                (_, Some(at)) => MessageWaits::NextNotice { at },
                (StandingFound::One { state, .. }, None) => {
                    by_agent(*state == AgentState::Waiting, *state == AgentState::Asking)
                }
                _ => MessageWaits::NextSession,
            };
        }
        let Some(held) = held else {
            return MessageWaits::NextSession;
        };
        if waits_on_answer(held).is_some() {
            return MessageWaits::Answer;
        }
        let Some((index, start)) = held.live_start() else {
            return MessageWaits::NextSession;
        };
        if start.prompt.received_at.is_none() {
            return MessageWaits::Prompt;
        }
        let channel = self
            .agent(&start.program)
            .is_some_and(|agent| agent.parts().builds(Part::Notice));
        if !channel && held.declared(index).talk() {
            return MessageWaits::NextSession;
        }
        if let Some(at) = next {
            return MessageWaits::NextNotice { at };
        }
        // A first notice goes through a channel whatever the agent does,
        // and a repeat to one that ended a turn since the last.
        if channel && last.is_none() {
            return MessageWaits::NextSettle;
        }
        let read = agent.unwrap_or_else(|| self.agent_read(&held.place.id, start));
        let turned = channel && last.is_some_and(|last| last.turn_ended.is_some());
        by_agent(read.waits || turned, read.asks)
    }

    /// Each message unconfirmed at the address of a place that no document
    /// of `every` holds with its work not over, as `owing` reads the log
    /// (flumes-store-keeps-each-place-after-its-document-goes).
    pub(crate) fn undelivered(every: &[SharedState], owing: &Owing) -> Vec<UndeliveredMessage> {
        left_at_places(owing)
            .filter(|(address, _)| !stands_at(every, address))
            .map(|(address, delivery)| {
                let (from, words) = sent(&delivery.message);
                let token = delivery.key.rsplit('/').next().unwrap_or_default();
                UndeliveredMessage {
                    address: address.to_string(),
                    key: delivery.key.clone(),
                    told: from.as_deref().is_some_and(|from| {
                        owing.deliveries.contains_key(&message_key(from, token))
                    }),
                    from,
                    at: delivery.recorded_at,
                    line: words.lines().next().unwrap_or_default().to_string(),
                    expired: delivery
                        .owed
                        .iter()
                        .any(|owed| owed.recipient == address && owed.expired),
                    confirm: confirm_command(address, &[&delivery.key]),
                }
            })
            .collect()
    }

    /// The message `delivery` as an inbox collected it for `recipient`,
    /// confirmed when `owing`, read after the inbox's write, has the
    /// recipient's position at or past it.
    pub(crate) fn collected_message(
        &self,
        delivery: EndDelivery,
        expired: bool,
        recipient: &str,
        owing: &Owing,
    ) -> CollectedMessage {
        let confirmed = owing.deliveries.get(&delivery.key).is_some_and(|after| {
            after
                .confirmed
                .iter()
                .any(|confirmed| confirmed.recipient == recipient)
        });
        let (from, words) = sent(&delivery.message);
        let words = self.whole_words(recipient, &delivery.key, words);
        CollectedMessage {
            drive: delivery.drive,
            key: delivery.key,
            address: recipient.into(),
            from,
            at: delivery.recorded_at,
            words,
            confirmed,
            expired,
        }
    }

    /// Messages the role's address `address` `words`, from the recipient
    /// `answering` names as the sending command's: refused, recording
    /// nothing, with a key, or for an address no source of the
    /// host can take; otherwise recorded as a delivery at the address,
    /// its run woken where its source gives it one and none stands, and
    /// answered at once with the delivery's key, the address and what the
    /// act found of it.
    pub fn message_address(&self, address: &str, words: &str, answering: &Answering) -> Answer {
        let what = format!("the message to {address}");
        if let Some(refused) = self.refused_secret(&what, [words]) {
            return refused;
        }
        if let Some(key) = &answering.key {
            return Answer::refused(format!(
                "{address} is a role's address, and an answer naming {key} goes to the place that \
                 asked it: message that place with --answers; nothing was recorded"
            ));
        }
        self.settle_attended();
        let roles = self.host.roles();
        let entry = match roles.declared(address) {
            Ok(entry) => entry,
            Err(why) => {
                return Answer::refused(format!(
                    "{address} takes no message: {why}; nothing was recorded"
                ))
            }
        };
        let key = match self.record_message(address, answering.by.as_deref(), words) {
            Ok(key) => key,
            Err(why) => return Answer::refused(why),
        };
        let (found, run, why) = match entry {
            RoleEntry::Run(_) => match self.wake_address(address, &roles) {
                Ok((woke, held)) => (
                    match woke {
                        Woke::Launched => Found::Woken,
                        Woke::Live => Found::Live,
                        Woke::Waiting => Found::Waiting,
                    },
                    Some(held.place.id),
                    None,
                ),
                Err(why) => (Found::Unwoken, None, Some(why)),
            },
            RoleEntry::Standing(_) => (Found::Standing, None, None),
            RoleEntry::Carried(_) => (Found::Carried, None, None),
        };
        // A session that waits takes its batch now, the message among it
        // (a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch).
        let found = match found {
            Found::Live | Found::Standing => {
                self.hand_batch_to(address);
                let handed = self.owing().deliveries.get(&key).is_some_and(|delivery| {
                    delivery
                        .handovers
                        .iter()
                        .any(|handover| handover.recipient == address)
                });
                if handed {
                    Found::Handed
                } else {
                    found
                }
            }
            found => found,
        };
        Answer::Messaged {
            key,
            address: address.into(),
            found,
            run,
            why,
        }
    }

    /// The settle's wake for messages: each role's address a message is
    /// pending for that it has not read is woken where its source
    /// gives it a run and none is live or waiting for room, as an end's
    /// address is. One that its source gives a standing agent or declares
    /// carried, or that no source declares, is passed over.
    pub(crate) fn wake_for_messages(&self) {
        let owing = self.owing();
        let mut addresses: Vec<String> = vec![];
        for delivery in owing.deliveries.values() {
            if !is_message_key(&delivery.key) {
                continue;
            }
            for owed in &delivery.owed {
                let read = read_by(delivery, &owed.recipient).is_some();
                if !read && !addresses.contains(&owed.recipient) {
                    addresses.push(owed.recipient.clone());
                }
            }
        }
        if addresses.is_empty() {
            return;
        }
        let roles = self.host.roles();
        for address in addresses {
            let runs = matches!(roles.declared(&address), Ok(RoleEntry::Run(_)));
            if runs && self.wakes_now(&address) {
                if let Err(why) = self.wake_address(&address, &roles) {
                    self.log(&format!(
                        "{address}, a message pending for it, was not woken: {why}"
                    ));
                }
            }
        }
    }

    /// Tells the sender of each message unconfirmed at the address of a
    /// place that ended, once: a message to it from `flume`, naming the
    /// place, how it ended and the message's first line and key, under the
    /// message's own token, so however many settles read it one is
    /// recorded. One that names no sender, that flume sent, or whose
    /// sender's own place ended tells no one, and flume's log says so once.
    /// Nothing is read of it while a store or a place could not be, since a
    /// place not read would seem to have ended
    /// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
    pub(crate) fn tell_senders(&self) {
        let owing = self.owing();
        if !left_at_places(&owing).any(|_| true) || !owing.unread.is_empty() {
            return;
        }
        // A message at a place whose work is not over waits for its agent, so
        // only one at a place that memory does not hold so has every place read.
        if left_at_places(&owing).all(|(address, _)| self.known_at(address)) {
            return;
        }
        let every = self.every_held();
        for (address, delivery) in left_at_places(&owing) {
            if stands_at(&every, address) {
                continue;
            }
            self.forget_notices(address);
            let token = delivery.key.rsplit('/').next().unwrap_or_default();
            let (from, words) = sent(&delivery.message);
            let untold = match from.as_deref() {
                None => Some("it names no sender".to_string()),
                Some(FLUME) => Some("flume sent it".to_string()),
                Some(from) if place_of(from).is_some() && !stands_at(&every, from) => {
                    Some(format!("its sender's place ended too: {from}"))
                }
                Some(_) => None,
            };
            if let Some(why) = untold {
                if self.reading.says_once(&delivery.key) {
                    self.log(&format!(
                        "the message {} waits at a place that ended, and no one is told: {why}",
                        delivery.key
                    ));
                }
                continue;
            }
            let from = from.unwrap_or_default();
            let key = message_key(&from, token);
            if owing.deliveries.contains_key(&key) {
                continue;
            }
            let (short, _) = place_of(address).unwrap_or((address, ""));
            let told = format!(
                "{short} {} before its agent confirmed your message \"{}\" [{}].",
                how_ended(&every, &owing, address),
                first_line(&words),
                delivery.key
            );
            if let Err(why) = self.record_under(key, &from, Some(FLUME), &told) {
                self.log(&why);
            }
        }
    }

    /// Records, through weir's `record`, the message `words` to `address`
    /// from `from` as a delivery of flume's store of the host,
    /// `flume_host`: under a key of its own token, its one reader the
    /// address, expiring the host's span after now, committed there and
    /// numbered by that store's settled order. It answers its key, or why
    /// it was not recorded, as where the store of the host speaks no
    /// version of deliveries or refuses it. flume's log names the delivery
    /// recorded, its store, its number, its reader and its expiry
    /// (a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host,
    /// a-delivery-is-recorded-once-per-key-and-never-changes).
    pub(crate) fn record_message(
        &self,
        address: &str,
        from: Option<&str>,
        words: &str,
    ) -> Result<String, String> {
        let key = self.new_message_key(address)?;
        self.record_under(key, address, from, words)
    }

    /// A key that no message holds, for one to `address`.
    pub(crate) fn new_message_key(&self, address: &str) -> Result<String, String> {
        let refused = |why: &str| format!("the message to {address} was not recorded: {why}");
        // A token another message holds is drawn again, so two messages
        // never share a key
        // (a-second-record-under-a-held-key-returns-the-delivery-that-stands).
        loop {
            let key = message_key(address, &token(&self.host.secret()));
            if !self
                .read_store(HOST_STORE)
                .map_err(|why| refused(&why))?
                .holds(&key)
            {
                return Ok(key);
            }
        }
    }

    /// Records the message `words` to `address` from `from` under `key`, as
    /// [`Engine::record_message`] does under a key it draws; a key the
    /// store holds records nothing again.
    pub(crate) fn record_under(
        &self,
        key: String,
        address: &str,
        from: Option<&str>,
        words: &str,
    ) -> Result<String, String> {
        let refused = |why: &str| format!("the message to {address} was not recorded: {why}");
        let host = self.drives.store(HOST_STORE);
        if !host.speaks(DELIVERIES) {
            return Err(refused(&format!(
                "flume's store of the host, {}, speaks no version of flume's store that holds a \
                 delivery",
                host.id()
            )));
        }
        let store = self.read_store(HOST_STORE).map_err(|why| refused(&why))?;
        let message = stored_words(from, words);
        let at = time(self.host.now());
        match weir_delivery::record(
            &store.events,
            &key,
            &message,
            &[address],
            &at,
            self.host.ends_expire(),
        ) {
            Ok(Recorded::Add(delivery)) => {
                self.commit_deliveries(HOST_STORE, &[delivery.into()])
                    .map_err(|why| refused(&why))?;
                self.log_recorded(HOST_STORE, "a message", std::slice::from_ref(&key));
                Ok(key)
            }
            Ok(Recorded::Held { .. }) => Ok(key),
            Err(refusal) => Err(refused(&refusal.to_string())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_address_and_a_place() {
        assert!(names_an_address("east/planner"));
        assert!(!names_an_address("./east/planner"));
        assert!(!names_an_address("../planner"));
        assert!(!names_an_address("east/.."));
        assert!(!names_an_address("fix--one"));
        assert!(!names_an_address("/r/places/fix--one"));
    }

    #[test]
    fn a_message_names_who_sent_it() {
        assert_eq!(
            message_words("east/planner", Some("ops"), "the nightly job failed"),
            "ops messages east/planner:\nthe nightly job failed"
        );
        assert_eq!(
            message_words("east/planner", None, "look"),
            "A message to east/planner:\nlook"
        );
        assert_eq!(
            message_key("east/planner", "0a1b2c3d"),
            "message/east/planner/0a1b2c3d"
        );
        assert!(is_message_key("message/east/planner/0a1b2c3d"));
        let stored = stored_words(Some("ops"), "the nightly job failed\nand more");
        assert!(!stored.contains("east/planner"), "{stored}");
        assert_eq!(
            shown("message/east/planner/0a1b2c3d", &stored),
            "ops messages east/planner:\nthe nightly job failed\nand more"
        );
        assert_eq!(
            shown("message/east/planner/0a1b2c3d", &stored_words(None, "look")),
            "A message to east/planner:\nlook"
        );
        let end = "flume: fix--one code delivered";
        assert_eq!(shown("fix--one/0a1b2c3d/over/done", end), end);
        assert_eq!(
            sent(&stored),
            (
                Some("ops".to_string()),
                "the nightly job failed\nand more".to_string()
            )
        );
        assert_eq!(sent("A message:\nlook"), (None, "look".to_string()));
        assert!(!is_message_key("fix--one/0a1b2c3d/stage/code/1/delivered"));
    }
}
