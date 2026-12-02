//! flume host as the world runs it, in one thread: each act asked of the
//! core in its place's task, then each item flume host's tasks take after
//! it, in the order they take them, until none is left. An item is work
//! another place's act sent to a place's task, the reaction to a change of
//! a place's events, or a side effect a reaction left open, run beside its
//! place's task and concluded in it. The core has one way to run; the world
//! drives it as flume host does
//! (each-place-is-a-state-machine-built-from-its-events,
//! `a-tool-has-no-mode-that-only-its-tests-use`).

use flume_core::{Answer, Answering, Asked, Engine, Request, Retry, WaitFor};
use flume_fakes::FakeDriveStore;
use flume_seams::DriveStore;
use flume_seams::*;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};

/// How many items the world's flume host takes after one act at most,
/// before it says it never came to rest.
const ITEMS: usize = 300;

/// Builds an engine over the world's fakes, as flume host builds one for
/// each call: its acts on another place sent to that place's task.
pub type Build = Arc<dyn Fn(Arc<Tasks>) -> Engine + Send + Sync>;

/// The core `engine` as the world's flume host drives it, each call on an
/// engine of its own over the same seams, over the changes of flume's store
/// `feed`.
pub fn driven(engine: Engine, feed: Arc<dyn Feed>) -> Driven {
    let base = Arc::new(engine);
    let build: Build = Arc::new(move |tasks| base.again().with_elsewhere(tasks));
    Host::new(build, feed).driven()
}

/// The core as the world's flume host drives it, for a test that builds
/// its engine over its own seams: each call on an engine of its own over
/// the same seams, the changes read from the engine's drive store.
pub trait Driving {
    fn driven(self) -> Driven;
}

impl Driving for Engine {
    fn driven(self) -> Driven {
        let feed: Arc<dyn Feed> = Arc::new(Events::new(self.drive().clone()));
        driven(self, feed)
    }
}

/// The changes of flume's store the host reacts to, as the store's
/// subscription gives them.
pub trait Feed: Send + Sync {
    /// How many events the store took, and each place, by its id, that an
    /// event taken after the first `seen` names.
    fn changed_since(&self, seen: usize) -> (usize, Vec<String>);
    /// The last of the events the store took, named for a failure's words.
    fn last_named(&self, count: usize) -> Vec<String>;
}

impl Feed for FakeDriveStore {
    fn changed_since(&self, seen: usize) -> (usize, Vec<String>) {
        FakeDriveStore::changed_since(self, seen)
    }

    fn last_named(&self, count: usize) -> Vec<String> {
        self.names_since(self.count().saturating_sub(count))
    }
}

/// The changes of any drive store, read from each place's events: what a
/// profile's own subscription gives, for a store that is no fake.
pub struct Events {
    drive: Arc<dyn DriveStore>,
    /// Each place's count of events, as last read.
    seen: Mutex<std::collections::BTreeMap<String, usize>>,
}

impl Events {
    /// The changes of `drive`.
    pub fn new(drive: Arc<dyn DriveStore>) -> Events {
        Events {
            drive,
            seen: Mutex::default(),
        }
    }

    /// Each place's id and how many events of it the store holds, removed
    /// places among them by the ids `known` names.
    fn counts(&self, known: &[String]) -> Vec<(String, usize)> {
        let mut ids: Vec<String> = self
            .drive
            .places()
            .unwrap_or_default()
            .iter()
            .filter_map(|held| held.store_id().map(str::to_string))
            .collect();
        for id in known {
            if !ids.contains(id) {
                ids.push(id.clone());
            }
        }
        ids.into_iter()
            .map(|id| {
                let n = self
                    .drive
                    .events(&id)
                    .map(|events| events.len())
                    .unwrap_or(0);
                (id, n)
            })
            .collect()
    }
}

impl Feed for Events {
    fn changed_since(&self, _: usize) -> (usize, Vec<String>) {
        let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
        let known: Vec<String> = seen.keys().cloned().collect();
        let mut changed = vec![];
        for (id, n) in self.counts(&known) {
            if seen.get(&id) != Some(&n) {
                seen.insert(id.clone(), n);
                changed.push(id);
            }
        }
        (0, changed)
    }

    fn last_named(&self, _: usize) -> Vec<String> {
        vec![]
    }
}

/// The world's flume host: how it builds the core, flume's store whose
/// changes it reacts to, and the work sent to each place's task.
pub struct Host {
    build: Build,
    drive: Arc<dyn Feed>,
    tasks: Arc<Tasks>,
    /// How many events of flume's store the host reacted to.
    seen: Mutex<usize>,
    /// Each side effect a reaction left open, by its place and its key,
    /// to run beside the place's task.
    open: Mutex<VecDeque<(PlaceId, String)>>,
    /// Whether the host takes its items now: none while one of them runs,
    /// so an item's own items wait their turn.
    taking: Mutex<bool>,
}

