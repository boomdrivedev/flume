//! The drive store seam through LiveStore's Rust client
//! (the-shared-framework-is-livestore-and-effect). This is the one module
//! of flume that names LiveStore's store.
//!
//! flume's store is the store `flume` of a drive, in
//! `stores/flume_<drive>/` of flume's state folder. weir-resident opens it
//! as it opens any tool's store for a drive. The store syncs with the cloud
//! where the `host.toml` that opened it names the drive, and has no backend
//! otherwise. flume's materializers make the store's tables from the
//! events. weir-resident keeps the store's folder, its one leader's lock,
//! its client id and its end
//! (a-tool-opens-its-store-for-a-drive-through-weir-resident).
//!
//! The store's sync is weir-resident's health of the open store, read at
//! the ask with no call to the network, part by part
//! (a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend).
//!
//! A delivery's events, version 4's, go into the store's event log and
//! into no table. The profile reads them from the store's leader's log, by
//! their names and the open store's own client id, each with its number in
//! the store's settled order: the events the cloud confirmed, up to the
//! upstream head, where the store has a backend, and every event of the
//! log where it has none, which nothing rebases
//! (a-reader-keeps-its-own-position,
//! a-host-acts-only-on-the-deliveries-its-own-copy-of-a-store-committed).
//!
//! A place's launches and ends are read from the same log, by their names
//! and of every writer, each with its number in the store's settled order,
//! up to the upstream head where the store has a backend and the whole log
//! where it has none (a-reader-keeps-its-own-position).
//!
//! A launch's offers, takes and declines are read from the same log, by
//! their names and of every writer, planning's and each host's: up to the
//! upstream head where the store has a backend, so only those the cloud
//! confirmed, in their order there, and the whole log where it has none.
//! A host's decline, version 5's, goes into the log and into no table
//! (one-host-at-a-time-holds-a-launchs-numbered-lease,
//! a-launch-is-offered-only-to-hosts-that-can-take-it).
//!
//! The seam's calls are synchronous. Each call runs on a thread of the
//! runtime's blocking pool, as the core runs. A read runs on the LiveStore
//! store that the open store holds. A commit waits on weir-resident's
//! commit through the runtime's handle
//! (a-residents-core-stays-synchronous-behind-a-tokio-edge).
//!
//! A commit holds the profile's own lock while it does three things. It
//! reads the places that its batch names, and the place of each run that
//! its ends of runs name. It holds the batch against those places by the
//! guard of a repeated commit, its answers of live controls against the
//! controls of the store's whole log, and its takes and declines against
//! the offers of the store's copy, its own unconfirmed events among them.
//! It commits what the guards take. So two commits at once never take one
//! fact twice (every-act-of-flume-is-safe-to-repeat).
//!
//! A live control's asks are read from the store's log in its settled
//! order, as its deliveries are, of every writer; their answers from the
//! whole log, the host's own unconfirmed answers among them
//! (flume-host-does-each-live-control-and-each-host-answers-it).

use flume_events::name_of;
use flume_seams::{
    AnswerFacts, CloudSync, ControlFacts, Controls, DriveStore, EndedFacts, Event, HoldFacts,
    HostRecords, LaunchFacts, LeaseFacts, MoveAnswerFacts, MoveFacts, NumberedEvent, OfferFacts, Offers,
    PlaceFacts, Places, QuestionFacts, RoomWaitFacts, RunEndFacts, RunFacts, StageFacts, StoreSync,
    SyncFailure, LAUNCH_AND_END_EVENTS,
};
use livestore::live_queries::Decoder;
use livestore::{query_db, DbQueryDef, QueryInput, Store};
use livestore_schema::{
    Column, MaterializeError, Schema, SchemaBuilder, SqlStatement, SqlValue, Table,
};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use tokio::runtime::Handle;
use tokio_util::sync::CancellationToken;
use weir_resident::health::SyncHealth;
use weir_resident::store::OpenStore;
use weir_resident::wait::Watch;

/// flume's store, open. The struct holds weir-resident's open store and
/// the handle of the runtime that the store runs on. A commit waits on that
/// handle. The struct also holds the lock that one commit at a time holds,
/// and the versions of flume's store that the store was opened speaking.
pub struct LiveStoreDrive {
    open: OpenStore,
    runtime: Handle,
    committing: Mutex<()>,
    spoken: &'static [u32],
    /// Whether a test brought events into the store as its sync would,
    /// standing in for the cloud: the store's settled reads, its offers and
    /// its live controls' asks, then read its whole log as confirmed
    /// ([`LiveStoreDrive::brought`]).
    #[cfg(test)]
    brought: std::sync::atomic::AtomicBool,
}

impl LiveStoreDrive {
    /// The profile over `open`, a store of flume's schema that
    /// weir-resident opened on the runtime of `runtime`, speaking the
    /// versions `spoken`.
    pub fn new(open: OpenStore, runtime: Handle, spoken: &'static [u32]) -> LiveStoreDrive {
        LiveStoreDrive {
            open,
            runtime,
            committing: Mutex::new(()),
            spoken,
            #[cfg(test)]
            brought: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// A wait on the store's offers, takes and declines. It wakes where a
    /// commit changes the offers or the takes that the store's tables
    /// hold, whether flume made the commit or the store's sync brought it;
    /// where the cloud confirms an offer, a take or a decline, so a take
    /// that settles wakes it; and at the minute where nothing does. Where
    /// the store is shut, the call gives words that say so
    /// (a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute,
    /// flume-host-launches-a-place-only-from-the-first-settled-take-of-its-lease).
    pub fn follow_offers(&self) -> Result<OffersWait, String> {
        let decode: Decoder<Vec<String>> = Arc::new(|rows| {
            Ok(rows
                .iter()
                .filter_map(|row| row.get("row").and_then(Value::as_str).map(str::to_string))
                .collect())
        });
        let rows = query_db(QueryInput::new(OFFERS_AND_TAKES, vec![], decode));
        let watch = self
            .open
            .watch(rows)
            .map_err(|ended| format!("flume's store {}: {ended}", self.open.id()))?;
        let confirmed = match (self.open.backend(), self.open.leader()) {
            (weir_resident::sync::Backend::Cloud { .. }, Some(leader)) => {
                let heads = leader.sync_state();
                let seen = heads.borrow().upstream_head;
                let offered = move |since: livestore_core::SeqNum,
                                    until: livestore_core::SeqNum| {
                    let query = livestore_sqlite::EventQuery {
                        since: Some(since),
                        until: Some(until),
                        filter: Some(
                            OFFER_EVENTS
                                .iter()
                                .map(|name| (*name).to_string())
                                .collect(),
                        ),
                        client_ids: None,
                        session_ids: None,
                        batch_size: Some(1),
                        include_client_only: false,
                    };
                    // A log that cannot be read wakes the lead, whose run
                    // reads it again and says why.
                    leader
                        .db()
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .query_events(&query)
                        .map_or(true, |events| !events.is_empty())
                };
                Some(Confirmed {
                    heads,
                    seen,
                    offered: Box::new(offered),
                })
            }
            _ => None,
        };
        Ok(OffersWait { watch, confirmed })
    }

    /// A wait on the moves with no answer. A commit that changes those moves
    /// wakes the wait, whether flume made the commit or the store's sync
    /// brought it. Where no commit wakes the wait, the minute does. Where
    /// the store is shut, the call gives words that say so
    /// (a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute).
    pub fn follow_moves(&self) -> Result<MovesWait, String> {
        let decode: Decoder<Vec<String>> = Arc::new(|rows| {
            Ok(rows
                .iter()
                .filter_map(|row| row.get("id").and_then(Value::as_str).map(str::to_string))
                .collect())
        });
        let moves = query_db(QueryInput::new(UNANSWERED, vec![], decode));
        self.open
            .watch(moves)
            .map(|watch| MovesWait { watch })
            .map_err(|ended| format!("flume's store {}: {ended}", self.open.id()))
    }

    /// A wait on the live controls that the host `host`, by its id for the
    /// store's drive or none, has not answered: a stream's control that the
    /// store holds no answer of under the host's id, and a place's control
    /// that the store holds no answer of at all. A commit that changes those
    /// controls wakes the wait, whether flume made the commit or the
    /// store's sync brought it. Where no commit wakes the wait, the minute
    /// does. Where the store is shut, the call gives words that say so
    /// (a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute,
    /// flume-host-does-each-live-control-and-each-host-answers-it).
    pub fn follow_controls(&self, host: Option<&str>) -> Result<ControlsWait, String> {
        let decode: Decoder<Vec<String>> = Arc::new(|rows| {
            Ok(rows
                .iter()
                .filter_map(|row| row.get("id").and_then(Value::as_str).map(str::to_string))
                .collect())
        });
        let controls = query_db(
            QueryInput::new(
                UNANSWERED_CONTROLS,
                vec![text(host.unwrap_or_default())],
                decode,
            )
            .queried_tables(&["controls", "control_answers"]),
        );
        self.open
            .watch(controls)
            .map(|watch| ControlsWait { watch })
            .map_err(|ended| format!("flume's store {}: {ended}", self.open.id()))
    }

    /// The store's backend, as weir-resident gave it when it opened the
    /// store. The backend stays fixed while the store is open
    /// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    pub fn backend(&self) -> &weir_resident::sync::Backend {
        self.open.backend()
    }

    /// Shuts the store and its sync, and returns once the store's locks are
    /// free. So the store can open again at once with another backend.
    /// Where a lock is still held, the call gives words that name the folder
    /// of that lock. After the shut, the profile refuses each read and
    /// commit as shut.
    pub async fn shut(&self) -> Result<(), String> {
        self.open.shut().await.map_err(|error| error.to_string())
    }

    /// Writes `events`, each held to its version's file, into LiveStore's
    /// store as the store's sync brings another's events from the cloud.
    /// They pass by weir-resident's commit, which holds the host's own
    /// events to their maker. The cloud's object took them from their maker
    /// already (an-event-that-names-its-maker-is-pushed-by-its-maker). A
    /// test stands in by it for the store's object, so a member's move
    /// reaches the host's store as it does from the page.
    ///
    /// The test stands in for the cloud too: the store's offers and its
    /// live controls' asks read its whole log from then, as the cloud
    /// confirmed what it holds.
    #[cfg(test)]
    pub(crate) fn brought(&self, events: &[Event]) -> Result<(), String> {
        self.brought
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let inputs = events
            .iter()
            .map(|event| {
                event.fits()?;
                event.input().map_err(|refused| refused.to_string())
            })
            .collect::<Result<Vec<_>, String>>()?;
        self.store()?
            .commit(inputs)
            .map_err(|error| error.to_string())
    }

    /// The events named `names` of the store's leader's log, of every
    /// writer, in the store's order, read whole: up to the upstream head
    /// that the cloud confirmed where `settled` and the store has a
    /// backend, so none that waits for the cloud to confirm it, and the
    /// whole log otherwise, the copy's own unconfirmed events among it.
    /// Where the store is shut, or its log cannot be read, the call gives
    /// why.
    fn logged(&self, names: &[&str], settled: bool) -> Result<Vec<Event>, String> {
        Ok(self
            .logged_after(names, 0, settled)?
            .into_iter()
            .map(|numbered| numbered.event)
            .collect())
    }

    /// The events named `names` of the log, as [`LiveStoreDrive::logged`]
    /// reads them, after the number `after`, each with its number in the
    /// store's order (a-reader-keeps-its-own-position).
    fn logged_after(
        &self,
        names: &[&str],
        after: u64,
        settled: bool,
    ) -> Result<Vec<NumberedEvent>, String> {
        #[cfg(test)]
        let settled = settled && !self.brought.load(std::sync::atomic::Ordering::SeqCst);
        let id = self.open.id();
        let leader = self
            .open
            .leader()
            .ok_or_else(|| format!("flume's store {id} is shut"))?;
        let until = match self.open.backend() {
            weir_resident::sync::Backend::Cloud { .. } if settled => {
                Some(leader.sync_state().borrow().upstream_head)
            }
            _ => None,
        };
        let since = i64::try_from(after)
            .map_err(|_| format!("the number {after} is past flume's store {id}'s order"))?;
        let query = livestore_sqlite::EventQuery {
            since: Some(livestore_core::SeqNum::new(since, 0, 0)),
            until,
            filter: Some(names.iter().map(|name| (*name).to_string()).collect()),
            client_ids: None,
            session_ids: None,
            batch_size: Some(usize::MAX),
            include_client_only: false,
        };
        let events = leader
            .db()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .query_events(&query)
            .map_err(|error| format!("flume's store {id}'s log could not be read: {error}"))?;
        events
            .into_iter()
            .map(|event| {
                let number = u64::try_from(event.seq_num.global).map_err(|_| {
                    format!(
                        "flume's store {id} gives the event {} no number",
                        event.name
                    )
                })?;
                let event = Event::read(&event.name, event.args.clone())
                    .map_err(|refused| format!("flume's store {id} holds {refused}"))?;
                Ok(NumberedEvent { number, event })
            })
            .collect()
    }

    /// LiveStore's store, or words that say the store is shut.
    fn store(&self) -> Result<Store, String> {
        self.open
            .store()
            .ok_or_else(|| format!("flume's store {} is shut", self.open.id()))
    }
}

/// weir-resident's wait on the offers and the takes that flume's store's
/// tables hold, with what the cloud confirms of the store's offers, takes
/// and declines where the store has a backend
/// ([`LiveStoreDrive::follow_offers`]).
pub struct OffersWait {
    watch: Watch<DbQueryDef<Vec<String>>>,
    confirmed: Option<Confirmed>,
}

/// The upstream head of a store with a backend, as the wait last saw it,
/// and whether the cloud confirmed an offer, a take or a decline after one
/// head up to another.
struct Confirmed {
    heads: tokio::sync::watch::Receiver<livestore_core::SyncState>,
    seen: livestore_core::SeqNum,
    offered: Box<dyn Fn(livestore_core::SeqNum, livestore_core::SeqNum) -> bool + Send + Sync>,
}

impl OffersWait {
    /// Marks the offers and takes as they stand now, and what the cloud
    /// confirmed so far, as seen, and gives the rows of the offers and
    /// takes. So a commit or a confirmation during the read that follows
    /// still wakes the next [`OffersWait::changed`].
    pub fn seen(&mut self) -> Vec<String> {
        if let Some(confirmed) = &mut self.confirmed {
            confirmed.seen = confirmed.heads.borrow_and_update().upstream_head;
        }
        self.watch.seen()
    }

