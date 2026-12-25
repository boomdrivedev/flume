//! The places of a test's stores, beside the fake of the store seam: a
//! scenario reads each place, and each of the computer's own documents, as
//! its events make it, puts one as acts would leave it, and runs another act
//! just before a write.
//!
//! flume-core's own tests take this file by its path, since no crate that
//! its tests build may depend on it.

use flume_core::{HeldStates, Joined, Writes};
use flume_fakes::{FakeDriveStores, FakeHost, FakeStore};
use flume_seams::*;
use std::sync::{Arc, Mutex};

pub struct Kept {
    pub files: Arc<FakeStore>,
    drives: Arc<FakeDriveStores>,
    host: Arc<FakeHost>,
    states: Mutex<Arc<HeldStates>>,
}

impl std::ops::Deref for Kept {
    type Target = FakeStore;

    fn deref(&self) -> &FakeStore {
        &self.files
    }
}

impl Kept {
    pub fn new(files: FakeStore, drives: Arc<FakeDriveStores>, host: Arc<FakeHost>) -> Kept {
        Kept {
            files: Arc::new(files),
            drives,
            host,
            states: Mutex::default(),
        }
    }

    /// The one memory of the places, which every engine of the test shares
    /// as flume host gives it to the engines that it builds.
    pub fn states(&self) -> Arc<HeldStates> {
        let states = self.states.lock();
        states.unwrap_or_else(|held| held.into_inner()).clone()
    }

    /// Lets go of that memory, as a restart of flume host does.
    pub fn restart(&self) {
        let states = self.states.lock();
        *states.unwrap_or_else(|held| held.into_inner()) = Arc::default();
    }

    fn joined(&self) -> Joined {
        let standing = Arc::new(|_: &Kind, _: &ChartHeld| None);
        let host = self.host.clone();
        let clock = Arc::new(move || (host.now(), "put".to_string(), host.login("HOME")));
        Joined::new(self.files.clone(), self.drives.clone(), standing, clock)
            .with_states(self.states())
    }

    fn writes(&self) -> Writes {
        let random = self.host.secret().0;
        Writes {
            now: self.host.now(),
            cause: "put".into(),
            random,
            known: Default::default(),
            with: vec![],
        }
    }

    pub fn versioned(&self, place: &PlaceId) -> Option<Versioned> {
        self.joined().read(place).map(|read| Versioned {
            version: read.version,
            state: read.state.into_owned(),
        })
    }

    pub fn read(&self, place: &PlaceId) -> Option<Versioned> {
        self.versioned(place)
    }

    pub fn held(&self, place: &PlaceId) -> Option<HeldState> {
        self.versioned(place).map(|read| read.state)
    }

    /// How many events the stores hold, of every drive and of the computer.
    pub fn events(&self) -> usize {
        let stores = self.drives.open_stores().into_iter();
        let drives: usize = stores.map(|(_, store)| store.events().len()).sum();
        drives + self.drives.host().records().len()
    }

    /// Every place with its version, in order of the places.
    pub fn every_versioned(&self) -> Vec<Versioned> {
        let every = self.joined().read_every().into_iter();
        every
            .map(|read| Versioned {
                version: read.version,
                state: read.state.into_owned(),
            })
            .collect()
    }

    pub fn places(&self) -> Vec<PlaceId> {
        let every = self.every_versioned().into_iter();
        every.map(|read| read.state.place.id).collect()
    }

    /// Writes the events that make `held` stand at `place`.
    pub fn put(&self, place: &PlaceId, held: HeldState) {
        assert_eq!(*place, held.place.id, "a place is put at its own path");
        if let Err(why) = self.joined().put(&held, self.writes()) {
            panic!("the place {place} could not be put: {why}");
        }
    }

    /// Why no events make `held` of the place, none where they do and stand
    /// written.
    pub fn refusal(&self, held: &HeldState) -> Option<String> {
        self.joined().put(held, self.writes()).err()
    }

    /// Puts the place as `change` leaves it, by events after those that it
    /// has.
    pub fn change(&self, place: &PlaceId, change: impl FnOnce(&mut HeldState)) {
        let mut held = self.held(place).expect("the place stands");
        change(&mut held);
        self.put(place, held);
    }

    /// Puts the place as `change` leaves it with a history of its own: the
    /// events that it had go, for a state that no act leads to from there.
    pub fn again(&self, place: &PlaceId, change: impl FnOnce(&mut HeldState)) {
        let mut held = self.held(place).expect("the place stands");
        change(&mut held);
        let id = self.joined().id_of(place).expect("the place stands");
        self.drives.forget(&id);
        // The engines of the test share one memory of the places: this read
        // lets go of the place that no store holds.
        self.joined().read_every();
        self.put(place, held);
    }

