//! The drive store seam through LiveStore's Rust client
//! (the-shared-framework-is-livestore-and-effect). This is the one module
//! of flume that names LiveStore's store.
//!
//! flume's store is the store `flume` of a drive, in
//! `stores/flume_<drive>/` of flume's state folder. weir-resident opens it
//! as it opens any tool's store for a drive. The store syncs with the cloud
//! where the `host.toml` that opened it names the drive, and has no backend
//! otherwise. flume's materializers make the store's tables from the
//! events, which the waits of flume host follow. The table `place_events`
//! keeps each event of a place whole. The table `own_events` of the
//! computer's own store keeps each event of no place whole
//! (a-hosts-own-bookkeeping-stays-apart-from-every-drive). weir-resident
//! keeps the store's folder, its one leader's lock, its client id and its
//! end
//! (a-tool-opens-its-store-for-a-drive-through-weir-resident).
//!
//! The store's sync is weir-resident's health of the open store, read at
//! the ask with no call to the network, part by part
//! (a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend).
//!
//! The profile reads its events from the store's leader's log and keeps them
//! while the store is open ([`super::kept`]). Each event is read and checked
//! once, as it takes its place in the store's order for good: at the border,
//! the head that the cloud confirmed, where the store has a backend, and at
//! once where it has none, which nothing rebases. The events after the border
//! are read with the kept ones, and read anew once the log moved. A place is
//! read as the fold of its events there, by [`Places::of`]
//! (each-place-is-a-state-machine-built-from-its-events,
//! a-settle-reads-only-the-places-where-something-is-pending). An event's
//! number is its number in the log, never a table's row, which a rebase
//! numbers again.
//!
//! A delivery's events, version 4's, go into the log and into no table. The
//! profile gives those of the open store's own client, those after the border
//! among them, each with its number
//! (a-reader-keeps-its-own-position,
//! a-host-acts-only-on-the-deliveries-its-own-copy-of-a-store-committed).
//!
//! A place's launches and ends, and a launch's offers, takes and declines,
//! are given of every writer, up to the border alone, so none that waits for
//! the cloud to confirm it is among them. A host's decline, version 5's, goes
//! into the log and into no table
//! (a-reader-keeps-its-own-position,
//! one-host-at-a-time-holds-a-launchs-numbered-lease,
//! a-launch-is-offered-only-to-hosts-that-can-take-it).
//!
//! The seam's calls are synchronous. Each call runs on a thread of the
//! runtime's blocking pool, as the core runs. A commit waits on weir-resident's
//! commit through the runtime's handle
//! (a-residents-core-stays-synchronous-behind-a-tokio-edge).
//!
//! A commit holds the profile's own lock while it does three things. It
//! reads the places that its batch names, and the place of each run,
//! question and move whose id its events give. It holds the batch against those places by the
//! guard of a repeated commit, its answers of live controls against the
//! controls of the store's whole log, its statuses of requests to merge
//! against the requests of that log, and its takes and declines against
//! the offers of the store's copy, its own unconfirmed events among them.
//! It commits what the guards take. So two commits at once never take one
//! fact twice (every-act-of-flume-is-safe-to-repeat).
//!
//! A live control's asks are given up to the border, of every writer; their
//! answers from the whole log, the host's own unconfirmed answers among them
//! (flume-host-does-each-live-control-and-each-host-answers-it). So are the
//! requests to merge a base place's branch and their cancels, and their
//! statuses from the whole log.

use super::kept::{place_asked, rule_of, Entry, Heads, Kept, ReadCounts, Rule, DELIVERY_EVENTS};
use flume_core::machine::words::LiveSecrets;
use flume_events::name_of;
use flume_seams::{
    close_requests_of, member_messages_of, CloseRequestFacts, CloudSync, CommittedDeliveries,
    ControlFacts, Controls, DriveStore, Event, HostRecords, MemberMessageFacts, MergeRequestFacts,
    MergeRequests, MoveFacts, NumberedEvent, OfferFacts, OfferedFacts, PlaceFacts, Places,
    StoreSync, SyncFailure, UnreadFacts, LAUNCH_AND_END_EVENTS,
};
use livestore::live_queries::Decoder;
use livestore::{query_db, DbQueryDef, QueryInput};
use livestore_schema::{
    Column, MaterializeError, Schema, SchemaBuilder, SqlStatement, SqlValue, Table,
};
use serde_json::Value;
use std::collections::BTreeSet;
use std::sync::{Arc, LazyLock, Mutex};
use tokio::runtime::Handle;
use tokio_util::sync::CancellationToken;
use weir_resident::check::{Fault, Fields, OwnCheck};
use weir_resident::health::SyncHealth;
#[cfg(test)]
use weir_resident::queues::Tables;
use weir_resident::store::OpenStore;
use weir_resident::wait::Watch;

/// flume's store, open. The struct holds weir-resident's open store and
/// the handle of the runtime that the store runs on. A commit waits on that
/// handle. The struct also holds the lock that one commit at a time holds,
/// and the versions of flume's store that the store was opened speaking.
pub struct LiveStoreDrive {
    open: Arc<OpenStore>,
    runtime: Handle,
    committing: Mutex<()>,
    spoken: &'static [u32],
    /// The events of the log that every read shares, while the store is
    /// open.
    kept: Mutex<Kept>,
    /// The number up to which a test brought events into the store as its
    /// sync would, standing in for the cloud: from then on the whole log
    /// counts as confirmed, and a read waits until the log holds them
    /// ([`LiveStoreDrive::brought`]).
    #[cfg(test)]
    brought: Mutex<Option<i64>>,
}

impl LiveStoreDrive {
    /// The profile over `open`, a store of flume's schema that
    /// weir-resident opened on the runtime of `runtime`, speaking the
    /// versions `spoken`.
    pub fn new(open: OpenStore, runtime: Handle, spoken: &'static [u32]) -> LiveStoreDrive {
        LiveStoreDrive {
            open: Arc::new(open),
            runtime,
            committing: Mutex::new(()),
            spoken,
            kept: Mutex::default(),
            #[cfg(test)]
            brought: Mutex::default(),
        }
    }

    /// weir's store, which the queues of its places write to
    /// ([`super::queues`]).
    pub(crate) fn opened(&self) -> Arc<OpenStore> {
        self.open.clone()
    }

    /// A wait on the store's offers, takes and declines, and on the ends of
    /// its places, since a landing closes its launch. It wakes where a
    /// commit changes the offers, the takes or the ends that the store's
    /// tables hold, whether flume made the commit or the store's sync brought it;
    /// where the cloud confirms an offer, a take, a decline or an end, so a take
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
        let names = OFFER_EVENTS.iter().chain(&ENDS).copied();
        let log = match self.open.backend() {
            weir_resident::sync::Backend::Cloud { .. } => self.in_log(names, true),
            _ => None,
        };
        self.following(rows, log).map(OffersWait)
    }

    /// A wait on the moves with no answer. A commit that changes those moves
    /// wakes the wait, whether flume made the commit or the store's sync
    /// brought it, and so does the log once it holds a move that the tables
    /// showed before. Where no commit wakes the wait, the minute does. Where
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
        self.following(moves, self.in_log([MADE], false))
            .map(MovesWait)
    }

    /// A wait on what `rows` reads of the store's tables and on `log`, the
    /// events of the store's log that a run over those rows reads, or on the
    /// tables alone where that is none. Where the store is shut, the call
    /// gives words that say so.
    fn following(
        &self,
        rows: DbQueryDef<Vec<String>>,
        log: Option<InLog>,
    ) -> Result<Following, String> {
        self.open
            .watch(rows)
            .map(|watch| Following { watch, log })
            .map_err(|ended| format!("flume's store {}: {ended}", self.open.id()))
    }

    /// The events named `names` of the store's log, followed from its head
    /// now, or none where the store is shut. Where `settled`, they are those
    /// up to the border, as [`Kept::drives`] gives them, and otherwise those
    /// of the whole log.
    fn in_log(
        &self,
        names: impl IntoIterator<Item = &'static str>,
        settled: bool,
    ) -> Option<InLog> {
        let backend = self.open.backend();
        let to_border = settled && !matches!(backend, weir_resident::sync::Backend::None);
        let mut log = InLog {
            heads: self.open.log()?.sync_state(),
            to_border,
            seen: livestore_core::SeqNum::ROOT,
            store: Arc::downgrade(&self.open),
            names: names.into_iter().map(str::to_string).collect(),
        };
        log.mark();
        Some(log)
    }

    /// A wait on no row, which only the minute and the store's shut wake.
    /// The store of the host and that of a drive each give it. Where the
    /// store is shut, the call gives words that say so
    /// (a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute).
    pub fn follow_shut(&self) -> Result<ShutWait, String> {
        let decode: Decoder<Vec<String>> = Arc::new(|_| Ok(vec![]));
        let nothing = QueryInput::new(NO_ROW, vec![], decode);
        self.open
            .watch(query_db(nothing))
            .map(|watch| ShutWait { watch })
            .map_err(|ended| format!("flume's store {}: {ended}", self.open.id()))
    }

    /// A wait on the live controls that the host `host`, by its id for the
    /// store's drive or none, has not answered: a stream's control that the
    /// store holds no answer of under the host's id, and a place's control
    /// that the store holds no answer of at all. A commit that changes those
    /// controls wakes the wait, whether flume made the commit or the
    /// store's sync brought it, and so does the store's settled order once
    /// it holds a control that the tables showed before: the log's write of
    /// it, or the cloud's word. Where no commit wakes the wait, the minute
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
        self.following(controls, self.in_log([ASKED], true))
            .map(ControlsWait)
    }

    /// A wait on what waits for flume host's lead to do it: the requests to
    /// merge that are open by the store's tables, the requests to close an
    /// elaboration, and the members' messages with no answer. A commit that changes those requests wakes the
    /// wait, whether flume made the commit or the store's sync brought it,
    /// and so does the store's settled order once it holds a request or a
    /// cancel that the tables showed before.
    /// Where no commit wakes the wait, the minute does. Where the store is
    /// shut, the call gives words that say so
    /// (a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute).
    pub fn follow_merge_requests(&self) -> Result<MergeRequestsWait, String> {
        let decode: Decoder<Vec<String>> = Arc::new(|rows| {
            Ok(rows
                .iter()
                .filter_map(|row| row.get("row").and_then(Value::as_str).map(str::to_string))
                .collect())
        });
        let open = query_db(QueryInput::new(OPEN_MERGE_REQUESTS, vec![], decode));
        let asks = MERGE_ASKS.into_iter().chain(ELABORATION_ASKS);
        self.following(open, self.in_log(asks, true))
            .map(MergeRequestsWait)
    }

    /// The store's backend, as weir-resident gave it when it opened the
    /// store. The backend stays fixed while the store is open
    /// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    pub fn backend(&self) -> &weir_resident::sync::Backend {
        self.open.backend()
    }

    /// Why the store closed though flume did not shut it: LiveStore's own
    /// cause. None while it is open, and where flume shut it.
    pub fn closed(&self) -> Option<String> {
        self.open.closed().map(|closed| {
            format!(
                "flume's store {} closed by itself: {}",
                closed.store, closed.cause
            )
        })
    }

    /// Shuts the store and its sync, and returns once the store's locks are
    /// free. So the store can open again at once with another backend.
    /// Where a lock is still held, the call gives words that name the folder
    /// of that lock. After the shut, the profile refuses each read and
    /// commit as shut.
    pub async fn shut(&self) -> Result<(), String> {
        self.open.shut().await.map_err(|error| error.to_string())
    }

    /// Writes `events`, each held to its version's file, into the store as
    /// the store's sync brings another's events from the cloud.
    /// They pass by weir-resident's commit, which holds the host's own
    /// events to their maker. The cloud's object took them from their maker
    /// already (an-event-that-names-its-maker-is-pushed-by-its-maker). A
    /// test stands in by it for the store's object, so a member's move
    /// reaches the host's store as it does from the page.
    ///
    /// The test stands in for the cloud too: from then on the store's whole
    /// log is read as the cloud confirmed it.
    #[cfg(test)]
    pub(crate) fn brought(&self, events: &[Event]) -> Result<(), String> {
        let inputs = events
            .iter()
            .map(|event| {
                event.fits_by(self.open.checkers())?;
                let input = event.input_by(self.open.checkers());
                input.map_err(|refused| refused.to_string())
            })
            .collect::<Result<Vec<_>, String>>()?;
        self.brought_as(inputs)
    }

    /// [`LiveStoreDrive::brought`] of `inputs`, which nothing checks.
    #[cfg(test)]
    fn brought_as(&self, inputs: Vec<livestore_schema::EventInput>) -> Result<(), String> {
        let log = self.open.log().ok_or("the store is shut")?;
        let mut brought = self.brought.lock().expect("what a test brought");
        let head = log.sync_state().borrow().local_head.global;
        *brought = Some(head + i64::try_from(inputs.len()).expect("few events"));
        weir_resident::kit::brought(&self.open, inputs)
    }

    /// The head of the store's log and its border, read together.
    fn heads(&self, log: &weir_resident::log::Log) -> Heads {
        let states = log.sync_state();
        let state = states.borrow();
        let border = match self.open.backend() {
            weir_resident::sync::Backend::None => None,
            weir_resident::sync::Backend::Cloud { .. }
            | weir_resident::sync::Backend::Given { .. } => Some(state.upstream_head),
        };
        Heads {
            head: state.local_head,
            border,
        }
    }

    /// The heads as a test that stands in for the cloud has them: once the
    /// log holds what the test brought, which its leader writes a moment
    /// after the store's tables show it.
    #[cfg(test)]
    fn heads_brought(&self, log: &weir_resident::log::Log, upto: i64) -> Heads {
        let mut states = log.sync_state();
        if states.borrow().local_head.global < upto {
            let _ = self
                .runtime
                .block_on(states.wait_for(|state| state.local_head.global >= upto));
        }
        Heads {
            border: None,
            ..self.heads(log)
        }
    }

    /// What `read` makes of the store's events as the log holds them now.
    /// Where the store is shut, or its log cannot be read, the call gives
    /// why.
    fn read<T>(&self, read: impl FnOnce(&mut Kept) -> Result<T, String>) -> Result<T, String> {
        let id = self.open.id();
        let log = self
            .open
            .log()
            .ok_or_else(|| format!("flume's store {id} is shut"))?;
        let mut kept = self
            .kept
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let heads = || {
            #[cfg(test)]
            if let Some(upto) = *self.brought.lock().expect("what a test brought") {
                return self.heads_brought(&log, upto);
            }
            self.heads(&log)
        };
        // The log is read whole past the number: LiveStore's query left to
        // its own batch gives the first 100 events alone.
        let rows = |after| {
            let query = livestore_sqlite::EventQuery {
                since: Some(livestore_core::SeqNum::new(after, 0, 0)),
                until: None,
                filter: None,
                client_ids: None,
                session_ids: None,
                batch_size: Some(usize::MAX),
                include_client_only: false,
            };
            log.events(&query)
                .map_err(|error| format!("flume's store {id}'s log could not be read: {error}"))
        };
        kept.refresh(id, self.open.checkers(), heads, rows)?;
        read(&mut kept)
    }

    /// What the profile read of its log since the store opened, and what it
    /// gave out.
    pub fn counts(&self) -> ReadCounts {
        self.kept
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .counts()
    }

    /// The profile over the same open store, with nothing kept: a read of it
    /// is a read from nothing.
    #[cfg(test)]
    fn keeping_nothing(&self) -> LiveStoreDrive {
        LiveStoreDrive {
            open: self.open.clone(),
            runtime: self.runtime.clone(),
            committing: Mutex::new(()),
            spoken: self.spoken,
            kept: Mutex::default(),
            brought: Mutex::default(),
        }
    }

    /// The store's tables, or words that say the store is shut.
    #[cfg(test)]
    fn tables(&self) -> Result<Tables, String> {
        self.open
            .tables()
            .ok_or_else(|| format!("flume's store {} is shut", self.open.id()))
    }
}

