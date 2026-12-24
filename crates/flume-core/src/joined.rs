//! The store the core reads through: the store seam's profile, which holds
//! each place's document, joined with flume's store of the place's drive,
//! which holds each place's launch, its end, each run of its stages and
//! each end of a run. A read of a place fills each fact its document lacks
//! from the store's place by the document's trace, in the store of the
//! drive the document names, so the core reads every place whole, and
//! no fact lives in both. It is no profile of the store seam: the document
//! the seam reads gives no held state until it is joined here
//! (each-event-of-a-place-holds-its-own-facts,
//! each-place-is-a-state-machine-built-from-its-events,
//! a-read-document-gives-no-fact-of-flumes-store-before-its-join).

use flume_seams::*;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// The store seam's profile and the core's drive stores, read as one
/// store.
pub struct Joined {
    store: Arc<dyn Store>,
    drives: Arc<dyn DriveStores>,
    kept: Arc<HeldStates>,
}

/// A held state as a join gives it, shared with every other reader of it.
/// A clone copies nothing. A change copies the state first where another
/// reader or [`HeldStates`] shares it, so what they hold stays as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SharedState(Arc<HeldState>);

impl SharedState {
    /// The state as the reader's own.
    pub fn into_owned(self) -> HeldState {
        Arc::unwrap_or_clone(self.0)
    }
}

impl From<HeldState> for SharedState {
    fn from(state: HeldState) -> SharedState {
        SharedState(Arc::new(state))
    }
}

impl Deref for SharedState {
    type Target = HeldState;

    fn deref(&self) -> &HeldState {
        &self.0
    }
}

impl DerefMut for SharedState {
    fn deref_mut(&mut self) -> &mut HeldState {
        Arc::make_mut(&mut self.0)
    }
}

impl AsRef<HeldState> for SharedState {
    fn as_ref(&self) -> &HeldState {
        self
    }
}

/// A place's held state as [`Joined`] reads it, with the version its
/// document was read at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    pub version: u64,
    pub state: SharedState,
}

/// The held state each join last gave, by its place's drive and trace,
/// with the document and the filling it was joined from: flume host's one
/// memory, which it gives every engine it builds, or an engine's own. A
/// join whose document is the one kept and whose filling equals the one
/// kept gives the kept state. The filling is read from flume's store at
/// each read, so no fact of the store is older than the read. A join that
/// gives no state is not kept
/// (a-read-document-gives-no-fact-of-flumes-store-before-its-join).
#[derive(Default)]
pub struct HeldStates {
    kept: Mutex<BTreeMap<String, BTreeMap<String, KeptState>>>,
}

struct KeptState {
    document: HeldDocument,
    filling: Filling,
    state: SharedState,
}

impl HeldStates {
    fn lock(&self) -> MutexGuard<'_, BTreeMap<String, BTreeMap<String, KeptState>>> {
        self.kept.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// `document`, the one of `trace` in `drive`, joined with `filling`:
    /// the kept state where it was joined from both, and otherwise a state
    /// joined now and kept. None where the join gives none.
    fn joined(
        &self,
        document: &HeldDocument,
        trace: &str,
        filling: Filling,
    ) -> Option<SharedState> {
        let drive = document.drive();
        if let Some(kept) = self.lock().get(drive).and_then(|kept| kept.get(trace)) {
            if kept.document.is_shared_with(document) && kept.filling == filling {
                return Some(kept.state.clone());
            }
        }
        let state = SharedState::from(document.joined(&filling).ok()?);
        self.lock().entry(drive.to_string()).or_default().insert(
            trace.to_string(),
            KeptState {
                document: document.clone(),
                filling,
                state: state.clone(),
            },
        );
        Some(state)
    }

    /// Lets go of each state whose document is not among `documents`, a
    /// reading of every place.
    fn keep_only(&self, documents: &[HeldRead]) {
        let standing: BTreeSet<(&str, &str)> = documents
            .iter()
            .filter_map(|read| Some((read.document.drive(), read.document.trace()?)))
            .collect();
        self.lock().retain(|drive, kept| {
            kept.retain(|trace, _| standing.contains(&(drive.as_str(), trace.as_str())));
            !kept.is_empty()
        });
    }
}

impl Joined {
    /// The documents of `store` joined with the places of each store of
    /// `drives`, each document with the store of its own drive.
    pub fn new(store: Arc<dyn Store>, drives: Arc<dyn DriveStores>) -> Joined {
        Joined {
            store,
            drives,
            kept: Arc::default(),
        }
    }

