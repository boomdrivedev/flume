//! flume's deliveries as events of its stores: each delivery of an end or
//! a message, each hand-over, each confirm and each known name is one of
//! weir's events, which flume commits as version 4's. Those of an end are
//! in the store of the drive of its place. A message to an agent or a role
//! is a delivery of flume's store of the host, never of a drive's. A
//! delivery's number is its place in its store's settled order, and a
//! recipient holds one position in each store. The host keeps no document of deliveries
//! (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it,
//! a-reader-keeps-its-own-position). weir's crate spells and reads each
//! event and answers every call over a store's numbered events; flume
//! spells no field of one (weir-delivery-alone-spells-a-deliverys-records).
//! A host reads, hands over and confirms only the deliveries its own copy
//! of a store committed, as the drive store seam gives them
//! (a-host-acts-only-on-the-deliveries-its-own-copy-of-a-store-committed).
//!
//! An event's time is the host clock's seconds written RFC 3339 in UTC,
//! `2026-11-08T15:02:00Z`, and read back to seconds by its instant, so
//! status gives every time in seconds as it gives every other.

use crate::answer::and_list;
use crate::batch::of_an_over;
use crate::ends::notice;
use crate::machine::words::{clean, Known};
use crate::{lock, Answer, Engine, KeyConfirmed};
use chrono::{DateTime, SecondsFormat, Utc};
use flume_seams::{
    event_of_delivery, ConfirmedBy, DeliveredBy, Delivery, DriveStore, DriveStores, EndDelivery,
    EndOf, HeldState, NoticeTimes, OwedTo, Owing, Position, Seconds, Secret, DELIVERIES,
    HOST_STORE,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, OnceLock, Weak};
use weir_delivery::{Confirmed, Delivered, Numbered, Recorded};

/// The store `id` of `drive` in words: flume's store of the host, by its
/// id, for `host`, and the store of the drive otherwise
/// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
fn store_named(drive: &str, id: &str) -> String {
    match drive {
        HOST_STORE => format!("flume's store of the host, {id},"),
        _ => format!("flume's store {id} of the drive {drive}"),
    }
}

/// The host's `seconds` as an event's time: RFC 3339 in UTC, to the
/// second.
pub fn time(seconds: Seconds) -> String {
    i64::try_from(seconds)
        .ok()
        .and_then(|seconds| DateTime::<Utc>::from_timestamp(seconds, 0))
        .unwrap_or_default()
        .to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// An event's time read back to the host's seconds by its instant,
/// whatever its offset; none where it is no RFC 3339 time at or after the
/// host clock's start.
pub fn seconds(time: &str) -> Option<Seconds> {
    DateTime::parse_from_rfc3339(time)
        .ok()
        .and_then(|at| Seconds::try_from(at.timestamp()).ok())
}

/// One store's delivery events as they were read: each event of
/// version 4 that this computer's own copy committed, in the order in which
/// it committed them, each with its number, and the number up to which that
/// order is settled, 0 where nothing is
/// (a-reader-keeps-its-own-position). An event past it waits for the cloud,
/// which can give it a higher number, so each read reads those again.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoreEvents {
    pub events: Vec<Numbered>,
    pub settled: u64,
}

impl StoreEvents {
    /// The events whose order is settled.
    pub fn settled(&self) -> &[Numbered] {
        settled(&self.events, self.settled)
    }

    /// Whether a delivery under `key` is among the events.
    pub fn holds(&self, key: &str) -> bool {
        holds(&self.events, key)
    }
}

/// Those of `events` that are numbered up to `last`.
fn settled(events: &[Numbered], last: u64) -> &[Numbered] {
    &events[..events.partition_point(|numbered| numbered.number.get() <= last)]
}

/// Whether `events` hold a delivery under `key`.
fn holds(events: &[Numbered], key: &str) -> bool {
    events.iter().any(|numbered| {
        matches!(&numbered.event, weir_delivery::Event::Delivery(delivery) if delivery.key().as_str() == key)
    })
}

/// `added`, the events one of weir's calls gave, after `events`, each
/// numbered past the last, so a later call of the same act reads them
/// before the store numbers them. They are this computer's, as each event
/// read is.
fn append(events: &mut Vec<Numbered>, added: &[weir_delivery::Event]) {
    let last = events.last();
    let writer = last.map_or(String::new(), |numbered| numbered.writer.clone());
    let mut next = events.last().map_or(0, |numbered| numbered.number.get());
    for event in added {
        next += 1;
        if let Ok(number) = weir_delivery::Number::new(next) {
            events.push(Numbered {
                number,
                writer: writer.clone(),
                event: event.clone(),
            });
        }
    }
}

/// flume's store of deliveries: weir's store seam over a drive store, its
/// read every delivery event the host's copy committed, from the start, and
/// its add the events committed as version 4's, which the store numbers
/// after every event it holds (weir-delivery-alone-spells-a-deliverys-records,
/// a-reader-keeps-its-own-position). weir's pack holds flume to weir's
/// form through it.
pub struct DriveDeliveries {
    store: Arc<dyn flume_seams::DriveStore>,
}

impl DriveDeliveries {
    /// flume's store of deliveries over `store`.
    pub fn new(store: Arc<dyn flume_seams::DriveStore>) -> Self {
        DriveDeliveries { store }
    }
}

impl weir_delivery::Store for DriveDeliveries {
    type Error = String;

    fn read(&self) -> Result<Vec<Numbered>, String> {
        Ok(self.store.deliveries(0)?.events)
    }

    fn add(&mut self, events: &[weir_delivery::Event]) -> Result<(), String> {
        let events = events
            .iter()
            .map(event_of_delivery)
            .collect::<Result<Vec<_>, String>>()?;
        self.store.commit(&events).map(|_| ())
    }
}

/// The deliveries of the stores the host serves as one ask read them:
/// each store's events by its drive, of every store that speaks the
/// version of deliveries and could be read, and each drive whose store
/// could not be read at the ask, whose last reading stands, with why; and
/// why the drives themselves could not be read, where they could not
/// (a-reader-keeps-its-own-position).
#[derive(Clone, Debug, Default)]
pub struct Read {
    pub stores: BTreeMap<String, Arc<StoreEvents>>,
    pub unread: BTreeMap<String, String>,
    pub drives_unread: Option<String>,
}

impl Read {
    /// The drive whose store holds a delivery under `key`, the first in
    /// order of drive; none where no store read holds one.
    pub fn drive_of(&self, key: &str) -> Option<&str> {
        self.stores
            .iter()
            .find(|(_, store)| store.holds(key))
            .map(|(drive, _)| drive.as_str())
    }

    /// Why a key that no store of this reading holds may be held all the
    /// same: each reason that a store, or the list of the drives, could not
    /// be read; none where every store was read, so a key none holds is
    /// recorded in none.
    fn unread_words(&self) -> Option<String> {
        let whys: Vec<&str> = self
            .drives_unread
            .iter()
            .chain(self.unread.values())
            .map(String::as_str)
            .collect();
        (!whys.is_empty()).then(|| whys.join("; "))
    }

    /// Whether `other` is this reading: the same stores' events and the
    /// same stores unread, whatever the words of why.
    pub(crate) fn same(&self, other: &Read) -> bool {
        self.unread.keys().eq(other.unread.keys())
            && self.drives_unread.is_some() == other.drives_unread.is_some()
            && self.stores.len() == other.stores.len()
            && self.stores.iter().zip(&other.stores).all(
                |((drive, store), (other_drive, other))| {
                    drive == other_drive && Arc::ptr_eq(store, other)
                },
            )
    }
}

/// One opening of a drive's store: the very `Arc` that the host's stores
/// give for it, told from every other by its address. It is held weakly,
/// which keeps the address from being used again and holds no store open.
struct Opening(Weak<dyn DriveStore>);

impl Opening {
    /// Whether `store` is this opening.
    fn is(&self, store: &Arc<dyn DriveStore>) -> bool {
        std::ptr::addr_eq(self.0.as_ptr(), Arc::as_ptr(store))
    }
}

/// Each store's delivery events as they were last read, by drive, and what
/// one reading of them owed at a second of the host's clock: flume host's
/// one memory, which it gives every engine it builds, since an engine lives
/// one settle; an engine built with none holds its own. So one opening of a
/// store is read once from 0, and then only after the last number read
/// (a-reader-keeps-its-own-position, one-read-in-flight).
///
/// No lock on the readings or on what they owe is held while a store is
/// read, its events are copied or what they owe is worked out.
#[derive(Default)]
pub struct DeliveriesRead {
    stores: Mutex<StoresRead>,
    owed: Mutex<Option<Arc<Owed>>>,
    /// What flume's log said once of the messages no one is told of, by key.
    said: Mutex<BTreeSet<String>>,
}

/// The last reading of each drive's store with the opening it was made of,
/// and the turn that the readers of an opening with no reading yet take.
#[derive(Default)]
struct StoresRead {
    read: BTreeMap<String, (Opening, Arc<StoreEvents>)>,
    first: BTreeMap<String, (Opening, Arc<Mutex<()>>)>,
}

impl StoresRead {
    /// The last reading of the opening `store` of `drive`'s store; none
    /// where no read of that opening has ended.
    fn of(&self, drive: &str, store: &Arc<dyn DriveStore>) -> Option<Arc<StoreEvents>> {
        self.read
            .get(drive)
            .filter(|(opening, _)| opening.is(store))
            .map(|(_, events)| events.clone())
    }

    /// The turn of the first read of the opening `store` of `drive`'s
    /// store, one for every reader of that opening.
    fn turn(&mut self, drive: &str, store: &Arc<dyn DriveStore>) -> Arc<Mutex<()>> {
        if let Some((opening, turn)) = self.first.get(drive) {
            if opening.is(store) {
                return turn.clone();
            }
        }
        let turn = Arc::new(Mutex::new(()));
        self.first.insert(
            drive.to_string(),
            (Opening(Arc::downgrade(store)), turn.clone()),
        );
        turn
    }
}

/// What the reading `read` owes at the second `at`, with the readers `own`
/// of storage of their own, worked out by the first that asks while the
/// others wait for it.
struct Owed {
    at: Seconds,
    own: Vec<String>,
    read: Arc<Read>,
    owing: OnceLock<Arc<Owing>>,
}

impl DeliveriesRead {
    /// Whether nothing was said of `key` in flume's log before this ask.
    pub(crate) fn says_once(&self, key: &str) -> bool {
        lock(&self.said).insert(key.to_string())
    }

    /// The delivery events of `drive`'s store in `drives`, read after the
    /// last number read of its opening, and kept. An opening that nobody
    /// has read is read from 0 by one reader while the others wait; each of
    /// those then reads after the last number itself, since the read it
    /// waited for may have begun before its own commit. A first read that
    /// fails or panics leaves the turn to the next. Why where the store
    /// could not be read, its last reading standing.
    fn read(&self, drives: &dyn DriveStores, drive: &str) -> Result<Arc<StoreEvents>, String> {
        let (store, held, turn) = {
            let mut stores = lock(&self.stores);
            let store = drives.store(drive);
            let held = stores.of(drive, &store);
            let turn = held.is_none().then(|| stores.turn(drive, &store));
            (store, held, turn)
        };
        let Some(turn) = turn else {
            return self.read_after(drives, drive, &store, held);
        };
        let first = lock(&turn);
        let held = lock(&self.stores).of(drive, &store);
        // The turn is given up at once where the first read is made, and
        // held through it otherwise.
        let _first = held.is_none().then_some(first);
        self.read_after(drives, drive, &store, held)
    }