    /// Returns at the first commit that changed the offers or the takes
    /// since they were last seen, at the first confirmation of an offer, a
    /// take or a decline since then, or at the minute. At `stop`, or where
    /// the store shut, the call gives words that say why the wait ended.
    pub async fn changed(&mut self, stop: &CancellationToken) -> Result<(), String> {
        loop {
            let Some(confirmed) = &mut self.confirmed else {
                return self
                    .watch
                    .changed(stop)
                    .await
                    .map_err(|ended| ended.to_string());
            };
            tokio::select! {
                woke = self.watch.changed(stop) => {
                    return woke.map_err(|ended| ended.to_string());
                }
                moved = confirmed.heads.changed() => {
                    if moved.is_err() {
                        // The store's leader ended: the watch alone says
                        // why at its next wake.
                        self.confirmed = None;
                        continue;
                    }
                    let head = confirmed.heads.borrow_and_update().upstream_head;
                    let since = std::mem::replace(&mut confirmed.seen, head);
                    if head.is_greater_than(&since) && (confirmed.offered)(since, head) {
                        return Ok(());
                    }
                }
            }
        }
    }

    /// Runs `fact` on the rows of the offers and takes, at the start and
    /// at each wake. Returns the first answer that `fact` gives. At `stop`,
    /// or where the store shut, the call gives words that say why the
    /// wait ended.
    pub async fn until<A>(
        &mut self,
        stop: &CancellationToken,
        fact: impl FnMut(&Vec<String>) -> Option<A>,
    ) -> Result<A, String> {
        self.watch
            .until(stop, fact)
            .await
            .map_err(|ended| ended.to_string())
    }
}

/// weir-resident's wait on the moves with no answer in flume's store. The
/// wait follows the ids of those moves, as the query that `unanswered`
/// reads gives them.
pub struct MovesWait {
    watch: Watch<DbQueryDef<Vec<String>>>,
}

impl MovesWait {
    /// Marks the moves with no answer, as they stand now, as seen, and gives
    /// their ids. So a commit during the read that follows still wakes the
    /// next [`MovesWait::changed`].
    pub fn seen(&mut self) -> Vec<String> {
        self.watch.seen()
    }

    /// Returns at the first commit that changed the moves with no answer
    /// since they were last seen, or at the minute. At `stop`, or where the
    /// store shut, the call gives words that say why the wait ended.
    pub async fn changed(&mut self, stop: &CancellationToken) -> Result<(), String> {
        self.watch
            .changed(stop)
            .await
            .map_err(|ended| ended.to_string())
    }

    /// Runs `fact` on the ids of the moves with no answer, at the start and
    /// at each wake. Returns the first answer that `fact` gives. At
    /// `stop`, or where the store shut, the call gives words that say why
    /// the wait ended.
    pub async fn until<A>(
        &mut self,
        stop: &CancellationToken,
        fact: impl FnMut(&Vec<String>) -> Option<A>,
    ) -> Result<A, String> {
        self.watch
            .until(stop, fact)
            .await
            .map_err(|ended| ended.to_string())
    }
}

/// weir-resident's wait on the live controls that a host has not answered
/// in flume's store. The wait follows the ids of those controls, as
/// [`UNANSWERED_CONTROLS`] gives them.
pub struct ControlsWait {
    watch: Watch<DbQueryDef<Vec<String>>>,
}

impl ControlsWait {
    /// Marks the controls the host has not answered, as they stand now, as
    /// seen, and gives their ids. So a commit during the read that follows
    /// still wakes the next [`ControlsWait::changed`].
    pub fn seen(&mut self) -> Vec<String> {
        self.watch.seen()
    }

    /// Returns at the first commit that changed the controls the host has
    /// not answered since they were last seen, or at the minute. At `stop`,
    /// or where the store shut, the call gives words that say why the wait
    /// ended.
    pub async fn changed(&mut self, stop: &CancellationToken) -> Result<(), String> {
        self.watch
            .changed(stop)
            .await
            .map_err(|ended| ended.to_string())
    }

    /// Runs `fact` on the ids of the controls the host has not answered, at
    /// the start and at each wake. Returns the first answer that `fact`
    /// gives. At `stop`, or where the store shut, the call gives words that
    /// say why the wait ended.
    pub async fn until<A>(
        &mut self,
        stop: &CancellationToken,
        fact: impl FnMut(&Vec<String>) -> Option<A>,
    ) -> Result<A, String> {
        self.watch
            .until(stop, fact)
            .await
            .map_err(|ended| ended.to_string())
    }
}

impl HostRecords for LiveStoreDrive {
    fn registered(&self) -> Result<Vec<String>, String> {
        rows(&self.store()?, REGISTERED, &[text(PLACED), text(PLACED), text(UNPLACED)])?
            .iter()
            .map(|row| needed(row, "place"))
            .collect()
    }

    fn records_of(&self, place: &str) -> Result<Vec<flume_events::host::Event>, String> {
        place_events(&self.store()?, place)?
            .into_iter()
            .map(|(name, args)| {
                flume_events::host::Event::read(&name, args)
                    .map_err(|refused| format!("flume's store {} holds {refused}", self.open.id()))
            })
            .collect()
    }

    fn record(&self, events: &[flume_events::host::Event]) -> Result<(), String> {
        if events.is_empty() {
            return Ok(());
        }
        let inputs = events
            .iter()
            .map(|event| event.input().map_err(|refused| refused.to_string()))
            .collect::<Result<Vec<_>, String>>()?;
        self.runtime
            .block_on(self.open.commit(inputs))
            .map(|_| ())
            .map_err(|error| error.to_string())
    }
}

impl DriveStore for LiveStoreDrive {
    fn id(&self) -> &str {
        self.open.id()
    }

    fn places(&self) -> Result<Vec<PlaceFacts>, String> {
        places(&self.store()?, None)
    }

    fn places_of(&self, ids: &BTreeSet<String>) -> Result<Vec<PlaceFacts>, String> {
        places(&self.store()?, Some(ids))
    }

    fn place(&self, id: &str) -> Result<Option<PlaceFacts>, String> {
        Ok(self.places_of(&BTreeSet::from([id.to_string()]))?.pop())
    }

    /// The place's rows of `place_events`, in one query.
    fn events_of(&self, place: &str) -> Result<Vec<Event>, String> {
        place_events(&self.store()?, place)?
            .into_iter()
            .map(|(name, args)| {
                Event::read(&name, args)
                    .map_err(|refused| format!("flume's store {} holds {refused}", self.open.id()))
            })
            .collect()
    }

