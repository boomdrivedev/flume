//! `flume host`, the host's resident: the one process of flume's that runs
//! between its commands, which alone opens flume's store and takes each
//! command's act. The host's service manager runs it where the host's
//! settings say `[host] managed = true`; on a bare install the first
//! command that finds none starts it (`the-service-manager-starts-each-resident`,
//! `each-command-of-flume-asks-flume-host`). It keeps
//! watch over the host: each of its settles is a watch's settle of the
//! places where something is pending, which writes the host's watch, so
//! flume runs attended while it runs. It learns of a change in a merge
//! queue from the one subscription it holds to the merge queue's own
//! resident, which follows the repositories of the places a change there
//! can move, and settles on each change it hears; where it heard none for a
//! minute, its bound, it settles once as a backstop. It serves status, and
//! a subscription to status, on its own socket ([`crate::served`]), read
//! again after each settle and at each event in flume's state folder
//! (flume-host-serves-status-and-its-subscription-on-its-socket).
//!
//! It leads flume's store, `flume_local`
//! (each-tool-keeps-its-own-store-for-each-drive): it opens the store at
//! its start, and refuses to run, naming the store's folder, where it does
//! not open. It keeps one task for each place, with an inbox and a child of
//! its root token, which runs each act of the place a command asks, each
//! change of the place's tables the store's subscription names and each
//! outcome of the place's side effects, one at a time on the blocking pool;
//! each effect a reaction leaves open runs as a child task on its tracker,
//! its outcome sent back to the place's inbox
//! (flume-host-decides-each-places-events-in-turn). An act of no one place,
//! and the watch's settle, run alone on the host, while no place's task
//! runs.
//!
//! The core stays synchronous behind this tokio edge: a settle is built and
//! run on tokio's blocking pool, and the edge decides when to ask again.
//! The edge names no merge queue: what it subscribes to is the profile's,
//! through [`Subscribes`].

use crate::commands::Build;
use flume_core::{Answer, Engine, Outcome};
use flume_seams::{PlaceId, Seconds};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch, Notify, RwLock};
use tokio::time::{sleep, sleep_until, Instant};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

/// How long the resident waits after a change it heard before it
/// settles, so the changes that come with it make one settle: a merge
/// queue writes its records several times as it decides a submission.
pub const GATHER: Duration = Duration::from_secs(2);

/// A watch's settle as the resident asks it: the places where something
/// is pending settled as a watch's settle settles them, then the
/// repositories a change in their merge queue can move a place of.
pub trait Settles: Send + Sync {
    /// One watch's settle, and the repositories to follow after it; the
    /// words that kept it from being asked otherwise.
    fn settle(&self) -> impl Future<Output = Result<BTreeSet<String>, String>> + Send;
}

/// The one subscription the resident holds to a merge queue's resident
/// (one-subscription-per-plugin; residents-ask-each-other-by-socket).
pub trait Subscribes: Send + Sync + 'static {
    /// Holds one subscription until it ends or `stop` is cancelled,
    /// following the repositories `follow` holds, the newest set each time
    /// it changes, and notifying `heard` at each change heard in one of
    /// them; the words saying why it ended.
    fn hold(
        &self,
        follow: watch::Receiver<BTreeSet<String>>,
        heard: Arc<Notify>,
        stop: CancellationToken,
    ) -> impl Future<Output = String> + Send;
}

/// Where the resident says what it did, a line at a time.
pub type Say = Arc<dyn Fn(&str) + Send + Sync>;

/// Runs the resident until `stop` is cancelled: a settle at once, then
/// one each time `queue`'s subscription hears a change, the changes heard
/// within [`GATHER`] of the first and while a settle runs making one
/// settle (one-read-in-flight), and one `every` after the last settle
/// where none was heard. The subscription follows the repositories the
/// newest settle gave, and is held again `every` after it ended. It ends
/// once its subscription's task has (workers-end-with-their-owner).
/// `changed` moves after each settle, so the subscriptions to status read
/// it again.
pub async fn run<S: Settles, Q: Subscribes>(
    settles: &S,
    queue: Q,
    every: Duration,
    changed: watch::Sender<u64>,
    stop: CancellationToken,
    say: Say,
) {
    let tasks = TaskTracker::new();
    let (follow, following) = watch::channel(BTreeSet::new());
    let heard = Arc::new(Notify::new());
    {
        let heard = heard.clone();
        let stop = stop.clone();
        let say = say.clone();
        tasks.spawn(async move {
            loop {
                let words = queue
                    .hold(following.clone(), heard.clone(), stop.child_token())
                    .await;
                if stop.is_cancelled() {
                    return;
                }
                say(&format!(
                    "the merge queue's subscription ended: {words}; held again in {} seconds",
                    every.as_secs()
                ));
                tokio::select! {
                    _ = stop.cancelled() => return,
                    _ = sleep(every) => {}
                }
            }
        });
    }
    loop {
        match settles.settle().await {
            Ok(followed) => {
                follow.send_if_modified(|held| {
                    let moved = *held != followed;
                    *held = followed;
                    moved
                });
            }
            Err(words) => say(&format!("the watch's settle was not asked: {words}")),
        }
        changed.send_modify(|moves| *moves = moves.wrapping_add(1));
        let backstop = Instant::now() + every;
        tokio::select! {
            _ = stop.cancelled() => break,
            _ = sleep_until(backstop) => {}
            _ = heard.notified() => {
                tokio::select! {
                    _ = stop.cancelled() => break,
                    _ = sleep(GATHER) => {}
                }
            }
        }
    }
    tasks.close();
    tasks.wait().await;
}

/// The host's own core over flume's store, built afresh for each act,
/// settle and read, so each reads the host's configuration as it stands.
pub type Core = Arc<dyn Fn() -> Result<Engine, String> + Send + Sync>;

/// The settles of the host's own core: each runs a watch's settle with
/// `bound` alone on the host, on tokio's blocking pool, then reads the
/// repositories to follow.
pub struct Watch {
    core: Core,
    lanes: Arc<Lanes>,
    bound: Seconds,
    say: Say,
}

impl Watch {
    pub fn new(core: Core, lanes: Arc<Lanes>, bound: Seconds, say: Say) -> Watch {
        Watch {
            core,
            lanes,
            bound,
            say,
        }
    }
}

impl Settles for Watch {
    async fn settle(&self) -> Result<BTreeSet<String>, String> {
        let answer = round(&self.core, &self.lanes, Some(self.bound)).await;
        let core = self.core.clone();
        let followed = tokio::task::spawn_blocking(move || core().map(|core| core.followed()))
            .await
            .map_err(|error| format!("the settle's task ended: {error}"))??;
        match answer {
            Answer::Settled { places, .. } if !places.is_empty() => (self.say)(&format!(
                "settled {} place(s) where something was pending",
                places.len()
            )),
            Answer::Settled { .. } => {}
            other => (self.say)(&format!("the watch's settle answered {}", other.to_json())),
        }
        Ok(followed)
    }
}

/// A round of settles over the host, as flume host runs it: begun alone on
/// the host, each place's settle in that place's task, all at once, sharing
/// the round's steps of the merge queues, and ended alone on the host; a
/// watch's where `bound` gives its bound, else a settle of every place.
pub async fn round(core: &Core, lanes: &Arc<Lanes>, bound: Option<Seconds>) -> Answer {
    let begun = core.clone();
    let begun = lanes
        .on_host(Box::new(move || {
            let round = begun().map(|core| core.round_begun(bound));
            serde_json::to_value(match round {
                Ok(Ok(round)) => Ok(round),
                Ok(Err(refused)) => Err(*refused),
                Err(words) => Err(Answer::refused(words)),
            })
            .unwrap_or(Value::Null)
        }))
        .await;
    let round = match serde_json::from_value::<Result<flume_core::Round, Answer>>(begun) {
        Ok(Ok(round)) => round,
        Ok(Err(refused)) => return refused,
        Err(error) => return Answer::refused(format!("the round's task ended: {error}")),
    };
    let steps = flume_core::Steps::default();
    let mut settles = tokio::task::JoinSet::new();
    for id in round.places.clone() {
        let (core, lanes, steps) = (core.clone(), lanes.clone(), steps.clone());
        settles.spawn(async move {
            lanes
                .on_place(
                    id.0.clone(),
                    Box::new(move || {
                        let tidy = core().map(|core| core.with_steps(steps).settle_in_round(&id));
                        serde_json::to_value(tidy.unwrap_or_default()).unwrap_or(Value::Null)
                    }),
                )
                .await
        });
    }
    let mut tidy = flume_core::Tidied::default();
    while let Some(settled) = settles.join_next().await {
        if let Some(settled) = settled
            .ok()
            .and_then(|settled| serde_json::from_value::<flume_core::Tidied>(settled).ok())
        {
            tidy.add(settled);
        }
    }
    let ended = core.clone();
    let answer = lanes
        .on_host(Box::new(move || {
            let answer = ended()
                .map(|core| core.round_ended(&round, tidy))
                .unwrap_or_else(Answer::refused);
            answer.to_value()
        }))
        .await;
    serde_json::from_value(answer).unwrap_or_else(|error| {
        Answer::refused(format!("the round's answer is not flume's: {error}"))
    })
}

