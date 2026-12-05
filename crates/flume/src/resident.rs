//! `flume host`, the host's resident (record 0082; core.13): the one
//! process of flume's that runs between its commands, started by the
//! host's service manager. It keeps watch over the host: each of its
//! settles is a watch's settle of the places where something is pending,
//! which writes the host's watch, so flume runs attended while it runs
//! (119, 208, 225; core.62). It learns of a change in a merge queue from
//! the one subscription it holds to the merge queue's own resident, which
//! follows the repositories of the places a change there can move, and
//! settles on each change it hears; where it heard none for a minute, its
//! bound, it settles once as a backstop. It serves status, and a
//! subscription to status, on its own socket ([`crate::served`]), read
//! again after each settle, at each event in flume's state folder and at
//! each commit its store takes
//! (flume-host-serves-status-and-its-subscription-on-its-socket).
//!
//! It leads flume's store of each drive it serves, `flume_<drive>`:
//! `local`, each drive that an attachment of the host names, and each
//! drive that a held place's document names
//! (each-tool-keeps-its-own-store-for-each-drive,
//! flume-host-serves-each-drive-an-attachment-or-a-held-place-names).
//! It takes its lock, opens each store, and only then binds its socket, so
//! no ask reaches it before its stores are open. The store of `local` that
//! does not open refuses its start, and the host's service manager starts
//! it again; the store of another drive that does not open stays closed
//! with its words, holds back no other, and is opened again at each run
//! (flume-host-opens-its-store-before-it-binds-its-socket). An ask that
//! names a drive attached after its start opens that drive's store. At
//! each run, and at each ask that names a drive, it reads the attachments
//! again, and shuts each store it opened with another `host.toml` or
//! another backend than they give now and opens it again with theirs, so
//! a drive's sync stops once no `host.toml` names the drive and starts
//! once one does, with no restart
//! (a-store-syncs-with-its-object-while-host-toml-names-its-drive). It
//! brings each store into line with the held state at once, after each
//! settle, at each event in flume's state folder and at each `read` ask,
//! one run at a time
//! (flume-host-brings-flumes-store-into-line-with-the-held-state).
//!
//! Its runtime and its tasks are weir-resident's: one [`Tasks`], every
//! task of flume host on it, and each call of its core on the bounded
//! blocking pool through [`Tasks::core`]
//! (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate).
//! The core stays synchronous behind this tokio edge: a settle is built
//! and run on the blocking pool, and the edge decides when to ask again.
//! The edge names no merge queue (core.1): what it subscribes to is the
//! profile's, through [`Subscribes`].

use crate::commands::Build;
use flume_core::Answer;
use flume_seams::{DriveStore, DriveStores, Seconds};
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch, Notify};
use tokio::time::{sleep, sleep_until, Instant};
use tokio_util::sync::CancellationToken;
use weir_resident::tasks::Tasks;

/// The most threads of flume host's blocking pool, which its core's calls
/// run on: tokio's own bound.
pub const BLOCKING: usize = 512;

/// How long the resident waits after a change it heard before it
/// settles, so the changes that come with it make one settle: a merge
/// queue writes its records several times as it decides a submission.
pub const GATHER: Duration = Duration::from_secs(2);

/// Runs `call`, a call of the core, through [`Tasks::core`]: its answer,
/// or the words of its panic. A panic in the core ends that call alone.
/// The task that asked it says the words where it says a refusal, and
/// goes on: the watch settles again at its next change, the lead runs
/// again, and a client is answered a refusal. Each call builds the core
/// afresh from the held state, so a panic leaves nothing in flume host
/// that a later call reads, and flume host serves on rather than ending
/// every client's subscription, as the merge queue's resident says its
/// worker's panic.
pub async fn core<T: Send + 'static>(
    tasks: &Tasks,
    call: impl FnOnce() -> T + Send + 'static,
) -> Result<T, String> {
    tasks
        .core(move || {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(call)).map_err(|panic| {
                let words = panic
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| panic.downcast_ref::<&str>().map(|words| words.to_string()))
                    .unwrap_or_default();
                format!("the core panicked: {words}")
            })
        })
        .await
}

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

/// The words of each line that `lines` writes whole, after `flume host:`:
/// the lines of every task of flume host but its sockets to the cloud,
/// whose lines start with their time
/// (each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time).
pub fn subject(lines: Say) -> Say {
    Arc::new(move |words| lines(&format!("flume host: {words}")))
}

