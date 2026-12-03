//! The store the core reads through: the store seam's profile, which holds
//! each place's document, joined with flume's store, which holds each
//! place's launch and its end. A read of a place fills each blank its
//! document holds from the store's place by the document's trace, so the
//! core reads every place whole, and no fact lives in both
//! (each-event-of-a-place-holds-its-own-facts,
//! each-place-is-a-state-machine-built-from-its-events).

use flume_seams::*;
use std::collections::BTreeMap;
use std::sync::Arc;

/// The store seam's profile and the core's drive store, read as one store.
pub struct Joined {
    store: Arc<dyn Store>,
    drive: Arc<dyn DriveStore>,
}

impl Joined {
    /// The documents of `store` joined with the places of `drive`.
    pub fn new(store: Arc<dyn Store>, drive: Arc<dyn DriveStore>) -> Joined {
        Joined { store, drive }
    }
}

/// Why a place's work is over, as its end in the store gives it; none for
/// an end that made no place, or a landing with no commit.
fn over_of(ended: &EndedFacts) -> Option<Over> {
    match ended.word.as_str() {
        "landed" => Some(Over::Landed {
            commit: Revision::new(ended.commit.as_deref()?),
        }),
        "dropped" => Some(Over::Dropped),
        "done" => Some(Over::Done),
        _ => None,
    }
}

/// The document `read` joined with `place`, the store's place of its
/// trace: the place's name, branch, base and repository from its launch,
/// the spelling of its kind's identity where the document says where the
/// kind came from, its launch's time, and why its work is over from its
/// end. None where the document's phase is over, gone or tidied and the
/// store holds no end of the place that a place's work can be over by.
fn joined(mut read: Versioned, place: &PlaceFacts) -> Option<Versioned> {
    let state = &mut read.state;
    let launch = &place.launch;
    state.place.name.clone_from(&launch.name);
    state.place.branch.clone_from(&launch.branch);
    state.place.base.clone_from(&launch.base);
    state.place.address.clone_from(&launch.repository);
    if let Some(from) = &mut state.place.kind_from {
        from.identity.spelled.clone_from(&launch.kind);
    }
    if let Some(trace) = &mut state.trace {
        trace.from = rfc3339_read(&launch.at)?;
    }
    match &mut state.phase {
        Phase::Over { over, .. } | Phase::Gone { over, .. } | Phase::Tidied { over, .. } => {
            *over = over_of(place.ended.as_ref()?)?;
        }
        Phase::Making { .. } | Phase::Live => {}
    }
    Some(read)
}

/// The id in flume's store of the place a document is of: its trace's.
fn id_of(read: &Versioned) -> Option<&str> {
    read.state.trace.as_ref().map(|trace| trace.trace.as_str())
}

impl Store for Joined {
    /// The place's document joined with the store's place of its trace;
    /// none for a document with no trace, one whose place the store holds
    /// no launch of, an over one whose place the store holds no end of, or
    /// while the store cannot be read.
    fn read(&self, place: &PlaceId) -> Option<Versioned> {
        let read = self.store.read(place)?;
        let facts = self.drive.place(id_of(&read)?).ok()??;
        joined(read, &facts)
    }

    /// Every place's document joined with the store's places, read once;
    /// none while the store cannot be read.
    fn read_every(&self) -> Vec<Versioned> {
        let Ok(places) = self.drive.places() else {
            return vec![];
        };
        let places: BTreeMap<&str, &PlaceFacts> = places
            .iter()
            .map(|place| (place.id.as_str(), place))
            .collect();
        self.store
            .read_every()
            .into_iter()
            .filter_map(|read| {
                let place = places.get(id_of(&read)?)?;
                joined(read, place)
            })
            .collect()
    }

    fn write(&self, place: &PlaceId, at: Option<u64>, next: Option<&HeldState>) -> Written {
        self.store.write(place, at, next)
    }

    fn folder(&self, place: &PlaceId) -> String {
        self.store.folder(place)
    }

    fn made(&self, place: &PlaceId) -> Vec<String> {
        self.store.made(place)
    }

    fn write_file(&self, place: &PlaceId, path: &str, text: &str) -> Result<(), String> {
        self.store.write_file(place, path, text)
    }

    fn read_host(&self, key: &HostKey) -> Option<HostVersioned> {
        self.store.read_host(key)
    }

    fn host_version(&self, key: &HostKey) -> Option<u64> {
        self.store.host_version(key)
    }

    fn write_host(&self, key: &HostKey, at: Option<u64>, next: Option<&HostDocument>) -> Written {
        self.store.write_host(key, at, next)
    }
}

#[cfg(test)]
#[path = "tests/joined.rs"]
mod tests;