    /// The events of `store`, an opening of `drive`'s store: the settled
    /// ones of `held`, its reading so far, with each after them read now.
    /// The reading is kept where the opening is still the drive's, and never
    /// in place of one that another task made meanwhile: that one is read
    /// on from.
    fn read_after(
        &self,
        drives: &dyn DriveStores,
        drive: &str,
        store: &Arc<dyn DriveStore>,
        mut held: Option<Arc<StoreEvents>>,
    ) -> Result<Arc<StoreEvents>, String> {
        loop {
            let after = held.as_ref().map_or(0, |held| held.settled);
            let given = store.deliveries(after).map_err(|why| {
                format!(
                    "the deliveries of {} could not be read: {why}",
                    store_named(drive, store.id())
                )
            })?;
            let before = held.as_ref().map_or(&[][..], |held| held.settled());
            if let Some(held) = &held {
                let tail = &held.events[before.len()..];
                if given.settled.max(after) == held.settled && given.events == tail {
                    return Ok(held.clone());
                }
            }
            let read = StoreEvents {
                events: [before, &given.events[..]].concat(),
                settled: given.settled.max(after),
            };
            let read = Arc::new(read);
            let mut stores = lock(&self.stores);
            if !std::ptr::addr_eq(Arc::as_ptr(store), Arc::as_ptr(&drives.store(drive))) {
                return Ok(read);
            }
            let newest = stores.of(drive, store);
            let moved = match (&newest, &held) {
                (Some(newest), Some(held)) => !Arc::ptr_eq(newest, held),
                (newest, _) => newest.is_some(),
            };
            if moved {
                held = newest;
                continue;
            }
            let replaced = stores.read.insert(
                drive.to_string(),
                (Opening(Arc::downgrade(store)), read.clone()),
            );
            stores.first.remove(drive);
            drop(stores);
            drop(replaced);
            return Ok(read);
        }
    }

    /// What `read` owes at `now`, the readers of `own` apart, worked out
    /// once for the reading, the second and those readers, whichever
    /// engines ask.
    fn owing(&self, read: &Arc<Read>, now: Seconds, own: Vec<String>) -> Arc<Owing> {
        let mut replaced = None;
        let owed = {
            let mut held = lock(&self.owed);
            match &*held {
                Some(owed) if owed.at == now && owed.own == own && owed.read.same(read) => {
                    owed.clone()
                }
                _ => {
                    let owed = Arc::new(Owed {
                        at: now,
                        own,
                        read: read.clone(),
                        owing: OnceLock::new(),
                    });
                    replaced = held.replace(owed.clone());
                    owed
                }
            }
        };
        drop(replaced);
        owed.owing
            .get_or_init(|| Arc::new(owing(&owed.read, owed.at, &owed.own)))
            .clone()
    }
}

/// What one store owes: each delivery in the order of its numbers, each
/// name known, and each reader's position with the reader's name.
type StoreOwing = (Vec<EndDelivery>, BTreeSet<String>, Vec<(String, Position)>);

/// A confirm that moved its reader's position: the number of the delivery
/// it moved to, the confirm's own number and when. A reader's, in the order
/// added, rise in both.
struct Moved {
    to: u64,
    added: u64,
    at: Seconds,
}

/// What the events of the store of `drive` hold of each delivery at `now`,
/// through weir's `pending`: each delivery's drive, number, readers,
/// message and expiry, each hand-over in the order added, each reader with
/// no storage of its own whose position lies before it, expired or not, its
/// name known or not, each reader whose position stands at or past it with
/// the time of the confirm that first moved the position there, and each
/// reader of `own` apart, owed nothing; each name known; and each reader's
/// position. A hand-over by a way flume records none by is passed over
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
/// a-reader-keeps-its-own-position).
fn store_owing(
    drive: &str,
    events: &[Numbered],
    now: Seconds,
    own: &[String],
) -> Result<StoreOwing, weir_delivery::Refusal> {
    let at = |time: &weir_delivery::Time| seconds(time.as_str()).unwrap_or_default();
    let mine = |reader: &str| own.iter().any(|own| own == reader);
    let pending = weir_delivery::pending(events, &time(now))?;
    let mut deliveries: Vec<EndDelivery> = vec![];
    let mut place: BTreeMap<String, usize> = BTreeMap::new();
    let mut known = BTreeSet::new();
    let mut moves: BTreeMap<String, Vec<Moved>> = BTreeMap::new();
    for Numbered { number, event, .. } in events {
        match event {
            weir_delivery::Event::Delivery(delivery) => {
                let key = delivery.key().to_string();
                if place.contains_key(&key) {
                    continue;
                }
                let readers: Vec<String> =
                    delivery.readers().iter().map(ToString::to_string).collect();
                place.insert(key.clone(), deliveries.len());
                deliveries.push(EndDelivery {
                    key,
                    drive: drive.to_string(),
                    number: number.get(),
                    own: readers
                        .iter()
                        .filter(|reader| mine(reader))
                        .cloned()
                        .collect(),
                    readers,
                    message: delivery.message().to_string(),
                    recorded_at: at(delivery.recorded_at()),
                    expires_at: at(delivery.expires_at()),
                    owed: vec![],
                    confirmed: vec![],
                    handovers: vec![],
                });
            }
            weir_delivery::Event::Handover(handover) => {
                let (Some(&index), Some(by)) = (
                    place.get(handover.key.as_str()),
                    DeliveredBy::of_way(handover.by.as_str()),
                ) else {
                    continue;
                };
                deliveries[index].handovers.push(Delivery {
                    recipient: handover.reader.to_string(),
                    at: at(&handover.at),
                    by,
                });
            }
            weir_delivery::Event::Confirmation(confirmation) => {
                let Some(&index) = place.get(confirmation.key.as_str()) else {
                    continue;
                };
                let reader = confirmation.reader.to_string();
                if deliveries[index].readers.contains(&reader) {
                    let to = deliveries[index].number;
                    let moves = moves.entry(reader).or_default();
                    if moves.last().is_none_or(|last| last.to < to) {
                        moves.push(Moved {
                            to,
                            added: number.get(),
                            at: at(&confirmation.at),
                        });
                    }
                }
            }
            weir_delivery::Event::Known(name) => {
                known.insert(name.reader.to_string());
            }
        }
    }
    let positions: Vec<(String, Position)> = pending
        .positions
        .iter()
        .map(|position| {
            (
                position.reader.to_string(),
                Position {
                    drive: drive.to_string(),
                    number: position.number.get(),
                    key: position.key.to_string(),
                    at: at(&position.at),
                },
            )
        })
        .collect();
    for reader in &pending.readers {
        if mine(reader.reader.as_str()) {
            continue;
        }
        for owed in &reader.deliveries {
            if let Some(&index) = place.get(owed.delivery.key().as_str()) {
                deliveries[index].owed.push(OwedTo {
                    noticed_at: None,
                    recipient: reader.reader.to_string(),
                    expired: owed.expired,
                    known: reader.known,
                });
            }
        }
    }
    for delivery in &mut deliveries {
        let readers = delivery.readers.clone();
        delivery.owed.sort_by_key(|owed| {
            readers
                .iter()
                .position(|reader| *reader == owed.recipient)
                .unwrap_or(usize::MAX)
        });
        // The confirm that first moved each reader's position to or past
        // it, in the order added.
        let mut confirmed: Vec<(u64, ConfirmedBy)> = vec![];
        for reader in readers.iter().filter(|reader| !mine(reader)) {
            let Some(moves) = moves.get(reader) else {
                continue;
            };
            let first = moves.partition_point(|moved| moved.to < delivery.number);
            if let Some(moved) = moves.get(first) {
                let by = ConfirmedBy {
                    recipient: reader.clone(),
                    at: moved.at,
                };
                confirmed.push((moved.added, by));
            }
        }
        confirmed.sort_by_key(|(added, _)| *added);
        delivery.confirmed = confirmed.into_iter().map(|(_, by)| by).collect();
    }
    Ok((deliveries, known, positions))
}

/// What `read`, one reading of the stores' deliveries, owes at `now`: each
/// store's, worked out over its own events, joined, each delivery and each
/// position naming its drive, the deliveries in the order a recipient
/// takes them, by when each was recorded, then by drive, then by number;
/// the readers of `own`, the readers the host names with storage of their
/// own, kept apart. A store whose events weir refuses is read as one that
/// could not be read
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
/// a-reader-keeps-its-own-position).
pub fn owing(read: &Read, now: Seconds, own: &[String]) -> Owing {
    let mut owes = Owing {
        unread: read.unread.clone(),
        drives_unread: read.drives_unread.clone(),
        own: own.to_vec(),
        ..Owing::default()
    };
    let mut order: Vec<(Seconds, String, u64, String)> = vec![];
    for (drive, store) in &read.stores {
        let (deliveries, known, positions) = match store_owing(drive, &store.events, now, own) {
            Ok(owing) => owing,
            Err(why) => {
                owes.unread.insert(
                    drive.clone(),
                    format!("the deliveries of the store of {drive} could not be read: {why}"),
                );
                continue;
            }
        };
        owes.lasts.insert(drive.clone(), store.settled);
        owes.known.extend(known);
        for (reader, position) in positions {
            owes.positions.insert((drive.clone(), reader), position);
        }
        for delivery in deliveries {
            if owes.deliveries.contains_key(&delivery.key) {
                continue;
            }
            order.push((
                delivery.recorded_at,
                drive.clone(),
                delivery.number,
                delivery.key.clone(),
            ));
            owes.deliveries.insert(delivery.key.clone(), delivery);
        }
    }
    order.sort();
    owes.order = order.into_iter().map(|(_, _, _, key)| key).collect();
    owes
}

/// How long a notice that covered something new stands before it is posted
/// again, and how long a new delivery waits behind a notice at most
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
pub(crate) const NOTICE_WAIT: Seconds = 10 * 60;

/// The longest a notice stands before it is posted again
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
pub(crate) const NOTICE_WAIT_AT_MOST: Seconds = 24 * 60 * 60;

/// Each delivery `recipient` has not confirmed, whatever its age, in the
/// order a recipient takes them, but the end of a caller's drop or done
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it,
/// a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown).
pub(crate) fn unconfirmed<'a>(owing: &'a Owing, recipient: &str) -> Vec<&'a EndDelivery> {
    owing
        .in_order()
        .filter(|delivery| !of_an_over(&delivery.key))
        .filter(|delivery| is_owed(delivery, recipient))
        .collect()
}

/// Each delivery of [`unconfirmed`] that `recipient` has not read: handed
/// to it by nothing but notices, since an inbox, a wait, a session's
/// start and a batch typed whole each gave its words
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
pub(crate) fn unread<'a>(owing: &'a Owing, recipient: &str) -> Vec<&'a EndDelivery> {
    unconfirmed(owing, recipient)
        .into_iter()
        .filter(|delivery| read_by(delivery, recipient).is_none())
        .collect()
}

/// Whether `delivery` is owed to `recipient`, expired or not.
pub(crate) fn is_owed(delivery: &EndDelivery, recipient: &str) -> bool {
    delivery.owed.iter().any(|owed| owed.recipient == recipient)
}

/// The first hand-over of `delivery` that gave `recipient` its words: any
/// but a notice's.
pub(crate) fn read_by<'a>(delivery: &'a EndDelivery, recipient: &str) -> Option<&'a Delivery> {
    delivery
        .handovers
        .iter()
        .find(|handover| handover.recipient == recipient && handover.by != DeliveredBy::Notice)
}

/// When a notice first covered `delivery` for `recipient`; none where
/// none did.
pub(crate) fn noticed_at(delivery: &EndDelivery, recipient: &str) -> Option<Seconds> {
    delivery
        .handovers
        .iter()
        .filter(|handover| handover.recipient == recipient && handover.by == DeliveredBy::Notice)
        .map(|handover| handover.at)
        .max()
}

/// The last notice that stands over anything of `unread`, deliveries that
/// `recipient` has not read: `times`, the host's document of its notices,
/// or, where there is none or it is older than the newest hand-over by a
/// notice, that hand-over, posted again no time; none where no notice
/// covered any of them
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
pub(crate) fn last_notice(
    unread: &[&EndDelivery],
    recipient: &str,
    times: Option<&NoticeTimes>,
) -> Option<NoticeTimes> {
    let newest = unread
        .iter()
        .filter_map(|delivery| noticed_at(delivery, recipient))
        .max()?;
    Some(match times {
        Some(times) if times.at >= newest => times.clone(),
        _ => NoticeTimes {
            at: newest,
            again: 0,
            turn_ended: None,
        },
    })
}

/// When the wait behind `last`, the last notice over `unread`, passes: ten
/// minutes after it where something of them was noticed by none yet or it
/// covered something new, and otherwise twice as long after each time it
/// was posted again, a day at most
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
pub(crate) fn next_notice(unread: &[&EndDelivery], recipient: &str, last: &NoticeTimes) -> Seconds {
    let new = unread
        .iter()
        .any(|delivery| noticed_at(delivery, recipient).is_none());
    let doubled = if new { 0 } else { last.again.min(16) };
    last.at + (NOTICE_WAIT << doubled).min(NOTICE_WAIT_AT_MOST)
}