/// One work sent to another place's task.
type Work = Box<dyn FnOnce(&Engine) + Send>;

/// Work sent to the task of another place, as flume host's `InTask` sends
/// it: kept by the place's location, and taken by the world's host in the
/// order sent.
#[derive(Default)]
pub struct Tasks {
    sent: Mutex<VecDeque<(String, Work)>>,
    /// What waits on a place's next change, by the place's location.
    waiting: Mutex<Vec<(String, flume_core::After)>>,
    host: OnceLock<Weak<Host>>,
}

impl flume_core::Elsewhere for Tasks {
    /// The make of another place in that place's own task, as flume host's
    /// `InTask` makes it: the place made as `make_place_here` makes it, its
    /// make begun and left for that place's reaction.
    fn make_place(
        &self,
        launch: &Launch,
        role: Option<&str>,
        fix_of: Option<&FixOf>,
        checkouts: Option<&[CheckoutHeld]>,
    ) -> Result<HeldState, String> {
        let host = self
            .host
            .get()
            .and_then(Weak::upgrade)
            .ok_or("the world's flume host is gone")?;
        host.engine()
            .make_place_here(launch, role, fix_of, checkouts)
    }

    /// The world counts no commit: one host drives every item in turn, so
    /// none comes between a read and the wait after it.
    fn commits(&self, _: &str) -> u64 {
        0
    }

    /// Does `then` once the place at `location` changes, as flume host's
    /// `InTask` does at its next commit: kept until the world's host takes
    /// a change of the place.
    fn after_commit(&self, location: &str, _: u64, then: flume_core::After) {
        self.waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push((location.to_string(), then));
    }

    fn open_in(&self, location: &str, open: Box<dyn FnOnce(&Engine) + Send>) {
        self.sent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back((location.to_string(), open));
    }
}

impl Host {
    /// The world's flume host over `build` and the changes of flume's store
    /// `drive`.
    pub fn new(build: Build, drive: Arc<dyn Feed>) -> Arc<Host> {
        let tasks = Arc::new(Tasks::default());
        let (seen, _) = drive.changed_since(usize::MAX);
        let host = Arc::new(Host {
            build,
            drive,
            tasks: tasks.clone(),
            seen: Mutex::new(seen),
            open: Mutex::default(),
            taking: Mutex::new(true),
        });
        let _ = tasks.host.set(Arc::downgrade(&host));
        host
    }

    /// An engine as flume host builds one for a call.
    pub fn engine(&self) -> Engine {
        (self.build)(self.tasks.clone())
    }

    /// The core driven by this host, an engine of its own.
    pub fn driven(self: &Arc<Host>) -> Driven {
        Driven {
            engine: self.engine(),
            host: self.clone(),
        }
    }

    /// A request's id no host of the process has given, 32 hexadecimal
    /// digits, as a command makes one from the system's random source.
    fn request_id(&self) -> String {
        static ASKED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = ASKED.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
        format!("d{n:031x}")
    }

    /// Takes each item flume host's tasks would take, in an order they may
    /// take them, until none is left: the work sent to a place's task, each
    /// side effect a reaction left open, run beside its place's task and its
    /// outcome concluded there, and the reaction to each change of a place's
    /// events.
    pub fn rest(&self) {
        {
            let mut taking = self.taking.lock().unwrap_or_else(PoisonError::into_inner);
            if !*taking {
                return;
            }
            *taking = false;
        }
        let mut taken = 0;
        while self.item() {
            taken += 1;
            if taken >= ITEMS {
                let names = self.drive.last_named(6);
                *self.taking.lock().unwrap_or_else(PoisonError::into_inner) = true;
                panic!(
                    "the world's flume host took {ITEMS} items after one act and never came to rest; the last events: {names:?}"
                );
            }
        }
        if taken > 60 && std::env::var_os("TRACE_SCENARIOS").is_some() {
            eprintln!("TRACE rest took {taken} items");
        }
        *self.taking.lock().unwrap_or_else(PoisonError::into_inner) = true;
    }

    /// The reaction to the place, as a change of its events wakes it, then
    /// each item that follows taken.
    pub fn react(&self, place: &PlaceId) {
        let keys = self.engine().react(place);
        {
            let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
            for key in keys {
                let entry = (place.clone(), key);
                if !open.contains(&entry) {
                    open.push_back(entry);
                }
            }
        }
        self.rest();
    }