/// Runs the resident until the token of `tasks` is cancelled: a settle
/// at once, then one each time `queue`'s subscription hears a change, the
/// changes heard within [`GATHER`] of the first and while a settle runs
/// making one settle (one-read-in-flight), and one `every` after the last
/// settle where none was heard. The subscription follows the repositories
/// the newest settle gave, runs on a scope of `tasks`, and is held again
/// `every` after it ended. It ends once its subscription's task has
/// (workers-end-with-their-owner). `changed` moves after each settle, so
/// the subscriptions to status read it again.
pub async fn run<S: Settles, Q: Subscribes>(
    settles: &S,
    queue: Q,
    every: Duration,
    changed: watch::Sender<u64>,
    tasks: &Tasks,
    say: Say,
) {
    let subscription = tasks.scope();
    let stop = tasks.token().clone();
    let (follow, following) = watch::channel(BTreeSet::new());
    let heard = Arc::new(Notify::new());
    {
        let heard = heard.clone();
        let say = say.clone();
        subscription.spawn(move |stop| async move {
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
    subscription.stop().await;
}

/// The settles of the host's own core: each builds the core afresh, so
/// it reads the host's configuration as it stands, and runs a watch's
/// settle with `bound` on tokio's blocking pool, then reads the
/// repositories to follow (208, 225; core.45), each through
/// [`Tasks::core`].
pub struct Watch {
    build: Build,
    bound: Seconds,
    say: Say,
    tasks: Tasks,
}

impl Watch {
    pub fn new(build: Build, bound: Seconds, say: Say, tasks: Tasks) -> Watch {
        Watch {
            build,
            bound,
            say,
            tasks,
        }
    }
}

impl Settles for Watch {
    async fn settle(&self) -> Result<BTreeSet<String>, String> {
        let build = self.build.clone();
        let bound = self.bound;
        let (answer, followed) = core(&self.tasks, move || {
            let core = build()?;
            let answer = core.settle_every(bound);
            Ok::<_, String>((answer, core.followed()))
        })
        .await??;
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

/// What flume host's socket asks of the lead of its stores.
pub enum LeadAsk {
    /// A `read` ask: each store brought into line, then their document,
    /// `{"stores": [{"store", "drive", "places"}, ...], "closed": [{"store",
    /// "drive", "why"}, ...]}`, as its JSON, or the words saying why it
    /// gives none.
    Read(oneshot::Sender<Result<String, String>>),
    /// The store of the drive opened where it is not, as an ask that names
    /// it calls for; or the words saying why it is not.
    Open(String, oneshot::Sender<Result<(), String>>),
}

/// How flume host leads flume's stores of the drives it serves.
pub trait Keeps: Send + Sync + 'static {
    /// Opens the store of each drive flume host serves where it is not
    /// open, and opens each open store again whose sync the attachments
    /// as they stand no longer give it: the words of each store that did
    /// not open, naming its drive and why, none where each is open. A
    /// store that does not open holds back no other.
    fn open(&self) -> impl Future<Output = Vec<String>> + Send;
    /// Opens the store of the drive `drive` where it is not open, where
    /// flume host serves the drive as its attachments stand now, and opens
    /// it again where they no longer give it its sync; the words saying
    /// why not, naming the drive.
    fn open_drive(&self, drive: &str) -> impl Future<Output = Result<(), String>> + Send;
    /// One run of the members' moves each open store holds with no answer,
    /// each done and answered, the wait on them taken where it is not
    /// held: or the words of each refusal, an answer a store refused, a
    /// place it could not bring into line, and a wait on the moves that
    /// could not be taken among them.
    fn moves(&self) -> impl Future<Output = Result<(), Vec<String>>> + Send;
    /// One run bringing each open store into line with the held state: how
    /// many commits it made, or the words of each refusal, one for each
    /// place a store refused and one where the run could not be made.
    fn keep(&self) -> impl Future<Output = Result<usize, Vec<String>>> + Send;
    /// The stores' document, as a `read` ask's answer gives it: each open
    /// store with its places, and each store that is not open with why.
    fn document(&self) -> impl Future<Output = Result<String, String>> + Send;
    /// Returns once a commit changed the moves with no answer of an open
    /// store since the last run, at the minute, or once a wait on them
    /// ended, so the next run takes it again; never while no wait is held
    /// (a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute).
    fn moved(&self, stop: &CancellationToken) -> impl Future<Output = ()> + Send;
    /// Closes the stores, where they are open.
    fn close(&self) -> impl Future<Output = ()> + Send;
}

/// What a run of [`lead`] does: the members' moves, then the stores
/// brought into line; or, for a `read` ask, the stores brought into line
/// alone, so a read never acts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Run {
    Acting,
    Reading,
}

/// Leads flume's stores until `stop` is cancelled: a run at once, then one
/// at each move of `changed`, which moves after each settle, at each
/// commit a store takes and at each event in flume's state folder, and one
/// at each wake of the wait on a store's moves with no answer, which a
/// move its sync brings wakes; each does the members' moves. A `read` ask
/// of the stores' document, `flume store`'s, is answered once a run of its
/// own brings the stores into line, which does no member's move, and only
/// after the run that a change heard before it calls for; it waits on no
/// change heard after it, so changes that keep coming hold it back by one
/// run at most. A `read` of one place or of every place runs none. An ask
/// that names a drive whose store is not open opens it, where flume host
/// serves the drive. One run
/// is in flight at a time, and every move heard while one runs makes one
/// more run after it. A store that cannot be opened is said in one line
/// while it stands, holds back no other, and is opened again at the next
/// run; each refused commit is one line of its own, and the next run tries
/// again
/// (flume-host-brings-flumes-store-into-line-with-the-held-state,
/// flume-host-does-a-members-move-once-while-its-question-takes-it,
/// flume-host-serves-each-drive-an-attachment-or-a-held-place-names).
pub async fn lead<K: Keeps>(
    keeps: &K,
    mut changed: watch::Receiver<u64>,
    mut asks: mpsc::UnboundedReceiver<LeadAsk>,
    stop: CancellationToken,
    say: Say,
) {
    let mut unopened = BTreeSet::new();
    let mut due = true;
    let mut asking = true;
    loop {
        if due {
            due = false;
            changed.borrow_and_update();
            keep_once(keeps, &mut unopened, &say, Run::Acting).await;
        }
        // An ask waiting is taken before a change, so that changes which
        // keep coming never hold it back.
        tokio::select! {
            biased;
            _ = stop.cancelled() => break,
            asked = asks.recv(), if asking => match asked {
                None => asking = false,
                Some(LeadAsk::Read(answer)) => {
                    // The run that a change heard before the ask calls
                    // for, then the ask's own.
                    if changed.has_changed().unwrap_or(false) {
                        changed.borrow_and_update();
                        keep_once(keeps, &mut unopened, &say, Run::Acting).await;
                    }
                    keep_once(keeps, &mut unopened, &say, Run::Reading).await;
                    let _ = answer.send(keeps.document().await);
                }
                Some(LeadAsk::Open(drive, answer)) => {
                    let _ = answer.send(keeps.open_drive(&drive).await);
                }
            },
            moved = changed.changed() => {
                if moved.is_err() {
                    break;
                }
                due = true;
            }
            () = keeps.moved(&stop) => due = true,
        }
    }
    keeps.close().await;
}

/// One run of [`lead`]: each store opened where it is not, and opened again
/// where its attachment changed ([`Keeps::open`]), its members'
/// moves with no answer done where the run acts, then each open store
/// brought into line, each failure said once in one line, an answer a store
/// refused among them, which the next run answers again. A store that does
/// not open is said once while its words stand, and holds back none that
/// is open.
async fn keep_once<K: Keeps>(keeps: &K, unopened: &mut BTreeSet<String>, say: &Say, run: Run) {
    let closed: BTreeSet<String> = keeps.open().await.into_iter().collect();
    for why in closed.difference(unopened) {
        say(&format!(
            "{why}; flume host serves the other stores, and opens it again at the next run"
        ));
    }
    *unopened = closed;
    let mut refusals = vec![];
    if run == Run::Acting {
        if let Err(refused) = keeps.moves().await {
            refusals.extend(refused);
        }
    }
    if let Err(refused) = keeps.keep().await {
        refusals.extend(refused);
    }
    for why in refusals {
        say(&format!("{why}; tried again at the next change"));
    }
}

/// flume host's slots of its open stores, one for each drive it serves:
/// the store its lead opened, which every core flume host builds reads and
/// commits through, or why it is not open (reads-go-through-the-resident).
/// Each commit a store takes moves `changed`, so a status asked after it
/// is read again.
pub struct Opened {
    slots: std::sync::Mutex<Slots>,
    changed: watch::Sender<u64>,
}

/// Each open store by its drive, why each drive whose store did not open
/// is not open, and why none is, before flume host opens them and once it
/// stops.
struct Slots {
    open: BTreeMap<String, Arc<dyn DriveStore>>,
    unopened: BTreeMap<String, String>,
    shut: Option<String>,
}

impl Default for Opened {
    fn default() -> Opened {
        Opened::moving(watch::channel(0).0)
    }
}

impl Opened {
    /// The slots, empty until the lead opens its stores, each commit a
    /// store takes moving `changed`.
    pub fn moving(changed: watch::Sender<u64>) -> Opened {
        Opened {
            slots: std::sync::Mutex::new(Slots {
                open: BTreeMap::new(),
                unopened: BTreeMap::new(),
                shut: Some("flume host has not opened it yet".into()),
            }),
            changed,
        }
    }

    /// The store of `drive`, open, or why it is not.
    pub fn fill(&self, drive: &str, store: Result<Arc<dyn DriveStore>, String>) {
        let mut slots = self.held();
        slots.shut = None;
        match store {
            Ok(store) => {
                let changed = self.changed.clone();
                slots.unopened.remove(drive);
                slots.open.insert(
                    drive.to_string(),
                    Arc::new(Moving {
                        drive: store,
                        changed,
                    }),
                );
            }
            Err(why) => {
                slots.open.remove(drive);
                slots.unopened.insert(drive.to_string(), why);
            }
        }
    }

    /// The open store of `drive`, where it is open.
    pub fn open_store(&self, drive: &str) -> Option<Arc<dyn DriveStore>> {
        self.held().open.get(drive).cloned()
    }

    /// Each drive whose store did not open, with why, in order of the
    /// drive's id.
    pub fn closed(&self) -> Vec<(String, String)> {
        self.held()
            .unopened
            .iter()
            .map(|(drive, why)| (drive.clone(), why.clone()))
            .collect()
    }

    /// Forgets why the store of each drive not among `served` did not
    /// open, once flume host no longer serves the drive.
    fn forget_unserved(&self, served: &[String]) {
        self.held()
            .unopened
            .retain(|drive, _| served.contains(drive));
    }

    /// Each open store, by its drive, in order of the drive's id.
    pub fn open_stores(&self) -> Vec<(String, Arc<dyn DriveStore>)> {
        self.held()
            .open
            .iter()
            .map(|(drive, store)| (drive.clone(), store.clone()))
            .collect()
    }

    /// Every store shut, as flume host's stop shuts them, each read and
    /// commit then refused with `why`.
    fn shut(&self, why: &str) {
        let mut slots = self.held();
        slots.open.clear();
        slots.unopened.clear();
        slots.shut = Some(why.to_string());
    }

    fn held(&self) -> std::sync::MutexGuard<'_, Slots> {
        self.slots
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// `build`'s cores, each taking the slots' stores as they stand when
    /// it reads them.
    pub fn cores(self: &Arc<Opened>, build: Build) -> Build {
        let opened = self.clone();
        Arc::new(move || {
            build().map(|core| core.with_drives(opened.clone() as Arc<dyn DriveStores>))
        })
    }
}

impl DriveStores for Opened {
    /// The open store of `drive`, or [`Shut`] naming the drive and why it
    /// is not open.
    fn store(&self, drive: &str) -> Arc<dyn DriveStore> {
        let slots = self.held();
        if let Some(store) = slots.open.get(drive) {
            return store.clone();
        }
        let why = slots
            .unopened
            .get(drive)
            .cloned()
            .or_else(|| slots.shut.clone())
            .unwrap_or_else(|| "flume host serves no such drive".into());
        Arc::new(Shut::new(drive, &why))
    }

    fn drives(&self) -> Result<Vec<String>, String> {
        Ok(self.held().open.keys().cloned().collect())
    }
}

/// flume host's open store, each commit it takes moving `changed`.
struct Moving {
    drive: Arc<dyn DriveStore>,
    changed: watch::Sender<u64>,
}

impl DriveStore for Moving {
    fn id(&self) -> &str {
        self.drive.id()
    }

    fn places(&self) -> Result<Vec<flume_seams::PlaceFacts>, String> {
        self.drive.places()
    }

    fn place(&self, id: &str) -> Result<Option<flume_seams::PlaceFacts>, String> {
        self.drive.place(id)
    }

    fn unanswered(&self) -> Result<Vec<flume_seams::MoveFacts>, String> {
        self.drive.unanswered()
    }

    fn commit(&self, events: &[flume_seams::Event]) -> Result<u64, String> {
        let taken = self.drive.commit(events)?;
        if taken > 0 {
            self.changed
                .send_modify(|moves| *moves = moves.wrapping_add(1));
        }
        Ok(taken)
    }
}

/// flume's store of a drive while flume host has it not open: each read
/// and each commit refused, naming the drive and why.
pub struct Shut {
    id: String,
    drive: String,
    why: String,
}

impl Shut {
    /// The store of `drive`, not open for `why`.
    pub fn new(drive: &str, why: &str) -> Shut {
        Shut {
            id: flume_core::drive::store_id_of(drive),
            drive: drive.to_string(),
            why: why.to_string(),
        }
    }

    fn refused<T>(&self) -> Result<T, String> {
        Err(format!(
            "flume's store {} of the drive {} is not open: {}",
            self.id, self.drive, self.why
        ))
    }
}

impl DriveStore for Shut {
    fn id(&self) -> &str {
        &self.id
    }

    fn places(&self) -> Result<Vec<flume_seams::PlaceFacts>, String> {
        self.refused()
    }

    fn place(&self, _: &str) -> Result<Option<flume_seams::PlaceFacts>, String> {
        self.refused()
    }

    fn unanswered(&self) -> Result<Vec<flume_seams::MoveFacts>, String> {
        self.refused()
    }

    fn commit(&self, _: &[flume_seams::Event]) -> Result<u64, String> {
        self.refused()
    }
}

/// flume host's lead of flume's stores, one for each drive it serves:
/// `local`, each drive that an attachment of the host names, and each
/// drive that a held place's document names, which this process alone
/// opens through weir-resident, each with the `host.toml`
/// that attaches its drive, its end on the resident's tracker under a
/// child of the resident's token, held in flume host's slots while it is
/// open, and each brought into line by the core built afresh for each run
/// through [`Tasks::core`], which takes the slots' stores
/// (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate,
/// a-tool-opens-its-store-for-a-drive-through-weir-resident,
/// flume-host-serves-each-drive-an-attachment-or-a-held-place-names).
pub struct DriveLead {
    build: Build,
    state: std::path::PathBuf,
    tasks: Tasks,
    opened: Arc<Opened>,
    /// The host's attachments, which name the drives it serves beside
    /// `local` and its held places' drives, attach each one's store and
    /// name the host's id for it; none for a lead whose host is not
    /// attached.
    accounts: Option<crate::host::attach::Accounts>,
    opening: tokio::sync::Mutex<()>,
    /// Each store the lead opened, by its drive.
    drives: tokio::sync::Mutex<BTreeMap<String, Led>>,
    /// The wait on each open store's moves with no answer, which the
    /// profile gives, by its drive, and why the last try to take each
    /// failed.
    moves: tokio::sync::Mutex<BTreeMap<String, crate::profiles::MovesWait>>,
    unwatched: tokio::sync::Mutex<BTreeMap<String, String>>,
    /// Each move of a place a store does not hold that the last run of the
    /// moves read, by its id, so its line is said once while it stands.
    strays: tokio::sync::Mutex<BTreeSet<String>>,
}

/// A store the lead opened, as the drive store's profile gives it, and the
/// `host.toml` it was opened with, none where no file attached it.
#[derive(Clone)]
struct Led {
    store: Arc<crate::profiles::OpenDrive>,
    host_toml: Option<std::path::PathBuf>,
}

impl DriveLead {
    /// The lead, which opens its stores on `tasks`, their end once their
    /// token is cancelled, into the slots `opened`; `build`'s cores take
    /// the slots' stores.
    pub fn new(
        build: Build,
        state: std::path::PathBuf,
        tasks: Tasks,
        opened: Arc<Opened>,
    ) -> DriveLead {
        DriveLead {
            build: opened.cores(build),
            state,
            tasks,
            opened,
            accounts: None,
            opening: tokio::sync::Mutex::new(()),
            drives: tokio::sync::Mutex::new(BTreeMap::new()),
            moves: tokio::sync::Mutex::new(BTreeMap::new()),
            unwatched: tokio::sync::Mutex::new(BTreeMap::new()),
            strays: tokio::sync::Mutex::new(BTreeSet::new()),
        }
    }

    /// The lead, serving each drive that a `host.toml` of `accounts`
    /// names beside `local`, each store attached through the first file
    /// that names its drive, and each move's answer naming the host's id
    /// for its store's drive.
    pub fn with_accounts(mut self, accounts: crate::host::attach::Accounts) -> DriveLead {
        self.accounts = Some(accounts);
        self
    }

    /// Each drive flume host serves, as its attachments and its held
    /// places stand now, in order of its id: `local`, each drive that a
    /// `host.toml` names, and each drive that a held place's document
    /// names, which the core built afresh reads. Where the core cannot be
    /// built, the held places give none, and the run's keep says why.
    pub async fn served(&self) -> Vec<String> {
        let mut drives = BTreeSet::from([flume_core::drive::LOCAL_DRIVE.to_string()]);
        if let Some(accounts) = &self.accounts {
            drives.extend(accounts.drives());
        }
        let build = self.build.clone();
        if let Ok(Ok(held)) =
            core(&self.tasks, move || build().map(|core| core.held_drives())).await
        {
            drives.extend(held);
        }
        drives.into_iter().collect()
    }

    /// A wait on the moves with no answer of the store of `drive` the lead
    /// opened, as the profile gives it; or why there is none.
    pub async fn follow_moves(&self, drive: &str) -> Result<crate::profiles::MovesWait, String> {
        self.drives
            .lock()
            .await
            .get(drive)
            .ok_or_else(|| {
                format!(
                    "flume host has not opened flume's store {}",
                    flume_core::drive::store_id_of(drive)
                )
            })?
            .store
            .follow_moves()
    }

    /// The backend of the store of `drive` the lead opened, where it is
    /// open.
    #[cfg(test)]
    async fn backend(&self, drive: &str) -> Option<weir_resident::sync::Backend> {
        self.drives
            .lock()
            .await
            .get(drive)
            .map(|led| led.store.backend().clone())
    }

    /// The store of `drive` brought into line with the attachments as they
    /// stand now: opened where it is not, and where the lead opened it with
    /// another `host.toml` or another backend than the files give it now,
    /// shut and opened again with theirs, so its sync stops once no
    /// `host.toml` names the drive and starts once one does, with no
    /// restart of flume host. A store that the lead did not open is left as
    /// it is. The words saying why it is not open, which its slot then
    /// holds (a-store-syncs-with-its-object-while-host-toml-names-its-drive,
    /// a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it).
    async fn follow(&self, drive: &str) -> Result<(), String> {
        let attaching = match &self.accounts {
            Some(accounts) => accounts.attaching(drive),
            None => Ok(crate::host::attach::Attaching::default()),
        };
        let led = self.drives.lock().await.get(drive).cloned();
        match led {
            Some(led) => {
                if let Ok(attaching) = &attaching {
                    if attaching.holds(led.host_toml.as_deref(), led.store.backend()) {
                        return Ok(());
                    }
                }
                self.shut_one(drive, &led).await?;
            }
            None if self.opened.open_store(drive).is_some() => return Ok(()),
            None => {}
        }
        self.open_one(drive, attaching).await
    }

    /// Shuts the store `led` of `drive`, its slot holding why until it
    /// opens again; or the words naming its folder whose lock was still
    /// held, which its slot then holds, the next run opening it again.
    async fn shut_one(&self, drive: &str, led: &Led) -> Result<(), String> {
        self.drives.lock().await.remove(drive);
        self.moves.lock().await.remove(drive);
        self.opened.fill(
            drive,
            Err("flume host opens it again with the host's attachments as they stand".into()),
        );
        led.store.shut().await.inspect_err(|why| {
            self.opened.fill(drive, Err(why.clone()));
        })
    }

    /// Opens the store of `drive`, with what `attaching` gives, the
    /// `host.toml` that attaches it or none, into its slot; or the words
    /// saying why it did not open, which its slot then holds.
    async fn open_one(
        &self,
        drive: &str,
        attaching: Result<crate::host::attach::Attaching, String>,
    ) -> Result<(), String> {
        let attached = attaching.map(|attaching| attaching.attached);
        let host_toml = attached
            .as_ref()
            .ok()
            .and_then(|attached| attached.as_ref().map(|attached| attached.host_toml.clone()));
        let opened = match attached {
            Ok(attached) => {
                crate::profiles::drive_store(&self.state, drive, attached, &self.tasks).await
            }
            Err(why) => Err(why),
        };
        match opened {
            Ok(opened) => {
                let store = Arc::new(opened);
                self.drives.lock().await.insert(
                    drive.to_string(),
                    Led {
                        store: store.clone(),
                        host_toml,
                    },
                );
                self.moves.lock().await.remove(drive);
                self.opened.fill(drive, Ok(store));
                Ok(())
            }
            Err(why) => {
                self.opened.fill(drive, Err(why.clone()));
                Err(why)
            }
        }
    }
}

impl Keeps for DriveLead {
    /// Each store flume host serves, and each it opened before, brought
    /// into line with the attachments as they stand ([`DriveLead::follow`]).
    async fn open(&self) -> Vec<String> {
        let _one = self.opening.lock().await;
        let served = self.served().await;
        self.opened.forget_unserved(&served);
        let mut drives: BTreeSet<String> = served.into_iter().collect();
        drives.extend(self.drives.lock().await.keys().cloned());
        let mut refused = vec![];
        for drive in drives {
            if let Err(why) = self.follow(&drive).await {
                refused.push(format!(
                    "flume's store {} of the drive {drive} is not open: {why}",
                    flume_core::drive::store_id_of(&drive)
                ));
            }
        }
        refused
    }

    async fn open_drive(&self, drive: &str) -> Result<(), String> {
        let _one = self.opening.lock().await;
        if self.opened.open_store(drive).is_none()
            && !self.served().await.iter().any(|served| served == drive)
        {
            return Err(format!(
                "flume host serves no drive {drive}: no attachment of the host names it, and no place it holds names it"
            ));
        }
        self.follow(drive).await
    }

    async fn moves(&self) -> Result<(), Vec<String>> {
        let open: Vec<String> = self
            .opened
            .open_stores()
            .into_iter()
            .map(|(drive, _)| drive)
            .collect();
        // No store open does no move: why none opened is said once by the
        // run that tried.
        if open.is_empty() {
            return Ok(());
        }
        let mut refused = vec![];
        let mut strays = vec![];
        for drive in open {
            // The wait on the store's moves, taken again where it is not
            // held; its failure said once, and the moves done at each other
            // run meanwhile.
            let mut held = self.moves.lock().await;
            if !held.contains_key(&drive) {
                let mut unwatched = self.unwatched.lock().await;
                match self.follow_moves(&drive).await {
                    Ok(wait) => {
                        held.insert(drive.clone(), wait);
                        unwatched.remove(&drive);
                    }
                    Err(why) => {
                        if unwatched.get(&drive) != Some(&why) {
                            refused.push(format!(
                                "the wait on the moves of flume's store {} did not open: {why}; flume host does them at each of its other runs",
                                flume_core::drive::store_id_of(&drive)
                            ));
                        }
                        unwatched.insert(drive.clone(), why);
                    }
                }
            }
            // The moves marked seen before they are read, so that a move
            // committed during the run wakes the next.
            if let Some(wait) = held.get_mut(&drive) {
                wait.seen();
            }
            drop(held);
            let build = self.build.clone();
            let host = self
                .accounts
                .as_ref()
                .and_then(|accounts| accounts.host_of(&drive));
            let of = drive.clone();
            let done = core(&self.tasks, move || {
                let core = build()?;
                core.answer_moves(&of, host.as_deref())
            })
            .await
            .and_then(|done| done);
            match done {
                Ok(done) => {
                    refused.extend(done.refused);
                    strays.extend(done.strays);
                }
                Err(why) => refused.push(why),
            }
        }
        // A move of a place a store does not hold is said once while it
        // stands, as a wait's failure is.
        let mut said = self.strays.lock().await;
        let standing: BTreeSet<String> = strays.iter().map(|(id, _)| id.clone()).collect();
        refused.extend(
            strays
                .into_iter()
                .filter(|(id, _)| !said.contains(id))
                .map(|(_, words)| words),
        );
        *said = standing;
        if refused.is_empty() {
            Ok(())
        } else {
            Err(refused)
        }
    }

    async fn keep(&self) -> Result<usize, Vec<String>> {
        let drives: Vec<String> = self
            .opened
            .open_stores()
            .into_iter()
            .map(|(drive, _)| drive)
            .collect();
        // No store open keeps none: why none opened is said once by the
        // run that tried.
        if drives.is_empty() {
            return Ok(0);
        }
        let build = self.build.clone();
        core(&self.tasks, move || {
            let kept = build().map_err(|why| vec![why])?.keep_drives(&drives);
            if kept.refused.is_empty() {
                Ok(kept.committed.len())
            } else {
                Err(kept.refused)
            }
        })
        .await
        .map_err(|why| vec![why])?
    }

    async fn document(&self) -> Result<String, String> {
        let open = self.opened.open_stores();
        let closed: Vec<serde_json::Value> = self
            .opened
            .closed()
            .into_iter()
            .map(|(drive, why)| {
                serde_json::json!({
                    "store": flume_core::drive::store_id_of(&drive),
                    "drive": drive,
                    "why": why,
                })
            })
            .collect();
        core(&self.tasks, move || {
            let mut stores = vec![];
            for (drive, store) in open {
                stores.push(serde_json::json!({
                    "store": store.id(),
                    "drive": drive,
                    "places": store.places()?,
                }));
            }
            serde_json::to_string(&serde_json::json!({ "stores": stores, "closed": closed }))
                .map_err(|error| error.to_string())
        })
        .await?
    }

    async fn moved(&self, stop: &CancellationToken) {
        let mut held = self.moves.lock().await;
        if held.is_empty() {
            drop(held);
            std::future::pending::<()>().await;
            return;
        }
        let drives: Vec<String> = held.keys().cloned().collect();
        let (woke, at, _) =
            futures::future::select_all(held.values_mut().map(|wait| Box::pin(wait.changed(stop))))
                .await;
        if woke.is_err() {
            held.remove(&drives[at]);
        }
    }

    /// Lets each store go: its end shuts it, its session drained, and the
    /// resident's tracker waits on that end.
    async fn close(&self) {
        self.opened.shut("flume host has stopped");
        self.moves.lock().await.clear();
        self.drives.lock().await.clear();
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

/// flume host's start, then its serving on `tasks` until their token is
/// cancelled. flume's store of each drive it serves, in the state folder
/// `state`, each drive that a `host.toml` of `accounts` names among them,
/// is opened into the slots that each core flume host builds takes, and
/// only then is its socket bound at `socket`, so no ask reaches flume host
/// before its stores are open. Then the lead of the stores, the socket's
/// server, the watch, with `every` as its bound, and the task that reads
/// the host's capacity and holds a socket to the cloud of each account the
/// host is attached to ([`crate::host::socket::carry`]), each run as a
/// task of `tasks`
/// (flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once,
/// a-host-has-no-runner). The repositories a client gave each drive are
/// read from `repositories.json` in `state` at its start, a file that does
/// not read said in one line, and the one holder of them is handed to the
/// socket's server, which takes the asks that change them, and to each
/// socket to the cloud, which sends them
/// (a-connected-host-registers-the-repositories-its-configuration-gives-each-drive,
/// flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
/// `lines` writes each line whole: each task's
/// words follow `flume host:` ([`subject`]), and each line about the cloud
/// starts with its time. The words that kept it from serving: the store
/// of `local` that does not open refuses flume host's start, and the
/// host's service manager starts it again. The store of another drive
/// that does not open stays closed with its words, which the lead's first
/// run says, and holds back no other
/// (flume-host-opens-its-store-before-it-binds-its-socket).
#[allow(clippy::too_many_arguments)]
pub async fn serves<Q: Subscribes>(
    build: Build,
    queue: Q,
    every: Seconds,
    state: &std::path::Path,
    socket: &std::path::Path,
    accounts: crate::host::attach::Accounts,
    tasks: &Tasks,
    lines: Say,
) -> Result<(), String> {
    let say = subject(lines.clone());
    // flume host's slots of its open stores, which each core it builds
    // takes (reads-go-through-the-resident), each commit they take moving
    // `changed`.
    let (changed, following) = watch::channel(0u64);
    let opened = Arc::new(Opened::moving(changed.clone()));
    let keeps = DriveLead::new(
        build.clone(),
        state.to_path_buf(),
        tasks.clone(),
        opened.clone(),
    )
    .with_accounts(accounts.clone());
    keeps
        .open_drive(flume_core::drive::LOCAL_DRIVE)
        .await
        .map_err(|why| {
            format!(
                "flume's store of the drive local did not open, so flume host does not serve: {why}"
            )
        })?;
    // Each other store that does not open stays closed in its slot with its
    // words, which the lead's first run says as it opens it again.
    keeps.open().await;
    // The repositories a client gave each drive, as flume host kept them
    // before it stopped, given to the socket's server, which takes the
    // asks that change them, and to each socket to the cloud.
    let (holder, unread) = crate::host::repositories::Repositories::over(state);
    let repositories = Arc::new(holder);
    if let Some(words) = unread {
        lines(&crate::host::socket::line(
            &weir_resident::tasks::Clock::system(),
            &words,
        ));
    }
    let listener = crate::served::bind(socket)?;
    say(&format!(
        "flume {} keeps watch over the host, settling at each change its merge queue's subscription hears and at least every {every} seconds, and serves status on {}",
        crate::VERSION,
        socket.display()
    ));
    match crate::served::watch_state(state, changed.clone()) {
        Ok(events) => {
            tasks.spawn(move |stop| async move {
                let _events = events;
                stop.cancelled().await;
            });
        }
        Err(words) => say(&format!(
            "{words}; status is read again only after a settle"
        )),
    }
    let (store_asks, asked) = mpsc::unbounded_channel();
    {
        let changes = changed.subscribe();
        let say = say.clone();
        tasks.spawn(move |stop| async move {
            lead(&keeps, changes, asked, stop, say).await;
        });
    }
    {
        let reads = Arc::new(
            crate::served::CoreReads::with_store(
                opened.cores(build.clone()),
                tasks.clone(),
                store_asks,
                opened.clone(),
            )
            .stamping(state),
        );
        let served = tasks.clone();
        let say = say.clone();
        let given = repositories.clone();
        tasks.spawn(move |_| async move {
            crate::served::serve(listener, reads, given, following, &served, say).await;
        });
    }
    {
        // The host's capacity, read at once and at each move of `changed`,
        // carried on a socket to the cloud of each account the host is
        // attached to; none where it is attached to none.
        let cores = opened.cores(build.clone());
        let changes = changed.subscribe();
        let carrying = tasks.clone();
        tasks.spawn(move |_| async move {
            crate::host::socket::carry(cores, accounts, repositories, changes, carrying, lines)
                .await;
        });
    }
    {
        let watch = Watch::new(opened.cores(build), every, say.clone(), tasks.clone());
        let ran = tasks.clone();
        tasks.spawn(move |_| async move {
            run(
                &watch,
                queue,
                Duration::from_secs(every),
                changed,
                &ran,
                say,
            )
            .await;
        });
    }
    Ok(())
}

/// `flume host`: the host's resident over its own core and the merge
/// queue's subscription, holding its lock, then serving as [`serves`]
/// starts it until a SIGTERM or a SIGINT, on weir-resident's runtime,
/// every task on one [`Tasks`] and the core's calls on its blocking pool,
/// bounded by [`BLOCKING`]
/// (the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock);
/// the words that kept it from running otherwise.
pub fn host<Q: Subscribes>(build: Build, queue: Q, every: Seconds) -> Result<(), String> {
    let state = crate::host::config::flume_state()?;
    let _lock = lock(&state)?;
    let socket = crate::served::socket()?;
    // The host's attachments, each store's sync signed by the host's key,
    // which the credential store gives only when a sync asks a token.
    let accounts = crate::host::attach::Accounts::of_host()?;
    let runtime = weir_resident::tasks::runtime(BLOCKING)
        .map_err(|error| format!("building flume host's runtime: {error}"))?;
    let ran = runtime.block_on(async {
        use tokio::signal::unix::{signal, SignalKind};
        let mut terminate = signal(SignalKind::terminate())
            .map_err(|error| format!("listening for SIGTERM: {error}"))?;
        let mut interrupt = signal(SignalKind::interrupt())
            .map_err(|error| format!("listening for SIGINT: {error}"))?;
        let tasks = Tasks::new();
        let lines: Say = Arc::new(|line| eprintln!("{line}"));
        let say = subject(lines.clone());
        let served = serves(
            build, queue, every, &state, &socket, accounts, &tasks, lines,
        );
        if let Err(why) = served.await {
            tasks.stop().await;
            return Err(why);
        }
        tokio::select! {
            _ = terminate.recv() => {}
            _ = interrupt.recv() => {}
        }
        tasks.stop().await;
        say("stopped");
        Ok(())
    });
    let _ = std::fs::remove_file(&socket);
    ran
}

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
        let tasks = Tasks::new();
        let stop = tasks.token().clone();
        let handle = tokio::spawn(async move {
            let (changed, _) = watch::channel(0);
            run(&settles, queue, MINUTE, changed, &tasks, quiet()).await
        });
        (stop, handle)
    }

    /// A store that counts its runs, opens only once `opens` lets it, says
    /// each run's commit refused while `refuses` does, and moves `stirs`,
    /// where it holds one, at the end of each run, as a change heard while
    /// it ran.
    #[derive(Default)]
    struct Kept {
        runs: Mutex<usize>,
        acts: Mutex<usize>,
        opens: Mutex<bool>,
        refuses: Mutex<bool>,
        stirs: Mutex<Option<watch::Sender<u64>>>,
        said: Mutex<Vec<String>>,
    }

    impl Keeps for Arc<Kept> {
        async fn open(&self) -> Vec<String> {
            if *self.opens.lock().unwrap() {
                vec![]
            } else {
                vec!["flume's store flume_local is not open: another leader holds its lock".into()]
            }
        }

        async fn open_drive(&self, _: &str) -> Result<(), String> {
            match self.open().await.pop() {
                None => Ok(()),
                Some(why) => Err(why),
            }
        }

        /// No store is open while it does not open, so a run does no move.
        async fn moves(&self) -> Result<(), Vec<String>> {
            if !*self.opens.lock().unwrap() {
                return Ok(());
            }
            *self.acts.lock().unwrap() += 1;
            Ok(())
        }

        /// No store is open while it does not open, so a run keeps none.
        async fn keep(&self) -> Result<usize, Vec<String>> {
            if !*self.opens.lock().unwrap() {
                return Ok(0);
            }
            *self.runs.lock().unwrap() += 1;
            // A run takes a moment, so a settle can be heard meanwhile.
            sleep(Duration::from_secs(5)).await;
            if let Some(stirs) = self.stirs.lock().unwrap().as_ref() {
                stirs.send_modify(|moves| *moves += 1);
            }
            if *self.refuses.lock().unwrap() {
                Err(vec![
                    "flume's store refused the events of the place one".into(),
                    "flume's store refused the events of the place two".into(),
                ])
            } else {
                Ok(1)
            }
        }

        async fn document(&self) -> Result<String, String> {
            let closed = self.open().await;
            Ok(format!(
                r#"{{"store":"flume_local","runs":{},"closed":{closed:?}}}"#,
                self.runs()
            ))
        }

        async fn moved(&self, _: &CancellationToken) {
            std::future::pending::<()>().await;
        }

        async fn close(&self) {}
    }

    impl Kept {
        fn runs(&self) -> usize {
            *self.runs.lock().unwrap()
        }
    }

    #[tokio::test(start_paused = true)]
    async fn it_brings_the_store_into_line_at_start_and_after_each_settle() {
        let settles = Counted::new(&[]);
        let kept = Arc::new(Kept::default());
        *kept.opens.lock().unwrap() = true;
        let tasks = Tasks::new();
        let stop = tasks.token().clone();
        let (changed, changes) = watch::channel(0u64);
        let (asks, asked) = mpsc::unbounded_channel();
        let said = kept.clone();
        let say: Say = Arc::new(move |words| said.said.lock().unwrap().push(words.to_string()));
        let leading = {
            let kept = kept.clone();
            let stop = stop.clone();
            let say = say.clone();
            tokio::spawn(async move { lead(&kept, changes, asked, stop, say).await })
        };
        let running = {
            let settles = settles.clone();
            tokio::spawn(async move {
                run(
                    &settles,
                    Driven::default(),
                    MINUTE,
                    changed,
                    &tasks,
                    quiet(),
                )
                .await
            })
        };
        sleep(Duration::from_secs(1)).await;
        // The run at its start began; the settle at once was heard while
        // it ran, which makes one run more once it is done.
        assert_eq!((settles.count(), kept.runs()), (1, 1), "at once");
        sleep(Duration::from_secs(10)).await;
        assert_eq!(kept.runs(), 2, "one run after the settle heard meanwhile");
        sleep(MINUTE).await;
        assert_eq!(
            (settles.count(), kept.runs()),
            (2, 3),
            "after the backstop's settle"
        );
        // A read ask runs once more, then answers; its run does no
        // member's move.
        let acts = *kept.acts.lock().unwrap();
        assert_eq!(acts, 3, "each run of the lead's own does the moves");
        let (answer, answered) = oneshot::channel();
        asks.send(LeadAsk::Read(answer)).unwrap();
        let document = answered.await.unwrap().unwrap();
        assert_eq!(kept.runs(), 4, "the run a read ask makes");
        assert!(document.contains(r#""runs":4"#), "{document}");
        assert_eq!(*kept.acts.lock().unwrap(), acts, "the moves a read did");
        // Each refused commit is one line of its own, tried again at the
        // next.
        *kept.refuses.lock().unwrap() = true;
        sleep(MINUTE).await;
        assert_eq!(kept.runs(), 5);
        let refused: Vec<String> = kept
            .said
            .lock()
            .unwrap()
            .iter()
            .filter(|line| line.contains("refused the events") && line.contains("tried again"))
            .cloned()
            .collect();
        assert!(
            refused.len() == 2
                && refused[0].contains("place one")
                && refused[1].contains("place two"),
            "{refused:?}"
        );
        // A store that cannot be opened is said once, and runs nothing.
        *kept.opens.lock().unwrap() = false;
        *kept.refuses.lock().unwrap() = false;
        sleep(MINUTE * 2).await;
        assert_eq!(kept.runs(), 5, "no run of a store that is not open");
        let unopened = kept
            .said
            .lock()
            .unwrap()
            .iter()
            .filter(|line| line.contains("not open"))
            .count();
        assert_eq!(unopened, 1, "the store not opened, said once");
        // A read still answers the document, which names the store that
        // is not open and why.
        let (answer, answered) = oneshot::channel();
        asks.send(LeadAsk::Read(answer)).unwrap();
        let document = answered.await.unwrap().unwrap();
        assert!(document.contains("another leader"), "{document}");
        stop.cancel();
        running.await.unwrap();
        leading.await.unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn a_read_waits_on_no_change_heard_after_it() {
        // Each run of the lead hears a change while it runs, as writes to
        // the held state that keep coming make: a read ask is answered
        // after the run that the change heard before it calls for and its
        // own, and waits on no change heard after it.
        let kept = Arc::new(Kept::default());
        *kept.opens.lock().unwrap() = true;
        let stop = CancellationToken::new();
        let (changed, changes) = watch::channel(0u64);
        *kept.stirs.lock().unwrap() = Some(changed);
        let (asks, asked) = mpsc::unbounded_channel();
        let leading = {
            let kept = kept.clone();
            let stop = stop.clone();
            tokio::spawn(async move { lead(&kept, changes, asked, stop, quiet()).await })
        };
        // The run at the start is in flight, and hears a change.
        sleep(Duration::from_secs(1)).await;
        assert_eq!(kept.runs(), 1, "the run at the start");
        let (answer, answered) = oneshot::channel();
        asks.send(LeadAsk::Read(answer)).unwrap();
        let document = tokio::time::timeout(MINUTE * 60, answered)
            .await
            .expect("a read answered while changes keep coming")
            .unwrap()
            .unwrap();
        // The run at the start, the run its change calls for, and the
        // read's own.
        assert!(document.contains(r#""runs":3"#), "{document}");
        stop.cancel();
        leading.await.unwrap();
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
    async fn a_panic_in_the_core_is_said_and_the_watch_goes_on() {
        let said: Arc<Mutex<Vec<String>>> = Arc::default();
        let saying = said.clone();
        let say: Say = Arc::new(move |words| saying.lock().unwrap().push(words.to_string()));
        let tasks = Tasks::new();
        let build: Build =
            Arc::new(|| -> Result<flume_core::Engine, String> { panic!("a core that panics") });
        let watching = Watch::new(build, 60, say.clone(), tasks.clone());
        let (changed, mut settled) = watch::channel(0);
        let ran = tasks.clone();
        let handle = tokio::spawn(async move {
            run(&watching, Driven::default(), MINUTE, changed, &ran, say).await
        });
        settled.changed().await.expect("the settle at once");
        settled
            .changed()
            .await
            .expect("the backstop's settle after it");
        tasks.token().cancel();
        handle
            .await
            .expect("the watch ends at its stop, not at the panic");
        let said = said.lock().unwrap().clone();
        let panicked = said
            .iter()
            .filter(|words| {
                words.contains(
                    "the watch's settle was not asked: the core panicked: a core that panics",
                )
            })
            .count();
        assert_eq!(panicked, 2, "{said:?}");
    }

    /// A store whose every call panics, as a store's call on the core's
    /// pool may.
    struct Panics;

    impl DriveStore for Panics {
        fn id(&self) -> &str {
            "flume_local"
        }

        fn places(&self) -> Result<Vec<flume_seams::PlaceFacts>, String> {
            panic!("a store that panics")
        }

        fn place(&self, _: &str) -> Result<Option<flume_seams::PlaceFacts>, String> {
            panic!("a store that panics")
        }

        fn unanswered(&self) -> Result<Vec<flume_seams::MoveFacts>, String> {
            panic!("a store that panics")
        }

        fn commit(&self, _: &[flume_seams::Event]) -> Result<u64, String> {
            panic!("a store that panics")
        }
    }

    /// The host's attachments in the scratch folder `accounts` under
    /// `state`, a key store in memory signing their syncs.
    fn accounts_in(state: &std::path::Path) -> crate::host::attach::Accounts {
        crate::host::attach::Accounts {
            folder: state.join("accounts"),
            keys: Arc::new(crate::host::attach::tests::MemoryKeys::default()),
            words: crate::host::attach::words().expect("the calls' words"),
        }
    }

    /// The attachments of a host that is not attached: an accounts folder
    /// under `state` that holds no file.
    fn no_accounts(state: &std::path::Path) -> crate::host::attach::Accounts {
        accounts_in(state)
    }

    /// A core over the fakes, its store `store` and its drive `drive`, as
    /// `profiles::core` builds one with the socket's drive.
    fn fake_core(
        store: Arc<flume_fakes::FakeStore>,
        drive: Arc<flume_fakes::FakeDriveStore>,
    ) -> Build {
        use flume_fakes::*;
        Arc::new(move || {
            let host = Arc::new(FakeHost::default());
            Ok(flume_core::Engine::new(
                Arc::new(FakeResolver::new(Arc::new(FakeKinds::default()))),
                Arc::new(FakeTerminal::new(host.clone())),
                store.clone(),
                Arc::new(FakeDriveStores::with_local(drive.clone())),
                Arc::new(FakeHistory::new(FakeGit::new())),
                host,
                flume_core::Defaults {
                    settings: flume_seams::Settings::default(),
                    send_backs: 2,
                },
            ))
        })
    }

    #[test]
    fn flume_hosts_cores_take_its_open_store() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            // A place whose launch the open store holds, and the drive a
            // command's core is built with, which holds nothing.
            let id = flume_seams::PlaceId::new("/r/places/fix--one");
            let mut held = flume_conformance::scenario::sample_held(&id, "/r");
            held.trace = Some(flume_seams::TraceHeld {
                trace: "0af7651916cd43dd8448eb211c80319c".into(),
                span: "b7ad6b7169203331".into(),
                from: 1_764_494_100,
                ended: None,
            });
            // Its code stage stopped short in its first run, needing an
            // answer: the store holds the run and its end, as the start and
            // the write that read the end committed them.
            held.stages[0].state = flume_seams::StageState::EndedShort;
            held.stages[0].starts = 1;
            held.ends.push(flume_seams::EndHeld {
                of: flume_seams::EndOf::Stage {
                    stage: "code".into(),
                    start: 1,
                    state: flume_seams::StageState::EndedShort,
                    quiet_from: None,
                    answered: 0,
                    end: Box::new(flume_seams::StageEnd {
                        words: Some("Which drive?".into()),
                        needs: Some(flume_seams::StopKind::NeedsAnswer),
                        ..flume_seams::StageEnd::default()
                    }),
                },
                read_at: 1_764_494_400,
                deliveries: vec![],
                noticing: vec![],
                answer: None,
                claim: None,
            });
            let run = "019ad4a2-7c3e-7b10-8f2a-3c5d6e7f8a9b";
            let open = Arc::new(flume_fakes::FakeDriveStore::default());
            open.seed(&[
                flume_core::drive::launched_of(&held).expect("a launch"),
                flume_core::drive::started_of(&held, "code", 1, run, 1_764_494_200).expect("a run"),
                flume_core::drive::stage_ended_of(
                    &held,
                    run,
                    1,
                    flume_seams::StageState::EndedShort,
                    1_764_494_400,
                )
                .expect("its end"),
            ]);
            let store = Arc::new(flume_fakes::FakeStore::default());
            store.put(&id, held);
            let socket = Arc::new(flume_fakes::FakeDriveStore::default());
            let build = fake_core(store, socket.clone());
            let opened = Arc::new(Opened::default());
            let cores = opened.cores(build.clone());
            let reads = |cores: Build, id: flume_seams::PlaceId| {
                kit.tasks()
                    .core(move || cores().expect("a core").held(&id).is_some())
            };
            assert!(!reads(cores.clone(), id.clone()).await, "read while shut");
            opened.fill(flume_core::drive::LOCAL_DRIVE, Ok(open.clone()));
            assert!(reads(cores.clone(), id.clone()).await, "read once open");
            // The lead's core brings the slot's store into line with the
            // place's question alone, and commits nothing to the core's own
            // drive.
            let lead = DriveLead::new(
                build,
                std::path::PathBuf::new(),
                kit.tasks().clone(),
                opened,
            );
            assert!(lead.keep().await.is_ok_and(|commits| commits == 1));
            let taken = open.taken();
            assert_eq!(
                taken.last().map(|events| events
                    .iter()
                    .map(flume_seams::Event::name)
                    .collect::<Vec<_>>()),
                Some(vec!["v1.QuestionAsked"]),
                "the lead's commit"
            );
            assert_eq!(socket.log.calls(), Vec::<String>::new());
        });
    }

    #[test]
    fn a_status_after_a_commit_shows_it() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            // A place whose document the held state holds, and whose
            // launch flume host's open store does not hold yet.
            let id = flume_seams::PlaceId::new("/r/places/fix--one");
            let mut held = flume_conformance::scenario::sample_held(&id, "/r");
            held.trace = Some(flume_seams::TraceHeld {
                trace: "0af7651916cd43dd8448eb211c80319c".into(),
                span: "b7ad6b7169203331".into(),
                from: 1_764_494_100,
                ended: None,
            });
            let launch = flume_core::drive::launched_of(&held).expect("a launch");
            let store = Arc::new(flume_fakes::FakeStore::default());
            store.put(&id, held);
            // Each status read builds the core once.
            let reads = Arc::new(AtomicUsize::new(0));
            let build: Build = {
                let (core, reads) = (fake_core(store, Arc::default()), reads.clone());
                Arc::new(move || {
                    reads.fetch_add(1, Ordering::SeqCst);
                    core()
                })
            };
            let (changed, following) = watch::channel(0u64);
            let opened = Arc::new(Opened::moving(changed));
            opened.fill(
                flume_core::drive::LOCAL_DRIVE,
                Ok(Arc::new(flume_fakes::FakeDriveStore::default())),
            );
            let (asks, _led) = mpsc::unbounded_channel();
            let served = Arc::new(crate::served::CoreReads::with_store(
                opened.cores(build),
                kit.tasks().clone(),
                asks,
                opened.clone(),
            ));
            let socket = kit.state().join("host.sock");
            let listener = crate::served::bind(&socket).expect("the socket");
            let tasks = kit.tasks().scope();
            let serving = tasks.clone();
            let (holder, _) = crate::host::repositories::Repositories::over(kit.state());
            let given = Arc::new(holder);
            tasks.spawn(move |_| async move {
                crate::served::serve(
                    listener,
                    served,
                    given,
                    following,
                    &serving,
                    Arc::new(|_| {}),
                )
                .await;
            });
            let status = |socket: std::path::PathBuf| {
                kit.tasks().core(move || {
                    crate::served::status_at(&socket, &crate::served::Asked::default())
                        .expect("flume host answers")
                })
            };
            let before = status(socket.clone()).await;
            assert!(!before.contains("fix--one"), "{before}");
            assert_eq!(status(socket.clone()).await, before, "the kept status");
            assert_eq!(reads.load(Ordering::SeqCst), 1, "no change, so one read");
            // A commit through flume host, then a status that shows it.
            let drive = crate::served::SocketDrive::new(Ok(socket.clone()), "local");
            let committed = kit.tasks().core(move || drive.commit(&[launch])).await;
            assert_eq!(committed, Ok(1));
            let after = status(socket.clone()).await;
            assert!(after.contains("fix--one"), "{after}");
            assert_eq!(
                reads.load(Ordering::SeqCst),
                2,
                "read again after the commit"
            );
            tasks.stop().await;
        });
    }

    /// A place launched as the store gives it.
    fn launched(id: &str) -> flume_seams::PlaceFacts {
        flume_seams::PlaceFacts::launched(
            id,
            None,
            flume_seams::LaunchFacts {
                name: "one".into(),
                kind: "flume/fix@1".into(),
                repository: None,
                branch: "fix/one".into(),
                base: "main".into(),
                launched_at: "2026-12-03T09:15:00Z".into(),
            },
        )
    }

    #[test]
    fn a_commit_asked_at_once_after_flume_host_serves() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            // flume host's start, as `host` makes it, in the kit's state
            // folder: once it serves, its store is open, so a commit asked
            // at once on its socket is taken, with no wait and no retry.
            let socket = kit.state().join("host.sock");
            let tasks = kit.tasks().scope();
            serves(
                fake_core(Arc::default(), Arc::default()),
                Driven::default(),
                3600,
                kit.state(),
                &socket,
                no_accounts(kit.state()),
                &tasks,
                quiet(),
            )
            .await
            .expect("flume host serves");
            let drive = crate::served::SocketDrive::new(Ok(socket), "local");
            let place = launched("0af7651916cd43dd8448eb211c80319c");
            let asked = place.clone();
            let (committed, read) = kit
                .tasks()
                .core(move || {
                    (
                        drive.commit(&[asked.launched_event()]),
                        drive.place(&asked.id),
                    )
                })
                .await;
            assert_eq!(committed, Ok(1));
            assert_eq!(read, Ok(Some(place)));
            tasks.stop().await;
        });
    }

    #[test]
    fn a_store_that_does_not_open_refuses_flume_hosts_start() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            // Another process holds the store's folder, opened through
            // weir-resident as flume host opens it: flume host does not
            // start, its words name the folder, and it binds no socket.
            let _held = crate::profiles::drive_store(
                kit.state(),
                flume_core::drive::LOCAL_DRIVE,
                None,
                kit.tasks(),
            )
            .await
            .expect("the test holds the store");
            let socket = kit.state().join("host.sock");
            let tasks = kit.tasks().scope();
            let refused = serves(
                fake_core(Arc::default(), Arc::default()),
                Driven::default(),
                3600,
                kit.state(),
                &socket,
                no_accounts(kit.state()),
                &tasks,
                quiet(),
            )
            .await
            .expect_err("flume host's start is refused");
            let folder = kit.state().join("stores/flume_local");
            assert!(
                refused.contains("flume's store of the drive local did not open")
                    && refused.contains(&folder.display().to_string()),
                "{refused}"
            );
            assert!(!socket.exists(), "flume host bound its socket");
            tasks.stop().await;
        });
    }

    /// Each store that is not open refuses each read and commit, its
    /// words naming its drive and why; an open store of one drive opens
    /// no other's.
    #[test]
    fn a_shut_store_refuses_each_read_and_commit() {
        let opened = Opened::default();
        let refused = |drive: &str, why: &str| {
            let store = opened.store(drive);
            assert_eq!(store.id(), format!("flume_{drive}"));
            for answer in [
                store.places().map(drop),
                store.place("0af7651916cd43dd8448eb211c80319c").map(drop),
                store.unanswered().map(drop),
                store.commit(&[]).map(drop),
            ] {
                let words = answer.expect_err("a shut store refuses");
                assert!(
                    words.contains(&format!("of the drive {drive} is not open"))
                        && words.contains(why),
                    "{words}"
                );
            }
        };
        refused("local", "flume host has not opened it yet");
        opened.fill("local", Err("another process holds its folder".into()));
        refused("local", "another process holds its folder");
        opened.fill(
            "drv-a",
            Ok(Arc::new(flume_fakes::FakeDriveStore::new("flume_drv-a"))),
        );
        assert_eq!(opened.drives(), Ok(vec!["drv-a".to_string()]));
        refused("local", "another process holds its folder");
        refused("drv-b", "flume host serves no such drive");
        opened.shut("flume host has stopped");
        refused("drv-a", "flume host has stopped");
    }

    /// A fix of the conformance suite's world, its code stage begun and its
    /// agent lost, settled: the world, the place and its id in the store.
    fn a_lost_fix() -> (
        Arc<flume_conformance::engine::world::World>,
        flume_seams::PlaceId,
        String,
    ) {
        use flume_conformance::engine::{settling::fix_begun, world::World};
        let world = Arc::new(World::new());
        let id = fix_begun(&world, "one").expect("the fix begins");
        world
            .terminal
            .kill(&World::identity("fix", "one", "code", 1));
        world.settle(&id);
        let place = world
            .held(&id)
            .and_then(|held| held.trace)
            .expect("its trace")
            .trace;
        (world, id, place)
    }

    /// Cores over the world's fakes, as flume host builds them.
    fn world_cores(world: &Arc<flume_conformance::engine::world::World>) -> Build {
        let world = world.clone();
        Arc::new(move || Ok(world.engine()))
    }

    /// A member's move `made` on the question `question` of the place
    /// `place`.
    fn a_move(place: &str, question: &str, made: &str) -> flume_seams::MoveFacts {
        flume_seams::MoveFacts {
            id: "019ad3b0-1a00-7b11-8c22-3d44e55f6071".into(),
            place: place.into(),
            question: question.into(),
            r#move: made.into(),
            words: None,
            by: "member-7f3a".into(),
            made_at: "2026-11-30T09:30:00Z".into(),
            answer: None,
        }
    }

    /// The id of the lost wait's question of the store's place.
    fn lost_question(place: &flume_seams::PlaceFacts) -> Option<String> {
        place
            .questions
            .iter()
            .find(|question| question.key.starts_with("wait/lost/code/"))
            .map(|question| question.id.clone())
    }

    #[test]
    fn a_move_the_store_holds_wakes_the_lead() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let (world, _, place) = a_lost_fix();
            let opened = Arc::new(Opened::default());
            let keeps = DriveLead::new(
                world_cores(&world),
                kit.state().to_path_buf(),
                kit.tasks().clone(),
                opened.clone(),
            );
            assert_eq!(keeps.open().await, Vec::<String>::new(), "the store opens");
            // The open store holds the place's launch and its run, as its
            // acts committed them.
            let drive = opened.store(flume_core::drive::LOCAL_DRIVE);
            let events = world.drive.events();
            let seeding = drive.clone();
            kit.tasks()
                .core(move || seeding.commit(&events))
                .await
                .expect("the store takes them");
            let read = |drive: Arc<dyn DriveStore>, place: String| {
                kit.tasks()
                    .core(move || drive.place(&place).expect("the store").expect("the place"))
            };
            // A run of the lead asks the lost wait's question.
            let say: Say = Arc::new(|_| {});
            keep_once(&keeps, &mut BTreeSet::new(), &say, Run::Acting).await;
            let question = lost_question(&read(drive.clone(), place.clone()).await)
                .expect("the lead asked the lost wait's question");
            // The lead waits; no change moves and no read is asked.
            let mut answered = keeps
                .follow_moves(flume_core::drive::LOCAL_DRIVE)
                .await
                .expect("a wait on the moves");
            let (_changed, changes) = watch::channel(0u64);
            let (asks, asked) = mpsc::unbounded_channel();
            let stop = kit.tasks().token().child_token();
            let keeps = Arc::new(keeps);
            let leading = {
                let keeps = keeps.clone();
                let stop = stop.clone();
                tokio::spawn(async move { lead(&*keeps, changes, asked, stop, say).await })
            };
            // The lead's run at its start ends before the move is made: a
            // read's answer comes only after it, and a read does no move.
            // So only the wait on the moves can answer the move.
            let (reply, read_back) = oneshot::channel();
            asks.send(LeadAsk::Read(reply))
                .expect("the lead takes a read");
            read_back
                .await
                .expect("the lead answers the read")
                .expect("the store's document");
            // A member's drop, committed to the open store as its sync
            // would bring it, with no settle asked.
            let held = read(drive.clone(), place.clone()).await;
            let made = a_move(&place, &question, "drop");
            let event = held.made_event(&made);
            let committing = drive.clone();
            let before = tokio::time::Instant::now();
            kit.tasks()
                .core(move || committing.commit(&[event]))
                .await
                .expect("the store takes the move");
            // The move's answer wakes the wait once the lead commits it,
            // before the wait's minute.
            answered
                .until(&stop, |unanswered| {
                    (!unanswered.contains(&made.id)).then_some(())
                })
                .await
                .expect("the lead answered the move");
            assert!(
                tokio::time::Instant::now() - before < Duration::from_secs(60),
                "the lead woke at the wait's minute"
            );
            let held = read(drive.clone(), place.clone()).await;
            let answer = held.moves[0].answer.clone().expect("its answer");
            assert_eq!((answer.done, answer.words), (true, None));
            assert_eq!(
                held.ended.map(|ended| ended.outcome).as_deref(),
                Some("dropped")
            );
            stop.cancel();
            leading.await.expect("the lead ends at its stop");
        });
    }

    /// Attaches the host's accounts in `accounts` to `drives`, through one
    /// account's `host.toml` at an origin where nothing answers, so no
    /// store's sync leaves the host.
    fn attach_drives(accounts: &crate::host::attach::Accounts, drives: &[&str]) {
        crate::host::attach::tests::write_account_at(
            &accounts.folder,
            "acct-1",
            "http://127.0.0.1:9",
            drives,
        );
    }

    /// drive-stores' "The stores at the start": flume host's lead, over an
    /// attachment that names `drv-a` and a held place of `drv-b`, which no
    /// attachment names, opens the store of each beside `local`'s.
    #[test]
    fn flume_host_opens_the_store_of_each_drive_it_serves() {
        use flume_conformance::engine::world::{launch, World};
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            // A place of drv-b, launched while an attachment named it.
            let world = Arc::new(World::new());
            world.host.set_attached_drives(&["drv-b"]);
            world.drives.open("drv-b");
            let named = flume_seams::Launch {
                drive: Some("drv-b".into()),
                ..launch("fix", "one", Some("x"))
            };
            let answer = world.engine.launch(&named);
            assert!(answer.refusal().is_none(), "{answer:?}");
            // The host's attachment names drv-a alone now.
            let accounts = accounts_in(kit.state());
            attach_drives(&accounts, &["drv-a"]);
            let opened = Arc::new(Opened::default());
            let keeps = DriveLead::new(
                world_cores(&world),
                kit.state().to_path_buf(),
                kit.tasks().clone(),
                opened.clone(),
            )
            .with_accounts(accounts);
            assert_eq!(
                keeps.served().await,
                vec![
                    "drv-a".to_string(),
                    "drv-b".to_string(),
                    "local".to_string()
                ]
            );
            assert_eq!(keeps.open().await, Vec::<String>::new(), "the stores open");
            assert_eq!(
                opened.drives(),
                Ok(vec![
                    "drv-a".to_string(),
                    "drv-b".to_string(),
                    "local".to_string()
                ])
            );
            for drive in ["drv-a", "drv-b", "local"] {
                let folder = kit.state().join(format!("stores/flume_{drive}"));
                assert!(
                    folder.join(weir_resident::store::LEADER_LOCK).exists(),
                    "{} holds no leader's lock",
                    folder.display()
                );
            }
            keeps.close().await;
        });
    }

    /// drive-stores' "A store that does not open holds back no other": the
    /// lead over a held place of `drv-a` while the one `host.toml` does not
    /// read opens `local`'s store, holds `drv-a`'s closed with its words,
    /// gives both in its document, and opens `drv-a`'s at the run after the
    /// file goes.
    #[test]
    fn a_drives_store_that_does_not_open_holds_back_no_other() {
        use flume_conformance::engine::world::{launch, World};
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let world = Arc::new(World::new());
            world.host.set_attached_drives(&["drv-a"]);
            world.drives.open("drv-a");
            let named = flume_seams::Launch {
                drive: Some("drv-a".into()),
                ..launch("fix", "one", Some("x"))
            };
            let answer = world.engine.launch(&named);
            assert!(answer.refusal().is_none(), "{answer:?}");
            let accounts = accounts_in(kit.state());
            let file = accounts.folder.join("acct-0/host.toml");
            std::fs::create_dir_all(file.parent().expect("the account's folder"))
                .expect("the account's folder");
            std::fs::write(&file, "not toml [").expect("a host.toml that does not read");
            let opened = Arc::new(Opened::default());
            let keeps = DriveLead::new(
                world_cores(&world),
                kit.state().to_path_buf(),
                kit.tasks().clone(),
                opened.clone(),
            )
            .with_accounts(accounts);
            let refused = keeps.open().await;
            assert!(
                refused.len() == 1
                    && refused[0].contains("flume_drv-a")
                    && refused[0].contains(&file.display().to_string()),
                "{refused:?}"
            );
            assert_eq!(opened.drives(), Ok(vec!["local".to_string()]));
            let document: serde_json::Value =
                serde_json::from_str(&keeps.document().await.expect("the stores' document"))
                    .expect("the document's JSON");
            assert_eq!(document["stores"][0]["drive"], "local", "{document}");
            assert_eq!(document["stores"].as_array().map(Vec::len), Some(1));
            assert_eq!(document["closed"][0]["store"], "flume_drv-a", "{document}");
            let why = document["closed"][0]["why"].as_str().unwrap_or_default();
            assert!(why.contains(&file.display().to_string()), "{document}");
            let shut = opened.store("drv-a");
            let words = kit
                .tasks()
                .core(move || shut.places())
                .await
                .expect_err("drv-a's store is not open");
            assert!(words.contains("drv-a"), "{words}");
            // The file goes, and the next run opens drv-a's store.
            std::fs::remove_file(&file).expect("the file goes");
            assert_eq!(keeps.open().await, Vec::<String>::new(), "the stores open");
            assert_eq!(
                opened.drives(),
                Ok(vec!["drv-a".to_string(), "local".to_string()])
            );
            assert_eq!(opened.closed(), vec![]);
            keeps.close().await;
        });
    }

    /// drive-stores' "An attach while flume host runs" and "A drive no
    /// attachment names": the lead, started with no attachment, is asked to
    /// open the store of `drv-a` once a `host.toml` names it, as an ask that
    /// names the drive asks, and opens it; the store takes a place's launch
    /// and gives it back. A drive that no attachment and no held place
    /// names is refused, and no store is made for it.
    #[test]
    fn a_drive_attached_after_the_start_opens_at_the_ask_that_names_it() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let accounts = accounts_in(kit.state());
            let attaching = accounts.clone();
            let opened = Arc::new(Opened::default());
            let keeps = Arc::new(
                DriveLead::new(
                    fake_core(Arc::default(), Arc::default()),
                    kit.state().to_path_buf(),
                    kit.tasks().clone(),
                    opened.clone(),
                )
                .with_accounts(accounts),
            );
            assert_eq!(
                keeps.open().await,
                Vec::<String>::new(),
                "local's store opens"
            );
            let (_changed, changes) = watch::channel(0u64);
            let (asks, asked) = mpsc::unbounded_channel();
            let stop = kit.tasks().token().child_token();
            let leading = {
                let keeps = keeps.clone();
                let stop = stop.clone();
                tokio::spawn(async move { lead(&*keeps, changes, asked, stop, quiet()).await })
            };
            // The host is attached once flume host runs.
            attach_drives(&attaching, &["drv-a"]);
            let open = |drive: &str| {
                let (answer, answered) = oneshot::channel();
                asks.send(LeadAsk::Open(drive.to_string(), answer))
                    .expect("the lead takes the ask");
                answered
            };
            open("drv-a")
                .await
                .expect("the lead answers")
                .expect("drv-a's store opens");
            assert_eq!(
                opened.drives(),
                Ok(vec!["drv-a".to_string(), "local".to_string()])
            );
            let place = launched("0af7651916cd43dd8448eb211c80319c");
            let (asked_place, store) = (place.clone(), opened.store("drv-a"));
            let (committed, read) = kit
                .tasks()
                .core(move || {
                    (
                        store.commit(&[asked_place.launched_event()]),
                        store.place(&asked_place.id),
                    )
                })
                .await;
            assert_eq!(committed, Ok(1));
            assert_eq!(read, Ok(Some(place)));
            let refused = open("drv-z")
                .await
                .expect("the lead answers")
                .expect_err("no store of drv-z opens");
            assert!(refused.contains("drv-z"), "{refused}");
            assert!(
                !kit.state().join("stores/flume_drv-z").exists(),
                "a store's folder made for drv-z"
            );
            stop.cancel();
            leading.await.expect("the lead ends at its stop");
        });
    }

    /// drive-stores' "A host.toml moved aside, then written again": the
    /// lead syncs `drv-a`'s store with the cloud while the one `host.toml`
    /// names the drive. Once the file is moved aside, its next run opens
    /// the store again with no backend, holding its events; once the file
    /// is back, its next run syncs the store again; and an ask that names
    /// the drive follows the file as a run does. One lead throughout, with
    /// no restart.
    #[test]
    fn a_drives_sync_follows_its_host_toml_with_no_restart() {
        use weir_resident::kit::{self, Setup};
        use weir_resident::sync::Backend;
        kit::run(Setup::default(), |kit| async move {
            let accounts = accounts_in(kit.state());
            attach_drives(&accounts, &["drv-a"]);
            let file = crate::host::attach::account_file(&accounts.folder, "acct-1")
                .expect("acct-1's file");
            let aside = file.with_extension("toml.detached");
            let cloud = Backend::Cloud {
                origin: weir_attach::Origin::of_address("http://127.0.0.1:9")
                    .expect("the cloud's origin"),
            };
            let opened = Arc::new(Opened::default());
            let keeps = DriveLead::new(
                fake_core(Arc::default(), Arc::default()),
                kit.state().to_path_buf(),
                kit.tasks().clone(),
                opened.clone(),
            )
            .with_accounts(accounts);
            assert_eq!(keeps.open().await, Vec::<String>::new(), "the stores open");
            assert_eq!(keeps.backend("drv-a").await, Some(cloud.clone()));
            let place = launched("0af7651916cd43dd8448eb211c80319c");
            let (launching, store) = (place.clone(), opened.store("drv-a"));
            let committed = kit
                .tasks()
                .core(move || store.commit(&[launching.launched_event()]))
                .await;
            assert_eq!(committed, Ok(1));

            // The file is moved aside: the next run stops the drive's sync.
            std::fs::rename(&file, &aside).expect("the file moves aside");
            assert_eq!(keeps.open().await, Vec::<String>::new(), "the stores open");
            assert_eq!(keeps.backend("drv-a").await, Some(Backend::None));
            assert_eq!(
                opened.drives(),
                Ok(vec!["drv-a".to_string(), "local".to_string()])
            );
            let (reading, store) = (place.id.clone(), opened.store("drv-a"));
            let read = kit.tasks().core(move || store.place(&reading)).await;
            assert_eq!(read, Ok(Some(place.clone())), "the store keeps its events");

            // The file is back: the next run syncs the drive again.
            std::fs::rename(&aside, &file).expect("the file comes back");
            assert_eq!(keeps.open().await, Vec::<String>::new(), "the stores open");
            assert_eq!(keeps.backend("drv-a").await, Some(cloud.clone()));
            let (reading, store) = (place.id.clone(), opened.store("drv-a"));
            let read = kit.tasks().core(move || store.place(&reading)).await;
            assert_eq!(read, Ok(Some(place)), "the store keeps its events");

            // A run with nothing changed opens nothing again.
            let before = opened.store("drv-a");
            assert_eq!(keeps.open().await, Vec::<String>::new(), "the stores open");
            assert!(
                Arc::ptr_eq(&before, &opened.store("drv-a")),
                "the store opened again with its attachment unchanged"
            );

            // An ask that names the drive follows the file as a run does.
            std::fs::rename(&file, &aside).expect("the file moves aside");
            keeps
                .open_drive("drv-a")
                .await
                .expect("drv-a's store stays open");
            assert_eq!(keeps.backend("drv-a").await, Some(Backend::None));
            keeps.close().await;
        });
    }

    /// question-moves' "A move another drive's store brings": the lead over
    /// the stores of `local` and of one attached drive, the second holding
    /// a place whose code stage was read lost, is woken by a member's drop
    /// committed to that store with no settle asked, and answers it there,
    /// naming the host's id for that drive.
    #[test]
    fn a_move_in_an_attached_drives_store_wakes_the_lead() {
        use flume_conformance::engine::world::{launch, World};
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            // A fix of the world's of the attached drive, its agent lost.
            let world = Arc::new(World::new());
            world.host.set_attached_drives(&["drv-a"]);
            let fakes = world.drives.open("drv-a");
            let named = flume_seams::Launch {
                drive: Some("drv-a".into()),
                ..launch("fix", "one", Some("x"))
            };
            let answer = world.engine.launch(&named);
            assert!(answer.refusal().is_none(), "{answer:?}");
            let id = World::id("fix", "one");
            world.settle(&id);
            world
                .terminal
                .kill(&World::identity("fix", "one", "code", 1));
            world.settle(&id);
            let place = world
                .held(&id)
                .and_then(|held| held.trace)
                .expect("its trace")
                .trace;
            // flume host's lead over the stores of local and of drv-a,
            // which the host's attachment names.
            let accounts = accounts_in(kit.state());
            attach_drives(&accounts, &["drv-a"]);
            let opened = Arc::new(Opened::default());
            let keeps = DriveLead::new(
                world_cores(&world),
                kit.state().to_path_buf(),
                kit.tasks().clone(),
                opened.clone(),
            )
            .with_accounts(accounts);
            assert_eq!(keeps.open().await, Vec::<String>::new(), "the stores open");
            assert_eq!(
                opened.drives(),
                Ok(vec!["drv-a".to_string(), "local".to_string()])
            );
            let drive = opened.store("drv-a");
            let events = fakes.events();
            let seeding = drive.clone();
            kit.tasks()
                .core(move || seeding.commit(&events))
                .await
                .expect("drv-a's store takes them");
            let read = |drive: Arc<dyn DriveStore>, place: String| {
                kit.tasks()
                    .core(move || drive.place(&place).expect("the store").expect("the place"))
            };
            let say: Say = Arc::new(|_| {});
            keep_once(&keeps, &mut BTreeSet::new(), &say, Run::Acting).await;
            let question = lost_question(&read(drive.clone(), place.clone()).await)
                .expect("the lead asked the lost wait's question in drv-a's store");
            let mut answered = keeps
                .follow_moves("drv-a")
                .await
                .expect("a wait on drv-a's moves");
            let (_changed, changes) = watch::channel(0u64);
            let (asks, asked) = mpsc::unbounded_channel();
            let stop = kit.tasks().token().child_token();
            let keeps = Arc::new(keeps);
            let leading = {
                let keeps = keeps.clone();
                let stop = stop.clone();
                tokio::spawn(async move { lead(&*keeps, changes, asked, stop, say).await })
            };
            let (reply, read_back) = oneshot::channel();
            asks.send(LeadAsk::Read(reply))
                .expect("the lead takes a read");
            read_back
                .await
                .expect("the lead answers the read")
                .expect("the stores' document");
            let held = read(drive.clone(), place.clone()).await;
            let made = a_move(&place, &question, "drop");
            let event = held.made_event(&made);
            let committing = drive.clone();
            let before = tokio::time::Instant::now();
            kit.tasks()
                .core(move || committing.commit(&[event]))
                .await
                .expect("drv-a's store takes the move");
            answered
                .until(&stop, |unanswered| {
                    (!unanswered.contains(&made.id)).then_some(())
                })
                .await
                .expect("the lead answered the move");
            assert!(
                tokio::time::Instant::now() - before < Duration::from_secs(60),
                "the lead woke at the wait's minute"
            );
            let held = read(drive.clone(), place.clone()).await;
            let answer = held.moves[0].answer.clone().expect("its answer");
            assert_eq!(
                (answer.done, answer.host.as_deref()),
                (true, Some(crate::host::attach::tests::HOST_ID))
            );
            let local = opened.store(flume_core::drive::LOCAL_DRIVE);
            let held_locally = kit
                .tasks()
                .core(move || local.places().expect("local's store"))
                .await;
            assert!(
                held_locally.is_empty(),
                "local's store holds {held_locally:?}"
            );
            stop.cancel();
            leading.await.expect("the lead ends at its stop");
        });
    }

    /// A drive store that gives, among its moves with no answer, a move of
    /// a place it holds no launch of, as a store whose fold lost the place
    /// would.
    struct Strays {
        drive: Arc<dyn DriveStore>,
        stray: flume_seams::MoveFacts,
    }

    impl DriveStore for Strays {
        fn id(&self) -> &str {
            self.drive.id()
        }

        fn places(&self) -> Result<Vec<flume_seams::PlaceFacts>, String> {
            self.drive.places()
        }

        fn place(&self, id: &str) -> Result<Option<flume_seams::PlaceFacts>, String> {
            self.drive.place(id)
        }

        fn unanswered(&self) -> Result<Vec<flume_seams::MoveFacts>, String> {
            let mut moves = self.drive.unanswered()?;
            moves.push(self.stray.clone());
            Ok(moves)
        }

        fn commit(&self, events: &[flume_seams::Event]) -> Result<u64, String> {
            self.drive.commit(events)
        }
    }

    #[test]
    fn a_move_of_a_place_the_store_lacks_is_said_once() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let (world, _, _) = a_lost_fix();
            let lacked = "4bf92f3577b34da6a3ce929d0e0e4736";
            let opened = Arc::new(Opened::default());
            opened.fill(
                flume_core::drive::LOCAL_DRIVE,
                Ok(Arc::new(Strays {
                    drive: world.drive.clone(),
                    stray: a_move(lacked, "019ad3a9-7c00-7d44-a1b2-3c4d5e6f7081", "drop"),
                })),
            );
            let lead = DriveLead::new(
                world_cores(&world),
                std::path::PathBuf::new(),
                kit.tasks().clone(),
                opened,
            );
            let said: Arc<Mutex<Vec<String>>> = Arc::default();
            let saying = said.clone();
            let say: Say = Arc::new(move |words| saying.lock().unwrap().push(words.to_string()));
            for _ in 0..3 {
                keep_once(&lead, &mut BTreeSet::new(), &say, Run::Acting).await;
            }
            let lines = said
                .lock()
                .unwrap()
                .iter()
                .filter(|words| words.contains(lacked) && words.contains("holds no such place"))
                .count();
            assert_eq!(lines, 1, "{:?}", said.lock().unwrap());
        });
    }

    #[test]
    fn a_refused_answer_is_committed_again() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let (world, _, place) = a_lost_fix();
            let opened = Arc::new(Opened::default());
            opened.fill(flume_core::drive::LOCAL_DRIVE, Ok(world.drive.clone()));
            let lead = DriveLead::new(
                world_cores(&world),
                std::path::PathBuf::new(),
                kit.tasks().clone(),
                opened,
            );
            // The lead's run asks the lost wait's question, and a member
            // retries it.
            assert!(lead.keep().await.is_ok());
            let held = world.drive.place(&place).unwrap().expect("the place");
            let question = lost_question(&held).expect("the lost wait's question");
            let made = a_move(&place, &question, "retry");
            world
                .drive
                .commit(&[held.made_event(&made)])
                .expect("the store takes the move");
            let said: Arc<Mutex<Vec<String>>> = Arc::default();
            let saying = said.clone();
            let say: Say = Arc::new(move |words| saying.lock().unwrap().push(words.to_string()));
            let runs = |world: &flume_conformance::engine::world::World| {
                world
                    .drive
                    .place(&place)
                    .unwrap()
                    .and_then(|place| place.stage("code").map(|stage| stage.runs.len()))
            };
            let answer = |world: &flume_conformance::engine::world::World| {
                world
                    .drive
                    .place(&place)
                    .unwrap()
                    .and_then(|place| place.moves.first().and_then(|made| made.answer.clone()))
            };
            // The first run does the retry, and the store refuses its
            // answer: said in a line, and kept in the held state.
            world
                .drive
                .refuse_holding("v1.MoveAnswered", Some("the disk is full"));
            keep_once(&lead, &mut BTreeSet::new(), &say, Run::Acting).await;
            assert!(
                said.lock().unwrap().iter().any(|words| words
                    .contains(&format!("refused the answer of the move {}", made.id))
                    && words.contains("the disk is full")),
                "{:?}",
                said.lock().unwrap()
            );
            assert_eq!(answer(&world), None);
            assert_eq!(runs(&world), Some(2), "the code stage's runs");
            // The next run, once the store takes it, commits the answer
            // done, and starts nothing again.
            world.drive.refuse_holding("v1.MoveAnswered", None);
            keep_once(&lead, &mut BTreeSet::new(), &say, Run::Acting).await;
            let answer = answer(&world).expect("the move's answer");
            assert_eq!((answer.done, answer.words), (true, None));
            assert_eq!(runs(&world), Some(2), "the code stage's runs, once more");
            // The lead opened no store of the profile's here, so it holds
            // no wait on the moves: said once, at the first run, and the
            // moves done at each run all the same.
            let unwatched = said
                .lock()
                .unwrap()
                .iter()
                .filter(|words| {
                    words
                        .contains("the wait on the moves of flume's store flume_local did not open")
                })
                .count();
            assert_eq!(unwatched, 1, "{:?}", said.lock().unwrap());
        });
    }

    #[tokio::test(start_paused = true)]
    async fn a_panic_in_the_lead_is_said_and_the_lead_goes_on() {
        let said: Arc<Mutex<Vec<String>>> = Arc::default();
        let saying = said.clone();
        let say: Say = Arc::new(move |words| saying.lock().unwrap().push(words.to_string()));
        let tasks = Tasks::new();
        let build: Build =
            Arc::new(|| -> Result<flume_core::Engine, String> { panic!("a core that panics") });
        let opened = Arc::new(Opened::default());
        opened.fill(flume_core::drive::LOCAL_DRIVE, Ok(Arc::new(Panics)));
        let keeps = DriveLead::new(build, std::path::PathBuf::new(), tasks.clone(), opened);
        let (_changed, changes) = watch::channel(0u64);
        let (asks, asked) = mpsc::unbounded_channel();
        let stop = tasks.token().clone();
        let leading = tokio::spawn(async move { lead(&keeps, changes, asked, stop, say).await });
        let kept = |said: &Mutex<Vec<String>>| {
            said.lock()
                .unwrap()
                .iter()
                .filter(|words| {
                    *words
                        == "the core panicked: a core that panics; tried again at the next change"
                })
                .count()
        };
        // The lead's first run does the moves and then brings the store
        // into line, each on a core that panics, each said. Each read ask
        // runs the lead once more, bringing the store into line alone,
        // whose core panics and is said, then answers with the store's
        // panic as a refusal.
        for runs in [3, 4] {
            let (answer, answered) = oneshot::channel();
            asks.send(LeadAsk::Read(answer)).unwrap();
            let refused = answered
                .await
                .expect("the lead answers the read ask")
                .unwrap_err();
            assert_eq!(refused, "the core panicked: a store that panics");
            assert_eq!(kept(&said), runs, "{:?}", said.lock().unwrap());
        }
        tasks.token().cancel();
        leading
            .await
            .expect("the lead ends at its stop, not at a panic");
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
        let tasks = Tasks::new();
        let stop = tasks.token().clone();
        let run_settles = settles.clone();
        let handle = tokio::spawn(async move {
            run(
                &run_settles,
                Driven::default(),
                MINUTE,
                changed,
                &tasks,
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
        lock(&state).expect("the lock once the first resident ended");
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