/// A tidy of every place, as flume host runs it: begun alone on the host,
/// each place's part of it in that place's task, all at once, and ended
/// alone on the host, which gives its report or its answer awaiting the
/// tidies it began.
pub async fn tidy_round(core: &Core, lanes: &Arc<Lanes>, request: &str) -> Answer {
    let begun = core.clone();
    let begun = lanes
        .on_host(Box::new(move || {
            serde_json::to_value(begun().map(|core| core.tidy_begun())).unwrap_or(Value::Null)
        }))
        .await;
    let (places, mut tidy) =
        match serde_json::from_value::<Result<(Vec<PlaceId>, flume_core::Tidied), String>>(begun) {
            Ok(Ok(begun)) => begun,
            Ok(Err(words)) => return Answer::refused(words),
            Err(error) => return Answer::refused(format!("the tidy's task ended: {error}")),
        };
    let mut tidies = tokio::task::JoinSet::new();
    for id in places {
        let (core, lanes, request) = (core.clone(), lanes.clone(), request.to_string());
        tidies.spawn(async move {
            lanes
                .on_place(
                    id.0.clone(),
                    Box::new(move || {
                        let tidy = core().map(|core| core.tidy_in_round(&id, Some(&request)));
                        serde_json::to_value(tidy.unwrap_or_default()).unwrap_or(Value::Null)
                    }),
                )
                .await
        });
    }
    while let Some(tidied) = tidies.join_next().await {
        if let Some(tidied) = tidied
            .ok()
            .and_then(|tidied| serde_json::from_value::<flume_core::Tidied>(tidied).ok())
        {
            tidy.add(tidied);
        }
    }
    let ended = core.clone();
    let answer = lanes
        .on_host(Box::new(move || {
            ended()
                .map(|core| core.tidy_answered(tidy))
                .unwrap_or_else(Answer::refused)
                .to_value()
        }))
        .await;
    serde_json::from_value(answer).unwrap_or_else(|error| {
        Answer::refused(format!("the tidy's answer is not flume's: {error}"))
    })
}

/// A place's work in its task: one act, settle or read of the place, run
/// on the blocking pool, its answer's line given back.
pub type Work = Box<dyn FnOnce() -> Value + Send>;

/// How a place's task reacts to the place's changes and runs its side
/// effects, each call on the blocking pool.
pub trait Machine: Send + Sync + 'static {
    /// The place in flume's store under `id`, by its location; none where
    /// the store holds none.
    fn place_of(&self, id: &str) -> Option<String>;
    /// The reaction to the place's state: what it reads of the world
    /// committed and each effect its state calls for begun; the keys of
    /// its effects left open.
    fn react(&self, place: &str) -> Vec<String>;
    /// The open effect `key` of the place run through its seam: its
    /// outcome, or none where it is not open or concluded itself.
    fn run_effect(&self, place: &str, key: &str) -> Option<Outcome>;
    /// The outcome of an effect committed against the place's state.
    fn conclude(&self, place: &str, outcome: Outcome);
    /// Each place, by its location, with a side effect open: begun, its
    /// outcome not committed, as a restart leaves one.
    fn opened(&self) -> Vec<String>;
}

/// How many reactions a place's task runs in a row, with no act, outcome
/// or other item between them, before it takes its reaction as never
/// coming to rest: each reaction that commits wakes the next, and one at
/// rest commits nothing. The next other item, a round's settle among them,
/// lets it react again.
pub const RESTLESS: usize = 32;

/// How long a wait on a place's events goes with no event of the place
/// before it reads the place again: the backstop of
/// `residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop`.
pub const BACKSTOP: Duration = Duration::from_secs(60);

/// flume host's runs of a make of another place, in that place's own task,
/// the calling task waiting on it
/// (`flume-host-decides-each-places-events-in-turn`).
pub struct InTask {
    /// Held weakly, since each engine the core builds holds this.
    core: std::sync::OnceLock<std::sync::Weak<dyn Fn() -> Result<Engine, String> + Send + Sync>>,
    lanes: std::sync::OnceLock<std::sync::Weak<Lanes>>,
}

impl InTask {
    pub fn new() -> Arc<InTask> {
        Arc::new(InTask {
            core: std::sync::OnceLock::new(),
            lanes: std::sync::OnceLock::new(),
        })
    }

    /// The core it builds each make's engine with, and the tasks it runs
    /// them in, given once flume host made them.
    pub fn bind(&self, core: &Core, lanes: &Arc<Lanes>) {
        let _ = self.core.set(Arc::downgrade(core));
        let _ = self.lanes.set(Arc::downgrade(lanes));
    }
}

impl flume_core::Elsewhere for InTask {
    fn make_place(
        &self,
        launch: &flume_seams::Launch,
        role: Option<&str>,
        fix_of: Option<&flume_seams::FixOf>,
        checkouts: Option<&[flume_seams::CheckoutHeld]>,
    ) -> Result<flume_seams::HeldState, String> {
        let (Some(core), Some(lanes)) = (
            self.core.get().and_then(std::sync::Weak::upgrade),
            self.lanes.get().and_then(std::sync::Weak::upgrade),
        ) else {
            return Err("flume host is stopping".into());
        };
        let location = core()?.launch_location(launch)?;
        let (launch, role, fix_of, checkouts) = (
            launch.clone(),
            role.map(str::to_string),
            fix_of.cloned(),
            checkouts.map(<[_]>::to_vec),
        );
        let (made, taken) = std::sync::mpsc::channel();
        // The make runs in the new place's task under a turn of its own, and
        // this act holds none while it waits on it, so no writer queued
        // between them makes either wait on the other.
        without_turn(|| {
            lanes.made_in(
                &location,
                Box::new(move || {
                    let place = core().and_then(|core| {
                        core.make_place_here(
                            &launch,
                            role.as_deref(),
                            fix_of.as_ref(),
                            checkouts.as_deref(),
                        )
                    });
                    let _ = made.send(place);
                    Value::Null
                }),
            )?;
            taken
                .recv()
                .unwrap_or_else(|_| Err(format!("the task of {location} ended before its make")))
        })
    }

    fn commits(&self, location: &str) -> u64 {
        self.lanes
            .get()
            .and_then(std::sync::Weak::upgrade)
            .map_or(0, |lanes| lanes.commit_count(location))
    }

    fn after_commit(&self, location: &str, seen: u64, then: flume_core::After) {
        let (Some(core), Some(lanes)) = (
            self.core.get().and_then(std::sync::Weak::upgrade),
            self.lanes.get().and_then(std::sync::Weak::upgrade),
        ) else {
            return;
        };
        // The wait is the edge's, a task of flume host's tracker, ended with
        // flume host: no core call and no thread of the blocking pool waits.
        let mut commits = lanes.commits_of(location);
        let (stop, tasks) = (lanes.stop.clone(), lanes.tasks.clone());
        tasks.spawn(async move {
            if *commits.borrow_and_update() == seen {
                tokio::select! {
                    _ = stop.cancelled() => return,
                    () = next_commit(&mut commits) => {}
                }
            }
            match then {
                flume_core::After::React(place) => lanes.changed(&place),
                flume_core::After::Run(place, work) => lanes.run_in(
                    &place,
                    Box::new(move || {
                        if let Ok(engine) = core() {
                            work(&engine);
                        }
                        Value::Null
                    }),
                ),
            }
        });
    }

    fn open_in(&self, location: &str, open: Box<dyn FnOnce(&Engine) + Send>) {
        let (Some(core), Some(lanes)) = (
            self.core.get().and_then(std::sync::Weak::upgrade),
            self.lanes.get().and_then(std::sync::Weak::upgrade),
        ) else {
            return;
        };
        lanes.run_in(
            location,
            Box::new(move || {
                if let Ok(engine) = core() {
                    open(&engine);
                }
                Value::Null
            }),
        );
    }
}

/// The core's machine, the core built afresh for each call.
pub struct CoreMachine(pub Core);

impl Machine for CoreMachine {
    fn opened(&self) -> Vec<String> {
        (self.0)().map_or_else(
            |_| vec![],
            |core| {
                core.every_place()
                    .into_iter()
                    .filter(|held| !held.effects.is_empty())
                    .map(|held| held.place.id.0)
                    .collect()
            },
        )
    }

    fn place_of(&self, id: &str) -> Option<String> {
        let core = (self.0)().ok()?;
        core.place_of_store_id(id).map(|place| place.0)
    }

    fn react(&self, place: &str) -> Vec<String> {
        (self.0)()
            .map(|core| core.react(&PlaceId::new(place)))
            .unwrap_or_default()
    }

    fn run_effect(&self, place: &str, key: &str) -> Option<Outcome> {
        (self.0)().ok()?.run_effect(&PlaceId::new(place), key)
    }

    fn conclude(&self, place: &str, outcome: Outcome) {
        if let Ok(core) = (self.0)() {
            core.conclude(&PlaceId::new(place), outcome);
        }
    }
}