    /// Each move with no answer, in one query of the moves.
    fn unanswered(&self) -> Result<Vec<MoveFacts>, String> {
        rows(&self.store()?, UNANSWERED, &[])?
            .iter()
            .map(move_of)
            .collect()
    }

    /// Each live control, folded from the store's log of every writer: the
    /// asks in the store's settled order, those the cloud confirmed, up to
    /// the upstream head, where the store has a backend, and the whole log
    /// where it has none; and the answers from the whole log, the host's own
    /// that wait for the cloud to confirm them among them, so the host does
    /// no control again before the cloud confirms its answer. Where the
    /// store is shut, or its log cannot be read, the call gives why.
    fn controls(&self) -> Result<Vec<ControlFacts>, String> {
        let asks = self.logged(&[ASKED], true)?;
        let answers = self.logged(&[ANSWERED], false)?;
        Ok(Controls::of(&asks, &answers).controls())
    }

    /// Holds each event to its version's file through `Event::fits`. Then,
    /// under the profile's lock, holds the batch by the guard of a repeated
    /// commit against these places:
    ///
    /// - each place that the batch names
    /// - the place of each run that the batch's ends of runs name
    /// - the place that holds each id that the batch's questions and moves
    ///   are made under
    ///
    /// Then commits the checked input of each event that the guard takes
    /// through weir-resident, whose commit holds each to the store as the
    /// cloud speaks it. The profile refuses the whole commit, before it asks
    /// the store, where an event fails its schema, in words that hold no
    /// value of the event's.
    /// Each answer of a live control is held, under the same lock, against
    /// the controls of the store's whole log by [`Controls::admit`], which
    /// drops a host's answer again and refuses an answer of no control.
    /// It also refuses the whole commit where the guard refuses a launch,
    /// an end, a run, an end of a run, a question, a move's answer or a
    /// control's answer
    /// (each-stores-schema-is-closed-json-schema-one-folder-per-version,
    /// every-act-of-flume-is-safe-to-repeat). The call answers how many
    /// events the store took, once the store's leader holds them in the
    /// store's folder.
    fn commit(&self, events: &[Event]) -> Result<u64, String> {
        for event in events {
            event.fits()?;
        }
        let _one = self
            .committing
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let store = self.store()?;
        let mut named: BTreeSet<String> = events
            .iter()
            .filter_map(Event::place)
            .map(str::to_string)
            .collect();
        // Find the place in the whole store that each id of the batch names.
        // So the guard sees a run, a question or a move of another place.
        for event in events {
            match event {
                Event::StageEnded(ended) => named.extend(place_of_run(&store, &ended.run_id)?),
                Event::V2StageEnded(ended) => {
                    named.extend(place_of_run(&store, &ended.run_id)?);
                }
                Event::QuestionAsked(asked) => {
                    named.extend(place_of(&store, "questions", &asked.id)?);
                }
                Event::MoveMade(made) => named.extend(place_of(&store, "moves", &made.id)?),
                _ => {}
            }
        }
        let held = places(&store, Some(&named))?;
        let mut taken = Places::admit(events, &held)?;
        // An answer of a live control is held against the controls of the
        // store's whole log, the host's own unconfirmed events among them,
        // so a host answers each control once.
        if taken
            .iter()
            .any(|event| matches!(event, Event::LiveControlAnswered(_)))
        {
            let asks = self.logged(&[ASKED], false)?;
            let answers = self.logged(&[ANSWERED], false)?;
            taken = Controls::admit(&taken, &Controls::of(&asks, &answers).controls())?;
        }
        // A take or a decline is held against the offers of the store's
        // copy, its own unconfirmed events among them, so the host takes no
        // lease twice and declines it once for each lack.
        if taken
            .iter()
            .any(|event| matches!(event, Event::LeaseTaken(_) | Event::LaunchDeclined(_)))
        {
            let copy = self.logged(&OFFER_EVENTS, false)?;
            taken = Offers::of(&copy).admit(&taken);
        }
        if taken.is_empty() {
            return Ok(0);
        }
        let inputs = taken
            .iter()
            .map(|event| event.input().map_err(|refused| refused.to_string()))
            .collect::<Result<Vec<_>, String>>()?;
        self.runtime
            .block_on(self.open.commit(inputs))
            .map_err(|error| error.to_string())?;
        Ok(taken.len() as u64)
    }

    /// The events of version 4 that the open store's own client committed
    /// after `after`, read from its leader's log in the store's settled
    /// order, each with its number there: up to the upstream head that the
    /// cloud confirmed where the store has a backend, and the whole log
    /// where it has none. Each is read through weir-delivery's JSON. Where
    /// the store is shut, or its log cannot be read, the call gives why.
    /// The log is read whole past `after`: LiveStore's query left to its
    /// own batch gives the first 100 events alone, and a reader that reads
    /// once, as a command's confirm does, would miss every delivery past
    /// them (a-reader-keeps-its-own-position).
    fn deliveries(&self, after: u64) -> Result<Vec<weir_delivery::Numbered>, String> {
        let id = self.open.id();
        let leader = self
            .open
            .leader()
            .ok_or_else(|| format!("flume's store {id} is shut"))?;
        let until = match self.open.backend() {
            weir_resident::sync::Backend::None => None,
            weir_resident::sync::Backend::Cloud { .. }
            | weir_resident::sync::Backend::Given { .. } => {
                Some(leader.sync_state().borrow().upstream_head)
            }
        };
        let since = i64::try_from(after)
            .map_err(|_| format!("the number {after} is past flume's store {id}'s order"))?;
        let query = livestore_sqlite::EventQuery {
            since: Some(livestore_core::SeqNum::new(since, 0, 0)),
            until,
            filter: Some(
                DELIVERY_EVENTS
                    .iter()
                    .map(|name| (*name).to_string())
                    .collect(),
            ),
            client_ids: Some(vec![self.open.client_id().to_string()]),
            session_ids: None,
            batch_size: Some(usize::MAX),
            include_client_only: false,
        };
        let events = leader
            .db()
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .query_events(&query)
            .map_err(|error| format!("flume's store {id}'s log could not be read: {error}"))?;
        events
            .into_iter()
            .map(|event| {
                let number = u64::try_from(event.seq_num.global)
                    .ok()
                    .and_then(|number| weir_delivery::Number::new(number).ok())
                    .ok_or_else(|| {
                        format!(
                            "flume's store {id} gives the event {} no number",
                            event.name
                        )
                    })?;
                let read = weir_delivery::json::read(&event.args.to_string())
                    .map_err(|refused| format!("the event {} {refused}", event.name))?;
                Ok(weir_delivery::Numbered {
                    number,
                    event: read,
                })
            })
            .collect()
    }

    /// Each launch and end of every writer, read from the store's log
    /// after `after` in the store's settled order, each with its number
    /// there: those the cloud confirmed, up to the upstream head, where the
    /// store has a backend, and the whole log where it has none. None of
    /// the host's own that waits for the cloud to confirm it is among them,
    /// so a reader's position never passes an event that a rebase puts
    /// before it. The log is read whole past `after`, as `deliveries` reads
    /// it (a-reader-keeps-its-own-position). Where the store is shut, or
    /// its log cannot be read, the call gives why.
    fn launches(&self, after: u64) -> Result<Vec<NumberedEvent>, String> {
        self.logged_after(&LAUNCH_AND_END_EVENTS, after, true)
    }

    /// Each launch's offers, takes and declines, folded from the store's
    /// log of every writer in the store's settled order: those the cloud
    /// confirmed, up to the upstream head, where the store has a backend,
    /// and the whole log where it has none. None of the host's own that
    /// waits for the cloud to confirm it is among them
    /// (one-host-at-a-time-holds-a-launchs-numbered-lease). Where the
    /// store is shut, or its log cannot be read, the call gives why.
    fn offers(&self) -> Result<Vec<OfferFacts>, String> {
        let events = self.logged(&OFFER_EVENTS, true)?;
        Ok(Offers::of(&events).offers())
    }

    /// The versions the store was opened speaking: those the cloud speaks
    /// through `profiles::drive_store`, or those a test opened it with.
    fn speaks(&self, version: u32) -> bool {
        self.spoken.contains(&version)
    }