/// A wait on rows of the store's tables, and on the events of its log that a
/// run over those rows reads. The two part for a moment: the tables show a
/// commit of this computer before the store's leader writes it to the log,
/// and before the cloud confirms it. A run that the tables woke in that moment
/// reads a log without the event, so the log wakes the wait again once it
/// holds it.
struct Following {
    watch: Watch<DbQueryDef<Vec<String>>>,
    log: Option<InLog>,
}

impl Following {
    /// Marks the log and the rows as they stand now as seen, and gives the
    /// rows.
    fn seen(&mut self) -> Vec<String> {
        if let Some(log) = &mut self.log {
            log.mark();
        }
        self.watch.seen()
    }

    /// Returns at the first change of the rows or of the log's events since
    /// they were last seen, or at the minute, and otherwise says why the
    /// wait ended.
    async fn changed(&mut self, stop: &CancellationToken) -> Result<(), String> {
        let log = &mut self.log;
        let came = async {
            match log {
                Some(log) => log.came().await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            woke = self.watch.changed(stop) => woke.map_err(|ended| ended.to_string()),
            () = came => Ok(()),
        }
    }

    async fn until<A>(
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

/// The events of some names in the store's log, followed from the position
/// up to which a run may have read them. It holds no part of the store open.
struct InLog {
    heads: tokio::sync::watch::Receiver<livestore_core::SyncState>,
    /// Whether a run reads the events up to the border alone.
    to_border: bool,
    seen: livestore_core::SeqNum,
    store: std::sync::Weak<OpenStore>,
    names: Vec<String>,
}

impl InLog {
    /// Marks the log as seen up to where a run reads it now.
    fn mark(&mut self) {
        let state = self.heads.borrow_and_update();
        self.seen = if self.to_border {
            state.upstream_head
        } else {
            state.local_head
        };
    }

    /// Returns once a run would read an event of the names past the position
    /// last seen. Where the store's leader ended, it never returns, and the
    /// wait on the tables says why.
    async fn came(&mut self) {
        while self.heads.changed().await.is_ok() {
            let since = self.seen;
            self.mark();
            if self.seen.is_greater_than(&since) && self.holds(since) {
                return;
            }
        }
        std::future::pending().await
    }

    /// Whether the log holds an event of the names after `since`, up to the
    /// position last seen. A log that cannot be read counts as one that does,
    /// so that the run reads it again and says why.
    fn holds(&self, since: livestore_core::SeqNum) -> bool {
        let Some(log) = self.store.upgrade().and_then(|store| store.log()) else {
            return false;
        };
        let query = livestore_sqlite::EventQuery {
            since: Some(since),
            until: Some(self.seen),
            filter: Some(self.names.clone()),
            client_ids: None,
            session_ids: None,
            batch_size: Some(1),
            include_client_only: false,
        };
        log.events(&query).map_or(true, |events| !events.is_empty())
    }
}

/// weir-resident's wait on the offers and the takes that flume's store's
/// tables hold, with what the cloud confirms of the store's offers, takes
/// and declines where the store has a backend
/// ([`LiveStoreDrive::follow_offers`]).
pub struct OffersWait(Following);

impl OffersWait {
    /// Marks the offers and takes as they stand now, and what the cloud
    /// confirmed so far, as seen, and gives the rows of the offers and
    /// takes. So a commit or a confirmation during the read that follows
    /// still wakes the next [`OffersWait::changed`].
    pub fn seen(&mut self) -> Vec<String> {
        self.0.seen()
    }

    /// Returns at the first commit that changed the offers or the takes
    /// since they were last seen, at the first confirmation of an offer, a
    /// take or a decline since then, or at the minute. At `stop`, or where
    /// the store shut, the call gives words that say why the wait ended.
    pub async fn changed(&mut self, stop: &CancellationToken) -> Result<(), String> {
        self.0.changed(stop).await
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
        self.0.until(stop, fact).await
    }
}

/// weir-resident's wait on the moves with no answer in flume's store. The
/// wait follows the ids of those moves, as the query that `unanswered`
/// reads gives them.
pub struct MovesWait(Following);

impl MovesWait {
    /// Marks the moves with no answer, as they stand now, as seen, and gives
    /// their ids. So a commit during the read that follows still wakes the
    /// next [`MovesWait::changed`].
    pub fn seen(&mut self) -> Vec<String> {
        self.0.seen()
    }

    /// Returns at the first commit that changed the moves with no answer
    /// since they were last seen, or at the minute. At `stop`, or where the
    /// store shut, the call gives words that say why the wait ended.
    pub async fn changed(&mut self, stop: &CancellationToken) -> Result<(), String> {
        self.0.changed(stop).await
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
        self.0.until(stop, fact).await
    }
}

/// weir-resident's wait on no row of a store ([`LiveStoreDrive::follow_shut`]).
pub struct ShutWait {
    watch: Watch<DbQueryDef<Vec<String>>>,
}

impl ShutWait {
    /// Returns at the minute. At `stop`, or where the store shut, the call
    /// gives words that say why the wait ended.
    pub async fn changed(&mut self, stop: &CancellationToken) -> Result<(), String> {
        self.watch
            .changed(stop)
            .await
            .map_err(|ended| ended.to_string())
    }
}

/// weir-resident's wait on the live controls that a host has not answered
/// in flume's store. The wait follows the ids of those controls, as
/// [`UNANSWERED_CONTROLS`] gives them.
pub struct ControlsWait(Following);

impl ControlsWait {
    /// Marks the controls the host has not answered, as they stand now, as
    /// seen, and gives their ids. So a commit during the read that follows
    /// still wakes the next [`ControlsWait::changed`].
    pub fn seen(&mut self) -> Vec<String> {
        self.0.seen()
    }

    /// Returns at the first commit that changed the controls the host has
    /// not answered since they were last seen, or at the minute. At `stop`,
    /// or where the store shut, the call gives words that say why the wait
    /// ended.
    pub async fn changed(&mut self, stop: &CancellationToken) -> Result<(), String> {
        self.0.changed(stop).await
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
        self.0.until(stop, fact).await
    }
}

/// weir-resident's wait on the open requests to merge of flume's store. The
/// wait follows each one's launch and number, `<launch> <number>`, as
/// [`OPEN_MERGE_REQUESTS`] gives them.
pub struct MergeRequestsWait(Following);

impl MergeRequestsWait {
    /// Marks the open requests, as they stand now, as seen, and gives them.
    /// So a commit during the read that follows still wakes the next
    /// [`MergeRequestsWait::changed`].
    pub fn seen(&mut self) -> Vec<String> {
        self.0.seen()
    }

    /// Returns at the first commit that changed the open requests since they
    /// were last seen, or at the minute. At `stop`, or where the store shut,
    /// the call gives words that say why the wait ended.
    pub async fn changed(&mut self, stop: &CancellationToken) -> Result<(), String> {
        self.0.changed(stop).await
    }

    /// Runs `fact` on the open requests, at the start and at each wake.
    /// Returns the first answer that `fact` gives. At `stop`, or where the
    /// store shut, the call gives words that say why the wait ended.
    pub async fn until<A>(
        &mut self,
        stop: &CancellationToken,
        fact: impl FnMut(&Vec<String>) -> Option<A>,
    ) -> Result<A, String> {
        self.0.until(stop, fact).await
    }
}

impl HostRecords for LiveStoreDrive {
    fn registered(&self) -> Result<Vec<String>, String> {
        self.read(|kept| Ok(kept.registered()))
    }

    fn registered_at(&self, path: &str) -> Result<Option<String>, String> {
        self.read(|kept| Ok(kept.registered_at(path)))
    }

    fn records_of(&self, place: &str) -> Result<Vec<flume_events::host::Event>, String> {
        self.read(|kept| {
            let of = kept.of_place(place).map(Entry::host);
            let of = of.filter_map(Result::transpose);
            let events = of.map(|event| event.cloned()).collect::<Result<_, _>>()?;
            Ok(kept.give(events))
        })
    }

    fn record_count(&self, place: &str) -> Result<u64, String> {
        self.read(|kept| Ok(kept.count(place).0 as u64))
    }

    fn own_records(&self, after: u64) -> Result<Vec<(u64, flume_events::host::Event)>, String> {
        self.read(|kept| {
            let mut events = vec![];
            for entry in kept.own(after) {
                events.extend(entry.host()?.map(|event| (entry.number, event.clone())));
            }
            Ok(kept.give(events))
        })
    }

    fn record(&self, events: &[flume_events::host::Event]) -> Result<(), String> {
        if events.is_empty() {
            return Ok(());
        }
        let inputs = events
            .iter()
            .map(|event| {
                let input = event.input_by(self.open.checkers());
                input.map_err(|refused| refused.to_string())
            })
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
        self.read(|kept| kept.places(None))
    }

    fn places_of(&self, ids: &BTreeSet<String>) -> Result<Vec<PlaceFacts>, String> {
        self.read(|kept| kept.places(Some(ids)))
    }

    fn place(&self, id: &str) -> Result<Option<PlaceFacts>, String> {
        Ok(self.places_of(&BTreeSet::from([id.to_string()]))?.pop())
    }

    /// The place's events of version 10, with flume's answers of its moves
    /// and of its live controls.
    fn events_of(&self, place: &str) -> Result<Vec<Event>, String> {
        self.read(|kept| {
            let events = kept.deciding(place)?.into_iter().cloned().collect();
            Ok(kept.give(events))
        })
    }

    fn event_count(&self, place: &str) -> Result<u64, String> {
        self.read(|kept| Ok(kept.count(place).1 as u64))
    }

    fn unanswered(&self) -> Result<Vec<MoveFacts>, String> {
        self.read(Kept::unanswered)
    }

    /// Each live control, folded from the store's log of every writer: the
    /// asks in the store's settled order, those the cloud confirmed, up to
    /// the upstream head, where the store has a backend, and the whole log
    /// where it has none; and the answers from the whole log, the host's own
    /// that wait for the cloud to confirm them among them, so the host does
    /// no control again before the cloud confirms its answer. Where the
    /// store is shut, or its log cannot be read, the call gives why.
    fn controls(&self) -> Result<Vec<ControlFacts>, String> {
        self.read(|kept| {
            let asks = kept.drives(&[ASKED], true)?;
            let answers = kept.drives(&[ANSWERED], false)?;
            Ok(Controls::of(asks, answers).controls())
        })
    }

    /// Each request to merge, folded from the store's log of every writer in
    /// its order: the requests and their cancels that the cloud confirmed, up
    /// to the upstream head, where the store has a backend, and the whole log
    /// where it has none, so a host never does one that the cloud may still
    /// refuse; and the statuses of the whole log, the host's own that wait
    /// for the cloud to confirm them among them. Where the store is shut, or
    /// its log cannot be read, the call gives why.
    fn merge_requests(&self) -> Result<Vec<MergeRequestFacts>, String> {
        self.read(|kept| {
            let settled = kept.named(&MERGE_ASKS, 0, true);
            let mut events: Vec<&Entry> = settled
                .chain(kept.named(&[MERGE_STATUS], 0, false))
                .collect();
            events.sort_by_key(|entry| entry.number);
            let events = events.into_iter().map(Entry::drive);
            let events: Vec<&Event> = events
                .filter_map(Result::transpose)
                .collect::<Result<_, _>>()?;
            Ok(MergeRequests::of(events).requests())
        })
    }

    /// The requests to close that the cloud confirmed, up to the upstream
    /// head, where the store has a backend, and those of the whole log where
    /// it has none. Where the store is shut, or its log cannot be read, the
    /// call gives why.
    fn close_requests(&self) -> Result<Vec<CloseRequestFacts>, String> {
        self.read(|kept| {
            Ok(close_requests_of(
                kept.drives(&[ELABORATION_ASKS[0]], true)?,
            ))
        })
    }

    /// The members' messages that the cloud confirmed, as
    /// [`DriveStore::close_requests`] reads the requests, and the answers of
    /// the whole log, the host's own that wait for the cloud to confirm them
    /// among them, so the host answers none twice.
    fn member_messages(&self) -> Result<Vec<MemberMessageFacts>, String> {
        self.read(|kept| {
            let sent = kept.drives(&[ELABORATION_ASKS[1]], true)?;
            let answers = kept.drives(&[MESSAGE_ANSWERED], false)?;
            Ok(member_messages_of(sent.into_iter().chain(answers)))
        })
    }

    /// Holds each event to its version's file through `Event::fits`. Then,
    /// under the profile's lock, holds the batch by the guard of a repeated
    /// commit against these places:
    ///
    /// - each place that the batch names
    /// - the place of each run that the batch's ends of runs name
    /// - the place that holds each id that the batch's runs, questions and
    ///   moves are made under
    ///
    /// Then commits the checked input of each event that the guard takes
    /// through weir-resident, whose commit holds each to the store as the
    /// cloud speaks it. The profile refuses the whole commit, before it asks
    /// the store, where an event fails its schema, in words that hold no
    /// value of the event's.
    /// Each answer of a live control is held, under the same lock, against
    /// the controls of the store's whole log by [`Controls::admit`], which
    /// drops a host's answer again and refuses an answer of no control. Each
    /// status of a request to merge is held so against the requests of that
    /// log by [`MergeRequests::admit`].
    /// It also refuses the whole commit where the guard refuses a launch,
    /// an end, a run, an end of a run, a question, a move's answer, a
    /// control's answer or a request's status
    /// (each-stores-schema-is-closed-json-schema-one-folder-per-version,
    /// every-act-of-flume-is-safe-to-repeat). The call answers how many
    /// events the store took, once the store's leader holds them in the
    /// store's folder.
    fn commit(&self, events: &[Event]) -> Result<u64, String> {
        for event in events {
            event.fits_by(self.open.checkers())?;
        }
        let _one = self
            .committing
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let mut named: BTreeSet<String> = events
            .iter()
            .filter_map(Event::place)
            .map(str::to_string)
            .collect();
        // Find the place in the whole store that each id of the batch names.
        // So the guard sees a run, a question or a move of another place.
        let ids = events.iter().filter_map(|event| {
            Some(match event {
                Event::StageStarted(started) => &*started.run_id,
                Event::V8StageStarted(started) => &*started.run_id,
                Event::StageEnded(ended) => &*ended.run_id,
                Event::V2StageEnded(ended) => &*ended.run_id,
                Event::QuestionAsked(asked) => &*asked.id,
                Event::MoveMade(made) => &*made.id,
                _ => return None,
            })
        });
        let held = self.read(|kept| {
            for id in ids {
                named.extend(kept.makers(id).cloned());
            }
            kept.places(Some(&named))
        })?;
        let mut taken = Places::admit(events, &held)?;
        // An answer of a live control is held against the controls of the
        // store's whole log, the host's own unconfirmed events among them,
        // so a host answers each control once.
        if taken
            .iter()
            .any(|event| matches!(event, Event::LiveControlAnswered(_)))
        {
            taken = self.read(|kept| {
                let asks = kept.drives(&[ASKED], false)?;
                let answers = kept.drives(&[ANSWERED], false)?;
                Controls::admit(&taken, &Controls::of(asks, answers).controls())
            })?;
        }
        // A status of a request to merge is held against the requests of the
        // whole log, so two commits at once never take one status twice.
        if taken
            .iter()
            .any(|event| matches!(event, Event::MergeStatusChanged(_)))
        {
            taken = self.read(|kept| {
                let log = kept.drives(&[MERGE_ASKS[0], MERGE_ASKS[1], MERGE_STATUS], false)?;
                MergeRequests::admit(&taken, &MergeRequests::of(log).requests())
            })?;
        }
        // A take or a decline is held against the offers of the store's
        // copy, its own unconfirmed events among them, so the host takes no
        // lease twice and declines it once for each thing in its way.
        if taken
            .iter()
            .any(|event| matches!(event, Event::LeaseTaken(_) | Event::V10LaunchDeclined(_)))
        {
            taken = self.read(|kept| Ok(kept.offers(false).admit(&taken)))?;
        }
        if taken.is_empty() {
            return Ok(0);
        }
        let inputs = taken
            .iter()
            .map(|event| {
                let input = event.input_by(self.open.checkers());
                input.map_err(|refused| refused.to_string())
            })
            .collect::<Result<Vec<_>, String>>()?;
        self.runtime
            .block_on(self.open.commit(inputs))
            .map_err(|error| error.to_string())?;
        Ok(taken.len() as u64)
    }

    /// The events of version 4 that the open store's own client committed
    /// after `after`, in the log's order, each with its number there. The
    /// order is settled up to the border where the store has a backend, and
    /// whole where it has none. Each is read through weir-delivery's JSON.
    /// Where the store is shut, or its log cannot be read, the call gives
    /// why (a-reader-keeps-its-own-position).
    fn deliveries(&self, after: u64) -> Result<CommittedDeliveries, String> {
        let id = self.open.id();
        self.read(|kept| {
            let mut events = vec![];
            for entry in kept.named(&DELIVERY_EVENTS, after, false) {
                if entry.client != self.open.client_id() {
                    continue;
                }
                let Some(event) = entry.delivery()? else {
                    continue;
                };
                let number = weir_delivery::Number::new(entry.number)
                    .map_err(|_| format!("flume's store {id} gives an event no number"))?;
                events.push(weir_delivery::Numbered {
                    number,
                    writer: entry.client.clone(),
                    event: event.clone(),
                });
            }
            let last = events.last().map_or(after, |last| last.number.get());
            let settled = kept.border().map_or(last, |border| {
                u64::try_from(border.global).unwrap_or_default()
            });
            let events = kept.give(events);
            Ok(CommittedDeliveries { events, settled })
        })
    }

    /// Each launch and end of every writer after `after` in the store's
    /// settled order, each with its number there: up to the border, so none
    /// of the host's own that waits for the cloud to confirm it is among
    /// them, and a reader's position never passes an event that a rebase puts
    /// before it (a-reader-keeps-its-own-position). Where the store is shut,
    /// or its log cannot be read, the call gives why.
    fn launches(&self, after: u64) -> Result<Vec<NumberedEvent>, String> {
        self.read(|kept| {
            let mut events = vec![];
            for entry in kept.named(&LAUNCH_AND_END_EVENTS, after, true) {
                events.extend(entry.drive()?.map(|event| NumberedEvent {
                    number: entry.number,
                    event: event.clone(),
                }));
            }
            Ok(kept.give(events))
        })
    }

    /// Each launch's offers, takes and declines, folded of every writer in
    /// the store's settled order: up to the border, so none of the host's own
    /// that waits for the cloud to confirm it is among them
    /// (one-host-at-a-time-holds-a-launchs-numbered-lease). Where the
    /// store is shut, or its log cannot be read, the call gives why. One of
    /// them that does not read is passed over, and
    /// [`DriveStore::unread_offers`] gives it.
    fn offers(&self) -> Result<Vec<OfferFacts>, String> {
        self.read(|kept| Ok(kept.offers(true).offers()))
    }

    fn unread_offers(&self) -> Result<Vec<UnreadFacts>, String> {
        self.read(|kept| Ok(kept.unread_offers()))
    }

    /// The fold of the launch's own events alone, found by its id.
    fn offer_of(&self, launch: &str) -> Result<Option<OfferFacts>, String> {
        self.read(|kept| Ok(kept.offering(launch).offers().pop()))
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

/// No row of a table that the store of the host and that of a drive hold.
const NO_ROW: &str = r#"select "n" from "place_events" where 0"#;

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

/// The query of the open requests to merge, each as `<launch> <number>`, and
/// of what is asked of an elaboration, each as `close <launch>` or `message
/// <id>`, in order. The wait on the requests follows it.
pub const OPEN_MERGE_REQUESTS: &str = r#"select "launch" || ' ' || "request_number" as "row"
       from "merge_requests" where "open" = 1
     union all
     select "ask" as "row" from "elaboration_asks" where "open" = 1
      order by "row""#;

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
/// that names both a stream and a place, gives its place its stream at its
/// first answer, where done, as the fold of the place's events reads it.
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

/// Each request to merge, by its launch and number: whether its caller took
/// it back, whether it waits for a host to do it, and its newest status, null
/// where it has none, as [`MergeRequests::apply`] folds them. The wait on the
/// open requests alone reads it, the facts being read from the store's log.
fn merge_requests_table() -> Table {
    Table::new("merge_requests")
        .column(Column::text("launch"))
        .column(Column::integer("request_number"))
        .column(Column::boolean("canceled"))
        .column(Column::boolean("open"))
        .column(Column::text("status").nullable())
        .unique_index("merge_requests_of_a_launch", &["launch", "request_number"])
}

/// Each request to close an elaboration, as `close <launch>`, and each
/// member's message to one, as `message <id>`, which is open until flume
/// answered it. The wait on the open requests alone reads it, the facts being
/// read from the store's log.
fn elaboration_asks_table() -> Table {
    Table::new("elaboration_asks")
        .column(Column::text("ask").primary_key())
        .column(Column::boolean("open"))
}

/// The row of `elaboration_asks` that `ask` makes once.
fn elaboration_ask(ask: String) -> Made {
    Ok(vec![statement(
        r#"insert into "elaboration_asks" ("ask", "open") values (?, 1)
           on conflict ("ask") do nothing"#,
        vec![text(&ask)],
    )])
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
/// state is built from. A row also holds the id of the run, the question or
/// the move that its event makes, or the path that it registers its place
/// at, null for any other event, so an event or an ask that gives that alone
/// finds its place
/// (each-place-is-a-state-machine-built-from-its-events).
fn place_events_table() -> Table {
    Table::new("place_events")
        .column(Column::integer("n").primary_key())
        .column(Column::text("place"))
        .column(Column::text("name"))
        .column(Column::text("args"))
        .column(Column::text("makes").nullable())
        .index("events_of_a_place", &["place", "n"])
        .index("events_by_what_they_make", &["makes"])
}

/// Every event of the computer's own store that is of no place, whole and in
/// the store's order: what an account, the watch, the notes and the live
/// controls of a drive, a kept branch and a drive's repositories are built
/// from (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
fn own_events_table() -> Table {
    Table::new("own_events")
        .column(Column::integer("n").primary_key())
        .column(Column::text("name"))
        .column(Column::text("args"))
}

/// The JSON text of `event`'s arguments, as its table keeps it.
fn args_of<E: serde::Serialize>(event: &E) -> Result<String, MaterializeError> {
    serde_json::to_string(event).map_err(|error| MaterializeError::Other(error.to_string()))
}

/// The row that keeps `event` whole, where [`rule_of`] says that it belongs:
/// among those of its place, with the id of the run, the question or the
/// move that it makes or the path that it registers, among those of no place,
/// or in no table. An end of a run that no event starts, and an answer of a
/// control that names no place, make no row.
fn kept<E: livestore_schema::Event + serde::Serialize>(event: &E) -> Made {
    let args =
        serde_json::to_value(event).map_err(|error| MaterializeError::Other(error.to_string()))?;
    let whole = args_of(event)?;
    let field = |name: &str| args[name].as_str().unwrap_or_default();
    let of_place = |place: &str, made: Option<&str>| {
        statement(
            r#"insert into "place_events" ("place", "name", "args", "makes")
               values (?, ?, ?, ?)"#,
            vec![text(place), text(E::NAME), text(&whole), maybe(made)],
        )
    };
    Ok(match rule_of(E::NAME) {
        Rule::Place { place, makes } => vec![of_place(field(place), makes.map(field))],
        Rule::Run => vec![statement(
            r#"insert into "place_events" ("place", "name", "args")
               select distinct "place", ?, ? from "place_events" where "makes" = ?"#,
            vec![text(E::NAME), text(&whole), text(field("run_id"))],
        )],
        Rule::Asked => place_asked(&args)
            .map(|place| of_place(place, None))
            .into_iter()
            .collect(),
        Rule::Answered => vec![statement(
            r#"insert into "place_events" ("place", "name", "args")
               select "place", ?, ? from "controls"
                where "id" = ? and "place" is not null"#,
            vec![text(E::NAME), text(&whole), text(field("id"))],
        )],
        Rule::Own => vec![statement(
            r#"insert into "own_events" ("name", "args") values (?, ?)"#,
            vec![text(E::NAME), text(&whole)],
        )],
        Rule::Log => vec![],
    })
}

/// flume's store as each store opens: every version of the pinned schema,
/// the generated builder of the checker of an event's version, and the field of
/// each event that names its maker, all as flume-events gives them.
/// weir-resident's commit holds each event to it before LiveStore takes
/// any, so an event that the cloud would refuse is refused on the host
/// (flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds,
/// a-refused-push-waits-on-its-copy-and-is-shown).
pub const SPOKEN: weir_resident::check::Spoken = weir_resident::check::Spoken {
    names: flume_events::NAMES,
    checker: flume_events::checker,
    makers: flume_events::MAKERS,
};

/// What one store of flume's holds: its schema, its events with their check,
/// what the fields of its events hold, and the versions of a drive's events
/// among them.
#[derive(Clone, Copy)]
pub struct Holds {
    pub schema: fn() -> SchemaBuilder,
    pub spoken: weir_resident::check::Spoken,
    /// The fields that may hold a path of the computer, those that hold an
    /// identifier and those that somebody wrote for others, with no folder and
    /// no check of flume's own.
    pub fields: fn() -> Fields,
    pub versions: &'static [u32],
}

/// The store of a drive.
pub const DRIVE: Holds = Holds {
    schema,
    spoken: SPOKEN,
    fields: drive_fields,
    versions: flume_events::VERSIONS,
};

/// The computer's own store, whose one version of a drive's events is that of
/// a delivery's.
pub const HOST: Holds = Holds {
    schema: host_schema,
    spoken: HOST_SPOKEN,
    fields: host_fields,
    versions: &[flume_events::DELIVERIES],
};

/// The computer's own store as it opens: the events of `flume-host-store`,
/// and a delivery's four events, since a message to a role of this computer
/// is recorded here. It has no backend, so no event of it names a maker that a
/// cloud would check
/// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
pub const HOST_SPOKEN: weir_resident::check::Spoken = weir_resident::check::Spoken {
    names: &HOST_EVENTS,
    checker: host_checker,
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

/// Builds the checker of an event of the computer's own store by the file of
/// its schema.
fn host_checker(name: &str) -> Result<flume_events::Checker, flume_events::Refused> {
    if DELIVERY_EVENTS.contains(&name) {
        return flume_events::checker(name);
    }
    flume_events::host::checker(name)
}

// ---- what the fields of an event hold ----

/// A field of an event as weir's check names one: the event, and the JSON
/// Pointer of the field, in which `*` stands for each item of a list.
type Field = (&'static str, &'static str);

/// The definitions of words, in which a long run of letters and digits counts
/// as a secret. Every other text of the newest forms, those of version 10 and
/// of the computer's own store, is an identifier.
const WORDS: [&str; 2] = ["words", "words_or_none"];

/// The definitions, among those that the events of the older versions share,
/// whose text is an id, a revision, a fingerprint, a key, a name or a path of this
/// computer. A long name with a digit, such as a branch with a ticket's
/// number, has the look of a secret and is none. One that a schema names with
/// `_or_none` behind it is the same, or null.
const IDENTIFIERS: [&str; 24] = [
    "branch",
    "call_id",
    "cause_id",
    "control_id",
    "end_key",
    "entry_id",
    "file",
    HOST_PATH,
    "key",
    "kind",
    "launch_id",
    "move_id",
    "name",
    "place_branch",
    "place_id",
    "planned_work_id",
    "question_id",
    "question_key",
    "revision",
    "run_id",
    "stage",
    "token",
    "transition_id",
    "wait_id",
];

/// The names of the fields that hold such a text under no such definition.
/// A list's items go by the name of the list. The readers of a delivery are
/// addresses, that of a place's agent among them, which holds its name.
const IDENTIFIER_FIELDS: [&str; 11] = [
    "answer_id",
    "commit",
    "head",
    "id",
    "key",
    "launch",
    "question",
    "queue_request_id",
    "reader",
    "readers",
    "session",
];

/// The definition of a path of this computer, which the schema of its own
/// store alone has.
const HOST_PATH: &str = "host_path";

/// A delivery's message. In the computer's own store it is the words of who
/// sent it to a role of this computer, byte for byte, a path among them.
const MESSAGE: Field = (name_of::<flume_events::v4::Delivery>(), "/message");

/// What an amendment holds that its author wrote for the unit's agent: the
/// unit's new words and what to change. The agent works by them letter by
/// letter, so a path in them stays, though the store syncs. No words that
/// flume writes by itself belong here
/// (a-changed-claim-reaches-work-in-flight-as-an-amendment).
const WRITTEN: [Field; 2] = [
    (
        name_of::<flume_events::v10::AmendmentKept>(),
        "/amendment/words",
    ),
    (
        name_of::<flume_events::v10::AmendmentKept>(),
        "/amendment/change",
    ),
];

/// As [`WRITTEN`], with what a person gave, which stands there as they gave it
/// once the published forms say so
/// ([`flume_seams::limits::FORMS_KEEP_WHAT_A_PERSON_GAVE`]).
const WRITTEN_AND_GIVEN: [Field; 10] = [
    WRITTEN[0],
    WRITTEN[1],
    (
        name_of::<flume_events::v10::AnswerReceived>(),
        "/answer_text/text",
    ),
    (
        name_of::<flume_events::v10::AnswerReceived>(),
        "/answers/*/words",
    ),
    (
        name_of::<flume_events::v10::AnswerReceived>(),
        "/typed/prompts/*/text/text",
    ),
    (
        name_of::<flume_events::v10::QuestionAnswered>(),
        "/answer_text/text",
    ),
    (
        name_of::<flume_events::v10::QuestionAnswered>(),
        "/answers/*/words",
    ),
    (
        name_of::<flume_events::v10::QuestionAskedBack>(),
        "/words/text",
    ),
    (
        name_of::<flume_events::v10::QuestionAskedBack>(),
        "/picked/*/words",
    ),
    (name_of::<flume_events::v10::PlaceLaunched>(), "/brief/text"),
];

/// The fields of a drive's events in which a path may stand.
const fn written() -> &'static [Field] {
    match flume_seams::limits::FORMS_KEEP_WHAT_A_PERSON_GAVE {
        true => &WRITTEN_AND_GIVEN,
        false => &WRITTEN,
    }
}

/// What the fields of a drive's events hold. None but those of [`written`] may
/// hold a path of the computer, since the store syncs.
fn drive_fields() -> Fields {
    static HELD: LazyLock<Vec<Field>> = LazyLock::new(|| identifiers(flume_events::NAMES));
    static NAMED: LazyLock<Vec<Field>> = LazyLock::new(|| {
        let mut named = repository_names(flume_events::NAMES);
        named.push(CHECK);
        named.push(STEP);
        named
    });
    Fields {
        identifiers: &HELD,
        repository_names: &NAMED,
        written: written(),
        ..Fields::default()
    }
}

/// What the fields of the events of the computer's own store hold.
fn host_fields() -> Fields {
    // A person may write the name of a place in a message, and such a name can
    // look like a secret. A token of a known form is refused there all the
    // same.
    static HELD: LazyLock<Vec<Field>> = LazyLock::new(|| {
        let mut held = identifiers(&HOST_EVENTS);
        held.push(MESSAGE);
        held
    });
    static PATHS: LazyLock<Vec<Field>> = LazyLock::new(|| {
        let mut paths = fields_of(
            &HOST_EVENTS,
            &|definition| definition == HOST_PATH,
            &[],
            false,
        );
        paths.push(MESSAGE);
        paths
    });
    static NAMED: LazyLock<Vec<Field>> = LazyLock::new(|| repository_names(&HOST_EVENTS));
    Fields {
        paths: &PATHS,
        identifiers: &HELD,
        repository_names: &NAMED,
        ..Fields::default()
    }
}

/// Each field of the events `names` that holds a text of [`IDENTIFIERS`] or
/// of [`IDENTIFIER_FIELDS`], and of the newest forms each text that is not of
/// [`WORDS`] and is not [`DECLINED`].
fn identifiers(names: &[&'static str]) -> Vec<Field> {
    let is = |definition: &str| {
        IDENTIFIERS.contains(&definition.strip_suffix("_or_none").unwrap_or(definition))
    };
    let mut fields = fields_of(names, &is, &IDENTIFIER_FIELDS, true);
    fields.retain(|field| *field != DECLINED);
    fields
}

/// What a decline says, which are words, though its schema gives them no such
/// definition.
const DECLINED: Field = (name_of::<flume_events::v10::LaunchDeclined>(), "/words");

/// The check that keeps a branch from landing, by its name.
const CHECK: Field = (
    name_of::<flume_events::v10::WaitStarted>(),
    "/blocked_branch/check",
);

/// A step of a place's setup, by its name.
const STEP: Field = (name_of::<flume_events::v10::SetupStepFinished>(), "/step");

/// Each field of the newest events of `names` that holds a branch's name, in
/// which a slash is mostly no path of the computer.
fn repository_names(names: &[&'static str]) -> Vec<Field> {
    let newest: Vec<&'static str> = names
        .iter()
        .copied()
        .filter(|name| name.starts_with("v10.") || flume_events::host::NAMES.contains(name))
        .collect();
    let is = |definition: &str| {
        ["branch", "place_branch"]
            .contains(&definition.strip_suffix("_or_none").unwrap_or(definition))
    };
    fields_of(&newest, &is, &[], false)
}

/// Each field of the events `names`, by the schemas that they are generated
/// from, whose definition `is` takes, or that is a text of a name in
/// `called`; and, where `texts`, each text of the newest forms but words.
fn fields_of(
    names: &[&'static str],
    is: &dyn Fn(&str) -> bool,
    called: &[&str],
    texts: bool,
) -> Vec<Field> {
    use flume_events::{host, v1, v10, v2, v3, v4, v5, v6, v7, v8, v9};
    let drive = [
        v1::SCHEMA,
        v2::SCHEMA,
        v3::SCHEMA,
        v4::SCHEMA,
        v5::SCHEMA,
        v6::SCHEMA,
        v7::SCHEMA,
        v8::SCHEMA,
        v9::SCHEMA,
        v10::SCHEMA,
    ];
    let read = |text: &str| serde_json::from_str::<Value>(text).expect("a schema is JSON");
    let mut fields = vec![];
    for (own, versions) in [(false, &drive[..]), (true, &[host::v1::SCHEMA][..])] {
        for version in versions {
            let shared = version.shared.map(read).unwrap_or_default();
            for (event, file) in version.files {
                let of = format!("v{}.{event}", version.number);
                let held = |name: &&&str| **name == of;
                // The two stores' schemas have no event of one name.
                let known = own == flume_events::host::NAMES.contains(&of.as_str());
                let Some(name) = names.iter().find(held).filter(|_| known) else {
                    continue;
                };
                let mut found = BTreeSet::new();
                let newest = own || version.number == v10::SCHEMA.number;
                let mut reading = Reading {
                    texts: texts && newest,
                    shared: &shared["$defs"],
                    is,
                    called,
                    found: &mut found,
                };
                reading.read(&read(file), "");
                fields.extend(found.into_iter().map(|at| (*name, &*at.leak())));
            }
        }
    }
    fields
}

/// The reading of one event's schema for the fields that [`fields_of`]
/// gives.
struct Reading<'a> {
    /// The definitions that the version's events share.
    shared: &'a Value,
    is: &'a dyn Fn(&str) -> bool,
    called: &'a [&'a str],
    /// Whether every text but words is one.
    texts: bool,
    found: &'a mut BTreeSet<String>,
}

impl Reading<'_> {
    /// Reads `schema`, that of the field `at`.
    fn read(&mut self, schema: &Value, at: &str) {
        if let Some(named) = schema["$ref"].as_str() {
            let definition = named.rsplit('/').next().unwrap_or(named);
            if self.texts && WORDS.contains(&definition) {
                return;
            }
            if (self.is)(definition) {
                self.found.insert(at.to_string());
            } else {
                let shared = self.shared;
                self.read(&shared[definition], at);
            }
            return;
        }
        let types = &schema["type"];
        let text = types == "string"
            || types
                .as_array()
                .is_some_and(|types| types.iter().any(|one| one == "string"));
        let name = at.trim_end_matches("/*").rsplit('/').next();
        let called = name.is_some_and(|name| self.called.contains(&name));
        if text && (self.texts || called) {
            self.found.insert(at.to_string());
        }
        for (part, property) in schema["properties"].as_object().into_iter().flatten() {
            self.read(property, &format!("{at}/{part}"));
        }
        if schema["items"].is_object() {
            self.read(&schema["items"], &format!("{at}/*"));
        }
        for ways in ["anyOf", "oneOf", "allOf"] {
            for way in schema[ways].as_array().into_iter().flatten() {
                self.read(way, at);
            }
        }
    }
}

/// flume's own check of an event, which weir asks after its own: no text and
/// no key of it holds the secret of a live start, which has no form that
/// weir's patterns could know.
pub struct LiveStarts(pub Arc<LiveSecrets>);

impl OwnCheck for LiveStarts {
    fn check(&self, _: &str, args: &Value) -> Result<(), Fault> {
        match self.within(args) {
            true => Err(Fault {
                field: "",
                why: "holds, itself or in a field within it, the secret of a live start",
            }),
            false => Ok(()),
        }
    }
}

impl LiveStarts {
    fn within(&self, value: &Value) -> bool {
        match value {
            Value::String(text) => self.0.any_in(text),
            Value::Array(items) => items.iter().any(|item| self.within(item)),
            Value::Object(fields) => fields
                .iter()
                .any(|(key, value)| self.0.any_in(key) || self.within(value)),
            _ => false,
        }
    }
}

/// The names of a place's launches that the fold makes a place of.
const LAUNCHES: [&str; 3] = [
    name_of::<flume_events::v1::PlaceLaunched>(),
    name_of::<flume_events::v3::PlaceLaunched>(),
    name_of::<flume_events::v10::PlaceLaunched>(),
];

/// The name of a member's move, which the profile reads from the store's
/// whole log.
const MADE: &str = name_of::<flume_events::v1::MoveMade>();

/// The name of a live control's ask, which the profile reads from the
/// store's log in its settled order.
const ASKED: &str = name_of::<flume_events::v1::LiveControlAsked>();

/// The name of a live control's answer, which the profile reads from the
/// store's whole log.
const ANSWERED: &str = name_of::<flume_events::v1::LiveControlAnswered>();

/// The names of a request to merge and of its cancel, which the profile
/// reads from the store's log in its settled order.
const MERGE_ASKS: [&str; 2] = [
    name_of::<flume_events::v9::MergeRequested>(),
    name_of::<flume_events::v9::MergeCancelRequested>(),
];

/// The name of a status of a request to merge, which the profile reads from
/// the store's whole log.
const MERGE_STATUS: &str = name_of::<flume_events::v9::MergeStatusChanged>();

/// The names of a request to close an elaboration and of a member's message
/// to one, which the profile reads from the store's log in its settled order.
const ELABORATION_ASKS: [&str; 2] = [
    name_of::<flume_events::v10::ElaborationCloseRequested>(),
    name_of::<flume_events::v10::MemberMessageSent>(),
];

/// The name of flume's answer to a member's message, which the profile reads
/// from the store's whole log.
const MESSAGE_ANSWERED: &str = name_of::<flume_events::v10::MemberMessageAnswered>();

/// The rows of each launch's offer, its lease and expiry, of each take, its
/// lease, place and host, and of each end of a place, that a wait on a store's offers follows.
pub const OFFERS_AND_TAKES: &str = r#"select "launch" || ' ' || "lease" || ' ' || "expires_at" as "row"
       from "offers"
     union all
     select "launch" || ' ' || "lease" || ' ' || "place" || ' ' || coalesce("host", '') as "row"
       from "leases"
     union all
     select 'ended ' || "place" as "row"
       from "place_events"
      where "name" in ('v1.PlaceEnded', 'v10.PlaceEnded')
     order by "row""#;

/// The names of the end of a place.
const ENDS: [&str; 2] = [
    name_of::<flume_events::v1::PlaceEnded>(),
    name_of::<flume_events::v10::PlaceEnded>(),
];

/// The names of a launch's offer, a host's take and a host's decline,
/// which the profile reads from the store's log
/// (a-launch-is-offered-only-to-hosts-that-can-take-it).
pub(super) const OFFER_EVENTS: [&str; 7] = [
    name_of::<flume_events::v1::LaunchOffered>(),
    name_of::<flume_events::v7::LaunchOffered>(),
    name_of::<flume_events::v9::LaunchOffered>(),
    name_of::<flume_events::v10::LaunchOffered>(),
    name_of::<flume_events::v1::LeaseTaken>(),
    name_of::<flume_events::v5::LaunchDeclined>(),
    name_of::<flume_events::v10::LaunchDeclined>(),
];

/// The row of `offers` that an offer of `launch` makes, or replaces.
fn offer_row(launch: &str, offered: &OfferedFacts) -> Made {
    Ok(vec![statement(
        r#"insert or replace into "offers" ("launch", "lease", "expires_at",
             "repository", "kind", "name", "brief", "base", "stream", "priority",
             "intent", "hold_submission")
           values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
        vec![
            text(launch),
            number(offered.lease),
            text(&offered.expires_at),
            text(&offered.repository),
            text(&offered.kind),
            text(&offered.name),
            text(&offered.brief),
            maybe(offered.base.as_deref()),
            maybe(offered.stream.as_deref()),
            number(offered.priority),
            maybe(offered.intent.as_deref()),
            number(i64::from(offered.hold_submission)),
        ],
    )])
}

/// The schema of flume's store, as LiveStore keeps it. The schema holds
/// every event that flume-events names, since LiveStore skips an event it
/// does not know. It also holds the tables and the materializer of each
/// event. Each event that `Places::apply` reads of a place is kept whole in
/// `place_events`, under its place's id. A delivery's events and a decline
/// write no table, the store's log alone holding them, and neither does an
/// event that flume does nothing of
/// (each-event-of-a-place-holds-its-own-facts). It is given unbuilt, as
/// weir-resident's opening takes it, so that weir adds the table that names
/// the build filling the store's tables
/// (a-copy-names-its-build-by-the-default-of-an-empty-build-table).
pub fn schema() -> SchemaBuilder {
    use flume_events::{v1, v10, v2, v3, v4, v5, v6, v7, v8, v9};
    Schema::builder()
        .table(moves_table())
        .table(offers_table())
        .table(leases_table())
        .table(controls_table())
        .table(control_answers_table())
        .table(merge_requests_table())
        .table(elaboration_asks_table())
        .table(place_events_table())
        // Each event of a place takes its row of `place_events`, and the
        // fold says what each changes. A run's start and a question's ask
        // also give the id that they make.
        .materialize::<v1::PlaceLaunched, _>(|e, _| kept(&e))
        .materialize::<v3::PlaceLaunched, _>(|e, _| kept(&e))
        .materialize::<v1::PlaceEnded, _>(|e, _| kept(&e))
        .materialize::<v3::PlacePriorityChanged, _>(|e, _| kept(&e))
        .materialize::<v3::RoomWaitBegan, _>(|e, _| kept(&e))
        .materialize::<v3::RoomWaitEnded, _>(|e, _| kept(&e))
        .materialize::<v1::StageStarted, _>(|e, _| kept(&e))
        .materialize::<v8::StageStarted, _>(|e, _| kept(&e))
        // An end of a run of versions 1 and 2 names its place only through
        // its run.
        .materialize::<v1::StageEnded, _>(|e, _| kept(&e))
        .materialize::<v2::StageEnded, _>(|e, _| kept(&e))
        .materialize::<v1::QuestionAsked, _>(|e, _| kept(&e))
        .materialize::<v1::QuestionAnswered, _>(|e, _| kept(&e))
        .materialize::<v1::QuestionHeld, _>(|e, _| kept(&e))
        .materialize::<v1::QuestionHoldEnded, _>(|e, _| kept(&e))
        .materialize::<v1::QuestionWordsChanged, _>(|e, _| kept(&e))
        .materialize::<v1::QuestionMovesChanged, _>(|e, _| kept(&e))
        // A move is kept among its place's events. A move of a place that is
        // launched also takes its row of `moves` once, by its id.
        .materialize::<v1::MoveMade, _>(|e, _| -> Made {
            let mut made = kept(&e)?;
            made.push(statement(
                r#"insert into "moves" ("id", "place", "question", "move", "words", "by",
                     "made_at")
                   select ?, ?, ?, ?, ?, ?, ?
                    where exists (select 1 from "place_events"
                                   where "place" = ? and "name" in (?, ?, ?))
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
                    text(LAUNCHES[0]),
                    text(LAUNCHES[1]),
                    text(LAUNCHES[2]),
                ],
            ));
            Ok(made)
        })
        // A move's first answer sets the answer in its row. An answer again
        // changes nothing.
        .materialize::<v1::MoveAnswered, _>(|e, _| -> Made {
            let mut made = kept(&e)?;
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
        // An offer takes its launch's one row, whatever its version. Its
        // parameters stay in the log, since the row is there to wake a wait.
        .materialize::<v1::LaunchOffered, _>(|e, _| offer_row(&e.launch, &(&e).into()))
        .materialize::<v7::LaunchOffered, _>(|e, _| offer_row(&e.launch, &(&e).into()))
        .materialize::<v9::LaunchOffered, _>(|e, _| offer_row(&e.launch, &(&e).into()))
        .materialize::<v10::LaunchOffered, _>(|e, _| offer_row(&e.launch_id, &(&e).into()))
        // A delivery's events are read from the store's log, and make no
        // row of any table.
        .materialize::<v4::Delivery, _>(|e, _| kept(&e))
        .materialize::<v4::Handover, _>(|e, _| kept(&e))
        .materialize::<v4::Confirmation, _>(|e, _| kept(&e))
        .materialize::<v4::Known, _>(|e, _| kept(&e))
        // A host's decline is read from the store's log, and makes no row
        // of any table.
        .materialize::<v5::LaunchDeclined, _>(|e, _| kept(&e))
        .materialize::<v10::LaunchDeclined, _>(|e, _| kept(&e))
        // flume does nothing of an account's reading, a delivery's events in
        // version 9 or a member's signed claim of a move, and knows each, so
        // that the store takes it.
        .materialize::<v6::ReadingTaken, _>(|e, _| kept(&e))
        .materialize::<v9::Delivery, _>(|e, _| kept(&e))
        .materialize::<v9::Handover, _>(|e, _| kept(&e))
        .materialize::<v9::Confirmation, _>(|e, _| kept(&e))
        .materialize::<v9::Known, _>(|e, _| kept(&e))
        .materialize::<v9::MoveSigned, _>(|e, _| kept(&e))
        // A request to merge opens its row at its first event and again
        // after `blocked`, unless it is canceled. A cancel opens it until its
        // status is `canceled` or `merged`, and any other status ends that.
        .materialize::<v9::MergeRequested, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"insert into "merge_requests" ("launch", "request_number", "canceled", "open")
                   values (?, ?, 0, 1)
                   on conflict ("launch", "request_number") do update set "open" = 1
                    where "canceled" = 0 and "status" = 'blocked'"#,
                vec![text(&e.launch), number(e.request_number.0)],
            )])
        })
        .materialize::<v9::MergeCancelRequested, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"insert into "merge_requests" ("launch", "request_number", "canceled", "open")
                   values (?, ?, 1, 1)
                   on conflict ("launch", "request_number") do update
                      set "canceled" = 1,
                          "open" = coalesce("status", '') not in ('canceled', 'merged')"#,
                vec![text(&e.launch), number(e.request_number.0)],
            )])
        })
        .materialize::<v9::MergeStatusChanged, _>(|e, _| -> Made {
            let last = matches!(
                e.status,
                v9::MergeStatus::Canceled | v9::MergeStatus::Merged
            );
            Ok(vec![statement(
                r#"update "merge_requests"
                      set "status" = ?, "open" = "open" and "canceled" and not ?
                    where "launch" = ? and "request_number" = ?"#,
                vec![
                    word(&e.status),
                    number(i64::from(last)),
                    text(&e.launch),
                    number(e.request_number.0),
                ],
            )])
        })
        .materialize::<v9::PlaceLaunched, _>(|e, _| kept(&e))
        .materialize::<v9::PlaceEnded, _>(|e, _| kept(&e))
        .materialize::<v10::AccountChanged, _>(|e, _| kept(&e))
        .materialize::<v10::ExternalCallFinished, _>(|e, _| kept(&e))
        .materialize::<v10::ExternalCallStarted, _>(|e, _| kept(&e))
        .materialize::<v10::AgentDialogClosed, _>(|e, _| kept(&e))
        .materialize::<v10::AgentDialogOpened, _>(|e, _| kept(&e))
        .materialize::<v10::BranchHeadMoved, _>(|e, _| kept(&e))
        .materialize::<v10::AgentOpened, _>(|e, _| kept(&e))
        .materialize::<v10::AgentStarted, _>(|e, _| kept(&e))
        .materialize::<v10::AmendmentKept, _>(|e, _| kept(&e))
        .materialize::<v10::AmendmentReceived, _>(|e, _| kept(&e))
        .materialize::<v10::AnswerReceived, _>(|e, _| kept(&e))
        .materialize::<v10::BaseRevisionChanged, _>(|e, _| kept(&e))
        .materialize::<v10::CheckoutAdded, _>(|e, _| kept(&e))
        .materialize::<v10::CheckoutMoveFailed, _>(|e, _| kept(&e))
        .materialize::<v10::CheckoutMoved, _>(|e, _| kept(&e))
        .materialize::<v10::ConversationCarryFailed, _>(|e, _| kept(&e))
        .materialize::<v10::DecisionAnswered, _>(|e, _| kept(&e))
        .materialize::<v10::FinishRequested, _>(|e, _| kept(&e))
        .materialize::<v10::FixEnded, _>(|e, _| kept(&e))
        .materialize::<v10::FixLaunched, _>(|e, _| kept(&e))
        .materialize::<v10::MergeForecastChanged, _>(|e, _| kept(&e))
        .materialize::<v10::LandingRefused, _>(|e, _| kept(&e))
        .materialize::<v10::MoveClaimed, _>(|e, _| kept(&e))
        .materialize::<v10::MoveApplied, _>(|e, _| kept(&e))
        .materialize::<v10::WorktreeCreated, _>(|e, _| kept(&e))
        .materialize::<v10::PlaceEnded, _>(|e, _| kept(&e))
        .materialize::<v10::PlaceLaunched, _>(|e, _| kept(&e))
        .materialize::<v10::PlacePriorityChanged, _>(|e, _| kept(&e))
        .materialize::<v10::WorktreeRemoved, _>(|e, _| kept(&e))
        .materialize::<v10::PlaceProblemFound, _>(|e, _| kept(&e))
        .materialize::<v10::PlaceStreamChanged, _>(|e, _| kept(&e))
        .materialize::<v10::PlaceCleanedUp, _>(|e, _| kept(&e))
        .materialize::<v10::PromptReceived, _>(|e, _| kept(&e))
        .materialize::<v10::PromptSent, _>(|e, _| kept(&e))
        .materialize::<v10::QuestionAnswered, _>(|e, _| kept(&e))
        .materialize::<v10::QuestionAsked, _>(|e, _| kept(&e))
        .materialize::<v10::QuestionAskedBack, _>(|e, _| kept(&e))
        .materialize::<v10::MoveMade, _>(|e, _| kept(&e))
        .materialize::<v10::ElaborationCloseRequested, _>(|e, _| {
            elaboration_ask(format!("close {}", *e.launch_id))
        })
        .materialize::<v10::MemberMessageSent, _>(|e, _| {
            elaboration_ask(format!("message {}", *e.message_id))
        })
        .materialize::<v10::MemberMessageAnswered, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"update "elaboration_asks" set "open" = 0 where "ask" = ?"#,
                vec![text(&format!("message {}", *e.message_id))],
            )])
        })
        .materialize::<v10::SetupStepFinished, _>(|e, _| kept(&e))
        .materialize::<v10::RetryRequested, _>(|e, _| kept(&e))
        .materialize::<v10::RoleWakeFailed, _>(|e, _| kept(&e))
        .materialize::<v10::RoleWakeFailureEnded, _>(|e, _| kept(&e))
        .materialize::<v10::StageStartDelayed, _>(|e, _| kept(&e))
        .materialize::<v10::StageStartDelayEnded, _>(|e, _| kept(&e))
        .materialize::<v10::StageSessionAdded, _>(|e, _| kept(&e))
        .materialize::<v10::SessionClosed, _>(|e, _| kept(&e))
        .materialize::<v10::SessionWentIdle, _>(|e, _| kept(&e))
        .materialize::<v10::SessionKeptOpen, _>(|e, _| kept(&e))
        .materialize::<v10::StageEnded, _>(|e, _| kept(&e))
        .materialize::<v10::StageEntered, _>(|e, _| kept(&e))
        .materialize::<v10::SessionHibernated, _>(|e, _| kept(&e))
        .materialize::<v10::StageTimeLimitPassed, _>(|e, _| kept(&e))
        .materialize::<v10::StageRecovered, _>(|e, _| kept(&e))
        .materialize::<v10::StageStartRefused, _>(|e, _| kept(&e))
        .materialize::<v10::SessionResumed, _>(|e, _| kept(&e))
        .materialize::<v10::StageStarted, _>(|e, _| kept(&e))
        .materialize::<v10::StageStopped, _>(|e, _| kept(&e))
        .materialize::<v10::StageStuck, _>(|e, _| kept(&e))
        .materialize::<v10::StartSettingsDiffered, _>(|e, _| kept(&e))
        .materialize::<v10::StopRequested, _>(|e, _| kept(&e))
        .materialize::<v10::SubmissionBlocked, _>(|e, _| kept(&e))
        .materialize::<v10::SubmissionEnded, _>(|e, _| kept(&e))
        .materialize::<v10::SubmissionQueued, _>(|e, _| kept(&e))
        .materialize::<v10::WorkBecameReadyToSubmit, _>(|e, _| kept(&e))
        .materialize::<v10::BaseMergeEnded, _>(|e, _| kept(&e))
        .materialize::<v10::BaseMergeQueued, _>(|e, _| kept(&e))
        .materialize::<v10::TransitionApplied, _>(|e, _| kept(&e))
        .materialize::<v10::WaitStarted, _>(|e, _| kept(&e))
        .materialize::<v10::WaitChanged, _>(|e, _| kept(&e))
        .materialize::<v10::WaitEnded, _>(|e, _| kept(&e))
        .materialize::<v10::WaitOverdue, _>(|e, _| kept(&e))
        .materialize::<v10::WorkSentBack, _>(|e, _| kept(&e))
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
        // ask again changes nothing there. The ask of a place's control is
        // also kept among the place's events, whose fold reads a move's
        // stream from it.
        .materialize::<v1::LiveControlAsked, _>(|e, _| -> Made {
            let act = serde_json::to_string(&e.control)
                .map_err(|error| MaterializeError::Other(error.to_string()))?;
            let (stream, place, priority) = match &e.control {
                v1::ControlAct::Pause { stream }
                | v1::ControlAct::Resume { stream }
                | v1::ControlAct::Drain { stream } => {
                    (text(stream), SqlValue::Null, SqlValue::Null)
                }
                v1::ControlAct::Reprioritise { place, priority } => {
                    (SqlValue::Null, text(place), number(*priority))
                }
                v1::ControlAct::Move { place, stream } => {
                    (text(stream), text(place), SqlValue::Null)
                }
            };
            let mut made = kept(&e)?;
            made.push(statement(
                r#"insert into "controls" ("id", "act", "stream", "place", "priority", "asked_at")
                   values (?, ?, ?, ?, ?, ?)
                   on conflict ("id") do nothing"#,
                vec![
                    text(&e.id),
                    text(&act),
                    stream,
                    place,
                    priority,
                    text(&e.at),
                ],
            ));
            Ok(made)
        })
        // A host's first answer of a control makes its row, the host as the
        // empty text where none; an answer again of the host changes
        // nothing there. An answer of a place's control is also kept among
        // the events of the place that its ask names, whose fold gives the
        // place the stream of a move at its first answer, where done
        // (a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
        .materialize::<v1::LiveControlAnswered, _>(|e, _| -> Made {
            let host = e.host.as_deref().unwrap_or_default();
            let mut made = kept(&e)?;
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
        .table(own_events_table())
        .materialize::<v4::Delivery, _>(|e, _| kept(&e))
        .materialize::<v4::Handover, _>(|e, _| kept(&e))
        .materialize::<v4::Confirmation, _>(|e, _| kept(&e))
        .materialize::<v4::Known, _>(|e, _| kept(&e))
        .materialize::<host::AccountRead, _>(|e, _| kept(&e))
        .materialize::<host::AccountSpent, _>(|e, _| kept(&e))
        .materialize::<host::AgentLeft, _>(|e, _| kept(&e))
        .materialize::<host::AgentRead, _>(|e, _| kept(&e))
        .materialize::<host::AgentRecordFound, _>(|e, _| kept(&e))
        .materialize::<host::AgentRegistered, _>(|e, _| kept(&e))
        .materialize::<host::BranchKept, _>(|e, _| kept(&e))
        .materialize::<host::BranchReleased, _>(|e, _| kept(&e))
        .materialize::<host::CheckoutRegistered, _>(|e, _| kept(&e))
        .materialize::<host::CluesShown, _>(|e, _| kept(&e))
        .materialize::<host::ConversationProcessesRead, _>(|e, _| kept(&e))
        .materialize::<host::NotesLaunchEnded, _>(|e, _| kept(&e))
        .materialize::<host::NotesLaunchOwed, _>(|e, _| kept(&e))
        .materialize::<host::NotesRead, _>(|e, _| kept(&e))
        .materialize::<host::OriginAdded, _>(|e, _| kept(&e))
        .materialize::<host::PlaceRegistered, _>(|e, _| kept(&e))
        .materialize::<host::PlaceUnregistered, _>(|e, _| kept(&e))
        .materialize::<host::ProcessTrackingEnded, _>(|e, _| kept(&e))
        .materialize::<host::ProcessTrackingStarted, _>(|e, _| kept(&e))
        .materialize::<host::RepositoriesChanged, _>(|e, _| kept(&e))
        .materialize::<host::ScreenRead, _>(|e, _| kept(&e))
        .materialize::<host::SessionNamed, _>(|e, _| kept(&e))
        .materialize::<host::StageOrdered, _>(|e, _| kept(&e))
        .materialize::<host::StreamDrained, _>(|e, _| kept(&e))
        .materialize::<host::StreamPaused, _>(|e, _| kept(&e))
        .materialize::<host::StreamResumed, _>(|e, _| kept(&e))
        .materialize::<host::TerminalRecordChanged, _>(|e, _| kept(&e))
        .materialize::<host::TerminalRecordRemoved, _>(|e, _| kept(&e))
        .materialize::<host::TerminalUsed, _>(|e, _| kept(&e))
        .materialize::<host::WatchFinished, _>(|e, _| kept(&e))
        .materialize::<host::WatchStarted, _>(|e, _| kept(&e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_conformance::seams::drive::{launch_of, run, runs_of};
    use flume_seams::LaunchFacts;
    use futures::FutureExt as _;
    use std::path::Path;
    use std::time::Duration;
    use weir_resident::health;
    use weir_resident::kit::{self, Setup};
    use weir_resident::tasks::Tasks;

    /// drive-store-profile's "The profile's selections held to the
    /// definition": a live control's ask and its answer, a request to merge,
    /// its cancel and its status, a delivery's four
    /// events, a launch's offer, a take and a decline, and a place's
    /// launches, and the check of each as read, with version 9's
    /// delivery events and launch passed over, answers nothing
    /// (a-reader-names-each-event-by-its-stores-generated-definition).
    #[test]
    fn the_profiles_selections_are_held_to_the_definition() {
        assert_eq!(MADE, "v1.MoveMade");
        assert_eq!(ASKED, "v1.LiveControlAsked");
        assert_eq!(ANSWERED, "v1.LiveControlAnswered");
        assert_eq!(MERGE_ASKS, ["v9.MergeRequested", "v9.MergeCancelRequested"]);
        assert_eq!(MERGE_STATUS, "v9.MergeStatusChanged");
        assert_eq!(
            DELIVERY_EVENTS,
            ["v4.Delivery", "v4.Handover", "v4.Confirmation", "v4.Known"]
        );
        assert_eq!(
            OFFER_EVENTS,
            [
                "v1.LaunchOffered",
                "v7.LaunchOffered",
                "v9.LaunchOffered",
                "v10.LaunchOffered",
                "v1.LeaseTaken",
                "v5.LaunchDeclined",
                "v10.LaunchDeclined"
            ]
        );
        // flume makes and reads a delivery's events in version 4 alone, so
        // no store of its own holds one of version 9.
        let deliveries = [
            name_of::<flume_events::v9::Delivery>(),
            name_of::<flume_events::v9::Handover>(),
            name_of::<flume_events::v9::Confirmation>(),
            name_of::<flume_events::v9::Known>(),
        ];
        assert_eq!(
            LAUNCHES,
            ["v1.PlaceLaunched", "v3.PlaceLaunched", "v10.PlaceLaunched"]
        );
        // The fold makes no place of a launch of version 9.
        let launches = [name_of::<flume_events::v9::PlaceLaunched>()];
        let selections: [(&[&str], &[&str]); 9] = [
            (&[ASKED], &[]),
            (&[ANSWERED], &[]),
            (&MERGE_ASKS, &[]),
            (&[MERGE_STATUS], &[]),
            (&ELABORATION_ASKS, &[]),
            (&[MESSAGE_ANSWERED], &[]),
            (&DELIVERY_EVENTS, &deliveries),
            (&OFFER_EVENTS, &[]),
            (&LAUNCHES, &launches),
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
            let refused = (HOST_SPOKEN.checker)(name)
                .and_then(|checker| checker.check(&serde_json::json!({})));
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
        let unknown = (HOST_SPOKEN.checker)("v10.PlaceEnded").map(|_| ());
        assert!(
            matches!(unknown, Err(flume_events::Refused::Unknown { .. })),
            "{unknown:?}"
        );
    }

    /// Each field of a person's words that may hold a path once the published
    /// forms say that they stand as given is a field of its event, and until
    /// then only an amendment's are.
    #[test]
    fn what_a_person_gave_names_fields_of_its_events() {
        for (event, field) in WRITTEN_AND_GIVEN {
            let name = event.strip_prefix("v10.").expect("of version 10");
            let form = flume_events::v10::SCHEMA.files.iter();
            let form = form.clone().find(|(of, _)| *of == name);
            let (_, form) = form.unwrap_or_else(|| panic!("no event {event}"));
            let form: Value = serde_json::from_str(form).expect("a schema is JSON");
            let first = field.split('/').nth(1).expect("a field");
            assert!(
                !form["properties"][first].is_null(),
                "{event} has no {field}"
            );
        }
        let keeps = flume_seams::limits::FORMS_KEEP_WHAT_A_PERSON_GAVE;
        let count = if keeps { WRITTEN_AND_GIVEN.len() } else { 2 };
        assert_eq!(written().len(), count);
    }

    /// What the fields of each store's events hold is read from the schemas
    /// that the events are generated from: each definition and each name of
    /// an identifier is one of a field, every path is of the computer's own
    /// store, and a drive's store, which syncs, names none. The words that
    /// somebody wrote for others are an amendment's alone.
    #[test]
    fn the_fields_are_read_from_the_schemas() {
        let (drive, host) = (drive_fields(), host_fields());
        assert!(drive.paths.is_empty(), "{:?}", drive.paths);
        assert_eq!(
            drive.written,
            [
                ("v10.AmendmentKept", "/amendment/words"),
                ("v10.AmendmentKept", "/amendment/change"),
            ]
        );
        assert!(host.written.is_empty(), "{:?}", host.written);
        assert_eq!(
            host.paths,
            [
                ("v1.AgentRecordFound", "/record_path"),
                ("v1.BranchKept", "/repository_path"),
                ("v1.BranchReleased", "/repository_path"),
                ("v1.CheckoutRegistered", "/folder_path"),
                ("v1.CheckoutRegistered", "/repository_path"),
                ("v1.OriginAdded", "/place_path"),
                ("v1.OriginAdded", "/repository_path"),
                ("v1.PlaceRegistered", "/location_path"),
                ("v1.PlaceRegistered", "/path"),
                ("v1.PlaceRegistered", "/repository_path"),
                ("v4.Delivery", "/message"),
            ]
        );
        for field in [
            ("v1.LeaseTaken", "/launch"),
            ("v4.Delivery", "/key"),
            ("v8.StageStarted", "/lease/launch"),
            ("v10.PlaceLaunched", "/delivery_key_random_part"),
            ("v10.StageStarted", "/launch_id"),
            ("v10.WaitStarted", "/conflicting_submissions/*/id"),
        ] {
            assert!(drive.identifiers.contains(&field), "{field:?}");
        }
        let secret_file = ("v1.AgentRegistered", "/secret_file");
        assert!(host.identifiers.contains(&secret_file));
        for (store, fields) in [("a drive's", &drive), ("the computer's own", &host)] {
            for reader in [
                ("v4.Delivery", "/readers/*"),
                ("v4.Handover", "/reader"),
                ("v4.Confirmation", "/reader"),
                ("v4.Known", "/reader"),
            ] {
                assert!(fields.identifiers.contains(&reader), "{store} {reader:?}");
            }
        }
        assert!(!drive.identifiers.contains(&MESSAGE));
        assert!(host.identifiers.contains(&MESSAGE));
        let names: Vec<&str> = [flume_events::NAMES, &HOST_EVENTS].concat();
        for one in IDENTIFIERS {
            let is = |definition: &str| definition == one || definition == format!("{one}_or_none");
            assert!(!fields_of(&names, &is, &[], false).is_empty(), "{one}");
        }
        for one in IDENTIFIER_FIELDS {
            assert!(
                !fields_of(&names, &|_| false, &[one], false).is_empty(),
                "{one}"
            );
        }
    }

    /// Every text of the newest forms that is not words is an identifier: a
    /// long name with capitals and a digit in it is no secret. Read here from
    /// the schemas by a walk of its own.
    #[test]
    fn every_text_of_the_newest_forms_but_words_is_an_identifier() {
        fn texts(schema: &Value, shared: &Value, at: String, found: &mut Vec<String>) {
            if let Some(named) = schema["$ref"].as_str() {
                let definition = named.rsplit('/').next().expect("a definition");
                if !definition.starts_with("words") {
                    texts(&shared["$defs"][definition], shared, at, found);
                }
                return;
            }
            let types = [&schema["type"], &schema["type"][0], &schema["type"][1]];
            if types.iter().any(|one| **one == "string") {
                found.push(at.clone());
            }
            for (part, property) in schema["properties"].as_object().into_iter().flatten() {
                texts(property, shared, format!("{at}/{part}"), found);
            }
            if schema["items"].is_object() {
                texts(&schema["items"], shared, format!("{at}/*"), found);
            }
        }
        let read = |text: &str| serde_json::from_str::<Value>(text).expect("a schema");
        let (drive, host) = (drive_fields(), host_fields());
        let newest = [
            (flume_events::v10::SCHEMA, drive.identifiers),
            (flume_events::host::v1::SCHEMA, host.identifiers),
        ];
        for (version, identifiers) in newest {
            let shared = version.shared.map(read).unwrap_or_default();
            let mut count = 0;
            for (event, file) in version.files {
                let mut found = vec![];
                texts(&read(file), &shared, String::new(), &mut found);
                let of = format!("v{}.{event}", version.number);
                for at in found {
                    if (of.as_str(), at.as_str()) == DECLINED {
                        continue;
                    }
                    let held = identifiers
                        .iter()
                        .any(|(name, field)| *name == of && *field == at);
                    assert!(held, "{of} {at}");
                    count += 1;
                }
            }
            assert!(count > 50, "{count} texts in version {}", version.number);
        }
    }

    /// Each store's check, as it opens: a message to a role keeps its path in
    /// the computer's own store alone, a long id is no secret, and a token,
    /// a path and a live start's secret are refused, each by its field and
    /// never by its value.
    #[test]
    fn each_store_refuses_a_secret_and_a_path() {
        let token = ["ghp_", "0123456789abcdefghijABCDEFGHIJ012345"].concat();
        let launch = ["lnch_01HXAbCdEfGhIjKlMn", "OpQrStUvWxYz0123456789"].concat();
        let own = "start-secret-7f3a";
        let live = Arc::new(LiveSecrets::default());
        live.hold("one", vec![own.to_string()]);
        let said = |holds: Holds, name: &str, args: &Value| {
            let mut fields = (holds.fields)();
            fields.own = Some(Arc::new(LiveStarts(live.clone())));
            weir_resident::check::check(&holds.spoken, &fields, None, "client", None, name, args)
                .map_err(|unfit| unfit.to_string())
        };
        let message = |words: &str| {
            serde_json::json!({
                "format": "weir-delivery/3",
                "key": "message/east/planner/0f1e2d3c",
                "readers": ["east/planner"],
                "message": words,
                "recorded_at": "2026-12-25T00:00:00Z",
                "expires_at": "2026-12-26T00:00:00Z",
            })
        };
        let decline = |words: &str| {
            serde_json::json!({
                "launch_id": launch,
                "lease_number": 1,
                "host": "east",
                "reason": "room",
                "words": words,
                "at": "2026-12-25T00:00:00Z",
            })
        };
        let (delivery, declined) = ("v4.Delivery", "v10.LaunchDeclined");
        let path = "read /etc/hosts";
        assert_eq!(said(HOST, delivery, &message(path)), Ok(()));
        assert_eq!(said(DRIVE, declined, &decline("no room")), Ok(()));
        for (holds, name, args, field) in [
            (DRIVE, delivery, message(path), "`/message`"),
            (DRIVE, declined, decline(path), "`/words`"),
            (DRIVE, declined, decline(&token), "`/words`"),
            (HOST, delivery, message(&token), "`/message`"),
            (
                HOST,
                delivery,
                message(&format!("I am {own}")),
                "a live start",
            ),
            (DRIVE, declined, decline(own), "a live start"),
        ] {
            let refused = said(holds, name, &args).expect_err(field);
            assert!(refused.contains(field), "{refused}");
            for held in ["hosts", token.as_str(), own] {
                assert!(!refused.contains(held), "{refused}");
            }
        }
    }

    /// An amendment's words and what it says to change keep a path in a
    /// drive's store, one of a folder that flume knows among them. A token or
    /// a live start's secret is refused there beside it, and a path in any
    /// other field of the event, each by its field and never by its value.
    #[test]
    fn an_amendments_words_may_name_a_path() {
        let token = ["ghp_", "0123456789abcdefghijABCDEFGHIJ012345"].concat();
        let own = "start-secret-7f3a";
        let live = Arc::new(LiveSecrets::default());
        live.hold("one", vec![own.to_string()]);
        let (_, file) = flume_events::v10::SCHEMA
            .files
            .iter()
            .find(|(name, _)| *name == "AmendmentKept")
            .expect("the event's schema");
        let schema: Value = serde_json::from_str(file).expect("a schema is JSON");
        let said = |at: &str, value: &str| {
            let mut args = schema["examples"][0].clone();
            *args.pointer_mut(at).expect("the field") = value.into();
            let mut fields = (DRIVE.fields)();
            fields.folders = vec!["/home/ann".to_string()];
            fields.own = Some(Arc::new(LiveStarts(live.clone())));
            let name = "v10.AmendmentKept";
            weir_resident::check::check(&DRIVE.spoken, &fields, None, "client", None, name, &args)
                .map_err(|unfit| unfit.to_string())
        };
        let path = "read /home/ann/notes.md";
        for at in ["/amendment/words", "/amendment/change"] {
            assert_eq!(said(at, path), Ok(()), "{at}");
            for (secret, named) in [(token.as_str(), at), (own, "a live start")] {
                let refused = said(at, &format!("{path} with {secret}")).expect_err(at);
                assert!(refused.contains(named), "{refused}");
                for held in ["notes.md", secret] {
                    assert!(!refused.contains(held), "{refused}");
                }
            }
        }
        let at = "/amendment/claims/0/claim";
        let refused = said(at, path).expect_err(at);
        assert!(refused.contains(at), "{refused}");
        assert!(!refused.contains("notes.md"), "{refused}");
    }

    /// A long branch with a ticket's number, and a path whose folder has such
    /// a name, are no secret: the events that name them are taken, so a verdict
    /// is recorded and a launch stands. A token of a known issuer is refused in
    /// each of the fields, and a path in each but the path's own.
    #[test]
    fn a_long_name_with_a_number_is_no_secret() {
        let token = ["ghp_", "0123456789abcdefghijABCDEFGHIJ012345"].concat();
        let branch = "feature/PROJ-1234-support-for-the-new-sign-in";
        let record = "/Users/ada/.claude/projects/\
                      -Users-ada--local-share-flume-places-2274b896deda-change--sign-in/1.jsonl";
        let drive = flume_events::v10::SCHEMA.files;
        let host = flume_events::host::v1::SCHEMA.files;
        for (holds, files, version, event, at, value) in [
            (
                DRIVE,
                drive,
                10,
                "SubmissionEnded",
                "/conflicting_submissions/0/branch",
                branch,
            ),
            (DRIVE, drive, 10, "PlaceLaunched", "/base_branch", branch),
            (DRIVE, drive, 10, "PlaceLaunched", "/branch", branch),
            (
                DRIVE,
                drive,
                10,
                "PlaceLaunched",
                "/place_name",
                &branch[8..],
            ),
            (HOST, host, 1, "AgentRecordFound", "/record_path", record),
        ] {
            let (_, file) = files
                .iter()
                .find(|(name, _)| *name == event)
                .expect("the event's schema");
            let schema: Value = serde_json::from_str(file).expect("a schema is JSON");
            let said = |value: &str| {
                let mut args = schema["examples"]
                    .as_array()
                    .expect("the schema's examples")
                    .iter()
                    .find(|example| example.pointer(at).is_some())
                    .expect("an example with the field")
                    .clone();
                *args.pointer_mut(at).expect("the field") = value.into();
                let (fields, name) = ((holds.fields)(), format!("v{version}.{event}"));
                weir_resident::check::check(
                    &holds.spoken,
                    &fields,
                    None,
                    "client",
                    None,
                    &name,
                    &args,
                )
                .map_err(|unfit| unfit.to_string())
            };
            assert_eq!(said(value), Ok(()), "{event} {at}");
            // The refusal names the field, the line and the form, never the
            // token (no-tool-repeats-a-secret-or-a-private-name).
            let secret = format!(
                "holds a secret in its field `{at}`, on line 1: a token with a known opening"
            );
            assert_eq!(said(&token), Err(secret), "{event} {at}");
            if at != "/record_path" {
                let path = format!("holds a path of the computer in its field `{at}`");
                assert_eq!(said("read /home/someone/notes"), Err(path), "{event} {at}");
            }
        }
    }

    /// launch-offers' "One bad offer among good ones": an offer that its
    /// version's schema refuses, which the store's sync brought, is said once
    /// and holds up no other launch; a renewal that is refused moves nothing;
    /// and a good offer of the same launch stands in for the bad one.
    #[test]
    fn an_offer_that_its_schema_refuses_holds_up_no_other() {
        use flume_conformance::engine::world::{Offer, World, HOST_ID, OFFERED_DRIVE};
        kit::run(Setup::default(), |kit| async move {
            let folders = folders(kit.state());
            let live = Arc::<LiveSecrets>::default;
            let drive =
                crate::profiles::drive_store(&folders, OFFERED_DRIVE, None, kit.tasks(), live());
            let drive = Arc::new(drive.await.expect("the drive's store opens"));
            let host = crate::profiles::host_store(&folders, kit.tasks(), live());
            let host = Arc::new(host.await.expect("the computer's own store opens"));
            let opened = Arc::new(crate::resident::Opened::default());
            opened.fill(OFFERED_DRIVE, Ok(drive.clone()));
            opened.fill_host(host);
            kit.tasks()
                .core(move |_| {
                    let world = World::new();
                    world.host.set_attached_drives(&[OFFERED_DRIVE]);
                    world.keep_clone();
                    let states = Arc::new(flume_core::HeldStates::default());
                    let now = flume_seams::Host::now(&*world.host);
                    let offer = |of: &str, minutes: u64| Offer {
                        name: of.into(),
                        work: Some(of.into()),
                        ..Offer::new(&format!("launch-{of}"), 1, now + minutes * 60)
                    };
                    let good = |offer: Offer| offer.event().input().expect("it fits");
                    let bad = |offer: Offer| {
                        let Event::V9LaunchOffered(mut offered) = offer.event() else {
                            panic!("no offer of version 9");
                        };
                        offered.planned_work.as_mut().expect("its work").id = "u-1".into();
                        livestore_schema::EventInput::from(offered)
                    };
                    let look = || {
                        let (mut launched, mut left) = (0, vec![]);
                        for _ in 0..3 {
                            let engine = world.engine().with_drives(opened.clone());
                            let engine = engine.with_held_states(states.clone());
                            let decided = engine.decide_offers(OFFERED_DRIVE, HOST_ID);
                            let decided = decided.expect("the offers are read");
                            assert_eq!(decided.refused, []);
                            assert_eq!(decided.dropped, Vec::<String>::new());
                            launched += decided.launched.len();
                            left = decided.left.into_iter().map(|(of, ..)| of).collect();
                        }
                        (launched, left)
                    };
                    let said = |of: &str| {
                        let lines = world.host.logged.calls();
                        let of = format!("lease 1 of the launch {of} is left");
                        let said = lines.iter().filter(|line| line.contains(&of));
                        said.filter(|line| line.contains("v9.LaunchOffered"))
                            .count()
                    };

                    let first = [
                        good(offer("a", 30)),
                        bad(offer("b", 30)),
                        good(offer("c", 30)),
                    ];
                    drive.brought_as(first.into()).expect("the offers");
                    assert_eq!(look(), (2, vec!["launch-b".to_string()]));
                    assert_eq!(said("launch-b"), 1, "said once");
                    assert_eq!(drive.offer_of("launch-b"), Ok(None));

                    let expiry = |of: &str| {
                        let offer = drive.offer_of(of).expect("the offers are read");
                        offer.and_then(|of| of.expires_at(1).map(str::to_string))
                    };
                    let before = expiry("launch-a");
                    let renewals = vec![bad(offer("a", 40)), bad(offer("a", 50))];
                    drive.brought_as(renewals).expect("the renewals");
                    let left = vec!["launch-b".to_string(), "launch-a".to_string()];
                    assert_eq!(look(), (0, left));
                    assert_eq!((said("launch-a"), said("launch-b")), (1, 1));
                    assert_eq!(expiry("launch-a"), before, "a refused renewal");

                    let mended = vec![good(offer("a", 50)), good(offer("b", 50))];
                    drive.brought_as(mended).expect("the good offers");
                    assert_eq!(look(), (1, vec![]));
                    assert_ne!(expiry("launch-a"), before, "a good renewal");
                    assert_eq!(drive.unread_offers(), Ok(vec![]));
                })
                .await;
        });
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
            facts_refusal: None,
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

    fn folders(state: &Path) -> weir_resident::store::Folders {
        weir_resident::store::Folders {
            data: state.join("data"),
            state: state.to_path_buf(),
        }
    }

    /// The store of `local` in the state folder `state`, on `tasks`.
    async fn local(state: &Path, tasks: &Tasks) -> Arc<LiveStoreDrive> {
        let local = flume_seams::LOCAL_DRIVE;
        let folders = folders(state);
        let drive = crate::profiles::drive_store(&folders, local, None, tasks, Arc::default());
        Arc::new(drive.await.expect("the store opens"))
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
                launch_id: None,
                elaboration: None,
            },
        )
    }

    /// Each example that the schemas `versions` give of their events, with
    /// the event's name.
    fn examples(versions: &[flume_events::Version<'static>]) -> Vec<(String, Value)> {
        let mut examples = vec![];
        for version in versions {
            for (event, file) in version.files {
                let schema: Value = serde_json::from_str(file).expect("a schema is JSON");
                for example in schema["examples"].as_array().into_iter().flatten() {
                    examples.push((format!("v{}.{event}", version.number), example.clone()));
                }
            }
        }
        examples
    }

    fn examples_of(name: &str) -> Vec<Value> {
        use flume_events::{v1, v3, v4};
        let every = examples(&[v1::SCHEMA, v3::SCHEMA, v4::SCHEMA]);
        let of = every.into_iter().filter(|(of, _)| of == name);
        of.map(|(_, example)| example).collect()
    }

    fn event(name: &str, args: Value) -> Event {
        Event::read(name, args).unwrap_or_else(|why| panic!("{name}: {why}"))
    }

    /// What each read of a drive's store gives now, as text.
    fn every_read(drive: &LiveStoreDrive) -> String {
        let places = drive.places().expect("the places");
        let mut of_each = vec![];
        for place in &places {
            let events = drive.events_of(&place.id).expect("the place's events");
            let count = drive.event_count(&place.id).expect("their count");
            assert_eq!(count, events.len() as u64);
            let one = drive.place(&place.id).expect("the place");
            assert_eq!(one.as_ref(), Some(place));
            of_each.push(events);
        }
        format!(
            "{places:#?}\n{of_each:#?}\n{:#?}\n{:#?}\n{:#?}\n{:#?}\n{:#?}\n{:#?}",
            drive.unanswered().expect("the moves"),
            drive.controls().expect("the controls"),
            drive.merge_requests().expect("the requests to merge"),
            drive.offers().expect("the offers"),
            drive.launches(0).expect("the launches and the ends"),
            drive.deliveries(0).expect("the deliveries"),
        )
    }

    /// drive-store-profile's "An ask that the tables show before the log":
    /// the test does not yield between the write to the store's session and
    /// the run's read, so the leader, a task of the same runtime, has not
    /// written the log. It polls each wait once, so no timer can wake one.
    #[test]
    fn an_ask_the_log_takes_after_the_tables_wakes_its_wait() {
        kit::run(Setup::default(), |kit| async move {
            let drive = local(kit.state(), kit.tasks()).await;
            let stop = CancellationToken::new();
            let mut controls = drive.follow_controls(Some("hst-a")).expect("the wait");
            let mut moves = drive.follow_moves().expect("the wait");
            let mut merges = drive.follow_merge_requests().expect("the wait");
            let head = "056c3fe5cfcbc85096f914c1e68d74ea88856225";
            // The tables take a move of a launched place alone.
            let place = numbered(1);
            let mut made = examples_of(MADE).remove(0);
            made["place"] = Value::from(place.id.as_str());
            let asks = [
                launch_of(&place),
                event(ASKED, examples_of(ASKED).remove(0)),
                event(MADE, made),
                flume_seams::merge_requested_event("lch-1", 1, head, "2026-12-27T10:00:00Z"),
            ];
            let upto = head_of(&drive) + asks.len() as i64;
            write_to_the_session(&drive, &asks);

            // The tables woke a run: it marks the asks seen, and its read
            // gives none of them.
            assert_eq!(controls.seen().len(), 1);
            assert_eq!(moves.seen().len(), 1);
            assert_eq!(merges.seen().len(), 1);
            assert_eq!(drive.controls(), Ok(vec![]));

            let mut states = drive.open.log().expect("the log").sync_state();
            let held = states.wait_for(|state| state.local_head.global >= upto);
            held.await.expect("the leader writes them");
            assert_eq!(controls.changed(&stop).now_or_never(), Some(Ok(())));
            assert_eq!(moves.changed(&stop).now_or_never(), Some(Ok(())));
            assert_eq!(merges.changed(&stop).now_or_never(), Some(Ok(())));
            assert_eq!(drive.controls().expect("the controls").len(), 1);

            // Seen where the log holds them, they wake nothing again.
            controls.seen();
            assert_eq!(controls.changed(&stop).now_or_never(), None);
        });
    }

    /// drive-store-profile's "A control that the cloud confirms later": the
    /// fake cloud answers over a real socket, so the test runs on the
    /// system's clock, and polls the wait once, so no timer can wake it.
    #[test]
    fn a_control_the_cloud_confirms_later_wakes_the_wait() {
        const DRIVE_ID: &str = "drv-a";
        let scratch = tempfile::tempdir().expect("a folder");
        let folders = folders(scratch.path());
        std::fs::create_dir_all(&folders.data).expect("the data folder");
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("a runtime");
        runtime.block_on(async {
            let cloud = kit::Cloud::serve().await;
            let token = kit::cloud::TOKEN;
            let stores = &["flume"];
            let attached =
                cloud.attached_drive(scratch.path(), kit::cloud::HOST, DRIVE_ID, stores, token);
            cloud.hold_pushes_of(token);
            let tasks = Tasks::new();
            let attached = Some(attached);
            let drive =
                crate::profiles::drive_store(&folders, DRIVE_ID, attached, &tasks, Arc::default());
            let drive = Arc::new(drive.await.expect("the store opens"));
            let controls = || {
                let reading = drive.clone();
                tasks.core(move |_| reading.controls().expect("the controls").len())
            };
            let stop = CancellationToken::new();
            let mut wait = drive.follow_controls(Some("hst-a")).expect("the wait");
            let upto = head_of(&drive) + 1;
            write_to_the_session(&drive, &[event(ASKED, examples_of(ASKED).remove(0))]);
            let mut states = drive.open.log().expect("the log").sync_state();
            let held = states.wait_for(|state| state.local_head.global >= upto);
            held.await.expect("the leader writes it");
            assert_eq!(wait.seen().len(), 1);
            assert_eq!(controls().await, 0, "the cloud has not confirmed it");

            cloud.let_pushes_go(token);
            let confirmed = states.wait_for(|state| state.upstream_head.global >= upto);
            confirmed.await.expect("the cloud confirms it");
            assert_eq!(wait.changed(&stop).now_or_never(), Some(Ok(())));
            assert_eq!(controls().await, 1);
            drop(states);
            drive.shut().await.expect("the store shuts");
        });
    }

    /// The number of the last event of the store's log.
    fn head_of(drive: &LiveStoreDrive) -> i64 {
        let log = drive.open.log().expect("the log");
        let head = log.sync_state().borrow().local_head;
        head.global
    }

    /// Writes `events` to the store's session, whose tables show them at
    /// once, and waits for no write to the log.
    fn write_to_the_session(drive: &LiveStoreDrive, events: &[Event]) {
        let input = |event: &Event| event.input_by(drive.open.checkers()).expect("its input");
        let inputs = events.iter().map(input).collect();
        kit::brought(&drive.open, inputs).expect("the session takes them");
    }

    /// drive-store-profile's count of what a read costs: the rows of the log,
    /// each once, the events checked, and each copy given out.
    #[test]
    fn the_profile_counts_its_reads() {
        kit::run(Setup::default(), |kit| async move {
            let drive = local(kit.state(), kit.tasks()).await;
            kit.tasks()
                .core(move |_| {
                    let places = [numbered(1), numbered(2)];
                    drive
                        .commit(&places.each_ref().map(launch_of))
                        .expect("the commit");
                    assert_eq!(drive.counts(), ReadCounts::default(), "before a read");
                    assert_eq!(drive.launches(0).expect("the launches").len(), 2);
                    let read = ReadCounts {
                        rows: 2,
                        read_before: 0,
                        checked: 2,
                        given: 2,
                    };
                    assert_eq!(drive.counts(), read);
                    assert_eq!(drive.launches(1).expect("the later launch").len(), 1);
                    assert_eq!(drive.places().expect("the places"), places);
                    let again = ReadCounts { given: 3, ..read };
                    assert_eq!(drive.counts(), again, "reads of the kept events");
                })
                .await;
        });
    }

    /// drive-store-profile's "Reads of a store with no backend" and "The
    /// store opened again": each event of the log is read and checked once
    /// while the store is open, however many places are read and how often.
    #[test]
    fn a_store_is_read_once_while_it_is_open() {
        kit::run(Setup::default(), |kit| async move {
            let tasks = Tasks::new();
            let drive = local(kit.state(), &tasks).await;
            let reading = drive.clone();
            let (count, last) = kit
                .tasks()
                .core(move |_| {
                    let mut events = vec![];
                    for n in 0..20 {
                        let id = format!("019ad3ff-0000-7000-8000-{n:012}");
                        let place = run(numbered(n), &id, &["ended-short", "delivered"]);
                        events.push(launch_of(&place));
                        events.extend(runs_of(&place));
                    }
                    for name in ["v1.LaunchOffered", "v1.LiveControlAsked", "v4.Delivery"] {
                        events.extend(examples_of(name).into_iter().map(|of| event(name, of)));
                    }
                    let taken = reading.commit(&events).expect("the commit");
                    assert_eq!(taken, events.len() as u64);

                    let costs = |of: &LiveStoreDrive| {
                        let counts = of.counts();
                        (counts.rows, counts.checked, counts.read_before)
                    };
                    let fresh = || every_read(&reading.keeping_nothing());
                    assert_eq!(every_read(&reading), fresh(), "the first pass");
                    assert_eq!(costs(&reading), (taken, taken, 0), "each event once");
                    assert_eq!(every_read(&reading), fresh(), "the second pass");
                    assert_eq!(costs(&reading), (taken, taken, 0), "no row again");
                    let mut changed = examples_of("v3.PlacePriorityChanged").remove(0);
                    changed["place"] = numbered(7).id.into();
                    let changed = event("v3.PlacePriorityChanged", changed);
                    assert_eq!(reading.commit(&[changed]), Ok(1));
                    let last = every_read(&reading);
                    assert_eq!(last, fresh(), "the pass after a commit");
                    assert_eq!(costs(&reading), (taken + 1, taken + 1, 0), "the new row");
                    (taken + 1, last)
                })
                .await;
            drive.shut().await.expect("the store shuts");
            let refused = kit.tasks().core(move |_| drive.places()).await;
            assert!(refused.expect_err("a shut store").contains("is shut"));

            let again = local(kit.state(), kit.tasks()).await;
            kit.tasks()
                .core(move |_| {
                    assert_eq!(every_read(&again), last, "the store opened again");
                    let counts = again.counts();
                    assert_eq!((counts.rows, counts.checked), (count, count));
                })
                .await;
        });
    }

    /// The events that the profile gives of each place, and of no place, are
    /// those that the tables hold, in their order.
    fn same_as_the_tables(drive: &LiveStoreDrive) -> BTreeSet<String> {
        let tables = drive.tables().expect("the tables");
        let rows = |sql: &str| tables.rows(sql, &[]).expect("the rows");
        let text = |row: &serde_json::Map<String, Value>, field: &str| {
            row[field].as_str().expect("a text").to_string()
        };
        let held = |row: &serde_json::Map<String, Value>| {
            let args: Value = serde_json::from_str(&text(row, "args")).expect("JSON");
            (text(row, "name"), args)
        };
        let mut of_tables: std::collections::BTreeMap<String, Vec<_>> = Default::default();
        for row in rows(r#"select "place", "name", "args" from "place_events" order by "n""#) {
            of_tables
                .entry(text(&row, "place"))
                .or_default()
                .push(held(&row));
        }
        assert!(!of_tables.is_empty(), "no place");
        let read = |entry: &Entry| {
            let drive = entry.drive().expect("an event").map(Event::args);
            let host = entry.host().expect("an event").map(|event| event.args());
            (
                entry.name.to_string(),
                drive.or(host).expect("its arguments"),
            )
        };
        drive
            .read(|kept| {
                assert_eq!(kept.held(), of_tables.keys().cloned().collect::<Vec<_>>());
                for (place, events) in &of_tables {
                    let of_place: Vec<_> = kept.of_place(place).map(read).collect();
                    assert_eq!(of_place, *events, "the events of {place}");
                }
                Ok(())
            })
            .expect("the reads");
        let names = of_tables.into_values().flatten().map(|(name, _)| name);
        names.collect()
    }

    /// drive-store-profile's "Each event of the definition".
    #[test]
    fn the_kept_events_are_those_of_the_tables() {
        use flume_events::{host, v1, v10, v2, v3, v4, v5, v6, v7, v8, v9};
        // What launches, starts or asks comes before what names it.
        let ordered = |versions: &[flume_events::Version<'static>]| {
            let mut every = examples(versions);
            let first = ["Launched", "Registered", "Started", "Asked"];
            every.sort_by_key(|(name, _)| {
                let at = first.iter().position(|end| name.ends_with(end));
                at.unwrap_or(first.len())
            });
            every
        };
        let mut drives = ordered(&[
            v1::SCHEMA,
            v2::SCHEMA,
            v3::SCHEMA,
            v4::SCHEMA,
            v5::SCHEMA,
            v6::SCHEMA,
            v7::SCHEMA,
            v8::SCHEMA,
            v9::SCHEMA,
            v10::SCHEMA,
        ]);
        let hosts = ordered(&[host::v1::SCHEMA]);
        // An end of version 2 names the run that a start of version 1 begins.
        let run = examples_of("v1.StageStarted")[0]["run_id"].clone();
        for (name, example) in &mut drives {
            if name == "v2.StageEnded" {
                example["run_id"] = run.clone();
            }
        }
        kit::run(Setup::default(), |kit| async move {
            let drive = local(kit.state(), kit.tasks()).await;
            let folders = folders(kit.state());
            let host = crate::profiles::host_store(&folders, kit.tasks(), Arc::default());
            let host = host.await.expect("the computer's own store opens");
            kit.tasks()
                .core(move |_| {
                    let events = drives.into_iter().map(|(name, of)| event(&name, of));
                    drive
                        .brought(&events.collect::<Vec<_>>())
                        .expect("the events");
                    let names = same_as_the_tables(&drive);
                    for name in ["v1.StageEnded", "v2.StageEnded", "v1.LiveControlAnswered"] {
                        assert!(names.contains(name), "no place holds a {name}");
                    }

                    let inputs = hosts.into_iter().map(|(name, of)| {
                        let read = host::Event::read(&name, of).expect("an event");
                        read.input().expect("its input")
                    });
                    host.brought_as(inputs.collect()).expect("the events");
                    same_as_the_tables(&host);
                    let tables = host.tables().expect("the tables");
                    let own = tables
                        .rows(r#"select "name" from "own_events" order by "n""#, &[])
                        .expect("the rows");
                    let own: Vec<_> = own.iter().map(|row| row["name"].as_str()).collect();
                    let records = host.own_records(0).expect("the records");
                    let read: Vec<_> = records.iter().map(|(_, of)| Some(of.name())).collect();
                    assert_eq!(read, own);
                    assert!(!own.is_empty(), "no event of no place");
                })
                .await;
        });
    }

    /// drive-store-profile's "Another computer's event comes first": each
    /// read equals a read from nothing while the cloud holds our event, once
    /// another computer's stands before it, and once ours is confirmed. The
    /// fake cloud answers over a real socket, so the test runs on the
    /// system's clock.
    #[test]
    fn a_read_with_a_cloud_gives_what_a_read_from_nothing_gives() {
        const WAITS: Duration = Duration::from_secs(60);
        const DRIVE_ID: &str = "drv-a";
        let scratch = tempfile::tempdir().expect("a folder");
        let folders = folders(scratch.path());
        std::fs::create_dir_all(&folders.data).expect("the data folder");
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("a runtime");
        runtime.block_on(async {
            let cloud = kit::Cloud::serve().await;
            let token = kit::cloud::TOKEN;
            let stores = &["flume"];
            let attached =
                cloud.attached_drive(scratch.path(), kit::cloud::HOST, DRIVE_ID, stores, token);
            cloud.hold_pushes_of(token);
            let tasks = Tasks::new();
            let drive = crate::profiles::drive_store(
                &folders,
                DRIVE_ID,
                Some(attached),
                &tasks,
                Arc::default(),
            );
            let drive = Arc::new(drive.await.expect("the store opens"));

            // The priorities that the events of the place give in their
            // order, and the number up to which the profile keeps them.
            let place = numbered(1);
            let read = || {
                let (reading, id) = (drive.clone(), place.id.clone());
                tasks.core(move |_| {
                    let priority = |entry: &Entry| match entry.drive() {
                        Ok(Some(Event::PlacePriorityChanged(of))) => Some(of.priority),
                        _ => None,
                    };
                    let read = |kept: &mut Kept| {
                        let given = kept.of_place(&id).filter_map(priority);
                        Ok((given.collect::<Vec<_>>(), kept.upto()))
                    };
                    reading.read(read).expect("the events")
                })
            };
            let (reads_of, on) = (&drive, &tasks);
            let until = |wanted: (Vec<i64>, i64)| async move {
                let reads = async {
                    while read().await != wanted {
                        tokio::time::sleep(Duration::from_millis(20)).await;
                    }
                };
                let came = tokio::time::timeout(WAITS, reads).await;
                came.unwrap_or_else(|_| panic!("the store never came to {wanted:?}"));
                // The cloud sends nothing more until the test has it do so.
                let reading = reads_of.clone();
                let reads = on
                    .core(move |_| (every_read(&reading), every_read(&reading.keeping_nothing())));
                let (kept, anew) = reads.await;
                assert_eq!(kept, anew);
            };
            let changed = |priority: i64| {
                let mut changed = examples_of("v3.PlacePriorityChanged").remove(0);
                changed["place"] = place.id.clone().into();
                changed["priority"] = priority.into();
                event("v3.PlacePriorityChanged", changed)
            };

            let launch = launch_of(&place);
            cloud.write(launch.name(), launch.args());
            until((vec![], 1)).await;
            let (committing, ours) = (drive.clone(), changed(9));
            let taken = tasks.core(move |_| committing.commit(&[ours])).await;
            assert_eq!(taken, Ok(1));
            until((vec![9], 1)).await;
            let theirs = changed(4);
            cloud.write(theirs.name(), theirs.args());
            until((vec![4, 9], 2)).await;
            cloud.let_pushes_go(token);
            until((vec![4, 9], 3)).await;
            drive.shut().await.expect("the store shuts");
        });
    }
}