/// What a settle reads of the agent a notice is for: whether it waits for
/// input, and whether anything reads it asking a person.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct AgentRead {
    pub waits: bool,
    pub asks: bool,
}

/// Whether one notice of `unread` is due to `recipient` at `now`, `last`
/// the last that stands over any of them: at once where none does; and
/// otherwise once its wait passed, to an agent that asks no person and
/// that waits now or ended a turn since that notice
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
pub(crate) fn notice_due(
    unread: &[&EndDelivery],
    recipient: &str,
    last: Option<&NoticeTimes>,
    agent: AgentRead,
    now: Seconds,
) -> bool {
    if unread.is_empty() {
        return false;
    }
    let Some(last) = last else {
        return true;
    };
    now >= next_notice(unread, recipient, last)
        && !agent.asks
        && (agent.waits || last.turn_ended.is_some())
}

/// A place's token, eight hex characters of `secret`, by which its ends'
/// deliveries are keyed, so two launches of one place never share a key.
pub(crate) fn token(secret: &Secret) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(secret.0.as_bytes())
        .iter()
        .take(4)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// A delivery to record in a write: its end's place in the held state,
/// its key and the delivery weir's `record` gave, or none where its key is
/// held already.
pub(crate) struct ToRecord {
    pub at: usize,
    pub key: String,
    pub delivery: Option<weir_delivery::Delivery>,
}

/// Whether `held` holds an end with a delivery to record.
pub(crate) fn owes(held: &HeldState) -> bool {
    (0..held.ends.len()).any(|at| to_record(held, at).is_some())
}

/// What [`owed_deliveries`] gives.
#[derive(Default)]
pub(crate) struct ToOwe {
    pub records: Vec<ToRecord>,
    /// Why weir refused a delivery, each as flume's log says it.
    pub refused: Vec<String>,
}

/// The deliveries that the write of `next` records, through weir's `record`
/// over `store`, the deliveries of the store of its place's drive: one for
/// each end that [`to_record`] gives, under its key. Its readers are the
/// end's recipients. Its message is the end's notice as `next` stands but
/// the way to confirm it, which a start's prompt adds for its recipient
/// ([`crate::ends::carried_item`]). It stands from the time that the end was
/// read, for `span`. A key that the store holds records nothing again
/// (a-delivery-is-recorded-once-per-key-and-never-changes).
pub(crate) fn owed_deliveries(
    next: &HeldState,
    store: &StoreEvents,
    span: Seconds,
    known: &Known,
) -> ToOwe {
    let mut owed = ToOwe::default();
    let mut events = None;
    for at in 0..next.ends.len() {
        let Some((key, readers)) = to_record(next, at) else {
            continue;
        };
        let events = events.get_or_insert_with(|| store.events.clone());
        let readers: Vec<&str> = readers.iter().map(String::as_str).collect();
        let end = &next.ends[at];
        // The drive's store takes no path of the computer and no secret.
        let said = clean(&notice(next, &end.of), known).words;
        match weir_delivery::record(events, &key, &said, &readers, &time(end.read_at), span) {
            Ok(Recorded::Add(delivery)) => {
                append(events, &[delivery.clone().into()]);
                owed.records.push(ToRecord {
                    at,
                    key,
                    delivery: Some(delivery),
                });
            }
            Ok(Recorded::Held { .. }) => owed.records.push(ToRecord {
                at,
                key,
                delivery: None,
            }),
            Err(refusal) => owed.refused.push(format!(
                "an end's delivery was not recorded: {key}: {refusal}"
            )),
        }
    }
    owed
}

/// Whether the end `at` of `held` has a delivery to record: an end with
/// recipients whose delivery the held state does not mark recorded, of a
/// place that holds a token, but a stall whose answerer could not be read
/// (an-ends-delivery-is-committed-with-the-write-that-records-the-end).
pub(crate) fn to_record(held: &HeldState, at: usize) -> Option<(String, Vec<String>)> {
    let end = &held.ends[at];
    if end.delivery_recorded
        || matches!(
            end.of,
            EndOf::Stall {
                answerer_read: false,
                ..
            }
        )
    {
        return None;
    }
    let readers = end.recipients(&held.place.recipients);
    if readers.is_empty() {
        return None;
    }
    Some((held.place.delivery_key(&end.of)?, readers))
}

impl Engine {
    /// The readers the host names with storage of their own, a terminal's
    /// session among them by its address
    /// (a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration).
    /// One whose address stands for nothing that could be kept is as it was
    /// named, and flume's log says why.
    pub fn readers_with_storage(&self) -> Vec<String> {
        let named = self.host.readers_with_storage().into_iter();
        named
            .map(|reader| {
                self.addressed(&reader).unwrap_or_else(|why| {
                    self.log(&format!("host.readers_with_storage names {reader}: {why}"));
                    reader
                })
            })
            .collect()
    }

    /// The store of `drive`'s delivery events, read after the last number
    /// that this engine's memory holds of it, flume host's one or its own,
    /// from 0 the first time, and kept; or why the
    /// store could not be read, its last reading standing
    /// (a-reader-keeps-its-own-position).
    pub(crate) fn read_store(&self, drive: &str) -> Result<Arc<StoreEvents>, String> {
        self.reading.read(&*self.drives, drive)
    }

    /// The deliveries of every store the host keeps that speaks the
    /// version of deliveries, the store of each drive it serves and then
    /// its store of the host, under `host`, each read after the last number
    /// that the engine's memory holds of it; a store that cannot be read
    /// named so with why, as the drives are where they cannot be, and
    /// each failure logged (a-reader-keeps-its-own-position,
    /// a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host).
    pub(crate) fn read_deliveries(&self) -> Arc<Read> {
        let mut read = Read::default();
        let mut drives = match self.drives.drives() {
            Ok(drives) => drives,
            Err(why) => {
                let why = format!("the drives the host serves could not be read: {why}");
                self.log(&why);
                read.drives_unread = Some(why);
                vec![]
            }
        };
        drives.push(HOST_STORE.to_string());
        for drive in drives {
            if !self.drives.store(&drive).speaks(DELIVERIES) {
                continue;
            }
            match self.read_store(&drive) {
                Ok(store) => {
                    read.stores.insert(drive, store);
                }
                Err(why) => {
                    self.log(&why);
                    read.unread.insert(drive, why);
                }
            }
        }
        Arc::new(read)
    }

    /// What the stores' deliveries owe now, each read after the last
    /// number that the engine's memory holds of it, worked out once for each reading and
    /// each second of the host's clock.
    pub(crate) fn owing(&self) -> Arc<Owing> {
        self.owing_of(&self.read_deliveries())
    }

    /// What `read` owes now; worked out once for the reading and the
    /// second, whichever engines of the memory ask.
    pub(crate) fn owing_of(&self, read: &Arc<Read>) -> Arc<Owing> {
        self.reading
            .owing(read, self.host.now(), self.readers_with_storage())
    }

    /// Commits `added`, a delivery's events weir's calls gave, to the store
    /// of `drive` in one commit, as the events of version 4 that hold them,
    /// and reads the store after its last number, so this engine's reading
    /// holds what it committed with the numbers the store gave; or the
    /// store's words where it refused them, naming the store.
    pub(crate) fn commit_deliveries(
        &self,
        drive: &str,
        added: &[weir_delivery::Event],
    ) -> Result<(), String> {
        if added.is_empty() {
            return Ok(());
        }
        let store = self.drives.store(drive);
        let events = added
            .iter()
            .map(event_of_delivery)
            .collect::<Result<Vec<_>, String>>()
            .map_err(|why| format!("flume's store {} took no delivery: {why}", store.id()))?;
        store.commit(&events).map_err(|why| {
            format!(
                "{} refused a delivery's events: {why}",
                store_named(drive, store.id())
            )
        })?;
        if let Err(why) = self.read_store(drive) {
            self.log(&why);
        }
        Ok(())
    }

    /// Names in flume's log each delivery of `keys` the store of `drive`
    /// now numbers, with its place or its address, its drive, its number,
    /// its readers and its expiry, and nothing of its message; read once
    /// the commit that records them is taken
    /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
    pub(crate) fn log_recorded(&self, drive: &str, of: &str, keys: &[String]) {
        if keys.is_empty() {
            return;
        }
        let store = match self.read_store(drive) {
            Ok(store) => store,
            Err(why) => {
                self.log(&why);
                return;
            }
        };
        let named = match drive {
            HOST_STORE => format!("the store of the host, {}", self.drives.store(drive).id()),
            _ => format!("the store of the drive {drive}"),
        };
        for key in keys {
            let numbered = store
                .events
                .iter()
                .find_map(|numbered| match &numbered.event {
                    weir_delivery::Event::Delivery(delivery) if delivery.key().as_str() == key => {
                        Some((numbered.number.get(), delivery))
                    }
                    _ => None,
                });
            match numbered {
                Some((number, delivery)) => {
                    let readers: Vec<String> =
                        delivery.readers().iter().map(ToString::to_string).collect();
                    self.log(&format!(
                        "recorded the delivery {key}, numbered {number} in {named}, {of}, owed to \
                         {}, expiring at {}",
                        and_list(&readers),
                        delivery.expires_at()
                    ));
                }
                None => self.log(&format!(
                    "recorded the delivery {key} in {named}, {of}, which gives it no number yet"
                )),
            }
        }
    }