    /// weir-resident's health of the open store, part by part. weir answers
    /// it at any time, at the store's shut and after it too, so the profile
    /// never refuses it.
    fn sync(&self) -> Result<StoreSync, String> {
        Ok(sync_of(self.open.health()))
    }
}

/// The store's sync from weir-resident's `health`: none for a store with no
/// backend, and otherwise each part of the cloud's sync, the last error's
/// time read as seconds by the host's clock, which the seam writes as
/// RFC 3339's in UTC.
fn sync_of(health: SyncHealth) -> StoreSync {
    match health {
        SyncHealth::NoBackend => StoreSync::NoBackend,
        SyncHealth::Cloud(cloud) => StoreSync::Cloud(CloudSync {
            connected: cloud.connected,
            waiting: cloud.waiting as u64,
            last_error: cloud.last_error.map(|failure| SyncFailure {
                words: failure.words,
                at: flume_seams::seconds_of(failure.at),
            }),
            token_refusal: cloud.token_refusal,
        }),
    }
}

// ---- the store's tables, and what each event makes of them ----

/// A place's launch, and its end once the place ended. A launch of version
/// 3 also gives the place's stream and its priority at the launch,
/// `launch_stream` and `launch_priority`; `stream` is the place's stream
/// now, which a live control's move sets at its first answer where done,
/// else its launch's; `priority` is the place's priority now, its newest
/// change's, else its launch's. A launch of version 1 gives none of them
/// (flumes-store-records-each-wait-for-room-and-each-priority,
/// a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
fn places_table() -> Table {
    Table::new("places")
        .column(Column::text("id").primary_key())
        .column(Column::text("lease_launch").nullable())
        .column(Column::integer("lease_number").nullable())
        .column(Column::text("name"))
        .column(Column::text("kind"))
        .column(Column::text("repository").nullable())
        .column(Column::text("branch"))
        .column(Column::text("base"))
        .column(Column::text("launched_at"))
        .column(Column::text("ended_outcome").nullable())
        .column(Column::text("ended_commit").nullable())
        .column(Column::text("ended_at").nullable())
        .column(Column::text("launch_stream").nullable())
        .column(Column::text("stream").nullable())
        .column(Column::integer("launch_priority").nullable())
        .column(Column::integer("priority").nullable())
}

/// Each wait for room of a place's stage: its place, its stage, when flume
/// first read it, and when its end was read, null while it stands open. A
/// wait is unique by its place, stage and begin, and a stage waits once at a
/// time (flumes-store-records-each-wait-for-room-and-each-priority).
fn room_waits_table() -> Table {
    Table::new("room_waits")
        .column(Column::text("place"))
        .column(Column::text("stage"))
        .column(Column::text("began_at"))
        .column(Column::text("ended_at").nullable())
        .unique_index("waits_of_a_stage", &["place", "stage", "began_at"])
}

/// Each run of a place's stage. A run is unique by its id, and by its
/// place, stage and number
/// (a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone).
fn stage_starts_table() -> Table {
    Table::new("stage_starts")
        .column(Column::text("run_id"))
        .column(Column::text("place"))
        .column(Column::text("stage"))
        .column(Column::integer("run"))
        .column(Column::text("started_at"))
        .unique_index("runs_by_id", &["run_id"])
        .unique_index("runs_of_a_stage", &["place", "stage", "run"])
}

/// Each end of a run, unique by its run and its number.
fn stage_ends_table() -> Table {
    Table::new("stage_ends")
        .column(Column::text("run_id"))
        .column(Column::integer("end"))
        .column(Column::text("outcome"))
        .column(Column::text("ended_at"))
        .unique_index("ends_of_a_run", &["run_id", "end"])
}

/// Each question of a place, by its key. A row holds:
///
/// - the question's id, unique in the table
///   (a-rail-item-is-ordered-by-its-questions-time-ordered-id)
/// - its stage, words and addressee, as asked or as its words changed since
/// - its time
/// - its moves now, as JSON text
/// - the last hold put on it, and when that hold ended
/// - the answer that flume took
fn questions_table() -> Table {
    Table::new("questions")
        .column(Column::text("place"))
        .column(Column::text("question"))
        .column(Column::text("id"))
        .column(Column::text("stage").nullable())
        .column(Column::text("words").nullable())
        .column(Column::text("addressee").nullable())
        .column(Column::text("asked_at"))
        .column(Column::text("moves"))
        .column(Column::text("hold_words").nullable())
        .column(Column::text("hold_by").nullable())
        .column(Column::text("hold_at").nullable())
        .column(Column::text("hold_ended_at").nullable())
        .column(Column::text("answer_words").nullable())
        .column(Column::text("answer_by").nullable())
        .column(Column::text("answer_at").nullable())
        .unique_index("questions_of_a_place", &["place", "question"])
        .unique_index("questions_by_id", &["id"])
}

/// Each member's move, by its id. A row holds the move's place, its
/// question's id, the move, its words, who made it and when, and flume's
/// answer (a-members-move-on-a-places-question-is-an-event-in-flumes-store).
fn moves_table() -> Table {
    Table::new("moves")
        .column(Column::text("id").primary_key())
        .column(Column::text("place"))
        .column(Column::text("question"))
        .column(Column::text("move"))
        .column(Column::text("words").nullable())
        .column(Column::text("by"))
        .column(Column::text("made_at"))
        .column(Column::boolean("answer_done").nullable())
        .column(Column::text("answer_words").nullable())
        .column(Column::text("answer_host").nullable())
        .column(Column::text("answer_at").nullable())
}

/// The query of the moves with no answer, in order of their ids.
/// `unanswered` reads this query, and the wait on the moves follows it.
pub const UNANSWERED: &str = r#"select * from "moves" where "answer_at" is null order by "id""#;

/// The query of the ids of the live controls that a host has not
/// answered, in order of their ids, the host's id, or the empty text for
/// none, bound: a place's control with no answer, and a stream's control
/// with no answer of the host's. The wait on the controls follows it.
pub const UNANSWERED_CONTROLS: &str = r#"select "id" from "controls"
   where not exists (select 1 from "control_answers"
                     where "control_answers"."control" = "controls"."id"
                       and ("controls"."place" is not null
                            or "control_answers"."host" = ?))
   order by "id""#;

fn offers_table() -> Table {
    Table::new("offers")
        .column(Column::text("launch").primary_key())
        .column(Column::integer("lease"))
        .column(Column::text("expires_at"))
        .column(Column::text("repository"))
        .column(Column::text("kind"))
        .column(Column::text("name"))
        .column(Column::text("brief"))
        .column(Column::text("base").nullable())
        .column(Column::text("stream").nullable())
        .column(Column::integer("priority"))
        .column(Column::text("intent").nullable())
        .column(Column::boolean("hold_submission"))
}

/// The holder of each launch's numbered lease: the first take of it in
/// the store's order, its place, its host and when
/// (a-lease-goes-to-the-first-take-in-the-stores-order).
fn leases_table() -> Table {
    Table::new("leases")
        .column(Column::text("launch"))
        .column(Column::integer("lease"))
        .column(Column::text("place"))
        .column(Column::text("host").nullable())
        .column(Column::text("at"))
        .unique_index("leases_of_a_launch", &["launch", "lease"])
}

/// Each live control, by its id: its act as JSON, the stream and the place
/// that the act names, the priority that a reprioritise asks, each null
/// where the act names none, and its time. A control's first ask makes its
/// row (a-live-control-is-the-clouds-on-every-host). A move, the one act
/// that names both a stream and a place, gives its stream to its place's
/// row at its first answer, where done.
fn controls_table() -> Table {
    Table::new("controls")
        .column(Column::text("id").primary_key())
        .column(Column::text("act"))
        .column(Column::text("stream").nullable())
        .column(Column::text("place").nullable())
        .column(Column::integer("priority").nullable())
        .column(Column::text("asked_at"))
}

/// Each answer of a live control, by the control and the host, the host as
/// its id or the empty text for none: whether the host did the control,
/// its words and its time. A host's first answer of a control makes its
/// row (flume-host-does-each-live-control-and-each-host-answers-it).
fn control_answers_table() -> Table {
    Table::new("control_answers")
        .column(Column::text("control"))
        .column(Column::text("host"))
        .column(Column::boolean("done"))
        .column(Column::text("words").nullable())
        .column(Column::text("at"))
        .unique_index("answers_of_a_control", &["control", "host"])
}

fn text(value: &str) -> SqlValue {
    SqlValue::Text(value.to_string())
}

fn maybe(value: Option<&str>) -> SqlValue {
    value.map_or(SqlValue::Null, text)
}

fn number(value: i64) -> SqlValue {
    SqlValue::Integer(value)
}

/// A word of the schema, as the text that it is written as. Any value that
/// is not written as text is null.
fn word<T: serde::Serialize>(value: &T) -> SqlValue {
    match serde_json::to_value(value) {
        Ok(Value::String(word)) => SqlValue::Text(word),
        _ => SqlValue::Null,
    }
}

fn statement(sql: &str, binds: Vec<SqlValue>) -> SqlStatement {
    SqlStatement::new(sql, binds)
}

type Made = Result<Vec<SqlStatement>, MaterializeError>;

/// Every event of a place, whole and in the store's order: what a place's
/// state is built from
/// (each-place-is-a-state-machine-built-from-its-events).
fn place_events_table() -> Table {
    Table::new("place_events")
        .column(Column::integer("n").primary_key())
        .column(Column::text("place"))
        .column(Column::text("name"))
        .column(Column::text("args"))
        .index("events_of_a_place", &["place", "n"])
}

/// The row that keeps `event` whole among those of `place`.
fn kept<E: livestore_schema::Event + serde::Serialize>(place: &str, event: &E) -> Made {
    let args =
        serde_json::to_string(event).map_err(|error| MaterializeError::Other(error.to_string()))?;
    Ok(vec![statement(
        r#"insert into "place_events" ("place", "name", "args") values (?, ?, ?)"#,
        vec![text(place), text(E::NAME), text(&args)],
    )])
}

fn lease_of(lease: &flume_events::v1::Lease) -> (SqlValue, SqlValue) {
    match &lease.0 {
        Some(lease) => (text(&lease.launch), number(lease.number)),
        None => (SqlValue::Null, SqlValue::Null),
    }
}

fn lease_of_v3(lease: &flume_events::v3::Lease) -> (SqlValue, SqlValue) {
    match &lease.0 {
        Some(lease) => (text(&lease.launch), number(lease.number)),
        None => (SqlValue::Null, SqlValue::Null),
    }
}

/// The row of a run's start, of either version.
fn stage_started(
    run_id: &str,
    place: &str,
    stage: &str,
    run: i64,
    started_at: &str,
) -> SqlStatement {
    statement(
        r#"insert into "stage_starts" ("run_id", "place", "stage", "run", "started_at")
           select ?, ?, ?, ?, ? where exists (select 1 from "places" where "id" = ?)
             and ? = 1 + (select count(*) from "stage_starts"
                          where "place" = ? and "stage" = ?)
           on conflict do nothing"#,
        vec![
            text(run_id),
            text(place),
            text(stage),
            number(run),
            text(started_at),
            text(place),
            number(run),
            text(place),
            text(stage),
        ],
    )
}

/// The row that an end of a run takes, from either version's `StageEnded`.
/// The end takes its row only where it is one past the run's last end and
/// its run stands. Any other end changes nothing.
fn stage_ended(run_id: &str, end: i64, outcome: SqlValue, ended_at: &str) -> SqlStatement {
    statement(
        r#"insert into "stage_ends" ("run_id", "end", "outcome", "ended_at")
           select ?, ?, ?, ? where exists (select 1 from "stage_starts" where "run_id" = ?)
             and ? = 1 + (select count(*) from "stage_ends" where "run_id" = ?)
           on conflict do nothing"#,
        vec![
            text(run_id),
            number(end),
            outcome,
            text(ended_at),
            text(run_id),
            number(end),
            text(run_id),
        ],
    )
}

/// flume's store as each store opens: every version of the pinned schema,
/// the generated check of an event against its version, and the field of
/// each event that names its maker, all as flume-events gives them.
/// weir-resident's commit holds each event to it before LiveStore takes
/// any, so an event that the cloud would refuse is refused on the host
/// (flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds,
/// a-refused-push-waits-on-its-copy-and-is-shown).
pub const SPOKEN: weir_resident::check::Spoken = weir_resident::check::Spoken {
    names: flume_events::NAMES,
    check: flume_events::check,
    makers: flume_events::MAKERS,
};

/// What one store of flume's holds: its schema, its events with their check,
/// and the versions of a drive's events among them.
#[derive(Clone, Copy)]
pub struct Holds {
    pub schema: fn() -> SchemaBuilder,
    pub spoken: weir_resident::check::Spoken,
    pub versions: &'static [u32],
}

/// The store of a drive.
pub const DRIVE: Holds = Holds {
    schema,
    spoken: SPOKEN,
    versions: flume_events::VERSIONS,
};

/// The computer's own store, whose one version of a drive's events is that of
/// a delivery's.
pub const HOST: Holds = Holds {
    schema: host_schema,
    spoken: HOST_SPOKEN,
    versions: &[flume_events::DELIVERIES],
};

/// The computer's own store as it opens: the events of `flume-host-store`,
/// and a delivery's four events, since a message to a role of this computer
/// is recorded here. It has no backend, so no event of it names a maker that a
/// cloud would check
/// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
pub const HOST_SPOKEN: weir_resident::check::Spoken = weir_resident::check::Spoken {
    names: &HOST_EVENTS,
    check: host_check,
    makers: &[],
};

/// The names of the events that the computer's own store holds.
const HOST_EVENTS: [&str; flume_events::host::NAMES.len() + DELIVERY_EVENTS.len()] = {
    let own = flume_events::host::NAMES;
    let mut names = [""; flume_events::host::NAMES.len() + DELIVERY_EVENTS.len()];
    let mut at = 0;
    while at < names.len() {
        names[at] = if at < own.len() {
            own[at]
        } else {
            DELIVERY_EVENTS[at - own.len()]
        };
        at += 1;
    }
    names
};

/// Holds an event of the computer's own store to the file of its schema.
fn host_check(name: &str, args: &Value) -> Result<(), flume_events::Refused> {
    if DELIVERY_EVENTS.contains(&name) {
        return flume_events::check(name, args);
    }
    flume_events::host::check(name, args)
}

/// The name of a place's registration on this computer, and of its end.
const PLACED: &str = name_of::<flume_events::host::v1::PlaceRegistered>();
const UNPLACED: &str = name_of::<flume_events::host::v1::PlaceUnregistered>();

/// The places whose last registration no unregistration follows.
const REGISTERED: &str = r#"select "place" from "place_events" as "last"
     where "name" = ?
       and not exists (select 1 from "place_events" as "later"
                        where "later"."place" = "last"."place" and "later"."n" > "last"."n"
                          and "later"."name" in (?, ?))
     order by "place""#;

/// The name of a live control's ask, which the profile reads from the
/// store's log in its settled order.
const ASKED: &str = name_of::<flume_events::v1::LiveControlAsked>();

/// The name of a live control's answer, which the profile reads from the
/// store's whole log.
const ANSWERED: &str = name_of::<flume_events::v1::LiveControlAnswered>();

/// The names of a delivery's four events, version 4's, which the profile
/// reads from the store's log (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
const DELIVERY_EVENTS: [&str; 4] = [
    name_of::<flume_events::v4::Delivery>(),
    name_of::<flume_events::v4::Handover>(),
    name_of::<flume_events::v4::Confirmation>(),
    name_of::<flume_events::v4::Known>(),
];

/// The rows of each launch's offer, its lease and expiry, and of each take,
/// its lease, place and host, that a wait on a store's offers follows.
pub const OFFERS_AND_TAKES: &str = r#"select "launch" || ' ' || "lease" || ' ' || "expires_at" as "row"
       from "offers"
     union all
     select "launch" || ' ' || "lease" || ' ' || "place" || ' ' || coalesce("host", '') as "row"
       from "leases"
     order by "row""#;

/// The names of a launch's offer, a host's take and a host's decline,
/// which the profile reads from the store's log
/// (a-launch-is-offered-only-to-hosts-that-can-take-it).
const OFFER_EVENTS: [&str; 3] = [
    name_of::<flume_events::v1::LaunchOffered>(),
    name_of::<flume_events::v1::LeaseTaken>(),
    name_of::<flume_events::v5::LaunchDeclined>(),
];

/// The schema of flume's store, as LiveStore keeps it. The schema holds
/// every event that flume-events names, since LiveStore skips an event it
/// does not know. It also holds the tables and the materializer of each
/// event. Each materializer writes what `Places::apply` gives for its
/// event. A delivery's events and a decline write no table, the store's log
/// alone holding them, and neither does an event that flume does nothing of
/// (each-event-of-a-place-holds-its-own-facts). It is given unbuilt, as
/// weir-resident's opening takes it, so that weir adds the table that names
/// the build filling the store's tables
/// (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
pub fn schema() -> SchemaBuilder {
    use flume_events::{v1, v10, v2, v3, v4, v5, v6, v7, v8, v9};
    Schema::builder()
        .table(places_table())
        .table(room_waits_table())
        .table(stage_starts_table())
        .table(stage_ends_table())
        .table(questions_table())
        .table(moves_table())
        .table(offers_table())
        .table(leases_table())
        .table(controls_table())
        .table(control_answers_table())
        .table(place_events_table())
        // A place's first launch makes its row, and the store keeps the
        // row. A launch again changes nothing.
        .materialize::<v1::PlaceLaunched, _>(|e, _| -> Made {
            let (launch, number_) = lease_of(&e.lease);
            Ok(vec![statement(
                r#"insert into "places" ("id", "lease_launch", "lease_number", "name", "kind",
                     "repository", "branch", "base", "launched_at")
                   values (?, ?, ?, ?, ?, ?, ?, ?, ?)
                   on conflict ("id") do nothing"#,
                vec![
                    text(&e.place),
                    launch,
                    number_,
                    text(&e.name),
                    text(&e.kind),
                    maybe(e.repository.as_deref()),
                    text(&e.branch),
                    text(&e.base),
                    text(&e.launched_at),
                ],
            )])
        })
        // A launch of version 3 makes the place's row as version 1's does,
        // with its stream and its priority, each as its launch's and its own.
        .materialize::<v3::PlaceLaunched, _>(|e, _| -> Made {
            let (launch, number_) = lease_of_v3(&e.lease);
            Ok(vec![statement(
                r#"insert into "places" ("id", "lease_launch", "lease_number", "name", "kind",
                     "repository", "branch", "base", "launched_at", "launch_stream", "stream",
                     "launch_priority", "priority")
                   values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
                   on conflict ("id") do nothing"#,
                vec![
                    text(&e.place),
                    launch,
                    number_,
                    text(&e.name),
                    text(&e.kind),
                    maybe(e.repository.as_deref()),
                    text(&e.branch),
                    text(&e.base),
                    text(&e.launched_at),
                    text(&e.stream),
                    text(&e.stream),
                    number(e.priority),
                    number(e.priority),
                ],
            )])
        })
        // A place's first end sets the end in its row, and ends each of its
        // waits that stands open at the end's time, so no wait outlives its
        // place. An end again changes nothing.
        .materialize::<v1::PlaceEnded, _>(|e, _| -> Made {
            Ok(vec![
                statement(
                    r#"update "room_waits" set "ended_at" = ?
                       where "place" = ? and "ended_at" is null
                         and exists (select 1 from "places"
                                     where "id" = ? and "ended_outcome" is null)"#,
                    vec![text(&e.ended_at), text(&e.place), text(&e.place)],
                ),
                statement(
                    r#"update "places" set "ended_outcome" = ?, "ended_commit" = ?, "ended_at" = ?
                       where "id" = ? and "ended_outcome" is null"#,
                    vec![
                        word(&e.outcome),
                        maybe(e.commit.as_deref()),
                        text(&e.ended_at),
                        text(&e.place),
                    ],
                ),
            ])
        })
        // A change of a place's priority sets its priority now.
        .materialize::<v3::PlacePriorityChanged, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"update "places" set "priority" = ? where "id" = ?"#,
                vec![number(e.priority), text(&e.place)],
            )])
        })
        // A wait's begin takes its row where its place stands with no end
        // and its stage has no wait open. Any other begin changes nothing.
        .materialize::<v3::RoomWaitBegan, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"insert into "room_waits" ("place", "stage", "began_at")
                   select ?, ?, ? where exists (select 1 from "places"
                                                where "id" = ? and "ended_outcome" is null)
                     and not exists (select 1 from "room_waits"
                                     where "place" = ? and "stage" = ? and "ended_at" is null)
                   on conflict do nothing"#,
                vec![
                    text(&e.place),
                    text(&e.stage),
                    text(&e.began_at),
                    text(&e.place),
                    text(&e.place),
                    text(&e.stage),
                ],
            )])
        })
        // A wait's end ends its stage's open wait at its time.
        .materialize::<v3::RoomWaitEnded, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"update "room_waits" set "ended_at" = ?
                   where "place" = ? and "stage" = ? and "ended_at" is null"#,
                vec![text(&e.ended_at), text(&e.place), text(&e.stage)],
            )])
        })
        // A run of a place that stands takes its row only where it is one
        // past the stage's last run. Its id must also name no run held. Any
        // other run changes nothing. A start of version 8 does the same: what
        // it runs is in the store's log alone.
        .materialize::<v1::StageStarted, _>(|e, _| -> Made {
            Ok(vec![stage_started(
                &e.run_id,
                &e.place,
                &e.stage,
                e.run,
                &e.started_at,
            )])
        })
        .materialize::<v8::StageStarted, _>(|e, _| -> Made {
            Ok(vec![stage_started(
                &e.run_id,
                &e.place,
                &e.stage,
                e.run,
                &e.started_at,
            )])
        })
        // An end of a run that stands takes its row where it is one past the
        // run's last end. Any other end changes nothing.
        .materialize::<v1::StageEnded, _>(|e, _| -> Made {
            Ok(vec![stage_ended(
                &e.run_id,
                e.end,
                word(&e.outcome),
                &e.ended_at,
            )])
        })
        // The end of a command stage's failed run does the same. Only
        // version 2 holds that end.
        .materialize::<v2::StageEnded, _>(|e, _| -> Made {
            Ok(vec![stage_ended(
                &e.run_id,
                e.end,
                word(&e.outcome),
                &e.ended_at,
            )])
        })
        // A question of a place that stands takes its row once, by its key.
        // Asking the question again changes nothing.
        .materialize::<v1::QuestionAsked, _>(|e, _| -> Made {
            let moves = serde_json::to_string(&e.moves)
                .map_err(|error| MaterializeError::Other(error.to_string()))?;
            Ok(vec![statement(
                r#"insert into "questions" ("place", "question", "id", "stage", "words",
                     "addressee", "asked_at", "moves")
                   select ?, ?, ?, ?, ?, ?, ?, ? where exists (select 1 from "places" where "id" = ?)
                   on conflict do nothing"#,
                vec![
                    text(&e.place),
                    text(&e.question),
                    text(&e.id),
                    maybe(e.stage.as_deref()),
                    maybe(e.words.as_deref()),
                    maybe(e.addressee.as_deref()),
                    text(&e.asked_at),
                    text(&moves),
                    text(&e.place),
                ],
            )])
        })
        // A question's first answer sets the answer in its row, by the
        // question's id. An answer again changes nothing.
        .materialize::<v1::QuestionAnswered, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"update "questions" set "answer_words" = ?, "answer_by" = ?, "answer_at" = ?
                   where "id" = ? and "place" = ? and "answer_at" is null"#,
                vec![
                    text(&e.words),
                    maybe(e.by.as_deref()),
                    text(&e.at),
                    text(&e.question),
                    text(&e.place),
                ],
            )])
        })
        // A hold on a question sets the hold in its row, by the question's
        // id. The hold replaces any hold before it, and stands.
        .materialize::<v1::QuestionHeld, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"update "questions" set "hold_words" = ?, "hold_by" = ?, "hold_at" = ?,
                     "hold_ended_at" = null
                   where "id" = ? and "place" = ?"#,
                vec![
                    text(&e.words),
                    maybe(e.by.as_deref()),
                    text(&e.at),
                    text(&e.question),
                    text(&e.place),
                ],
            )])
        })
        // The end of a question's hold sets when the hold ended, by the
        // question's id, where a hold stands.
        .materialize::<v1::QuestionHoldEnded, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"update "questions" set "hold_ended_at" = ?
                   where "id" = ? and "place" = ? and "hold_at" is not null
                     and "hold_ended_at" is null"#,
                vec![text(&e.at), text(&e.question), text(&e.place)],
            )])
        })
        // A change of a question's words sets the words in its row, by the
        // question's id.
        .materialize::<v1::QuestionWordsChanged, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"update "questions" set "words" = ? where "id" = ? and "place" = ?"#,
                vec![text(&e.words), text(&e.question), text(&e.place)],
            )])
        })
        // A change of a question's moves sets the moves in its row, by the
        // question's id.
        .materialize::<v1::QuestionMovesChanged, _>(|e, _| -> Made {
            let moves = serde_json::to_string(&e.moves)
                .map_err(|error| MaterializeError::Other(error.to_string()))?;
            Ok(vec![statement(
                r#"update "questions" set "moves" = ? where "id" = ? and "place" = ?"#,
                vec![text(&moves), text(&e.question), text(&e.place)],
            )])
        })
        // A move of a place that stands takes its row once, by its id.
        .materialize::<v1::MoveMade, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"insert into "moves" ("id", "place", "question", "move", "words", "by",
                     "made_at")
                   select ?, ?, ?, ?, ?, ?, ? where exists (select 1 from "places" where "id" = ?)
                   on conflict ("id") do nothing"#,
                vec![
                    text(&e.id),
                    text(&e.place),
                    text(&e.question),
                    word(&e.move_),
                    maybe(e.words.as_deref()),
                    text(&e.by),
                    text(&e.made_at),
                    text(&e.place),
                ],
            )])
        })
        // A move's first answer sets the answer in its row. An answer again
        // changes nothing.
        .materialize::<v1::MoveAnswered, _>(|e, _| -> Made {
            let mut made = kept(&e.place, &e)?;
            made.push(statement(
                r#"update "moves" set "answer_done" = ?, "answer_words" = ?, "answer_host" = ?,
                     "answer_at" = ?
                   where "id" = ? and "place" = ? and "answer_at" is null"#,
                vec![
                    number(i64::from(e.done)),
                    maybe(e.words.as_deref()),
                    maybe(e.host.as_deref()),
                    text(&e.at),
                    text(&e.id),
                    text(&e.place),
                ],
            ));
            Ok(made)
        })
        .materialize::<v1::LaunchOffered, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"insert or replace into "offers" ("launch", "lease", "expires_at",
                     "repository", "kind", "name", "brief", "base", "stream", "priority",
                     "intent", "hold_submission")
                   values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
                vec![
                    text(&e.launch),
                    number(e.lease),
                    text(&e.expires_at),
                    text(&e.repository),
                    text(&e.kind),
                    text(&e.name),
                    text(&e.brief),
                    maybe(e.base.as_deref()),
                    maybe(e.stream.as_deref()),
                    number(e.priority),
                    maybe(e.intent.as_deref()),
                    number(i64::from(e.hold_submission)),
                ],
            )])
        })
        // A delivery's events are read from the store's log, and make no
        // row of any table.
        .materialize::<v4::Delivery, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v4::Handover, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v4::Confirmation, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v4::Known, _>(|_, _| -> Made { Ok(vec![]) })
        // A host's decline is read from the store's log, and makes no row
        // of any table.
        .materialize::<v5::LaunchDeclined, _>(|_, _| -> Made { Ok(vec![]) })
        // flume does nothing of an account's reading, an offer of version 7,
        // a delivery's events in version 9 or a member's signed claim of a
        // move, and knows each, so that the store takes it.
        .materialize::<v6::ReadingTaken, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v7::LaunchOffered, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v9::Delivery, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v9::Handover, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v9::Confirmation, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v9::Known, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v9::MoveSigned, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v9::LaunchOffered, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v9::MergeRequested, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v9::MergeCancelRequested, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v9::MergeStatusChanged, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v9::PlaceLaunched, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v9::PlaceEnded, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v10::AccountChanged, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::ActEnded, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::ActStarted, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::AgentDialogClosed, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::AgentDialogOpened, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::AgentHeadMoved, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::AgentOpened, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::AgentStarted, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::AnswerReceived, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::BaseRevisionChanged, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::CheckoutAdded, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::CheckoutMoveFailed, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::CheckoutMoved, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::ConversationCarryFailed, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::DecisionAnswered, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::FinishRequested, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::FixEnded, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::FixLaunched, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::ForecastChanged, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::LandingRefused, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::MoveClaimed, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::MoveTaken, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::PlaceCreated, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::PlaceEnded, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::PlaceLaunched, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::PlacePriorityChanged, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::PlaceRemoved, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::PlaceStreamChanged, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::PlaceTidied, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::PromotionPolicyRaised, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::PromptReceived, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::PromptSent, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::QuestionAnswered, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::QuestionAsked, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::ReadinessStepFinished, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::RetryRequested, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::RoleWakeFailed, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::RoleWoken, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::RoomWaitBegan, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::RoomWaitEnded, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::SessionAdded, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::SessionClosed, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::SessionIdled, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::SessionKeptOpen, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::StageEnded, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::StageEntered, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::StageHibernated, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::StageLimitPassed, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::StageRecovered, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::StageRefused, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::StageResumed, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::StageStarted, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::StageStopped, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::StageStuck, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::StartSettingsDiffered, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::StopRequested, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::SubmissionBlocked, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::SubmissionEnded, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::SubmissionQueued, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::SubmissionRequested, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::TakeEnded, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::TakeQueued, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::TakeRequested, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::TransitionApplied, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::WaitBegan, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::WaitChanged, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::WaitEnded, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::WaitLimitPassed, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::WaitStalled, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::WorkSaved, _>(|e, _| kept(&e.place, &e))
        .materialize::<v10::WorkSentBack, _>(|e, _| kept(&e.place, &e))
        // A lease's first take in the store's order takes its row, and a
        // later take of the same lease changes nothing. A rebase applies
        // the log again in the order the cloud fixed, so the row names the
        // holder that the fold's first take and the broker name
        // (a-lease-goes-to-the-first-take-in-the-stores-order).
        .materialize::<v1::LeaseTaken, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"insert into "leases" ("launch", "lease", "place", "host", "at")
                   values (?, ?, ?, ?, ?)
                   on conflict ("launch", "lease") do nothing"#,
                vec![
                    text(&e.launch),
                    number(e.lease),
                    text(&e.place),
                    maybe(e.host.as_deref()),
                    text(&e.at),
                ],
            )])
        })
        // A control's first ask makes its row, with what its act names. An
        // ask again changes nothing.
        .materialize::<v1::LiveControlAsked, _>(|e, _| -> Made {
            let act = serde_json::to_string(&e.control)
                .map_err(|error| MaterializeError::Other(error.to_string()))?;
            let (stream, place, priority) = match &e.control {
                v1::ControlAct::Pause { stream }
                | v1::ControlAct::Resume { stream }
                | v1::ControlAct::Drain { stream } => (text(stream), SqlValue::Null, SqlValue::Null),
                v1::ControlAct::Reprioritise { place, priority } => {
                    (SqlValue::Null, text(place), number(*priority))
                }
                v1::ControlAct::Move { place, stream } => {
                    (text(stream), text(place), SqlValue::Null)
                }
            };
            Ok(vec![statement(
                r#"insert into "controls" ("id", "act", "stream", "place", "priority", "asked_at")
                   values (?, ?, ?, ?, ?, ?)
                   on conflict ("id") do nothing"#,
                vec![text(&e.id), text(&act), stream, place, priority, text(&e.at)],
            )])
        })
        // A host's first answer of a control makes its row, the host as the
        // empty text where none; an answer again of the host changes
        // nothing. A move's first answer, where done, first sets its place's
        // stream to the move's, as the fold does; every other answer changes
        // no place
        // (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
        .materialize::<v1::LiveControlAnswered, _>(|e, _| -> Made {
            let host = e.host.as_deref().unwrap_or_default();
            let args = serde_json::to_string(&e)
                .map_err(|error| MaterializeError::Other(error.to_string()))?;
            let mut made = vec![statement(
                r#"insert into "place_events" ("place", "name", "args")
                   select "place", ?, ? from "controls"
                    where "id" = ? and "place" is not null"#,
                vec![text(ANSWERED), text(&args), text(&e.id)],
            )];
            if e.done {
                made.push(statement(
                    r#"update "places"
                          set "stream" = (select "stream" from "controls" where "id" = ?)
                        where "id" = (select "place" from "controls"
                                       where "id" = ? and "stream" is not null)
                          and not exists (select 1 from "control_answers" where "control" = ?)"#,
                    vec![text(&e.id), text(&e.id), text(&e.id)],
                ));
            }
            made.push(statement(
                r#"insert into "control_answers" ("control", "host", "done", "words", "at")
                   values (?, ?, ?, ?, ?)
                   on conflict do nothing"#,
                vec![
                    text(&e.id),
                    text(host),
                    number(i64::from(e.done)),
                    maybe(e.words.as_deref()),
                    text(&e.at),
                ],
            ));
            Ok(made)
        })
}