    /// Does what waits on a change of `place`: its reaction, or work sent
    /// to a place's task.
    fn after_change(&self, place: &PlaceId) {
        let waits: Vec<flume_core::After> = {
            let mut waiting = self
                .tasks
                .waiting
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            let (now, later) = std::mem::take(&mut *waiting)
                .into_iter()
                .partition(|(location, _)| *location == place.0);
            *waiting = later;
            now.into_iter().map(|(_, then)| then).collect()
        };
        for then in waits {
            match then {
                flume_core::After::React(location) => {
                    let place = PlaceId::new(&location);
                    let keys = self.engine().react(&place);
                    let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
                    for key in keys {
                        let entry = (place.clone(), key);
                        if !open.contains(&entry) {
                            open.push_back(entry);
                        }
                    }
                }
                flume_core::After::Run(location, work) => self
                    .tasks
                    .sent
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .push_back((location, work)),
            }
        }
    }

    /// Takes the next item, where one is left.
    fn item(&self) -> bool {
        let sent = self
            .tasks
            .sent
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front();
        if let Some((_, work)) = sent {
            work(&self.engine());
            return true;
        }
        let next = self
            .open
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .pop_front();
        if let Some((place, key)) = next {
            let engine = self.engine();
            if let Some(outcome) = engine.run_effect(&place, &key) {
                engine.conclude(&place, outcome);
            }
            return true;
        }
        let changed = {
            let mut seen = self.seen.lock().unwrap_or_else(PoisonError::into_inner);
            let (now, changed) = self.drive.changed_since(*seen);
            *seen = now;
            changed
        };
        if !changed.is_empty() {
            for id in changed {
                let engine = self.engine();
                let Some(place) = engine.place_of_store_id(&id) else {
                    continue;
                };
                self.after_change(&place);
                let keys = engine.react(&place);
                let mut open = self.open.lock().unwrap_or_else(PoisonError::into_inner);
                for key in keys {
                    let entry = (place.clone(), key);
                    if !open.contains(&entry) {
                        open.push_back(entry);
                    }
                }
            }
            return true;
        }
        false
    }
}

/// The core as the world's flume host drives it: each act asked of an
/// engine built for it, as flume host builds one for each call, then every
/// item that follows the act taken, and the act's answer read once the
/// effects it awaits have ended. Every read goes to the engine.
pub struct Driven {
    engine: Engine,
    host: Arc<Host>,
}

impl std::ops::Deref for Driven {
    type Target = Engine;

    fn deref(&self) -> &Engine {
        &self.engine
    }
}

impl Driven {
    /// The world's flume host this core runs under.
    pub fn host(&self) -> &Arc<Host> {
        &self.host
    }

    /// The request asked of the core as a command asks it, then each item
    /// that follows taken, and its answer read once what it awaits ended.
    pub fn ask(&self, asked: &Asked) -> Answer {
        let answer = self.host.engine().ask(asked);
        self.answered(answer)
    }

    /// The request `request`, under an id of its own.
    fn request(&self, request: Request) -> Answer {
        self.ask(&Asked {
            id: self.host.request_id(),
            request,
        })
    }

    /// `act` run on the core, then each item that follows taken, and its
    /// answer read once what it awaits ended.
    fn acted(&self, act: impl FnOnce(&Engine) -> Answer) -> Answer {
        let answer = act(&self.host.engine());
        self.answered(answer)
    }

    /// The answer `answer` once each item that follows it is taken: where it
    /// awaits a side effect, the act's answer once that effect and those
    /// its conclusions began ended, as flume host reads it; the answer as
    /// given while one of them runs still.
    pub fn answered(&self, answer: Answer) -> Answer {
        self.host.rest();
        match &answer {
            // A tidy of every place awaits each tidy it names, as flume
            // host reads it.
            Answer::Awaiting {
                tidy: Some(tidy), ..
            } => self.host.engine().awaited_tidy(tidy).unwrap_or(answer),
            Answer::Awaiting {
                place,
                effect,
                act,
                trace,
                ..
            } => self
                .host
                .engine()
                .awaited_in(place, effect, *act, trace.as_deref())
                .unwrap_or(answer),
            _ => answer,
        }
    }

    pub fn launch(&self, launch: &Launch) -> Answer {
        self.request(Request::Launch(Box::new(launch.clone())))
    }

    pub fn retry(
        &self,
        place: &PlaceId,
        target: Retry,
        words: Option<String>,
        force: bool,
    ) -> Answer {
        self.retry_answering(place, target, words, force, &Answering::default())
    }

    pub fn retry_answering(
        &self,
        place: &PlaceId,
        target: Retry,
        words: Option<String>,
        force: bool,
        answering: &Answering,
    ) -> Answer {
        self.request(Request::Retry {
            place: place.clone(),
            target,
            words,
            force,
            answering: answering.clone(),
        })
    }

    pub fn stop(&self, place: &PlaceId, force: bool) -> Answer {
        self.request(Request::Stop {
            place: place.clone(),
            force,
        })
    }