/// What a place's inbox takes.
enum Inbox {
    /// A command's act, or a settle, and where its answer goes.
    Work(Work, oneshot::Sender<Value>),
    /// A change of the place's tables.
    Changed,
    /// The outcome of the effect `key`.
    Concluded(String, Box<Outcome>),
    /// Another place's task's make of this place, which that task waits
    /// on, holding no turn meanwhile.
    Made(Work),
}

/// One place's task: its inbox, and whether a change waits in it, so
/// the changes heard while it runs make one reaction.
struct Lane {
    inbox: mpsc::UnboundedSender<Inbox>,
    changed: Arc<std::sync::atomic::AtomicBool>,
}

/// flume host's tasks, one for each place by its location, each with an
/// inbox and a child of the root token, on the resident's tracker; and the
/// lock by which an act of no one place runs alone on the host
/// (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate).
pub struct Lanes {
    machine: Arc<dyn Machine>,
    lanes: std::sync::Mutex<BTreeMap<String, Lane>>,
    host: Arc<RwLock<()>>,
    tasks: TaskTracker,
    stop: CancellationToken,
    /// Each place's commits, by its location, as the store's subscription
    /// tells of them, so a command or an act awaiting a side effect of
    /// the place reads it again only once an event of it was committed.
    commits: std::sync::Mutex<BTreeMap<String, watch::Sender<u64>>>,
    /// Every place's commits, for a wait on the places of the host.
    every: watch::Sender<u64>,
}

impl Lanes {
    /// The tasks over `machine`, on `tasks`, ended once `stop` is
    /// cancelled.
    pub fn new(machine: Arc<dyn Machine>, tasks: TaskTracker, stop: CancellationToken) -> Lanes {
        Lanes {
            machine,
            lanes: std::sync::Mutex::new(BTreeMap::new()),
            host: Arc::new(RwLock::new(())),
            tasks,
            stop,
            commits: std::sync::Mutex::new(BTreeMap::new()),
            every: watch::channel(0).0,
        }
    }

    /// Moves as each event of the place at `place` is committed.
    pub fn commits_of(&self, place: &str) -> watch::Receiver<u64> {
        self.commits
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entry(place.to_string())
            .or_insert_with(|| watch::channel(0).0)
            .subscribe()
    }

    /// How many commits of the place at `place` the store's subscription
    /// has told of since flume host started.
    pub fn commit_count(&self, place: &str) -> u64 {
        *self
            .commits
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entry(place.to_string())
            .or_insert_with(|| watch::channel(0).0)
            .borrow()
    }

    /// Moves as each event of any place is committed.
    pub fn every_commit(&self) -> watch::Receiver<u64> {
        self.every.subscribe()
    }

    /// Tells the place's task of a commit to the place that the store's
    /// subscription named, whoever made it, and then each wait on the
    /// place's events, so each reads the place after its reaction.
    pub fn committed(&self, place: &str) {
        self.changed(place);
        let mut commits = self
            .commits
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        commits
            .entry(place.to_string())
            .or_insert_with(|| watch::channel(0).0)
            .send_modify(|count| *count = count.wrapping_add(1));
        self.every
            .send_modify(|count| *count = count.wrapping_add(1));
    }

    /// The inbox of the place's task, its task started where none runs.
    fn lane(
        &self,
        place: &str,
    ) -> (
        mpsc::UnboundedSender<Inbox>,
        Arc<std::sync::atomic::AtomicBool>,
    ) {
        let mut lanes = self
            .lanes
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(lane) = lanes.get(place).filter(|lane| !lane.inbox.is_closed()) {
            return (lane.inbox.clone(), lane.changed.clone());
        }
        let (inbox, taken) = mpsc::unbounded_channel();
        let changed = Arc::new(std::sync::atomic::AtomicBool::new(false));
        lanes.insert(
            place.to_string(),
            Lane {
                inbox: inbox.clone(),
                changed: changed.clone(),
            },
        );
        self.tasks.spawn(run_lane(
            place.to_string(),
            self.machine.clone(),
            taken,
            inbox.clone(),
            changed.clone(),
            self.host.clone(),
            self.tasks.clone(),
            self.stop.child_token(),
        ));
        (inbox, changed)
    }

    /// Runs `work` in the place's task, after the work before it there,
    /// and gives its answer's line.
    pub async fn on_place(&self, place: String, work: Work) -> Value {
        let (answer, answered) = oneshot::channel();
        let (inbox, _) = self.lane(&place);
        if inbox.send(Inbox::Work(work, answer)).is_err() {
            return stopped();
        }
        answered.await.unwrap_or_else(|_| stopped())
    }

    /// Runs `work` alone on the host, while no place's task runs, and
    /// gives its answer's line.
    pub async fn on_host(&self, work: Work) -> Value {
        let alone = Turn::Alone {
            _held: self.host.clone().write_owned().await,
        };
        let _sent = Sent(self.tasks.clone());
        let host = self.host.clone();
        tokio::task::spawn_blocking(move || holding(alone, host, work))
            .await
            .unwrap_or_else(|_| stopped())
    }

    /// Runs `work` in the place's task, after the work before it there,
    /// and returns at once.
    pub fn run_in(&self, place: &str, work: Work) {
        let (answer, _) = oneshot::channel();
        let (inbox, _) = self.lane(place);
        let _ = inbox.send(Inbox::Work(work, answer));
    }

    /// Runs `work`, another place's task's make of the place `place`, in
    /// the place's own task, after the work before it there.
    pub fn made_in(&self, place: &str, work: Work) -> Result<(), String> {
        let (inbox, _) = self.lane(place);
        inbox
            .send(Inbox::Made(work))
            .map_err(|_| format!("the task of {place} ended"))
    }

    /// Tells the place's task of a change of its tables: one reaction for
    /// the changes heard before it runs.
    pub fn changed(&self, place: &str) {
        let (inbox, changed) = self.lane(place);
        if !changed.swap(true, std::sync::atomic::Ordering::SeqCst) {
            let _ = inbox.send(Inbox::Changed);
        }
    }
}

/// The host's turn a blocking call of flume host holds: shared with the
/// other places' tasks, or the host's alone.
enum Turn {
    Shared {
        _held: tokio::sync::OwnedRwLockReadGuard<()>,
    },
    Alone {
        _held: tokio::sync::OwnedRwLockWriteGuard<()>,
    },
}

std::thread_local! {
    /// The turn this blocking thread holds, with the lock it is of.
    static TURN: std::cell::RefCell<Option<(Turn, Arc<RwLock<()>>)>> =
        const { std::cell::RefCell::new(None) };
}

/// Runs `work` on this blocking thread holding `turn` of `host`, let go of
/// once it ends or panics.
fn holding<T>(turn: Turn, host: Arc<RwLock<()>>, work: impl FnOnce() -> T) -> T {
    /// Lets go of the thread's turn as it is dropped.
    struct LetGo;
    impl Drop for LetGo {
        fn drop(&mut self) {
            TURN.with(|held| held.borrow_mut().take());
        }
    }
    TURN.with(|held| *held.borrow_mut() = Some((turn, host)));
    let _let_go = LetGo;
    work()
}

/// Runs `wait` with the turn this thread holds let go of, and takes the
/// same turn again once it ends.
fn without_turn<T>(wait: impl FnOnce() -> T) -> T {
    let held = TURN.with(|held| held.borrow_mut().take());
    let again = held.map(|(turn, host)| (matches!(turn, Turn::Alone { .. }), host));
    let done = wait();
    if let Some((alone, host)) = again {
        // On the blocking pool, which waits on the lock as a task would.
        let runtime = tokio::runtime::Handle::current();
        let turn = if alone {
            Turn::Alone {
                _held: runtime.block_on(host.clone().write_owned()),
            }
        } else {
            Turn::Shared {
                _held: runtime.block_on(host.clone().read_owned()),
            }
        };
        TURN.with(|held| *held.borrow_mut() = Some((turn, host)));
    }
    done
}

/// The answer's line of work flume host stopped before it ran.
fn stopped() -> Value {
    serde_json::from_str(&Answer::refused("flume host stopped before the act ran").to_json())
        .map(|answer: Value| serde_json::json!({ "document": answer }))
        .unwrap_or(Value::Null)
}

