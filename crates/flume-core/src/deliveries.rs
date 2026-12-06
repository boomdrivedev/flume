//! flume's store of weir's deliveries (C.7; weir 112): every record of
//! C.8 for the ends of the host's places, in the order added, in the
//! host's one deliveries document, written whole by compare-and-set at the
//! version read (75; core.16, core.17). weir's crate spells and reads each
//! record and answers every call over them; flume spells no field of one
//! (core.4).
//!
//! A record's time is the host clock's seconds written RFC 3339 in UTC,
//! `2026-11-08T15:02:00Z`, and read back to seconds by its instant, so
//! status gives every time in seconds as it gives every other (56).

use crate::answer::and_list;
use crate::ends::notice;
use crate::{lock, Answer, Engine, KeyConfirmed, Step};
use chrono::{DateTime, SecondsFormat, Utc};
use flume_seams::{
    ConfirmedBy, DeliveredBy, Deliveries, Delivery, DeliveryClaim, DeliveryRecord, EndDelivery,
    EndHeld, EndOf, HeldState, HostDocument, HostKey, HostVersioned, OwedTo, Owing, PlaceId,
    Position, Seconds, Secret, Store, Written,
};
use std::collections::BTreeMap;
use std::sync::Arc;
use weir_delivery::{Confirmed, Delivered, Record, Recorded};

/// How many times a write of the host's deliveries reads again on a
/// moved version before it says so (75).
pub const TRIES: usize = 32;

/// weir's store seam over flume's store: the host's deliveries document,
/// read whole and added to at the version read (weir 112, 113).
pub struct HostDeliveries<'a> {
    store: &'a dyn Store,
}

impl<'a> HostDeliveries<'a> {
    /// The host's deliveries in `store`.
    pub fn new(store: &'a dyn Store) -> Self {
        HostDeliveries { store }
    }
}

impl weir_delivery::Store for HostDeliveries<'_> {
    type Error = String;

    /// The document's records alone, its claims flume's own (C.7).
    fn read(&self) -> Result<Vec<Record>, String> {
        read(self.store).map(|(_, records)| records)
    }

    /// `records` added after the others, the claims kept as they were
    /// found (C.7; weir 113).
    fn add(&mut self, records: &[Record]) -> Result<(), String> {
        let Whole {
            at,
            records: mut held,
            claims,
        } = read_whole(self.store)?;
        held.extend(records.iter().cloned());
        match write(self.store, at, &held, &claims) {
            Written::Written { .. } => Ok(()),
            Written::Moved => Err(format!(
                "{} moved while they were written, and nothing was added",
                HostKey::Deliveries
            )),
        }
    }
}

/// The host's deliveries' records and the version they were read at;
/// none and no version where the host holds no deliveries document (C.7).
pub fn read(store: &dyn Store) -> Result<(Option<u64>, Vec<Record>), String> {
    read_whole(store).map(|whole| (whole.at, whole.records))
}

/// The host's deliveries document whole, as read: the version it was read
/// at, none where the host holds none, its records and the claims beside
/// them (75, C.7).
#[derive(Clone, Debug, Default)]
pub struct Whole {
    pub at: Option<u64>,
    pub records: Vec<Record>,
    pub claims: Vec<DeliveryClaim>,
}

/// The records and the claims a write of the host's deliveries leaves
/// (75, C.7).
pub type Next = (Vec<Record>, Vec<DeliveryClaim>);

/// The host's deliveries as an engine last read or wrote them, and what
/// they owed at a second of the host's clock. An engine reads the
/// document whole again only once its version moved, so a settle of
/// every pending place reads it once, and once more for each write of
/// another process's it meets (43, 75; core.15).
#[derive(Debug, Default)]
pub(crate) struct Reading {
    whole: Option<Arc<Whole>>,
    owing: Option<(Seconds, Arc<Owing>)>,
}

/// The host's deliveries whole, their records and the claims beside
/// them, and the version they were read at; none and no version where the
/// host holds no deliveries document (75, C.7).
pub fn read_whole(store: &dyn Store) -> Result<Whole, String> {
    match store.read_host(&HostKey::Deliveries) {
        None => Ok(Whole::default()),
        Some(HostVersioned {
            version,
            document: HostDocument::Deliveries(deliveries),
        }) => Ok(Whole {
            at: Some(version),
            records: deliveries
                .records
                .into_iter()
                .map(|record| record.0)
                .collect(),
            claims: deliveries.claims,
        }),
        Some(_) => Err(format!("{} hold another document", HostKey::Deliveries)),
    }
}

/// The host's deliveries as `records` and `claims`, whole, only if still
/// at `at` (75, 103).
fn write(
    store: &dyn Store,
    at: Option<u64>,
    records: &[Record],
    claims: &[DeliveryClaim],
) -> Written {
    let document = HostDocument::Deliveries(Deliveries {
        records: records.iter().cloned().map(DeliveryRecord).collect(),
        claims: claims.to_vec(),
    });
    store.write_host(&HostKey::Deliveries, at, Some(&document))
}

/// Reads the host's deliveries and their version, asks `next` for the
/// records that stand after this write, the whole of them, and writes
/// them at that version with the claims as it read them, reading again
/// where the version moved; `next` giving none writes nothing. Gives the
/// records as they stand after it, or why they could not be written (75;
/// core.17).
pub fn rewrite(
    store: &dyn Store,
    mut next: impl FnMut(&[Record]) -> Option<Vec<Record>>,
) -> Result<Vec<Record>, String> {
    rewrite_whole(store, |records, claims| {
        next(records).map(|records| (records, claims.to_vec()))
    })
    .map(|(records, _)| records)
}

/// Reads the host's deliveries whole and their version, asks `next` for
/// the records and the claims that stand after this write, and writes
/// them at that version, reading again where the version moved; `next`
/// giving none writes nothing. Gives the records and the claims as they
/// stand after it, or why they could not be written (75, C.7; core.17).
pub fn rewrite_whole(
    store: &dyn Store,
    mut next: impl FnMut(&[Record], &[DeliveryClaim]) -> Option<Next>,
) -> Result<Next, String> {
    for _ in 0..TRIES {
        let Whole {
            at,
            records,
            claims,
        } = read_whole(store)?;
        let Some((records, claims)) = next(&records, &claims) else {
            return Ok((records, claims));
        };
        if let Written::Written { .. } = write(store, at, &records, &claims) {
            return Ok((records, claims));
        }
    }
    Err(format!(
        "{} were not written: their version moved {TRIES} times",
        HostKey::Deliveries
    ))
}

/// The engine's one way to add a record: reads the host's deliveries and
/// their version, asks `add` over them for the records one of weir's calls
/// gives, and writes them after the others at that version, reading again
/// where it moved, so no call of weir's answers over records another
/// process has added to since; `add` giving none writes nothing. Gives the
/// records as they stand after it, or why they could not be written (75;
/// core.17).
pub fn update(
    store: &dyn Store,
    mut add: impl FnMut(&[Record]) -> Vec<Record>,
) -> Result<Vec<Record>, String> {
    rewrite(store, |records| {
        let added = add(records);
        (!added.is_empty()).then(|| [records, &added].concat())
    })
}