    /// The same join keeping the states it gives in `kept`.
    pub fn with_states(self, kept: Arc<HeldStates>) -> Joined {
        Joined { kept, ..self }
    }

    /// The same documents joined with the stores of `drives`.
    pub fn with_drives(&self, drives: Arc<dyn DriveStores>) -> Joined {
        Joined {
            store: self.store.clone(),
            drives,
            kept: self.kept.clone(),
        }
    }

    /// Every place's document, the states kept of others let go.
    fn documents(&self) -> Vec<HeldRead> {
        let documents = self.store.read_every();
        self.kept.keep_only(&documents);
        documents
    }
}

/// One reading of every place: each held state, as [`Joined::read_every`]
/// joins them, and each drive a document names, one whose store could not
/// be read among them.
pub(crate) struct EveryPlace {
    pub held: Vec<SharedState>,
    pub drives: BTreeSet<String>,
}

/// Why a place's work is over, as its end in the store gives it; none for
/// an end that made no place, or a landing with no commit.
fn over_of(ended: &EndedFacts) -> Option<Over> {
    match ended.outcome.as_str() {
        "landed" => Some(Over::Landed {
            commit: Revision::new(ended.commit.as_deref()?),
        }),
        "dropped" => Some(Over::Dropped),
        "done" => Some(Over::Done),
        _ => None,
    }
}