/// A place's task: each thing its inbox takes, one at a time, while no
/// act runs alone on the host; each effect its reaction leaves open run
/// as a child task, once while it runs, its outcome sent back to the inbox.
#[allow(clippy::too_many_arguments)]
async fn run_lane(
    place: String,
    machine: Arc<dyn Machine>,
    mut inbox: mpsc::UnboundedReceiver<Inbox>,
    me: mpsc::UnboundedSender<Inbox>,
    changed: Arc<std::sync::atomic::AtomicBool>,
    host: Arc<RwLock<()>>,
    tasks: TaskTracker,
    stop: CancellationToken,
) {
    // Each effect running beside the task, by its key, and whether a
    // reaction since its run began asks it to run again where it gives no
    // outcome, as where it waited on another place's commit.
    let running = Arc::new(std::sync::Mutex::new(BTreeMap::<String, bool>::new()));
    // The reactions run in a row with no other item between them.
    let mut restless = 0usize;
    loop {
        let taken = tokio::select! {
            _ = stop.cancelled() => break,
            taken = inbox.recv() => match taken {
                Some(taken) => taken,
                None => break,
            },
        };
        restless = match &taken {
            Inbox::Changed => restless.saturating_add(1),
            _ => 0,
        };
        // Each item takes the host's turn, which its blocking call holds and
        // lets go of while it waits on another place's task.
        let turn = tokio::select! {
            _ = stop.cancelled() => break,
            turn = host.clone().read_owned() => Turn::Shared { _held: turn },
        };
        // The signals the item's commits hand flume's telemetry are sent
        // once it ran, apart from the place's task, so no send holds the
        // place up.
        let _sent = Sent(tasks.clone());
        // A stop ends the item at once, its blocking call left to end on
        // its own, which a restart runs again, so no stop waits on it
        // (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate).
        let item = async {
            match taken {
                Inbox::Made(work) => {
                    let host = host.clone();
                    let _ = tokio::task::spawn_blocking(move || holding(turn, host, work)).await;
                }
                Inbox::Work(work, answer) => {
                    let host = host.clone();
                    let line = tokio::task::spawn_blocking(move || holding(turn, host, work))
                        .await
                        .unwrap_or_else(|_| stopped());
                    let _ = answer.send(line);
                }
                Inbox::Changed if restless > RESTLESS => {
                    changed.store(false, std::sync::atomic::Ordering::SeqCst);
                    if restless == RESTLESS + 1 {
                        eprintln!(
                            "flume host: the reaction of {place} never came to rest; it reacts again after its next act, outcome or round"
                        );
                    }
                }
                Inbox::Changed => {
                    changed.store(false, std::sync::atomic::Ordering::SeqCst);
                    let reacting = machine.clone();
                    let (at, host) = (place.clone(), host.clone());
                    let open = tokio::task::spawn_blocking(move || {
                        holding(turn, host, || reacting.react(&at))
                    })
                    .await
                    .unwrap_or_default();
                    for key in open {
                        {
                            let mut running = running
                                .lock()
                                .unwrap_or_else(std::sync::PoisonError::into_inner);
                            if let Some(again) = running.get_mut(&key) {
                                *again = true;
                                continue;
                            }
                            running.insert(key.clone(), false);
                        }
                        let (machine, at, me, running) =
                            (machine.clone(), place.clone(), me.clone(), running.clone());
                        // Each effect's task holds a child of the place's token,
                        // so a stop ends it without waiting on its blocking call,
                        // which a restart runs again
                        // (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate).
                        let token = stop.child_token();
                        tasks.spawn(async move {
                            loop {
                                let (machine, at, ran_key) =
                                    (machine.clone(), at.clone(), key.clone());
                                let ran = tokio::task::spawn_blocking(move || {
                                    machine.run_effect(&at, &ran_key)
                                });
                                let outcome = tokio::select! {
                                    _ = token.cancelled() => return,
                                    ran = ran => ran.ok().flatten(),
                                };
                                if let Some(outcome) = outcome {
                                    let _ = me.send(Inbox::Concluded(key, Box::new(outcome)));
                                    return;
                                }
                                let mut running = running
                                    .lock()
                                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                                match running.get_mut(&key) {
                                    Some(again) if *again => *again = false,
                                    _ => {
                                        running.remove(&key);
                                        return;
                                    }
                                }
                            }
                        });
                    }
                }
                Inbox::Concluded(key, outcome) => {
                    let concluding = machine.clone();
                    let (at, host) = (place.clone(), host.clone());
                    let _ = tokio::task::spawn_blocking(move || {
                        holding(turn, host, || concluding.conclude(&at, *outcome))
                    })
                    .await;
                    running
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .remove(&key);
                }
            }
        };
        tokio::select! {
            _ = stop.cancelled() => break,
            () = item => {}
        }
    }
}

/// Waits until the next event of the place `commits` follows is
/// committed, or a minute has passed, as a backstop. Where its sender is
/// gone, as flume host stops, it waits out the minute.
pub async fn next_commit(commits: &mut watch::Receiver<u64>) {
    if tokio::time::timeout(BACKSTOP, commits.changed())
        .await
        .is_ok_and(|moved| moved.is_err())
    {
        tokio::time::sleep(BACKSTOP).await;
    }
}

/// Sends, as it is dropped, what flume's telemetry holds, on the blocking
/// pool and tracked, so the sends end before flume host does.
struct Sent(TaskTracker);

impl Drop for Sent {
    fn drop(&mut self) {
        if tokio::runtime::Handle::try_current().is_ok() {
            self.0.spawn_blocking(crate::telemetry::finish);
        }
    }
}

/// Tells each place's task of each change the store's subscription names,
/// whoever committed it, the place found by its id in the store; and moves
/// `moved` at each, so the subscriptions to status read again, until `stop`
/// is cancelled.
/// Wakes the task of each place with a side effect open, as flume host
/// starts: its reaction runs each such effect again, though nothing of the
/// place changes, since the store's subscription tells only of the changes
/// after it (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).
pub async fn wake_opened(lanes: &Lanes, machine: Arc<dyn Machine>) {
    let opened = tokio::task::spawn_blocking(move || machine.opened())
        .await
        .unwrap_or_default();
    for place in opened {
        lanes.changed(&place);
    }
}

pub async fn follow(
    mut changes: crate::profiles::Changes,
    lanes: Arc<Lanes>,
    machine: Arc<dyn Machine>,
    moved: watch::Sender<u64>,
    stop: CancellationToken,
) {
    loop {
        let ids = tokio::select! {
            _ = stop.cancelled() => return,
            ids = changes.recv() => match ids {
                Some(ids) => ids,
                None => return,
            },
        };
        moved.send_modify(|moves| *moves = moves.wrapping_add(1));
        for id in ids {
            let finding = machine.clone();
            let place = tokio::task::spawn_blocking(move || finding.place_of(&id))
                .await
                .ok()
                .flatten();
            if let Some(place) = place {
                lanes.committed(&place);
            }
        }
    }
}

/// The file a resident holds its lock on, in flume's state folder, so a
/// host runs one `flume host` at once (one-resident-per-tool).
pub const LOCK: &str = "host.lock";

/// Takes the host's resident's lock in `state`, held while the file it
/// gives is open; the words naming why not where another holds it.
pub fn lock(state: &std::path::Path) -> Result<std::fs::File, String> {
    use std::os::fd::AsRawFd as _;
    std::fs::create_dir_all(state)
        .map_err(|error| format!("making flume's state folder {}: {error}", state.display()))?;
    let path = state.join(LOCK);
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(&path)
        .map_err(|error| format!("opening {}: {error}", path.display()))?;
    // SAFETY: flock on a descriptor this process holds open.
    if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return Err(format!(
            "flume host already runs on this host, holding {}",
            path.display()
        ));
    }
    Ok(file)
}

/// `flume host`: the host's resident over its own core and the merge
/// queue's subscription, keeping watch with `every` as its bound and
/// serving status on its socket until a SIGTERM or a SIGINT, on a runtime
/// of one thread, the core's calls on its blocking pool (the-runtime-
/// flavour-is-chosen-in-main-and-tests-pause-tokios-clock); the words that
/// kept it from running otherwise.
pub fn host<Q: Subscribes>(build: Build, queue: Q, every: Seconds) -> Result<(), String> {
    let state = crate::host::config::flume_state()?;
    let _lock = lock(&state)?;
    let socket = crate::served::socket()?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("building flume host's runtime: {error}"))?;
    let ran = runtime.block_on(async {
        use tokio::signal::unix::{signal, SignalKind};
        let mut terminate = signal(SignalKind::terminate())
            .map_err(|error| format!("listening for SIGTERM: {error}"))?;
        let mut interrupt = signal(SignalKind::interrupt())
            .map_err(|error| format!("listening for SIGINT: {error}"))?;
        let stop = CancellationToken::new();
        let stopping = stop.clone();
        let running = hosting(build, queue, every, &state, &socket, stop);
        tokio::pin!(running);
        tokio::select! {
            ran = &mut running => ran,
            _ = terminate.recv() => { stopping.cancel(); running.await }
            _ = interrupt.recv() => { stopping.cancel(); running.await }
        }
    });
    // A blocking call an act or an effect still runs is not waited on for
    // longer than this: a restart runs it again.
    runtime.shutdown_timeout(STOP_WITHIN);
    let _ = std::fs::remove_file(&socket);
    ran
}