/// The schema of the computer's own store, as LiveStore keeps it: every event
/// of `flume-host-store`, and a delivery's four events, which the store's log
/// alone holds
/// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
pub fn host_schema() -> SchemaBuilder {
    use flume_events::{host::v1 as host, v4};
    Schema::builder()
        .table(place_events_table())
        .materialize::<v4::Delivery, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v4::Handover, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v4::Confirmation, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<v4::Known, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<host::AccountRead, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<host::AccountSpent, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<host::AgentLeft, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::AgentRead, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::AgentRecordFound, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::AgentRegistered, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::BranchKept, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<host::BranchReleased, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<host::CheckoutRegistered, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::CluesShown, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::ConversationProcessesRead, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::EntryPassedOver, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::NotesLaunchEnded, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<host::NotesLaunchOwed, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<host::NotesRead, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<host::OriginAdded, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<host::PlaceRegistered, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::PlaceUnregistered, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::ProcessTrackingEnded, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::ProcessTrackingStarted, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::RepositoriesChanged, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<host::ScreenRead, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::SessionNamed, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::StageOrdered, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::StreamDrained, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<host::StreamPaused, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<host::StreamResumed, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<host::SubmissionUnread, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::TerminalRecordChanged, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<host::TerminalRecordRemoved, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<host::TerminalUsed, _>(|e, _| kept(&e.place, &e))
        .materialize::<host::WatchFinished, _>(|_, _| -> Made { Ok(vec![]) })
        .materialize::<host::WatchStarted, _>(|_, _| -> Made { Ok(vec![]) })
}