    /// Writes `next` where the place stands at the version `at`, or removes
    /// the place where it is none.
    pub fn write(&self, place: &PlaceId, at: Option<u64>, next: Option<&HeldState>) -> Written {
        let (joined, writes) = (self.joined(), self.writes());
        let stands = joined.read(place).map(|read| read.version);
        if stands != at {
            return Written::Moved;
        }
        let written = match (at, next) {
            (_, None) => joined
                .remove(place, None, writes)
                .map(|()| Written::Written {
                    version: at.unwrap_or_default() + 1,
                }),
            (Some(at), Some(next)) => joined.write_state(place, at, next, writes),
            (None, Some(next)) => joined
                .launch(next, None, writes)
                .map(|version| Written::Written { version }),
        };
        written.unwrap_or_else(|why| panic!("the place {place} could not be written: {why}"))
    }

    /// `act` runs once, just before the next write of a place is decided.
    pub fn before_next_write(&self, act: impl FnOnce() + Send + 'static) {
        self.drives.before_next_write(act);
    }

    /// `act` runs once, inside the next read of every place, after it listed
    /// the places and before it reads each.
    pub fn during_next_read_every(&self, act: impl FnOnce() + Send + 'static) {
        self.drives.host().after_next_registered(act);
    }

    /// `act` runs once, inside the first read of a place that `holds` is true
    /// of, before that read answers, so the reader goes on with a state that
    /// `act` has made old.
    pub fn after_read_of(
        &self,
        holds: impl Fn(&HeldState) -> bool + Send + 'static,
        act: impl FnOnce() + Send + 'static,
    ) {
        let (joined, mut act) = (self.joined(), Some(act));
        self.drives.local().after_each_events(move || {
            let met = joined.read_every().iter().any(|read| holds(&read.state));
            if let Some(act) = act.take_if(|_| met) {
                act();
            }
            met
        });
    }

    /// The computer's own document under `key` with its version, as the
    /// engines of the test read it.
    pub fn read_host(&self, key: &HostKey) -> Option<HostVersioned> {
        let read = self.joined().read_host_or_why(key);
        read.unwrap_or_else(|why| panic!("{key} could not be read: {why}"))
    }

    /// The computer's own document under `key`.
    pub fn host_document(&self, key: &HostKey) -> Option<HostDocument> {
        self.read_host(key).map(|read| read.document)
    }

    /// Writes the events that make `next` of the document under `key`, where
    /// it stands at the version `at`.
    pub fn write_host(
        &self,
        key: &HostKey,
        at: Option<u64>,
        next: Option<&HostDocument>,
    ) -> Written {
        let written = self.joined().write_host_or_why(key, at, next);
        written.unwrap_or_else(|why| panic!("{key} could not be written: {why}"))
    }

    /// Writes the events that make `document` stand under `key`.
    pub fn put_host(&self, key: &HostKey, document: HostDocument) {
        let at = self.read_host(key).map(|read| read.version);
        let written = self.write_host(key, at, Some(&document));
        assert!(
            matches!(written, Written::Written { .. }),
            "{key} moved while it was put"
        );
    }

    fn id_of(&self, place: &PlaceId) -> String {
        let id = self.joined().id_of(place);
        id.unwrap_or_else(|| panic!("no place {place} stands"))
    }

    /// The next write of `place` is refused, once, with nothing written.
    pub fn refuse_next_write_of(&self, place: &PlaceId) {
        self.drives
            .refuse_place_once(&self.id_of(place), "refused by the test");
    }

    /// Every write of `place` is refused while `refuses`.
    pub fn refuse_writes_of(&self, place: &PlaceId, refuses: bool) {
        let words = refuses.then_some("refused by the test");
        self.drives.refuse_place(&self.id_of(place), words);
    }

    /// Every text that the test's stores hold: the files, the events of each
    /// drive and those of the host's own store.
    pub fn every_text(&self) -> Vec<String> {
        let mut texts = self.files.every_text();
        for (_, store) in self.drives.open_stores() {
            texts.extend(store.events().iter().map(|event| event.args().to_string()));
        }
        let records = self.drives.host().records();
        texts.extend(records.iter().map(|record| record.args().to_string()));
        texts
    }
}

impl Store for Kept {
    fn remove(&self, place: &PlaceId) {
        self.files.remove(place);
    }

    fn folder(&self, place: &PlaceId) -> String {
        self.files.folder(place)
    }

    fn made(&self, place: &PlaceId) -> Vec<String> {
        self.files.made(place)
    }

    fn write_file(&self, place: &PlaceId, path: &str, text: &str) -> Result<(), String> {
        self.files.write_file(place, path, text)
    }

    fn create_file(
        &self,
        place: &PlaceId,
        path: &str,
        text: &str,
    ) -> Result<Option<String>, String> {
        self.files.create_file(place, path, text)
    }

    fn read_file(&self, place: &PlaceId, path: &str) -> Option<String> {
        self.files.read_file(place, path)
    }

    fn file_stands(&self, place: &PlaceId, path: &str) -> bool {
        self.files.file_stands(place, path)
    }
}