/// flume host over flume's store in the state folder `state`, serving on
/// `socket`, until `stop` is cancelled: the store opened, each place's
/// task, the store's subscription, the wake of each place with a side
/// effect open, the socket's server and the watch with `every` as its
/// bound; the words that kept it from running otherwise.
pub async fn hosting<Q: Subscribes>(
    build: Build,
    queue: Q,
    every: Seconds,
    state: &std::path::Path,
    socket: &std::path::Path,
    stop: CancellationToken,
) -> Result<(), String> {
    let tasks = TaskTracker::new();
    let store_id = flume_core::drive::store_id_of(flume_core::drive::LOCAL_DRIVE);
    let opened = crate::profiles::drive_store(state, &store_id, &tasks, stop.child_token()).await;
    let (drive, changes) = match opened {
        Ok(opened) => opened,
        Err(why) => {
            stop.cancel();
            tasks.close();
            tasks.wait().await;
            return Err(format!("flume's store does not open: {why}"));
        }
    };
    let listener = match crate::served::bind(socket) {
        Ok(listener) => listener,
        Err(why) => {
            drop(drive);
            stop.cancel();
            tasks.close();
            tasks.wait().await;
            return Err(why);
        }
    };
    let say: Say = Arc::new(|words| eprintln!("flume host: {words}"));
    say(&format!(
        "flume {} leads flume's store {store_id}, keeps watch over the host, settling at each change its merge queue's subscription hears and at least every {every} seconds, and serves status and each command's act on {}",
        crate::VERSION,
        socket.display()
    ));
    let (changed, following) = watch::channel(0u64);
    let _events = crate::served::watch_state(state, changed.clone())
        .map_err(|words| {
            say(&format!(
                "{words}; status is read again only after a settle"
            ))
        })
        .ok();
    // Each engine makes another place in that place's own task.
    let in_task = InTask::new();
    // The cores built for flume host's calls share their reading of the
    // host's deliveries, so a settle reads them whole again only once
    // another wrote them.
    let read = flume_core::DeliveriesRead::default();
    let core: Core = {
        let drive = drive.clone();
        let in_task = in_task.clone();
        Arc::new(move || {
            build(drive.clone()).map(|core| {
                core.with_deliveries_read(read.clone())
                    .with_elsewhere(in_task.clone())
            })
        })
    };
    let machine: Arc<dyn Machine> = Arc::new(CoreMachine(core.clone()));
    let lanes = Arc::new(Lanes::new(
        machine.clone(),
        tasks.clone(),
        stop.child_token(),
    ));
    in_task.bind(&core, &lanes);
    tasks.spawn(follow(
        changes,
        lanes.clone(),
        machine.clone(),
        changed.clone(),
        stop.clone(),
    ));
    // An effect a restart left open runs again at once.
    wake_opened(&lanes, machine).await;
    tasks.spawn(crate::served::serve(
        listener,
        Arc::new(crate::served::CoreReads::new(
            core.clone(),
            lanes.clone(),
            drive.clone(),
        )),
        following,
        stop.clone(),
        say.clone(),
    ));
    drop(drive);
    let watch = Watch::new(core, lanes, every, say.clone());
    run(
        &watch,
        queue,
        Duration::from_secs(every),
        changed,
        stop.clone(),
        say.clone(),
    )
    .await;
    stop.cancel();
    tasks.close();
    tasks.wait().await;
    say("stopped");
    Ok(())
}