// ---- the places, read from the tables ----

fn rows(store: &Store, sql: &str, binds: &[SqlValue]) -> Result<Vec<Map<String, Value>>, String> {
    store
        .query_raw(sql, binds)
        .map_err(|error| format!("flume's store could not be read: {error}"))
}

fn field(row: &Map<String, Value>, name: &str) -> Option<String> {
    row.get(name).and_then(Value::as_str).map(str::to_string)
}

fn whole(row: &Map<String, Value>, name: &str) -> Option<i64> {
    row.get(name).and_then(Value::as_i64)
}

fn needed(row: &Map<String, Value>, name: &str) -> Result<String, String> {
    field(row, name).ok_or_else(|| format!("flume's store holds a row with no {name}: {row:?}"))
}

/// Each event that the table `place_events` keeps of `place`, its name with
/// its arguments, in the store's order.
fn place_events(store: &Store, place: &str) -> Result<Vec<(String, Value)>, String> {
    rows(
        store,
        r#"select "name", "args" from "place_events" where "place" = ? order by "n""#,
        &[text(place)],
    )?
    .iter()
    .map(|row| {
        let args = serde_json::from_str(&needed(row, "args")?)
            .map_err(|error| format!("flume's store holds an event that is no JSON: {error}"))?;
        Ok((needed(row, "name")?, args))
    })
    .collect()
}