    pub fn finish(&self, place: &PlaceId, force: bool) -> Answer {
        self.request(Request::Finish {
            place: place.clone(),
            force,
        })
    }

    pub fn drop_place(&self, place: &PlaceId, force: bool) -> Answer {
        self.request(Request::Drop {
            place: place.clone(),
            force,
        })
    }

    pub fn done(&self, place: &PlaceId, force: bool) -> Answer {
        self.request(Request::Done {
            place: place.clone(),
            force,
        })
    }

    pub fn hibernate(&self, place: &PlaceId, force: bool) -> Answer {
        self.request(Request::Hibernate {
            place: place.clone(),
            force,
        })
    }

    pub fn resume(&self, place: &PlaceId) -> Answer {
        self.request(Request::Resume {
            place: place.clone(),
        })
    }

    pub fn tidy(&self, place: Option<&PlaceId>) -> Answer {
        self.request(Request::Tidy {
            place: place.cloned(),
        })
    }

    pub fn answer_decision(&self, place: &PlaceId, region: &str, answer: &str, by: &str) -> Answer {
        self.request(Request::Answer {
            place: place.clone(),
            region: region.into(),
            answer: answer.into(),
            by: by.into(),
        })
    }

    pub fn message(&self, place: &PlaceId, words: &str, bound: Option<Seconds>) -> Answer {
        self.message_answering(place, words, bound, &Answering::default())
    }

    pub fn message_answering(
        &self,
        place: &PlaceId,
        words: &str,
        bound: Option<Seconds>,
        answering: &Answering,
    ) -> Answer {
        self.request(Request::Message {
            place: place.clone(),
            words: words.into(),
            bound,
            answering: answering.clone(),
        })
    }

    pub fn message_address(
        &self,
        address: &str,
        words: &str,
        bound: Option<Seconds>,
        answering: &Answering,
    ) -> Answer {
        self.acted(|engine| engine.message_address(address, words, bound, answering))
    }

    pub fn hold(&self, place: &PlaceId, on: HoldOn, words: &str, bound: Option<Seconds>) -> Answer {
        self.request(Request::Hold {
            place: place.clone(),
            on,
            words: words.into(),
            bound,
        })
    }

    pub fn priority(&self, place: &PlaceId, priority: i64) -> Answer {
        self.request(Request::Priority {
            place: place.clone(),
            priority,
        })
    }

    pub fn needs(&self, identity: &str, secret: &str, words: &str, kind: StopKind) -> Answer {
        self.needs_to(identity, secret, words, kind, None)
    }

    pub fn needs_to(
        &self,
        identity: &str,
        secret: &str,
        words: &str,
        kind: StopKind,
        to: Option<&str>,
    ) -> Answer {
        self.request(Request::Needs {
            identity: identity.into(),
            secret: secret.into(),
            words: words.into(),
            kind,
            to: to.map(str::to_string),
        })
    }

    pub fn settle(&self, place: Option<&PlaceId>) -> Answer {
        self.acted(|engine| engine.settle(place))
    }

    pub fn settle_every(&self, bound: Seconds) -> Answer {
        self.acted(|engine| engine.settle_every(bound))
    }

    pub fn settle_on_quiet(&self, place: &PlaceId) -> Answer {
        self.acted(|engine| engine.settle_on_quiet(place))
    }

    pub fn inbox(&self, recipient: &str, place: Option<&PlaceId>, confirms: bool) -> Answer {
        self.acted(|engine| engine.inbox(recipient, place, confirms))
    }

    pub fn session_inbox(&self) -> Option<Answer> {
        let answer = self.host.engine().session_inbox();
        self.host.rest();
        answer
    }

    pub fn wake(&self, address: &str) -> Answer {
        self.acted(|engine| engine.wake(address))
    }

    pub fn open_session(&self, session: Option<&str>) -> Answer {
        self.acted(|engine| engine.open_session(session))
    }

    pub fn confirm(&self, recipient: &str, keys: &[String]) -> Answer {
        self.acted(|engine| engine.confirm(recipient, keys))
    }

    pub fn take(&self, place: &PlaceId, identity: &str, secret: &str) -> Answer {
        self.acted(|engine| engine.take(place, identity, secret))
    }

    pub fn take_reading(&self, identity: &str, secret: &str) -> Result<(), String> {
        let taken = self.host.engine().take_reading(identity, secret);
        self.host.rest();
        taken
    }

    pub fn wait(
        &self,
        place: &PlaceId,
        of: &WaitFor,
        recipient: &str,
        timeout: Option<Seconds>,
        confirms: bool,
    ) -> Answer {
        self.host.rest();
        self.acted(|engine| engine.wait(place, of, recipient, timeout, confirms))
    }
}