/// How long flume host waits, once stopped, for the blocking calls its
/// acts and effects still run.
const STOP_WITHIN: Duration = Duration::from_secs(5);

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Settles that count themselves and give `followed`.
    struct Counted {
        at: Mutex<Vec<Instant>>,
        followed: Mutex<BTreeSet<String>>,
    }

    impl Counted {
        fn new(followed: &[&str]) -> Arc<Counted> {
            Arc::new(Counted {
                at: Mutex::new(vec![]),
                followed: Mutex::new(followed.iter().map(|r| r.to_string()).collect()),
            })
        }

        fn count(&self) -> usize {
            self.at.lock().unwrap().len()
        }
    }

    impl Settles for Arc<Counted> {
        async fn settle(&self) -> Result<BTreeSet<String>, String> {
            self.at.lock().unwrap().push(Instant::now());
            Ok(self.followed.lock().unwrap().clone())
        }
    }

    /// A subscription the test drives: each hold records what it follows
    /// and hands the test its `heard`, and ends at the test's word.
    #[derive(Clone, Default)]
    struct Driven {
        holds: Arc<Mutex<usize>>,
        follows: Arc<Mutex<Vec<BTreeSet<String>>>>,
        heard: Arc<Mutex<Option<Arc<Notify>>>>,
        end: Arc<Notify>,
    }

    impl Driven {
        fn hear(&self) {
            if let Some(heard) = self.heard.lock().unwrap().as_ref() {
                heard.notify_one();
            }
        }
    }

    impl Subscribes for Driven {
        async fn hold(
            &self,
            mut follow: watch::Receiver<BTreeSet<String>>,
            heard: Arc<Notify>,
            stop: CancellationToken,
        ) -> String {
            *self.holds.lock().unwrap() += 1;
            *self.heard.lock().unwrap() = Some(heard);
            loop {
                let wanted = follow.borrow_and_update().clone();
                self.follows.lock().unwrap().push(wanted);
                tokio::select! {
                    _ = stop.cancelled() => return "stopped".into(),
                    _ = self.end.notified() => return "the test ended it".into(),
                    changed = follow.changed() => if changed.is_err() {
                        return "its follow was dropped".into();
                    }
                }
            }
        }
    }

    fn quiet() -> Say {
        Arc::new(|_| {})
    }

    const MINUTE: Duration = Duration::from_secs(60);

    /// The resident run in the background over `settles` and `queue`, and
    /// the token that stops it.
    fn started(
        settles: Arc<Counted>,
        queue: Driven,
    ) -> (CancellationToken, tokio::task::JoinHandle<()>) {
        let stop = CancellationToken::new();
        let run_stop = stop.clone();
        let handle = tokio::spawn(async move {
            let (changed, _) = watch::channel(0);
            run(&settles, queue, MINUTE, changed, run_stop, quiet()).await
        });
        (stop, handle)
    }

    /// The stage `code` of the fix `one`, its agent lost, on a world of the
    /// fakes; and flume host's core over it.
    fn lost_code() -> (Arc<flume_conformance::engine::world::World>, PlaceId, Core) {
        use flume_conformance::engine::world::World;
        let world = Arc::new(World::new());
        let id =
            flume_conformance::engine::settling::fix_begun(&world, "one").expect("the fix begun");
        world
            .terminal
            .kill(&World::identity("fix", "one", "code", 1));
        world.settle(&id);
        assert_eq!(
            world.stage_state(&id, "code"),
            Some(flume_seams::StageState::Lost),
            "code once its agent was lost"
        );
        let core: Core = {
            let world = world.clone();
            Arc::new(move || Ok(world.host_engine()))
        };
        (world, id, core)
    }

    /// The core `core` as flume host builds it over `lanes`: each other
    /// place's make and open in that place's own task.
    fn in_lanes(core: &Core, lanes: &Arc<Lanes>) -> Core {
        let in_task = InTask::new();
        let built: Core = {
            let (core, in_task) = (core.clone(), in_task.clone());
            Arc::new(move || core().map(|core| core.with_elsewhere(in_task.clone())))
        };
        in_task.bind(&built, lanes);
        built
    }

    /// The request `n` of a stop of the place, or a retry of its stage.
    fn request(n: u32, id: &PlaceId, stop: bool) -> flume_core::Asked {
        flume_core::Asked {
            id: format!("{n:032x}"),
            request: if stop {
                flume_core::Request::Stop {
                    place: id.clone(),
                    force: false,
                }
            } else {
                flume_core::Request::Retry {
                    place: id.clone(),
                    target: flume_core::Retry::Current,
                    words: None,
                    force: false,
                    answering: Default::default(),
                }
            },
        }
    }

    /// What a place stands as for the scenario: its phase, each stage's
    /// state and starts, and the agents opened since it was lost.
    fn stands(
        world: &flume_conformance::engine::world::World,
        id: &PlaceId,
        opens: usize,
    ) -> String {
        let held = world.held(id).expect("the place");
        let stages: Vec<String> = held
            .stages
            .iter()
            .map(|stage| format!("{} {:?} {}", stage.name, stage.state, stage.starts))
            .collect();
        format!(
            "{:?}; {stages:?}; {} opened",
            held.phase,
            world.terminal.log.count("open") - opens
        )
    }

    #[tokio::test(start_paused = true)]
    async fn a_fix_whose_make_fails_is_refused_once() {
        // base-places, "Each forecast and each failure launches one fix at
        // most": a base place's fix whose make the place seam refuses, its
        // branch standing, run through flume host's tasks over the fakes.
        // The fix's launch takes its make's end, so the base place holds
        // the fix refused once, counted toward its bound, and a round after
        // launches no other.
        use flume_conformance::engine::base_places::{forecast_conflict, mend_fix, spring_mended};
        use flume_conformance::engine::world::{World, REPOSITORY};
        use flume_seams::{DriveStore as _, FixEnded};
        let world = Arc::new(World::new());
        let spring = spring_mended(&world, None).expect("the base place");
        let main = world.git.branch_head(REPOSITORY, "main").expect("main");
        world.git.set_branch(REPOSITORY, "mend/spring-1", &main);
        world.commit("main", &["README.md"]);
        forecast_conflict(&world, &[]).expect("the conflict forecast");
        // The core as flume host builds it: each engine making another place
        // in that place's task, and the tasks running that core.
        let in_task = InTask::new();
        let core: Core = {
            let (world, in_task) = (world.clone(), in_task.clone());
            Arc::new(move || Ok(world.host_engine().with_elsewhere(in_task.clone())))
        };
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let machine: Arc<dyn Machine> = Arc::new(CoreMachine(core.clone()));
        let lanes = Arc::new(Lanes::new(
            machine.clone(),
            tasks.clone(),
            stop.child_token(),
        ));
        in_task.bind(&core, &lanes);
        // The store's subscription: each place whose events changed wakes
        // its task, as flume host follows it.
        let (told, changes) = tokio::sync::mpsc::unbounded_channel();
        world.drive.subscribe(move |ids| {
            let _ = told.send(ids);
        });
        tasks.spawn(follow(
            changes,
            lanes.clone(),
            machine.clone(),
            watch::channel(0).0,
            stop.clone(),
        ));
        let mut commits = lanes.commits_of(&spring.0);
        let settle = |core: Core, place: PlaceId| -> Work {
            Box::new(move || {
                if let Ok(core) = core() {
                    core.settle(Some(&place));
                }
                Value::Null
            })
        };
        lanes
            .on_place(spring.0.clone(), settle(core.clone(), spring.clone()))
            .await;
        // The fix's launch, its make and its conclusions run beside the
        // tasks; the base place holds the fix refused once they end.
        // Refused in its make's words, the fix's branch standing, and not
        // for want of a task to make it in.
        let refused = |world: &World| {
            world.held(&spring).is_some_and(|held| {
                matches!(
                    held.fixes.as_slice(),
                    [fix] if matches!(
                        &fix.ended,
                        FixEnded::Refused { reason } if reason.contains("mend/spring-1")
                    )
                )
            })
        };
        // Read again at each commit of the base place, on the paused clock,
        // which moves only once every task waits.
        let waited = tokio::time::timeout(10 * MINUTE, async {
            while !refused(&world) {
                next_commit(&mut commits).await;
            }
        })
        .await;
        assert!(
            waited.is_ok(),
            "the base place's fixes: {:?}",
            world.held(&spring).map(|held| held.fixes)
        );
        let store = world.store_id(&spring);
        let launched = world
            .drive
            .events(&store)
            .expect("the store reads")
            .iter()
            .filter(|event| event.name() == "v1.FixLaunched")
            .count();
        assert_eq!(launched, 0, "the fix recorded launched");
        // A round after launches no other fix for the same cause.
        lanes
            .on_place(spring.0.clone(), settle(core.clone(), spring.clone()))
            .await;
        // A minute of the paused clock passes only once every task waits.
        tokio::time::sleep(MINUTE).await;
        assert_eq!(
            world.held(&spring).map(|held| held.fixes.len()),
            Some(1),
            "the fixes the base place holds"
        );
        assert!(world.held(&mend_fix(2)).is_none(), "a second fix launched");
        stop.cancel();
        tasks.close();
        tasks.wait().await;
    }

    #[tokio::test(start_paused = true)]
    async fn an_await_reads_its_place_at_each_commit_and_each_minute() {
        // A retry's command awaits its readiness, which runs for ten
        // minutes: flume host reads the place once, then once a minute as
        // a backstop, and again at once as an event of the place is
        // committed (residents-learn-of-change-from-events-and-poll-once-a-
        // minute-as-a-backstop). A read that wakes the next read would
        // pass the bound of reads, and the core it builds refuses.
        use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
        let (world, id, core) = lost_code();
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let lanes = Arc::new(Lanes::new(
            Arc::new(CoreMachine(core.clone())),
            tasks.clone(),
            stop.child_token(),
        ));
        let reads = Arc::new(AtomicUsize::new(0));
        let counted: Core = {
            let (core, reads) = (core.clone(), reads.clone());
            Arc::new(move || {
                if reads.fetch_add(1, SeqCst) >= 1000 {
                    return Err("the place read again and again".into());
                }
                core()
            })
        };
        let answer = core().expect("the core").ask(&request(1, &id, false));
        assert!(
            matches!(answer, Answer::Awaiting { .. }),
            "the retry's answer: {answer:?}"
        );
        let drive: Arc<dyn flume_seams::DriveStore> = world.drive.clone();
        let served = crate::served::CoreReads::new(counted, lanes.clone(), drive);
        let awaiting = served.awaited(serde_json::json!({ "document": answer.to_value() }));
        tokio::pin!(awaiting);
        tokio::select! {
            answered = &mut awaiting => panic!("answered while its readiness runs: {answered}"),
            () = tokio::time::sleep(10 * MINUTE - MINUTE / 2) => {}
        }
        let read = reads.load(SeqCst);
        assert_eq!(read, 10, "the reads in nine and a half minutes");
        lanes.committed(&id.0);
        tokio::select! {
            answered = &mut awaiting => panic!("answered at the commit: {answered}"),
            () = tokio::time::sleep(Duration::from_secs(1)) => {}
        }
        assert_eq!(
            reads.load(SeqCst),
            read + 1,
            "the reads once an event of the place was committed"
        );
        stop.cancel();
        tasks.close();
        tasks.wait().await;
    }

    #[test]
    fn a_started_ack_before_its_starts_outcome_is_asked_again_never_taken_unchecked() {
        // A start's record names its variables once its outcome is
        // concluded: a started ack that comes before is answered none, for
        // flume host to ask again at the place's next commit, and reads no
        // record on a timer; once concluded, the ack compares each variable
        // the record names, so an agent missing them is not taken.
        use crate::profiles::agent::claude::{hook::Start, AGENT, SECRET};
        use flume_seams::EffectAct;
        let (_world, id, core) = lost_code();
        let engine = core().expect("the core");
        let answer = engine.ask(&request(1, &id, false));
        assert!(
            matches!(answer, Answer::Awaiting { .. }),
            "the retry's answer: {answer:?}"
        );
        let held = engine.held(&id).expect("the place");
        let (key, identity) = held
            .effects
            .iter()
            .find_map(|(key, open)| match &open.act {
                EffectAct::Start { identity, .. } => Some((key.clone(), identity.clone())),
                _ => None,
            })
            .unwrap_or_else(|| panic!("the stage's start begun: {:?}", held.effects));
        let secret = held
            .stages
            .iter()
            .filter_map(|stage| stage.start.as_ref())
            .find(|start| start.identity == identity)
            .map(|start| start.secret.value().0.clone())
            .expect("the start's secret");
        let start = Start::of(
            [
                (AGENT.to_string(), identity.to_string()),
                (SECRET.to_string(), secret),
            ]
            .into(),
            None,
        );
        let ack = || crate::profiles::ack_started_as(&start, "s-1", "/t", "startup", "1", &*core);
        assert_eq!(ack(), Ok(None), "the ack before the start's outcome");
        let started = engine.run_effect(&id, &key).expect("the start ran");
        engine.conclude(&id, started);
        // The agent has none of the variables its start's record names, so
        // the ack is not taken; telling its record so fails over the fakes'
        // folders, which no disk holds.
        let acked = ack();
        assert!(
            acked.is_err(),
            "the ack of an agent with none of its start's variables: {acked:?}"
        );
    }

    /// A machine whose every reaction commits, as one that never comes to
    /// rest: each reaction wakes the place's task again.
    struct Restless {
        lanes: std::sync::OnceLock<std::sync::Weak<Lanes>>,
        reacted: std::sync::atomic::AtomicUsize,
    }

    impl Machine for Restless {
        fn opened(&self) -> Vec<String> {
            vec![]
        }
        fn place_of(&self, id: &str) -> Option<String> {
            Some(id.to_string())
        }
        fn react(&self, place: &str) -> Vec<String> {
            self.reacted
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            if let Some(lanes) = self.lanes.get().and_then(std::sync::Weak::upgrade) {
                lanes.committed(place);
            }
            vec![]
        }
        fn run_effect(&self, _: &str, _: &str) -> Option<Outcome> {
            None
        }
        fn conclude(&self, _: &str, _: Outcome) {}
    }

    #[tokio::test(start_paused = true)]
    async fn a_reaction_that_never_comes_to_rest_is_stopped() {
        // A place whose every reaction commits reacts RESTLESS times and a
        // little more, then waits for its next other item, which lets it
        // react again: the task never spins.
        use std::sync::atomic::Ordering::SeqCst;
        let machine = Arc::new(Restless {
            lanes: std::sync::OnceLock::new(),
            reacted: std::sync::atomic::AtomicUsize::new(0),
        });
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let lanes = Arc::new(Lanes::new(
            machine.clone(),
            tasks.clone(),
            stop.child_token(),
        ));
        let _ = machine.lanes.set(Arc::downgrade(&lanes));
        lanes.committed("/a");
        // A minute of the paused clock passes only once every task waits.
        sleep(MINUTE).await;
        let reacted = machine.reacted.load(SeqCst);
        assert!(
            (RESTLESS..=RESTLESS + 2).contains(&reacted),
            "reactions in a row: {reacted}"
        );
        // An act of the place lets it react again, as far again.
        lanes.on_place("/a".into(), Box::new(|| Value::Null)).await;
        lanes.committed("/a");
        sleep(MINUTE).await;
        let again = machine.reacted.load(SeqCst) - reacted;
        assert!(
            (RESTLESS..=RESTLESS + 2).contains(&again),
            "reactions after the act: {again}"
        );
        stop.cancel();
        tasks.close();
        tasks.wait().await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_stop_and_a_retry_at_once_leave_one_agent() {
        // place-machine, "A stop and a retry at once": a stop and a retry
        // of a place whose stage was lost, asked of flume host's task for
        // the place at once over the core as flume host builds it, the
        // retry's readiness running beside the task while the stop is
        // decided, leave it as one of them would, the one decided second,
        // with at most one agent opened.
        let mut alone = vec![];
        for stop_first in [true, false] {
            let (world, id, core) = lost_code();
            let opens = world.terminal.log.count("open");
            let engine = core().expect("the core");
            engine.ask(&request(1, &id, stop_first));
            world.drive_place(&id);
            engine.ask(&request(2, &id, !stop_first));
            world.drive_place(&id);
            alone.push(stands(&world, &id, opens));
        }
        for retry_first in [false, true] {
            let (world, id, core) = lost_code();
            let opens = world.terminal.log.count("open");
            let tasks = TaskTracker::new();
            let stop = CancellationToken::new();
            let lanes = Arc::new(Lanes::new(
                Arc::new(CoreMachine(core.clone())),
                tasks.clone(),
                stop.child_token(),
            ));
            let core = in_lanes(&core, &lanes);
            let ask = |n: u32, stopping: bool| {
                let (core, request) = (core.clone(), request(n, &id, stopping));
                lanes.on_place(
                    id.0.clone(),
                    Box::new(move || {
                        core().expect("the core").ask(&request);
                        Value::Null
                    }),
                )
            };
            let (stopped, retried) = (ask(1, true), ask(2, false));
            if retry_first {
                tokio::join!(retried, stopped);
            } else {
                tokio::join!(stopped, retried);
            }
            // The work the asks sent the place's task runs before the
            // readiness left open beside it is concluded.
            lanes.on_place(id.0.clone(), Box::new(|| Value::Null)).await;
            stop.cancel();
            tasks.close();
            tasks.wait().await;
            world.drive_place(&id);
            let at_once = stands(&world, &id, opens);

            assert!(
                alone.contains(&at_once),
                "at once: {at_once}; one after the other: {alone:?}"
            );
            assert!(
                world.terminal.log.count("open") - opens <= 1,
                "agents opened: {at_once}"
            );
        }
    }

    #[tokio::test(start_paused = true)]
    async fn an_act_waiting_on_another_places_make_holds_no_turn() {
        // An act of place a waits on a make in place b's task while a
        // round waits for the host alone and b's task has an item before
        // the make: the act lets go of its turn while it waits, so the
        // round, b's item, the make and the act each end.
        let (_world, _id, core) = lost_code();
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let lanes = Arc::new(Lanes::new(
            Arc::new(CoreMachine(core)),
            tasks.clone(),
            stop.child_token(),
        ));
        let (holding_tx, holding_rx) = std::sync::mpsc::channel::<()>();
        let (go_tx, go_rx) = std::sync::mpsc::channel::<()>();
        let theirs = lanes.clone();
        let asking = lanes.clone();
        let act = async move {
            asking
                .on_place(
                    "/a".into(),
                    Box::new(move || {
                        let _ = holding_tx.send(());
                        let _ = go_rx.recv();
                        let (made_tx, made_rx) = std::sync::mpsc::channel::<()>();
                        // A bound on the wait, so a turn held across it fails
                        // the test rather than hanging it.
                        let mut made = false;
                        without_turn(|| {
                            let _ = theirs.made_in(
                                "/b",
                                Box::new(move || {
                                    let _ = made_tx.send(());
                                    Value::Null
                                }),
                            );
                            made = made_rx.recv_timeout(Duration::from_secs(30)).is_ok();
                        });
                        serde_json::json!(if made { "acted" } else { "no make" })
                    }),
                )
                .await
        };
        // The clock stands while a blocking call runs, so the test yields
        // in place of sleeping.
        let settle_down = || async {
            for _ in 0..64 {
                tokio::task::yield_now().await;
            }
        };
        let ended = async {
            let acted = tokio::spawn(act);
            while holding_rx.try_recv().is_err() {
                tokio::task::yield_now().await;
            }
            // A round waits for the host alone, and then b's task takes an
            // item before the make, which waits behind the round.
            let round = tokio::spawn({
                let lanes = lanes.clone();
                async move { lanes.on_host(Box::new(|| Value::Null)).await }
            });
            settle_down().await;
            let before = tokio::spawn({
                let lanes = lanes.clone();
                async move { lanes.on_place("/b".into(), Box::new(|| Value::Null)).await }
            });
            settle_down().await;
            let _ = go_tx.send(());
            (
                acted.await.expect("the act"),
                round.await.expect("the round"),
                before.await.expect("b's item"),
            )
        };
        let (acted, _, _) = tokio::time::timeout(Duration::from_secs(60), ended)
            .await
            .expect("the act, the round and b's item each ended");
        assert_eq!(acted, serde_json::json!("acted"));
        stop.cancel();
        tasks.close();
        tasks.wait().await;
    }

    #[tokio::test(start_paused = true)]
    async fn a_tidy_of_every_place_tidies_each_in_its_own_task() {
        // tidying: `flume tidy` naming no place begins alone on the host,
        // then tidies each place in that place's task, never in one
        // host-wide item. An item sent place two's task once the tidy
        // waits to begin runs before two's tidy; each place kept at its
        // tidy is removed once what kept it is mended.
        use flume_conformance::engine::world::{launch, launched, World};
        use flume_seams::{Deliverable, DriveStore as _, Holds};
        let world = Arc::new(World::new());
        let one = world
            .begun("notes", Some(Deliverable::Commits), "one")
            .expect("one begun");
        launched(&world.engine.launch(&launch("notes", "two", Some("x")))).expect("two");
        let two = World::id("notes", "two");
        for id in [&one, &two] {
            world.place.set_holds(
                &id.0,
                Holds {
                    untracked: vec!["scratch.txt".into()],
                    ..Holds::default()
                },
            );
        }
        world.engine.done(&one, true);
        world.engine.done(&two, true);
        world.engine.tidy(None);
        for id in [&one, &two] {
            world.place.set_holds(&id.0, Holds::default());
        }
        let tidies = {
            let world = world.clone();
            move |id: &PlaceId| {
                let store = world.store_id(id);
                world
                    .drive
                    .events(&store)
                    .unwrap_or_default()
                    .iter()
                    .filter(|event| event.json()["effect"]["act"] == "tidy")
                    .count()
            }
        };
        let before = tidies(&two);
        let core: Core = {
            let world = world.clone();
            Arc::new(move || Ok(world.host_engine()))
        };
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let lanes = Arc::new(Lanes::new(
            Arc::new(CoreMachine(core.clone())),
            tasks.clone(),
            stop.child_token(),
        ));
        // The clock stands while a blocking call runs, so the test yields
        // in place of sleeping.
        let settle_down = || async {
            for _ in 0..64 {
                tokio::task::yield_now().await;
            }
        };
        let ended = async {
            // Place one's task holds an item, so the tidy's beginning,
            // alone on the host, waits; place two's task is then sent an
            // item, which waits behind the beginning.
            let (holding_tx, holding_rx) = std::sync::mpsc::channel::<()>();
            let (go_tx, go_rx) = std::sync::mpsc::channel::<()>();
            let held = tokio::spawn({
                let lanes = lanes.clone();
                let one = one.clone();
                async move {
                    lanes
                        .on_place(
                            one.0.clone(),
                            Box::new(move || {
                                let _ = holding_tx.send(());
                                let _ = go_rx.recv();
                                Value::Null
                            }),
                        )
                        .await
                }
            });
            while holding_rx.try_recv().is_err() {
                tokio::task::yield_now().await;
            }
            let round = tokio::spawn({
                let (core, lanes) = (core.clone(), lanes.clone());
                async move { tidy_round(&core, &lanes, &format!("{:032x}", 7)).await }
            });
            settle_down().await;
            let seen = tokio::spawn({
                let (lanes, two, tidies) = (lanes.clone(), two.clone(), tidies.clone());
                async move {
                    lanes
                        .on_place(
                            two.0.clone(),
                            Box::new(move || serde_json::json!(tidies(&two))),
                        )
                        .await
                }
            });
            settle_down().await;
            let _ = go_tx.send(());
            (
                held.await.expect("one's item"),
                round.await.expect("the tidy"),
                seen.await.expect("two's item"),
            )
        };
        let (_, answer, seen) = tokio::time::timeout(Duration::from_secs(60), ended)
            .await
            .expect("one's item, the tidy and two's item each ended");
        stop.cancel();
        tasks.close();
        tasks.wait().await;
        assert!(answer.refusal().is_none(), "the tidy: {answer:?}");
        assert_eq!(
            seen,
            serde_json::json!(before),
            "two's tidies begun when its item ran"
        );
        assert_eq!(tidies(&two), before + 1, "two's tidies begun by the round");
        // The round's request is committed on each place it tidies, once.
        for id in [&one, &two] {
            let store = world.store_id(id);
            let asked = world
                .drive
                .events(&store)
                .expect("the store reads")
                .iter()
                .filter(|event| {
                    event.name() == "v1.TidyAsked"
                        && event.json()["request"] == serde_json::json!(format!("{:032x}", 7))
                })
                .count();
            assert_eq!(asked, 1, "the round's TidyAsked on {id}");
        }
        // Each tidy the round began runs beside its place's task and ends.
        for id in [&one, &two] {
            world.drive_place(id);
        }
        assert!(
            world.held(&one).is_none() && world.held(&two).is_none(),
            "a place kept: {:?}",
            [
                world.held(&one).map(|held| held.phase),
                world.held(&two).map(|held| held.phase)
            ]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn two_settles_at_once_launch_one_fix() {
        // base-places, "Two settles at once": two rounds of settles of
        // every place, asked of flume host at once over the core while the
        // merge queue forecasts a conflict of `train/spring`, launch one
        // fix, `mend--spring-1`, and `train--spring` holds one fix.
        use flume_conformance::engine::base_places::{forecast_conflict, mend_fix, spring_mended};
        let world = Arc::new(flume_conformance::engine::world::World::new());
        let spring = spring_mended(&world, None).expect("train--spring");
        world.commit("main", &["README.md"]);
        forecast_conflict(&world, &[]).expect("the conflict forecast");
        world.queue.log.clear();
        let core: Core = {
            let world = world.clone();
            Arc::new(move || Ok(world.host_engine()))
        };
        let tasks = TaskTracker::new();
        let stop = CancellationToken::new();
        let lanes = Arc::new(Lanes::new(
            Arc::new(CoreMachine(core.clone())),
            tasks.clone(),
            stop.child_token(),
        ));
        // As flume host builds its core: a fix is made in its own task.
        let core = in_lanes(&core, &lanes);
        let (first, second) = tokio::join!(round(&core, &lanes, None), round(&core, &lanes, None));
        assert!(first.refusal().is_none(), "the first round: {first:?}");
        assert!(second.refusal().is_none(), "the second round: {second:?}");
        // The fix's launch runs beside the base place's task, as its
        // reaction to the launch's beginning gives it.
        lanes.changed(&spring.0);
        for _ in 0..100 {
            let launched = world
                .engine
                .every_place()
                .iter()
                .any(|held| held.place.fix_of.is_some());
            if launched {
                break;
            }
            sleep(Duration::from_millis(100)).await;
        }
        stop.cancel();
        tasks.close();
        tasks.wait().await;
        let fixes: Vec<PlaceId> = world
            .engine
            .every_place()
            .into_iter()
            .filter(|held| held.place.fix_of.is_some())
            .map(|held| held.place.id)
            .collect();
        assert_eq!(fixes, vec![mend_fix(1)], "the fixes launched");
        assert_eq!(
            world.held(&spring).expect("train--spring").fixes.len(),
            1,
            "the fixes train--spring holds"
        );
    }

    #[tokio::test(start_paused = true)]
    async fn it_settles_at_once_and_then_each_minute_with_nothing_heard() {
        let settles = Counted::new(&[]);
        let (stop, handle) = started(settles.clone(), Driven::default());
        sleep(Duration::from_secs(1)).await;
        assert_eq!(settles.count(), 1, "the settle at once");
        sleep(MINUTE).await;
        assert_eq!(settles.count(), 2, "the backstop a minute after");
        sleep(MINUTE * 3).await;
        assert_eq!(settles.count(), 5, "one each minute");
        stop.cancel();
        handle.await.unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn a_change_heard_settles_and_moves_the_backstop() {
        let settles = Counted::new(&["/repository"]);
        let queue = Driven::default();
        let (stop, handle) = started(settles.clone(), queue.clone());
        sleep(Duration::from_secs(30)).await;
        queue.hear();
        sleep(GATHER + Duration::from_secs(1)).await;
        assert_eq!(settles.count(), 2, "a settle for the change heard");
        // The backstop is a minute after that settle, not after the first.
        sleep(Duration::from_secs(40)).await;
        assert_eq!(
            settles.count(),
            2,
            "no backstop within a minute of a settle"
        );
        sleep(Duration::from_secs(20)).await;
        assert_eq!(
            settles.count(),
            3,
            "the backstop a minute after the last settle"
        );
        stop.cancel();
        handle.await.unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn many_changes_heard_together_make_one_settle() {
        let settles = Counted::new(&["/repository"]);
        let queue = Driven::default();
        let (stop, handle) = started(settles.clone(), queue.clone());
        sleep(Duration::from_secs(10)).await;
        for _ in 0..20 {
            queue.hear();
        }
        sleep(Duration::from_secs(1)).await;
        queue.hear();
        sleep(GATHER * 2).await;
        assert_eq!(
            settles.count(),
            3,
            "one settle for the burst, one for the change after it began"
        );
        sleep(GATHER * 2).await;
        assert_eq!(settles.count(), 3, "no settle with nothing heard since");
        stop.cancel();
        handle.await.unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn the_subscription_follows_what_the_newest_settle_gave() {
        let settles = Counted::new(&["/one"]);
        let queue = Driven::default();
        let (stop, handle) = started(settles.clone(), queue.clone());
        sleep(Duration::from_secs(1)).await;
        *settles.followed.lock().unwrap() = ["/one", "/two"].map(String::from).into();
        sleep(MINUTE).await;
        *settles.followed.lock().unwrap() = BTreeSet::new();
        sleep(MINUTE).await;
        // Whether the subscription first saw the set before the first
        // settle gave one is the scheduler's: it is read from the first
        // set given on.
        let follows: Vec<BTreeSet<String>> = queue
            .follows
            .lock()
            .unwrap()
            .iter()
            .skip_while(|set| set.is_empty())
            .cloned()
            .collect();
        let expected: Vec<BTreeSet<String>> = vec![
            ["/one"].map(String::from).into(),
            ["/one", "/two"].map(String::from).into(),
            BTreeSet::new(),
        ];
        assert_eq!(follows, expected);
        stop.cancel();
        handle.await.unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn an_ended_subscription_is_held_again_a_minute_on_and_the_backstop_settles_meanwhile() {
        let settles = Counted::new(&["/repository"]);
        let queue = Driven::default();
        let (stop, handle) = started(settles.clone(), queue.clone());
        sleep(Duration::from_secs(1)).await;
        assert_eq!(*queue.holds.lock().unwrap(), 1);
        queue.end.notify_one();
        sleep(Duration::from_secs(30)).await;
        assert_eq!(
            *queue.holds.lock().unwrap(),
            1,
            "held again within its minute"
        );
        sleep(Duration::from_secs(31)).await;
        assert_eq!(*queue.holds.lock().unwrap(), 2, "held again a minute on");
        assert_eq!(
            settles.count(),
            2,
            "the backstop settled while none was held"
        );
        stop.cancel();
        handle.await.unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn each_settle_moves_the_subscriptions_to_read_again() {
        let settles = Counted::new(&[]);
        let (changed, mut following) = watch::channel(0u64);
        let stop = CancellationToken::new();
        let run_stop = stop.clone();
        let run_settles = settles.clone();
        let handle = tokio::spawn(async move {
            run(
                &run_settles,
                Driven::default(),
                MINUTE,
                changed,
                run_stop,
                quiet(),
            )
            .await
        });
        sleep(MINUTE * 2 + Duration::from_secs(1)).await;
        assert_eq!(settles.count(), 3);
        assert!(following.has_changed().unwrap(), "the settles moved it");
        assert_eq!(*following.borrow_and_update(), 3, "once a settle");
        stop.cancel();
        handle.await.unwrap();
    }

    #[test]
    fn a_second_resident_on_the_host_is_refused() {
        let state =
            std::env::temp_dir().join(format!("flume-resident-lock-{}", std::process::id()));
        let held = lock(&state).expect("the first resident's lock");
        let words = lock(&state).expect_err("a second resident's lock");
        assert!(words.contains("flume host already runs"), "{words}");
        drop(held);
        // A process another test forks holds a copy of the lock's file
        // until it runs its program, so the lock is free within moments;
        // the test fails only at a limit that no load reaches
        // (a-gate-test-asserts-no-real-time-bound).
        let until = std::time::Instant::now() + 10 * MINUTE;
        let mut taken = lock(&state);
        while taken.is_err() && std::time::Instant::now() < until {
            std::thread::sleep(Duration::from_millis(20));
            taken = lock(&state);
        }
        taken.expect("the lock once the first resident ended");
        let _ = std::fs::remove_dir_all(&state);
    }

    #[tokio::test(start_paused = true)]
    async fn a_stop_ends_the_resident_and_its_subscription() {
        let settles = Counted::new(&["/repository"]);
        let queue = Driven::default();
        let (stop, handle) = started(settles.clone(), queue.clone());
        sleep(Duration::from_secs(1)).await;
        stop.cancel();
        tokio::time::timeout(Duration::from_secs(1), handle)
            .await
            .expect("the resident ends at its stop")
            .unwrap();
        assert_eq!(
            *queue.holds.lock().unwrap(),
            1,
            "no subscription held after the stop"
        );
    }
}