/// The id of the place of the run `run_id`, where the store holds the run.
fn place_of_run(store: &Store, run_id: &str) -> Result<Option<String>, String> {
    let rows = rows(
        store,
        r#"select "place" from "stage_starts" where "run_id" = ?"#,
        &[text(run_id)],
    )?;
    Ok(rows.first().and_then(|row| field(row, "place")))
}

/// The place of the row with the id `id` in the table `table`, `questions`
/// or `moves`, where the store holds that row.
fn place_of(store: &Store, table: &str, id: &str) -> Result<Option<String>, String> {
    let rows = rows(
        store,
        &format!(r#"select "place" from "{table}" where "id" = ?"#),
        &[text(id)],
    )?;
    Ok(rows.first().and_then(|row| field(row, "place")))
}

/// A move as its row in `moves` holds it, with its answer once it has one.
fn move_of(row: &Map<String, Value>) -> Result<MoveFacts, String> {
    let done = row.get("answer_done").and_then(|done| {
        done.as_bool()
            .or_else(|| done.as_i64().map(|done| done != 0))
    });
    let answer = match (done, field(row, "answer_at")) {
        (Some(done), Some(at)) => Some(MoveAnswerFacts {
            done,
            words: field(row, "answer_words"),
            host: field(row, "answer_host"),
            at,
        }),
        _ => None,
    };
    Ok(MoveFacts {
        id: needed(row, "id")?,
        place: needed(row, "place")?,
        question: needed(row, "question")?,
        r#move: needed(row, "move")?,
        words: field(row, "words"),
        by: needed(row, "by")?,
        made_at: needed(row, "made_at")?,
        answer,
    })
}

/// The condition that a row's `column` is one of the ids bound as one text,
/// a JSON list. So a query's text is the same however many ids it is asked
/// for.
fn one_of(column: &str) -> String {
    format!("{column} in (select value from json_each(?))")
}

/// Each row that `sql` gives for the places of `ids`, read by `read`, by
/// the row's place, a place's rows in the query's order.
fn by_place<T>(
    store: &Store,
    sql: &str,
    ids: &[SqlValue],
    read: impl Fn(&Map<String, Value>) -> Result<T, String>,
) -> Result<BTreeMap<String, Vec<T>>, String> {
    let mut by: BTreeMap<String, Vec<T>> = BTreeMap::new();
    for row in rows(store, sql, ids)? {
        by.entry(needed(&row, "place")?)
            .or_default()
            .push(read(&row)?);
    }
    Ok(by)
}

/// The stages of each place of `ids`, by the place, in order of their
/// names, each with its runs. Each run comes with its ends, in order of
/// their numbers.
fn stages_of(store: &Store, ids: &[SqlValue]) -> Result<BTreeMap<String, Vec<StageFacts>>, String> {
    // Read every end of the places' runs in one query, by the run's id.
    let mut ends: BTreeMap<String, Vec<RunEndFacts>> = BTreeMap::new();
    for end in rows(
        store,
        &format!(
            r#"select "stage_ends".* from "stage_ends" join "stage_starts" on "stage_starts"."run_id" = "stage_ends"."run_id" where {} order by "stage_ends"."run_id", "stage_ends"."end""#,
            one_of(r#""stage_starts"."place""#)
        ),
        ids,
    )? {
        ends.entry(needed(&end, "run_id")?)
            .or_default()
            .push(RunEndFacts {
                end: whole(&end, "end").unwrap_or_default(),
                outcome: needed(&end, "outcome")?,
                ended_at: needed(&end, "ended_at")?,
            });
    }
    let mut by: BTreeMap<String, Vec<StageFacts>> = BTreeMap::new();
    for row in rows(
        store,
        &format!(
            r#"select * from "stage_starts" where {} order by "place", "stage", "run""#,
            one_of(r#""place""#)
        ),
        ids,
    )? {
        let run_id = needed(&row, "run_id")?;
        let ends = ends.remove(&run_id).unwrap_or_default();
        let run = RunFacts {
            run_id,
            run: whole(&row, "run").unwrap_or_default(),
            started_at: needed(&row, "started_at")?,
            ends,
        };
        let name = needed(&row, "stage")?;
        let stages = by.entry(needed(&row, "place")?).or_default();
        match stages.last_mut() {
            Some(stage) if stage.name == name => stage.runs.push(run),
            _ => stages.push(StageFacts {
                name,
                runs: vec![run],
            }),
        }
    }
    Ok(by)
}

/// A wait for room as its row in `room_waits` holds it, with its end once
/// it ended.
fn wait_of(row: &Map<String, Value>) -> Result<RoomWaitFacts, String> {
    Ok(RoomWaitFacts {
        stage: needed(row, "stage")?,
        began_at: needed(row, "began_at")?,
        ended_at: field(row, "ended_at"),
    })
}

/// A question as its row in `questions` holds it, with its last hold and
/// its answer.
fn question_of(question: &Map<String, Value>) -> Result<QuestionFacts, String> {
    let answer = match (
        field(question, "answer_words"),
        field(question, "answer_at"),
    ) {
        (Some(words), Some(at)) => Some(AnswerFacts {
            words,
            by: field(question, "answer_by"),
            at,
        }),
        _ => None,
    };
    let hold = match (field(question, "hold_words"), field(question, "hold_at")) {
        (Some(words), Some(at)) => Some(HoldFacts {
            words,
            by: field(question, "hold_by"),
            at,
            ended: field(question, "hold_ended_at"),
        }),
        _ => None,
    };
    let moves = needed(question, "moves")?;
    let moves = serde_json::from_str(&moves).map_err(|error| {
        format!("flume's store holds a question whose moves, {moves}, are no list: {error}")
    })?;
    Ok(QuestionFacts {
        key: needed(question, "question")?,
        id: needed(question, "id")?,
        stage: field(question, "stage"),
        words: field(question, "words"),
        addressee: field(question, "addressee"),
        asked_at: needed(question, "asked_at")?,
        moves,
        hold,
        answer,
    })
}

/// Each place that the store's tables hold, in order of its id, or only
/// those of `ids`. Each place comes with its launch, its end, its
/// priority, and the runs of its stages with their ends. It also comes
/// with its questions in order of their keys, its moves in order of their
/// ids, and its waits for room in order of stage and then of begin.
///
/// The read makes one query of each table for all of its places, however
/// many they are, under one hold of the lock of the store's connection. So
/// it waits for that lock once, and no commit comes between two of its
/// queries.
fn places(store: &Store, ids: Option<&BTreeSet<String>>) -> Result<Vec<PlaceFacts>, String> {
    // The connection's lock is reentrant: each query below takes it again.
    store
        .sqlite_db_wrapper()
        .with_conn(|_| places_held(store, ids))
}

/// The places as [`places`] gives them, read while its caller holds the
/// connection's lock.
fn places_held(store: &Store, ids: Option<&BTreeSet<String>>) -> Result<Vec<PlaceFacts>, String> {
    let ids: Vec<Value> = match ids {
        Some(ids) => ids.iter().cloned().map(Value::from).collect(),
        None => rows(store, r#"select "id" from "places""#, &[])?
            .iter()
            .map(|row| needed(row, "id").map(Value::from))
            .collect::<Result<_, _>>()?,
    };
    let ids = [SqlValue::Text(Value::from(ids).to_string())];
    let of_places = one_of(r#""place""#);
    let mut stages = stages_of(store, &ids)?;
    let mut questions = by_place(
        store,
        &format!(r#"select * from "questions" where {of_places} order by "place", "question""#),
        &ids,
        question_of,
    )?;
    let mut moves = by_place(
        store,
        &format!(r#"select * from "moves" where {of_places} order by "id""#),
        &ids,
        move_of,
    )?;
    let mut waits = by_place(
        store,
        &format!(
            r#"select * from "room_waits" where {of_places} order by "place", "stage", "began_at""#
        ),
        &ids,
        wait_of,
    )?;
    rows(
        store,
        &format!(
            r#"select * from "places" where {} order by "id""#,
            one_of(r#""id""#)
        ),
        &ids,
    )?
    .iter()
    .map(|row| {
        let id = needed(row, "id")?;
        let launch = LaunchFacts {
            name: needed(row, "name")?,
            kind: needed(row, "kind")?,
            repository: field(row, "repository"),
            branch: needed(row, "branch")?,
            base: needed(row, "base")?,
            launched_at: needed(row, "launched_at")?,
            stream: field(row, "launch_stream"),
            priority: whole(row, "launch_priority"),
        };
        let lease = match (field(row, "lease_launch"), whole(row, "lease_number")) {
            (Some(launch), Some(number)) => Some(LeaseFacts { launch, number }),
            _ => None,
        };
        let ended = match field(row, "ended_outcome") {
            Some(outcome) => Some(EndedFacts {
                outcome,
                commit: field(row, "ended_commit"),
                ended_at: needed(row, "ended_at")?,
            }),
            None => None,
        };
        Ok(PlaceFacts {
            lease,
            launch,
            ended,
            stages: stages.remove(&id).unwrap_or_default(),
            questions: questions.remove(&id).unwrap_or_default(),
            moves: moves.remove(&id).unwrap_or_default(),
            stream: field(row, "stream"),
            priority: whole(row, "priority"),
            waits: waits.remove(&id).unwrap_or_default(),
            id,
        })
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use weir_resident::health;

    /// drive-store-profile's "The profile's selections held to the
    /// definition": a live control's ask and its answer, a delivery's four
    /// events, and a launch's offer, a take and a decline, and the check of
    /// each as read, with version 7's offer and version 9's delivery events
    /// passed over, answers nothing
    /// (a-reader-names-each-event-by-its-stores-generated-definition).
    #[test]
    fn the_profiles_selections_are_held_to_the_definition() {
        assert_eq!(ASKED, "v1.LiveControlAsked");
        assert_eq!(ANSWERED, "v1.LiveControlAnswered");
        assert_eq!(
            DELIVERY_EVENTS,
            ["v4.Delivery", "v4.Handover", "v4.Confirmation", "v4.Known"]
        );
        assert_eq!(
            OFFER_EVENTS,
            ["v1.LaunchOffered", "v1.LeaseTaken", "v5.LaunchDeclined"]
        );
        // flume takes no offer of versions 7 and 9 yet, whose parameters no launch
        // of flume's holds, and planning offers it none.
        let offers = [
            name_of::<flume_events::v7::LaunchOffered>(),
            name_of::<flume_events::v9::LaunchOffered>(),
        ];
        // flume makes and reads a delivery's events in version 4 alone, so
        // no store of its own holds one of version 9.
        let deliveries = [
            name_of::<flume_events::v9::Delivery>(),
            name_of::<flume_events::v9::Handover>(),
            name_of::<flume_events::v9::Confirmation>(),
            name_of::<flume_events::v9::Known>(),
        ];
        let selections: [(&[&str], &[&str]); 4] = [
            (&[ASKED], &[]),
            (&[ANSWERED], &[]),
            (&DELIVERY_EVENTS, &deliveries),
            (&OFFER_EVENTS, &offers),
        ];
        for (read, passed_over) in selections {
            assert_eq!(
                flume_events::unclassed(read, passed_over),
                Vec::<&str>::new(),
                "{read:?}"
            );
        }
    }

    /// drive-store-profile's "Each event registered": the events that the
    /// store's schema holds are those that flume-events names, so none of
    /// the pinned set is unknown to the store.
    #[test]
    fn the_store_registers_each_event_of_the_definition() {
        let schema = schema().build();
        let mut registered: Vec<&str> = schema
            .events()
            .iter()
            .map(|event| event.name.as_str())
            .collect();
        registered.sort_unstable();
        let mut named = flume_events::NAMES.to_vec();
        named.sort_unstable();
        assert_eq!(registered, named);
    }

    /// host-store-schema's "The definition of the store of the host": the
    /// computer's own store holds each event of `flume-host-store` and a
    /// delivery's four, and no other, and its check knows each by its own
    /// schema. No event's name is in both schemas.
    #[test]
    fn the_host_store_holds_its_own_schema_and_deliveries() {
        let schema = host_schema().build();
        let mut registered: Vec<&str> = schema
            .events()
            .iter()
            .map(|event| event.name.as_str())
            .collect();
        registered.sort_unstable();
        let mut named = flume_events::host::NAMES.to_vec();
        named.extend(DELIVERY_EVENTS);
        named.sort_unstable();
        assert_eq!(registered, named);
        let mut spoken = HOST_SPOKEN.names.to_vec();
        spoken.sort_unstable();
        assert_eq!(spoken, named);
        for name in named {
            let refused = (HOST_SPOKEN.check)(name, &serde_json::json!({}));
            assert!(
                matches!(refused, Err(flume_events::Refused::Failed { .. })),
                "{name}: {refused:?}"
            );
        }
        let event = |name: &str| name.split_once('.').expect("v<N>.<Name>").1.to_string();
        let drives: Vec<String> = flume_events::NAMES.iter().map(|name| event(name)).collect();
        for name in flume_events::host::NAMES {
            assert!(!drives.contains(&event(name)), "{name} is in both schemas");
        }
        let unknown = (HOST_SPOKEN.check)("v10.PlaceEnded", &serde_json::json!({}));
        assert!(
            matches!(unknown, Err(flume_events::Refused::Unknown { .. })),
            "{unknown:?}"
        );
    }

    /// Each part of weir-resident's health, built as weir's plain data, read
    /// as the profile reads it.
    #[test]
    fn the_sync_is_weirs_health_part_by_part() {
        assert_eq!(sync_of(SyncHealth::NoBackend), StoreSync::NoBackend);
        let at = time::OffsetDateTime::from_unix_timestamp(1_796_637_600)
            .expect("2026-12-07T10:00:00Z")
            .to_offset(time::UtcOffset::from_hms(-8, 0, 0).expect("an offset"));
        let sync = sync_of(SyncHealth::Cloud(health::CloudSync {
            connected: true,
            waiting: 2,
            caught_up: false,
            heads: health::Heads::default(),
            last_error: Some(health::SyncFailure {
                words: "the cloud refused the push".into(),
                at,
            }),
            token_refusal: Some("the store is not the host's".into()),
            push_refusal: None,
            last_answer: None,
            head_refusal: None,
            proof: None,
        }));
        let StoreSync::Cloud(cloud) = &sync else {
            panic!("the sync is not the cloud's: {sync:?}");
        };
        assert!(cloud.connected, "{sync:?}");
        assert_eq!(cloud.waiting, 2, "{sync:?}");
        let failure = cloud.last_error.as_ref().expect("a last error");
        assert_eq!(failure.words, "the cloud refused the push");
        assert_eq!(
            flume_seams::rfc3339_of(failure.at),
            "2026-12-07T10:00:00Z",
            "{sync:?}"
        );
        assert_eq!(
            cloud.token_refusal.as_deref(),
            Some("the store is not the host's")
        );
    }

    /// The place numbered `n`, launched on a branch of its own.
    fn numbered(n: usize) -> PlaceFacts {
        PlaceFacts::launched(
            &format!("{n:032x}"),
            None,
            LaunchFacts {
                name: format!("p{n}"),
                kind: "flume/fix@2".into(),
                repository: Some("madswan/atlas".into()),
                branch: format!("fix/p{n}"),
                base: "main".into(),
                launched_at: "2026-11-30T09:15:00Z".into(),
                stream: Some(flume_seams::DEFAULT_STREAM.into()),
                priority: Some(0),
            },
        )
    }

    /// drive-store-profile's "Five places among fifty that ended": the
    /// profile reads the places of some ids alone, in as many queries for
    /// five as for one, and a commit after the read is in the next.
    #[test]
    fn some_places_are_read_in_the_queries_of_one() {
        use flume_conformance::seams::drive::{launch_of, run, runs_of};
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let folders = weir_resident::store::Folders {
                data: kit.state().join("data"),
                state: kit.state().to_path_buf(),
            };
            let drive =
                crate::profiles::drive_store(&folders, flume_seams::LOCAL_DRIVE, None, kit.tasks())
                    .await
                    .expect("the store opens");
            kit.tasks()
                .core(move |_| {
                    let mut events = vec![];
                    for n in 0..50 {
                        let mut place = numbered(n);
                        place.ended = Some(EndedFacts {
                            outcome: "dropped".into(),
                            commit: None,
                            ended_at: "2026-11-30T09:55:00Z".into(),
                        });
                        events.push(launch_of(&place));
                        events.push(place.ended_event().expect("its end"));
                    }
                    let mut standing: Vec<PlaceFacts> = (50..55).map(numbered).collect();
                    standing[1] = run(
                        numbered(51),
                        "019ad3ff-0000-7000-8000-000000000051",
                        &["ended-short", "delivered"],
                    );
                    standing[3] = run(
                        numbered(53),
                        "019ad3ff-0000-7000-8000-000000000053",
                        &["delivered"],
                    );
                    for place in &standing {
                        events.push(launch_of(place));
                        events.extend(runs_of(place));
                    }
                    drive.commit(&events).expect("the commit");

                    let store = drive.store().expect("the store");
                    let queries = || store.sqlite_db_wrapper().debug_info().query_frame_count;
                    let read = |ids: &[PlaceFacts]| {
                        let before = queries();
                        let ids = ids.iter().map(|place| place.id.clone()).collect();
                        let read = drive.places_of(&ids).expect("the places");
                        (read, queries() - before)
                    };
                    let (one, of_one) = read(&standing[..1]);
                    let (five, of_five) = read(&standing);
                    assert_eq!(one, standing[..1]);
                    assert_eq!(five, standing);
                    assert_eq!(of_five, of_one);
                    assert_eq!(of_one, 6, "a query of each table");

                    let every = drive.places().expect("every place");
                    assert_eq!(every.len(), 55);
                    assert_eq!(every[50..], standing);

                    standing[0].ended = Some(EndedFacts {
                        outcome: "dropped".into(),
                        commit: None,
                        ended_at: "2026-11-30T10:00:00Z".into(),
                    });
                    drive
                        .commit(&[standing[0].ended_event().expect("its end")])
                        .expect("the end");
                    assert_eq!(read(&standing).0, standing, "after a commit");
                })
                .await;
        });
    }
}