/// What `place`, the store's place of a document, fills the document
/// with: its launch, why its work is over, each stage's count of runs, and
/// each of `ends`, the document's ends of runs, paired in order with the
/// next end of the store's run of its stage and start, its state from the
/// end's outcome and its time from `ended_at`. None where an end of the
/// document has no end of the store's to pair, or a time cannot be read.
fn filling(place: &PlaceFacts, ends: &[RunEndRead]) -> Option<Filling> {
    let launch = &place.launch;
    let mut taken: BTreeMap<(&str, u32), usize> = BTreeMap::new();
    let ends = ends
        .iter()
        .map(|end| {
            let next = taken.entry((&end.stage, end.start)).or_default();
            let ended = place
                .run(&end.stage, i64::from(end.start))?
                .ends
                .get(*next)?;
            *next += 1;
            Some((
                StageState::of_outcome(&ended.outcome)?,
                rfc3339_read(&ended.ended_at)?,
            ))
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Filling {
        name: launch.name.clone(),
        branch: launch.branch.clone(),
        base: launch.base.clone(),
        repository: launch.repository.clone(),
        kind: launch.kind.clone(),
        launched_at: rfc3339_read(&launch.launched_at)?,
        over: place.ended.as_ref().and_then(over_of),
        runs: place
            .stages
            .iter()
            .map(|stage| {
                (
                    stage.name.clone(),
                    u32::try_from(stage.runs.len()).unwrap_or(u32::MAX),
                )
            })
            .collect(),
        ends,
    })
}

/// The document `read` joined with `place`, the store's place of its
/// trace, as a held state with the version it was read at: the facts its
/// launch, its end, its stages' runs and their ends give. None where an
/// end of a run the document holds has no end of the store's to pair, or
/// the document's work is over and the store holds no end of the place
/// that a place's work can be over by.
fn joined(read: &HeldRead, place: &PlaceFacts, kept: &HeldStates) -> Option<Read> {
    let filling = filling(place, &read.document.run_ends())?;
    Some(Read {
        version: read.version,
        state: kept.joined(&read.document, read.document.trace()?, filling)?,
    })
}

/// Each drive that one of `documents` names.
fn drives_of(documents: &[HeldRead]) -> BTreeSet<String> {
    documents
        .iter()
        .map(|read| read.document.drive().to_string())
        .collect()
}

/// Each of `documents` of a drive that `stores` holds, joined with the
/// place of its trace among that drive's places.
fn joined_every(
    documents: &[HeldRead],
    stores: &BTreeMap<String, Vec<PlaceFacts>>,
    kept: &HeldStates,
) -> Vec<Read> {
    let by_id: BTreeMap<&str, BTreeMap<&str, &PlaceFacts>> = stores
        .iter()
        .map(|(drive, places)| {
            let places = places
                .iter()
                .map(|place| (place.id.as_str(), place))
                .collect();
            (drive.as_str(), places)
        })
        .collect();
    documents
        .iter()
        .filter_map(|read| {
            let places = by_id.get(read.document.drive())?;
            let place = *places.get(read.document.trace()?)?;
            joined(read, place, kept)
        })
        .collect()
}

impl Joined {
    /// The place's document joined with the place of its trace in the
    /// store of the drive the document names; none for a document with no
    /// trace, one whose place the store holds no launch of, an over one
    /// whose place the store holds no end of, one holding an end of a run
    /// the store holds no end of, or while the store cannot be read.
    pub fn read(&self, place: &PlaceId) -> Option<Read> {
        let read = self.store.read(place)?;
        let drive = self.drives.store(read.document.drive());
        let facts = drive.place(read.document.trace()?).ok()??;
        joined(&read, &facts, &self.kept)
    }

    /// Every place's document joined with the places of the store of its
    /// own drive, each drive's store read once, for those places alone; none
    /// of a drive whose store cannot be read.
    pub fn read_every(&self) -> Vec<Read> {
        self.join_every(&self.documents())
    }

    /// Every place's held state and each drive a document names, from one
    /// read of the documents and of each drive's store.
    pub(crate) fn every_place(&self) -> EveryPlace {
        let documents = self.documents();
        EveryPlace {
            drives: drives_of(&documents),
            held: self
                .join_every(&documents)
                .into_iter()
                .map(|read| read.state)
                .collect(),
        }
    }

    /// Each of `documents` joined with the place of its trace. Each drive's
    /// store is read once, for the places of these documents alone: a store
    /// keeps every place that ended, and most have no document.
    fn join_every(&self, documents: &[HeldRead]) -> Vec<Read> {
        let mut asked: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
        for read in documents {
            if let Some(trace) = read.document.trace() {
                asked
                    .entry(read.document.drive())
                    .or_default()
                    .insert(trace.to_string());
            }
        }
        let stores = asked
            .into_iter()
            .filter_map(|(drive, traces)| {
                let places = self.drives.store(drive).places_of(&traces).ok()?;
                Some((drive.to_string(), places))
            })
            .collect();
        joined_every(documents, &stores, &self.kept)
    }

    /// Each drive that a place's document names, in order of its id.
    pub fn drives(&self) -> BTreeSet<String> {
        drives_of(&self.store.read_every())
    }

    /// Every document of a drive that `stores` holds, joined with the
    /// places `stores` gives for its drive, as one read of each store gave
    /// them; none of a document of another drive. A run that reads each
    /// store once reads every place through it.
    pub fn read_every_in(&self, stores: &BTreeMap<String, Vec<PlaceFacts>>) -> Vec<Read> {
        joined_every(&self.documents(), stores, &self.kept)
    }

    /// The place's next held state, written by the profile as its
    /// document. The write is all or nothing. It takes only while the
    /// document still stands at the version `at`, or, when `at` is none,
    /// only while the place has no document.
    pub fn write(&self, place: &PlaceId, at: Option<u64>, next: Option<&HeldState>) -> Written {
        self.store.write(place, at, next)
    }

    pub fn folder(&self, place: &PlaceId) -> String {
        self.store.folder(place)
    }

    pub fn made(&self, place: &PlaceId) -> Vec<String> {
        self.store.made(place)
    }

    pub fn write_file(&self, place: &PlaceId, path: &str, text: &str) -> Result<(), String> {
        self.store.write_file(place, path, text)
    }

    /// A file of the place's own folder written once: none once written,
    /// and the text that stands where a file does, writing nothing.
    pub fn create_file(
        &self,
        place: &PlaceId,
        path: &str,
        text: &str,
    ) -> Result<Option<String>, String> {
        self.store.create_file(place, path, text)
    }

    /// A file of the place's own folder as it stands, none where it is
    /// absent or outside the folder.
    pub fn read_file(&self, place: &PlaceId, path: &str) -> Option<String> {
        self.store.read_file(place, path)
    }

    pub fn read_host(&self, key: &HostKey) -> Option<HostVersioned> {
        self.store.read_host(key)
    }

    pub fn write_host(
        &self,
        key: &HostKey,
        at: Option<u64>,
        next: Option<&HostDocument>,
    ) -> Written {
        self.store.write_host(key, at, next)
    }
}

#[cfg(test)]
#[path = "tests/joined.rs"]
mod tests;