/// The host's `seconds` as a record's time: RFC 3339 in UTC, to the second
/// (C.8).
pub fn time(seconds: Seconds) -> String {
    i64::try_from(seconds)
        .ok()
        .and_then(|seconds| DateTime::<Utc>::from_timestamp(seconds, 0))
        .unwrap_or_default()
        .to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// A record's time read back to the host's seconds by its instant,
/// whatever its offset; none where it is no RFC 3339 time at or after the
/// host clock's start (C.8).
pub fn seconds(time: &str) -> Option<Seconds> {
    DateTime::parse_from_rfc3339(time)
        .ok()
        .and_then(|at| Seconds::try_from(at.timestamp()).ok())
}

/// What `records` hold of each end's delivery at `now`, read in weir's
/// current majors, an earlier document numbered as weir's `upgrade` reads
/// it: each delivery's number, readers, message and expiry, each
/// hand-over in the order added, and each reader's position; through
/// weir's `pending`, each reader with no storage of its own whose position
/// lies before it, expired or not, its name known or not; each reader whose
/// position stands at or past it, with the time of the confirm that first
/// moved the position there; and each reader of `own`, the readers the
/// host names with storage of their own, apart, owed nothing (43; weir 104
/// to 106, 111;
/// a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position,
/// a-reader-keeps-its-own-position). A hand-over by a way flume records
/// none by is passed over.
pub fn owing(records: &[Record], now: Seconds, own: &[String]) -> Owing {
    let at = |time: &weir_delivery::Time| seconds(time.as_str()).unwrap_or_default();
    let mine = |reader: &str| own.iter().any(|own| own == reader);
    let current = weir_delivery::upgrade(records).unwrap_or_else(|_| records.to_vec());
    let mut deliveries: BTreeMap<String, EndDelivery> = BTreeMap::new();
    let mut known = std::collections::BTreeSet::new();
    let mut confirms: Vec<(String, u64, Seconds)> = vec![];
    for record in &current {
        match record {
            Record::Delivery(delivery) => {
                let key = delivery.key().to_string();
                let readers: Vec<String> =
                    delivery.readers().iter().map(ToString::to_string).collect();
                deliveries
                    .entry(key.clone())
                    .or_insert_with(|| EndDelivery {
                        key,
                        number: delivery.number().get(),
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
            Record::Handover(handover) => {
                let (Some(delivery), Some(by)) = (
                    deliveries.get_mut(handover.key.as_str()),
                    DeliveredBy::of_way(handover.by.as_str()),
                ) else {
                    continue;
                };
                delivery.handovers.push(Delivery {
                    recipient: handover.reader.to_string(),
                    at: at(&handover.at),
                    by,
                });
            }
            Record::Confirmation(confirmation) => confirms.push((
                confirmation.reader.to_string(),
                confirmation.number.get(),
                at(&confirmation.at),
            )),
            Record::Known(name) => {
                known.insert(name.reader.to_string());
            }
            Record::Earlier(_) => {}
        }
    }
    let mut positions: BTreeMap<String, Position> = BTreeMap::new();
    let mut last = 0;
    if let Ok(pending) = weir_delivery::pending(records, &time(now)) {
        last = pending.last;
        for position in &pending.positions {
            positions.insert(
                position.reader.to_string(),
                Position {
                    number: position.number.get(),
                    key: position.key.to_string(),
                    at: at(&position.at),
                },
            );
        }
        for reader in pending.readers {
            if mine(reader.reader.as_str()) {
                continue;
            }
            for owed in reader.deliveries {
                if let Some(delivery) = deliveries.get_mut(owed.delivery.key().as_str()) {
                    delivery.owed.push(OwedTo {
                        recipient: reader.reader.to_string(),
                        expired: owed.expired,
                        known: reader.known,
                    });
                }
            }
        }
    }
    for delivery in deliveries.values_mut() {
        let readers = delivery.readers.clone();
        delivery.owed.sort_by_key(|owed| {
            readers
                .iter()
                .position(|reader| *reader == owed.recipient)
                .unwrap_or(usize::MAX)
        });
        // The confirm that first moved each reader's position to or past
        // it: the first, in the order added, of that reader's confirms
        // naming a number at or past its own.
        for (reader, number, at) in &confirms {
            if *number >= delivery.number
                && !mine(reader)
                && readers.contains(reader)
                && positions
                    .get(reader)
                    .is_some_and(|position| position.number >= delivery.number)
                && !delivery
                    .confirmed
                    .iter()
                    .any(|confirmed| confirmed.recipient == *reader)
            {
                delivery.confirmed.push(ConfirmedBy {
                    recipient: reader.clone(),
                    at: *at,
                });
            }
        }
    }
    let mut order: Vec<(u64, String)> = deliveries
        .values()
        .map(|delivery| (delivery.number, delivery.key.clone()))
        .collect();
    order.sort();
    Owing {
        deliveries,
        known,
        order: order.into_iter().map(|(_, key)| key).collect(),
        positions,
        last,
        own: own.to_vec(),
    }
}

/// A place's token, eight hex characters of `secret`, by which its ends'
/// deliveries are keyed, so two launches of one place never share a key
/// (43, C.7; weir 101).
pub(crate) fn token(secret: &Secret) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(secret.0.as_bytes())
        .iter()
        .take(4)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

impl Engine {
    /// The place's document holding a token, given one by this write
    /// where it held none, as a document written before; none where the
    /// place has no document (43, C.7; weir 101).
    pub(crate) fn with_token(&self, id: &PlaceId) -> Option<HeldState> {
        let read = self.store.read(id)?;
        if read.state.place.token.is_some() {
            return Some(read.state);
        }
        let token = token(&self.host.secret());
        self.update(id, |held| {
            if held.place.token.is_some() {
                return Step::Keep(());
            }
            held.place.token = Some(token.clone());
            Step::Write(())
        });
        self.store.read(id).map(|read| read.state)
    }

    /// Records, through weir's `record`, the delivery of each end of
    /// `documents` that has a recipient and no record, numbered next in
    /// the host's feed: under its key, its
    /// readers the end's recipients, its message the end's notice as the
    /// document stands but the way to confirm it, which each notice adds
    /// for its recipient ([`crate::ends::notice_to`]), at the time the end was read, expiring the host's
    /// span after it. An end with no recipient records none, and an end
    /// whose key is held records nothing again, so recording again is the
    /// same act (43; weir 100, 101, 104; core.17; design 3, 4;
    /// a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position). An end the
    /// old form delivered has, after its delivery, a hand-over by each old
    /// delivery's way at its time, confirmed on receipt, since the old form
    /// counted it delivered; once those records stand, its document's next
    /// write empties its old list. True where it emptied one (43, 61;
    /// core.17; design 11). flume's log names each delivery this write
    /// recorded, its number, its place, its readers and its expiry.
    pub(crate) fn record_deliveries(&self, documents: &[HeldState]) -> bool {
        struct Wanted {
            place: PlaceId,
            key: String,
            message: String,
            readers: Vec<String>,
            at: String,
            old: Vec<Delivery>,
        }
        let wanted: Vec<Wanted> = documents
            .iter()
            .flat_map(|held| {
                held.ends.iter().filter_map(move |end| {
                    // A stall an earlier flume recorded is recorded once a
                    // settle has read whom it reaches (130, 193).
                    if matches!(
                        end.of,
                        EndOf::Stall {
                            answerer_read: false,
                            ..
                        }
                    ) {
                        return None;
                    }
                    let readers = end.recipients(&held.place.recipients);
                    if readers.is_empty() {
                        return None;
                    }
                    Some(Wanted {
                        place: held.place.id.clone(),
                        key: held.place.delivery_key(&end.of)?,
                        message: notice(held, &end.of),
                        readers,
                        at: time(end.read_at),
                        old: end.deliveries.clone(),
                    })
                })
            })
            .collect();
        if wanted.is_empty() {
            return false;
        }
        let span = self.host.ends_expire();
        let mut refused: Vec<String> = vec![];
        let mut newly: Vec<String> = vec![];
        let written = self.add_deliveries(|records| {
            refused.clear();
            newly.clear();
            let mut all = records.to_vec();
            let mut added = vec![];
            let mut add = |records: Vec<Record>, all: &mut Vec<Record>| {
                all.extend(records.iter().cloned());
                added.extend(records);
            };
            for wanted in &wanted {
                let readers: Vec<&str> = wanted.readers.iter().map(String::as_str).collect();
                match weir_delivery::record(
                    &all,
                    &wanted.key,
                    &wanted.message,
                    &readers,
                    &wanted.at,
                    span,
                ) {
                    Ok(Recorded::Add(records)) => {
                        let (number, expires) = records
                            .iter()
                            .find_map(|record| match record {
                                Record::Delivery(delivery) => Some((
                                    delivery.number().get(),
                                    delivery.expires_at().as_str().to_string(),
                                )),
                                _ => None,
                            })
                            .unwrap_or_default();
                        newly.push(format!(
                            "recorded the delivery {}, numbered {number}, of {}, owed to {}, \
                             expiring at {expires}",
                            wanted.key,
                            wanted.place,
                            and_list(&wanted.readers),
                        ));
                        add(records, &mut all);
                    }
                    Ok(Recorded::Held(_)) => {}
                    Err(refusal) => {
                        refused.push(format!("{}: {refusal}", wanted.key));
                        continue;
                    }
                }
                for old in &wanted.old {
                    // A recipient the delivery does not name, or one that
                    // confirmed it, adds nothing (weir 103).
                    if let Ok(Delivered::Add(records)) = weir_delivery::deliver(
                        &all,
                        &wanted.key,
                        &old.recipient,
                        old.by.way(),
                        &time(old.at),
                        true,
                    ) {
                        add(records, &mut all);
                    }
                }
            }
            added
        });
        for why in refused {
            self.log(&format!("an end's delivery was not recorded: {why}"));
        }
        let records = match written {
            Ok(whole) => whole,
            Err(why) => {
                self.log(&why);
                return false;
            }
        };
        for line in newly {
            self.log(&line);
        }
        let recorded: Vec<&str> = records
            .records
            .iter()
            .filter_map(|record| match record {
                Record::Delivery(delivery) => Some(delivery.key().as_str()),
                _ => None,
            })
            .collect();
        let mut emptied = false;
        for held in documents {
            let upgraded = |end: &EndHeld| {
                !end.deliveries.is_empty()
                    && held
                        .place
                        .delivery_key(&end.of)
                        .is_some_and(|key| recorded.contains(&key.as_str()))
            };
            if !held.ends.iter().any(upgraded) {
                continue;
            }
            self.update(&held.place.id, |next| {
                let place = next.place.clone();
                let mut changed = false;
                for end in &mut next.ends {
                    if !end.deliveries.is_empty()
                        && place
                            .delivery_key(&end.of)
                            .is_some_and(|key| recorded.contains(&key.as_str()))
                    {
                        end.deliveries.clear();
                        changed = true;
                    }
                }
                if changed {
                    Step::Write(())
                } else {
                    Step::Keep(())
                }
            });
            emptied = true;
        }
        emptied
    }

    /// The documents, each holding a token, and every end of them with a
    /// recipient recorded as a delivery, as a settle, a wait or an inbox
    /// reads them before it reads what is owed (43; design 3).
    pub(crate) fn recorded(&self, documents: Vec<HeldState>) -> Vec<HeldState> {
        let documents: Vec<HeldState> = documents
            .into_iter()
            .filter_map(|held| match held.place.token {
                Some(_) => Some(held),
                None => self.with_token(&held.place.id),
            })
            .collect();
        if !self.record_deliveries(&documents) {
            return documents;
        }
        documents
            .into_iter()
            .filter_map(|held| self.store.read(&held.place.id).map(|read| read.state))
            .collect()
    }

    /// The host's deliveries whole as they stand: those this engine last
    /// read or wrote while their version stands, else read again and held
    /// (75, C.7; core.15).
    pub(crate) fn deliveries(&self) -> Result<Arc<Whole>, String> {
        let standing = self.store.host_version(&HostKey::Deliveries);
        if let Some(whole) = &lock(&self.reading).whole {
            if whole.at == standing {
                return Ok(whole.clone());
            }
        }
        let whole = Arc::new(read_whole(&*self.profile)?);
        self.hold_deliveries(whole.clone());
        Ok(whole)
    }

    /// Holds `whole` as the host's deliveries this engine last read or
    /// wrote, what an earlier reading owed let go of.
    fn hold_deliveries(&self, whole: Arc<Whole>) {
        *lock(&self.reading) = Reading {
            whole: Some(whole),
            owing: None,
        };
    }

    /// What the host's deliveries hold of each end's delivery now, read
    /// once for each version of them and each second (43; weir 111;
    /// core.15).
    pub(crate) fn owing(&self) -> Arc<Owing> {
        match self.deliveries() {
            Ok(whole) => self.owing_of(&whole),
            Err(why) => {
                self.log(&why);
                Arc::default()
            }
        }
    }

    /// What `whole`, the host's deliveries as read, owes now; worked out
    /// once for the reading held and the second (43; weir 111).
    pub(crate) fn owing_of(&self, whole: &Arc<Whole>) -> Arc<Owing> {
        let now = self.host.now();
        let held = |reading: &Reading| {
            reading
                .whole
                .as_ref()
                .is_some_and(|held| Arc::ptr_eq(held, whole))
        };
        {
            let reading = lock(&self.reading);
            if let (true, Some((at, owing))) = (held(&reading), &reading.owing) {
                if *at == now {
                    return owing.clone();
                }
            }
        }
        let owes = Arc::new(self.owing_over(&whole.records, now));
        let mut reading = lock(&self.reading);
        if held(&reading) {
            reading.owing = Some((now, owes.clone()));
        }
        owes
    }

    /// What `records` owe at `now`, the host's readers with storage of
    /// their own kept apart (a-reader-keeps-its-own-position).
    pub(crate) fn owing_over(&self, records: &[Record], now: Seconds) -> Owing {
        owing(records, now, &self.readers_with_storage())
    }

    /// The readers the host names with storage of their own
    /// (a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration).
    pub(crate) fn readers_with_storage(&self) -> Vec<String> {
        self.host.readers_with_storage()
    }

    /// [`rewrite_whole`] over the host's deliveries as this engine holds
    /// them, the reading held after it the one it wrote: `next` asked over
    /// the deliveries as they stand, and what it gives written at their
    /// version, read again where it moved; `next` giving none writes
    /// nothing. Gives the deliveries as they stand after it, or why they
    /// could not be written (75, C.7; core.17).
    pub(crate) fn rewrite_deliveries_whole(
        &self,
        mut next: impl FnMut(&[Record], &[DeliveryClaim]) -> Option<Next>,
    ) -> Result<Arc<Whole>, String> {
        for _ in 0..TRIES {
            let whole = self.deliveries()?;
            let Some((records, claims)) = next(&whole.records, &whole.claims) else {
                return Ok(whole);
            };
            if let Written::Written { version } = write(&*self.profile, whole.at, &records, &claims)
            {
                let written = Arc::new(Whole {
                    at: Some(version),
                    records,
                    claims,
                });
                self.hold_deliveries(written.clone());
                return Ok(written);
            }
        }
        Err(format!(
            "{} were not written: their version moved {TRIES} times",
            HostKey::Deliveries
        ))
    }

    /// [`rewrite`] over the host's deliveries as this engine holds them.
    pub(crate) fn rewrite_deliveries(
        &self,
        mut next: impl FnMut(&[Record]) -> Option<Vec<Record>>,
    ) -> Result<Arc<Whole>, String> {
        self.rewrite_deliveries_whole(|records, claims| {
            next(records).map(|records| (records, claims.to_vec()))
        })
    }

    /// [`update`] over the host's deliveries as this engine holds them:
    /// the engine's one way to add a record (75; core.17).
    pub(crate) fn add_deliveries(
        &self,
        mut add: impl FnMut(&[Record]) -> Vec<Record>,
    ) -> Result<Arc<Whole>, String> {
        self.rewrite_deliveries(|records| {
            let added = add(records);
            (!added.is_empty()).then(|| [records, &added].concat())
        })
    }

    /// Lets go, through weir's `prune`, of each delivery whose key `of`
    /// names and that every reader it names has its position at or past,
    /// none of them a reader the host names with storage of its own: the
    /// delivery with its hand-overs, each reader's position and the
    /// `weir-known/1` records staying, so the feed never gives its number
    /// again; a delivery owed to any reader, or naming a reader with
    /// storage, is never let go of (62; weir 106, 107, I9;
    /// a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position,
    /// a-reader-keeps-its-own-position). flume's log names each delivery
    /// let go of, the readers whose positions passed it, and `why`.
    pub(crate) fn let_go_where(&self, mut of: impl FnMut(&str) -> bool, why: &str) {
        let seconds = self.host.now();
        let now = time(seconds);
        let mut let_go: Vec<String> = vec![];
        let written = self.rewrite_deliveries(|records| {
            let_go.clear();
            let owes = self.owing_over(records, seconds);
            let done: Vec<&EndDelivery> = weir_delivery::pending(records, &now)
                .ok()?
                .done
                .iter()
                .filter(|key| of(key.as_str()))
                .filter_map(|key| owes.deliveries.get(key.as_str()))
                .filter(|delivery| delivery.own.is_empty())
                .collect();
            if done.is_empty() {
                return None;
            }
            for delivery in &done {
                let_go.push(format!(
                    "let go of the delivery {}, passed by the position of {}: {why}",
                    delivery.key,
                    and_list(&delivery.readers)
                ));
            }
            let keys: Vec<&str> = done.iter().map(|delivery| delivery.key.as_str()).collect();
            weir_delivery::prune(records, &keys).ok()
        });
        match written {
            Ok(_) => {
                for line in let_go {
                    self.log(&line);
                }
            }
            Err(why) => self.log(&why),
        }
    }

    /// Lets go of the deliveries of every end of `held`, a document that
    /// was removed, each that is done (62; weir 107).
    pub(crate) fn let_go_of(&self, held: &HeldState) {
        let keys: Vec<String> = held
            .ends
            .iter()
            .filter_map(|end| held.place.delivery_key(&end.of))
            .collect();
        if !keys.is_empty() {
            let why = format!("the document {} was removed", held.place.id);
            self.let_go_where(|key| keys.iter().any(|held| held == key), &why);
        }
    }

    /// Lets go of every done delivery whose place has no document on the
    /// host, as after a removal whose let-go did not land (62; weir 107).
    /// It reads the documents as the store seam keeps them, each by the
    /// token its place holds, and never through their join with flume's
    /// store: a document stands while it is kept, whether or not the store
    /// of its drive can be read or holds its place. A done delivery is a
    /// standing place's where its key's second segment, split at `/`, is
    /// the token of a standing document. A place's document is gone only
    /// where two reads of every document, the second begun once the first
    /// ended, both lack its token: a tidy writes the document it keeps
    /// before it removes the place's own, so a read that listed the
    /// documents before the one kept was written and read the place's own
    /// once it was removed lacks the place, and the read after it holds
    /// the one kept. So no delivery of a place whose document stands is
    /// let go of, no restart of flume host records or notices a confirmed
    /// end again, and status never falls back to reading one of its ends
    /// owed again (43, 62, 77; weir 107, I9;
    /// a-read-document-gives-no-fact-of-flumes-store-before-its-join).
    pub(crate) fn let_go_of_the_gone(&self) {
        let standing = || -> Vec<String> {
            self.profile
                .read_every()
                .into_iter()
                .filter_map(|read| read.document.token().map(str::to_string))
                .collect()
        };
        let first = standing();
        let mut second: Option<Vec<String>> = None;
        self.let_go_where(
            |key| {
                let token = key.split('/').nth(1);
                let stands = |tokens: &[String]| {
                    token.is_some_and(|token| tokens.iter().any(|held| held == token))
                };
                !stands(&first) && !stands(second.get_or_insert_with(standing))
            },
            "no document of its place stands",
        );
    }

    /// Confirms each of `keys` as `recipient`, through weir's `confirm`, in
    /// one write, each moving the recipient's position forward to the
    /// key's number: each key with whether it moved the position, and
    /// when, a key at or before the position writing nothing and giving
    /// when the position moved there; and the position after the call; or,
    /// at the first key weir refuses, that refusal naming the key and its
    /// field, the keys before it confirmed and none after it. A recipient
    /// the host names a reader with storage of its own is refused, naming
    /// it and `--after`, writing nothing (43; weir 102, 106, 110; core.25;
    /// a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position,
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
        let mut confirmed: Vec<KeyConfirmed> = vec![];
        let mut refused: Option<String> = None;
        let mut position: Option<Position> = None;
        let written = self.add_deliveries(|records| {
            confirmed.clear();
            refused = None;
            let mut all = records.to_vec();
            let mut added = vec![];
            for key in keys {
                match weir_delivery::confirm(&all, key, recipient, &at) {
                    Ok(Confirmed::Add(records)) => {
                        all.extend(records.iter().cloned());
                        added.extend(records);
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
            }
            position = position_of(&all, recipient);
            added
        });
        if let Err(why) = written {
            return Answer::refused(why);
        }
        match refused {
            Some(why) if confirmed.is_empty() => Answer::refused(why),
            Some(why) => Answer::refused(format!(
                "{why}; the keys before it were confirmed: {}",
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

    /// Hands the delivery under each of `keys` to `recipient` `by` a way at
    /// `at`, through weir's `deliver`, in one write: for each key, whether
    /// this call handed it over, false where the recipient's position
    /// passed it or, `by` a notice, where a notice's hand-over to it is
    /// recorded already, or the refusal weir gave. Where `confirms`, the
    /// same write confirms, through weir's `confirm`, the delivery
    /// [`confirmed_on_receipt`] gives: the last of the unbroken run of
    /// deliveries it handed over just past the recipient's position, never
    /// past a delivery owed to it that the call did not hand over. A
    /// notice's hand-over is so recorded once in the write that reads the
    /// records, however many settles record it: the settle that sent it on
    /// the terminal's answer, and another that read its claim while the
    /// send was in flight. A hand-over confirms nothing by itself (43, 75;
    /// weir 103, 109; core.25;
    /// a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position).
    pub(crate) fn hand_over(
        &self,
        keys: &[String],
        recipient: &str,
        by: DeliveredBy,
        at: Seconds,
        confirms: bool,
    ) -> Vec<Result<bool, String>> {
        let at = time(at);
        let mut answers: Vec<Result<bool, String>> = vec![];
        let mut refused: Option<String> = None;
        let written = self.add_deliveries(|records| {
            answers.clear();
            refused = None;
            let mut all = records.to_vec();
            let mut added = vec![];
            let mut given: Vec<&str> = vec![];
            for key in keys {
                if by == DeliveredBy::Notice && noticed(&all, key, recipient) {
                    answers.push(Ok(false));
                    continue;
                }
                match weir_delivery::deliver(&all, key, recipient, by.way(), &at, false) {
                    Ok(Delivered::Add(records)) => {
                        all.extend(records.iter().cloned());
                        added.extend(records);
                        answers.push(Ok(true));
                        given.push(key);
                    }
                    Ok(Delivered::AlreadyConfirmed(_)) => answers.push(Ok(false)),
                    Err(refusal) => answers.push(Err(format!("{key}: {refusal}"))),
                }
            }
            if confirms {
                if let Some(key) = run_given(&all, recipient, &given, &at) {
                    match weir_delivery::confirm(&all, &key, recipient, &at) {
                        Ok(Confirmed::Add(records)) => added.extend(records),
                        Ok(Confirmed::AlreadyConfirmed(_)) => {}
                        Err(refusal) => refused = Some(format!("{key}: {refusal}")),
                    }
                }
            }
            added
        });
        if let Err(why) = written {
            return keys.iter().map(|_| Err(why.clone())).collect();
        }
        if let Some(why) = refused {
            self.log(&format!(
                "a delivery handed to {recipient} was not confirmed on receipt: {why}"
            ));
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
/// (a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position).
pub fn confirmed_on_receipt<T: PartialEq + Copy>(owed: &[T], given: &[T]) -> Option<T> {
    owed.iter()
        .take_while(|delivery| given.contains(delivery))
        .last()
        .copied()
}

/// The key of the delivery a call that handed `given` to `recipient`
/// over `records` confirms on receipt, through [`confirmed_on_receipt`]
/// over what weir's `pending` gives the recipient owed at `at`; none where
/// that is none.
fn run_given(records: &[Record], recipient: &str, given: &[&str], at: &str) -> Option<String> {
    let pending = weir_delivery::pending(records, at).ok()?;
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

/// `reader`'s position as `records` hold it, through weir's `pending`:
/// the delivery its furthest confirm named, and when the position moved
/// there; none where it never confirmed
/// (a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position).
fn position_of(records: &[Record], reader: &str) -> Option<Position> {
    let pending = weir_delivery::pending(records, &time(0)).ok()?;
    pending
        .positions
        .into_iter()
        .find(|position| position.reader.as_str() == reader)
        .map(|position| Position {
            number: position.number.get(),
            key: position.key.to_string(),
            at: seconds(position.at.as_str()).unwrap_or_default(),
        })
}

/// Whether `records` hold a notice's hand-over of the delivery under `key`
/// to `recipient`, read as `owing` reads a hand-over, so a notice is
/// recorded to a recipient once (43; weir 103; core.25).
fn noticed(records: &[Record], key: &str, recipient: &str) -> bool {
    records.iter().any(|record| {
        matches!(
            record,
            Record::Handover(handover)
                if handover.key.as_str() == key
                    && handover.reader.as_str() == recipient
                    && DeliveredBy::of_way(handover.by.as_str()) == Some(DeliveredBy::Notice)
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Defaults;
    use flume_fakes::*;
    use flume_seams::{Binding, Host, Over, Phase, Readiness, Settings, SubmissionHeld};
    use serde_json::{json, to_value};
    use std::sync::Arc;

    /// An engine over fresh fakes, with its store, its drive store and
    /// host.
    fn engine() -> (Engine, Arc<FakeStore>, Arc<FakeDriveStore>, Arc<FakeHost>) {
        let git = FakeGit::new();
        let host = Arc::new(FakeHost::default());
        let store = Arc::new(FakeStore::default());
        let drive = Arc::new(FakeDriveStore::default());
        let engine = Engine::new(
            Arc::new(FakeResolver::new(Arc::new(FakeKinds::default()))),
            Arc::new(FakeTerminal::new(host.clone())),
            store.clone(),
            Arc::new(flume_fakes::FakeDriveStores::with_local(drive.clone())),
            Arc::new(FakeHistory::new(git)),
            host.clone(),
            Defaults {
                settings: Settings::default(),
                send_backs: 2,
            },
        );
        (engine, store, drive, host)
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

    const KEY: &str = "fix--one/0a1b2c3d/stage/code/1/delivered";

    /// The host's deliveries holding `KEY`'s delivery, owed to `ops` and
    /// confirmed by it, so done.
    fn done(store: &dyn Store, host: &FakeHost) {
        let at = time(host.now());
        let Ok(Recorded::Add(mut records)) =
            weir_delivery::record(&[], KEY, "code delivered", &["ops"], &at, 604_800)
        else {
            panic!("the delivery was not recorded");
        };
        let Ok(Confirmed::Add(confirmed)) = weir_delivery::confirm(&records, KEY, "ops", &at)
        else {
            panic!("the delivery was not confirmed");
        };
        records.extend(confirmed);
        rewrite(store, |_| Some(records.clone())).unwrap();
    }

    fn holds_the_delivery(store: &dyn Store) -> bool {
        read(store).unwrap().1.iter().any(
            |record| matches!(record, Record::Delivery(delivery) if delivery.key().as_str() == KEY),
        )
    }

    fn let_go_lines(host: &FakeHost) -> Vec<String> {
        host.logged
            .calls()
            .into_iter()
            .filter(|line| line.starts_with("let go of the delivery"))
            .collect()
    }

    #[test]
    fn a_done_delivery_of_a_document_a_tidy_moves_during_the_read_is_kept() {
        // 62; weir 107, I9: a host's let-go of the gone whose read of
        // every place lists the place's own document, and then reads it
        // once a tidy wrote the document it keeps and removed the place's
        // own, lets go of nothing of the place's while that document
        // stands; once no document of it stands, it lets go, and its log
        // says so.
        let (engine, store, drive, host) = engine();
        let own = PlaceId::new("/r/places/fix--one");
        let kept = PlaceId::new("/r/places/fix--one@5");
        let first = crate::tests::seeded(
            &drive,
            document(
                &own.0,
                Phase::Over {
                    over: Over::Done,
                    kept: None,
                },
            ),
        );
        // The document the tidy keeps names the place's trace.
        let mut moved = document(
            &kept.0,
            Phase::Tidied {
                over: Over::Done,
                at: 5,
                pending_for: vec!["boomdrive".into()],
            },
        );
        moved.trace.clone_from(&first.trace);
        store.put(&own, first);
        done(&*store, &host);
        let moving = store.clone();
        let (from, to) = (own.clone(), kept.clone());
        store.during_next_read_every(move || {
            moving.put(&to, moved);
            let version = moving.read(&from).unwrap().version;
            moving.write(&from, Some(version), None);
        });
        engine.let_go_of_the_gone();
        assert!(store.read(&own).is_none() && store.read(&kept).is_some());
        assert!(
            holds_the_delivery(&*store),
            "the delivery of a place whose document stands was let go of"
        );
        assert!(let_go_lines(&host).is_empty());
        let version = store.read(&kept).unwrap().version;
        store.write(&kept, Some(version), None);
        engine.let_go_of_the_gone();
        assert!(
            !holds_the_delivery(&*store),
            "the gone place's delivery kept"
        );
        assert_eq!(
            let_go_lines(&host),
            vec![format!(
                "let go of the delivery {KEY}, passed by the position of ops: no document of its place stands"
            )]
        );
    }

    #[test]
    fn a_done_delivery_of_a_place_whose_drive_store_cannot_be_read_is_kept() {
        // 43, 62; weir 107, I9: a host's let-go of the gone, while the
        // store of the place's drive cannot be read, reads the place's
        // document as kept and lets go of nothing of it; once the document
        // is removed, it lets go, and its log says so.
        let (engine, store, drive, host) = engine();
        let own = PlaceId::new("/r/places/fix--one");
        let held = crate::tests::seeded(
            &drive,
            document(
                &own.0,
                Phase::Over {
                    over: Over::Done,
                    kept: None,
                },
            ),
        );
        store.put(&own, held);
        done(&*store, &host);
        drive.unreadable(Some("the drive's store is shut"));
        engine.let_go_of_the_gone();
        engine.let_go_of_the_gone();
        assert!(
            holds_the_delivery(&*store),
            "the delivery of a place whose document stands was let go of"
        );
        assert!(let_go_lines(&host).is_empty());
        let version = store.read(&own).unwrap().version;
        store.write(&own, Some(version), None);
        engine.let_go_of_the_gone();
        assert!(
            !holds_the_delivery(&*store),
            "the gone place's delivery kept"
        );
        assert_eq!(
            let_go_lines(&host),
            vec![format!(
                "let go of the delivery {KEY}, passed by the position of ops: no document of its place stands"
            )]
        );
    }

    #[test]
    fn a_done_delivery_of_a_place_the_drive_store_holds_no_launch_of_is_kept() {
        // 43, 62; weir 107, I9: a host's let-go of the gone, while the
        // store of the place's drive can be read and holds no launch of
        // the place its document's trace names, reads the document as kept
        // and lets go of nothing of it.
        let (engine, store, drive, host) = engine();
        let own = PlaceId::new("/r/places/fix--one");
        let mut held = document(
            &own.0,
            Phase::Over {
                over: Over::Done,
                kept: None,
            },
        );
        held.trace = Some(flume_seams::TraceHeld {
            trace: "0af7651916cd43dd8448eb211c80319c".into(),
            span: "b7ad6b7169203331".into(),
            from: 1_000_000,
            ended: None,
        });
        store.put(&own, held);
        done(&*store, &host);
        assert_eq!(flume_seams::DriveStore::places(&*drive), Ok(vec![]));
        engine.let_go_of_the_gone();
        assert!(
            holds_the_delivery(&*store),
            "the delivery of a place whose document stands was let go of"
        );
        assert!(let_go_lines(&host).is_empty());
    }

    /// `records` with the delivery of `key` to `readers` recorded after
    /// them at `at`, numbered next in the feed.
    fn recorded(records: &[Record], key: &str, readers: &[&str], at: &str) -> Vec<Record> {
        let Ok(Recorded::Add(added)) =
            weir_delivery::record(records, key, "an end", readers, at, 604_800)
        else {
            panic!("{key} was not recorded");
        };
        [records, &added].concat()
    }

    /// `records` with `reader`'s confirm of `key` at `at` after them.
    fn confirmed(records: &[Record], key: &str, reader: &str, at: &str) -> Vec<Record> {
        let Ok(Confirmed::Add(added)) = weir_delivery::confirm(records, key, reader, at) else {
            panic!("{key} was not confirmed as {reader}");
        };
        [records, &added].concat()
    }

    #[test]
    fn owing_gives_a_later_confirm_every_earlier_delivery() {
        // The end-delivery delta's "A later key delivers the earlier": two
        // ends numbered 3 and 5 owed to `ops`, and `ops` confirms the key
        // of the one numbered 5; both read delivered to `ops`, neither
        // owed to it, and its position stands at 5
        // (a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position).
        let at = "2026-11-08T15:02:00Z";
        let mut records = vec![];
        for (n, readers) in [
            (1, &["boomdrive"][..]),
            (2, &["boomdrive"][..]),
            (3, &["ops", "boomdrive"][..]),
            (4, &["boomdrive"][..]),
            (5, &["ops"][..]),
        ] {
            records = recorded(&records, &format!("fix--one/0a1b2c3d/{n}"), readers, at);
        }
        let records = confirmed(
            &records,
            "fix--one/0a1b2c3d/5",
            "ops",
            "2026-11-08T15:04:00Z",
        );
        let owes = owing(&records, 1_794_150_300, &[]);
        for (key, number) in [("fix--one/0a1b2c3d/3", 3), ("fix--one/0a1b2c3d/5", 5)] {
            let delivery = &owes.deliveries[key];
            assert_eq!(delivery.number, number, "{key}'s number");
            assert_eq!(
                delivery.confirmed,
                vec![ConfirmedBy {
                    recipient: "ops".into(),
                    at: 1_794_150_240,
                }],
                "{key} delivered to ops"
            );
            assert!(
                !delivery.owed.iter().any(|owed| owed.recipient == "ops"),
                "{key} still owed to ops: {:?}",
                delivery.owed
            );
        }
        assert_eq!(
            owes.deliveries["fix--one/0a1b2c3d/3"]
                .owed
                .iter()
                .map(|owed| owed.recipient.as_str())
                .collect::<Vec<_>>(),
            vec!["boomdrive"]
        );
        assert_eq!(
            owes.position("ops"),
            Some(&Position {
                number: 5,
                key: "fix--one/0a1b2c3d/5".into(),
                at: 1_794_150_240,
            })
        );
        assert_eq!(owes.last, 5);
        assert_eq!(
            owes.order,
            (1..=5)
                .map(|n| format!("fix--one/0a1b2c3d/{n}"))
                .collect::<Vec<_>>()
        );
        // A reader the host names with storage of its own is owed nothing
        // and kept apart (a-reader-keeps-its-own-position).
        let own = owing(&records, 1_794_150_300, &["boomdrive".into()]);
        let third = &own.deliveries["fix--one/0a1b2c3d/3"];
        assert!(third.owed.is_empty(), "{:?}", third.owed);
        assert_eq!(third.own, vec!["boomdrive".to_string()]);
    }

    /// A fix's end of `of`, read at the fake host's start.
    fn end(of: EndOf) -> EndHeld {
        EndHeld {
            of,
            read_at: 1_000_000,
            deliveries: vec![],
            noticing: vec![],
            answer: None,
            claim: None,
        }
    }

    /// A fix's code end, delivered.
    fn code() -> EndHeld {
        end(EndOf::Stage {
            stage: "code".into(),
            start: 1,
            state: flume_seams::StageState::Delivered,
            quiet_from: None,
            answered: 0,
            end: Box::default(),
        })
    }

    /// A fix's landing of its submission `submit`.
    fn landing(submit: u32) -> EndHeld {
        end(EndOf::Submission {
            submit,
            verdict: flume_seams::Verdict::Landed {
                commit: flume_seams::Revision::new("abc1234"),
                place_removed: true,
                branch_removed: true,
            },
        })
    }

    /// Each delivery's key the host's deliveries hold, with its number,
    /// in the order of their numbers.
    fn numbered(store: &dyn Store, host: &FakeHost) -> Vec<(String, u64)> {
        let owes = owing(&read(store).unwrap().1, host.now(), &[]);
        owes.in_order()
            .map(|delivery| (delivery.key.clone(), delivery.number))
            .collect()
    }

    #[test]
    fn deliveries_are_numbered_in_order() {
        // The deliveries delta's "Numbered in order": on a host whose
        // deliveries are empty, a fix's code end, a message to
        // `east/planner` and the fix's landing are recorded in that order,
        // and read the numbers 1, 2 and 3; the log names each number
        // (a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position).
        let (engine, store, _, host) = engine();
        let mut held = document("/r/places/fix--one", Phase::Live);
        held.ends = vec![code()];
        engine.record_deliveries(std::slice::from_ref(&held));
        let message = engine
            .record_message("east/planner", None, "the plan moved")
            .unwrap();
        held.ends.push(landing(1));
        engine.record_deliveries(std::slice::from_ref(&held));
        let code_key = held.place.delivery_key(&held.ends[0].of).unwrap();
        let landing_key = held.place.delivery_key(&held.ends[1].of).unwrap();
        assert_eq!(
            numbered(&*store, &host),
            vec![
                (code_key.clone(), 1),
                (message.clone(), 2),
                (landing_key.clone(), 3)
            ]
        );
        let recorded: Vec<String> = host
            .logged
            .calls()
            .into_iter()
            .filter(|line| line.starts_with("recorded the delivery"))
            .collect();
        assert_eq!(recorded.len(), 3, "{recorded:?}");
        assert!(recorded[0].starts_with(&format!(
            "recorded the delivery {code_key}, numbered 1, of "
        )));
        assert!(recorded[1].starts_with(&format!("recorded the delivery {message}, numbered 2, ")));
        assert!(recorded[2].starts_with(&format!(
            "recorded the delivery {landing_key}, numbered 3, of "
        )));
    }

    #[test]
    fn a_number_after_a_let_go() {
        // The deliveries delta's "A number after a let-go": the deliveries
        // numbered 1 to 3 let go of, every reader's position past them and
        // no document of their places standing, and a new end recorded,
        // which takes the number 4
        // (a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position).
        let (engine, store, _, host) = engine();
        let mut held = document("/r/places/fix--one", Phase::Live);
        held.ends = vec![code(), landing(1)];
        engine.record_deliveries(std::slice::from_ref(&held));
        engine.record_message("ops", None, "a word").unwrap();
        let keys: Vec<String> = numbered(&*store, &host)
            .into_iter()
            .map(|(key, _)| key)
            .collect();
        assert_eq!(keys.len(), 3);
        let confirmed = engine.confirm("ops", &[keys[2].clone()]);
        assert!(confirmed.refusal().is_none(), "{confirmed:?}");
        engine.let_go_where(|_| true, "no document of its place stands");
        assert!(numbered(&*store, &host).is_empty(), "the deliveries kept");
        held.ends = vec![landing(2)];
        engine.record_deliveries(std::slice::from_ref(&held));
        assert_eq!(
            numbered(&*store, &host),
            vec![(held.place.delivery_key(&held.ends[0].of).unwrap(), 4)]
        );
    }

    #[test]
    fn a_position_moves_forward_only() {
        // The deliveries delta's "A position moves forward only": `ops`
        // confirms the delivery numbered 5, then the one numbered 3, both
        // naming it; its position stands at 5 after each, and the second
        // writes nothing and answers that the position stands at 5
        // (a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position).
        let (engine, store, _, host) = engine();
        let at = time(host.now());
        let mut records = vec![];
        for n in 1..=5 {
            records = recorded(&records, &format!("fix--one/0a1b2c3d/{n}"), &["ops"], &at);
        }
        rewrite(&*store, |_| Some(records.clone())).unwrap();
        let fifth = Position {
            number: 5,
            key: "fix--one/0a1b2c3d/5".into(),
            at: host.now(),
        };
        let first = engine.confirm("ops", &["fix--one/0a1b2c3d/5".into()]);
        assert_eq!(
            first,
            Answer::Confirmed {
                recipient: "ops".into(),
                confirmed: vec![KeyConfirmed {
                    key: "fix--one/0a1b2c3d/5".into(),
                    at: host.now(),
                    moved: true,
                    before: false,
                }],
                position: Some(fifth.clone()),
            }
        );
        let version = store.host_version(&HostKey::Deliveries);
        let second = engine.confirm("ops", &["fix--one/0a1b2c3d/3".into()]);
        assert_eq!(
            second,
            Answer::Confirmed {
                recipient: "ops".into(),
                confirmed: vec![KeyConfirmed {
                    key: "fix--one/0a1b2c3d/3".into(),
                    at: host.now(),
                    moved: false,
                    before: true,
                }],
                position: Some(fifth.clone()),
            }
        );
        assert_eq!(
            store.host_version(&HostKey::Deliveries),
            version,
            "the second wrote"
        );
        let owes = owing(&read(&*store).unwrap().1, host.now(), &[]);
        assert_eq!(owes.position("ops"), Some(&fifth));
    }

    #[test]
    fn a_hand_over_moves_no_position() {
        // The deliveries delta's "A hand-over moves nothing": an end
        // numbered 2 handed to `ops` by notice, then by its inbox, then by
        // a wait, none confirming it; `ops`'s position stays none, and the
        // end stays owed to `ops`
        // (a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position).
        let (engine, store, _, host) = engine();
        engine
            .record_message("east/planner", None, "first")
            .unwrap();
        let mut held = document("/r/places/fix--one", Phase::Live);
        held.ends = vec![code()];
        engine.record_deliveries(std::slice::from_ref(&held));
        let key = held.place.delivery_key(&held.ends[0].of).unwrap();
        for by in [DeliveredBy::Notice, DeliveredBy::Inbox, DeliveredBy::Wait] {
            let handed = engine.hand_over(std::slice::from_ref(&key), "ops", by, host.now(), false);
            assert_eq!(handed, vec![Ok(true)], "{by:?}");
        }
        let owes = owing(&read(&*store).unwrap().1, host.now(), &[]);
        let delivery = &owes.deliveries[&key];
        assert_eq!(delivery.number, 2);
        assert_eq!(owes.position("ops"), None, "ops's position");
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
        // design.md, "A call that confirms on receipt confirms the run it
        // gave": over every feed of up to 8 deliveries past one
        // recipient's position, each not owed to it, owed and not given,
        // or owed and given by a call, no delivery owed and not given lies
        // at or before the number confirmed, and every given delivery
        // before the first not given lies at or before it
        // (a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position).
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

    /// A host's deliveries document of weir's earlier form, its records as
    /// the revision before the position form spelled them: three
    /// deliveries for `ops`, each handed to it by a notice, the first and
    /// the third then confirmed by it, and its name known.
    const EARLIER: &str =
        "format: weir-delivery/1\nkey: fix--one/0a1b2c3d/stage/code/1/delivered\n\
        reader: ops\nmessage: fix--one code delivered\n\
        recorded_at: 1970-01-12T13:46:40Z\nexpires_at: 1970-01-19T13:46:40Z\n\n\
        format: weir-handover/1\nkey: fix--one/0a1b2c3d/stage/code/1/delivered\nreader: ops\n\
        by: notice\nat: 1970-01-12T13:46:40Z\n\n\
        format: weir-delivery/1\nkey: fix--one/0a1b2c3d/submission/1/failed\n\
        reader: ops\nmessage: fix--one submission failed\n\
        recorded_at: 1970-01-12T13:47:40Z\nexpires_at: 1970-01-19T13:47:40Z\n\n\
        format: weir-handover/1\nkey: fix--one/0a1b2c3d/submission/1/failed\nreader: ops\n\
        by: notice\nat: 1970-01-12T13:47:40Z\n\n\
        format: weir-delivery/1\nkey: fix--one/0a1b2c3d/submission/2/landed\n\
        reader: ops\nmessage: fix--one submission landed\n\
        recorded_at: 1970-01-12T13:48:40Z\nexpires_at: 1970-01-19T13:48:40Z\n\n\
        format: weir-handover/1\nkey: fix--one/0a1b2c3d/submission/2/landed\nreader: ops\n\
        by: notice\nat: 1970-01-12T13:48:40Z\n\n\
        format: weir-confirmation/1\nkey: fix--one/0a1b2c3d/stage/code/1/delivered\nreader: ops\n\
        at: 1970-01-12T13:49:40Z\n\n\
        format: weir-confirmation/1\nkey: fix--one/0a1b2c3d/submission/2/landed\nreader: ops\n\
        at: 1970-01-12T13:50:40Z\n\n\
        format: weir-known/1\nreader: ops\nknown_at: 1970-01-12T13:49:40Z\n";

    #[test]
    fn a_deliveries_document_of_the_earlier_form_loses_nothing_owed() {
        // The deliveries delta's "A host's deliveries upgraded": a
        // document of weir's earlier form, three deliveries for `ops`, the
        // first and the third confirmed and the second handed by notice; a
        // settle reads them numbered 1 to 3, the second owed to `ops`,
        // sends `ops` no notice, and a second settle writes nothing (core.17;
        // every-record-names-its-format-and-major,
        // a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position).
        let git = FakeGit::new();
        let host = Arc::new(FakeHost::default());
        let store = Arc::new(FakeStore::default());
        let terminal = Arc::new(FakeTerminal::new(host.clone()));
        let engine = Engine::new(
            Arc::new(FakeResolver::new(Arc::new(FakeKinds::default()))),
            terminal.clone(),
            store.clone(),
            Arc::new(flume_fakes::FakeDriveStores::with_local(Arc::new(
                FakeDriveStore::default(),
            ))),
            Arc::new(FakeHistory::new(git)),
            host.clone(),
            Defaults {
                settings: Settings::default(),
                send_backs: 2,
            },
        );
        terminal.add_session("ops", flume_seams::AgentState::Waiting);
        let earlier = weir_delivery::rec::read(EARLIER).unwrap();
        assert!(earlier
            .iter()
            .any(|record| matches!(record, Record::Earlier(_))));
        rewrite(&*store, |_| Some(earlier.clone())).unwrap();
        let keys = [
            "fix--one/0a1b2c3d/stage/code/1/delivered",
            "fix--one/0a1b2c3d/submission/1/failed",
            "fix--one/0a1b2c3d/submission/2/landed",
        ];
        let owes = owing(&read(&*store).unwrap().1, host.now(), &[]);
        assert_eq!(
            keys.iter()
                .map(|key| owes.deliveries[*key].number)
                .collect::<Vec<_>>(),
            vec![1, 2, 3],
            "the deliveries numbered in the order added"
        );
        engine.settle(None);
        let owes = owing(&read(&*store).unwrap().1, host.now(), &[]);
        let second = &owes.deliveries[keys[1]];
        assert_eq!(second.number, 2);
        assert!(
            second.owed.iter().any(|owed| owed.recipient == "ops"),
            "the second not owed to ops: {second:?}"
        );
        assert!(
            owes.position("ops")
                .is_none_or(|position| position.number < 2),
            "ops's position past the second: {:?}",
            owes.position("ops")
        );
        assert!(
            terminal.notices("ops").is_empty(),
            "a notice to ops: {:?}",
            terminal.notices("ops")
        );
        let version = store.host_version(&HostKey::Deliveries);
        engine.settle(None);
        assert_eq!(
            store.host_version(&HostKey::Deliveries),
            version,
            "the second settle wrote the host's deliveries"
        );
        assert!(terminal.notices("ops").is_empty());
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
}