    /// Confirms each of `keys` as `recipient`, through weir's `confirm`,
    /// in the store that holds the key, the first in order of drive, one
    /// commit for each store, each moving the recipient's position in its
    /// store forward to the key's number: each key with whether it moved
    /// the position, and when, a key at or before the position committing
    /// nothing and giving when the position moved there; and the position
    /// after the call in the store of the last key; or, at the first key no
    /// store holds or weir refuses, that refusal naming the key and its
    /// field, the keys before it confirmed and none after it. Where a store
    /// could not be read, a key that no store read holds is refused saying
    /// so and why, that nothing of it was confirmed and that the same
    /// command can run again, since only a store that was read can say that
    /// it holds none. A recipient
    /// the host names a reader with storage of its own is refused, naming
    /// it and `--after`, committing nothing
    /// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position,
    /// a-reader-keeps-its-own-position).
    pub fn confirm(&self, recipient: &str, keys: &[String]) -> Answer {
        if self
            .readers_with_storage()
            .iter()
            .any(|own| own == recipient)
        {
            return Answer::refused(format!(
                "{recipient} is a reader with storage of its own, which keeps its own position: \
                 flume holds none for it and takes no confirm of it; it reads past its position by \
                 flume inbox --recipient {recipient} --after <number>; nothing was written"
            ));
        }
        let now = self.host.now();
        let at = time(now);
        let read = self.read_deliveries();
        let mut confirmed: Vec<KeyConfirmed> = vec![];
        let mut refused: Option<String> = None;
        let mut unread = false;
        let mut stores: BTreeMap<String, (Vec<Numbered>, Vec<weir_delivery::Event>)> =
            BTreeMap::new();
        let mut last_drive: Option<String> = None;
        for key in keys {
            let Some(drive) = read.drive_of(key) else {
                if let Some(why) = read.unread_words() {
                    unread = true;
                    refused = Some(format!(
                        "the delivery key {key} was not confirmed as {recipient}, since a store \
                         that may hold it could not be read: {why}"
                    ));
                    break;
                }
                let refusal = weir_delivery::confirm(&[], key, recipient, &at)
                    .err()
                    .map_or_else(
                        || "no store holds it".to_string(),
                        |refusal| refusal.to_string(),
                    );
                refused = Some(format!(
                    "the delivery key {key} was not confirmed as {recipient}: {refusal}"
                ));
                break;
            };
            let (events, added) = stores
                .entry(drive.to_string())
                .or_insert_with(|| (read.stores[drive].events.clone(), vec![]));
            match weir_delivery::confirm(events, key, recipient, &at) {
                Ok(Confirmed::Add(events_added)) => {
                    append(events, &events_added);
                    added.extend(events_added);
                    confirmed.push(KeyConfirmed {
                        key: key.clone(),
                        at: now,
                        moved: true,
                        before: false,
                    });
                }
                Ok(Confirmed::AlreadyConfirmed(standing)) => confirmed.push(KeyConfirmed {
                    key: key.clone(),
                    at: seconds(standing.at.as_str()).unwrap_or_default(),
                    moved: false,
                    before: true,
                }),
                Err(refusal) => {
                    refused = Some(format!(
                        "the delivery key {key} was not confirmed as {recipient}: {refusal}"
                    ));
                    break;
                }
            }
            last_drive = Some(drive.to_string());
        }
        for (drive, (_, added)) in &stores {
            if let Err(why) = self.commit_deliveries(drive, added) {
                return Answer::refused(why);
            }
        }
        let position = last_drive.and_then(|drive| {
            let (events, _) = stores.get(&drive)?;
            position_of(events, recipient, &drive)
        });
        if confirmed.iter().any(|key| key.moved) {
            self.forget_read_notices(recipient);
            self.confirmed_at(recipient);
        }
        let again = if unread {
            "; the same command can run again"
        } else {
            ""
        };
        match refused {
            Some(why) if confirmed.is_empty() && unread => {
                Answer::refused(format!("{why}; nothing was confirmed{again}"))
            }
            Some(why) if confirmed.is_empty() => Answer::refused(why),
            Some(why) => Answer::refused(format!(
                "{why}; the keys before it were confirmed: {}{again}",
                confirmed
                    .iter()
                    .map(|key| key.key.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            None => Answer::Confirmed {
                recipient: recipient.into(),
                confirmed,
                position,
            },
        }
    }

    /// Hands the delivery under each of `keys` to `recipient` `by` a way
    /// at `at`, as [`Engine::hand_over_each`] does.
    pub(crate) fn hand_over(
        &self,
        keys: &[String],
        recipient: &str,
        by: DeliveredBy,
        at: Seconds,
        confirms: bool,
    ) -> Vec<Result<bool, String>> {
        let items: Vec<(String, DeliveredBy)> = keys.iter().map(|key| (key.clone(), by)).collect();
        self.hand_over_each(&items, recipient, at, confirms)
    }

    /// Hands the delivery under each key of `items` to `recipient` by its
    /// way at `at`, through weir's `deliver`, in the store that holds the
    /// key, one commit for each store: for each item, whether this call
    /// handed it over, false where the recipient's position passed it or,
    /// by a notice, where a notice's hand-over to it is recorded already,
    /// or the refusal weir or the store gave. Where `confirms`, the same
    /// commit confirms, in each store, through weir's `confirm`, the
    /// delivery [`confirmed_on_receipt`] gives there: the last of the
    /// unbroken run of deliveries it handed over just past the recipient's
    /// position in that store, never past a delivery owed to it that the
    /// call did not hand over. A hand-over confirms nothing by itself. A
    /// key no store read holds is handed nothing, and where a store could
    /// not be read its refusal says so and why, never that no delivery is
    /// recorded
    /// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
    pub(crate) fn hand_over_each(
        &self,
        items: &[(String, DeliveredBy)],
        recipient: &str,
        at: Seconds,
        confirms: bool,
    ) -> Vec<Result<bool, String>> {
        let at = time(at);
        let read = self.read_deliveries();
        let mut answers: Vec<Result<bool, String>> = items.iter().map(|_| Ok(false)).collect();
        let mut by_drive: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (index, (key, by)) in items.iter().enumerate() {
            match read.drive_of(key) {
                Some(drive) => by_drive.entry(drive.to_string()).or_default().push(index),
                None => {
                    if let Some(why) = read.unread_words() {
                        answers[index] = Err(format!(
                            "{key}: a store that may hold it could not be read: {why}; nothing \
                             was handed over or confirmed, and the same command can run again"
                        ));
                        continue;
                    }
                    let refusal = weir_delivery::deliver(&[], key, recipient, by.way(), &at, false)
                        .err()
                        .map_or_else(
                            || "no store holds it".to_string(),
                            |refusal| refusal.to_string(),
                        );
                    answers[index] = Err(format!("{key}: {refusal}"));
                }
            }
        }
        for (drive, indexes) in by_drive {
            let mut all = read.stores[&drive].events.clone();
            let mut added: Vec<weir_delivery::Event> = vec![];
            let mut given: Vec<&str> = vec![];
            for &index in &indexes {
                let (key, by) = &items[index];
                if *by == DeliveredBy::Notice && noticed(&all, key, recipient) {
                    continue;
                }
                match weir_delivery::deliver(&all, key, recipient, by.way(), &at, false) {
                    Ok(Delivered::Add(events)) => {
                        append(&mut all, &events);
                        added.extend(events);
                        answers[index] = Ok(true);
                        given.push(key);
                    }
                    Ok(Delivered::AlreadyConfirmed(_)) => {}
                    Err(refusal) => answers[index] = Err(format!("{key}: {refusal}")),
                }
            }
            if confirms {
                if let Some(key) = run_given(&all, recipient, &given, &at) {
                    match weir_delivery::confirm(&all, &key, recipient, &at) {
                        Ok(Confirmed::Add(events)) => {
                            append(&mut all, &events);
                            added.extend(events);
                        }
                        Ok(Confirmed::AlreadyConfirmed(_)) => {}
                        Err(refusal) => self.log(&format!(
                            "a delivery handed to {recipient} was not confirmed on receipt: \
                             {key}: {refusal}"
                        )),
                    }
                }
            }
            if let Err(why) = self.commit_deliveries(&drive, &added) {
                for index in indexes {
                    answers[index] = Err(why.clone());
                }
            }
        }
        // What a recipient reads stands behind no notice any more: a
        // delivery handed over here, or one it confirmed already
        // (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
        if items
            .iter()
            .zip(&answers)
            .any(|((_, by), answer)| *by != DeliveredBy::Notice && answer.is_ok())
        {
            self.forget_read_notices(recipient);
        }
        if confirms {
            self.confirmed_at(recipient);
        }
        answers
    }
}

/// The delivery a call that confirms on receipt confirms, of the
/// deliveries owed to a recipient past its position, `owed`, in the order
/// of their numbers, and those the call gave, `given`: the last of the
/// unbroken run of given deliveries just past the position, or none where
/// the first owed was not given. It never passes a delivery owed to the
/// recipient that the call did not give
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
pub fn confirmed_on_receipt<T: PartialEq + Copy>(owed: &[T], given: &[T]) -> Option<T> {
    owed.iter()
        .take_while(|delivery| given.contains(delivery))
        .last()
        .copied()
}

/// The key of the delivery a call that handed `given` to `recipient` over
/// `events`, one store's, confirms on receipt, through
/// [`confirmed_on_receipt`] over what weir's `pending` gives the recipient
/// owed at `at`; none where that is none.
fn run_given(events: &[Numbered], recipient: &str, given: &[&str], at: &str) -> Option<String> {
    let pending = weir_delivery::pending(events, at).ok()?;
    let owed: Vec<&str> = pending
        .readers
        .iter()
        .find(|reader| reader.reader.as_str() == recipient)?
        .deliveries
        .iter()
        .map(|owed| owed.delivery.key().as_str())
        .collect();
    confirmed_on_receipt(&owed, given).map(str::to_string)
}

/// `reader`'s position in the store of `drive` as its `events` hold it,
/// through weir's `pending`: the delivery its furthest confirm named, and
/// when the position moved there; none where it never confirmed there
/// (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
fn position_of(events: &[Numbered], reader: &str, drive: &str) -> Option<Position> {
    let pending = weir_delivery::pending(events, &time(0)).ok()?;
    pending
        .positions
        .into_iter()
        .find(|position| position.reader.as_str() == reader)
        .map(|position| Position {
            drive: drive.to_string(),
            number: position.number.get(),
            key: position.key.to_string(),
            at: seconds(position.at.as_str()).unwrap_or_default(),
        })
}

/// Whether `events` hold a notice's hand-over of the delivery under `key`
/// to `recipient`, read as `owing` reads a hand-over, so a notice is
/// recorded to a recipient once.
fn noticed(events: &[Numbered], key: &str, recipient: &str) -> bool {
    events.iter().any(|numbered| {
        matches!(
            &numbered.event,
            weir_delivery::Event::Handover(handover)
                if handover.key.as_str() == key
                    && handover.reader.as_str() == recipient
                    && DeliveredBy::of_way(handover.by.as_str()) == Some(DeliveredBy::Notice)
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Defaults, Step};
    use flume_fakes::*;
    use flume_seams::{
        Binding, DriveStore, EndHeld, Host, Over, Phase, PlaceId, Readiness, Settings,
        SubmissionHeld,
    };
    use proptest::prelude::*;
    use serde_json::{json, to_value};

    /// The fakes an engine of these tests is built over.
    struct Fakes {
        store: Arc<crate::kept::Kept>,
        drives: Arc<FakeDriveStores>,
        local: Arc<FakeDriveStore>,
        host: Arc<FakeHost>,
    }

    /// An engine over fresh fakes, whose stores speak every version of
    /// flume's store.
    fn engine() -> (Engine, Fakes) {
        let host = Arc::new(FakeHost::default());
        let local = Arc::new(FakeDriveStore::default());
        let drives = Arc::new(FakeDriveStores::with_local(local.clone()));
        let kept = crate::kept::Kept::new(FakeStore::default(), drives.clone(), host.clone());
        let store = Arc::new(kept);
        let engine = built(&store, &drives, &host);
        (
            engine,
            Fakes {
                store,
                drives,
                local,
                host,
            },
        )
    }

    /// An engine over `store`, `drives` and `host`, as a second command's
    /// over the same fakes.
    fn built(
        store: &Arc<crate::kept::Kept>,
        drives: &Arc<FakeDriveStores>,
        host: &Arc<FakeHost>,
    ) -> Engine {
        Engine::new(
            Arc::new(FakeResolver::new(Arc::new(FakeKinds::default()))),
            Arc::new(FakeTerminal::new(host.clone())),
            store.clone(),
            drives.clone(),
            Arc::new(FakeHistory::new(FakeGit::new())),
            host.clone(),
            Defaults {
                settings: Settings::default(),
                send_backs: 2,
            },
        )
        .with_held_states(store.states())
    }

    /// The place `fix--one`, token `0a1b2c3d`, for `ops`, under `id` in
    /// the phase `phase`.
    fn document(id: &str, phase: Phase) -> HeldState {
        let mut place = crate::tests::record(Binding::default());
        place.id = PlaceId::new(id);
        place.recipients = vec!["ops".into()];
        place.token = Some("0a1b2c3d".into());
        serde_json::from_value(json!({
            "place": to_value(place).unwrap(),
            "phase": to_value(phase).unwrap(),
            "readiness": to_value(Readiness::default()).unwrap(),
            "stages": [],
            "current": null,
            "submission": to_value(SubmissionHeld::default()).unwrap(),
            "failures": [],
            "moves": [],
            "unsettled": [],
        }))
        .unwrap()
    }

    /// A fix's end of `of`, read at the fake host's start.
    fn end(of: EndOf) -> EndHeld {
        EndHeld {
            of,
            read_at: 1_000_000,
            delivery_recorded: false,
            answer: None,
            claim: None,
        }
    }

    /// The end of a place that was dropped.
    fn dropped() -> EndHeld {
        end(EndOf::Over {
            over: Over::Dropped,
            words: None,
            head: None,
        })
    }

    /// Drops the place, whose write records its end.
    fn drop_it(held: &mut HeldState) {
        held.phase = Phase::Over {
            over: Over::Dropped,
            kept: None,
        };
    }

    /// Commits to `store` the delivery under `key` for `readers`, as a
    /// write that recorded it would have.
    fn delivered(store: &FakeDriveStore, key: &str, readers: &[&str]) {
        let Ok(Recorded::Add(delivery)) =
            weir_delivery::record(&[], key, "an end", readers, "2026-11-08T15:02:00Z", 604_800)
        else {
            panic!("{key} was not recorded");
        };
        let event = event_of_delivery(&delivery.into()).expect("a delivery's event");
        store.commit(&[event]).expect("the delivery taken");
    }

    /// The keys of the `v4.Delivery` events `store` took, in order.
    fn delivery_keys(store: &FakeDriveStore) -> Vec<String> {
        store
            .events()
            .iter()
            .filter_map(|event| match flume_seams::delivery_of(event)? {
                Ok(weir_delivery::Event::Delivery(delivery)) => Some(delivery.key().to_string()),
                _ => None,
            })
            .collect()
    }

    /// The names of the events of each commit `store` took.
    fn commits(store: &FakeDriveStore) -> Vec<Vec<String>> {
        store
            .taken()
            .iter()
            .map(|events| {
                events
                    .iter()
                    .map(|event| event.name().to_string())
                    .collect()
            })
            .collect()
    }

    /// What `store` owes at `now` on the fake host's clock.
    fn owes(engine: &Engine) -> Arc<Owing> {
        engine.owing()
    }

    #[test]
    fn a_notice_is_due_after_twice_as_long_each_time() {
        // message-delivery's readings of a recipient: unconfirmed, unread
        // and due, none of which asks the expiry
        // (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
        const MINUTE: Seconds = 60;
        let (engine, fakes) = engine();
        let first = "message/ops/00000001".to_string();
        let second = "message/ops/00000002".to_string();
        delivered(&fakes.local, &first, &["ops"]);
        let waits = AgentRead {
            waits: true,
            asks: false,
        };
        let works = AgentRead::default();
        let asks = AgentRead {
            waits: false,
            asks: true,
        };
        let at = fakes.host.now();
        let due = |times: Option<&NoticeTimes>, agent: AgentRead, now: Seconds| {
            let owing = owes(&engine);
            let unread = unread(&owing, "ops");
            let last = last_notice(&unread, "ops", times);
            notice_due(&unread, "ops", last.as_ref(), agent, now)
        };

        // Not noticed: due at once, whatever the agent does, and to no one
        // it is not owed to.
        for agent in [waits, works, asks] {
            assert!(due(None, agent, at));
        }
        assert!(unread(&owes(&engine), "west").is_empty());

        // Noticed once, with no document of the host: ten minutes after
        // the hand-over the log holds.
        engine.hand_over(
            std::slice::from_ref(&first),
            "ops",
            DeliveredBy::Notice,
            at,
            false,
        );
        assert!(!due(None, waits, at + 10 * MINUTE - 1));
        assert!(due(None, waits, at + 10 * MINUTE));

        // With the document: twice as long each time, a day at most.
        let posted = |again: u32| NoticeTimes {
            at: at + 100 * MINUTE,
            again,
            turn_ended: None,
        };
        for (again, minutes) in [10, 20, 40, 80, 160, 320, 640, 1280, 1440, 1440]
            .into_iter()
            .enumerate()
        {
            let times = posted(again as u32);
            assert!(!due(Some(&times), waits, times.at + minutes * MINUTE - 1));
            assert!(due(Some(&times), waits, times.at + minutes * MINUTE));
        }
        // An older document than the log's hand-over says nothing.
        let old = NoticeTimes {
            at: at - 1,
            again: 8,
            turn_ended: Some(at - 1),
        };
        assert!(!due(Some(&old), waits, at + 10 * MINUTE - 1));
        assert!(due(Some(&old), waits, at + 10 * MINUTE));
        assert!(!due(Some(&old), works, at + 10 * MINUTE));

        // Never to an agent that asks, and to one that works only once it
        // ended a turn since.
        let times = posted(1);
        let ended = NoticeTimes {
            turn_ended: Some(times.at + 1),
            ..times.clone()
        };
        let later = times.at + 20 * MINUTE;
        assert!(!due(Some(&times), works, later));
        assert!(due(Some(&ended), works, later));
        assert!(!due(Some(&times), asks, later));
        assert!(!due(Some(&ended), asks, later));

        // A new delivery sets the wait back to ten minutes from the last
        // notice: it waits them out behind a notice just posted, and is
        // due at once behind an older one.
        delivered(&fakes.local, &second, &["ops"]);
        let times = posted(5);
        assert!(!due(Some(&times), waits, times.at + 10 * MINUTE - 1));
        assert!(due(Some(&times), waits, times.at + 10 * MINUTE));
        assert!(due(Some(&times), waits, times.at + 30 * MINUTE));

        // Read by a hand-over recorded by `message`, and by an inbox: unconfirmed, no longer unread, never due.
        engine.hand_over(
            std::slice::from_ref(&second),
            "ops",
            DeliveredBy::Message,
            at,
            false,
        );
        let keys = |deliveries: Vec<&EndDelivery>| -> Vec<String> {
            deliveries
                .into_iter()
                .map(|delivery| delivery.key.clone())
                .collect()
        };
        assert_eq!(
            keys(unread(&owes(&engine), "ops")),
            std::slice::from_ref(&first)
        );
        engine.hand_over(
            std::slice::from_ref(&first),
            "ops",
            DeliveredBy::Inbox,
            at,
            false,
        );
        assert!(unread(&owes(&engine), "ops").is_empty());
        assert_eq!(
            keys(unconfirmed(&owes(&engine), "ops")),
            [first.clone(), second.clone()]
        );
        assert!(!due(Some(&times), waits, times.at + 10_000 * MINUTE));

        // Expired: unread and due as any other, and gone once confirmed.
        let third = "message/ops/00000003".to_string();
        delivered(&fakes.local, &third, &["ops"]);
        fakes.host.advance(seconds("2027-01-01T00:00:00Z").unwrap());
        let owing = owes(&engine);
        assert!(owing.deliveries[&third].owed[0].expired);
        assert_eq!(keys(unread(&owing, "ops")), std::slice::from_ref(&third));
        assert!(due(None, asks, fakes.host.now()));
        engine.confirm("ops", &[third]);
        assert!(unconfirmed(&owes(&engine), "ops").is_empty());
        assert!(!due(None, waits, fakes.host.now()));
    }

    #[test]
    fn a_position_moves_forward_only() {
        // deliveries' "A position moves forward only": `ops` confirms the
        // delivery numbered 5, then the one numbered 3, both naming it and
        // both in one store; its position there stands at 5 after each,
        // and the second commits nothing and answers that the position
        // stands at 5
        // (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
        let (engine, fakes) = engine();
        for n in 1..=5 {
            delivered(&fakes.local, &format!("fix--one/0a1b2c3d/{n}"), &["ops"]);
        }
        let now = fakes.host.now();
        let fifth = Position {
            drive: "local".into(),
            number: 5,
            key: "fix--one/0a1b2c3d/5".into(),
            at: now,
        };
        let first = engine.confirm("ops", &["fix--one/0a1b2c3d/5".into()]);
        assert_eq!(
            first,
            Answer::Confirmed {
                recipient: "ops".into(),
                confirmed: vec![KeyConfirmed {
                    key: "fix--one/0a1b2c3d/5".into(),
                    at: now,
                    moved: true,
                    before: false,
                }],
                position: Some(fifth.clone()),
            }
        );
        let taken = fakes.local.taken().len();
        let second = engine.confirm("ops", &["fix--one/0a1b2c3d/3".into()]);
        assert_eq!(
            second,
            Answer::Confirmed {
                recipient: "ops".into(),
                confirmed: vec![KeyConfirmed {
                    key: "fix--one/0a1b2c3d/3".into(),
                    at: now,
                    moved: false,
                    before: true,
                }],
                position: Some(fifth.clone()),
            }
        );
        assert_eq!(fakes.local.taken().len(), taken, "the second committed");
        assert_eq!(engine.owing().position("local", "ops"), Some(&fifth));
    }

    #[test]
    fn a_hand_over_moves_no_position() {
        // deliveries' "A hand-over moves nothing": an end numbered 2 handed
        // to `ops` by notice, then by its inbox, then by a wait, none
        // confirming it; `ops`'s position stays none, and the end stays
        // owed to `ops`
        // (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
        let (engine, fakes) = engine();
        delivered(
            &fakes.local,
            "fix--one/0a1b2c3d/stage/plan/1/delivered",
            &["east/planner"],
        );
        let key = "fix--one/0a1b2c3d/stage/code/1/delivered".to_string();
        delivered(&fakes.local, &key, &["ops"]);
        for by in [DeliveredBy::Notice, DeliveredBy::Inbox, DeliveredBy::Wait] {
            let at = fakes.host.now();
            let handed = engine.hand_over(std::slice::from_ref(&key), "ops", by, at, false);
            assert_eq!(handed, vec![Ok(true)], "{by:?}");
        }
        let owes = engine.owing();
        let delivery = &owes.deliveries[&key];
        assert_eq!((delivery.drive.as_str(), delivery.number), ("local", 2));
        assert_eq!(owes.position("local", "ops"), None, "ops's position");
        assert_eq!(
            delivery
                .owed
                .iter()
                .map(|owed| owed.recipient.as_str())
                .collect::<Vec<_>>(),
            vec!["ops"]
        );
        assert_eq!(delivery.handovers.len(), 3);
        assert!(delivery.confirmed.is_empty());
    }

    #[test]
    fn a_confirm_on_receipt_never_passes_a_delivery_it_did_not_give() {
        // A call that confirms on receipt confirms the run it gave: over
        // every store of up to 8 deliveries past one recipient's position,
        // each not owed to it, owed and not given, or owed and given by a
        // call, no delivery owed and not given lies at or before the
        // number confirmed, and every given delivery before the first not
        // given lies at or before it
        // (a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position).
        let mut feeds = 0;
        for length in 0..=8u32 {
            for mut feed in 0..3u32.pow(length) {
                let (mut owed, mut given) = (vec![], vec![]);
                for number in 1..=u64::from(length) {
                    match feed % 3 {
                        1 => owed.push(number),
                        2 => {
                            owed.push(number);
                            given.push(number);
                        }
                        _ => {}
                    }
                    feed /= 3;
                }
                let confirmed = confirmed_on_receipt(&owed, &given);
                let first_not_given = owed.iter().find(|number| !given.contains(number));
                for number in owed.iter().filter(|number| !given.contains(number)) {
                    assert!(
                        confirmed.is_none_or(|confirmed| *number > confirmed),
                        "owed {owed:?}, given {given:?}: {number} passed by {confirmed:?}"
                    );
                }
                for number in given
                    .iter()
                    .filter(|number| first_not_given.is_none_or(|first| *number < first))
                {
                    assert!(
                        confirmed.is_some_and(|confirmed| *number <= confirmed),
                        "owed {owed:?}, given {given:?}: {number} left past {confirmed:?}"
                    );
                }
                assert!(confirmed.is_none_or(|confirmed| given.contains(&confirmed)));
                feeds += 1;
            }
        }
        assert_eq!(feeds, (0..=8).map(|length| 3u32.pow(length)).sum::<u32>());
    }

    #[test]
    fn a_watchs_settles_read_after_the_last_number() {
        // An engine reads a store's delivery events whole once, then only
        // after the last number it read: three ends delivered for `ops`,
        // read once from 0; read again with nothing committed since,
        // after the third's number, giving nothing new; and, once a
        // second command confirms one of the ends, read after it again,
        // giving the confirm alone
        // (a-reader-keeps-its-own-position; core.15, core.17).
        let (engine, fakes) = engine();
        for n in 1..=3 {
            delivered(
                &fakes.local,
                &format!("fix--{n}/0a1b2c3d/stage/code/1/delivered"),
                &["ops"],
            );
        }
        fakes.local.log.clear();
        let first = engine.owing();
        assert_eq!(first.deliveries.len(), 3);
        assert_eq!(fakes.local.log.of("deliveries"), ["deliveries 0"]);
        let again = engine.owing();
        assert_eq!(again.deliveries, first.deliveries);
        assert_eq!(
            fakes.local.log.of("deliveries"),
            ["deliveries 0", "deliveries 3"]
        );
        let second = built(&fakes.store, &fakes.drives, &fakes.host);
        let confirmed = second.confirm("ops", &["fix--2/0a1b2c3d/stage/code/1/delivered".into()]);
        assert!(confirmed.refusal().is_none(), "{confirmed:?}");
        let third = engine.owing();
        // The second command's engine reads the store from 0, once, and
        // after its last number once it committed its confirm; the first
        // reads after its own last number.
        assert_eq!(
            fakes.local.log.of("deliveries"),
            [
                "deliveries 0",
                "deliveries 3",
                "deliveries 0",
                "deliveries 3",
                "deliveries 3"
            ]
        );
        let read = engine.read_store("local").unwrap();
        let names: Vec<&str> = read.events[3..]
            .iter()
            .map(|numbered| numbered.event.name())
            .collect();
        assert_eq!(names, ["Confirmation", "Known"], "the confirm alone");
        assert_eq!(
            third
                .position("local", "ops")
                .map(|position| position.number),
            Some(2)
        );
    }

    #[test]
    fn an_end_the_cloud_has_not_confirmed_is_handed_over_once() {
        // With the cloud away, an end of this computer is pending from its
        // commit; its confirm ends that, and a second confirm writes nothing.
        // Then the cloud puts another computer's events before both: the end
        // has a higher number, is the same end, and is pending for nobody
        // (a-host-acts-only-on-the-deliveries-its-own-copy-of-a-store-committed).
        let (engine, fakes) = engine();
        fakes.local.hold_settling();
        delivered(&fakes.local, &key(1), &["ops"]);
        let pending = |read: &Owing| -> Vec<(String, u64)> {
            unconfirmed(read, "ops")
                .into_iter()
                .map(|end| (end.key.clone(), end.number))
                .collect()
        };
        assert_eq!(pending(&engine.owing()), [(key(1), 1)]);
        // A reader with storage of its own waits for the settled order.
        let settled = |engine: &Engine| match engine.read_after("ops", Some("local"), 0) {
            Answer::ReadAfter { deliveries, .. } => deliveries.len(),
            other => panic!("{other:?}"),
        };
        assert_eq!(settled(&engine), 0);
        assert!(engine.confirm("ops", &[key(1)]).refusal().is_none());
        assert_eq!(pending(&engine.owing()), []);
        let held = fakes.local.unsettled().len();
        assert!(engine.confirm("ops", &[key(1)]).refusal().is_none());
        engine.owing();
        assert_eq!(fakes.local.unsettled().len(), held, "the store grew");

        let other = FakeDriveStore::default();
        delivered(&other, "fix--9/0a1b2c3d/stage/code/1/delivered", &["ops"]);
        fakes.local.commit_as_another_host(&other.events());
        assert_eq!(pending(&engine.owing()), []);
        fakes.local.settle();
        let read = engine.owing();
        assert_eq!(pending(&read), []);
        assert_eq!(read.deliveries.get(&key(1)).map(|end| end.number), Some(2));
        assert_eq!(settled(&engine), 1);

        // The next end is handed over, whatever number the first had.
        delivered(&fakes.local, &key(2), &["ops"]);
        let next: Vec<String> = pending(&engine.owing())
            .into_iter()
            .map(|end| end.0)
            .collect();
        assert_eq!(next, [key(2)]);
    }

    /// The key of the code end of the fix `n`.
    fn key(n: usize) -> String {
        format!("fix--{n}/0a1b2c3d/stage/code/1/delivered")
    }

    /// `count` engines over `fakes`, each built apart with the one memory
    /// of the deliveries read, as flume host builds them.
    fn sharing(fakes: &Fakes, count: usize) -> Vec<Engine> {
        let reading = Arc::new(DeliveriesRead::default());
        (0..count)
            .map(|_| {
                built(&fakes.store, &fakes.drives, &fakes.host)
                    .with_deliveries_read(reading.clone())
            })
            .collect()
    }

    /// The numbers of the events `engine` reads of the store of `local`.
    fn numbers(engine: &Engine) -> Vec<u64> {
        let read = engine.read_store("local").expect("the store read");
        assert_eq!(
            read.settled,
            read.events.last().map_or(0, |e| e.number.get())
        );
        read.events.iter().map(|e| e.number.get()).collect()
    }

    /// How many reads after 0 the store took.
    fn from_0(store: &FakeDriveStore) -> usize {
        let asked = store.log.of("deliveries");
        asked.iter().filter(|ask| *ask == "deliveries 0").count()
    }

    #[test]
    fn many_engines_at_once_read_a_store_from_0_once() {
        // Sixteen engines of one memory ask at once for a store that
        // nobody has read, the first read held until each has begun: one
        // reads it from 0, and each other reads after the last number
        // itself (a-reader-keeps-its-own-position, one-read-in-flight).
        use std::sync::atomic::{AtomicUsize, Ordering};
        let (_, fakes) = engine();
        delivered(&fakes.local, &key(1), &["ops"]);
        fakes.local.log.clear();
        let engines = sharing(&fakes, 16);
        let begun = Arc::new(AtomicUsize::new(0));
        let all = begun.clone();
        fakes.local.after_next_deliveries(move || {
            while all.load(Ordering::SeqCst) < 16 {
                std::thread::yield_now();
            }
        });
        std::thread::scope(|scope| {
            for engine in &engines {
                scope.spawn(|| {
                    begun.fetch_add(1, Ordering::SeqCst);
                    assert_eq!(numbers(engine), [1]);
                });
            }
        });
        assert_eq!(from_0(&fakes.local), 1);
        assert_eq!(fakes.local.log.of("deliveries").len(), 16);
    }

    #[test]
    fn a_first_read_that_fails_or_panics_leaves_the_turn_to_the_next() {
        let (_, fakes) = engine();
        delivered(&fakes.local, &key(1), &["ops"]);
        let engines = sharing(&fakes, 3);
        fakes.local.unreadable(Some("the disk is gone"));
        let why = engines[0].read_store("local").unwrap_err();
        assert!(why.contains("the disk is gone"), "{why}");
        fakes.local.unreadable(None);
        fakes
            .local
            .after_next_deliveries(|| panic!("a read that panics"));
        let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            engines[1].read_store("local")
        }));
        assert!(panicked.is_err());
        assert_eq!(numbers(&engines[2]), [1]);
        assert_eq!(numbers(&engines[0]), [1]);
        assert_eq!(from_0(&fakes.local), 3, "two that failed, and one");
    }

    #[test]
    fn a_store_opened_again_is_read_from_0() {
        // A read of the old opening that ends once the store is opened
        // again writes nothing to the memory, before the new opening was
        // read and after.
        let (_, fakes) = engine();
        for n in 1..=2 {
            delivered(&fakes.local, &key(n), &["ops"]);
        }
        let mut engines = sharing(&fakes, 2);
        let (late, engine) = (engines.remove(0), engines.remove(0));
        let engine = Arc::new(engine);
        assert_eq!(numbers(&late), [1, 2]);
        delivered(&fakes.local, &key(3), &["ops"]);
        let (drives, reads) = (fakes.drives.clone(), engine.clone());
        fakes.local.after_next_deliveries(move || {
            let again = drives.open_again("local");
            for n in 4..=8 {
                delivered(&again, &key(n), &["ops"]);
            }
            assert_eq!(numbers(&reads), [1, 2, 3, 4, 5]);
        });
        assert_eq!(numbers(&late), [1, 2, 3], "the old opening's events");
        let again = fakes.drives.local();
        assert_eq!(again.log.of("deliveries"), ["deliveries 0"]);
        assert_eq!(numbers(&late), [1, 2, 3, 4, 5]);
        assert!(engine.owing().deliveries.contains_key(&key(8)));
        assert_eq!(from_0(&again), 1);

        let drives = fakes.drives.clone();
        again.after_next_deliveries(move || {
            delivered(&drives.open_again("local"), &key(9), &["ops"]);
        });
        delivered(&again, &key(10), &["ops"]);
        assert_eq!(numbers(&late), [1, 2, 3, 4, 5, 6]);
        assert_eq!(numbers(&late), [1], "the new opening, whole");
    }

    #[test]
    fn a_slower_read_never_replaces_a_newer_one() {
        // One engine's read after 1 gives 2, and before it ends another
        // engine commits 3 and reads it: the slower read joins the newer
        // reading. The second read runs while the first is in flight, so
        // no lock of the memory is held while the store is read.
        let (_, fakes) = engine();
        delivered(&fakes.local, &key(1), &["ops"]);
        let mut engines = sharing(&fakes, 2);
        let (slow, quick) = (engines.remove(0), engines.remove(0));
        assert_eq!(numbers(&slow), [1]);
        delivered(&fakes.local, &key(2), &["ops"]);
        let local = fakes.local.clone();
        fakes.local.after_next_deliveries(move || {
            delivered(&local, &key(3), &["ops"]);
            assert_eq!(numbers(&quick), [1, 2, 3]);
        });
        assert_eq!(numbers(&slow), [1, 2, 3]);
        fakes.local.log.clear();
        assert_eq!(numbers(&slow), [1, 2, 3]);
        assert_eq!(fakes.local.log.of("deliveries"), ["deliveries 3"]);
    }

    #[test]
    fn a_delivery_one_engine_commits_is_owed_in_the_next_ones_answer() {
        // What is owed is worked out once for one reading and one second,
        // whichever engine asks, and again once a delivery is committed.
        let (_, fakes) = engine();
        delivered(&fakes.local, &key(1), &["ops"]);
        let engines = sharing(&fakes, 2);
        let first = engines[0].owing();
        assert!(Arc::ptr_eq(&first, &engines[1].owing()), "worked out once");
        let Ok(Recorded::Add(delivery)) = weir_delivery::record(
            &[],
            &key(2),
            "an end",
            &["ops"],
            "2026-11-08T15:02:00Z",
            604_800,
        ) else {
            panic!("no delivery was recorded");
        };
        engines[0]
            .commit_deliveries("local", &[delivery.into()])
            .expect("the commit taken");
        let owes = engines[1].owing();
        assert_eq!(owes.deliveries[&key(2)].owed[0].recipient, "ops");
        assert_eq!(from_0(&fakes.local), 1);
    }

    /// The place `fix--one` seeded in `fakes.local` and put in the store,
    /// live, its ends none.
    fn live(fakes: &Fakes) -> (PlaceId, HeldState) {
        let id = PlaceId::new("/r/places/fix--one");
        let held = document(&id.0, Phase::Live);
        fakes.store.put(&id, held.clone());
        (id, held)
    }

    #[test]
    fn an_ends_delivery_is_committed_with_the_write_that_records_it() {
        // drive-stores' "An end's delivery is committed with the write that
        // records the end": the write that records the end of a dropped place commits its
        // `v4.Delivery` under its key before the write lands, and marks the
        // end recorded; where the store refuses it, nothing is written, and
        // the end is recorded with its delivery by the next write that
        // reads it again
        // (an-ends-delivery-is-committed-with-the-write-that-records-the-end).
        let (engine, fakes) = engine();
        let (id, held) = live(&fakes);
        let key = held.place.delivery_key(&dropped().of).unwrap();
        fakes
            .local
            .refuse_holding("v4.Delivery", Some("the store is shut"));
        let refused = engine.update(&id, |held| {
            drop_it(held);
            Step::Write(())
        });
        assert_eq!(refused, None, "a write whose delivery the store refused");
        assert!(fakes.store.held(&id).unwrap().ends.is_empty());
        fakes.local.refuse_holding("v4.Delivery", None);
        let commits = fakes.local.taken().len();
        let written = engine.update(&id, |held| {
            drop_it(held);
            Step::Write(())
        });
        assert_eq!(written, Some(()));
        let taken = fakes.local.taken().split_off(commits);
        let names: Vec<_> = taken
            .iter()
            .flatten()
            .map(flume_events::Event::name)
            .collect();
        assert_eq!(taken.len(), 1, "one commit: {names:?}");
        assert_eq!(names, ["v10.PlaceEnded", "v4.Delivery"]);
        let ends = fakes.store.held(&id).unwrap().ends;
        assert_eq!(ends.len(), 1);
        assert!(ends[0].delivery_recorded);
        assert_eq!(delivery_keys(&fakes.local), vec![key.clone()]);
        let owes = engine.owing();
        assert_eq!(owes.deliveries[&key].readers, ["ops"]);
        let logged: Vec<String> = fakes
            .host
            .logged
            .calls()
            .into_iter()
            .filter(|line| line.starts_with("recorded the delivery"))
            .collect();
        assert_eq!(logged.len(), 1, "{logged:?}");
        assert!(
            logged[0].starts_with(&format!(
                "recorded the delivery {key}, numbered 6 in the store of the drive local, of \
                 /r/places/fix--one, owed to ops, expiring at "
            )),
            "{logged:?}"
        );
    }

    #[test]
    fn a_write_made_again_commits_one_delivery() {
        // drive-stores' "A write read again after a moved version": a write
        // that records the end of a dropped place commits its delivery, finds its version
        // moved, and is made again; the store holds one `v4.Delivery`
        // under the end's key, and the log names it once
        // (a-delivery-is-recorded-once-per-key-and-never-changes).
        let (engine, fakes) = engine();
        let (id, held) = live(&fakes);
        let key = held.place.delivery_key(&dropped().of).unwrap();
        let (moving, at) = (fakes.store.clone(), id.clone());
        fakes.store.before_next_write(move || {
            let mut moved = moving.held(&at).unwrap();
            moved.failures.clear();
            moving.put(&at, moved);
        });
        let written = engine.update(&id, |held| {
            drop_it(held);
            Step::Write(())
        });
        assert_eq!(written, Some(()));
        assert_eq!(delivery_keys(&fakes.local), [key]);
        assert!(fakes.store.held(&id).unwrap().ends[0].delivery_recorded);
        let recorded = fakes
            .host
            .logged
            .calls()
            .into_iter()
            .filter(|line| line.starts_with("recorded the delivery"))
            .count();
        assert_eq!(recorded, 1);
    }

    #[test]
    fn a_message_is_a_delivery_of_the_store_of_the_host() {
        // deliveries' "A message recorded": a message to `east/planner` is
        // one `v4.Delivery` of flume's store of the host, keyed
        // `message/east/planner/<token>`, its one reader the address, none
        // in the store of `local` or of an attached drive, and given with
        // `host` as the drive of its store, a path in its words as it was
        // written, while no event of any drive's store holds them; and a store of the host that
        // speaks no version of deliveries records none, refusing the
        // message and naming `flume_host`
        // (a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host).
        let (engine, fakes) = engine();
        let attached = fakes.drives.open("east");
        let words = "the nightly job failed: read /Users/ada/work/spring/night.log";
        let key = engine
            .record_message("east/planner", Some("ops"), words)
            .unwrap();
        assert!(key.starts_with("message/east/planner/"), "{key}");
        assert_eq!(delivery_keys(&fakes.drives.host()), vec![key.clone()]);
        assert!(delivery_keys(&fakes.local).is_empty());
        assert!(delivery_keys(&attached).is_empty());
        assert!(
            fakes
                .host
                .logged
                .calls()
                .iter()
                .any(|line| line.starts_with(&format!(
                    "recorded the delivery {key}, numbered 1 in the store of the host, flume_host,"
                ))),
            "{:?}",
            fakes.host.logged.calls()
        );
        let owes = engine.owing();
        let message = &owes.deliveries[&key];
        assert_eq!(message.drive, HOST_STORE);
        assert_eq!(message.readers, ["east/planner"]);
        assert_eq!(message.message, format!("ops messages:\n{words}"));
        for store in [&fakes.local, &attached] {
            let events = format!("{:?}", store.events());
            assert!(!events.contains("night.log"), "{events}");
        }

        let (unspoken, fakes) = self::engine();
        fakes.drives.host().speak(&every_version_but(DELIVERIES));
        let refused = unspoken
            .record_message("east/planner", None, "look")
            .unwrap_err();
        assert!(refused.contains("was not recorded"), "{refused}");
        assert!(refused.contains("flume_host"), "{refused}");
        assert!(
            fakes.drives.host().taken().is_empty(),
            "{:?}",
            commits(&fakes.drives.host())
        );
        assert!(fakes.local.taken().is_empty());
    }

    #[test]
    fn a_confirm_commits_in_the_store_that_holds_its_key() {
        // end-delivery's "A recipient confirms an end by its key", over two
        // stores, and deliveries' "One position in each store": `ops`
        // confirming the key of an end of an attached drive commits its
        // confirm in that drive's store alone, its position there moving
        // and its position in the store of the host staying none, the
        // message there still owed; a key no store holds is refused naming
        // the key, and nothing is committed
        // (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
        let (engine, fakes) = engine();
        let attached = fakes.drives.open("east");
        let end = "fix--one/0a1b2c3d/stage/code/1/delivered".to_string();
        let message = "message/east/ops/1b2c3d4e".to_string();
        let host = fakes.drives.host();
        delivered(&attached, &end, &["ops"]);
        delivered(&host, &message, &["ops"]);
        let (host_taken, attached_taken) = (host.taken().len(), attached.taken().len());
        let answer = engine.confirm("ops", std::slice::from_ref(&end));
        let Answer::Confirmed { position, .. } = &answer else {
            panic!("{answer:?}");
        };
        assert_eq!(
            position
                .as_ref()
                .map(|position| (position.drive.as_str(), position.number)),
            Some(("east", 1))
        );
        assert_eq!(
            host.taken().len(),
            host_taken,
            "the store of the host committed"
        );
        assert!(fakes.local.taken().is_empty(), "local committed");
        assert_eq!(
            commits(&attached)[attached_taken..],
            [vec!["v4.Confirmation".to_string(), "v4.Known".to_string()]]
        );
        let owes = engine.owing();
        assert_eq!(owes.position("east", "ops").map(|p| p.number), Some(1));
        assert_eq!(owes.position(HOST_STORE, "ops"), None);
        assert_eq!(owes.deliveries[&message].drive, HOST_STORE);
        assert!(owes.deliveries[&message]
            .owed
            .iter()
            .any(|owed| owed.recipient == "ops"));
        let refused = engine.confirm("ops", &["fix--none/0a1b2c3d/over/done".into()]);
        let why = refused.refusal().expect("refused").to_string();
        assert!(
            why.contains("fix--none/0a1b2c3d/over/done") && why.contains("`key`"),
            "{why}"
        );
        assert_eq!(host.taken().len(), host_taken);
        assert!(fakes.local.taken().is_empty());
    }

    /// The store cannot be read at its next read of the deliveries, for
    /// "the store is shut", and can at each after it.
    fn unreadable_once(store: &Arc<FakeDriveStore>) {
        store.unreadable(Some("the store is shut"));
        let again = store.clone();
        store.after_next_deliveries(move || again.unreadable(None));
    }

    /// Keeps a caller's watch over the host, so no command settles first
    /// and each reads the stores only for itself.
    fn watched(fakes: &Fakes) {
        fakes.store.put_host(
            &flume_seams::HostKey::Watch,
            flume_seams::HostDocument::Watch(flume_seams::Watched {
                began: 1_000_000,
                ended: Some(1_000_000),
                bound: 1_000_000,
                by: None,
                own: true,
            }),
        );
    }

    #[test]
    fn a_confirm_of_an_unread_stores_key_says_the_store_was_not_read() {
        // deliveries' "A confirm while a store cannot be read": the refusal
        // names the store and why, says that nothing was confirmed and that
        // the command can run again, and never that no delivery is
        // recorded; a key before it in a store that was read is confirmed;
        // and once every store is read, a key none holds is refused in
        // weir's words
        // (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
        let (engine, fakes) = engine();
        let host = fakes.drives.host();
        let message = "message/east/ops/1b2c3d4e".to_string();
        delivered(&fakes.local, &key(1), &["ops"]);
        delivered(&host, &message, &["ops"]);
        let taken = fakes.local.taken().len();
        fakes.local.unreadable(Some("the store is shut"));

        let refused = engine.confirm("ops", &[key(1)]);
        let why = refused.refusal().expect("refused").to_string();
        for words in [
            key(1).as_str(),
            "flume_local",
            "the store is shut",
            "nothing was confirmed",
            "the same command can run again",
        ] {
            assert!(why.contains(words), "{words}: {why}");
        }
        assert!(!why.contains("no delivery is recorded"), "{why}");
        assert_eq!(fakes.local.taken().len(), taken, "local committed");

        let refused = engine.confirm("ops", &[message.clone(), key(1)]);
        let why = refused.refusal().expect("refused").to_string();
        assert!(
            why.contains(&format!("the keys before it were confirmed: {message}"))
                && why.contains("the store is shut")
                && !why.contains("nothing was confirmed"),
            "{why}"
        );
        assert!(owes(&engine).position(HOST_STORE, "ops").is_some());

        fakes.local.unreadable(None);
        let refused = engine.confirm("ops", &[key(9)]);
        let why = refused.refusal().expect("refused").to_string();
        assert!(
            why.contains("no delivery is recorded") && !why.contains("run again"),
            "{why}"
        );
        assert!(engine.confirm("ops", &[key(1)]).refusal().is_none());
    }

    #[test]
    fn a_confirm_while_the_drives_cannot_be_read_says_so() {
        // deliveries' "The host's drives cannot be read": with no list of
        // the drives no store of one was read, so none can say that it
        // holds no delivery under the key.
        let (engine, fakes) = engine();
        delivered(&fakes.local, &key(1), &["ops"]);
        fakes.drives.unlisted(Some("flume host gave no answer"));
        let refused = engine.confirm("ops", &[key(1)]);
        let why = refused.refusal().expect("refused").to_string();
        assert!(
            why.contains("flume host gave no answer")
                && why.contains("nothing was confirmed")
                && !why.contains("no delivery is recorded"),
            "{why}"
        );
        watched(&fakes);
        let answer = to_value(engine.inbox("ops", None, true)).unwrap();
        let unread = &answer["inbox"]["cannot_read"][0];
        assert!(unread.get("drive").is_none(), "{answer}");
        assert!(
            unread["why"]
                .as_str()
                .is_some_and(|why| why.contains("flume host gave no answer")),
            "{answer}"
        );
        fakes.drives.unlisted(None);
        assert!(engine.confirm("ops", &[key(1)]).refusal().is_none());
    }

    #[test]
    fn a_hand_over_of_an_unread_stores_key_says_the_store_was_not_read() {
        // deliveries' "A hand-over while a store cannot be read".
        let (engine, fakes) = engine();
        delivered(&fakes.local, &key(1), &["ops"]);
        let taken = fakes.local.taken().len();
        let hand_over = |key: String| {
            engine
                .hand_over(&[key], "ops", DeliveredBy::Inbox, 1_000_000, true)
                .remove(0)
        };
        fakes.local.unreadable(Some("the store is shut"));
        let why = hand_over(key(1)).unwrap_err();
        for words in [
            key(1).as_str(),
            "flume_local",
            "the store is shut",
            "nothing was handed over or confirmed",
            "the same command can run again",
        ] {
            assert!(why.contains(words), "{words}: {why}");
        }
        assert!(!why.contains("no delivery is recorded"), "{why}");
        assert_eq!(fakes.local.taken().len(), taken, "local committed");
        fakes.local.unreadable(None);
        let why = hand_over(key(9)).unwrap_err();
        assert!(
            why.contains("no delivery is recorded") && !why.contains("run again"),
            "{why}"
        );
        assert_eq!(hand_over(key(1)), Ok(true));
    }

    #[test]
    fn a_hand_over_that_handed_nothing_keeps_the_notices_times() {
        // message-delivery's times of a recipient's notices stand where the
        // store could not be read at the hand-over, though it can be read
        // right after, and go once the delivery is handed over
        // (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
        let (engine, fakes) = engine();
        delivered(&fakes.local, &key(1), &["ops"]);
        fakes.store.put_host(
            &flume_seams::HostKey::Notices {
                recipient: "ops".into(),
            },
            flume_seams::HostDocument::Notices(NoticeTimes {
                at: 1_000_000,
                again: 2,
                turn_ended: None,
            }),
        );
        let hand_over = || {
            engine
                .hand_over(&[key(1)], "ops", DeliveredBy::Inbox, 1_000_000, false)
                .remove(0)
        };
        unreadable_once(&fakes.local);
        assert!(hand_over().is_err());
        assert_eq!(engine.notice_times("ops").map(|times| times.again), Some(2));
        assert_eq!(hand_over(), Ok(true));
        assert_eq!(engine.notice_times("ops"), None);
    }

    /// A live place of `local` whose end is owed to `ops`, its delivery in
    /// the store of `local`, and that delivery's key.
    fn owed_end(fakes: &Fakes) -> String {
        let id = PlaceId::new("/r/places/fix--one");
        let over = flume_seams::Over::Done;
        let mut held = document(&id.0, Phase::Over { over, kept: None });
        let mut nothing = end(EndOf::Nothing {
            words: "nothing left to do".into(),
            head: Some(commit(1)),
        });
        nothing.delivery_recorded = true;
        held.ends = vec![nothing];
        let key = held.place.delivery_key(&held.ends[0].of).unwrap();
        fakes.store.put(&id, held);
        delivered(&fakes.local, &key, &["ops"]);
        key
    }

    #[test]
    fn an_inbox_says_which_store_it_could_not_read() {
        // end-delivery's "An inbox over a store that cannot be read": it
        // gives the first store's end by its key, and names the drive of
        // the other with why; and an inbox that gives nothing says so too.
        // A session's start says it beside what it gives, and says nothing
        // where it gives nothing, as where flume does not answer.
        let (engine, fakes) = engine();
        watched(&fakes);
        let read = owed_end(&fakes);
        let east = fakes.drives.open("east");
        delivered(&east, "message/east/ops/1b2c3d4e", &["ops"]);
        east.unreadable(Some("the store is shut"));
        let answers = [1, 0].map(|ends| (ends, engine.inbox("ops", None, true)));
        let words = crate::session_words(&answers[0].1).expect("words");
        assert!(words.contains("the store is shut"), "{words}");
        assert_eq!(crate::session_words(&answers[1].1), None);
        for (ends, answer) in answers {
            let answer = to_value(answer).unwrap();
            let given = answer["inbox"]["ends"].as_array().unwrap();
            assert_eq!(given.len(), ends, "{answer}");
            assert!(given.iter().all(|end| end["end"]["delivery"] == read));
            let unread = &answer["inbox"]["cannot_read"];
            assert_eq!(unread.as_array().map(Vec::len), Some(1), "{answer}");
            assert_eq!(unread[0]["drive"], "east");
            assert!(
                unread[0]["why"]
                    .as_str()
                    .is_some_and(|why| why.contains("the store is shut")),
                "{answer}"
            );
        }
        east.unreadable(None);
        let answer = to_value(engine.inbox("ops", None, true)).unwrap();
        assert!(answer["inbox"].get("cannot_read").is_none(), "{answer}");
        assert_eq!(answer["inbox"]["messages"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn an_inbox_names_what_it_read_and_could_not_hand_over() {
        // end-delivery's "A store read once and not again by one inbox": the
        // store gives an end and a message at the inbox's first reading and
        // cannot be read at the hand-over, so each is named with why, given
        // neither as an end nor as a message, and owed still.
        let (engine, fakes) = engine();
        watched(&fakes);
        let end = owed_end(&fakes);
        let message = "message/east/ops/1b2c3d4e";
        delivered(&fakes.local, message, &["ops"]);
        let shut = fakes.local.clone();
        fakes
            .local
            .after_next_deliveries(move || shut.unreadable(Some("the store is shut")));
        let answer = engine.inbox("ops", None, true);
        let given = to_value(&answer).unwrap();
        let inbox = &given["inbox"];
        assert_eq!(inbox["ends"], json!([]), "{given}");
        assert_eq!(inbox["messages"], json!([]), "{given}");
        let left: Vec<(&str, &str)> = inbox["not_handed"]
            .as_array()
            .expect("what was not handed over")
            .iter()
            .map(|left| (left["key"].as_str().unwrap(), left["why"].as_str().unwrap()))
            .collect();
        assert_eq!(
            left.iter().map(|(key, _)| *key).collect::<Vec<_>>(),
            [end.as_str(), message]
        );
        assert!(
            left.iter()
                .all(|(_, why)| why.contains("the store is shut")),
            "{given}"
        );
        assert_eq!(inbox["cannot_read"][0]["drive"], "local", "{given}");
        let words = crate::session_words(&answer).expect("words");
        assert!(words.contains(message), "{words}");
        fakes.local.unreadable(None);
        let again = to_value(engine.inbox("ops", None, true)).unwrap();
        assert_eq!(again["inbox"]["ends"].as_array().unwrap().len(), 1);
        assert_eq!(again["inbox"]["messages"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn a_reading_is_the_same_whatever_the_words_of_an_unread_store() {
        // One reading and the next, the store unread in both for a why in
        // other words, share what they owe
        // (a-reader-keeps-its-own-position).
        let (engine, fakes) = engine();
        fakes.local.unreadable(Some("no answer within 60s"));
        let first = engine.owing();
        fakes.local.unreadable(Some("no answer within 61s"));
        assert!(Arc::ptr_eq(&first, &engine.owing()));
        fakes.local.unreadable(None);
        assert!(!Arc::ptr_eq(&first, &engine.owing()));
    }

    #[test]
    fn a_read_after_names_its_drive() {
        // command-line's "A read after a position through the binary" and
        // "--after refused beside a place or --confirm": on a host that
        // serves `local` alone a read after 0 needs no drive and gives each
        // delivery with its drive and number; once an attached drive is
        // served, one naming no drive is refused naming `--drive` and each
        // drive, and one naming the attached drive reads its store
        // (a-reader-keeps-its-own-position).
        let (engine, fakes) = engine();
        fakes.host.set_readers_with_storage(&["runner"]);
        delivered(&fakes.local, "fix--one/0a1b2c3d/over/dropped", &["runner"]);
        let Answer::ReadAfter {
            drive,
            deliveries,
            last,
            ..
        } = engine.read_after("runner", None, 0)
        else {
            panic!("no read");
        };
        assert_eq!(drive, "local");
        assert_eq!(
            deliveries
                .iter()
                .map(|read| (read.drive.as_str(), read.number))
                .collect::<Vec<_>>(),
            [("local", 1)]
        );
        assert_eq!(last, 1);
        let attached = fakes.drives.open("east");
        delivered(&attached, "fix--two/1b2c3d4e/over/dropped", &["runner"]);
        let refused = engine.read_after("runner", None, 0);
        let why = refused.refusal().expect("refused").to_string();
        assert!(
            why.contains("--drive") && why.contains("east") && why.contains("local"),
            "{why}"
        );
        let Answer::ReadAfter {
            drive, deliveries, ..
        } = engine.read_after("runner", Some("east"), 0)
        else {
            panic!("no read");
        };
        assert_eq!(drive, "east");
        assert_eq!(deliveries[0].key, "fix--two/1b2c3d4e/over/dropped");
        assert_eq!(deliveries[0].drive, "east");
    }

    #[test]
    fn a_tidied_document_stays_while_its_store_cannot_be_read() {
        // end-delivery's "A tidied place's document stays while an end is
        // pending for a recipient": a tidied document whose one end, its
        // done, `ops` confirmed stays while the store of its drive cannot
        // be read, its end read owed to `ops` with no key, and is removed
        // once the store can be read again
        // (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
        let (engine, fakes) = engine();
        let id = PlaceId::new("/r/places/fix--one@5");
        let held = document(
            &id.0,
            Phase::Tidied {
                over: Over::Done,
                at: 1_000_000,
                pending_for: vec!["ops".into()],
            },
        );
        let mut held = held;
        let mut done = end(EndOf::Over {
            over: Over::Done,
            words: None,
            head: None,
        });
        done.delivery_recorded = true;
        held.ends = vec![done];
        let key = held.place.delivery_key(&held.ends[0].of).unwrap();
        fakes.store.put(&id, held.clone());
        delivered(&fakes.local, &key, &["ops"]);
        assert!(engine.confirm("ops", &[key]).refusal().is_none());
        fakes.local.unreadable(Some("the store is shut"));
        engine.settle_tidied(&id, &mut crate::Tidied::default());
        fakes.local.unreadable(None);
        assert!(fakes.store.held(&id).is_some(), "removed while unread");
        fakes.local.unreadable(Some("the store is shut"));
        let status = crate::EndStatus::of(&held.ends[0], &held.place, &engine.owing());
        assert_eq!(
            (status.delivery, status.pending_for),
            (None, vec!["ops".to_string()])
        );
        fakes.local.unreadable(None);
        engine.settle_tidied(&id, &mut crate::Tidied::default());
        assert!(fakes.store.held(&id).is_none(), "kept once read");
    }

    #[test]
    fn a_hosts_second_is_written_in_utc_and_read_back() {
        assert_eq!(time(1_794_150_120), "2026-11-08T15:02:00Z");
        assert_eq!(seconds("2026-11-08T15:02:00Z"), Some(1_794_150_120));
        assert_eq!(seconds(&time(1_000_000)), Some(1_000_000));
    }

    #[test]
    fn an_offset_time_reads_back_to_its_instant() {
        assert_eq!(seconds("2026-11-08T10:02:00-05:00"), Some(1_794_150_120));
        assert_eq!(seconds("2026-11-09T00:32:00+09:30"), Some(1_794_150_120));
        assert_eq!(seconds("2026-11-08 15:02"), None);
    }

    /// What one generated event says: which kind, which key, which readers
    /// by the bits of a mask, how far its number lies past the last, and
    /// its time.
    type Said = (u8, usize, u8, u64, u64);

    /// `said` as a store's events: deliveries under few keys, some twice,
    /// and hand-overs, confirms and known names of readers and keys a
    /// delivery may not name.
    fn numbered(said: &[Said]) -> Vec<Numbered> {
        let reader = |mask: u8| format!("reader-{}", mask % 6);
        let mut last = 0;
        said.iter()
            .map(|&(kind, key, mask, past, at)| {
                last += past;
                let key = format!("key-{key}");
                let event = match kind {
                    0..=2 => {
                        let readers: Vec<String> = (0..6)
                            .filter(|bit| (mask | 1 << (key.len() % 6)) & (1 << bit) != 0)
                            .map(reader)
                            .collect();
                        let readers: Vec<&str> = readers.iter().map(String::as_str).collect();
                        match weir_delivery::record(&[], &key, "an end", &readers, &time(at), 60) {
                            Ok(Recorded::Add(delivery)) => delivery.into(),
                            other => panic!("{key} was not recorded: {other:?}"),
                        }
                    }
                    3 => weir_delivery::Event::Handover(weir_delivery::Handover {
                        key: weir_delivery::Key::parse(&key).unwrap(),
                        reader: weir_delivery::Reader::parse(&reader(mask)).unwrap(),
                        by: weir_delivery::Way::parse(
                            ["notice", "wait", "pigeon"][past as usize % 3],
                        )
                        .unwrap(),
                        at: weir_delivery::Time::parse(&time(at), "at").unwrap(),
                    }),
                    4 => weir_delivery::Event::Known(weir_delivery::Known {
                        reader: weir_delivery::Reader::parse(&reader(mask)).unwrap(),
                        known_at: weir_delivery::Time::parse(&time(at), "at").unwrap(),
                    }),
                    _ => weir_delivery::Event::Confirmation(weir_delivery::Confirmation {
                        key: weir_delivery::Key::parse(&key).unwrap(),
                        reader: weir_delivery::Reader::parse(&reader(mask)).unwrap(),
                        at: weir_delivery::Time::parse(&time(at), "at").unwrap(),
                    }),
                };
                Numbered {
                    number: weir_delivery::Number::new(last).unwrap(),
                    writer: "here".into(),
                    event,
                }
            })
            .collect()
    }

    /// Who confirmed `delivery`, one of `deliveries`, by the rule as it is
    /// said: of each reader but `own`, its first confirm, in the order
    /// added, that names a delivery of its own numbered at or past it.
    fn confirmed_by_the_rule(
        events: &[Numbered],
        deliveries: &[EndDelivery],
        delivery: &EndDelivery,
        own: &[String],
    ) -> Vec<ConfirmedBy> {
        let mut by: Vec<ConfirmedBy> = vec![];
        for Numbered { number, event, .. } in events {
            let weir_delivery::Event::Confirmation(confirmation) = event else {
                continue;
            };
            let reader = confirmation.reader.to_string();
            let moves = deliveries.iter().any(|named| {
                named.key == confirmation.key.as_str()
                    && named.number < number.get()
                    && named.number >= delivery.number
                    && named.readers.contains(&reader)
            });
            if moves
                && delivery.readers.contains(&reader)
                && !own.contains(&reader)
                && !by.iter().any(|confirmed| confirmed.recipient == reader)
            {
                by.push(ConfirmedBy {
                    recipient: reader,
                    at: seconds(confirmation.at.as_str()).unwrap(),
                });
            }
        }
        by
    }

    proptest! {
        #[test]
        fn each_reader_owes_or_first_confirmed_each_delivery(
            said in proptest::collection::vec(
                (0u8..12, 0usize..24, any::<u8>(), 1u64..4, 0u64..200),
                0..120,
            ),
            now in 0u64..300,
            own in proptest::collection::vec((0u8..7).prop_map(|n| format!("reader-{n}")), 0..3),
        ) {
            let events = numbered(&said);
            let (deliveries, _, _) = store_owing("local", &events, now, &own).unwrap();
            for delivery in &deliveries {
                let confirmed = confirmed_by_the_rule(&events, &deliveries, delivery, &own);
                prop_assert_eq!(&delivery.confirmed, &confirmed);
                let owed: Vec<OwedTo> = delivery
                    .readers
                    .iter()
                    .filter(|reader| !own.contains(reader))
                    .filter(|reader| !confirmed.iter().any(|by| by.recipient == **reader))
                    .map(|reader| OwedTo {
                        noticed_at: None,
                        recipient: reader.clone(),
                        expired: now >= delivery.expires_at,
                        known: events.iter().any(|numbered| matches!(
                            &numbered.event,
                            weir_delivery::Event::Known(name) if name.reader.as_str() == reader
                        )),
                    })
                    .collect();
                prop_assert_eq!(&delivery.owed, &owed);
            }
        }
    }
}
