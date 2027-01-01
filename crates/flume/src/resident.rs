//! `flume host`, the host's resident. It is the one process of flume's
//! that runs between commands, and the host's service manager starts it
//! (flumes-one-process-is-its-resident-and-no-other-command-waits-on-the-merge-queue).
//!
//! flume host keeps watch over the host. What happens to one place wakes that
//! place alone, and a place that waits for a time has flume host's one clock
//! ring for it, which is set to the earliest of those times
//! (a-settle-reads-only-the-places-where-something-is-pending). Each minute
//! it takes a look over the host, which writes the host's watch, so flume
//! runs unattended while flume host runs. It settles each place in the
//! place's own task, passes over a place that the clock rings for while a
//! settle of it runs, and lets no more run at once than `[host] max_settles`
//! gives. So one place's wait on another tool holds that place alone
//! (places-are-independent, flume-host-decides-each-places-events-in-turn,
//! workers-within-their-tools-limit).
//! flume host holds one subscription to the merge queue's own resident.
//! The subscription follows the repositories of the places that a change
//! in the merge queue can move. A change that it hears names its branch,
//! and flume host settles the places on that branch and no others
//! ([`flume_core::QueueChanges`]). A place whose merge queue is not heard is
//! settled each minute instead, and a base place that is heard, whose branch
//! or base a hand moved with no word, at the look that finds it
//! (flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription).
//! It watches the files of each store of claims that a place's round waits
//! in, and settles the places that wait there as the store moves
//! ([`ClaimFiles`]; news-from-outside-wakes-a-tool-and-decides-nothing).
//! flume host serves status, and a subscription to status, on its own
//! socket ([`crate::served`]). It keeps the status in parts, and each settle,
//! each commit that a store takes, each event in flume's state folder and each
//! change heard in the merge queue names the parts that it changed, which
//! alone are read again ([`crate::kept_status`];
//! flume-host-serves-status-and-its-subscription-on-its-socket,
//! flume-host-answers-status-from-the-status-it-keeps).
//!
//! flume host observes every live start before it watches for anything
//! else. Once its stores are open, its socket bound and its server, the
//! store's lead and the status re-read started, it takes the end of each
//! agent that a watch hears and runs the host's start of the core ([`begin`]):
//! each start whose agent exited closes as it stood, one observed unknown
//! is said once, and the stages waiting for room start on the room freed.
//! That start reads each agent from its terminal and the host's own
//! records alone, and waits on no merge queue. Only then does flume host
//! claim its places' worktrees and start its socket to the cloud with its
//! follows' keeper, its checkouts' keeper and its watch, whose
//! subscription and settles follow
//! (every-step-of-a-start-reads-whether-its-agent-lives-first,
//! places-are-independent).
//!
//! An agent's end names its start and its place, and goes to the queue of
//! that place alone: flume host settles that place at once and no other,
//! and once more where a settle of it ran as the end came
//! (flume-host-decides-each-places-events-in-turn).
//!
//! flume host leads flume's store of each drive it serves, `flume_<drive>`.
//! The drives are `local`, each drive that an attachment of the host
//! names, and each drive that flume's store of the host names for a held
//! place
//! (each-tool-keeps-its-own-store-for-each-drive,
//! flume-host-serves-each-drive-an-attachment-or-a-held-place-names).
//! flume host's run is weir-resident's [`ResidentRun`], as every
//! resident's of the family is. Once it holds its lock, flume host starts
//! its run against the record of the newest version that has run as
//! flume host, `resident/newest` in flume's state folder: a flume older
//! than the record, by SemVer precedence, or of no version while the
//! record is there, starts no resident and says why in one line, naming
//! the record. Otherwise it raises the record to its own version and
//! marks its run in `resident/run`
//! (an-older-client-never-ends-a-newer-resident). No ask on its socket
//! ends flume host or has it start again in place, so no client, an older
//! one among them, ever ends it. It ends its run with one line of why it
//! ends, the signal or the error, once its tasks have stopped and its
//! socket is gone, and a start after a run that wrote no such line says
//! so (a-resident-writes-why-it-ends).
//!
//! flume host takes its lock, opens each store, and only then binds its
//! socket. So no ask reaches flume host before its stores are open. When
//! the store of `local` does not open, flume host does not start, and the
//! host's service manager starts it again. When the store of another drive
//! does not open, that store stays closed with its words. It holds back no
//! other store, and flume host opens it again at each run
//! (flume-host-opens-its-store-before-it-binds-its-socket).
//! An ask that names a drive attached after the start opens the store of
//! that drive. At each run, and at each ask that names a drive, flume host
//! reads the attachments again. It shuts each store that it opened with
//! another `host.toml` or another backend than the attachments give now.
//! Then it opens that store again with theirs. So the sync of a drive
//! stops once no `host.toml` names the drive, and starts once one does,
//! with no restart (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
//! flume host does the members' moves, the live controls, the requests to
//! merge and the offers that each store holds. It does so at once and each
//! minute, and at each wake of a wait on one of them, over that one alone. It
//! makes one run at a time
//! (flume-host-does-a-members-move-once-while-its-question-takes-it,
//! flume-host-does-each-live-control-and-each-host-answers-it). Each write
//! of a place commits its own events, so no run writes a place's state to
//! a store (each-place-is-a-state-machine-built-from-its-events).
//!
//! The runtime and the tasks are weir-resident's. flume host has one
//! [`Tasks`], and every task of flume host runs on it. Each call of the
//! core runs on the bounded blocking pool through [`Tasks::core`]
//! (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate).
//! The core stays synchronous behind this tokio edge. A settle is built
//! and run on the blocking pool, and the edge decides when to ask again.
//! The edge names no merge queue. The profile decides what the edge
//! subscribes to, through [`Subscribes`] (code-outside-a-profile-names-no-tool).
//!
//! flume host owns weir-resident's children of flume's state folder before
//! it serves, and each core that it builds runs its git through them
//! (each-process-a-tool-starts-goes-through-weir-residents-child-call,
//! a-resident-ends-its-leftover-worker-groups-when-it-starts).
//!
//! flume host keeps the main checkout of each repository of each drive,
//! and each drive's workspace beside them where asked, by a keeper of its
//! own, beside the keeper of the follows: once at its start and once each
//! minute, its git through the same children
//! ([`crate::host::keep_checkouts`];
//! flume-host-keeps-a-main-checkout-of-each-repository). The keeper
//! writes nothing to flume's store and reads none of it, so a main
//! checkout is no place (one-live-place-for-each-repository-kind-and-name).

use crate::commands::{Build, BuildOver};
use crate::host::files;
use crate::kept_status::{Changes, Named};
use flume_core::{ClaimsAt, QueueChanges, Settled};
use flume_seams::{
    AgentEnd, CommittedDeliveries, DriveStore, DriveStores, Ends, Halted, HostRecords,
    NoHostRecords, PlaceId, Seconds, HOST_STORE,
};
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot, watch, Notify};
use tokio::time::{sleep, sleep_until, timeout, Instant};
use tokio_util::sync::CancellationToken;
use weir_bounded::Halt;
use weir_resident::children::Children;
use weir_resident::run::{Run as ResidentRun, StartError, Why};
use weir_resident::tasks::{Clock, Tasks};

/// The most threads in flume host's blocking pool, where the calls of the
/// core run. The number is tokio's own bound.
pub const BLOCKING: usize = 512;

/// How long the resident waits after it hears a change, before it settles
/// the places on the branch that moved. The changes that come with the
/// first one are served together. A
/// merge queue writes its records several times while it decides a
/// submission.
pub const GATHER: Duration = Duration::from_secs(2);

/// How long the resident waits after a change of the places, before it works
/// out again when its clock rings and what its subscription follows. A settle
/// writes several events, which are taken together.
const RECKONS: Duration = Duration::from_millis(100);

/// The longest that flume host's stop waits for its tasks to end, after which
/// it ends all the same and says how many still ran. launchd kills a service
/// 20 seconds after it asked it to end, and systemd later, so the runtime's
/// drop ([`weir_resident::tasks::DROPS_WITHIN`]) still has its time.
pub const ENDS_WITHIN: Duration = Duration::from_secs(15);

/// Stops `tasks` within [`ENDS_WITHIN`], and says in the log where some of
/// them still ran then.
pub(crate) async fn end(tasks: &Tasks) {
    if let Err(running) = tasks.stop(ENDS_WITHIN).await {
        eprintln!("{running}");
    }
}

/// The longest that flume host's stop waits for the end of its own watch to
/// be written, before it ends its tasks.
const SAYS_WITHIN: Duration = Duration::from_secs(1);

/// Has flume host, asked to end, open nothing more, by `watches`, and writes
/// that its own watch over the host ended, with a core of `build`, within
/// [`SAYS_WITHIN`]. The first waits for no task and no core, so nothing opens
/// while the write waits for one. It is done before anything else of the stop,
/// so the time is that of the stop and a task that ends late does not hold it
/// back (a-lost-stage-waits-for-its-caller).
async fn say_the_end(tasks: &Tasks, watches: &flume_core::Watches, build: Build) {
    watches.over();
    let said = core(tasks, move || build().map(|core| core.end_own_watch()));
    let why = match tokio::time::timeout(SAYS_WITHIN, said).await {
        Ok(Ok(Ok(()))) => return,
        Ok(Ok(Err(why)) | Err(why)) => why,
        Err(_) => format!("it took longer than {} second", SAYS_WITHIN.as_secs()),
    };
    eprintln!("the end of flume host's own watch was not written: {why}");
}

/// Runs `call`, a call of the core, through [`Tasks::core`]. It answers
/// the answer of `call`, the words that a halted call ended with, or the
/// words of its panic.
/// flume host's stop halts each call that waits on another tool's
/// resident: that call ended there with no answer and wrote nothing after,
/// and its words name no panic
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
/// A panic in the core ends that call alone. The task that asked says the
/// words where it says a refusal, and goes on. The watch settles again at
/// its next change, the lead runs again, and a client gets a refusal.
/// Each call builds the core again from the held state. So a panic leaves
/// nothing in flume host that a later call reads. flume host goes on
/// serving and does not end the subscription of every client. The merge
/// queue's resident says a panic of its worker in the same way.
pub async fn core<T: Send + 'static>(
    tasks: &Tasks,
    call: impl FnOnce() -> T + Send + 'static,
) -> Result<T, String> {
    tasks
        .core(move |_| {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(call)).map_err(|panic| {
                if let Some(halted) = panic.downcast_ref::<Halted>() {
                    return halted.words.clone();
                }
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

/// How long a call that found no file free waits before it is tried again,
/// at first; each later wait is twice the last, up to [`AGAIN_AT_MOST`].
const AGAIN: Duration = Duration::from_millis(250);

/// The longest wait between two tries of a call that finds no file free.
const AGAIN_AT_MOST: Duration = Duration::from_secs(10);

/// How long [`again`] tries a call that finds no file free, after which it
/// answers the call's words. flume host's start waits on such a call, and
/// its stop is heard only once it started.
const AGAIN_WITHIN: Duration = Duration::from_secs(60);

/// The calls of flume host that wait since the system opens no more files
/// for it, so that the log says it once for all that wait together.
#[derive(Default)]
pub struct Shortage(std::sync::Mutex<usize>);

/// One call that waits for files, until it is dropped.
struct Short(Arc<Shortage>);

impl Shortage {
    fn held(&self) -> std::sync::MutexGuard<'_, usize> {
        self.0.lock().unwrap_or_else(|held| held.into_inner())
    }

    /// A call that ended with `words` waits for files from now on. Said
    /// through `say` where none waited before.
    fn begins(self: &Arc<Self>, words: &str, say: &Say) -> Short {
        let first = {
            let mut waiting = self.held();
            *waiting += 1;
            *waiting == 1
        };
        if first {
            say(&format!(
                "this computer lets flume host open no more files now, so what needs one waits and is tried again by itself; a higher limit on open files for flume host's service avoids the wait: {words}"
            ));
        }
        Short(self.clone())
    }
}

impl Drop for Short {
    fn drop(&mut self) {
        *self.0.held() -= 1;
    }
}

/// Runs `call` through [`core`], and again after a wait while it ends for
/// want of a file, in words or in a panic, for [`AGAIN_WITHIN`] at most and
/// until `tasks` stop. It answers the last run's answer or words.
async fn again<T: Send + 'static>(
    tasks: &Tasks,
    shortage: &Arc<Shortage>,
    say: &Say,
    call: impl Fn() -> Result<T, String> + Clone + Send + 'static,
) -> Result<T, String> {
    let until = Instant::now() + AGAIN_WITHIN;
    let (mut short, mut pause) = (None, AGAIN);
    loop {
        let words = match core(tasks, call.clone()).await.and_then(|ran| ran) {
            Err(words) if files::passes(&words) => words,
            ran => return ran,
        };
        short.get_or_insert_with(|| shortage.begins(&words, say));
        if Instant::now() + pause > until {
            return Err(words);
        }
        tokio::select! {
            _ = tasks.token().cancelled() => return Err(words),
            _ = sleep(pause) => {}
        }
        pause = (pause * 2).min(AGAIN_AT_MOST);
    }
}

/// The settles of the places, as the resident asks them. Each event names
/// the place, or the branch, that it is for, and settles nothing else, and
/// the clock rings for the places whose time has come.
pub trait Settles: Send + Sync {
    /// Takes one look over the host, as its watch does each minute, or
    /// answers the words that kept it from being asked.
    fn settle(&self) -> impl Future<Output = Result<(), String>> + Send;

    /// Settles each place that `changes` of the merge queue can move, in the
    /// queue of its own, and no other place; or answers the words that kept
    /// it from finding them. It waits for none of those settles.
    fn heard(&self, changes: &QueueChanges) -> impl Future<Output = Result<(), String>> + Send;

    /// The subscription to the merge queue ended, or reached it again and read
    /// nothing yet: no change is heard until one tells its first readings.
    /// `reached` is whether the merge queue answers at all.
    fn hears_none(&self, reached: bool) -> impl Future<Output = ()> + Send;

    /// Takes in what `named` says changed, and answers what the resident
    /// waits for from then on; or the words that kept it from being read.
    fn next(&self, named: &BTreeSet<Named>) -> impl Future<Output = Result<Next, String>> + Send;

    /// The clock rings: settles each place whose time has come, in the queue
    /// of its own, and waits for none of those settles.
    fn ring(&self) -> impl Future<Output = ()> + Send;

    /// Starts the stages waiting for room that the host has room for, in the
    /// queue of the seats, and waits for none of it.
    fn seat(&self);

    /// Tells each recipient of the deliveries that wait for it, and wakes each
    /// role that has one unread, in the queue of the messages, and waits for
    /// none of it.
    fn messages(&self);

    /// Gives every watch on an agent's exit `ends`, which takes the
    /// agent's end once the watch hears it or loses its sender; nothing by
    /// default (an-agent-lives-until-its-machine-sends-its-exit).
    fn on_exit(&self, _ends: Ends) -> impl Future<Output = ()> + Send {
        async {}
    }

    /// Takes `end` to the queue of its place, which settles that place and
    /// no other, and waits for nothing; nothing by default
    /// (flume-host-decides-each-places-events-in-turn).
    fn ended(&self, _end: AgentEnd) {}

    /// flume host's start: observes every start whose record holds no
    /// exit, closes each whose agent exited as it stood, says once what it
    /// cannot observe and starts what waits on the room it freed, waiting
    /// on no merge queue, and answers how many it observed, closed and read
    /// unknown; none where it was not asked, and by default
    /// (every-step-of-a-start-reads-whether-its-agent-lives-first).
    fn on_host_start(&self) -> impl Future<Output = Option<flume_core::HostStarted>> + Send {
        async { None }
    }

    /// Ends every watch it armed, as the resident stops; nothing by
    /// default.
    fn end_watches(&self) -> impl Future<Output = ()> + Send {
        async {}
    }

    /// Ends once a place's settle ended, or a store of claims that a round
    /// waits in moved, since it last did; never, by
    /// default.
    fn moved(&self) -> impl Future<Output = ()> + Send {
        std::future::pending()
    }
}

/// What the resident waits for, as the places stand.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Next {
    /// The repositories where a change in the merge queue can move a place
    /// now.
    pub follow: BTreeSet<String>,
    /// How long until the clock rings for the first place whose time comes;
    /// none where no place waits for a time.
    pub rings: Option<Duration>,
    /// Whether room came free or a stage came to wait for it, and a stage
    /// waits.
    pub seats: bool,
    /// Whether a delivery moved, a place ended or the minute passed.
    pub messages: bool,
}

/// What the resident's subscription heard, kept together until the resident
/// takes it, so none is lost meanwhile. Each repository is named as the
/// resident follows it.
#[derive(Debug, Default)]
pub struct Heard {
    changed: std::sync::Mutex<QueueChanges>,
    notice: Notify,
    /// Whether a subscription ended, or came to reach the merge queue again,
    /// that no resident took yet.
    ended: std::sync::atomic::AtomicBool,
    /// Whether nothing answered at the last try to reach the merge queue.
    away: std::sync::atomic::AtomicBool,
    /// Told of each repository where a change was heard, as it is heard.
    changes: Changes,
}

impl Heard {
    /// Nothing heard yet, with `changes` told of each change that is.
    fn telling(changes: Changes) -> Heard {
        Heard {
            changes,
            ..Heard::default()
        }
    }

    fn held(&self) -> std::sync::MutexGuard<'_, QueueChanges> {
        self.changed.lock().unwrap_or_else(|held| held.into_inner())
    }

    /// A change heard in `branch` of `repository`.
    pub fn change(&self, repository: &str, branch: &str) {
        self.held().branch(repository, branch);
        self.changes.tell([Named::Repository(repository.into())]);
        self.notice.notify_one();
    }

    /// A change heard in `repository` that names no branch.
    pub fn whole(&self, repository: &str) {
        self.held().whole(repository);
        self.changes.tell([Named::Repository(repository.into())]);
        self.notice.notify_one();
    }

    /// A subscription's first reading of `repository`. What changed there
    /// before it, since the places last read their merge queue, is not known,
    /// so any of its branches may have.
    pub fn first(&self, repository: &str) {
        self.whole(repository);
    }

    /// The subscription ended: what changes from now on is not heard.
    fn ends(&self) {
        self.ended.store(true, std::sync::atomic::Ordering::SeqCst);
        self.notice.notify_one();
    }

    /// Whether anything answered where the merge queue is, at a try to hold a
    /// subscription. One that is reached again is told at once.
    pub fn reaches(&self, reached: bool) {
        use std::sync::atomic::Ordering::SeqCst;
        if self.away.swap(!reached, SeqCst) && reached {
            self.ends();
        }
    }

    /// Whether the merge queue is reached, where a subscription ended or
    /// reached it again since this was last asked; none where neither did.
    fn ended(&self) -> Option<bool> {
        let ended = self.ended.swap(false, std::sync::atomic::Ordering::SeqCst);
        ended.then(|| !self.is_away())
    }

    /// Whether nothing answered at the last try to reach the merge queue.
    pub(crate) fn is_away(&self) -> bool {
        self.away.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Keeps `changes`, which could not be served, for the next take.
    fn keep(&self, changes: QueueChanges) {
        self.held().extend(changes);
    }

    /// What changed since the last take.
    pub(crate) fn take(&self) -> QueueChanges {
        std::mem::take(&mut self.held())
    }

    /// Ends once a change was heard.
    pub(crate) async fn notified(&self) {
        self.notice.notified().await;
    }
}

/// The one subscription that the resident holds to a merge queue's
/// resident (one-subscription-per-plugin, residents-ask-each-other-by-socket).
pub trait Subscribes: Send + Sync + 'static {
    /// Holds one subscription until it ends or `stop` is cancelled. It
    /// follows the repositories that `follow` holds, and takes the newest
    /// set each time the set changes. It tells `heard` its first reading of
    /// each and each change it hears in one of them, by the repository as
    /// `follow` names it and the branch that moved. It answers the words
    /// that say why it ended.
    fn hold(
        &self,
        follow: watch::Receiver<BTreeSet<String>>,
        heard: Arc<Heard>,
        stop: CancellationToken,
    ) -> impl Future<Output = String> + Send;
}

/// Where the resident says what it did, one line at a time.
pub type Say = Arc<dyn Fn(&str) + Send + Sync>;

/// Puts `flume host: ` before the words of each line, and `lines` writes
/// the line whole. Every task of flume host says its lines here, except
/// its sockets to the cloud. Their lines start with their time
/// (each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time).
pub fn subject(lines: Say) -> Say {
    Arc::new(move |words| lines(&format!("flume host: {words}")))
}

/// flume host's start, before it watches for anything else. It takes the
/// ends that the watches on the agents hear, so one heard while it observes
/// is not lost, then awaits the host's start of `settles`
/// ([`Settles::on_host_start`]), which observes every live start, closes
/// each whose agent exited as it stood, says once what it cannot observe
/// and starts what waits on the room it freed, waiting on no merge queue.
/// It says in one line how many live starts it observed, closed and read
/// unknown, and answers the ends, in the order heard, which [`run`] takes
/// (every-step-of-a-start-reads-whether-its-agent-lives-first,
/// an-agent-lives-until-its-machine-sends-its-exit).
pub async fn begin<S: Settles>(settles: &S, say: &Say) -> mpsc::UnboundedReceiver<AgentEnd> {
    let (hears, ends) = mpsc::unbounded_channel();
    // A watch that hears an end once the resident has stopped tells nobody.
    let takes = move |end| drop(hears.send(end));
    settles.on_exit(Arc::new(takes)).await;
    if let Some(started) = settles.on_host_start().await {
        say(&format!(
            "its start observed {} live start(s), closed {} and read {} unknown",
            started.observed, started.closed, started.unknown
        ));
    }
    ends
}

/// Ends at `when`, and never where there is none.
async fn at(when: Option<Instant>) {
    match when {
        Some(when) => sleep_until(when).await,
        None => std::future::pending().await,
    }
}

/// Runs the resident until the token of `tasks` is cancelled, once
/// [`begin`] ran flume host's start and answered `ends`, the ends that the
/// watches on the agents hear. It takes each end to its place's queue as it
/// comes, whatever else it waits for ([`Settles::ended`];
/// an-agent-lives-until-its-machine-sends-its-exit).
/// The resident settles at once, and again `every` after each settle ended
/// (one-read-in-flight). A change that the subscription of `queue` hears
/// settles the places on the branch that moved and no others
/// ([`Settles::heard`]), the changes heard within [`GATHER`] of the first
/// together; it neither makes nor moves a settle of the host. Its stop ends
/// every watch.
/// One clock is set to the earliest time that a place waits for, and rings
/// for that place ([`Settles::ring`]). It is set again, and the repositories
/// that the subscription follows are read again, from the state of the
/// places in memory, [`RECKONS`] after a change is told to `changes`, a
/// place's settle ends or the clock rang ([`Settles::next`]).
/// It runs on a scope of `tasks`, and the resident holds it again `every`
/// after it ended. Once the token is cancelled the resident neither waits
/// nor settles again. It ends once the task of the subscription has
/// ended (workers-end-with-their-owner). `changes` is told where a pass
/// begins, so flume host reads every part of its status once a minute, and
/// it is told of the host once the pass ended. Each change heard in the merge
/// queue names its repository there as it is heard
/// (flume-host-answers-status-from-the-status-it-keeps).
#[allow(clippy::too_many_arguments)]
pub async fn run<S: Settles, Q: Subscribes>(
    settles: &S,
    queue: Q,
    every: Duration,
    changes: Changes,
    mut ends: mpsc::UnboundedReceiver<AgentEnd>,
    tasks: &Tasks,
    say: Say,
) {
    let subscription = tasks.scope();
    let stop = tasks.token().clone();
    let (follow, following) = watch::channel(BTreeSet::new());
    let heard = Arc::new(Heard::telling(changes.clone()));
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
                heard.ends();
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
    // Beside the settles, so no settle holds an agent's end back.
    let ending = async {
        while let Some(end) = ends.recv().await {
            settles.ended(end);
        }
        std::future::pending::<()>().await
    };
    let settling = async {
        let mut look = Instant::now();
        let mut gathered: Option<Instant> = None;
        let mut told = changes.subscribe();
        // When what the places wait for is worked out again, and when the
        // clock rings.
        let mut reckoned = Some(Instant::now());
        let mut rings: Option<Instant> = None;
        loop {
            tokio::select! {
                biased;
                _ = stop.cancelled() => break,
                _ = sleep_until(look) => {
                    changes.pass(every);
                    if let Err(words) = settles.settle().await {
                        say(&format!("the watch's settle was not asked: {words}"));
                    }
                    changes.tell([Named::Host]);
                    look = Instant::now() + every;
                    reckoned = Some(Instant::now());
                    // Changes that could not be served are served again.
                    gathered = gathered.or(Some(Instant::now()));
                }
                _ = at(gathered) => {
                    gathered = None;
                    // First, so the first readings of a merge queue that is
                    // reached again are not taken for heard before it was.
                    if let Some(reached) = heard.ended() {
                        settles.hears_none(reached).await;
                    }
                    let moves = heard.take();
                    if !moves.is_empty() {
                        if let Err(words) = settles.heard(&moves).await {
                            say(&format!(
                                "the merge queue's changes settled no place, and wait for the next look: {words}"
                            ));
                            heard.keep(moves);
                        }
                    }
                    reckoned = reckoned.or(Some(Instant::now()));
                }
                _ = heard.notified() => {
                    if let Some(reached) = heard.ended() {
                        settles.hears_none(reached).await;
                        reckoned = reckoned.or(Some(Instant::now()));
                    }
                    gathered = gathered.or(Some(Instant::now() + GATHER));
                }
                _ = at(rings) => {
                    settles.ring().await;
                    rings = None;
                    reckoned = reckoned.or(Some(Instant::now() + RECKONS));
                }
                _ = at(reckoned) => {
                    reckoned = None;
                    match settles.next(&changes.taken()).await {
                        Ok(next) => {
                            if next.seats {
                                settles.seat();
                            }
                            if next.messages {
                                settles.messages();
                            }
                            rings = next.rings.map(|rings| Instant::now() + rings);
                            follow.send_if_modified(|held| {
                                let moved = *held != next.follow;
                                *held = next.follow;
                                moved
                            });
                        }
                        Err(words) => {
                            say(&format!("what the places wait for was not read: {words}"));
                        }
                    }
                }
                _ = told.changed() => {
                    reckoned = reckoned.or(Some(Instant::now() + RECKONS));
                }
                _ = settles.moved() => {
                    reckoned = reckoned.or(Some(Instant::now() + RECKONS));
                }
            }
        }
    };
    tokio::select! {
        () = settling => {}
        () = ending => {}
    }
    settles.end_watches().await;
    end(&subscription).await;
}

/// The settles of the host's own core. Each call builds the core again,
/// so it reads the host's configuration as it stands now
/// (the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it).
/// An event settles its own places, and the clock those whose time came, each
/// in its own task, passing over a place that the clock rings for while a
/// settle of it runs, no more running at once than `[host] max_settles`
/// gives. A watch's look, one each `bound`, takes the host's own steps once
/// and writes the watch's end, waiting for none of those settles. So a place
/// whose
/// settle waits on another tool holds no other place and not the watch
/// (places-are-independent, flume-host-decides-each-places-events-in-turn,
/// workers-within-their-tools-limit). Each call goes through
/// [`Tasks::core`] (a-settle-reads-only-the-places-where-something-is-pending).
pub struct Watch {
    build: Build,
    bound: Seconds,
    say: Say,
    tasks: Tasks,
    /// Told of each place whose settle ended.
    changes: Changes,
    settlings: Arc<Settlings>,
    /// Notified as each place's settle ends, and as a store of claims that a
    /// round waits in moves.
    moved: Arc<Notify>,
    /// The places whose settle was not asked, or that another command's
    /// settle held: what woke them stands, and the next watch's settle
    /// begins theirs again.
    owed: Arc<std::sync::Mutex<BTreeSet<PlaceId>>>,
    /// The queue of the host's seats, and the one of its messages.
    seats: Arc<Queue>,
    messages: Arc<Queue>,
    /// The queue of the worktrees whose claim the merge queue refused.
    refused: Arc<Queue>,
    /// What of the places' moves the lead of the stores hears.
    stirs: Arc<Stirs>,
    /// The calls that wait for files.
    shortage: Arc<Shortage>,
    /// The stores of claims that it hears.
    claims: Arc<ClaimFiles>,
}

/// The files of the stores of claims that the places' rounds wait in, each
/// folder of theirs watched while a round waits there.
#[derive(Default)]
struct ClaimFiles(std::sync::Mutex<BTreeMap<PathBuf, Option<notify::RecommendedWatcher>>>);

impl ClaimFiles {
    /// How each store of `files` stands, by its files' sizes and write times,
    /// and `moved` told of each change of them from before that reading on. A
    /// store that does not stand or cannot be watched is left out, the words of
    /// a watch that failed said once.
    fn stand(
        &self,
        files: BTreeMap<ClaimsAt, Vec<PathBuf>>,
        moved: &Arc<Notify>,
        say: &Say,
    ) -> BTreeMap<ClaimsAt, String> {
        let mut watched = self.0.lock().unwrap_or_else(|held| held.into_inner());
        let folder = |files: &[PathBuf]| Some(files.first()?.parent()?.to_path_buf());
        let wanted: BTreeSet<PathBuf> = files.values().filter_map(|of| folder(of)).collect();
        watched.retain(|folder, _| wanted.contains(folder));
        let mut stand = BTreeMap::new();
        for (at, files) in files {
            // Its log's own file, which stands once the store does.
            let (Some(folder), true) = (folder(&files), files[0].exists()) else {
                continue;
            };
            let watcher = watched.entry(folder.clone()).or_insert_with(|| {
                let watcher = watch_files(&folder, &files, moved.clone());
                let failed = |words: &String| {
                    say(&format!(
                        "{words}; the rounds that wait there are read each minute"
                    ));
                };
                watcher.inspect_err(failed).ok()
            });
            if watcher.is_some() {
                let written = files.iter().map(|file| {
                    let read = std::fs::metadata(file).ok();
                    read.map(|read| (read.len(), read.modified().ok()))
                });
                stand.insert(at, format!("{:?}", written.collect::<Vec<_>>()));
            }
        }
        stand
    }
}

/// Tells `moved` of each event that changes one of `files`, all in `folder`,
/// for as long as the watcher that it gives lives.
fn watch_files(
    folder: &Path,
    files: &[PathBuf],
    moved: Arc<Notify>,
) -> Result<notify::RecommendedWatcher, String> {
    use notify::Watcher as _;
    let failed = |error: notify::Error| format!("watching {}: {error}", folder.display());
    let names: BTreeSet<_> = files
        .iter()
        .filter_map(|file| Some(file.file_name()?.to_os_string()))
        .collect();
    let heard = move |event: notify::Result<notify::Event>| {
        let Ok(event) = event else { return };
        let mut paths = event.paths.iter().filter_map(|path| path.file_name());
        if event.need_rescan()
            || (crate::served::changes(&event) && paths.any(|name| names.contains(name)))
        {
            moved.notify_one();
        }
    };
    let config = notify::Config::default()
        .with_event_kinds(notify::EventKindMask::CORE | notify::EventKindMask::ACCESS_CLOSE);
    let mut watcher = notify::RecommendedWatcher::new(heard, config).map_err(failed)?;
    watcher
        .watch(folder, notify::RecursiveMode::NonRecursive)
        .map_err(failed)?;
    Ok(watcher)
}

/// What wakes the lead of flume host's stores beside its waits on them.
#[derive(Default)]
struct Stirs {
    /// A start gave its room back, which an offer can wait for.
    freed: Notify,
    /// A settle of a place ended, which a request to merge can wait for.
    settled: Notify,
}

impl Watch {
    pub fn new(build: Build, bound: Seconds, say: Say, tasks: Tasks) -> Watch {
        Watch {
            build,
            bound,
            say,
            tasks,
            changes: Changes::default(),
            settlings: Arc::default(),
            moved: Arc::default(),
            owed: Arc::default(),
            seats: Arc::default(),
            messages: Arc::default(),
            refused: Arc::default(),
            stirs: Arc::default(),
            shortage: Arc::default(),
            claims: Arc::default(),
        }
    }

    /// The watch, which settles no more places at once than the files that
    /// `free` says may still be opened are enough for, and whose calls that
    /// wait for files are among those of `shortage`.
    pub fn within(self, free: fn() -> usize, shortage: Arc<Shortage>) -> Watch {
        let settlings = Arc::new(Settlings {
            free: Some(free),
            ..Settlings::default()
        });
        Watch {
            settlings,
            shortage,
            ..self
        }
    }

    /// Runs `job`, a step of the host's that is no place's, in `queue`: beside
    /// every settle, one run of it at a time, and once more where it was asked
    /// for while it ran. It takes no turn of the places' settles.
    fn run_in(&self, queue: &Arc<Queue>, what: &'static str, job: fn(&flume_core::Engine, &Say)) {
        if !queue.asks() {
            return;
        }
        let (queue, build) = (queue.clone(), self.build.clone());
        let (tasks, say) = (self.tasks.clone(), self.say.clone());
        let (moved, shortage) = (self.moved.clone(), self.shortage.clone());
        self.tasks.spawn(move |stop| async move {
            while !stop.is_cancelled() {
                queue.runs();
                let (build, says) = (build.clone(), say.clone());
                let call = move || build().map(|core| job(&core, &says));
                if let Err(words) = again(&tasks, &shortage, &say, call).await {
                    say(&format!("{what} was not asked: {words}"));
                }
                // The clock is set again, since a stage whose source failed
                // comes to wait for a time, which no event of a store tells.
                moved.notify_one();
                if queue.ends() {
                    return;
                }
            }
        });
    }

    /// The watch, with `changes` told of each place as a settle of it ends.
    pub fn telling(self, changes: Changes) -> Watch {
        Watch { changes, ..self }
    }

    /// The watch, with the lead of the stores of `opened` told of what it
    /// waits for.
    fn stirring(self, opened: &Opened) -> Watch {
        let stirs = opened.stirs.clone();
        Watch { stirs, ..self }
    }

    /// Settles the place `id` in the queue of its own, and no other place:
    /// at once where no settle of it runs, and once more after the one that
    /// does (flume-host-decides-each-places-events-in-turn).
    fn wake(&self, id: &PlaceId, stepped: &flume_core::Stepped) {
        if let Some(began) = self.settlings.wake(id) {
            self.begin(id.clone(), began, stepped.clone());
        }
    }

    /// The places whose settle is owed, each once.
    fn take_owed(&self) -> BTreeSet<PlaceId> {
        std::mem::take(&mut self.owed.lock().unwrap_or_else(|held| held.into_inner()))
    }

    /// Begins the settle of `id` in its own task, which waits for its turn
    /// among the settles the host lets run at once, then settles the place
    /// on the blocking pool with a core that drives a round of each base
    /// once with the rest of the watch's settle, `stepped`; passed over,
    /// once its turn comes, where a settle of the place in another command
    /// runs. What woke the place while its settle ran settles it once more,
    /// however much it was, and what woke it while it waited for its turn
    /// is that settle's. A stop ends a settle still waiting for its turn. A
    /// settle that ran says so once it ends, naming the place, so a reader
    /// of flume host's lines knows the place's steps are taken. A settle
    /// that found no file free gives its turn back, and is tried again after
    /// a wait. One that ended at its first step, since its folder still keeps
    /// the place, says nothing.
    fn begin(&self, id: PlaceId, began: Began, stepped: flume_core::Stepped) {
        let (settlings, build, tasks, say) = (
            self.settlings.clone(),
            self.build.clone(),
            self.tasks.clone(),
            self.say.clone(),
        );
        let (moved, owed) = (self.moved.clone(), self.owed.clone());
        let (changes, stirs) = (self.changes.clone(), self.stirs.clone());
        let shortage = self.shortage.clone();
        self.tasks.spawn(move |stop| async move {
            let (mut began, mut stepped) = (began, stepped);
            let (mut short, mut pause) = (None, AGAIN);
            loop {
                let turn = tokio::select! {
                    // A turn that a stopped settle left begins no settle.
                    biased;
                    _ = stop.cancelled() => return,
                    turn = settlings.turn() => turn,
                };
                began.runs();
                let (place, build, given) = (id.clone(), build.clone(), stepped.clone());
                let settled = core(&tasks, move || {
                    let core = build()?.with_stepped(given);
                    Ok::<_, String>(core.settle_beside(&place))
                })
                .await;
                if let Err(words) | Ok(Err(words)) = &settled {
                    if files::passes(words) {
                        short.get_or_insert_with(|| shortage.begins(words, &say));
                        drop(turn);
                        tokio::select! {
                            _ = stop.cancelled() => return,
                            _ = sleep(pause) => {}
                        }
                        pause = (pause * 2).min(AGAIN_AT_MOST);
                        continue;
                    }
                }
                (short, pause) = (None, AGAIN);
                // One that another command's settle held did nothing, and one
                // that ended at its first step can leave the place as it was.
                let same = Settled::AtFirstStep { changed: false };
                if !matches!(&settled, Ok(Ok(did)) if did.is_none_or(|did| did == same)) {
                    changes.tell([Named::Settled(id.0.clone())]);
                }
                drop(turn);
                match &settled {
                    Ok(Ok(Some(Settled::Whole))) => {
                        say(&format!("settled {id} in its own task"));
                    }
                    Ok(Ok(_)) => {}
                    Err(words) | Ok(Err(words)) => {
                        say(&format!("the settle of {id} was not asked: {words}"));
                    }
                }
                if !matches!(settled, Ok(Ok(Some(_)))) {
                    owed.lock()
                        .unwrap_or_else(|held| held.into_inner())
                        .insert(id.clone());
                }
                let again = !began.ends();
                moved.notify_one();
                stirs.settled.notify_one();
                if !again {
                    return;
                }
                stepped = flume_core::Stepped::default();
            }
        });
    }
}

impl Settles for Watch {
    async fn on_exit(&self, ends: Ends) {
        let build = self.build.clone();
        let said = again(&self.tasks, &self.shortage, &self.say, move || {
            let core = build()?;
            core.on_exit(ends.clone());
            Ok(core.settles_at_once())
        })
        .await;
        match said {
            Ok(at_once) => self.settlings.at_once(at_once),
            Err(words) => (self.say)(&format!(
                "nobody takes the ends that the watches on the agents hear: {words}"
            )),
        }
    }

    fn ended(&self, end: AgentEnd) {
        self.wake(&end.place, &flume_core::Stepped::default());
    }

    async fn on_host_start(&self) -> Option<flume_core::HostStarted> {
        let build = self.build.clone();
        let started = again(&self.tasks, &self.shortage, &self.say, move || {
            Ok(build()?.on_host_start())
        })
        .await;
        match started {
            Ok(started) => Some(started),
            Err(words) => {
                (self.say)(&format!("the live starts were not observed: {words}"));
                None
            }
        }
    }

    async fn end_watches(&self) {
        let build = self.build.clone();
        let _ = core(&self.tasks, move || {
            build()?.end_watches();
            Ok::<_, String>(())
        })
        .await;
    }

    async fn settle(&self) -> Result<(), String> {
        let (build, bound) = (self.build.clone(), self.bound);
        let said = self.say.clone();
        let begun = core(&self.tasks, move || {
            build().map(|core| {
                // A message whose word to flume host was lost.
                crate::messages::take_in_every(&core, None, &said);
                core.look(bound)
            })
        })
        .await??;
        let begun = match begun {
            Ok(begun) => Some(begun),
            Err(words) => {
                (self.say)(&format!("the watch's settle was refused: {words}"));
                None
            }
        };
        if let Some(begun) = &begun {
            self.settlings.at_once(begun.at_once);
            let stepped = flume_core::Stepped::default();
            let mut woken = self.take_owed();
            woken.extend(begun.places.iter().cloned());
            for id in woken {
                self.wake(&id, &stepped);
            }
        }
        let build = self.build.clone();
        core(&self.tasks, move || {
            let core = build()?;
            if let Some(begun) = &begun {
                core.end_look(begun);
            }
            Ok::<_, String>(())
        })
        .await??;
        // A worktree's claim the merge queue refused is asked again at each
        // look, and each refusal said once
        // (a-worktree-names-its-one-submitter). It is asked beside the looks,
        // so a merge queue that does not answer holds none of them, nor the
        // settles that they begin
        // (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
        let claims = |core: &flume_core::Engine, say: &Say| {
            core.claim_refused_worktrees();
            say_refusals(core, say);
        };
        self.run_in(&self.refused, "the claim of the worktrees refused", claims);
        Ok(())
    }

    async fn heard(&self, changes: &QueueChanges) -> Result<(), String> {
        let (build, changes) = (self.build.clone(), changes.clone());
        let places = core(&self.tasks, move || {
            build().map(|core| core.moved_by(&changes))
        })
        .await??;
        let stepped = flume_core::Stepped::default();
        for id in &places {
            self.wake(id, &stepped);
        }
        Ok(())
    }

    async fn hears_none(&self, reached: bool) {
        let build = self.build.clone();
        let hears_none = move || build().map(|core| core.hears_none(reached));
        match core(&self.tasks, hears_none).await {
            // The status of each place that waits for it says so. It is made
            // from memory, so no place is read again.
            Ok(Ok(true)) => self.changes.tell([Named::Host]),
            Ok(Ok(false)) => {}
            Err(words) | Ok(Err(words)) => (self.say)(&format!(
                "the end of the merge queue's subscription was not taken in: {words}"
            )),
        }
    }

    async fn next(&self, named: &BTreeSet<Named>) -> Result<Next, String> {
        let (build, named) = (self.build.clone(), named.clone());
        let (claims, moved) = (self.claims.clone(), self.moved.clone());
        let say = self.say.clone();
        let next = core(&self.tasks, move || {
            let core = build()?;
            if named.contains(&Named::Everything) {
                core.moved(None);
            } else {
                let places = named.into_iter().filter_map(|named| match named {
                    Named::Place(place) | Named::Settled(place) => Some(place),
                    _ => None,
                });
                core.moved(Some(&places.collect()));
            }
            let messages = core.messages_wake();
            let stand = claims.stand(core.claim_files(), &moved, &say);
            let answered = core.claims_moved(stand);
            let next = Next {
                follow: core.followed(),
                rings: core.rings_in().map(Duration::from_secs),
                seats: core.seats_wake(),
                messages,
            };
            let mut woken = core.words_taken();
            woken.extend(answered);
            Ok::<_, String>((next, core.room_freed(), woken))
        });
        let (next, freed, woken) = next.await??;
        let stepped = flume_core::Stepped::default();
        for id in &woken {
            self.wake(id, &stepped);
        }
        if freed {
            self.stirs.freed.notify_one();
        }
        Ok(next)
    }

    async fn ring(&self) {
        let build = self.build.clone();
        let rung = core(&self.tasks, move || build().map(|core| core.ring())).await;
        let rung = match rung {
            Ok(Ok(rung)) => rung,
            Err(words) | Ok(Err(words)) => {
                return (self.say)(&format!("the clock rang for no place: {words}"));
            }
        };
        let stepped = flume_core::Stepped::default();
        let (mut began, mut passed) = (0, 0);
        for id in &rung {
            match self.settlings.begin(id) {
                Some(entered) => {
                    self.begin(id.clone(), entered, stepped.clone());
                    began += 1;
                }
                None => passed += 1,
            }
        }
        if began + passed > 0 {
            (self.say)(&format!(
                "began the settles of {began} place(s) whose time came, each in its own task, and passed over {passed} whose settle still runs"
            ));
        }
    }

    fn seat(&self) {
        let starts = |core: &flume_core::Engine, _: &Say| core.start_waiting();
        self.run_in(&self.seats, "the start of what waits for room", starts);
    }

    fn messages(&self) {
        let tells = |core: &flume_core::Engine, _: &Say| core.settle_messages();
        self.run_in(&self.messages, "the round of the messages", tells);
    }

    async fn moved(&self) {
        self.moved.notified().await;
    }
}

/// A queue of one step of the host's: whether it runs, and whether it was
/// asked for since its run began.
#[derive(Default)]
struct Queue(std::sync::Mutex<(bool, bool)>);

impl Queue {
    fn held(&self) -> std::sync::MutexGuard<'_, (bool, bool)> {
        self.0.lock().unwrap_or_else(|held| held.into_inner())
    }

    /// Asks for a run. True where none is under way, so its asker begins it.
    fn asks(&self) -> bool {
        let mut held = self.held();
        let idle = !held.0;
        *held = (true, true);
        idle
    }

    /// A run begins, and serves each ask before it.
    fn runs(&self) {
        self.held().1 = false;
    }

    /// The run ended. True where nothing asked since it began.
    fn ends(&self) -> bool {
        let mut held = self.held();
        held.0 = held.1;
        !held.0
    }
}

/// The cores of `cores` as flume host's settles build them: each runs a
/// launch's readiness beside the task of its place, on `tasks`, in a core
/// of `cores` of its own, and that readiness's conclusion starts the stage
/// that follows it. So a settle that launches a place, a role's run among
/// them, waits on none of its readiness
/// (a-readiness-runs-beside-its-places-task). A conclusion that could not
/// be run is said, and one that found no file free for its core is tried
/// again, among the calls of `shortage`.
pub fn besides(cores: Build, tasks: &Tasks, say: Say, shortage: Arc<Shortage>) -> Build {
    let (inner, spawning) = (cores.clone(), tasks.clone());
    let runs: flume_core::Beside = Arc::new(move |work| {
        let (cores, ran, say) = (inner.clone(), spawning.clone(), say.clone());
        let shortage = shortage.clone();
        // The work runs once, whatever its core's tries.
        let work = Arc::new(std::sync::Mutex::new(Some(work)));
        spawning.spawn(move |_| async move {
            let call = move || {
                let core = cores()?;
                let work = work.lock().unwrap_or_else(|held| held.into_inner()).take();
                let work = work.ok_or("it ended before its conclusion, for want of a file")?;
                work(&core);
                Ok(())
            };
            if let Err(words) = again(&ran, &shortage, &say, call).await {
                say(&format!(
                    "a readiness beside its place's task was not run: {words}"
                ));
            }
        });
    });
    Arc::new(move || cores().map(|core| core.with_beside(runs.clone())))
}

/// The places whose settle a watch's settle of flume host began, each in
/// its own task, and that have not ended: each waiting for its turn or
/// running, and how many run, no more at once than the host's settings
/// gave the newest watch's settle (workers-within-their-tools-limit), nor
/// than the files that may still be opened are enough for.
#[derive(Default)]
struct Settlings {
    /// How many more files may be opened; no bound where none is given.
    free: Option<fn() -> usize>,
    held: std::sync::Mutex<Running>,
    freed: Notify,
}

#[derive(Default)]
struct Running {
    /// Each such place, and whether something woke it since its settle ran.
    places: BTreeMap<PlaceId, bool>,
    running: usize,
    at_once: usize,
}

/// A place's settle begun and not yet ended, let go of once it ended with
/// nothing that woke the place meanwhile, or once dropped.
struct Began {
    of: Arc<Settlings>,
    place: PlaceId,
    over: bool,
}

impl Began {
    /// The settle runs from now on: it reads whatever woke the place before.
    fn runs(&self) {
        if let Some(woken) = self.of.held().places.get_mut(&self.place) {
            *woken = false;
        }
    }

    /// Whether the settle that ran was the last: nothing woke the place
    /// since it began to run.
    fn ends(&mut self) -> bool {
        let mut held = self.of.held();
        self.over = !held.places.get(&self.place).copied().unwrap_or_default();
        if self.over {
            held.places.remove(&self.place);
        }
        self.over
    }
}

impl Drop for Began {
    fn drop(&mut self) {
        if !self.over {
            self.of.held().places.remove(&self.place);
        }
    }
}

/// The settles that run at once however few files are free, where the
/// host's settings let them, so one slow place holds no other back.
const AT_LEAST: usize = 2;

/// How long a settle that waits for files to be free waits before it counts
/// them again, since what is no settle closes files too.
const COUNTS: Duration = Duration::from_secs(1);

/// A settle's turn among those the host lets run at once, given back once
/// dropped.
struct Turn(Arc<Settlings>);

impl Drop for Turn {
    fn drop(&mut self) {
        self.0.held().running -= 1;
        self.0.freed.notify_waiters();
    }
}

impl Settlings {
    fn held(&self) -> std::sync::MutexGuard<'_, Running> {
        self.held.lock().unwrap_or_else(|held| held.into_inner())
    }

    /// The most settles that run at once from now on, at least one.
    fn at_once(&self, at_once: usize) {
        self.held().at_once = at_once.max(1);
        self.freed.notify_waiters();
    }

    /// Begins the settle of `place`; none where a settle of it begun
    /// before has not ended, which the watch's settle passes over.
    fn begin(self: &Arc<Self>, place: &PlaceId) -> Option<Began> {
        let mut held = self.held();
        if held.places.contains_key(place) {
            return None;
        }
        held.places.insert(place.clone(), false);
        Some(Began {
            of: self.clone(),
            place: place.clone(),
            over: false,
        })
    }

    /// Begins the settle of `place`, which something woke; none where a
    /// settle of it has not ended, which then settles the place once more
    /// where it runs already.
    fn wake(self: &Arc<Self>, place: &PlaceId) -> Option<Began> {
        if let Some(woken) = self.held().places.get_mut(place) {
            *woken = true;
            return None;
        }
        self.begin(place)
    }

    /// Whether the files that may still be opened are enough for one more
    /// settle beside `running`, each of which may not have opened its own
    /// yet; always so for the first [`AT_LEAST`].
    fn files_for(&self, running: usize) -> bool {
        running < AT_LEAST || self.free.is_none_or(|free| free() / files::EACH > running)
    }

    /// Waits until fewer settles run than the host lets run at once and
    /// files are free for one more, and takes a turn.
    async fn turn(self: &Arc<Self>) -> Turn {
        loop {
            let freed = self.freed.notified();
            tokio::pin!(freed);
            freed.as_mut().enable();
            let short = {
                let mut held = self.held();
                let within = held.running < held.at_once.max(1);
                if within && self.files_for(held.running) {
                    held.running += 1;
                    return Turn(self.clone());
                }
                within
            };
            tokio::select! {
                () = freed => {}
                () = sleep(COUNTS), if short => {}
            }
        }
    }
}

/// Says each refusal of a worktree's claim that `core`'s memory holds not
/// yet said, one line each, naming the place and the merge queue's words
/// (a-worktree-names-its-one-submitter).
pub fn say_refusals(core: &flume_core::Engine, say: &Say) {
    for (place, words) in core.unsaid_worktree_refusals() {
        say(&format!(
            "the merge queue refused flume host's claim of the worktree of {place}: {words}"
        ));
    }
}

/// Claims the worktree of each live place with one, as flume host does
/// once its stores are open and its socket is bound, so a place made
/// before flume host started is claimed; then says each refusal. A claim
/// the merge queue refuses is asked again at each look over the host
/// (a-worktree-names-its-one-submitter). It is tried again while it finds
/// no file free, among the calls of `shortage`.
pub async fn claim_at_start(build: Build, tasks: &Tasks, say: Say, shortage: &Arc<Shortage>) {
    let said = say.clone();
    let claimed = again(tasks, shortage, &said, move || {
        let core = build()?;
        core.claim_live_worktrees();
        say_refusals(&core, &say);
        Ok(())
    })
    .await;
    if let Err(words) = claimed {
        said(&format!(
            "the worktrees' claims at its start were not asked: {words}"
        ));
    }
}

/// What flume host's socket asks of the lead of its stores.
pub enum LeadAsk {
    /// A `read` ask. The lead opens each store that is not open, then
    /// answers the stores' document as JSON, as [`stores_document`] builds it:
    /// `{"stores": [{"store", "drive", "places", "controls",
    /// "merge_requests", "sync"}, ...], "closed": [{"store", "drive", "why"},
    /// ...], "host": {"store", "sync"}}`, each open store's `sync` read at the ask. Otherwise it
    /// answers the words that say why it gives none.
    Read(oneshot::Sender<Result<String, String>>),
    /// An ask that names a drive. The lead opens the store of the drive
    /// where it is not open, or answers the words that say why it does not.
    Open(String, oneshot::Sender<Result<(), String>>),
}

/// What woke the lead of flume host's stores, by the drive whose store it is
/// about, or none for each open store.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Woke {
    /// What it was is not known, a store closed or one is due to open.
    Every,
    Moves(Option<String>),
    Offers(Option<String>),
    Controls(Option<String>),
    Merges(Option<String>),
}

/// How flume host leads flume's stores of the drives it serves. Each run over
/// what the stores hold is of the store of one drive, or of each open store
/// where it is given none.
pub trait Keeps: Send + Sync + 'static {
    /// Opens the store of each drive that flume host serves, where the
    /// store is not open. It also opens again each open store whose sync
    /// the attachments, as they stand now, no longer give. It answers the
    /// words of each store that did not open, with its drive and why, and
    /// none where each store is open. A store that does not open holds
    /// back no other.
    fn open(&self) -> impl Future<Output = Vec<String>> + Send;
    /// Opens the store of the drive `drive` where it is not open, if flume
    /// host serves the drive as the attachments stand now. It opens the
    /// store again where the attachments no longer give it its sync. It
    /// answers the words that say why not, with the drive.
    fn open_drive(&self, drive: &str) -> impl Future<Output = Result<(), String>> + Send;
    /// Runs once over the members' moves with no answer in each open
    /// store. It does and answers each move, and takes the wait on the
    /// moves where it does not hold one. Otherwise it answers the words of
    /// each refusal: a refused answer, a place that the run could not read,
    /// or a wait that it could not take.
    fn moves(&self, of: Option<&str>) -> impl Future<Output = Result<(), Vec<String>>> + Send;
    /// Decides once the offers of each open store whose drive a `host.toml`
    /// names, as the host that file names, and takes the wait on them where
    /// it does not hold one
    /// (a-launch-is-offered-only-to-hosts-that-can-take-it). Otherwise it
    /// answers the words of each refusal: a wait that it could not take, a
    /// launch from a take that flume refused, or offers it could not read.
    fn offers(&self, of: Option<&str>) -> impl Future<Output = Result<(), Vec<String>>> + Send;
    /// Runs once over the live controls that each open store holds and this
    /// host has not answered. It does and answers each control, and takes
    /// the wait on the controls where it does not hold one. Otherwise it
    /// answers the words of each refusal: a refused answer, a place that
    /// the run could not read, a wait that it could not take,
    /// and a control of a place its store does not hold, said once while
    /// it stands (flume-host-does-each-live-control-and-each-host-answers-it).
    fn controls(&self, of: Option<&str>) -> impl Future<Output = Result<(), Vec<String>>> + Send;
    /// Runs once over the requests to merge that each open store holds, after
    /// the live controls. It does each open request and says how each queued
    /// one ended, and takes the wait on the open ones where it does not hold
    /// one. Otherwise it answers the words of each refusal: what the run
    /// could not read, do or write, and a wait that it could not take, said
    /// once while its words stand.
    fn merges(&self, of: Option<&str>) -> impl Future<Output = Result<(), Vec<String>>> + Send;
    /// The stores' document, as the answer to a `read` ask gives it and
    /// [`stores_document`] builds it. It holds each open store with its
    /// places and its sync, read now, and each store that is not open with
    /// why.
    fn document(&self) -> impl Future<Output = Result<String, String>> + Send;
    /// Returns at the first of these, and says which it was:
    /// - A commit in an open store changed its moves with no answer, the
    ///   live controls this host has not answered, or its open requests to
    ///   merge, since the last run over them.
    /// - A commit changed the offers or the takes of an open store whose
    ///   drive a `host.toml` names, or the cloud confirmed an offer, a take
    ///   or a decline of it, since the last run over them.
    /// - A start gave its room back, which an offer can wait for.
    /// - A settle of a place ended while a request to merge is not over.
    /// - A wait on those moves, controls, requests or offers passed its
    ///   minute or ended. The next run of each store takes it again.
    /// - A store that closed by itself is due to open again
    ///   (a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute).
    fn moved(&self, stop: &CancellationToken) -> impl Future<Output = Woke> + Send;
    /// Closes the stores that are open.
    fn close(&self) -> impl Future<Output = ()> + Send;
}

/// How long after a run of the lead over every store ended the next begins.
const LEADS: Duration = Duration::from_secs(flume_core::LOOKS_AGAIN);

/// Leads flume's stores until `stop` is cancelled.
/// The lead runs over every store at once, and again a minute after each such
/// run ended. Each other wake runs over what it is about alone
/// ([`Keeps::moved`]): the moves with no answer of a store, the live controls
/// that the host has not answered, the open requests to merge or the offers.
/// So a move, a control, a request or an offer that the sync of the store
/// brings is done at once, and a place's settle runs nothing here that does
/// not wait for it.
/// A `read` ask of the stores' document comes from `flume store`. The lead
/// answers it once it tried to open each store that is not open, and does
/// no member's move, no live control and no request to merge for it. Where
/// `changed` moved since the last run over every store, one more such run ends
/// before the answer. That value moves at each change that flume host makes
/// or hears of. The ask waits on
/// no change heard after it. So changes that keep coming hold it back by one run at most.
/// A `read` of one place or of every place runs none.
/// An ask that names a drive whose store is not open opens that store, if
/// flume host serves the drive.
/// One run is in flight at a time. Every move heard while one runs makes
/// one more run after it. A store that cannot be opened is said in one
/// line while its words stand. It holds back no other store, and the next
/// run opens it again. Each refusal of a run is one line of its own, words
/// that several of its calls end with are said once, and the next run tries
/// again
/// (flume-host-does-a-members-move-once-while-its-question-takes-it,
/// flume-host-does-each-live-control-and-each-host-answers-it,
/// flume-host-serves-each-drive-an-attachment-or-a-held-place-names).
pub async fn lead<K: Keeps>(
    keeps: &K,
    mut changed: watch::Receiver<u64>,
    mut asks: mpsc::UnboundedReceiver<LeadAsk>,
    stop: CancellationToken,
    say: Say,
) {
    let mut unopened = BTreeSet::new();
    let mut due = Some(Woke::Every);
    let mut each = Instant::now();
    let mut asking = true;
    loop {
        match due.take() {
            Some(Woke::Every) => {
                changed.borrow_and_update();
                run_once(keeps, &mut unopened, &say).await;
                each = Instant::now() + LEADS;
            }
            Some(woke) => run_for(keeps, &woke, &mut BTreeSet::new(), &say).await,
            None => {}
        }
        // The lead takes a waiting ask before a change. So changes that
        // keep coming never hold the ask back.
        tokio::select! {
            biased;
            _ = stop.cancelled() => break,
            asked = asks.recv(), if asking => match asked {
                None => asking = false,
                Some(LeadAsk::Read(answer)) => {
                    // First the run that a change heard before the ask
                    // calls for, then the stores as they stand.
                    if changed.has_changed().unwrap_or(false) {
                        changed.borrow_and_update();
                        run_once(keeps, &mut unopened, &say).await;
                    }
                    open_once(keeps, &mut unopened, &say).await;
                    let _ = answer.send(keeps.document().await);
                }
                Some(LeadAsk::Open(drive, answer)) => {
                    let _ = answer.send(keeps.open_drive(&drive).await);
                }
            },
            () = sleep_until(each) => due = Some(Woke::Every),
            woke = keeps.moved(&stop) => due = Some(woke),
        }
    }
    keeps.close().await;
}

/// One run of [`lead`] over every store. It opens the stores
/// ([`open_once`]), does the members' moves with no answer, decides the
/// offers, then does the live controls the host has not answered, and then the
/// requests to merge. Each is tried whatever became of those before it. It
/// says each failure in one line, and the same words once, since one cause
/// can fail each of its calls. An answer that a store refused is one such
/// failure, and the next run answers it again.
async fn run_once<K: Keeps>(keeps: &K, unopened: &mut BTreeSet<String>, say: &Say) {
    open_once(keeps, unopened, say).await;
    let mut said = BTreeSet::new();
    for woke in [
        Woke::Moves(None),
        Woke::Offers(None),
        Woke::Controls(None),
        Woke::Merges(None),
    ] {
        run_for(keeps, &woke, &mut said, say).await;
    }
}

/// One run of [`lead`] over what `woke` names alone. It says each refusal in
/// one line, but none whose words `said` holds, and adds what it says there.
async fn run_for<K: Keeps>(keeps: &K, woke: &Woke, said: &mut BTreeSet<String>, say: &Say) {
    let done = match woke {
        Woke::Every => return,
        Woke::Moves(of) => keeps.moves(of.as_deref()).await,
        Woke::Offers(of) => keeps.offers(of.as_deref()).await,
        Woke::Controls(of) => keeps.controls(of.as_deref()).await,
        Woke::Merges(of) => keeps.merges(of.as_deref()).await,
    };
    for why in done.err().unwrap_or_default() {
        if !said.contains(&why) {
            say(&format!("{why}; tried again within a minute"));
            said.insert(why);
        }
    }
}

/// Opens each store that is not open, and opens again each store whose
/// attachment changed ([`Keeps::open`]). A store that does not open is said
/// once while its words stand, and it holds back no open store.
async fn open_once<K: Keeps>(keeps: &K, unopened: &mut BTreeSet<String>, say: &Say) {
    let closed: BTreeSet<String> = keeps.open().await.into_iter().collect();
    for why in closed.difference(unopened) {
        say(&format!(
            "{why}; flume host serves the other stores, and opens it again by itself"
        ));
    }
    *unopened = closed;
}

/// How long the lead waits before it opens a store again that closed by
/// itself. The wait doubles at each further close or refusal of that store,
/// up to [`REOPENS_AT_MOST`].
const REOPENS_AFTER: Duration = Duration::from_secs(1);

/// The longest wait before a store that closed by itself opens again. A
/// store that stayed open for longer than this waits the first wait again.
const REOPENS_AT_MOST: Duration = Duration::from_secs(5 * 60);

/// A store that closed by itself, and when the lead opens it again.
struct Reopens {
    /// The wait before the next opening.
    wait: Duration,
    /// When it opens next, or none where it is open again.
    at: Option<Instant>,
    /// When it last opened again.
    opened: Option<Instant>,
    /// Why it is not open.
    why: String,
}

impl Reopens {
    /// The store closed by itself or did not open again, for `why`, at
    /// `now`: `held` is what stands of its last closes.
    fn after(held: Option<Reopens>, why: String, now: Instant) -> Reopens {
        let wait = match held {
            Some(held) if held.opened.is_none_or(|at| now - at <= REOPENS_AT_MOST) => {
                (held.wait * 2).min(REOPENS_AT_MOST)
            }
            _ => REOPENS_AFTER,
        };
        Reopens {
            wait,
            at: Some(now + wait),
            opened: None,
            why,
        }
    }
}

/// flume host's slots of its open stores, one for each drive it serves,
/// and one of its own for flume's store of the host, which belongs to no
/// drive (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
/// A slot holds the store that the lead opened, or why it is not open.
/// Every core that flume host builds reads and commits through these
/// stores (reads-go-through-the-resident). Each commit that a store takes
/// is told to `changes`, so a status asked after it reads what it changed
/// again. Beside the
/// stores it holds the claims of the hand-overs in flight, a list behind a
/// mutex in flume host's memory alone, which every core it builds and every
/// process through its socket reaches, and which goes with flume host
/// (flume-host-holds-the-claims-of-hand-overs-in-flight).
pub struct Opened {
    slots: std::sync::Mutex<Slots>,
    changes: Changes,
    claims: Arc<flume_seams::HeldClaims>,
    /// Each place's worktree claim as flume host remembers it, which every
    /// core it builds shares, since a core lives one settle
    /// (a-worktree-names-its-one-submitter).
    worktree_claims: Arc<flume_core::WorktreeClaims>,
    /// Each lease's expiry flume host said a place waits on, which every
    /// core it builds shares, so it says it once for each expiry
    /// (a-place-past-its-leases-expiry-by-its-hosts-clock-starts-and-submits-nothing).
    lease_lapses: Arc<flume_core::LeaseLapses>,
    /// Each stage that waits since its repository's rules could not be read,
    /// which every core it builds shares, so the queue of each says why the
    /// stage waits and none reads the rules again within a minute.
    unread_contexts: Arc<flume_core::ContextsUnread>,
    /// The watch on each start's agent's exit, which every core it builds
    /// shares, so a watch one settle armed is read by the next
    /// (an-agent-lives-until-its-machine-sends-its-exit).
    watches: Arc<flume_core::Watches>,
    /// Each open store's deliveries as flume host last read them, which
    /// every core it builds shares, so each opening of a store is read from
    /// 0 once (a-reader-keeps-its-own-position).
    deliveries_read: Arc<flume_core::DeliveriesRead>,
    /// Each place's state as a core last built it from its events, which
    /// every core it builds shares, so a place whose events did not grow is
    /// built once, and what no event says of it stands while flume host runs
    /// (each-place-is-a-state-machine-built-from-its-events).
    held_states: Arc<flume_core::HeldStates>,
    /// The queues of the places of each store that the lead opened. A core
    /// over a store that a test gives takes each turn itself.
    queues: Arc<crate::profiles::PlaceQueues>,
    /// Why flume's store of the host closed by itself, where it did.
    host_closed: watch::Sender<Option<String>>,
    /// What wakes the lead of these stores beside its waits on them.
    stirs: Arc<Stirs>,
}

/// Each open store by its drive, and why each drive whose store did not
/// open is not open. `host` holds flume's store of the host while it is
/// open, apart from every drive's. `shut` says why no store is open: before
/// flume host opens them, and once it stops.
struct Slots {
    open: BTreeMap<String, Arc<dyn DriveStore>>,
    unopened: BTreeMap<String, String>,
    host: Option<Arc<dyn DriveStore>>,
    records: Option<Arc<dyn HostRecords>>,
    shut: Option<String>,
}

impl Default for Opened {
    fn default() -> Opened {
        Opened::telling(Changes::default())
    }
}

impl Opened {
    /// The slots, empty until the lead opens its stores. `changes` is told of
    /// each commit that a store takes, of each change of what flume host alone
    /// remembers of a place and of the computer's own documents, and of each
    /// store that opens or shuts.
    pub fn telling(changes: Changes) -> Opened {
        let held_states = changes.memory();
        Opened {
            slots: std::sync::Mutex::new(Slots {
                open: BTreeMap::new(),
                unopened: BTreeMap::new(),
                host: None,
                records: None,
                shut: Some("flume host has not opened it yet".into()),
            }),
            changes,
            claims: Arc::default(),
            worktree_claims: Arc::default(),
            queues: Arc::default(),
            lease_lapses: Arc::default(),
            unread_contexts: Arc::default(),
            watches: Arc::default(),
            deliveries_read: Arc::default(),
            held_states: Arc::new(held_states),
            host_closed: watch::Sender::new(None),
            stirs: Arc::default(),
        }
    }

    /// Why flume's store of the host closed by itself, once it did. flume
    /// host ends for it, since nothing of a place goes on without that store,
    /// and its service starts it again.
    pub async fn host_closed(&self) -> String {
        let mut closed = self.host_closed.subscribe();
        loop {
            if let Some(why) = closed.borrow_and_update().clone() {
                return why;
            }
            // The slots hold the sender, so it never goes first.
            let _ = closed.changed().await;
        }
    }

    /// What is told of each change that these stores take.
    pub fn changes(&self) -> &Changes {
        &self.changes
    }

    /// The claims of the hand-overs in flight that flume host holds
    /// (flume-host-holds-the-claims-of-hand-overs-in-flight).
    pub fn claims(&self) -> Arc<flume_seams::HeldClaims> {
        self.claims.clone()
    }

    /// Fills the slot of `drive` with its open store, or with why it is not
    /// open. A store that opened or shut moves every part of status; one that
    /// stays shut moves none.
    pub fn fill(&self, drive: &str, store: Result<Arc<dyn DriveStore>, String>) {
        let mut slots = self.held();
        slots.shut = None;
        let moved = match store {
            Ok(store) => {
                slots.unopened.remove(drive);
                slots.open.insert(
                    drive.to_string(),
                    Arc::new(Telling {
                        store,
                        changes: self.changes.clone(),
                    }),
                );
                true
            }
            Err(why) => {
                let stood = slots.open.remove(drive).is_some();
                let new = slots.unopened.insert(drive.to_string(), why).is_none();
                stood || new
            }
        };
        drop(slots);
        if moved {
            self.changes.tell([Named::Everything]);
        }
    }

    /// Fills the slot of flume's store of the host with its open store,
    /// which stays there until flume host stops. No list of the drives
    /// holds it (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
    pub fn fill_host<S: DriveStore + HostRecords + 'static>(&self, store: Arc<S>) {
        let changes = &self.changes;
        let mut slots = self.held();
        slots.shut = None;
        slots.records = Some(Arc::new(Telling {
            store: store.clone() as Arc<dyn HostRecords>,
            changes: changes.clone(),
        }));
        slots.host = Some(Arc::new(Telling {
            store: store as Arc<dyn DriveStore>,
            changes: changes.clone(),
        }));
        drop(slots);
        changes.tell([Named::Everything]);
    }

    /// The open store of `drive`, where it is open; flume's store of the
    /// host for `host`, where it is open.
    pub fn open_store(&self, drive: &str) -> Option<Arc<dyn DriveStore>> {
        let slots = self.held();
        match drive {
            HOST_STORE => slots.host.clone(),
            _ => slots.open.get(drive).cloned(),
        }
    }

    /// flume's store of the host, where it is open, which the stores'
    /// document gives apart from the drives' stores
    /// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
    pub fn host_store(&self) -> Option<Arc<dyn DriveStore>> {
        self.held().host.clone()
    }

    /// Each drive whose store did not open, with why, in order of the
    /// drive's id; never the store of the host.
    pub fn closed(&self) -> Vec<(String, String)> {
        self.held()
            .unopened
            .iter()
            .map(|(drive, why)| (drive.clone(), why.clone()))
            .collect()
    }

    /// Forgets why a store did not open, for each drive not in `served`.
    /// flume host no longer serves that drive.
    fn forget_unserved(&self, served: &[String]) {
        self.held()
            .unopened
            .retain(|drive, _| served.contains(drive));
    }

    /// Each open store of a drive, by its drive, in order of the drive's
    /// id; never the store of the host.
    pub fn open_stores(&self) -> Vec<(String, Arc<dyn DriveStore>)> {
        self.held()
            .open
            .iter()
            .map(|(drive, store)| (drive.clone(), store.clone()))
            .collect()
    }

    /// Shuts every store, as flume host does when it stops. The slots then
    /// refuse each read and each commit with `why`.
    fn shut(&self, why: &str) {
        let mut slots = self.held();
        slots.open.clear();
        slots.unopened.clear();
        slots.host = None;
        slots.records = None;
        slots.shut = Some(why.to_string());
        drop(slots);
        self.changes.tell([Named::Everything]);
    }

    fn held(&self) -> std::sync::MutexGuard<'_, Slots> {
        self.slots
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The cores of `build`. Each core takes the stores of the slots as
    /// they stand when it reads them, flume host's claims, flume host's
    /// memory of each worktree's claim, its memory of each lease's expiry
    /// it said a place waits on, its memory of each store's deliveries and
    /// its memory of each place's held state.
    /// Each makes every claim, submit,
    /// take and release itself, with no submitter to ask, since flume host
    /// is the submitter (a-worktree-names-its-one-submitter).
    pub fn cores(self: &Arc<Opened>, build: Build) -> Build {
        let opened = self.clone();
        let build = self.reads(build);
        Arc::new(move || {
            // An exit is judged only once what its agent left is taken in.
            let core = build()?.with_left(Arc::new(crate::messages::take_in_at_exit));
            Ok(match opened.queues.serves() {
                true => core.with_turns(opened.queues.clone()),
                false => core,
            })
        })
    }

    /// The cores that a turn of a place reads the stores with, which ask no
    /// queue.
    fn reads(self: &Arc<Opened>, build: Build) -> Build {
        let opened = self.clone();
        Arc::new(move || {
            build().map(|core| {
                core.with_drives(opened.clone() as Arc<dyn DriveStores>)
                    .with_claims(opened.claims.clone() as Arc<dyn flume_seams::Claims>)
                    .with_worktree_claims(opened.worktree_claims.clone())
                    .with_lease_lapses(opened.lease_lapses.clone())
                    .with_unread_contexts(opened.unread_contexts.clone())
                    .with_watches(opened.watches.clone())
                    .with_deliveries_read(opened.deliveries_read.clone())
                    .with_held_states(opened.held_states.clone())
                    .without_submitter()
            })
        })
    }
}

impl DriveStores for Opened {
    /// The computer's own records, while flume host has its store open.
    fn host_records(&self) -> Arc<dyn HostRecords> {
        let slots = self.held();
        match &slots.records {
            Some(records) => records.clone(),
            None => {
                Arc::new(NoHostRecords(slots.shut.clone().unwrap_or_else(|| {
                    "flume host has not opened its own store".into()
                })))
            }
        }
    }

    /// The open store of `drive`, and flume's store of the host for
    /// `host`. Otherwise a [`Shut`] store that names the drive, or the
    /// store of the host, and why it is not open
    /// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
    fn store(&self, drive: &str) -> Arc<dyn DriveStore> {
        let slots = self.held();
        if drive == HOST_STORE {
            if let Some(store) = &slots.host {
                return store.clone();
            }
            let why = slots
                .shut
                .clone()
                .unwrap_or_else(|| "flume host has not opened it".into());
            return Arc::new(Shut::new(drive, &why));
        }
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

    /// Each drive whose store is open, never `host`, since the store of
    /// the host is in a slot of its own
    /// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
    fn drives(&self) -> Result<Vec<String>, String> {
        Ok(self.held().open.keys().cloned().collect())
    }
}

/// flume host's open store, or its records of the computer. Each commit that
/// it takes is told to `changes` before its asker is answered: the place of
/// each event, and the host for an event of none.
struct Telling<S: ?Sized> {
    store: Arc<S>,
    changes: Changes,
}

impl DriveStore for Telling<dyn DriveStore> {
    fn id(&self) -> &str {
        self.store.id()
    }

    fn places(&self) -> Result<Vec<flume_seams::PlaceFacts>, String> {
        self.store.places()
    }

    fn places_of(&self, ids: &BTreeSet<String>) -> Result<Vec<flume_seams::PlaceFacts>, String> {
        self.store.places_of(ids)
    }

    fn place(&self, id: &str) -> Result<Option<flume_seams::PlaceFacts>, String> {
        self.store.place(id)
    }

    fn events_of(&self, place: &str) -> Result<Vec<flume_seams::Event>, String> {
        self.store.events_of(place)
    }

    fn event_count(&self, place: &str) -> Result<u64, String> {
        self.store.event_count(place)
    }

    fn unanswered(&self) -> Result<Vec<flume_seams::MoveFacts>, String> {
        self.store.unanswered()
    }

    fn controls(&self) -> Result<Vec<flume_seams::ControlFacts>, String> {
        self.store.controls()
    }

    fn merge_requests(&self) -> Result<Vec<flume_seams::MergeRequestFacts>, String> {
        self.store.merge_requests()
    }

    fn deliveries(&self, after: u64) -> Result<CommittedDeliveries, String> {
        self.store.deliveries(after)
    }

    fn launches(&self, after: u64) -> Result<Vec<flume_seams::NumberedEvent>, String> {
        self.store.launches(after)
    }

    fn offers(&self) -> Result<Vec<flume_seams::OfferFacts>, String> {
        self.store.offers()
    }

    fn offer_of(&self, launch: &str) -> Result<Option<flume_seams::OfferFacts>, String> {
        self.store.offer_of(launch)
    }

    fn unread_offers(&self) -> Result<Vec<flume_seams::UnreadFacts>, String> {
        self.store.unread_offers()
    }

    fn close_requests(&self) -> Result<Vec<flume_seams::CloseRequestFacts>, String> {
        self.store.close_requests()
    }

    fn member_messages(&self) -> Result<Vec<flume_seams::MemberMessageFacts>, String> {
        self.store.member_messages()
    }

    fn commit(&self, events: &[flume_seams::Event]) -> Result<u64, String> {
        let taken = self.store.commit(events)?;
        if taken > 0 {
            self.changes
                .tell(Named::of_each(events.iter().map(|event| event.place())));
        }
        Ok(taken)
    }

    fn speaks(&self, version: u32) -> bool {
        self.store.speaks(version)
    }

    fn sync(&self) -> Result<flume_seams::StoreSync, String> {
        self.store.sync()
    }
}

impl HostRecords for Telling<dyn HostRecords> {
    fn registered(&self) -> Result<Vec<String>, String> {
        self.store.registered()
    }

    fn registered_at(&self, path: &str) -> Result<Option<String>, String> {
        self.store.registered_at(path)
    }

    fn records_of(&self, place: &str) -> Result<Vec<flume_events::host::Event>, String> {
        self.store.records_of(place)
    }

    fn record_count(&self, place: &str) -> Result<u64, String> {
        self.store.record_count(place)
    }

    fn own_records(&self, after: u64) -> Result<Vec<(u64, flume_events::host::Event)>, String> {
        self.store.own_records(after)
    }

    fn record(&self, events: &[flume_events::host::Event]) -> Result<(), String> {
        self.store.record(events)?;
        if !events.is_empty() {
            self.changes
                .tell(Named::of_each(events.iter().map(|event| event.place())));
        }
        Ok(())
    }
}

/// flume's store of a drive, or its store of the host, while flume host
/// does not have it open. It refuses each read, its sync's among them, and
/// each commit, and names the drive, or the store of the host, and why
/// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
pub struct Shut {
    id: String,
    drive: String,
    why: String,
}

impl Shut {
    /// The store of `drive`, which is not open because of `why`.
    pub fn new(drive: &str, why: &str) -> Shut {
        Shut {
            id: flume_core::drive::store_id_of(drive),
            drive: drive.to_string(),
            why: why.to_string(),
        }
    }

    fn refused<T>(&self) -> Result<T, String> {
        Err(match self.drive.as_str() {
            HOST_STORE => format!(
                "flume's store of the host, {}, is not open: {}",
                self.id, self.why
            ),
            _ => format!(
                "flume's store {} of the drive {} is not open: {}",
                self.id, self.drive, self.why
            ),
        })
    }
}

impl DriveStore for Shut {
    fn id(&self) -> &str {
        &self.id
    }

    fn places(&self) -> Result<Vec<flume_seams::PlaceFacts>, String> {
        self.refused()
    }

    fn places_of(&self, _: &BTreeSet<String>) -> Result<Vec<flume_seams::PlaceFacts>, String> {
        self.refused()
    }

    fn place(&self, _: &str) -> Result<Option<flume_seams::PlaceFacts>, String> {
        self.refused()
    }

    fn events_of(&self, _: &str) -> Result<Vec<flume_seams::Event>, String> {
        self.refused()
    }

    fn event_count(&self, _: &str) -> Result<u64, String> {
        self.refused()
    }

    fn unanswered(&self) -> Result<Vec<flume_seams::MoveFacts>, String> {
        self.refused()
    }

    fn controls(&self) -> Result<Vec<flume_seams::ControlFacts>, String> {
        self.refused()
    }

    fn merge_requests(&self) -> Result<Vec<flume_seams::MergeRequestFacts>, String> {
        self.refused()
    }

    fn deliveries(&self, _: u64) -> Result<CommittedDeliveries, String> {
        self.refused()
    }

    fn launches(&self, _: u64) -> Result<Vec<flume_seams::NumberedEvent>, String> {
        self.refused()
    }

    fn offers(&self) -> Result<Vec<flume_seams::OfferFacts>, String> {
        self.refused()
    }

    fn commit(&self, _: &[flume_seams::Event]) -> Result<u64, String> {
        self.refused()
    }

    fn sync(&self) -> Result<flume_seams::StoreSync, String> {
        self.refused()
    }
}

/// The stores' document that flume host answers a `read` ask with, as JSON:
/// `{"stores": [{"store", "drive", "places", "controls", "merge_requests",
/// "sync"}, ...], "closed": [{"store", "drive", "why"}, ...], "host":
/// {"store", "sync"}}`.
/// `stores` holds each store of `open`, by its drive, with its places, its
/// live controls with their answers, its requests to merge with their
/// statuses and its sync, each read now. `closed`
/// holds each drive of `closed` whose store is not open, with why. `host`
/// holds flume's store of the host, `host`, apart from both, with its id
/// and its sync read now, and is null where it is not open, as never while
/// flume host serves. A store whose places, controls, requests or sync cannot be
/// read refuses the document, in its words
/// (flume-store-gives-each-open-stores-sync-read-at-the-ask,
/// a-hosts-own-bookkeeping-stays-apart-from-every-drive). Its reads are the
/// stores', so it runs where they may block.
pub fn stores_document(
    open: Vec<(String, Arc<dyn DriveStore>)>,
    closed: Vec<(String, String)>,
    host: Option<Arc<dyn DriveStore>>,
) -> Result<String, String> {
    let mut stores = vec![];
    for (drive, store) in open {
        stores.push(serde_json::json!({
            "store": store.id(),
            "drive": drive,
            "places": store.places()?,
            "controls": store.controls()?,
            "merge_requests": store.merge_requests()?,
            "sync": store.sync()?,
        }));
    }
    let closed: Vec<serde_json::Value> = closed
        .into_iter()
        .map(|(drive, why)| {
            serde_json::json!({
                "store": flume_core::drive::store_id_of(&drive),
                "drive": drive,
                "why": why,
            })
        })
        .collect();
    let host = match host {
        Some(host) => serde_json::json!({ "store": host.id(), "sync": host.sync()? }),
        None => serde_json::Value::Null,
    };
    serde_json::to_string(&serde_json::json!({
        "stores": stores,
        "closed": closed,
        "host": host,
    }))
    .map_err(|error| error.to_string())
}

/// flume host's lead of flume's stores, one for each drive it serves.
/// The drives are `local`, each drive that an attachment of the host
/// names, and each drive that flume's store of the host names for a held
/// place (flume-host-serves-each-drive-an-attachment-or-a-held-place-names).
/// This process alone opens the stores, through weir-resident. It opens
/// each store with the `host.toml` that attaches its drive
/// (a-tool-opens-its-store-for-a-drive-through-weir-resident).
/// Each store ends on the resident's tracker, under a child of the
/// resident's token. flume host's slots hold each store while it is open
/// (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate).
/// For each run, the lead builds the core again through [`Tasks::core`].
/// That core takes the stores of the slots.
pub struct DriveLead {
    build: Build,
    folders: weir_resident::store::Folders,
    tasks: Tasks,
    opened: Arc<Opened>,
    /// The host's attachments, none for a lead whose host is not attached.
    /// They name the drives that flume host serves beside `local` and the
    /// drives of its held places. They attach the store of each drive, and
    /// name the host's id for it.
    accounts: Option<crate::host::attach::Accounts>,
    /// The host's copies of its accounts' ledgers, which the relays read too,
    /// none for a lead whose host is not attached: they say whose key signed
    /// a member's message.
    ledgers: Option<Arc<crate::host::relays::member::Ledgers>>,
    opening: tokio::sync::Mutex<()>,
    /// Each store that the lead opened, by its drive.
    drives: tokio::sync::Mutex<BTreeMap<String, Led>>,
    /// flume's store of the host, once the lead opened it, which it keeps
    /// apart from the drives' stores until it closes
    /// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
    host: tokio::sync::Mutex<Option<Arc<crate::profiles::OpenDrive>>>,
    /// A wait on flume's store of the host, which ends as that store closes.
    host_waits: tokio::sync::Mutex<Option<crate::profiles::ShutWait>>,
    /// The wait on the moves with no answer in each open store, by its
    /// drive, as the profile gives it. `unwatched` holds why the last try
    /// to take each wait failed.
    moves: tokio::sync::Mutex<BTreeMap<String, crate::profiles::MovesWait>>,
    unwatched: tokio::sync::Mutex<BTreeMap<String, String>>,
    /// The wait on the offers, takes and declines of each open store whose
    /// drive a `host.toml` names, by its drive, as the profile gives it.
    /// `unfollowed` holds why the last try to take each wait failed.
    offers: tokio::sync::Mutex<BTreeMap<String, crate::profiles::OffersWait>>,
    unfollowed: tokio::sync::Mutex<BTreeMap<String, String>>,
    /// Each move, by its id, that the last run of the moves read for a
    /// place that its store does not hold. The lead says the line of such a
    /// move once while the move stands.
    strays: tokio::sync::Mutex<Strays>,
    /// The wait on the live controls the host has not answered in each
    /// open store, by its drive, as the profile gives it; why the last try
    /// to take each wait failed; and each control, by its id, that the
    /// last run read of a place its store does not hold, said once while
    /// it stands.
    controls: tokio::sync::Mutex<BTreeMap<String, crate::profiles::ControlsWait>>,
    controls_unwatched: tokio::sync::Mutex<BTreeMap<String, String>>,
    control_strays: tokio::sync::Mutex<Strays>,
    /// The wait on the open requests to merge in each open store, by its
    /// drive, as the profile gives it, and why the last try to take each wait
    /// failed.
    merges: tokio::sync::Mutex<BTreeMap<String, crate::profiles::MergeRequestsWait>>,
    merges_unwatched: tokio::sync::Mutex<BTreeMap<String, String>>,
    /// Each drive whose store holds a request to merge that is not over.
    merging: std::sync::Mutex<BTreeSet<String>>,
    /// Each store that closed by itself, by its drive, with when it opens
    /// again.
    reopens: std::sync::Mutex<BTreeMap<String, Reopens>>,
}

/// The ids of what the last run read of places that a store does not hold, by
/// the store's drive. Each is said once while it stands.
#[derive(Default)]
struct Strays(BTreeMap<String, BTreeSet<String>>);

impl Strays {
    /// The words of each of `found`, what a run over the store of `drive` read
    /// now, that was not said before.
    fn unsaid(&mut self, drive: &str, found: Vec<(String, String)>) -> Vec<String> {
        let now = found.iter().map(|(id, _)| id.clone()).collect();
        let before = self.0.insert(drive.to_string(), now).unwrap_or_default();
        let new = found.into_iter().filter(|(id, _)| !before.contains(id));
        new.map(|(_, words)| words).collect()
    }
}

/// A store that the lead opened, as the profile of the drive store gives
/// it. `host_toml` is the file that the lead opened it with, none where no
/// file attached it.
#[derive(Clone)]
struct Led {
    store: Arc<crate::profiles::OpenDrive>,
    host_toml: Option<std::path::PathBuf>,
}

impl DriveLead {
    /// The drive of each open store, or `of` alone where its store is open.
    fn open_drives(&self, of: Option<&str>) -> Vec<String> {
        let open = self.opened.open_stores().into_iter();
        open.map(|(drive, _)| drive)
            .filter(|drive| of.is_none_or(|of| of == drive))
            .collect()
    }

    fn merging(&self) -> std::sync::MutexGuard<'_, BTreeSet<String>> {
        let merging = self.merging.lock();
        merging.unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Returns once what an offer or a request to merge waits for may have
    /// come, with no commit of its store: room on the host, or a place's
    /// settle while a request is not over.
    async fn stirred(&self) -> Woke {
        let stirs = &self.opened.stirs;
        loop {
            tokio::select! {
                () = stirs.freed.notified() => return Woke::Offers(None),
                () = stirs.settled.notified() => {
                    if !self.merging().is_empty() {
                        return Woke::Merges(None);
                    }
                }
            }
        }
    }

    /// The lead. It opens its stores in flume's folders `folders` on
    /// `tasks` into the slots `opened`, and the stores end once the token
    /// of `tasks` is cancelled. The cores of `build` take the stores of the
    /// slots.
    pub fn new(
        build: Build,
        folders: weir_resident::store::Folders,
        tasks: Tasks,
        opened: Arc<Opened>,
    ) -> DriveLead {
        DriveLead {
            build: opened.cores(build),
            folders,
            tasks,
            opened,
            accounts: None,
            ledgers: None,
            opening: tokio::sync::Mutex::new(()),
            drives: tokio::sync::Mutex::new(BTreeMap::new()),
            host: tokio::sync::Mutex::new(None),
            host_waits: tokio::sync::Mutex::new(None),
            moves: tokio::sync::Mutex::new(BTreeMap::new()),
            unwatched: tokio::sync::Mutex::new(BTreeMap::new()),
            offers: tokio::sync::Mutex::new(BTreeMap::new()),
            unfollowed: tokio::sync::Mutex::new(BTreeMap::new()),
            strays: tokio::sync::Mutex::default(),
            controls: tokio::sync::Mutex::new(BTreeMap::new()),
            controls_unwatched: tokio::sync::Mutex::new(BTreeMap::new()),
            control_strays: tokio::sync::Mutex::default(),
            merges: tokio::sync::Mutex::new(BTreeMap::new()),
            merges_unwatched: tokio::sync::Mutex::new(BTreeMap::new()),
            merging: std::sync::Mutex::default(),
            reopens: std::sync::Mutex::default(),
        }
    }

    fn reopening(&self) -> std::sync::MutexGuard<'_, BTreeMap<String, Reopens>> {
        self.reopens
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// The store of `drive` is not open, for `why`, after it closed by
    /// itself: it opens again once its wait has passed.
    fn opens_later(&self, drive: &str, why: &str) {
        let mut reopens = self.reopening();
        let held = reopens.remove(drive);
        let next = Reopens::after(held, why.to_string(), Instant::now());
        reopens.insert(drive.to_string(), next);
    }

    /// Returns once the first store that closed by itself is due to open
    /// again, and never where none is.
    async fn reopens_next(&self) {
        let next = self.reopening().values().filter_map(|of| of.at).min();
        match next {
            Some(at) => sleep_until(at).await,
            None => std::future::pending().await,
        }
    }

    /// The lead that serves each drive that a `host.toml` of `accounts`
    /// names, beside `local`. It attaches each store through the first file
    /// that names its drive. The answer to each move names the host's id
    /// for the drive of its store.
    pub fn with_accounts(mut self, accounts: crate::host::attach::Accounts) -> DriveLead {
        self.accounts = Some(accounts);
        self
    }

    /// The lead that checks each member's message against `ledgers`.
    pub fn with_ledgers(mut self, ledgers: Arc<crate::host::relays::member::Ledgers>) -> DriveLead {
        self.ledgers = Some(ledgers);
        self
    }

    /// What the host's copy of the ledger of `drive`'s account says of the
    /// signature of each of `sent`, by its id.
    async fn signatures(
        &self,
        drive: &str,
        sent: &[flume_seams::MemberMessageFacts],
    ) -> BTreeMap<String, flume_core::Signature> {
        if sent.is_empty() {
            return BTreeMap::new();
        }
        let members = sent.iter().map(|sent| sent.by.clone()).collect();
        let within = crate::host::relays::CHECKED_WITHIN;
        let keys = timeout(within, self.keys_of(drive, members)).await;
        let keys = keys.unwrap_or_else(|_| {
            Err(format!(
                "the ledger did not answer within {} seconds",
                within.as_secs()
            ))
        });
        crate::host::member_messages::checked(drive, &keys, sent)
    }

    /// The keys that stand now for each of `members` in the ledger of
    /// `drive`'s account, or why they cannot be read.
    async fn keys_of(
        &self,
        drive: &str,
        members: BTreeSet<String>,
    ) -> Result<BTreeMap<String, Vec<weir_ledger::StandingKey>>, String> {
        let (Some(accounts), Some(ledgers)) = (&self.accounts, &self.ledgers) else {
            return Err("this computer is attached to no account".into());
        };
        let attached = accounts.account_of(drive)?.ok_or_else(|| {
            format!("this computer is attached to no account that holds the drive {drive}")
        })?;
        ledgers.standing(&attached, members).await
    }

    /// Does the members' messages of `drive`: those of an open place here are
    /// checked against the account's ledger, and then each is done.
    async fn member_messages(&self, drive: &str) -> Result<flume_core::MemberMessagesDone, String> {
        let (build, of) = (self.build.clone(), drive.to_string());
        let open = core(&self.tasks, move || build()?.member_messages_open(&of)).await??;
        let signatures = self.signatures(drive, &open).await;
        let accounts = self.accounts.as_ref();
        let host = accounts.and_then(|accounts| accounts.host_of(drive));
        let (build, of) = (self.build.clone(), drive.to_string());
        core(&self.tasks, move || {
            build()?.answer_member_messages(&of, host.as_deref(), &signatures)
        })
        .await?
    }

    /// Opens flume's store of the host, `flume_host`, into its slot where
    /// it is not open, through weir-resident's one opening with `host` in
    /// the place of a drive's id and no attachment: it reads no accounts
    /// folder and no `host.toml`, so it has no backend and never syncs, and
    /// no run opens it again. It stays open until the lead closes.
    /// Otherwise it answers the words that say why it did not open
    /// (a-hosts-own-bookkeeping-stays-apart-from-every-drive,
    /// a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host,
    /// a-tool-opens-its-store-for-a-drive-through-weir-resident).
    pub async fn open_host(&self) -> Result<(), String> {
        let mut host = self.host.lock().await;
        if host.is_some() {
            return Ok(());
        }
        let store = Arc::new(
            crate::profiles::host_store(
                &self.folders,
                &self.tasks,
                self.opened.held_states.live_secrets(),
            )
            .await?,
        );
        *host = Some(store.clone());
        *self.host_waits.lock().await = Some(store.follow_shut()?);
        self.opened.fill_host(store);
        Ok(())
    }

    /// Each drive that flume host serves, as its attachments and its held
    /// places stand now, in order of its id. The drives are `local`, each
    /// drive that a `host.toml` names, and each drive that flume's store of
    /// the host names for a held place, never `host`. A core built again
    /// reads the held places. Where the core cannot be built, the held
    /// places give no drive, and the moves of the run say why.
    pub async fn served(&self) -> Vec<String> {
        let mut drives = BTreeSet::from([flume_core::drive::LOCAL_DRIVE.to_string()]);
        if let Some(accounts) = &self.accounts {
            drives.extend(accounts.drives());
        }
        let build = self.build.clone();
        if let Ok(Ok(held)) =
            core(&self.tasks, move || build().map(|core| core.held_drives())).await
        {
            // A held place's drive `host` would have the store id
            // `flume_host`, which names flume's store of the host, so the
            // host serves no such drive
            // (a-store-of-a-drive-is-named-by-its-store-and-its-drive,
            // no-drives-id-is-host).
            drives.extend(held.into_iter().filter(|drive| drive != HOST_STORE));
        }
        drives.into_iter().collect()
    }

    /// A wait on the moves with no answer in the store of `drive` that the
    /// lead opened, as the profile gives it. Otherwise why there is none.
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

    /// A wait on the live controls that this host, by its id for `drive`,
    /// has not answered in the store of `drive` that the lead opened, as
    /// the profile gives it. Otherwise why there is none.
    pub async fn follow_controls(
        &self,
        drive: &str,
    ) -> Result<crate::profiles::ControlsWait, String> {
        let host = self
            .accounts
            .as_ref()
            .and_then(|accounts| accounts.host_of(drive));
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
            .follow_controls(host.as_deref())
    }

    /// A wait on the open requests to merge in the store of `drive` that the
    /// lead opened, as the profile gives it. Otherwise why there is none.
    pub async fn follow_merge_requests(
        &self,
        drive: &str,
    ) -> Result<crate::profiles::MergeRequestsWait, String> {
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
            .follow_merge_requests()
    }

    /// A wait on the offers, takes and declines of the store of `drive`
    /// that the lead opened, as the profile gives it. Otherwise why there
    /// is none.
    pub async fn follow_offers(&self, drive: &str) -> Result<crate::profiles::OffersWait, String> {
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
            .follow_offers()
    }

    /// Decides the offers of the store of `drive`, whose drive a
    /// `host.toml` names with the host's id `host`, on the blocking pool,
    /// taking the wait on them where it is not held and marking them seen
    /// before the run reads them. It answers the words of each refusal: a
    /// wait it could not take, said once while its words stand, a launch
    /// from a take that flume refused, and offers it could not read
    /// (a-launch-is-offered-only-to-hosts-that-can-take-it).
    async fn decide(&self, drive: &str, host: &str) -> Vec<String> {
        let mut refused = vec![];
        let mut held = self.offers.lock().await;
        if !held.contains_key(drive) {
            let mut unfollowed = self.unfollowed.lock().await;
            match self.follow_offers(drive).await {
                Ok(wait) => {
                    held.insert(drive.to_string(), wait);
                    unfollowed.remove(drive);
                }
                Err(why) => {
                    if unfollowed.get(drive) != Some(&why) {
                        refused.push(format!(
                            "the wait on the offers of flume's store {} did not open: {why}; flume host decides them at each of its other runs",
                            flume_core::drive::store_id_of(drive)
                        ));
                    }
                    unfollowed.insert(drive.to_string(), why);
                }
            }
        }
        if let Some(wait) = held.get_mut(drive) {
            wait.seen();
        }
        drop(held);
        let build = self.build.clone();
        let (of, host) = (drive.to_string(), host.to_string());
        let decided = core(&self.tasks, move || {
            let core = build()?;
            core.decide_offers(&of, &host)
        })
        .await
        .and_then(|decided| decided);
        match decided {
            Ok(decided) => refused.extend(decided.refused.into_iter().map(|(place, words)| {
                format!("the launch of the place {place} was refused: {words}")
            })),
            Err(why) => refused.push(why),
        }
        refused
    }

    /// The backend of the store of `drive` that the lead opened, where the
    /// store is open; of flume's store of the host for `host`.
    #[cfg(test)]
    async fn backend(&self, drive: &str) -> Option<weir_resident::sync::Backend> {
        if drive == HOST_STORE {
            return self
                .host
                .lock()
                .await
                .as_ref()
                .map(|store| store.backend().clone());
        }
        self.drives
            .lock()
            .await
            .get(drive)
            .map(|led| led.store.backend().clone())
    }

    /// Brings the store of `drive` into line with the attachments as they
    /// stand now. It opens the store where it is not open. Where the lead
    /// opened it with another `host.toml` or backend than the files give
    /// now, it shuts the store and opens it again with theirs. So the
    /// sync stops once no `host.toml` names the drive, and starts once one
    /// does, with no restart of flume host. A store that closed by itself is
    /// shut and opened again once its own wait has passed, and the slot holds
    /// the cause until then. It leaves a store that the lead
    /// did not open as it is. Otherwise it answers the words that say why
    /// the store is not open, and the slot then holds them
    /// (a-store-syncs-with-its-object-while-host-toml-names-its-drive,
    /// a-drives-store-syncs-through-the-first-accounts-host-toml-that-names-it).
    async fn follow(&self, drive: &str) -> Result<(), String> {
        // The store of the host is no drive's: the lead opens it once,
        // with no attachment, and never follows the attachments for it
        // (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
        if drive == HOST_STORE {
            return Ok(());
        }
        let attaching = match &self.accounts {
            Some(accounts) => accounts.attaching(drive),
            None => Ok(crate::host::attach::Attaching::default()),
        };
        let led = self.drives.lock().await.get(drive).cloned();
        match led {
            Some(led) if led.store.closed().is_some() => {
                let why = led.store.closed().unwrap_or_default();
                // The cause is what a reader needs. A lock that the shut
                // leaves held is told by the opening that meets it.
                let _ = self.shut_one(drive, &led).await;
                self.opened.fill(drive, Err(why.clone()));
                self.opens_later(drive, &why);
                return Err(why);
            }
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
        let waits = self.reopening().get(drive).and_then(|of| {
            let early = of.at.is_some_and(|at| Instant::now() < at);
            early.then(|| of.why.clone())
        });
        if let Some(why) = waits {
            return Err(why);
        }
        let opened = self.open_one(drive, attaching).await;
        match &opened {
            Ok(()) => {
                if let Some(of) = self.reopening().get_mut(drive) {
                    of.at = None;
                    of.opened = Some(Instant::now());
                }
            }
            Err(why) if self.reopening().contains_key(drive) => self.opens_later(drive, why),
            Err(_) => {}
        }
        opened
    }

    /// Shuts the store `led` of `drive`. The slot holds why until the store
    /// opens again. Otherwise it answers the words that name the folder of
    /// the store whose lock was still held. The slot then holds those
    /// words, and the next run opens the store again.
    async fn shut_one(&self, drive: &str, led: &Led) -> Result<(), String> {
        self.drives.lock().await.remove(drive);
        self.unfollow(drive).await;
        self.opened.queues.shut(drive).await;
        self.opened.fill(
            drive,
            Err("flume host opens it again with the host's attachments as they stand".into()),
        );
        led.store.shut().await.inspect_err(|why| {
            self.opened.fill(drive, Err(why.clone()));
        })
    }

    /// Lets go of each wait on the store of `drive`, so the next run takes
    /// each one again on the store that is open then.
    async fn unfollow(&self, drive: &str) {
        self.moves.lock().await.remove(drive);
        self.controls.lock().await.remove(drive);
        self.merges.lock().await.remove(drive);
        self.offers.lock().await.remove(drive);
    }

    /// Opens the queues of the places of `drive` over its open store
    /// ([`crate::profiles::PlaceQueues`]). Each act that the last run of
    /// flume host began there and did not see end ends as they open.
    async fn queue(&self, drive: &str, store: &crate::profiles::OpenDrive) -> Result<(), String> {
        let host = self.host.lock().await.clone();
        let host = host.ok_or("flume host has not opened its own store")?;
        let states = self.opened.held_states.clone();
        let build = self.opened.reads(self.build.clone());
        let changes = self.opened.changes.clone();
        // What a cut left of a place between the two stores goes before any
        // turn of a place (a-launch-makes-one-place-whole-or-leaves-nothing).
        let (reads, of) = (build.clone(), drive.to_string());
        core(&self.tasks, move || {
            reads().map(|core| core.let_go_left(&of))
        })
        .await??;
        self.opened
            .queues
            .open(drive, (store, &host), states, build, changes, &self.tasks)
            .await
    }

    /// Opens the store of `drive` into its slot, with what `attaching`
    /// gives: the `host.toml` that attaches it, or none. Otherwise it
    /// answers the words that say why it did not open, and the slot then
    /// holds them.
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
                crate::profiles::drive_store(
                    &self.folders,
                    drive,
                    attached,
                    &self.tasks,
                    self.opened.held_states.live_secrets(),
                )
                .await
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
                self.unfollow(drive).await;
                self.opened.fill(drive, Ok(store.clone()));
                let Err(why) = self.queue(drive, &store).await else {
                    return Ok(());
                };
                // It is no longer one that the lead opened, so the next run
                // opens it again.
                self.drives.lock().await.remove(drive);
                self.opened.queues.shut(drive).await;
                self.opened.fill(drive, Err(why.clone()));
                match store.shut().await {
                    Ok(()) => Err(why),
                    Err(shut) => Err(format!("{why}; and it did not shut: {shut}")),
                }
            }
            Err(why) => {
                self.opened.fill(drive, Err(why.clone()));
                Err(why)
            }
        }
    }
}

impl Keeps for DriveLead {
    /// Opens each store that flume host serves, and follows, for each store
    /// it opened before, the attachments as they stand now
    /// ([`DriveLead::follow`]).
    async fn open(&self) -> Vec<String> {
        let _one = self.opening.lock().await;
        let served = self.served().await;
        self.opened.forget_unserved(&served);
        let mut drives: BTreeSet<String> = served.into_iter().collect();
        drives.extend(self.drives.lock().await.keys().cloned());
        // A drive that flume host serves no more opens no store again.
        self.reopening().retain(|drive, _| drives.contains(drive));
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

    /// For `host`, it answers from the slot of flume's store of the host,
    /// which the lead opened at the start, and opens nothing
    /// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
    async fn open_drive(&self, drive: &str) -> Result<(), String> {
        if drive == HOST_STORE {
            return match self.opened.open_store(HOST_STORE) {
                Some(_) => Ok(()),
                None => Err(format!(
                    "flume's store of the host, {}, is not open: flume host opens it at its start alone",
                    flume_core::drive::store_id_of(HOST_STORE)
                )),
            };
        }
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

    async fn moves(&self, of: Option<&str>) -> Result<(), Vec<String>> {
        let open = self.open_drives(of);
        // With no store open, the run does no move. The run that tried to
        // open the stores says once why none opened.
        if open.is_empty() {
            return Ok(());
        }
        let mut refused = vec![];
        for drive in open {
            // Take the wait on the moves of the store again where it is not
            // held, and say its failure once. Meanwhile each other run does
            // the moves.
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
            // Mark the moves seen before the run reads them. Then a move
            // committed during the run wakes the next run.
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
                    let mut said = self.strays.lock().await;
                    refused.extend(said.unsaid(&drive, done.strays));
                }
                Err(why) => refused.push(why),
            }
        }
        if refused.is_empty() {
            Ok(())
        } else {
            Err(refused)
        }
    }

    /// A store whose drive no file names is offered nothing
    /// (a-launch-is-offered-only-to-hosts-that-can-take-it).
    async fn offers(&self, of: Option<&str>) -> Result<(), Vec<String>> {
        let mut refused = vec![];
        for drive in self.open_drives(of) {
            let accounts = self.accounts.as_ref();
            if let Some(host) = accounts.and_then(|accounts| accounts.host_of(&drive)) {
                refused.extend(self.decide(&drive, &host).await);
            }
        }
        if refused.is_empty() {
            Ok(())
        } else {
            Err(refused)
        }
    }

    async fn controls(&self, of: Option<&str>) -> Result<(), Vec<String>> {
        let open = self.open_drives(of);
        // With no store open, the run does no control. The run that tried
        // to open the stores says once why none opened.
        if open.is_empty() {
            return Ok(());
        }
        let mut refused = vec![];
        for drive in open {
            // Take the wait on the controls of the store again where it is
            // not held, and say its failure once. Meanwhile each other run
            // does the controls.
            let mut held = self.controls.lock().await;
            if !held.contains_key(&drive) {
                let mut unwatched = self.controls_unwatched.lock().await;
                match self.follow_controls(&drive).await {
                    Ok(wait) => {
                        held.insert(drive.clone(), wait);
                        unwatched.remove(&drive);
                    }
                    Err(why) => {
                        if unwatched.get(&drive) != Some(&why) {
                            refused.push(format!(
                                "the wait on the live controls of flume's store {} did not open: {why}; flume host does them at each of its other runs",
                                flume_core::drive::store_id_of(&drive)
                            ));
                        }
                        unwatched.insert(drive.clone(), why);
                    }
                }
            }
            // Mark the controls seen before the run reads them. Then a
            // control committed during the run wakes the next run.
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
                core.answer_controls(&of, host.as_deref())
            })
            .await
            .and_then(|done| done);
            match done {
                Ok(done) => {
                    refused.extend(done.refused);
                    let mut said = self.control_strays.lock().await;
                    refused.extend(said.unsaid(&drive, done.strays));
                }
                Err(why) => refused.push(why),
            }
        }
        if refused.is_empty() {
            Ok(())
        } else {
            Err(refused)
        }
    }

    async fn merges(&self, of: Option<&str>) -> Result<(), Vec<String>> {
        let mut refused = vec![];
        // With no store open, the run does no request, as it does no
        // control.
        for drive in self.open_drives(of) {
            // Take the wait on the open requests of the store again where it
            // is not held, and say its failure once. Meanwhile each other run
            // does the requests.
            let mut held = self.merges.lock().await;
            if !held.contains_key(&drive) {
                let mut unwatched = self.merges_unwatched.lock().await;
                match self.follow_merge_requests(&drive).await {
                    Ok(wait) => {
                        held.insert(drive.clone(), wait);
                        unwatched.remove(&drive);
                    }
                    Err(why) => {
                        if unwatched.get(&drive) != Some(&why) {
                            refused.push(format!(
                                "the wait on the requests to merge of flume's store {} did not open: {why}; flume host does them at each of its other runs",
                                flume_core::drive::store_id_of(&drive)
                            ));
                        }
                        unwatched.insert(drive.clone(), why);
                    }
                }
            }
            // Mark the requests seen before the run reads them. Then a
            // request committed during the run wakes the next run.
            if let Some(wait) = held.get_mut(&drive) {
                wait.seen();
            }
            drop(held);
            let build = self.build.clone();
            let of = drive.clone();
            let done = core(&self.tasks, move || build()?.answer_merges(&of))
                .await
                .and_then(|done| done);
            match done {
                Ok(done) => {
                    let queued = flume_seams::MergeStatusWord::Queued;
                    let mut said = done.said.iter();
                    let goes_on = said.any(|(_, _, status)| status.status == queued);
                    if goes_on || !done.left.is_empty() {
                        self.merging().insert(drive.clone());
                    } else {
                        self.merging().remove(&drive);
                    }
                    refused.extend(done.refused);
                }
                Err(why) => refused.push(why),
            }
            let build = self.build.clone();
            let of = drive.clone();
            let closes = core(&self.tasks, move || build()?.answer_closes(&of))
                .await
                .and_then(|done| done);
            match closes {
                Ok(done) => {
                    if !done.left.is_empty() {
                        self.merging().insert(drive.clone());
                    }
                    refused.extend(done.refused);
                }
                Err(why) => refused.push(why),
            }
            match self.member_messages(&drive).await {
                Ok(done) => {
                    if !done.left.is_empty() {
                        self.merging().insert(drive);
                    }
                    refused.extend(done.refused);
                }
                Err(why) => refused.push(why),
            }
        }
        if refused.is_empty() {
            Ok(())
        } else {
            Err(refused)
        }
    }

    async fn document(&self) -> Result<String, String> {
        let open = self.opened.open_stores();
        let closed = self.opened.closed();
        let host = self.opened.host_store();
        core(&self.tasks, move || stores_document(open, closed, host)).await?
    }

    async fn moved(&self, stop: &CancellationToken) -> Woke {
        let mut moves = self.moves.lock().await;
        let mut controls = self.controls.lock().await;
        let mut merges = self.merges.lock().await;
        let mut offers = self.offers.lock().await;
        let mut host = self.host_waits.lock().await;
        if moves.is_empty()
            && controls.is_empty()
            && merges.is_empty()
            && offers.is_empty()
            && host.is_none()
        {
            drop((moves, controls, merges, offers, host));
            return tokio::select! {
                () = self.reopens_next() => Woke::Every,
                woke = self.stirred() => woke,
            };
        }
        // Which wait woke, the moves', the controls', the requests' or the
        // offers' of a store, and its drive, or the one on the store of the
        // host.
        enum Followed {
            Moves,
            Controls,
            Merges,
            Offers,
            Host,
        }
        type Ended = (Followed, String, Result<(), String>);
        let mut waits: Vec<std::pin::Pin<Box<dyn Future<Output = Ended> + Send + '_>>> = vec![];
        for (drive, wait) in moves.iter_mut() {
            let drive = drive.clone();
            waits.push(Box::pin(async move {
                (Followed::Moves, drive, wait.changed(stop).await)
            }));
        }
        for (drive, wait) in controls.iter_mut() {
            let drive = drive.clone();
            waits.push(Box::pin(async move {
                (Followed::Controls, drive, wait.changed(stop).await)
            }));
        }
        for (drive, wait) in merges.iter_mut() {
            let drive = drive.clone();
            waits.push(Box::pin(async move {
                (Followed::Merges, drive, wait.changed(stop).await)
            }));
        }
        for (drive, wait) in offers.iter_mut() {
            let drive = drive.clone();
            waits.push(Box::pin(async move {
                (Followed::Offers, drive, wait.changed(stop).await)
            }));
        }
        if let Some(wait) = host.as_mut() {
            waits.push(Box::pin(async move {
                let drive = HOST_STORE.to_string();
                (Followed::Host, drive, wait.changed(stop).await)
            }));
        }
        let woke = tokio::select! {
            (woke, _, _) = futures::future::select_all(waits) => woke,
            () = self.reopens_next() => return Woke::Every,
            woke = self.stirred() => return woke,
        };
        let (followed, drive, woke) = woke;
        if woke.is_err() {
            match followed {
                Followed::Moves => {
                    moves.remove(&drive);
                }
                Followed::Controls => {
                    controls.remove(&drive);
                }
                Followed::Merges => {
                    merges.remove(&drive);
                }
                Followed::Offers => {
                    offers.remove(&drive);
                }
                Followed::Host => {
                    host.take();
                    let store = self.host.lock().await.clone();
                    if let Some(why) = store.and_then(|store| store.closed()) {
                        self.opened.host_closed.send_replace(Some(why));
                    }
                }
            }
            return Woke::Every;
        }
        match followed {
            Followed::Moves => Woke::Moves(Some(drive)),
            Followed::Controls => Woke::Controls(Some(drive)),
            Followed::Merges => Woke::Merges(Some(drive)),
            Followed::Offers => Woke::Offers(Some(drive)),
            Followed::Host => Woke::Every,
        }
    }

    /// Lets each store go. The end of each store shuts it and drains its
    /// session, and the resident's tracker waits on that end.
    async fn close(&self) {
        self.opened.shut("flume host has stopped");
        self.moves.lock().await.clear();
        self.controls.lock().await.clear();
        self.merges.lock().await.clear();
        self.offers.lock().await.clear();
        self.drives.lock().await.clear();
        self.host_waits.lock().await.take();
        self.host.lock().await.take();
    }
}

/// The file in flume's state folder that the resident holds its lock on.
/// So a host runs one `flume host` at a time (one-resident-per-tool).
pub const LOCK: &str = "host.lock";

/// Takes the lock of the host's resident in `state`. The lock holds while
/// the file it answers is open. Where another process holds the lock, it
/// answers the words that say why not.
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

/// Starts flume host, then serves on `tasks` until their token is
/// cancelled.
/// It opens flume's store of the host first, and then flume's store of
/// each drive it serves, `local` among them, in flume's data folder or
/// state folder of `folders`
/// (a-history-that-only-its-host-holds-lives-in-the-data-folder).
/// The drives include each drive that a `host.toml` of `accounts` names.
/// It opens each store into the slots that each core of flume host takes.
/// Only then does it bind the socket at `socket`. So no ask reaches flume
/// host before its stores are open.
/// Then it runs each of these as a task of `tasks`
/// (flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once,
/// a-host-has-no-runner), in this order:
/// - the status re-read of the state folder, the lead of the stores and
///   the server of the socket, which read flume's state and serve asks
///   and move no place;
/// - flume host's start, [`begin`], awaited before anything else is
///   started: every live start observed, each whose agent exited closed
///   as it stood, and what waits on the room it freed started, with no
///   wait on the merge queue
///   (every-step-of-a-start-reads-whether-its-agent-lives-first,
///   places-are-independent);
/// - the claims of the live places' worktrees ([`claim_at_start`]),
/// - the watch, with `every` as its bound, whose subscription and settles
///   follow,
/// - the task that reads the host's capacity. That task holds a socket to
///   the cloud of each account the host is attached to
///   ([`crate::host::socket::carry`]),
/// - the keeper of each drive's follows that those sockets hear
///   ([`crate::host::keep_follows`]),
/// - the keeper of each drive's main checkouts and their workspaces, by
///   what `checkouts` reads at each keep ([`crate::host::keep_checkouts`];
///   flume-host-keeps-a-main-checkout-of-each-repository).
///
/// At the start it reads the repositories that a client gave each drive,
/// from flume's store of the host. Where they cannot be read, it
/// says so in one line. It hands the one holder of the repositories to the
/// server of the socket, which takes the asks that change them. It also
/// hands the holder to each socket to the cloud, which sends them
/// (a-connected-host-registers-the-repositories-its-configuration-gives-each-drive,
/// flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
/// While no client gave any, it finds them itself, by the root of clones
/// and the accounts' folder that `checkouts` reads
/// ([`crate::host::repositories::finder`]).
/// `lines` writes each line whole. The words of each task follow
/// `flume host:` ([`subject`]), and each line about the cloud starts with
/// its time.
/// Otherwise it answers the words that kept it from serving. When its
/// store of the host does not open, flume host does not start, binds no
/// socket, and the host's service manager starts it again. When the store
/// of a drive does not open, `local`'s among them, that store stays closed
/// with its words. The first run of the lead says them, and the store
/// holds back no other
/// (flume-host-opens-its-store-before-it-binds-its-socket,
/// places-are-independent,
/// a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host,
/// a-hosts-own-bookkeeping-stays-apart-from-every-drive).
#[allow(clippy::too_many_arguments)]
pub async fn serves<Q: Subscribes>(
    build: Build,
    opened: Arc<Opened>,
    queue: Q,
    every: Seconds,
    folders: &weir_resident::store::Folders,
    socket: &std::path::Path,
    accounts: crate::host::attach::Accounts,
    checkouts: crate::host::checkouts::ReadKeeping,
    calls: crate::git::ChildCall,
    tasks: &Tasks,
    lines: Say,
) -> Result<(), String> {
    let state = folders.state.as_path();
    let say = subject(lines.clone());
    // `opened` is flume host's slots of its open stores. Each core that
    // flume host builds takes them (reads-go-through-the-resident). Each
    // commit that a store takes is told to `changes`.
    let changes = opened.changes.clone();
    // Before any core is built, so none changes a place beside its queue.
    opened.queues.serve();
    // The host's copies of its accounts' ledgers, each opened once: the
    // relays and the lead read them.
    let ledgers = Arc::new(crate::host::relays::member::Ledgers::of(
        folders.clone(),
        tasks.clone(),
    ));
    let keeps = DriveLead::new(
        build.clone(),
        folders.clone(),
        tasks.clone(),
        opened.clone(),
    )
    .with_accounts(accounts.clone())
    .with_ledgers(ledgers.clone());
    keeps.open_host().await.map_err(|why| {
        format!(
            "flume's store of the host, {}, did not open, so flume host does not serve: {why}",
            flume_core::drive::store_id_of(HOST_STORE)
        )
    })?;
    // Each act that the last run of flume host began and did not see end
    // ends as its store's queues open, so no ask of this run's is taken for
    // one of the last's
    // (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    // Each drive's store that does not open, `local`'s among them, stays
    // closed in its slot with its words. The first run of the lead says
    // them as it opens the store again.
    keeps.open().await;
    // What the hooks left while no flume host ran is taken in before any
    // ask (each-command-of-flume-asks-flume-host).
    let (cores, said) = (opened.cores(build.clone()), say.clone());
    let taken = core(tasks, move || {
        cores().map(|core| crate::messages::take_in_every(&core, None, &said))
    });
    if let Err(words) = taken.await.and_then(|done| done) {
        say(&format!("the hooks' messages were not taken in: {words}"));
    }
    // The repositories that a client gave each drive, as flume host kept
    // them before it stopped. The server of the socket gets them and takes
    // the asks that change them. Each socket to the cloud gets them too.
    let records = opened.host_records();
    let (holder, unread) = core(tasks, move || {
        crate::host::repositories::Repositories::over(records)
    })
    .await?;
    let repositories = Arc::new(holder);
    if let Some(words) = unread {
        lines(&crate::host::socket::line(
            &weir_resident::tasks::Clock::system(),
            &words,
        ));
    }
    let listener = crate::served::bind(socket)?;
    // flume host names its version where its package names one, and
    // always its revision
    // (a-tool-reads-its-version-from-the-package-that-installed-it).
    let named = match crate::version::own() {
        Some(version) => format!("flume {version}, revision {}", crate::version::REVISION),
        None => format!("flume of revision {}", crate::version::REVISION),
    };
    say(&format!(
        "{named} keeps watch over the host, settling at each change its merge queue's subscription hears and at least every {every} seconds, and serves status on {}",
        socket.display()
    ));
    // The name that the host goes by and the kinds that it takes, which a
    // person checks before the host takes work
    // (a-host-is-named-once-at-its-first-attach).
    let cores = opened.cores(build.clone());
    match core(tasks, move || cores().map(|core| core.computer_said())).await {
        Ok(Ok(lines)) => lines.iter().for_each(|line| say(line)),
        Ok(Err(words)) | Err(words) => {
            say(&format!(
                "the computer's name and kinds were not read: {words}"
            ));
        }
    }
    match crate::served::watch_state(state, changes.clone()) {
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
    let shortage: Arc<Shortage> = Arc::default();
    let (store_asks, asked) = mpsc::unbounded_channel();
    {
        let following = changes.subscribe();
        let say = say.clone();
        tasks.spawn(move |stop| async move {
            lead(&keeps, following, asked, stop, say).await;
        });
    }
    {
        let reads = Arc::new(
            crate::served::CoreReads::with_store(
                besides(
                    opened.cores(build.clone()),
                    tasks,
                    say.clone(),
                    shortage.clone(),
                ),
                tasks.clone(),
                store_asks,
                opened.clone(),
            )
            .stamping(state)
            .saying(say.clone())
            // A command answers once what it began has ended, its launch's
            // readiness among it.
            .commanding(opened.cores(build.clone()), calls),
        );
        let served = tasks.clone();
        let say = say.clone();
        let given = repositories.clone();
        let changes = changes.clone();
        tasks.spawn(move |_| async move {
            crate::served::serve(listener, reads, given, changes, &served, say).await;
        });
    }
    // flume host's start observes every live start before anything that
    // watches for other work starts: its claims, its socket to the cloud,
    // its keepers and its watch
    // (every-step-of-a-start-reads-whether-its-agent-lives-first).
    let watch = Watch::new(
        besides(
            opened.cores(build.clone()),
            tasks,
            say.clone(),
            shortage.clone(),
        ),
        every,
        say.clone(),
        tasks.clone(),
    )
    .telling(changes.clone())
    .stirring(&opened)
    .within(files::free, shortage.clone());
    let ends = begin(&watch, &say).await;
    {
        // Each live place's worktree claimed for flume host, once its
        // stores are open and its socket is bound, since the merge queue takes
        // a claim only from the process it finds serving that socket
        // (a-worktree-names-its-one-submitter).
        let cores = opened.cores(build.clone());
        let (claiming, say) = (tasks.clone(), say.clone());
        tasks.spawn(move |_| async move {
            claim_at_start(cores, &claiming, say, &shortage).await;
        });
    }
    {
        // Read the host's capacity at once and at each change.
        // Carry it on a socket to the cloud of each account that the host
        // is attached to. With no attachment, there is no socket.
        // Each drive's follows that a socket hears are kept as the drive's
        // sources by a keeper of their own, which ends with flume host.
        let cores = opened.cores(build);
        let following = changes.subscribe();
        let carrying = tasks.clone();
        let follows = crate::host::keep_follows(tasks, lines.clone());
        // While no client gave the drives' repositories, as on a computer
        // with no runner, flume host finds them itself.
        let keeping = checkouts.clone();
        crate::host::repositories::finder(
            repositories.clone(),
            Arc::new(move || keeping().map(|read| (read.clones, read.accounts))),
            tasks,
            lines.clone(),
        );
        crate::host::keep_checkouts(tasks, checkouts, lines.clone());
        // flume's own version, the one its package names, goes among the
        // host's versions
        // (a-tool-reads-its-version-from-the-package-that-installed-it).
        let versions =
            crate::host::socket::HostVersions::of(crate::version::own().map(str::to_string));
        // The relays of agents' terminals to members' pages.
        let relays = crate::host::relays::Relays::new(cores.clone(), ledgers);
        tasks.spawn(move |_| async move {
            crate::host::socket::carry(
                cores,
                versions,
                accounts,
                repositories,
                follows,
                relays,
                following,
                carrying,
                lines,
            )
            .await;
        });
    }
    {
        let ran = tasks.clone();
        tasks.spawn(move |_| async move {
            run(
                &watch,
                queue,
                Duration::from_secs(every),
                changes,
                ends,
                &ran,
                say,
            )
            .await;
        });
    }
    Ok(())
}

/// flume host's children: weir-resident's `Children` of flume's state
/// folder `state`, under the stop of `tasks`, at most [`BLOCKING`] at one
/// time, the bound of the blocking pool where each git call holds its core
/// call's thread. Owning them sweeps the folder's records, ending each
/// leftover group of an owner that ended
/// (a-resident-ends-its-leftover-worker-groups-when-it-starts), and the
/// stop of `tasks` ends each child with its grace
/// (workers-end-with-their-owner, nothing-detached). It gives them and the
/// build that flume host's tasks share: `over` bound to them, so that each
/// core flume host builds runs its git through them. Each of those cores
/// gets flume host's one halt, which a task of `tasks` sets once their
/// token is cancelled, so whatever stops the tasks ends each wait on
/// another tool's resident
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds). No setting of the
/// host gives their bound, as no setting gives the merge queue's resident
/// its bound for its git: a departure from workers-within-their-tools-limit
/// and one-worker-limit-per-tool. Otherwise it answers the words that name
/// the folder. Each core's terminals keep their records in `records`.
pub async fn children(
    over: BuildOver,
    records: flume_seams::RecordsOf,
    state: &std::path::Path,
    tasks: &Tasks,
) -> Result<(Children, crate::git::ChildCall, Build), String> {
    let children = Children::own(state, tasks, BLOCKING)
        .await
        .map_err(|error| {
            format!(
                "flume host's children in {} could not be owned: {error}",
                state.display()
            )
        })?;
    let halt = Halt::default();
    let calls = crate::git::ChildCall::of(Arc::new(children.clone())).with_halt(halt.clone());
    let halts = halt.clone();
    tasks.spawn(move |stop| async move {
        stop.cancelled().await;
        halts.halt();
    });
    let given = calls.clone();
    Ok((
        children,
        given,
        Arc::new(move || over(calls.clone(), halt.clone(), Some(records.clone()))),
    ))
}

/// The name flume host's run goes by in its log, before each of its
/// lines (a-resident-writes-why-it-ends).
pub const RESIDENT: &str = "flume host";

/// Why `flume host` did not run, or ended on an error: its words, which
/// `flume host` prints as `refused: <words>`, or a start that
/// weir-resident refused, whose one line in the log says why
/// (an-older-client-never-ends-a-newer-resident).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// The words of what kept flume host from running, or ended it.
    Words(String),
    /// The record of the newest version that has run as flume host names
    /// a newer version, or does not read: flume host started no resident,
    /// and its log has said why.
    StartsNoResident,
}

/// `flume host`: the host's resident over its own core and the merge
/// queue's subscription. First it raises its limit on open files as far as
/// the system lets it ([`files::raise`]), and says where it could not. It
/// takes its lock, then starts its run, as
/// weir-resident's [`ResidentRun`] starts a resident's: it starts no resident
/// where the record of the newest version that has run as flume host,
/// `resident/newest` in flume's state folder, names a newer version than
/// its own or does not read, its log saying why in one line; else it
/// raises the record to its own version and marks its run in
/// `resident/run` (an-older-client-never-ends-a-newer-resident). It then
/// owns its [`children`] and serves as [`serves`] starts it, until a
/// SIGTERM or a SIGINT. It runs on weir-resident's runtime. Every task
/// runs on one [`Tasks`], and the calls of the core run on its blocking
/// pool, bounded by [`BLOCKING`]
/// (the-runtime-flavour-is-chosen-in-main-and-tests-pause-tokios-clock).
/// Each core it builds is `over` its children. Once its tasks have
/// stopped and its socket is gone, it ends its run with the one line of
/// why it ends, the signal or the error, and removes the mark
/// (a-resident-writes-why-it-ends). Its log is its standard error, where
/// each of its lines goes. Otherwise it answers what kept it from running.
pub fn host<Q: Subscribes>(over: BuildOver, queue: Q, every: Seconds) -> Result<(), Refused> {
    if let Err(words) = files::raise() {
        eprintln!(
            "flume host: the limit on open files stays as flume host was started with: {words}"
        );
    }
    let state = crate::host::config::flume_state().map_err(Refused::Words)?;
    let _lock = lock(&state).map_err(Refused::Words)?;
    let run = ResidentRun::start(
        &state,
        RESIDENT,
        crate::version::word(),
        Clock::system(),
        Box::new(std::io::stderr()),
    )
    .map_err(|error| match error {
        StartError::Refused(_) => Refused::StartsNoResident,
        error => Refused::Words(error.to_string()),
    })?;
    crate::commands::says_left_out();
    let (ran, socket) = hosted(over, queue, every, &state);
    if let Some(socket) = socket {
        let _ = std::fs::remove_file(&socket);
    }
    let why = match &ran {
        Ok(signal) => Why::Signal(*signal),
        Err(words) => Why::Error(words.clone()),
    };
    let ended = run.end(why);
    match (ran, ended) {
        (Ok(_), Ok(())) => Ok(()),
        (Ok(_), Err(end)) => Err(Refused::Words(end.to_string())),
        (Err(words), Ok(())) => Err(Refused::Words(words)),
        (Err(words), Err(end)) => Err(Refused::Words(format!("{words}; and {end}"))),
    }
}

/// The records of flume host's terminals, in its store of the host, which
/// `opened` gives once it is open. Every core shares them, so that two writes
/// of one record never meet.
fn terminal_records(opened: Arc<Opened>, state: &std::path::Path) -> flume_seams::RecordsOf {
    use std::time::{SystemTime, UNIX_EPOCH};
    let clock: flume_core::Clock = Arc::new(|| {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        (now.map_or(0, |now| now.as_secs()), "terminal".into(), None)
    });
    let texts = Arc::new(crate::profiles::store::state_dir::StateDir::at(state));
    flume_core::machine::terminals::Terminals::new(opened, texts, clock).of_each()
}

/// flume host's run once it has started: it owns its children of flume's
/// state folder `state` and serves, until a SIGTERM or a SIGINT, whose
/// number it gives once its tasks have stopped; else the words of what
/// ended it. It gives the path of its socket beside them, where it read
/// one, so that the run's end comes once the socket is gone.
fn hosted<Q: Subscribes>(
    over: BuildOver,
    queue: Q,
    every: Seconds,
    state: &std::path::Path,
) -> (Result<i32, String>, Option<std::path::PathBuf>) {
    let folders = match crate::host::config::flume_data() {
        Ok(data) => weir_resident::store::Folders {
            data,
            state: state.to_path_buf(),
        },
        Err(why) => return (Err(why), None),
    };
    let socket = match crate::served::socket() {
        Ok(socket) => socket,
        Err(why) => return (Err(why), None),
    };
    let ran = (|| {
        let runtime = weir_resident::tasks::runtime(BLOCKING)
            .map_err(|error| format!("building flume host's runtime: {error}"))?;
        runtime.block_on(async {
            use tokio::signal::unix::{signal, SignalKind};
            let mut terminate = signal(SignalKind::terminate())
                .map_err(|error| format!("listening for SIGTERM: {error}"))?;
            let mut interrupt = signal(SignalKind::interrupt())
                .map_err(|error| format!("listening for SIGINT: {error}"))?;
            let tasks = Tasks::new();
            let opened = Arc::new(Opened::default());
            let records = terminal_records(opened.clone(), state);
            let (children, calls, build) = match children(over, records, state, &tasks).await {
                Ok(owned) => owned,
                Err(why) => {
                    end(&tasks).await;
                    return Err(why);
                }
            };
            // The host's attachments. The host's key signs the sync of each
            // store. The credential store gives the key only when a sync
            // asks for a token.
            let accounts = match crate::host::attach::Accounts::of_host(children.clone()) {
                Ok(accounts) => accounts,
                Err(why) => {
                    end(&tasks).await;
                    return Err(why);
                }
            };
            let lines: Say = Arc::new(|line| eprintln!("{line}"));
            let checkouts = crate::host::keeping_of_host(calls.clone());
            let stores = opened.clone();
            let ending = opened.cores(build.clone());
            let served = serves(
                build, opened, queue, every, &folders, &socket, accounts, checkouts, calls, &tasks,
                lines,
            );
            if let Err(why) = served.await {
                end(&tasks).await;
                return Err(why);
            }
            let signal = tokio::select! {
                _ = terminate.recv() => libc::SIGTERM,
                _ = interrupt.recv() => libc::SIGINT,
                why = stores.host_closed() => {
                    end(&tasks).await;
                    return Err(format!("flume host ends, and its service starts it again: {why}"));
                }
            };
            say_the_end(&tasks, &stores.watches, ending).await;
            end(&tasks).await;
            Ok(signal)
        })
    })();
    (ran, Some(socket))
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_conformance::seams::drive::launch_of;
    use std::sync::Mutex;

    /// The order in which the host's start, each settle and each hold of
    /// the subscription came, as the fakes that share it log them.
    type Order = Arc<Mutex<Vec<String>>>;

    /// Settles that count themselves and answer `followed`, keeping what
    /// takes the ends of the watches on the agents, and moving
    /// what the resident follows at the test's word, as a place's settle
    /// beside the watch moves it. Each host start and each settle is
    /// logged in `order`.
    struct Counted {
        at: Mutex<Vec<Instant>>,
        /// The changes of the merge queue that the resident told, each time
        /// it did.
        told: Mutex<Vec<QueueChanges>>,
        followed: Mutex<BTreeSet<String>>,
        ends: Mutex<Option<Ends>>,
        /// The ends that the resident took to their places' queues, and when.
        ended: Mutex<Vec<(Instant, AgentEnd)>>,
        moved: Notify,
        /// When a place's time comes, none where no place waits for one.
        rings: Mutex<Option<Instant>>,
        /// When the clock rang.
        rung: Mutex<Vec<Instant>>,
        order: Order,
    }

    impl Counted {
        fn new(followed: &[&str]) -> Arc<Counted> {
            Arc::new(Counted {
                at: Mutex::new(vec![]),
                told: Mutex::default(),
                followed: Mutex::new(followed.iter().map(|r| r.to_string()).collect()),
                ends: Mutex::new(None),
                ended: Mutex::default(),
                moved: Notify::new(),
                rings: Mutex::default(),
                rung: Mutex::default(),
                order: Order::default(),
            })
        }

        fn count(&self) -> usize {
            self.at.lock().unwrap().len()
        }

        /// A watch heard the end of the agent of the place `place`.
        fn exit(&self, place: &str) {
            let ends = self.ends.lock().unwrap().clone().expect("what takes ends");
            ends(an_end(place));
        }

        /// The places whose ends the resident took, in the order it did.
        fn ends_taken(&self) -> Vec<String> {
            let ended = self.ended.lock().unwrap();
            ended.iter().map(|(_, end)| end.place.0.clone()).collect()
        }

        /// A place's settle ended, and moved what the resident follows to
        /// `followed`.
        fn move_follow(&self, followed: &[&str]) {
            *self.followed.lock().unwrap() = followed.iter().map(|r| r.to_string()).collect();
            self.moved.notify_one();
        }

        /// What the resident told of the merge queue, but for the first
        /// readings of `/repository`.
        fn told(&self) -> Vec<QueueChanges> {
            let mut first = QueueChanges::default();
            first.whole("/repository");
            let told = self.told.lock().unwrap();
            told.iter()
                .filter(|told| **told != first)
                .cloned()
                .collect()
        }
    }

    impl Settles for Arc<Counted> {
        async fn on_exit(&self, ends: Ends) {
            *self.ends.lock().unwrap() = Some(ends);
        }

        fn ended(&self, end: AgentEnd) {
            self.ended.lock().unwrap().push((Instant::now(), end));
        }

        async fn on_host_start(&self) -> Option<flume_core::HostStarted> {
            self.order.lock().unwrap().push("on_host_start".into());
            Some(flume_core::HostStarted::default())
        }

        async fn settle(&self) -> Result<(), String> {
            self.order.lock().unwrap().push("settle".into());
            self.at.lock().unwrap().push(Instant::now());
            Ok(())
        }

        async fn heard(&self, changes: &QueueChanges) -> Result<(), String> {
            self.told.lock().unwrap().push(changes.clone());
            Ok(())
        }

        async fn hears_none(&self, _: bool) {
            self.order.lock().unwrap().push("hears_none".into());
        }

        async fn next(&self, _: &BTreeSet<Named>) -> Result<Next, String> {
            let rings = *self.rings.lock().unwrap();
            Ok(Next {
                follow: self.followed.lock().unwrap().clone(),
                rings: rings.map(|at| at.saturating_duration_since(Instant::now())),
                ..Next::default()
            })
        }

        fn seat(&self) {}

        fn messages(&self) {}

        async fn ring(&self) {
            self.rung.lock().unwrap().push(Instant::now());
            *self.rings.lock().unwrap() = None;
        }

        async fn moved(&self) {
            self.moved.notified().await;
        }
    }

    /// The end of the first agent of the place `place`.
    fn an_end(place: &str) -> AgentEnd {
        AgentEnd {
            place: PlaceId::new(place),
            start: flume_seams::Identity {
                repository: "/repository".into(),
                place: place.into(),
                stage: "code".into(),
                start: 1,
                resume: 0,
            },
        }
    }

    /// The changes of each branch of `of`, by its repository.
    fn branches(of: &[(&str, &str)]) -> QueueChanges {
        let mut changes = QueueChanges::default();
        for (repository, branch) in of {
            changes.branch(repository, branch);
        }
        changes
    }

    /// A subscription that the test drives. Each hold records what it
    /// follows, is logged in `order`, hands its `heard` to the test, and
    /// ends at the test's word.
    #[derive(Clone, Default)]
    struct Driven {
        holds: Arc<Mutex<usize>>,
        follows: Arc<Mutex<Vec<BTreeSet<String>>>>,
        heard: Arc<Mutex<Option<Arc<Heard>>>>,
        end: Arc<Notify>,
        /// Whether nothing answers where the merge queue is.
        away: Arc<Mutex<bool>>,
        order: Order,
    }

    impl Driven {
        fn hear(&self) {
            self.hear_in("/repository", "main");
        }

        fn hear_in(&self, repository: &str, branch: &str) {
            if let Some(heard) = self.heard.lock().unwrap().as_ref() {
                heard.change(repository, branch);
            }
        }
    }

    impl Subscribes for Driven {
        async fn hold(
            &self,
            mut follow: watch::Receiver<BTreeSet<String>>,
            heard: Arc<Heard>,
            stop: CancellationToken,
        ) -> String {
            *self.holds.lock().unwrap() += 1;
            self.order.lock().unwrap().push("hold".into());
            *self.heard.lock().unwrap() = Some(heard.clone());
            let away = *self.away.lock().unwrap();
            heard.reaches(!away);
            if away {
                return "nothing answers".into();
            }
            loop {
                let wanted = follow.borrow_and_update().clone();
                for repository in &wanted {
                    heard.first(repository);
                }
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

    /// Runs the resident in the background over `settles` and `queue`. It
    /// answers the token that stops it, and the handle of the task.
    fn started(
        settles: Arc<Counted>,
        queue: Driven,
    ) -> (CancellationToken, tokio::task::JoinHandle<()>) {
        let tasks = Tasks::new();
        let stop = tasks.token().clone();
        let handle = tokio::spawn(async move {
            let ends = begin(&settles, &quiet()).await;
            run(
                &settles,
                queue,
                MINUTE,
                Changes::default(),
                ends,
                &tasks,
                quiet(),
            )
            .await
        });
        (stop, handle)
    }

    /// A store that counts its runs and opens only once `opens` lets it.
    /// While `refuses` holds, it says that two answers of each run were
    /// refused. At the end of each run's moves it moves `stirs`, where it
    /// holds one, as a change heard while the run ran.
    #[derive(Default)]
    struct Kept {
        runs: Mutex<usize>,
        controls_done: Mutex<usize>,
        merges_done: Mutex<usize>,
        opens: Mutex<bool>,
        refuses: Mutex<bool>,
        stirs: Mutex<Option<watch::Sender<u64>>>,
        said: Mutex<Vec<String>>,
        /// What its waits wake the lead for, and that one did.
        wakes: Mutex<Vec<Woke>>,
        woken: Notify,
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

        /// While the store does not open, no store is open, so a run does no
        /// move.
        async fn moves(&self, _: Option<&str>) -> Result<(), Vec<String>> {
            if !*self.opens.lock().unwrap() {
                return Ok(());
            }
            *self.runs.lock().unwrap() += 1;
            // A run takes a moment, so the lead can hear a settle meanwhile.
            sleep(Duration::from_secs(5)).await;
            if let Some(stirs) = self.stirs.lock().unwrap().as_ref() {
                stirs.send_modify(|moves| *moves += 1);
            }
            if *self.refuses.lock().unwrap() {
                Err(vec![
                    "flume's store refused the answer of the move one".into(),
                    "flume's store refused the answer of the move two".into(),
                ])
            } else {
                Ok(())
            }
        }

        /// While the store does not open, no store is open, so a run does
        /// no live control.
        async fn controls(&self, _: Option<&str>) -> Result<(), Vec<String>> {
            if !*self.opens.lock().unwrap() {
                return Ok(());
            }
            *self.controls_done.lock().unwrap() += 1;
            Ok(())
        }

        async fn offers(&self, _: Option<&str>) -> Result<(), Vec<String>> {
            Ok(())
        }

        async fn merges(&self, _: Option<&str>) -> Result<(), Vec<String>> {
            if *self.opens.lock().unwrap() {
                *self.merges_done.lock().unwrap() += 1;
            }
            Ok(())
        }

        async fn document(&self) -> Result<String, String> {
            let closed = self.open().await;
            Ok(format!(
                r#"{{"store":"flume_local","runs":{},"closed":{closed:?}}}"#,
                self.runs()
            ))
        }

        async fn moved(&self, _: &CancellationToken) -> Woke {
            loop {
                if let Some(woke) = self.wakes.lock().unwrap().pop() {
                    return woke;
                }
                self.woken.notified().await;
            }
        }

        async fn close(&self) {}
    }

    impl Kept {
        fn runs(&self) -> usize {
            *self.runs.lock().unwrap()
        }
    }

    /// The settling spec's scenario "One wait of the lead": a wake for one
    /// thing of a store runs over that thing alone.
    #[tokio::test(start_paused = true)]
    async fn a_wake_of_the_lead_runs_over_what_woke_it_alone() {
        let kept = Arc::new(Kept::default());
        *kept.opens.lock().unwrap() = true;
        let stop = CancellationToken::new();
        let (_changed, changes) = watch::channel(0u64);
        let (_asks, asked) = mpsc::unbounded_channel();
        let leading = {
            let (kept, stop) = (kept.clone(), stop.clone());
            tokio::spawn(async move { lead(&kept, changes, asked, stop, quiet()).await })
        };
        let did = || {
            let controls = *kept.controls_done.lock().unwrap();
            (kept.runs(), controls, *kept.merges_done.lock().unwrap())
        };
        sleep(Duration::from_secs(10)).await;
        assert_eq!(did(), (1, 1, 1), "each at its start");
        let local = || Some(flume_core::drive::LOCAL_DRIVE.to_string());
        let wakes = |woke| {
            kept.wakes.lock().unwrap().push(woke);
            kept.woken.notify_one();
            sleep(Duration::from_secs(10))
        };
        wakes(Woke::Controls(local())).await;
        assert_eq!(did(), (1, 2, 1), "the controls alone");
        wakes(Woke::Merges(local())).await;
        assert_eq!(did(), (1, 2, 2), "the requests alone");
        wakes(Woke::Moves(local())).await;
        assert_eq!(did(), (2, 2, 2), "the moves alone");
        stop.cancel();
        leading.await.unwrap();
    }

    /// The settling spec's scenario "The lead's own minute".
    #[tokio::test(start_paused = true)]
    async fn the_lead_runs_at_its_start_and_each_minute_whatever_settles() {
        let settles = Counted::new(&[]);
        let kept = Arc::new(Kept::default());
        *kept.opens.lock().unwrap() = true;
        let tasks = Tasks::new();
        let stop = tasks.token().clone();
        let told = Changes::default();
        let changes = told.subscribe();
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
                let ends = begin(&settles, &quiet()).await;
                run(
                    &settles,
                    Driven::default(),
                    MINUTE,
                    told,
                    ends,
                    &tasks,
                    quiet(),
                )
                .await
            })
        };
        sleep(Duration::from_secs(1)).await;
        assert_eq!((settles.count(), kept.runs()), (1, 1), "at once");
        sleep(Duration::from_secs(10)).await;
        assert_eq!(kept.runs(), 1, "no run for the look heard meanwhile");
        // A run takes five seconds, and the next begins a minute after it.
        sleep(MINUTE).await;
        assert_eq!((settles.count(), kept.runs()), (2, 2), "its own minute");
        // A read ask gets its answer with no run of the lead, so it does no
        // member's move and no live control.
        let controls = *kept.controls_done.lock().unwrap();
        assert_eq!(controls, 2, "each run of the lead does the controls");
        let merges = *kept.merges_done.lock().unwrap();
        assert_eq!(merges, 2, "each run of the lead does the requests to merge");
        let (answer, answered) = oneshot::channel();
        asks.send(LeadAsk::Read(answer)).unwrap();
        let document = answered.await.unwrap().unwrap();
        assert!(document.contains(r#""runs":2"#), "{document}");
        assert_eq!(kept.runs(), 2, "the moves a read did");
        assert_eq!(
            *kept.controls_done.lock().unwrap(),
            controls,
            "the live controls a read did"
        );
        assert_eq!(
            *kept.merges_done.lock().unwrap(),
            merges,
            "the requests to merge a read did"
        );
        // Each refused answer is one line of its own, and the next run tries
        // it again.
        *kept.refuses.lock().unwrap() = true;
        sleep(MINUTE + Duration::from_secs(5)).await;
        assert_eq!(kept.runs(), 3);
        let refused: Vec<String> = kept
            .said
            .lock()
            .unwrap()
            .iter()
            .filter(|line| line.contains("refused the answer") && line.contains("tried again"))
            .cloned()
            .collect();
        assert!(
            refused.len() == 2
                && refused[0].contains("move one")
                && refused[1].contains("move two"),
            "{refused:?}"
        );
        // The lead says once that a store cannot be opened, and runs nothing.
        *kept.opens.lock().unwrap() = false;
        *kept.refuses.lock().unwrap() = false;
        sleep(MINUTE * 2).await;
        assert_eq!(kept.runs(), 3, "no run of a store that is not open");
        let unopened = kept
            .said
            .lock()
            .unwrap()
            .iter()
            .filter(|line| line.contains("not open"))
            .count();
        assert_eq!(unopened, 1, "the store not opened, said once");
        // A read still gets the document. The document names the store that
        // is not open, and why.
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
        // Each run of the lead hears a change while it runs, as writes of
        // places that keep coming make. A read ask gets its answer after the
        // run that the change heard before the ask calls for, and waits on
        // no change heard after it.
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
        // Two runs: the run at the start, and the run that its change calls
        // for.
        assert!(document.contains(r#""runs":2"#), "{document}");
        stop.cancel();
        leading.await.unwrap();
    }

    /// The settling spec's scenario "Each end goes to its own place": each
    /// end that a watch hears is taken at once, whatever the resident waits
    /// for, and settles nothing of the rest of the host.
    #[tokio::test(start_paused = true)]
    async fn each_end_heard_goes_to_its_own_place_at_once() {
        let settles = Counted::new(&["/repository"]);
        let queue = Driven::default();
        let (stop, handle) = started(settles.clone(), queue.clone());
        sleep(Duration::from_secs(30)).await;
        assert_eq!(settles.count(), 1, "the settle at once");
        settles.exit("/one");
        // Two more come while a change of the merge queue gathers.
        queue.hear();
        sleep(Duration::from_millis(100)).await;
        settles.exit("/two");
        settles.exit("/one");
        sleep(Duration::from_millis(100)).await;
        assert_eq!(settles.ends_taken(), ["/one", "/two", "/one"]);
        assert_eq!(settles.count(), 1, "no end settles the host");
        sleep(GATHER).await;
        assert_eq!(settles.count(), 1, "nor does the change");
        assert_eq!(settles.told(), [branches(&[("/repository", "main")])]);
        stop.cancel();
        handle.await.unwrap();
    }

    /// The core's settles, as flume host's watch runs them, logging in
    /// `order` the host's start, with the watches its fake terminal armed
    /// and the two fixes' code stages once it ended, and each settle.
    struct Observing {
        watch: Watch,
        world: Arc<flume_conformance::engine::world::World>,
        places: (flume_seams::PlaceId, flume_seams::PlaceId),
        order: Order,
    }

    impl Settles for Arc<Observing> {
        async fn on_exit(&self, ends: Ends) {
            self.watch.on_exit(ends).await;
        }

        fn ended(&self, end: AgentEnd) {
            self.watch.ended(end);
        }

        async fn on_host_start(&self) -> Option<flume_core::HostStarted> {
            let started = self.watch.on_host_start().await;
            let (one, two) = &self.places;
            self.order.lock().unwrap().push(format!(
                "on_host_start: {} armed, one {:?}, two {:?}",
                self.world.terminal.log.count("watch"),
                self.world.stage_state(one, "code"),
                self.world.stage_state(two, "code"),
            ));
            started
        }

        async fn end_watches(&self) {
            self.watch.end_watches().await;
        }

        async fn settle(&self) -> Result<(), String> {
            self.order.lock().unwrap().push("settle".into());
            self.watch.settle().await
        }

        async fn heard(&self, changes: &QueueChanges) -> Result<(), String> {
            self.watch.heard(changes).await
        }

        async fn hears_none(&self, reached: bool) {
            self.watch.hears_none(reached).await;
        }

        async fn next(&self, named: &BTreeSet<Named>) -> Result<Next, String> {
            self.watch.next(named).await
        }

        async fn ring(&self) {
            self.watch.ring().await;
        }

        fn seat(&self) {
            self.watch.seat();
        }

        fn messages(&self) {
            self.watch.messages();
        }
    }

    /// The settling spec's scenario "A restart after a reboot": flume
    /// host's start observes both live starts, closing the one whose agent
    /// ended while flume host was down lost and leaving the one that runs
    /// begun, before the subscription's hold and before the first settle,
    /// and says once how many it observed and closed.
    #[tokio::test]
    async fn flume_host_observes_every_live_start_before_it_watches() {
        use flume_conformance::engine::{settling::fix_begun, world::World};
        use flume_seams::StageState;
        let world = Arc::new(World::new());
        let one = fix_begun(&world, "one").expect("one begins");
        let two = fix_begun(&world, "two").expect("two begins");
        world.restart();
        world
            .terminal
            .kill(&World::identity("fix", "one", "code", 1));
        world.terminal.log.clear();
        let tasks = Tasks::new();
        let order = Order::default();
        let said: Arc<Mutex<Vec<String>>> = Arc::default();
        let saying = said.clone();
        let say: Say = Arc::new(move |words| saying.lock().unwrap().push(words.to_string()));
        let settles = Arc::new(Observing {
            watch: Watch::new(world_cores(&world), 60, say.clone(), tasks.clone()),
            world: world.clone(),
            places: (one.clone(), two.clone()),
            order: order.clone(),
        });
        let queue = Driven {
            order: order.clone(),
            ..Driven::default()
        };
        let stop = tasks.token().clone();
        let running = {
            let (settles, tasks, say) = (settles.clone(), tasks.clone(), say.clone());
            tokio::spawn(async move {
                let ends = begin(&settles, &say).await;
                run(
                    &settles,
                    queue,
                    MINUTE,
                    Changes::default(),
                    ends,
                    &tasks,
                    say,
                )
                .await
            })
        };
        let seen = |what: &str| order.lock().unwrap().iter().any(|line| line == what);
        let deadline = Instant::now() + Duration::from_secs(20);
        while !(seen("settle") && seen("hold")) && Instant::now() < deadline {
            sleep(Duration::from_millis(20)).await;
        }
        stop.cancel();
        running.await.unwrap();
        let order = order.lock().unwrap().clone();
        assert_eq!(
            order.first(),
            Some(&format!(
                "on_host_start: 2 armed, one {:?}, two {:?}",
                Some(StageState::Lost),
                Some(StageState::Begun)
            )),
            "the host start first, both starts observed: {order:?}"
        );
        assert!(
            order.iter().skip(1).any(|line| line == "hold")
                && order.iter().skip(1).any(|line| line == "settle"),
            "the subscription's hold and the first settle after it: {order:?}"
        );
        let lines: Vec<String> = said
            .lock()
            .unwrap()
            .iter()
            .filter(|line| line.contains("live start"))
            .cloned()
            .collect();
        assert_eq!(
            lines,
            vec!["its start observed 2 live start(s), closed 1 and read 0 unknown".to_string()],
            "said once"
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
    async fn a_panic_in_the_core_is_said_and_the_watch_goes_on() {
        let said: Arc<Mutex<Vec<String>>> = Arc::default();
        let saying = said.clone();
        let say: Say = Arc::new(move |words| saying.lock().unwrap().push(words.to_string()));
        let tasks = Tasks::new();
        let build: Build =
            Arc::new(|| -> Result<flume_core::Engine, String> { panic!("a core that panics") });
        let watching = Watch::new(build, 60, say.clone(), tasks.clone());
        let changes = Changes::default();
        let mut settled = changes.subscribe();
        let ran = tasks.clone();
        let handle = tokio::spawn(async move {
            let ends = begin(&watching, &say).await;
            run(
                &watching,
                Driven::default(),
                MINUTE,
                changes,
                ends,
                &ran,
                say,
            )
            .await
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

    /// A store whose every call panics. A call of a store on the core's
    /// pool may panic in the same way.
    struct Panics;

    impl DriveStore for Panics {
        fn id(&self) -> &str {
            "flume_local"
        }

        fn places(&self) -> Result<Vec<flume_seams::PlaceFacts>, String> {
            panic!("a store that panics")
        }

        fn places_of(&self, _: &BTreeSet<String>) -> Result<Vec<flume_seams::PlaceFacts>, String> {
            panic!("a store that panics")
        }

        fn place(&self, _: &str) -> Result<Option<flume_seams::PlaceFacts>, String> {
            panic!("a store that panics")
        }

        fn unanswered(&self) -> Result<Vec<flume_seams::MoveFacts>, String> {
            panic!("a store that panics")
        }

        fn controls(&self) -> Result<Vec<flume_seams::ControlFacts>, String> {
            panic!("a store that panics")
        }

        fn merge_requests(&self) -> Result<Vec<flume_seams::MergeRequestFacts>, String> {
            panic!("a store that panics")
        }

        fn deliveries(&self, _: u64) -> Result<CommittedDeliveries, String> {
            panic!("a store that panics")
        }

        fn launches(&self, _: u64) -> Result<Vec<flume_seams::NumberedEvent>, String> {
            panic!("a store that panics")
        }

        fn commit(&self, _: &[flume_seams::Event]) -> Result<u64, String> {
            panic!("a store that panics")
        }

        fn sync(&self) -> Result<flume_seams::StoreSync, String> {
            panic!("a store that panics")
        }
    }

    /// flume's data folder and state folder in the kit's scratch, where the
    /// lead opens its stores.
    fn folders_of(kit: &weir_resident::kit::Kit) -> weir_resident::store::Folders {
        weir_resident::store::Folders {
            data: kit.data().to_path_buf(),
            state: kit.state().to_path_buf(),
        }
    }

    /// The folders of a lead that opens no store.
    fn no_folders() -> weir_resident::store::Folders {
        weir_resident::store::Folders {
            data: std::path::PathBuf::new(),
            state: std::path::PathBuf::new(),
        }
    }

    /// The host's attachments in the scratch folder `accounts` under
    /// `state`. A key store in memory signs their syncs.
    fn accounts_in(state: &std::path::Path) -> crate::host::attach::Accounts {
        crate::host::attach::Accounts {
            folder: state.join("accounts"),
            keys: Arc::new(crate::host::attach::tests::MemoryKeys::default()),
            labels: crate::host::attach::labels().expect("the calls' labels"),
        }
    }

    /// The attachments of a host that is not attached: an accounts folder
    /// under `state` that holds no file.
    fn no_accounts(state: &std::path::Path) -> crate::host::attach::Accounts {
        accounts_in(state)
    }

    /// The place `/r/places/fix--one` as the events of a test's own stores
    /// make it, and the drives' stores that hold them.
    fn a_kept_place() -> (
        flume_conformance::kept::Kept,
        Arc<flume_fakes::FakeDriveStores>,
        flume_seams::PlaceId,
    ) {
        let id = flume_seams::PlaceId::new("/r/places/fix--one");
        let drives = Arc::new(flume_fakes::FakeDriveStores::default());
        let kept = flume_conformance::kept::Kept::new(
            flume_fakes::FakeStore::default(),
            drives.clone(),
            Arc::new(flume_fakes::FakeHost::default()),
        );
        kept.put(&id, flume_conformance::scenario::sample_held(&id, "/r"));
        (kept, drives, id)
    }

    /// A core over the fakes, with the store `store` and the drive store
    /// `drive`. `profiles::core` builds a core in the same way, with the
    /// socket's drive.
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

    /// command-line's "flume host's git": a core built as flume host builds
    /// it, over flume host's children owned in weir-resident's kit, runs the
    /// git fetcher's head for a launch through `resident::core` and its git
    /// through those children: one child, recorded under the test's
    /// process, while the remote's `upload-pack` waits on the test, and
    /// none once it is let go.
    #[test]
    fn flume_hosts_cores_run_git_through_its_children() {
        use crate::git::tests::{cloned, records, waits_on, Release, Scratch};
        use flume_seams::{Fetcher as _, HeadFor};
        use weir_resident::kit::{self, Setup};
        let scratch = Scratch::new("host-children");
        let release = Release(scratch.path("go"));
        let (clone, head) = cloned(&scratch, &waits_on(&release));
        kit::run(Setup::default(), |kit| async move {
            let given = Arc::new(std::sync::Mutex::new(None::<crate::git::ChildCall>));
            let state = kit.state().to_path_buf();
            let over: BuildOver = {
                let (given, state) = (given.clone(), state.clone());
                Arc::new(move |calls: crate::git::ChildCall, _: Halt, _| {
                    *given.lock().expect("the child call given") = Some(calls.clone());
                    crate::profiles::core_over(
                        &state,
                        crate::host::config::HostConfig::default(),
                        None,
                        crate::profiles::BuiltIn::new(calls),
                    )
                })
            };
            let (owned, _, build) = children(
                over,
                flume_fakes::FakeTerminalRecords::of_each(),
                &state,
                kit.tasks(),
            )
            .await
            .expect("flume host's children");
            let mut count = owned.count();
            let fetches = state.join("fetcher");
            let read = {
                let tasks = kit.tasks().clone();
                tokio::spawn(async move {
                    core(&tasks, move || {
                        build().map(|_| ())?;
                        let calls = given
                            .lock()
                            .expect("the child call given")
                            .clone()
                            .ok_or("the core was given no child call")?;
                        Ok::<_, String>(
                            crate::profiles::fetcher::git::GitFetcher::new(
                                &fetches,
                                calls,
                                std::sync::Arc::new(|| 1_000),
                            )
                            .head(
                                &clone,
                                "origin",
                                "main",
                                HeadFor::Launch,
                            ),
                        )
                    })
                    .await
                })
            };
            count
                .wait_for(|count| *count == 1)
                .await
                .expect("the children's count");
            let folder = state.join("children");
            let waiting = records(&folder);
            assert_eq!(waiting.len(), 1, "the records while it waits: {waiting:?}");
            assert!(
                waiting[0]
                    .1
                    .contains(&format!("owner: {}\n", std::process::id())),
                "the record names the test's process: {waiting:?}"
            );
            release.go();
            let read = read
                .await
                .expect("the read's task")
                .expect("the core call")
                .expect("the core's read");
            assert_eq!(
                read,
                flume_seams::RemoteHead::At {
                    revision: flume_seams::Revision::new(head),
                }
            );
            count
                .wait_for(|count| *count == 0)
                .await
                .expect("the children's count");
            assert_eq!(records(&folder), vec![], "the records once it is let go");
        });
    }

    /// A process of the test's own that leads its own group, killed with
    /// its group where it still runs when dropped.
    struct Leftover(std::process::Child);

    impl Drop for Leftover {
        fn drop(&mut self) {
            // SAFETY: killpg reads its two integer arguments.
            unsafe {
                libc::killpg(self.0.id() as libc::pid_t, libc::SIGKILL);
            }
            let _ = self.0.wait();
        }
    }

    /// command-line's "A leftover group": a `sleep 600` that leads its own
    /// group, recorded in the kit's `children/` under an owner that ended,
    /// is ended and its record removed once flume host owns its children.
    #[test]
    fn flume_host_ends_a_leftover_group_when_it_starts() {
        use std::os::unix::process::CommandExt as _;
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let mut ended = std::process::Command::new("true")
                .spawn()
                .expect("an owner that ends");
            let owner = ended.id();
            ended.wait().expect("the owner ended");
            let leftover = Leftover(
                std::process::Command::new("sleep")
                    .arg("600")
                    .process_group(0)
                    .spawn()
                    .expect("the leftover sleep"),
            );
            let pid = leftover.0.id();
            let folder = kit.state().join("children");
            std::fs::create_dir_all(&folder).expect("the kit's children folder");
            let record = folder.join(pid.to_string());
            std::fs::write(
                &record,
                weir_resident::children::record::bytes(
                    weir_resident::children::Owner {
                        pid: owner,
                        start: 1,
                    },
                    "sleep",
                ),
            )
            .expect("the leftover's record");
            let over: BuildOver = Arc::new(|_, _, _| Err("this test builds no core".into()));
            children(
                over,
                flume_fakes::FakeTerminalRecords::of_each(),
                kit.state(),
                kit.tasks(),
            )
            .await
            .expect("flume host's children");
            // SAFETY: kill reads its two integer arguments; signal 0 sends
            // nothing and only asks.
            let asked = unsafe { libc::kill(pid as libc::pid_t, 0) };
            assert!(
                asked == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH),
                "the leftover sleep {pid} still runs"
            );
            assert!(!record.exists(), "the leftover's record");
        });
    }

    #[test]
    fn flume_hosts_cores_take_its_open_store() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            // A place that the open stores hold. The drive store that a
            // command's core is built with holds nothing.
            let (kept, drives, id) = a_kept_place();
            let place = kept.held(&id).and_then(|held| held.trace);
            let place = place.expect("its trace").trace;
            let open = drives.local();
            let socket = Arc::new(flume_fakes::FakeDriveStore::default());
            let build = fake_core(kept.files.clone(), socket.clone());
            let opened = Arc::new(Opened::default());
            let cores = opened.cores(build.clone());
            let reads = |cores: Build, id: flume_seams::PlaceId| {
                kit.tasks()
                    .core(move |_| cores().expect("a core").held(&id).is_some())
            };
            assert!(!reads(cores.clone(), id.clone()).await, "read while shut");
            opened.fill_host(drives.host());
            opened.fill(flume_core::drive::LOCAL_DRIVE, Ok(open.clone()));
            assert!(reads(cores.clone(), id.clone()).await, "read once open");
            // The core of the lead does a live control that the store in the
            // slot holds, and answers it there. It commits nothing to the
            // core's own drive store.
            open.commit(&[a_reprioritise("ctl-priority", &place, 5).asked_event()])
                .expect("the store takes the control");
            let lead = DriveLead::new(build, no_folders(), kit.tasks().clone(), opened);
            run_once(&lead, &mut BTreeSet::new(), &quiet()).await;
            let controls = open.controls().expect("the store's controls");
            let answer = controls[0].answer_of(None).expect("its answer");
            assert!(answer.done, "{answer:?}");
            assert_eq!(kept.held(&id).map(|held| held.priority), Some(5));
            assert_eq!(socket.log.calls(), Vec::<String>::new());
        });
    }

    #[test]
    fn a_status_after_a_commit_shows_it() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            // A place that the store of the host registers, and whose launch
            // flume host's open store of its drive does not hold yet.
            let (kept, drives, _) = a_kept_place();
            let launch = drives.local().events();
            let launched = launch.len() as u64;
            // Each status ask builds a core to take in the messages that
            // stand, since these reads are given no state folder. Each read
            // of the status builds one more, and each answer put together.
            let reads = Arc::new(AtomicUsize::new(0));
            let build: Build = {
                let (core, reads) = (fake_core(kept.files.clone(), Arc::default()), reads.clone());
                Arc::new(move || {
                    reads.fetch_add(1, Ordering::SeqCst);
                    core()
                })
            };
            let changes = Changes::default();
            let opened = Arc::new(Opened::telling(changes.clone()));
            opened.fill_host(drives.host());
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
            let (holder, _) = crate::host::repositories::Repositories::over(drives.host());
            let given = Arc::new(holder);
            tasks.spawn(move |_| async move {
                crate::served::serve(listener, served, given, changes, &serving, Arc::new(|_| {}))
                    .await;
            });
            let status = |socket: std::path::PathBuf| {
                kit.tasks().core(move |_| {
                    crate::served::status_at(&socket, &crate::served::Asked::default())
                        .expect("flume host answers")
                })
            };
            let before = status(socket.clone()).await;
            assert!(!before.contains("fix--one"), "{before}");
            assert_eq!(status(socket.clone()).await, before, "the kept status");
            assert_eq!(
                reads.load(Ordering::SeqCst),
                4,
                "one read at the start for two asks, and one answer put together"
            );
            // A commit in flume host's open store, then a status that shows it.
            let drive = opened.store(flume_core::drive::LOCAL_DRIVE);
            let committed = kit.tasks().core(move |_| drive.commit(&launch)).await;
            assert_eq!(committed, Ok(launched));
            let after = status(socket.clone()).await;
            assert!(after.contains("fix--one"), "{after}");
            assert_eq!(
                reads.load(Ordering::SeqCst),
                7,
                "a third ask, read again after the commit and put together"
            );
            end(&tasks).await;
        });
    }

    /// Opens the store of the host and then the drives' stores, in the order
    /// in which flume host opens them, and gives the drives whose store did
    /// not open.
    async fn opens(keeps: &DriveLead) -> Vec<String> {
        keeps
            .open_host()
            .await
            .expect("the store of the host opens");
        keeps.open().await
    }

    /// [`opens`], the store of the host holding the records that the store of
    /// the host of `world` holds before a drive's store opens.
    async fn opens_with(
        keeps: &DriveLead,
        opened: &Arc<Opened>,
        world: &flume_conformance::engine::world::World,
    ) -> Vec<String> {
        keeps
            .open_host()
            .await
            .expect("the store of the host opens");
        let (records, held) = (opened.host_records(), world.drives.host().records());
        keeps
            .tasks
            .core(move |_| records.record(&held))
            .await
            .expect("the store of the host takes the world's records");
        keeps.open().await
    }

    /// A launched place, as the store gives it.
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
                stream: Some(flume_seams::DEFAULT_STREAM.into()),
                priority: Some(0),
                launch_id: None,
                elaboration: None,
            },
        )
    }

    /// What a test's flume host keeps its main checkouts by: no root, so
    /// it keeps none and reads no file of the host's.
    fn no_checkouts(state: &std::path::Path) -> crate::host::checkouts::ReadKeeping {
        let calls = crate::git::direct(&state.join("checkouts"));
        let accounts = state.join("accounts");
        Arc::new(move || {
            Ok(crate::host::checkouts::Keeping {
                calls: calls.clone(),
                clones: None,
                main_checkouts: None,
                accounts: accounts.clone(),
            })
        })
    }

    #[test]
    fn a_commit_asked_at_once_after_flume_host_serves() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            // Start flume host as `host` does, in the kit's state folder.
            // Once it serves, its store is open. So the store takes a commit
            // asked at once on its socket, with no wait and no retry.
            let socket = kit.state().join("host.sock");
            let tasks = kit.tasks().scope();
            serves(
                fake_core(Arc::default(), Arc::default()),
                Arc::new(Opened::default()),
                Driven::default(),
                3600,
                &folders_of(&kit),
                &socket,
                no_accounts(kit.state()),
                no_checkouts(kit.state()),
                crate::git::ChildCall::of(Arc::new(kit::Scripted::default())),
                &tasks,
                quiet(),
            )
            .await
            .expect("flume host serves");
            let drive = crate::served::SocketDrive::new(Ok(socket), "local");
            let (committed, given) = kit
                .tasks()
                .core(move |_| {
                    let committed = drive.commit(&[a_message()]);
                    (
                        committed,
                        drive.deliveries(0).map(|given| given.events.len()),
                    )
                })
                .await;
            assert_eq!(committed, Ok(1));
            assert_eq!(given, Ok(1), "the store gives the delivery");
            end(&tasks).await;
        });
    }

    /// drive-stores' "A store held by another opening": the test holds the
    /// folder of flume's store of the host, opened through weir-resident as
    /// flume host opens it. flume host does not start, its words name the
    /// folder, and it binds no socket
    /// (flume-host-opens-its-store-before-it-binds-its-socket).
    #[test]
    fn a_store_of_the_host_that_does_not_open_refuses_flume_hosts_start() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let _held = crate::profiles::host_store(&folders_of(&kit), kit.tasks(), Arc::default())
                .await
                .expect("the test holds the store");
            let socket = kit.state().join("host.sock");
            let tasks = kit.tasks().scope();
            let refused = serves(
                fake_core(Arc::default(), Arc::default()),
                Arc::new(Opened::default()),
                Driven::default(),
                3600,
                &folders_of(&kit),
                &socket,
                no_accounts(kit.state()),
                no_checkouts(kit.state()),
                crate::git::ChildCall::of(Arc::new(kit::Scripted::default())),
                &tasks,
                quiet(),
            )
            .await
            .expect_err("flume host's start is refused");
            let folder = kit.data().join("stores/flume_host");
            assert!(
                refused.contains("flume's store of the host, flume_host, did not open")
                    && refused.contains(&folder.display().to_string()),
                "{refused}"
            );
            assert!(!socket.exists(), "flume host bound its socket");
            end(&tasks).await;
        });
    }

    /// drive-stores' "The store of local held by another opening": the
    /// test holds the folder of `flume_local`. flume host binds its socket,
    /// its `read` document names `flume_local` closed with words naming the
    /// folder, and the store of the host takes a message's delivery
    /// committed by an ask naming `host`
    /// (places-are-independent,
    /// flume-host-opens-its-store-before-it-binds-its-socket).
    #[test]
    fn the_store_of_local_that_does_not_open_holds_back_no_other() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let _held = crate::profiles::drive_store(
                &folders_of(&kit),
                flume_core::drive::LOCAL_DRIVE,
                None,
                kit.tasks(),
                Arc::default(),
            )
            .await
            .expect("the test holds the store");
            let socket = kit.state().join("host.sock");
            let tasks = kit.tasks().scope();
            serves(
                fake_core(Arc::default(), Arc::default()),
                Arc::new(Opened::default()),
                Driven::default(),
                3600,
                &folders_of(&kit),
                &socket,
                no_accounts(kit.state()),
                no_checkouts(kit.state()),
                crate::git::ChildCall::of(Arc::new(kit::Scripted::default())),
                &tasks,
                quiet(),
            )
            .await
            .expect("flume host serves with local's store closed");
            assert!(socket.exists(), "flume host bound no socket");
            let (asking, message) = (socket.clone(), a_message());
            let (committed, given, document) = kit
                .tasks()
                .core(move |_| {
                    let host = crate::served::SocketDrive::new(Ok(asking.clone()), HOST_STORE);
                    (
                        host.commit(&[message]),
                        host.deliveries(0).map(|given| given.events.len()),
                        crate::served::store_at(&asking),
                    )
                })
                .await;
            assert_eq!(committed, Ok(1));
            assert_eq!(given, Ok(1), "the store of the host gives the delivery");
            let document: serde_json::Value =
                serde_json::from_str(&document.expect("the stores' document"))
                    .expect("the document's JSON");
            assert_eq!(document["stores"], serde_json::json!([]), "{document}");
            assert_eq!(document["closed"][0]["store"], "flume_local", "{document}");
            let folder = kit.data().join("stores/flume_local");
            let why = document["closed"][0]["why"].as_str().unwrap_or_default();
            assert!(why.contains(&folder.display().to_string()), "{document}");
            end(&tasks).await;
        });
    }

    /// Each store that is not open refuses each read and each commit. Its
    /// words name its drive and why. An open store of one drive opens no
    /// store of another drive.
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
                store.controls().map(drop),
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

    /// A fix in the world of the conformance suite, settled after its code
    /// stage began and its agent was lost. It answers the world, the place
    /// and the place's id in the store.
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
            answers: None,
            picked: None,
            said: vec![],
        }
    }

    /// The id of the question that the lost wait asks, on the store's place.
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
                folders_of(&kit),
                kit.tasks().clone(),
                opened.clone(),
            );
            assert_eq!(
                opens_with(&keeps, &opened, &world).await,
                Vec::<String>::new(),
                "the store opens"
            );
            // The open store holds the place's launch, its run and the
            // delivery of each of its ends, as the acts of the place
            // committed them.
            let drive = opened.store(flume_core::drive::LOCAL_DRIVE);
            let events = world.drive.events();
            assert!(
                events
                    .iter()
                    .any(|event| event.version() == flume_events::DELIVERIES),
                "the world's store holds no delivery: {events:?}"
            );
            let seeding = drive.clone();
            kit.tasks()
                .core(move |_| seeding.commit(&events))
                .await
                .expect("the store takes them");
            let read = |drive: Arc<dyn DriveStore>, place: String| {
                kit.tasks()
                    .core(move |_| drive.place(&place).expect("the store").expect("the place"))
            };
            let question = lost_question(&read(drive.clone(), place.clone()).await)
                .expect("the store holds the lost wait's question");
            // The lead waits. No change moves, and no read is asked.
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
                tokio::spawn(async move { lead(&*keeps, changes, asked, stop, quiet()).await })
            };
            // The first run of the lead ends before the member makes the
            // move. A read gets its answer only after that run, and a read
            // does no move. So only the wait on the moves can answer the
            // move.
            let (reply, read_back) = oneshot::channel();
            asks.send(LeadAsk::Read(reply))
                .expect("the lead takes a read");
            read_back
                .await
                .expect("the lead answers the read")
                .expect("the store's document");
            // Commit a member's drop to the open store, as the sync of the
            // store would bring it, with no settle asked.
            let held = read(drive.clone(), place.clone()).await;
            let made = a_move(&place, &question, "drop");
            let event = held.made_event(&made);
            let committing = drive.clone();
            let before = tokio::time::Instant::now();
            kit.tasks()
                .core(move |_| committing.commit(&[event]))
                .await
                .expect("the store takes the move");
            // The answer to the move wakes the wait once the lead commits
            // it, before the minute of the wait passes.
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

    /// Attaches the host's accounts in `accounts` to `drives`, through the
    /// `host.toml` of one account. Nothing answers at its origin, so no
    /// sync of a store leaves the host.
    fn attach_drives(accounts: &crate::host::attach::Accounts, drives: &[&str]) {
        crate::host::attach::tests::write_account_at(
            &accounts.folder,
            "acct-1",
            "http://127.0.0.1:9",
            drives,
        );
    }

    /// At its start, the lead opens the store of each drive that flume host
    /// serves. An attachment names `drv-a`, and a held place names `drv-b`,
    /// which no attachment names. flume host's lead opens the store of each,
    /// and the store of `local`.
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
                folders_of(&kit),
                kit.tasks().clone(),
                opened.clone(),
            )
            .with_accounts(accounts);
            assert_eq!(
                opens_with(&keeps, &opened, &world).await,
                Vec::<String>::new(),
                "the stores open"
            );
            assert_eq!(
                keeps.served().await,
                vec![
                    "drv-a".to_string(),
                    "drv-b".to_string(),
                    "local".to_string()
                ]
            );
            assert_eq!(
                opened.drives(),
                Ok(vec![
                    "drv-a".to_string(),
                    "drv-b".to_string(),
                    "local".to_string()
                ])
            );
            // drv-a's store, which syncs, lies in the state folder, and
            // drv-b's and `local`'s, which only the host holds, in the data
            // folder (a-history-that-only-its-host-holds-lives-in-the-data-folder).
            for (drive, root) in [
                ("drv-a", kit.state()),
                ("drv-b", kit.data()),
                ("local", kit.data()),
            ] {
                let folder = root.join(format!("stores/flume_{drive}"));
                assert!(
                    folder.join(weir_resident::store::LEADER_LOCK).exists(),
                    "{} holds no leader's lock",
                    folder.display()
                );
            }
            keeps.close().await;
        });
    }

    /// A message's `v4.Delivery` to `east/planner`, as a message's act
    /// records it.
    fn a_message() -> flume_seams::Event {
        let Ok(weir_delivery::Recorded::Add(delivery)) = weir_delivery::record(
            &[],
            "message/east/planner/0a1b2c3d",
            "ops messages:\nthe nightly job failed",
            &["east/planner"],
            "2026-12-13T09:20:00Z",
            604_800,
        ) else {
            panic!("the message was not recorded")
        };
        flume_seams::event_of_delivery(&delivery.into()).expect("a delivery's event")
    }

    /// drive-stores' "The store of the host on an attached host": the lead
    /// opens flume's store of the host with no attachment while an
    /// account's `host.toml` names `d1` beside one that does not read. The
    /// store of the host has no backend and its folder is
    /// `stores/flume_host/`, and it takes a message's delivery that `d1`'s
    /// store, which syncs at the first file's origin, never holds
    /// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
    #[test]
    fn the_store_of_the_host_reads_no_host_toml() {
        use weir_resident::kit::{self, Setup};
        use weir_resident::sync::Backend;
        kit::run(Setup::default(), |kit| async move {
            let accounts = accounts_in(kit.state());
            let unread = accounts.folder.join("acct-0/host.toml");
            std::fs::create_dir_all(unread.parent().expect("the account's folder"))
                .expect("the account's folder");
            std::fs::write(&unread, "not toml [").expect("a host.toml that does not read");
            attach_drives(&accounts, &["d1"]);
            let opened = Arc::new(Opened::default());
            let keeps = DriveLead::new(
                fake_core(Arc::default(), Arc::default()),
                folders_of(&kit),
                kit.tasks().clone(),
                opened.clone(),
            )
            .with_accounts(accounts);
            keeps
                .open_host()
                .await
                .expect("the store of the host opens");
            assert_eq!(opens(&keeps).await, Vec::<String>::new(), "the stores open");
            assert_eq!(keeps.backend(HOST_STORE).await, Some(Backend::None));
            assert_eq!(
                keeps.backend("d1").await,
                Some(Backend::Cloud {
                    origin: weir_attach::Origin::of_address("http://127.0.0.1:9")
                        .expect("the cloud's origin"),
                    host: crate::host::attach::tests::HOST_ID.into(),
                })
            );
            let folder = kit.data().join("stores/flume_host");
            assert!(
                folder.join(weir_resident::store::LEADER_LOCK).exists(),
                "{} holds no leader's lock",
                folder.display()
            );
            let host = opened.store(HOST_STORE);
            assert_eq!(host.id(), "flume_host");
            assert!(Arc::ptr_eq(
                &host,
                &opened.open_store(HOST_STORE).expect("open")
            ));
            assert!(Arc::ptr_eq(&host, &opened.host_store().expect("open")));
            assert_eq!(
                opened.drives(),
                Ok(vec!["d1".to_string(), "local".to_string()])
            );
            let (d1, message) = (opened.store("d1"), a_message());
            let (committed, held, theirs) = kit
                .tasks()
                .core(move |_| {
                    (
                        host.commit(&[message]),
                        host.deliveries(0).map(|given| given.events.len()),
                        d1.deliveries(0).map(|given| given.events.len()),
                    )
                })
                .await;
            assert_eq!(committed, Ok(1));
            assert_eq!(held, Ok(1), "the store of the host holds the delivery");
            assert_eq!(theirs, Ok(0), "d1's store holds the message");
            keeps
                .open_drive(HOST_STORE)
                .await
                .expect("the store of the host answers from its slot");
            assert_eq!(opens(&keeps).await, Vec::<String>::new(), "the stores open");
            assert_eq!(keeps.backend(HOST_STORE).await, Some(Backend::None));
            keeps.close().await;
            assert!(opened.host_store().is_none(), "the store of the host kept");
        });
    }

    /// Has the tables of the shut store in `folder` refuse each place's event
    /// once it opens, or take them again, as a materializer that fails.
    fn breaks_tables(folder: &std::path::Path, breaks: bool) {
        let change = match breaks {
            true => {
                r#"create trigger "breaks" before insert on "place_events"
                   begin select raise(abort, 'the tables break'); end"#
            }
            false => r#"drop trigger "breaks""#,
        };
        let mut changed = 0;
        for file in std::fs::read_dir(folder).expect("the store's folder") {
            let path = file.expect("a file").path();
            let name = path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            if name.starts_with("state") && name.ends_with(".db") {
                let tables = rusqlite::Connection::open(&path).expect("the store's tables");
                tables.execute(change, []).expect("the tables changed");
                changed += 1;
            }
        }
        assert!(changed > 0, "no tables in {}", folder.display());
    }

    /// drive-stores' "A store that closes by itself".
    #[test]
    fn a_store_that_closes_by_itself_opens_again() {
        use flume_core::drive::LOCAL_DRIVE;
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let opened = Arc::new(Opened::default());
            let keeps = DriveLead::new(
                fake_core(Arc::default(), Arc::default()),
                folders_of(&kit),
                kit.tasks().clone(),
                opened.clone(),
            );
            assert_eq!(opens(&keeps).await, Vec::<String>::new(), "the stores open");
            let folder = kit.data().join("stores/flume_local");
            let led = keeps.drives.lock().await[LOCAL_DRIVE].clone();
            keeps
                .shut_one(LOCAL_DRIVE, &led)
                .await
                .expect("the store shuts");
            breaks_tables(&folder, true);
            assert_eq!(keeps.open().await, Vec::<String>::new(), "it opens");
            let _ = keeps.moves(None).await;
            let _ = keeps.controls(None).await;
            let commits = |id: &str| {
                let store = opened.store(LOCAL_DRIVE);
                let event = launch_of(&launched(id));
                kit.tasks().core(move |_| store.commit(&[event]))
            };
            let stop = kit.tasks().token().child_token();
            let once = async |keeps: &DriveLead| {
                tokio::time::timeout(Duration::from_secs(20), keeps.moved(&stop)).await
            };

            let _ = commits("00000000000000000000000000000001").await;
            let closed = keeps.drives.lock().await[LOCAL_DRIVE].store.clone();
            let mut wakes = 0;
            while closed.closed().is_none() {
                once(&keeps).await.expect("the close wakes the lead");
                wakes += 1;
                assert!(wakes < 10, "the store did not close");
            }
            let said = keeps.open().await;
            assert_eq!(said.len(), 1, "{said:?}");
            assert!(said[0].contains("closed by itself"), "{said:?}");
            assert_eq!(keeps.open().await, said, "the same words while it waits");
            assert!(opened.open_store(LOCAL_DRIVE).is_none(), "a closed store");

            // It opens again after its wait, with no other wake.
            breaks_tables(&folder, false);
            once(&keeps)
                .await
                .expect("the wait to open it wakes the lead");
            assert_eq!(keeps.open().await, Vec::<String>::new(), "it opens again");
            commits("00000000000000000000000000000002")
                .await
                .expect("the store takes events again");

            // Each wait on it is one on the store that is open now.
            let _ = keeps.moves(None).await;
            let _ = keeps.controls(None).await;
            assert!(keeps.moves.lock().await.contains_key(LOCAL_DRIVE));
            assert!(keeps.controls.lock().await.contains_key(LOCAL_DRIVE));
            let woke = tokio::time::timeout(Duration::from_secs(2), keeps.moved(&stop)).await;
            assert!(woke.is_err(), "a wait on the closed store woke the lead");
            assert_eq!(keeps.reopening()[LOCAL_DRIVE].wait, REOPENS_AFTER);

            // A drive served no more is due no opening, which would wake the
            // lead without end.
            keeps.opens_later("d1", "it closed");
            assert_eq!(keeps.open().await, Vec::<String>::new());
            assert!(!keeps.reopening().contains_key("d1"));
            keeps.close().await;
        });
    }

    /// drive-stores' "The store of the host closes by itself".
    #[test]
    fn the_store_of_the_host_that_closes_by_itself_ends_flume_host() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let lead = |opened: &Arc<Opened>| {
                DriveLead::new(
                    fake_core(Arc::default(), Arc::default()),
                    folders_of(&kit),
                    kit.tasks().clone(),
                    opened.clone(),
                )
            };
            let first = lead(&Arc::default());
            first.open_host().await.expect("the store of the host");
            let host = first.host.lock().await.clone().expect("the store");
            host.shut().await.expect("the store shuts");
            drop(host);
            first.close().await;
            breaks_tables(&kit.data().join("stores/flume_host"), true);
            let opened = Arc::new(Opened::default());
            let keeps = lead(&opened);
            keeps.open_host().await.expect("the store opens again");
            let records = opened.host_records();
            let gone = flume_events::host::Event::from(flume_events::host::v1::PlaceUnregistered {
                at: "2026-12-03T09:15:00Z".to_string().into(),
                cause: "test".to_string().into(),
                place: "0".repeat(32).into(),
            });
            let _ = kit.tasks().core(move |_| records.record(&[gone])).await;
            let stop = kit.tasks().token().child_token();
            let why = tokio::select! {
                why = opened.host_closed() => why,
                () = async { loop { keeps.moved(&stop).await; } } => unreachable!(),
                () = sleep(Duration::from_secs(20)) => panic!("flume host goes on"),
            };
            assert!(why.contains("flume_host closed by itself"), "{why}");
            keeps.close().await;
        });
    }

    /// The wait of a store that closes again and again doubles up to its
    /// bound, and one that stayed open for long begins at the first again.
    #[tokio::test]
    async fn the_wait_to_open_a_store_again_grows() {
        let now = Instant::now();
        let mut held = None;
        let mut waits = vec![];
        for _ in 0..11 {
            let next = Reopens::after(held.take(), "why".into(), now);
            waits.push(next.wait.as_secs());
            held = Some(next);
        }
        assert_eq!(waits, [1, 2, 4, 8, 16, 32, 64, 128, 256, 300, 300]);
        let mut open = held.expect("the last");
        open.at = None;
        open.opened = Some(now);
        let soon = Reopens::after(Some(open), "why".into(), now + REOPENS_AFTER);
        assert_eq!(soon.wait, REOPENS_AT_MOST, "it closed again soon after");
        let open = Reopens {
            at: None,
            opened: Some(now),
            ..soon
        };
        let later = now + REOPENS_AT_MOST + REOPENS_AFTER;
        assert_eq!(
            Reopens::after(Some(open), "why".into(), later).wait,
            REOPENS_AFTER
        );
    }

    /// drive-stores' "A drive named host": an account's `host.toml` names
    /// the drives `d1` and `host`, and the store of the host names the drive
    /// `host` for a held place. The lead serves `local` and `d1` alone, the
    /// one store `flume_host` open is the store of the host with no backend, and an
    /// ask that names `host` reaches it and opens no other store
    /// (a-store-of-a-drive-is-named-by-its-store-and-its-drive,
    /// no-drives-id-is-host).
    #[test]
    fn flume_host_serves_no_drive_named_host() {
        use flume_conformance::engine::world::{launch, World};
        use weir_resident::kit::{self, Setup};
        use weir_resident::sync::Backend;
        kit::run(Setup::default(), |kit| async move {
            let world = Arc::new(World::new());
            world.host.set_attached_drives(&[HOST_STORE]);
            let named = flume_seams::Launch {
                drive: Some(HOST_STORE.into()),
                ..launch("fix", "one", Some("x"))
            };
            let answer = world.engine.launch(&named);
            assert!(answer.refusal().is_none(), "{answer:?}");
            assert!(
                world.engine.held_drives().contains(HOST_STORE),
                "no held place names the drive host"
            );
            let accounts = accounts_in(kit.state());
            attach_drives(&accounts, &["d1", HOST_STORE]);
            assert_eq!(accounts.drives(), vec!["d1".to_string()]);
            let opened = Arc::new(Opened::default());
            let keeps = DriveLead::new(
                world_cores(&world),
                folders_of(&kit),
                kit.tasks().clone(),
                opened.clone(),
            )
            .with_accounts(accounts);
            keeps
                .open_host()
                .await
                .expect("the store of the host opens");
            let (records, registered) = (opened.host_records(), world.drives.host().records());
            kit.tasks()
                .core(move |_| records.record(&registered))
                .await
                .expect("the store of the host takes the place's records");
            assert_eq!(
                keeps.served().await,
                vec!["d1".to_string(), "local".to_string()]
            );
            assert_eq!(opens(&keeps).await, Vec::<String>::new(), "the stores open");
            assert_eq!(
                opened.drives(),
                Ok(vec!["d1".to_string(), "local".to_string()])
            );
            assert_eq!(keeps.backend(HOST_STORE).await, Some(Backend::None));
            keeps
                .open_drive(HOST_STORE)
                .await
                .expect("an ask that names host reaches the store of the host");
            assert!(Arc::ptr_eq(
                &opened.store(HOST_STORE),
                &opened.host_store().expect("the store of the host")
            ));
            assert_eq!(
                opened.drives(),
                Ok(vec!["d1".to_string(), "local".to_string()])
            );
            let folders = |root: &std::path::Path| {
                let mut folders: Vec<String> = std::fs::read_dir(root.join("stores"))
                    .expect("the stores' folder")
                    .flatten()
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    .collect();
                folders.sort();
                folders
            };
            assert_eq!(folders(kit.state()), ["flume_d1"]);
            assert_eq!(folders(kit.data()), ["flume_host", "flume_local"]);
            keeps.close().await;
        });
    }

    /// A store that does not open holds back no other store. The lead runs
    /// over a held place of `drv-a` while the one `host.toml` does not read.
    /// It opens the store of `local`, and holds the store of `drv-a` closed
    /// with its words. Its
    /// document gives both. At the run after the file goes, it opens the
    /// store of `drv-a`.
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
                folders_of(&kit),
                kit.tasks().clone(),
                opened.clone(),
            )
            .with_accounts(accounts);
            let refused = opens_with(&keeps, &opened, &world).await;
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
                .core(move |_| shut.places())
                .await
                .expect_err("drv-a's store is not open");
            assert!(words.contains("drv-a"), "{words}");
            // The file goes, and the next run opens drv-a's store.
            std::fs::remove_file(&file).expect("the file goes");
            assert_eq!(opens(&keeps).await, Vec::<String>::new(), "the stores open");
            assert_eq!(
                opened.drives(),
                Ok(vec!["drv-a".to_string(), "local".to_string()])
            );
            assert_eq!(opened.closed(), vec![]);
            keeps.close().await;
        });
    }

    /// An attach while flume host runs opens the new drive's store, and a
    /// drive that nothing names gets no store. The lead starts with no
    /// attachment. Once a `host.toml` names `drv-a`, an ask that names the
    /// drive asks the lead to open its store, and the lead opens it. The
    /// store takes a place's launch and gives it back. The lead refuses a
    /// drive that no attachment and no held place names, and makes no
    /// store for it.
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
                    folders_of(&kit),
                    kit.tasks().clone(),
                    opened.clone(),
                )
                .with_accounts(accounts),
            );
            assert_eq!(
                opens(&keeps).await,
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
                .core(move |_| {
                    (
                        store.commit(&[launch_of(&asked_place)]),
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

    /// A `host.toml` moved aside, then written again, turns the store's sync
    /// off and on. The lead syncs the store of `drv-a` with the cloud while
    /// the one `host.toml` names the drive. Once the file is
    /// moved aside, the next run opens the store again with no backend,
    /// and the store keeps its events. Once the file is back, the next run
    /// syncs the store again. An ask that names the drive follows the file
    /// as a run does. One lead runs throughout, with no restart.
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
                host: crate::host::attach::tests::HOST_ID.into(),
            };
            let opened = Arc::new(Opened::default());
            let keeps = DriveLead::new(
                fake_core(Arc::default(), Arc::default()),
                folders_of(&kit),
                kit.tasks().clone(),
                opened.clone(),
            )
            .with_accounts(accounts);
            assert_eq!(opens(&keeps).await, Vec::<String>::new(), "the stores open");
            assert_eq!(keeps.backend("drv-a").await, Some(cloud.clone()));
            let place = launched("0af7651916cd43dd8448eb211c80319c");
            let (launching, store) = (place.clone(), opened.store("drv-a"));
            let committed = kit
                .tasks()
                .core(move |_| store.commit(&[launch_of(&launching)]))
                .await;
            assert_eq!(committed, Ok(1));

            // Move the file aside. The next run stops the sync of the drive.
            std::fs::rename(&file, &aside).expect("the file moves aside");
            assert_eq!(opens(&keeps).await, Vec::<String>::new(), "the stores open");
            assert_eq!(keeps.backend("drv-a").await, Some(Backend::None));
            assert_eq!(
                opened.drives(),
                Ok(vec!["drv-a".to_string(), "local".to_string()])
            );
            let (reading, store) = (place.id.clone(), opened.store("drv-a"));
            let read = kit.tasks().core(move |_| store.place(&reading)).await;
            assert_eq!(read, Ok(Some(place.clone())), "the store keeps its events");

            // Put the file back. The next run syncs the drive again.
            std::fs::rename(&aside, &file).expect("the file comes back");
            assert_eq!(opens(&keeps).await, Vec::<String>::new(), "the stores open");
            assert_eq!(keeps.backend("drv-a").await, Some(cloud.clone()));
            let (reading, store) = (place.id.clone(), opened.store("drv-a"));
            let read = kit.tasks().core(move |_| store.place(&reading)).await;
            assert_eq!(read, Ok(Some(place)), "the store keeps its events");

            // A run with nothing changed opens nothing again.
            let before = opened.store("drv-a");
            assert_eq!(opens(&keeps).await, Vec::<String>::new(), "the stores open");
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

    /// A member's move that another drive's store brings wakes the lead,
    /// which answers it in that store. The lead runs over the stores of
    /// `local` and of one attached drive. The second store holds a place
    /// whose code stage was read lost. A member's drop, committed to that store with no settle
    /// asked, wakes the lead. The lead answers the drop in that store, and
    /// names the host's id for that drive.
    #[test]
    fn a_move_in_an_attached_drives_store_wakes_the_lead() {
        use flume_conformance::engine::world::{launch, World};
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            // A fix in the world, on the attached drive, whose agent is lost.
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
            // flume host's lead over the stores of local and of drv-a. The
            // host's attachment names drv-a.
            let accounts = accounts_in(kit.state());
            attach_drives(&accounts, &["drv-a"]);
            let opened = Arc::new(Opened::default());
            let keeps = DriveLead::new(
                world_cores(&world),
                folders_of(&kit),
                kit.tasks().clone(),
                opened.clone(),
            )
            .with_accounts(accounts);
            assert_eq!(
                opens_with(&keeps, &opened, &world).await,
                Vec::<String>::new(),
                "the stores open"
            );
            assert_eq!(
                opened.drives(),
                Ok(vec!["drv-a".to_string(), "local".to_string()])
            );
            let drive = opened.store("drv-a");
            let events = fakes.events();
            assert!(
                events
                    .iter()
                    .any(|event| event.version() == flume_events::DELIVERIES),
                "drv-a's store in the world holds no delivery: {events:?}"
            );
            let seeding = drive.clone();
            kit.tasks()
                .core(move |_| seeding.commit(&events))
                .await
                .expect("drv-a's store takes them");
            let read = |drive: Arc<dyn DriveStore>, place: String| {
                kit.tasks()
                    .core(move |_| drive.place(&place).expect("the store").expect("the place"))
            };
            let question = lost_question(&read(drive.clone(), place.clone()).await)
                .expect("drv-a's store holds the lost wait's question");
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
                tokio::spawn(async move { lead(&*keeps, changes, asked, stop, quiet()).await })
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
            // A member's move is the member's to push: the host's own
            // commit of it is refused, and it reaches drv-a's store as the
            // store's sync brings it from the page
            // (an-event-that-names-its-maker-is-pushed-by-its-maker).
            let committing = drive.clone();
            let pushed = event.clone();
            let refused = kit
                .tasks()
                .core(move |_| committing.commit(&[pushed]))
                .await
                .expect_err("the host's commit of a member's move");
            assert!(refused.contains("principal"), "{refused}");
            let synced = keeps.drives.lock().await["drv-a"].store.clone();
            let before = tokio::time::Instant::now();
            kit.tasks()
                .core(move |_| synced.brought(&[event]))
                .await
                .expect("drv-a's store takes the move its sync brings");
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
                .core(move |_| local.places().expect("local's store"))
                .await;
            assert!(
                held_locally.is_empty(),
                "local's store holds {held_locally:?}"
            );
            stop.cancel();
            leading.await.expect("the lead ends at its stop");
        });
    }

    /// launch-offers' "An offer in an attached drive's store wakes the
    /// lead": the lead runs over the store of a drive that a `host.toml`
    /// names with the host `hst-` and 32 hexadecimal digits; planning's
    /// offer, which the store's sync brings, wakes the lead before the
    /// minute, and the lead takes it as that host
    /// (a-launch-is-offered-only-to-hosts-that-can-take-it).
    #[test]
    fn an_offer_in_an_attached_drives_store_wakes_the_lead() {
        use flume_conformance::engine::world::{Offer, World};
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            // The world keeps the clone of the offer's repository, and its
            // attachments name drv-a.
            let world = Arc::new(World::new());
            world.host.set_attached_drives(&["drv-a"]);
            world.keep_clone();
            let host = crate::host::attach::tests::HOST_ID;
            assert!(
                host.strip_prefix("hst-").is_some_and(
                    |hex| hex.len() == 32 && hex.chars().all(|digit| digit.is_ascii_hexdigit())
                ),
                "{host}"
            );
            // flume host's lead over the stores of local and of drv-a, which
            // the host's attachment names.
            let accounts = accounts_in(kit.state());
            attach_drives(&accounts, &["drv-a"]);
            let opened = Arc::new(Opened::default());
            let keeps = DriveLead::new(
                world_cores(&world),
                folders_of(&kit),
                kit.tasks().clone(),
                opened.clone(),
            )
            .with_accounts(accounts);
            assert_eq!(
                opens_with(&keeps, &opened, &world).await,
                Vec::<String>::new(),
                "the stores open"
            );
            let say: Say = Arc::new(|_| {});
            run_once(&keeps, &mut BTreeSet::new(), &say).await;
            let mut followed = keeps
                .follow_offers("drv-a")
                .await
                .expect("a wait on drv-a's offers");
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
            // Planning's offer, which drv-a's store's sync brings.
            let now = flume_seams::Host::now(&*world.host);
            let offer = Offer::new("launch-a", 1, now + 30 * 60).event();
            let synced = keeps.drives.lock().await["drv-a"].store.clone();
            let before = tokio::time::Instant::now();
            kit.tasks()
                .core(move |_| synced.brought(&[offer]))
                .await
                .expect("drv-a's store takes the offer its sync brings");
            followed
                .until(&stop, |rows| {
                    rows.iter()
                        .any(|row| row.starts_with("launch-a 1 ") && row.ends_with(host))
                        .then_some(())
                })
                .await
                .expect("the lead took the offer as the host");
            assert!(
                tokio::time::Instant::now() - before < Duration::from_secs(60),
                "the lead woke at the wait's minute"
            );
            stop.cancel();
            leading.await.expect("the lead ends at its stop");
        });
    }

    /// Another host's landing, which an attached drive's store's sync brings,
    /// wakes the wait that the lead follows the drive's offers by, before the
    /// minute, since the landing closes its launch
    /// (one-host-at-a-time-holds-a-launchs-numbered-lease).
    #[test]
    fn a_landing_in_an_attached_drives_store_wakes_the_lead() {
        use flume_conformance::engine::world::World;
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let world = Arc::new(World::new());
            world.host.set_attached_drives(&["drv-a"]);
            let accounts = accounts_in(kit.state());
            attach_drives(&accounts, &["drv-a"]);
            let opened = Arc::new(Opened::default());
            let keeps = DriveLead::new(
                world_cores(&world),
                folders_of(&kit),
                kit.tasks().clone(),
                opened.clone(),
            )
            .with_accounts(accounts);
            assert_eq!(
                opens_with(&keeps, &opened, &world).await,
                Vec::<String>::new(),
                "the stores open"
            );
            let mut followed = keeps
                .follow_offers("drv-a")
                .await
                .expect("a wait on drv-a's offers");
            let id = "4bf92f3577b34da6a3ce929d0e0e4736";
            let mut place = launched(id);
            place.ended = Some(flume_seams::EndedFacts {
                outcome: "landed".into(),
                commit: Some("0a1b2c3d4e5f60718293a4b5c6d7e8f901234567".into()),
                ended_at: "2026-12-03T09:55:00Z".into(),
                launch_id: None,
                reason: None,
                head: None,
            });
            let events = [
                place.launched_event().expect("its launch"),
                place.ended_event().expect("its end"),
            ];
            let synced = keeps.drives.lock().await["drv-a"].store.clone();
            let stop = kit.tasks().token().child_token();
            let before = tokio::time::Instant::now();
            kit.tasks()
                .core(move |_| synced.brought(&events))
                .await
                .expect("drv-a's store takes what its sync brings");
            followed
                .until(&stop, |rows| {
                    rows.contains(&format!("ended {id}")).then_some(())
                })
                .await
                .expect("the wait gives the end");
            assert!(
                tokio::time::Instant::now() - before < Duration::from_secs(60),
                "the wait woke at its minute"
            );
            keeps.close().await;
        });
    }

    /// A drive store whose moves with no answer include a move of a place
    /// that it holds no launch of. A store whose fold lost the place would
    /// give the same.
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

        fn places_of(
            &self,
            ids: &BTreeSet<String>,
        ) -> Result<Vec<flume_seams::PlaceFacts>, String> {
            self.drive.places_of(ids)
        }

        fn place(&self, id: &str) -> Result<Option<flume_seams::PlaceFacts>, String> {
            self.drive.place(id)
        }

        fn events_of(&self, place: &str) -> Result<Vec<flume_seams::Event>, String> {
            self.drive.events_of(place)
        }

        fn unanswered(&self) -> Result<Vec<flume_seams::MoveFacts>, String> {
            let mut moves = self.drive.unanswered()?;
            moves.push(self.stray.clone());
            Ok(moves)
        }

        fn controls(&self) -> Result<Vec<flume_seams::ControlFacts>, String> {
            self.drive.controls()
        }

        fn merge_requests(&self) -> Result<Vec<flume_seams::MergeRequestFacts>, String> {
            self.drive.merge_requests()
        }

        fn deliveries(&self, after: u64) -> Result<CommittedDeliveries, String> {
            self.drive.deliveries(after)
        }

        fn launches(&self, _: u64) -> Result<Vec<flume_seams::NumberedEvent>, String> {
            Ok(vec![])
        }

        fn commit(&self, events: &[flume_seams::Event]) -> Result<u64, String> {
            self.drive.commit(events)
        }

        fn sync(&self) -> Result<flume_seams::StoreSync, String> {
            self.drive.sync()
        }
    }

    #[test]
    fn a_move_of_a_place_the_store_lacks_is_said_once() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let (world, _, _) = a_lost_fix();
            let lacked = "4bf92f3577b34da6a3ce929d0e0e4736";
            let opened = Arc::new(Opened::default());
            opened.fill_host(world.drives.host());
            opened.fill(
                flume_core::drive::LOCAL_DRIVE,
                Ok(Arc::new(Strays {
                    drive: world.drive.clone(),
                    stray: a_move(lacked, "019ad3a9-7c00-7d44-a1b2-3c4d5e6f7081", "drop"),
                })),
            );
            let lead = DriveLead::new(
                world_cores(&world),
                no_folders(),
                kit.tasks().clone(),
                opened,
            );
            let said: Arc<Mutex<Vec<String>>> = Arc::default();
            let saying = said.clone();
            let say: Say = Arc::new(move |words| saying.lock().unwrap().push(words.to_string()));
            for _ in 0..3 {
                run_once(&lead, &mut BTreeSet::new(), &say).await;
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
            opened.fill_host(world.drives.host());
            opened.fill(flume_core::drive::LOCAL_DRIVE, Ok(world.drive.clone()));
            let lead = DriveLead::new(
                world_cores(&world),
                no_folders(),
                kit.tasks().clone(),
                opened,
            );
            // The store holds the question of the lost wait, and a member
            // retries it.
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
            // answer. The lead says the refusal in a line, and the place
            // keeps the answer.
            world
                .drive
                .refuse_holding("v1.MoveAnswered", Some("the disk is full"));
            run_once(&lead, &mut BTreeSet::new(), &say).await;
            assert!(
                said.lock().unwrap().iter().any(|words| words
                    .contains(&format!("refused the answer of the move {}", made.id))
                    && words.contains("the disk is full")),
                "{:?}",
                said.lock().unwrap()
            );
            assert_eq!(answer(&world), None);
            assert_eq!(runs(&world), Some(2), "the code stage's runs");
            // Once the store takes the answer, the next run commits it as
            // done, and starts nothing again.
            world.drive.refuse_holding("v1.MoveAnswered", None);
            run_once(&lead, &mut BTreeSet::new(), &say).await;
            let answer = answer(&world).expect("the move's answer");
            assert_eq!((answer.done, answer.words), (true, None));
            assert_eq!(runs(&world), Some(2), "the code stage's runs, once more");
            // Here the lead opened no store through the profile, so it holds
            // no wait on the moves. It says so once, at the first run, and
            // does the moves at each run all the same.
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

    /// A live control `id` that reprioritises the place `place` to
    /// `priority`.
    fn a_reprioritise(id: &str, place: &str, priority: i64) -> flume_seams::ControlFacts {
        flume_seams::ControlFacts {
            id: id.into(),
            act: flume_seams::ControlActFacts::Reprioritise {
                place: place.into(),
                priority,
            },
            at: "2026-12-11T09:00:00Z".into(),
            answers: vec![],
        }
    }

    /// live-controls' "A control the store brings": a reprioritise of a
    /// live place to 5 is committed to the open store between the end of the
    /// lead's run and its next wait, with no settle asked. The wait on the
    /// controls wakes the lead, whose run answers it done, and the place
    /// stands at priority 5. The test takes the lead's steps itself and polls
    /// its wait once, so no timer can wake it.
    #[test]
    fn a_control_the_store_holds_wakes_the_lead() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let (world, id, place) = a_lost_fix();
            assert_eq!(world.held(&id).expect("the place").priority, 0);
            let opened = Arc::new(Opened::default());
            let keeps = DriveLead::new(
                world_cores(&world),
                folders_of(&kit),
                kit.tasks().clone(),
                opened.clone(),
            );
            assert_eq!(
                opens_with(&keeps, &opened, &world).await,
                Vec::<String>::new(),
                "the store opens"
            );
            let drive = opened.store(flume_core::drive::LOCAL_DRIVE);
            let events = world.drive.events();
            let seeding = drive.clone();
            kit.tasks()
                .core(move |_| seeding.commit(&events))
                .await
                .expect("the store takes the place's events");
            let say: Say = Arc::new(|_| {});
            run_once(&keeps, &mut BTreeSet::new(), &say).await;
            let control = a_reprioritise("ctl-priority", &place, 5);
            let event = control.asked_event();
            let committing = drive.clone();
            kit.tasks()
                .core(move |_| committing.commit(&[event]))
                .await
                .expect("the store takes the control");
            let stop = kit.tasks().token().child_token();
            loop {
                let woke = futures::FutureExt::now_or_never(keeps.moved(&stop));
                let woke = woke.expect("the control wakes the lead");
                run_for(&keeps, &woke, &mut BTreeSet::new(), &say).await;
                if matches!(woke, Woke::Controls(_)) {
                    break;
                }
            }
            let reading = drive.clone();
            let controls = kit
                .tasks()
                .core(move |_| reading.controls())
                .await
                .expect("the store's controls");
            let answer = controls[0].answer_of(None).expect("its answer");
            assert!(answer.done, "{answer:?}");
            let cores = opened.cores(world_cores(&world));
            let held = kit
                .tasks()
                .core(move |_| cores().expect("a core").held(&id))
                .await
                .expect("the place");
            assert_eq!(held.state.priority, 5);
        });
    }

    /// merge-requests' "A request that the store brings": a request to merge
    /// a launch that the store does not hold, committed to the open store as
    /// its sync would bring it, with no settle asked, wakes the lead through
    /// the wait on the open requests before the wait's minute, and the store
    /// holds its status `rejected`.
    #[test]
    fn a_merge_request_the_store_holds_wakes_the_lead() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let (world, _, _) = a_lost_fix();
            let opened = Arc::new(Opened::default());
            let keeps = DriveLead::new(
                world_cores(&world),
                folders_of(&kit),
                kit.tasks().clone(),
                opened.clone(),
            );
            assert_eq!(
                opens_with(&keeps, &opened, &world).await,
                Vec::<String>::new(),
                "the store opens"
            );
            let drive = opened.store(flume_core::drive::LOCAL_DRIVE);
            let say: Say = Arc::new(|_| {});
            run_once(&keeps, &mut BTreeSet::new(), &say).await;
            // The lead waits. No change moves, and no read is asked.
            let mut open = keeps
                .follow_merge_requests(flume_core::drive::LOCAL_DRIVE)
                .await
                .expect("a wait on the requests");
            let (_changed, changes) = watch::channel(0u64);
            let (asks, asked) = mpsc::unbounded_channel();
            let stop = kit.tasks().token().child_token();
            let keeps = Arc::new(keeps);
            let leading = {
                let keeps = keeps.clone();
                let stop = stop.clone();
                tokio::spawn(async move { lead(&*keeps, changes, asked, stop, say).await })
            };
            // The first run of the lead ends before the request is asked, and
            // a read does no request, so only the wait on them can do it.
            let read = || async {
                let (reply, read_back) = oneshot::channel();
                asks.send(LeadAsk::Read(reply))
                    .expect("the lead takes a read");
                read_back
                    .await
                    .expect("the lead answers the read")
                    .expect("the store's document")
            };
            read().await;
            let request = flume_seams::merge_requested_event(
                "lch-none",
                1,
                "056c3fe5cfcbc85096f914c1e68d74ea88856225",
                "2026-12-27T10:00:00Z",
            );
            let synced = {
                let drives = keeps.drives.lock().await;
                drives[flume_core::drive::LOCAL_DRIVE].store.clone()
            };
            open.seen();
            let before = tokio::time::Instant::now();
            kit.tasks()
                .core(move |_| synced.brought(&[request]))
                .await
                .expect("the store takes the request that its sync brings");
            // The wait keeps its newest rows alone, and the lead can have done
            // the request before the test looks at them. So the test never
            // waits to see the request open: at each move of the wait it reads
            // the request's status. The lead answers a read only between its
            // runs, so the log then holds the status that its run committed.
            let status = loop {
                open.changed(&stop).await.expect("the wait on the requests");
                assert!(
                    tokio::time::Instant::now() - before < Duration::from_secs(60),
                    "the lead did not do the request before the wait's minute"
                );
                read().await;
                let reading = drive.clone();
                let requests = kit
                    .tasks()
                    .core(move |_| reading.merge_requests())
                    .await
                    .expect("the store's requests");
                if let Some(status) = requests[0].status() {
                    break status.clone();
                }
            };
            assert_eq!(status.status, flume_seams::MergeStatusWord::Rejected);
            assert_eq!(status.place, None);
            stop.cancel();
            leading.await.expect("the lead ends at its stop");
        });
    }

    /// elaborations' "flume host does each request to close": a request to
    /// close that enters a store the lead opened, as its sync would bring it,
    /// with no settle asked, wakes the lead through the wait on the open
    /// requests before the wait's minute, and the lead closes the place of its
    /// launch.
    #[test]
    fn a_close_request_the_store_holds_wakes_the_lead() {
        use flume_conformance::engine::{
            proposing_stages::{cache_of, ELABORATION, LAUNCHED_BY},
            world::{launched, World},
        };
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let world = Arc::new(World::new());
            let id = World::id("fix", "cache");
            let launch = cache_of("fix", Some(ELABORATION));
            launched(&world.engine.launch(&launch)).expect("the fix is launched");
            world.settle(&id);
            let trace = world.held(&id).and_then(|held| held.trace);
            let place = trace.expect("its trace").trace;
            let opened = Arc::new(Opened::default());
            let keeps = DriveLead::new(
                world_cores(&world),
                folders_of(&kit),
                kit.tasks().clone(),
                opened.clone(),
            );
            assert_eq!(
                opens_with(&keeps, &opened, &world).await,
                Vec::<String>::new(),
                "the store opens"
            );
            let drive = opened.store(flume_core::drive::LOCAL_DRIVE);
            let (seeding, events) = (drive.clone(), world.drive.events());
            kit.tasks()
                .core(move |_| seeding.commit(&events))
                .await
                .expect("the store takes the place's events");
            let (_changed, changes) = watch::channel(0u64);
            let (asks, asked) = mpsc::unbounded_channel();
            let stop = kit.tasks().token().child_token();
            let keeps = Arc::new(keeps);
            let leading = {
                let keeps = keeps.clone();
                let stop = stop.clone();
                tokio::spawn(async move { lead(&*keeps, changes, asked, stop, quiet()).await })
            };
            // The first run of the lead ends before the request comes, and a
            // read does no request, so only the wait on them can do it.
            let read = || async {
                let (reply, read_back) = oneshot::channel();
                asks.send(LeadAsk::Read(reply))
                    .expect("the lead takes a read");
                read_back
                    .await
                    .expect("the lead answers the read")
                    .expect("the store's document");
                let (reading, place) = (drive.clone(), place.clone());
                kit.tasks()
                    .core(move |_| {
                        reading
                            .place(&place)
                            .expect("the store")
                            .expect("the place")
                    })
                    .await
            };
            assert_eq!(read().await.closed, None, "before the request");
            let request = flume_seams::Event::read(
                "v10.ElaborationCloseRequested",
                serde_json::json!({ "launch_id": LAUNCHED_BY, "runs_later_stages": false,
                    "boom_entry": 9120, "requested_by": "mbr-ada",
                    "at": "2026-12-28T12:00:01Z" }),
            )
            .expect("the request");
            let synced = {
                let drives = keeps.drives.lock().await;
                drives[flume_core::drive::LOCAL_DRIVE].store.clone()
            };
            let before = tokio::time::Instant::now();
            kit.tasks()
                .core(move |_| synced.brought(&[request]))
                .await
                .expect("the store takes the request that its sync brings");
            // The request's row stays as it is once the request is done, so
            // the test reads the place until the lead closed it.
            let closed = loop {
                assert!(
                    tokio::time::Instant::now() - before < Duration::from_secs(60),
                    "the lead did not do the request before the wait's minute"
                );
                if let Some(closed) = read().await.closed {
                    break closed;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            };
            assert_eq!(
                (closed.close.boom_entry, closed.by.as_deref()),
                (9120, Some("mbr-ada"))
            );
            stop.cancel();
            leading.await.expect("the lead ends at its stop");
        });
    }

    /// live-controls' "A refused answer": the lead does a reprioritise
    /// while its store refuses each `LiveControlAnswered`, and says the
    /// refusal in a line; once the store takes it, the next run commits the
    /// answer done, and the store holds one `PlacePriorityChanged` of the
    /// control.
    #[test]
    fn a_refused_control_answer_is_committed_again() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let (world, _, place) = a_lost_fix();
            let opened = Arc::new(Opened::default());
            opened.fill_host(world.drives.host());
            opened.fill(flume_core::drive::LOCAL_DRIVE, Ok(world.drive.clone()));
            let lead = DriveLead::new(
                world_cores(&world),
                no_folders(),
                kit.tasks().clone(),
                opened,
            );
            let control = a_reprioritise("ctl-priority", &place, 5);
            world
                .drive
                .commit(&[control.asked_event()])
                .expect("the store takes the control");
            let said: Arc<Mutex<Vec<String>>> = Arc::default();
            let saying = said.clone();
            let say: Say = Arc::new(move |words| saying.lock().unwrap().push(words.to_string()));
            world
                .drive
                .refuse_holding("v1.LiveControlAnswered", Some("the disk is full"));
            run_once(&lead, &mut BTreeSet::new(), &say).await;
            assert!(
                said.lock().unwrap().iter().any(|words| words
                    .contains("refused the answer of the live control ctl-priority")
                    && words.contains("the disk is full")),
                "{:?}",
                said.lock().unwrap()
            );
            let answer = |world: &flume_conformance::engine::world::World| {
                world
                    .drive
                    .controls()
                    .unwrap()
                    .first()
                    .and_then(|control| control.answer_of(None).cloned())
            };
            assert_eq!(answer(&world), None);
            world.drive.refuse_holding("v1.LiveControlAnswered", None);
            run_once(&lead, &mut BTreeSet::new(), &say).await;
            let answered = answer(&world).expect("the control's answer");
            assert!(answered.done, "{answered:?}");
            let changed = world
                .drive
                .events()
                .iter()
                .filter(|event| {
                    matches!(event, flume_seams::Event::V10PlacePriorityChanged(changed)
                        if *changed.place_id == place && *changed.priority == 5)
                })
                .count();
            assert_eq!(changed, 1, "the PlacePriorityChanged of the control");
        });
    }

    /// live-controls' "A place the store lacks": over three runs of the
    /// lead, a reprioritise of a place the store holds no launch of is said
    /// in one line, once.
    #[test]
    fn a_control_of_a_place_the_store_lacks_is_said_once() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let (world, _, _) = a_lost_fix();
            let lacked = "4bf92f3577b34da6a3ce929d0e0e4736";
            world
                .drive
                .commit(&[a_reprioritise("ctl-stray", lacked, 5).asked_event()])
                .expect("the store takes the control");
            let opened = Arc::new(Opened::default());
            opened.fill_host(world.drives.host());
            opened.fill(flume_core::drive::LOCAL_DRIVE, Ok(world.drive.clone()));
            let lead = DriveLead::new(
                world_cores(&world),
                no_folders(),
                kit.tasks().clone(),
                opened,
            );
            let said: Arc<Mutex<Vec<String>>> = Arc::default();
            let saying = said.clone();
            let say: Say = Arc::new(move |words| saying.lock().unwrap().push(words.to_string()));
            for _ in 0..3 {
                run_once(&lead, &mut BTreeSet::new(), &say).await;
            }
            let lines = said
                .lock()
                .unwrap()
                .iter()
                .filter(|words| {
                    words.contains("ctl-stray")
                        && words.contains(lacked)
                        && words.contains("holds no such place")
                })
                .count();
            assert_eq!(lines, 1, "{:?}", said.lock().unwrap());
        });
    }

    #[tokio::test(start_paused = true)]
    async fn a_panic_in_the_lead_is_said_and_the_lead_goes_on() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let said: Arc<Mutex<Vec<String>>> = Arc::default();
        let saying = said.clone();
        let say: Say = Arc::new(move |words| saying.lock().unwrap().push(words.to_string()));
        let tasks = Tasks::new();
        let built = Arc::new(AtomicUsize::new(0));
        let building = built.clone();
        let build: Build = Arc::new(move || -> Result<flume_core::Engine, String> {
            building.fetch_add(1, Ordering::SeqCst);
            panic!("a core that panics")
        });
        let opened = Arc::new(Opened::default());
        opened.fill(flume_core::drive::LOCAL_DRIVE, Ok(Arc::new(Panics)));
        let keeps = DriveLead::new(build, no_folders(), tasks.clone(), opened);
        let (_changed, changes) = watch::channel(0u64);
        let (asks, asked) = mpsc::unbounded_channel();
        let stop = tasks.token().clone();
        let leading = tokio::spawn(async move { lead(&keeps, changes, asked, stop, say).await });
        let kept = |said: &Mutex<Vec<String>>| {
            said.lock()
                .unwrap()
                .iter()
                .filter(|words| {
                    *words == "the core panicked: a core that panics; tried again within a minute"
                })
                .count()
        };
        // The first run of the lead does the moves, the live controls, the
        // requests to merge, the requests to close and the members' messages,
        // each on a core that panics, and the lead says the one panic once. A
        // read ask builds no core for a place, and gets the store's panic as a
        // refusal.
        for _ in 0..2 {
            let (answer, answered) = oneshot::channel();
            asks.send(LeadAsk::Read(answer)).unwrap();
            let refused = answered
                .await
                .expect("the lead answers the read ask")
                .unwrap_err();
            assert_eq!(refused, "the core panicked: a store that panics");
            assert_eq!(kept(&said), 1, "{:?}", said.lock().unwrap());
        }
        // Each opening of the stores, one in the run and one at each read ask,
        // builds a core too, to read which drives the held places name.
        let (tried, opened) = (5, 3);
        let built = built.load(Ordering::SeqCst);
        assert_eq!(built, tried + opened, "the run tried each of its calls");
        tasks.token().cancel();
        leading
            .await
            .expect("the lead ends at its stop, not at a panic");
    }

    /// A change of the merge queue is told by its branch, and neither
    /// settles the host nor moves the settle of each minute.
    #[tokio::test(start_paused = true)]
    async fn a_change_heard_is_told_by_its_branch_and_moves_no_backstop() {
        let settles = Counted::new(&["/repository"]);
        let queue = Driven::default();
        let (stop, handle) = started(settles.clone(), queue.clone());
        sleep(Duration::from_secs(30)).await;
        queue.hear_in("/repository", "bolt/a");
        sleep(GATHER + Duration::from_secs(1)).await;
        assert_eq!(settles.told(), [branches(&[("/repository", "bolt/a")])]);
        assert_eq!(settles.count(), 1, "the change settles its places alone");
        sleep(Duration::from_secs(28)).await;
        assert_eq!(settles.count(), 2, "a minute after the first settle");
        stop.cancel();
        handle.await.unwrap();
    }

    /// The changes heard together are told once, each by its branch, and one
    /// heard after them is told by itself.
    #[tokio::test(start_paused = true)]
    async fn changes_heard_together_are_told_once_by_their_branches() {
        let settles = Counted::new(&["/repository"]);
        let queue = Driven::default();
        let (stop, handle) = started(settles.clone(), queue.clone());
        sleep(Duration::from_secs(10)).await;
        for _ in 0..20 {
            queue.hear();
        }
        sleep(Duration::from_secs(1)).await;
        queue.hear_in("/two", "bolt/a");
        sleep(GATHER * 2).await;
        let both = branches(&[("/repository", "main"), ("/two", "bolt/a")]);
        assert_eq!(settles.told(), std::slice::from_ref(&both));
        queue.hear();
        sleep(GATHER * 2).await;
        let last = branches(&[("/repository", "main")]);
        assert_eq!(settles.told(), [both, last]);
        stop.cancel();
        handle.await.unwrap();
    }

    /// The settling spec's scenario "The earliest time": the one clock rings
    /// at the time that the places wait for, moves as that time moves, and
    /// settles nothing else.
    #[tokio::test(start_paused = true)]
    async fn the_clock_rings_at_the_earliest_time_alone() {
        let settles = Counted::new(&[]);
        let began = Instant::now();
        let waits = |seconds| {
            *settles.rings.lock().unwrap() = Some(began + Duration::from_secs(seconds));
            settles.moved.notify_one();
        };
        let (stop, handle) = started(settles.clone(), Driven::default());
        sleep(Duration::from_secs(5)).await;
        assert!(
            settles.rung.lock().unwrap().is_empty(),
            "no time to wait for"
        );
        waits(40);
        sleep(Duration::from_secs(5)).await;
        waits(20);
        sleep(Duration::from_secs(45)).await;
        let rung: Vec<u64> = (settles.rung.lock().unwrap().iter())
            .map(|at| (*at - began).as_secs())
            .collect();
        assert_eq!(rung, [20], "at the earlier time, once");
        assert_eq!(settles.count(), 1, "with no look over the host");
        stop.cancel();
        handle.await.unwrap();
    }

    /// The end of a place's settle moves what the subscription follows, with
    /// no settle of the host.
    #[tokio::test(start_paused = true)]
    async fn a_places_settle_that_ends_moves_what_the_subscription_follows() {
        let settles = Counted::new(&["/one"]);
        let queue = Driven::default();
        let (stop, handle) = started(settles.clone(), queue.clone());
        sleep(Duration::from_secs(10)).await;
        settles.move_follow(&["/one", "/two"]);
        sleep(Duration::from_secs(1)).await;
        let follows = queue.follows.lock().unwrap().last().cloned();
        assert_eq!(follows, Some(["/one", "/two"].map(String::from).into()));
        assert_eq!(settles.count(), 1, "the settle at the start alone");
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
        // The scheduler decides whether the subscription saw the empty set
        // before the first settle gave one. So the test reads from the
        // first set that a settle gave.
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
        let changes = Changes::default();
        let mut following = changes.subscribe();
        let tasks = Tasks::new();
        let stop = tasks.token().clone();
        let run_settles = settles.clone();
        let handle = tokio::spawn(async move {
            let ends = begin(&run_settles, &quiet()).await;
            run(
                &run_settles,
                Driven::default(),
                MINUTE,
                changes,
                ends,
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

    /// The words the world's fake merge queue refuses a claim with.
    const NO_QUEUE: &str = "no merge queue answers on its socket";

    /// A `say` that keeps each line it is given, and the lines.
    fn kept_lines() -> (Say, Arc<Mutex<Vec<String>>>) {
        let lines = Arc::new(Mutex::new(vec![]));
        let kept = lines.clone();
        (
            Arc::new(move |line: &str| kept.lock().unwrap().push(line.to_string())),
            lines,
        )
    }

    /// flume host's cores over `world`, the world's store of the host and of
    /// `local` in flume host's slots, as flume host builds them.
    fn hosts_cores(world: &Arc<flume_conformance::engine::world::World>) -> Build {
        let opened = Arc::new(Opened::default());
        opened.fill_host(world.drives.host());
        opened.fill(
            flume_core::drive::LOCAL_DRIVE,
            Ok(world.drive.clone() as Arc<dyn DriveStore>),
        );
        opened.cores(world_cores(world))
    }

    /// Once flume host decides its places in their queues, a place whose
    /// drive's queues are not open changes in no way, by an engine built
    /// before they open too.
    #[test]
    fn no_place_changes_beside_its_queue() {
        use flume_conformance::engine::world::{launch, World};
        let world = Arc::new(World::new());
        let opened = Arc::new(Opened::default());
        opened.fill_host(world.drives.host());
        let local = world.drive.clone() as Arc<dyn DriveStore>;
        opened.fill(flume_core::drive::LOCAL_DRIVE, Ok(local));
        let cores = opened.cores(world_cores(&world));
        let launched = cores()
            .expect("a core")
            .launch(&launch("fix", "one", Some("x")));
        assert!(launched.refusal().is_none(), "{launched:?}");
        let before = world.drive.events().len();

        opened.queues.serve();
        let place = World::id("fix", "one");
        let dropped = cores().expect("a core").drop_place(&place, true);
        let refused = dropped.refusal().unwrap_or_default().to_string();
        assert!(refused.contains("is not open"), "the drop: {dropped:?}");
        assert_eq!(world.drive.events().len(), before, "the events after it");
    }

    /// A fix launched by `cores` while the world's fake merge queue refused
    /// each claim with `words`, its id.
    async fn launched_refused(
        kit: &weir_resident::kit::Kit,
        world: &Arc<flume_conformance::engine::world::World>,
        cores: &Build,
        words: &str,
    ) -> flume_seams::PlaceId {
        use flume_conformance::engine::world::{launch, World};
        world.queue.refuse_worktree_claims(Some(words));
        let cores = cores.clone();
        let launched = kit
            .tasks()
            .core(move |_| cores().map(|core| core.launch(&launch("fix", "one", Some("mend it")))))
            .await
            .expect("a core");
        assert!(launched.refusal().is_none(), "{launched:?}");
        World::id("fix", "one")
    }

    /// flume host claims each live place's worktree at its start: a fix
    /// made while the merge queue took no claim is claimed once flume host
    /// starts, and nothing is said of it
    /// (a-worktree-names-its-one-submitter).
    #[test]
    fn flume_host_claims_each_live_place_at_its_start() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let world = Arc::new(flume_conformance::engine::world::World::new());
            let id = launched_refused(&kit, &world, &world_cores(&world), NO_QUEUE).await;
            world.queue.refuse_worktree_claims(None);
            let (say, lines) = kept_lines();
            claim_at_start(hosts_cores(&world), kit.tasks(), say, &Arc::default()).await;
            assert_eq!(
                world.queue.worktree_claims(),
                BTreeMap::from([(id.0.clone(), "fix/one".to_string())]),
                "the claims the fake merge queue holds"
            );
            assert_eq!(*lines.lock().unwrap(), Vec::<String>::new(), "lines said");
        });
    }

    /// place-submitter's "One line for each refusal": flume host's settles
    /// meet a merge queue that refuses one place's claim with the same
    /// words three times, then with other words, and flume host says two
    /// lines, each naming the place and that refusal's words
    /// (a-worktree-names-its-one-submitter).
    #[test]
    fn a_refused_worktree_claim_is_said_once() {
        use weir_resident::kit::{self, Setup};
        const CLAIMED: &str = "it is claimed for /tmp/other/host.sock";
        kit::run(Setup::default(), |kit| async move {
            let world = Arc::new(flume_conformance::engine::world::World::new());
            let cores = hosts_cores(&world);
            let id = launched_refused(&kit, &world, &cores, NO_QUEUE).await;
            let (say, lines) = kept_lines();
            let watch = Watch::new(cores, 60, say, kit.tasks().clone());
            // Each look has the claims asked beside it.
            let look = || async {
                assert!(watch_once(&watch).await, "the watch's settle");
                assert!(until(|| !watch.refused.held().0).await, "the claims");
            };
            for _ in 0..3 {
                look().await;
            }
            world.queue.refuse_worktree_claims(Some(CLAIMED));
            look().await;
            let refusals: Vec<String> = lines
                .lock()
                .unwrap()
                .iter()
                .filter(|line| line.contains("refused flume host's claim"))
                .cloned()
                .collect();
            assert_eq!(refusals.len(), 2, "{refusals:?}");
            for (line, words) in refusals.iter().zip([NO_QUEUE, CLAIMED]) {
                assert!(
                    line.contains(&id.0) && line.contains(words),
                    "{line} names not {id} and {words}"
                );
            }
        });
    }

    /// Commits to `store` a delivery under `key` for `ops`, as an act of
    /// flume's that recorded it would have.
    fn delivered(store: &dyn DriveStore, key: &str) {
        let Ok(weir_delivery::Recorded::Add(delivery)) = weir_delivery::record(
            &[],
            key,
            "an end",
            &["ops"],
            "2026-11-08T15:02:00Z",
            604_800,
        ) else {
            panic!("{key} was not recorded");
        };
        let event = flume_seams::event_of_delivery(&delivery.into()).expect("a delivery's event");
        store.commit(&[event]).expect("the delivery taken");
    }

    /// Two settles of a place, each by a core of its own that flume host
    /// builds, read the drive's delivery events from 0 once between them:
    /// the second asks only after the last number the first read
    /// (a-reader-keeps-its-own-position).
    #[test]
    fn flume_hosts_settles_read_a_stores_deliveries_from_0_once() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let world = Arc::new(flume_conformance::engine::world::World::new());
            let id = launched_refused(&kit, &world, &world_cores(&world), NO_QUEUE).await;
            delivered(&*world.drive, "fix--two/0a1b2c3d/stage/code/1/delivered");
            let cores = hosts_cores(&world);
            world.drive.log.clear();
            for _ in 0..2 {
                let (cores, id) = (cores.clone(), id.clone());
                kit.tasks()
                    .core(move |_| {
                        let core = cores().expect("a core");
                        core.settle_beside(&id).is_some()
                    })
                    .await;
            }
            let asked = world.drive.log.of("deliveries");
            assert!(asked.len() > 1, "{asked:?}");
            assert_eq!(
                asked.iter().filter(|ask| *ask == "deliveries 0").count(),
                1,
                "{asked:?}"
            );
        });
    }

    /// A world whose repository holds `alpha`, a kind that lands with the
    /// one stage `code`, and `beta`, a kind of the two stages `one` and
    /// `two` that does not land; each stage delivers commits.
    fn two_kinds() -> Arc<flume_conformance::engine::world::World> {
        use flume_conformance::engine::world::{kind, stage, World, REPOSITORY};
        use flume_seams::Deliverable;
        let world = World::new();
        let commits = || Some(Deliverable::Commits);
        world.kinds.set_kinds(
            REPOSITORY,
            vec![
                kind("alpha", true, vec![stage("code", commits(), "{{brief}}")]),
                kind(
                    "beta",
                    false,
                    vec![
                        stage("one", commits(), "{{brief}}"),
                        stage("two", commits(), "{{brief}}"),
                    ],
                ),
            ],
        );
        Arc::new(world)
    }

    /// The place of `kind` named `name` launched in `world` and settled
    /// once, as a launch leaves it: its first stage, `first`, begun, a minute
    /// ago.
    fn launched_place(
        world: &flume_conformance::engine::world::World,
        kind: &str,
        name: &str,
        first: &str,
    ) -> flume_seams::PlaceId {
        use flume_conformance::engine::world::{launch, launched, World};
        launched(&world.engine.launch(&launch(kind, name, Some("do it")))).expect("the launch");
        let id = World::id(kind, name);
        world.settle(&id);
        assert_eq!(
            world.stage_state(&id, first),
            Some(flume_seams::StageState::Begun),
            "{first} of {id}"
        );
        world.host.advance(60);
        id
    }

    /// The current stage of `kind`'s place `name` delivered, unsettled: a
    /// commit of `path` on its branch.
    fn delivers(
        world: &flume_conformance::engine::world::World,
        kind: &str,
        name: &str,
        path: &str,
    ) {
        world.commit(&format!("{kind}/{name}"), &[path]);
    }

    /// A gate opened when dropped, so a test that fails leaves no core call
    /// waiting at it, and its runtime's stop ends.
    struct Opens(flume_fakes::Gate);

    impl Drop for Opens {
        fn drop(&mut self) {
            self.0.open();
        }
    }

    /// The longest a test waits for what it waits on. A watch's bound is a
    /// minute, so a settle that ends within this ends within the bound.
    const WITHIN: Duration = Duration::from_secs(20);

    /// Runs `test` on flume host's own runtime, its clock the system's, so
    /// a core call that waits at a gate holds no clock still, over tasks
    /// stopped once the test ends.
    fn on_host<F: Future<Output = ()>>(test: impl FnOnce(Tasks) -> F) {
        let runtime = weir_resident::tasks::runtime(BLOCKING).expect("flume host's runtime");
        runtime.block_on(async {
            let tasks = Tasks::new();
            test(tasks.clone()).await;
            end(&tasks).await;
        });
    }

    /// Waits until `holds` holds, at most [`WITHIN`]; whether it held.
    async fn until(holds: impl Fn() -> bool) -> bool {
        let deadline = Instant::now() + WITHIN;
        while !holds() {
            if Instant::now() >= deadline {
                return false;
            }
            sleep(Duration::from_millis(10)).await;
        }
        true
    }

    /// The host's watch as `world` holds it.
    fn watched(world: &flume_conformance::engine::world::World) -> Option<flume_seams::Watched> {
        use flume_seams::{HostDocument, HostKey};
        match world.store.read_host(&HostKey::Watch)?.document {
            HostDocument::Watch(watched) => Some(watched),
            _ => None,
        }
    }

    /// Whether `world`'s place `id` stands at `stage` in `state`.
    fn at(
        world: &flume_conformance::engine::world::World,
        id: &flume_seams::PlaceId,
        stage: &str,
        state: flume_seams::StageState,
    ) -> bool {
        world.stage_state(id, stage) == Some(state)
    }

    /// One look of the watch over its world, and the settles of the places
    /// whose time came begun, at most [`WITHIN`]; whether both ended within
    /// it.
    async fn watch_once(watch: &Watch) -> bool {
        let both = async {
            let _ = watch.settle().await;
            watch.ring().await;
        };
        tokio::time::timeout(WITHIN, both).await.is_ok()
    }

    /// settling's "The end of the watch at a stop": flume host's stop writes
    /// when its own watch ended, a look that comes after it begins none, and
    /// the run after it reads that end until its own first look. The stop
    /// writes it too where a caller's settle stands as the newest watch.
    #[test]
    fn a_stop_writes_the_end_of_flume_hosts_own_watch() {
        let world = Arc::new(flume_conformance::engine::world::World::new());
        on_host(|tasks| async move {
            let cores = world_cores(&world);
            let watch = Watch::new(cores.clone(), 60, quiet(), tasks.clone());
            assert!(watch_once(&watch).await, "the watch's settle");
            let held = watched(&world).expect("the watch while flume host runs");
            assert!(held.by.is_some(), "{held:?}");
            world.host.advance(7);
            let now = flume_seams::Host::now(&*world.host);
            let memory = flume_core::Watches::default();
            say_the_end(&tasks, &memory, cores).await;
            assert!(watch_once(&watch).await, "a look that the stop overtook");
            for _ in 0..2 {
                let held = watched(&world).expect("the watch once flume host stopped");
                assert_eq!((held.by, held.ended), (None, Some(now)));
                world.restart();
            }
            let watch = Watch::new(world_cores(&world), 60, quiet(), tasks.clone());
            assert!(watch_once(&watch).await, "the next run's look");
            let held = watched(&world).expect("the next run's watch");
            assert!(held.by.is_some() && held.own, "{held:?}");

            let callers = world.clone();
            let settled = core(&tasks, move || callers.engine().settle_every(30)).await;
            settled.expect("a caller's settle");
            let held = watched(&world).expect("the caller's watch");
            assert!(held.by.is_some() && !held.own, "{held:?}");
            world.host.advance(7);
            let now = flume_seams::Host::now(&*world.host);
            let memory = flume_core::Watches::default();
            say_the_end(&tasks, &memory, world_cores(&world)).await;
            world.restart();
            let held = watched(&world).expect("the watch once flume host stopped");
            assert!(held.own, "{held:?}");
            assert_eq!((held.by, held.ended), (None, Some(now)));
        });
    }

    /// caller-waits' "A stop whose core cannot be built": from the moment that
    /// flume host is asked to end it starts nothing, also where no core comes
    /// to write the end of its watch.
    #[test]
    fn a_stop_starts_nothing_also_where_no_core_is_built() {
        use flume_seams::StageState;
        let world = two_kinds();
        let id = launched_place(&world, "alpha", "a", "code");
        world
            .terminal
            .kill(&flume_conformance::engine::world::World::identity(
                "alpha", "a", "code", 1,
            ));
        world.settle(&id);
        assert!(at(&world, &id, "code", StageState::Lost));
        let memory = Arc::new(flume_core::Watches::default());
        on_host(|tasks| async move {
            let none: Build = Arc::new(|| Err("no core".to_string()));
            say_the_end(&tasks, &memory, none).await;
            let engine = world.engine().with_watches(memory);
            let retry = flume_core::Retry::Stage("code".into());
            let answer = core(&tasks, move || engine.retry(&id, retry, None, false)).await;
            let answer = answer.expect("the retry's answer");
            let why = answer.refusal().expect("no retry is taken now");
            assert!(why.contains("asked to end"), "{why}");
            assert_eq!(world.terminal.log.count("open"), 1, "the agents opened");
        });
    }

    /// settling's "Each pending place settles in its own task": A's submit
    /// is held at its merge queue, and B's first stage delivered; one
    /// watch's settle starts B's next stage and writes its end within its
    /// bound while A's submit still waits.
    #[test]
    fn a_place_held_at_its_merge_queue_holds_no_other_place() {
        use flume_seams::StageState;
        let world = two_kinds();
        let a = launched_place(&world, "alpha", "a", "code");
        let b = launched_place(&world, "beta", "b", "one");
        let gate = Opens(world.queue.hold_submits());
        delivers(&world, "alpha", "a", "a.rs");
        delivers(&world, "beta", "b", "b.rs");
        on_host(|tasks| async move {
            let watch = Watch::new(world_cores(&world), 60, quiet(), tasks.clone());
            assert!(
                watch_once(&watch).await,
                "the watch's settle waited on A's submit"
            );
            assert!(
                watched(&world).is_some_and(|watched| watched.ended.is_some()),
                "the watch's end: {:?}",
                watched(&world)
            );
            assert!(
                until(|| at(&world, &b, "two", StageState::Begun)).await,
                "B's next stage did not start: {:?}",
                world.stage_state(&b, "two")
            );
            let waits = until(|| gate.0.waiting() == 1).await;
            assert!(waits, "A's submit does not wait");
            gate.0.open();
            assert!(until(|| world.queue.log.count("submit") == 1).await);
            let _ = a;
        });
    }

    /// message-delivery's "A message while the claim store stays silent" and
    /// settling's "A silent claim store holds no other place": a settle of a
    /// place that delivers claims waits for a store that answers nothing. A
    /// message to it is taken, the other place moves on, and the message
    /// stands once when the store answers.
    #[test]
    fn a_silent_claim_store_holds_no_message_and_no_other_place() {
        use flume_conformance::engine::proposing_stages::paper;
        use flume_conformance::engine::world::{kind, launch, launched, stage, World, REPOSITORY};
        use flume_seams::{Binding, Deliverable, Launch, StageState};
        const OTHER: &str = "/other";
        let world = Arc::new(World::new());
        world.bind_claims();
        let commits = || Some(Deliverable::Commits);
        let stages = vec![
            stage("one", commits(), "{{brief}}"),
            stage("two", commits(), "{{brief}}"),
        ];
        world.kinds.set_kinds(REPOSITORY, vec![paper(true)]);
        let a = launched_place(&world, "paper", "a", "draft");
        // The other repository binds no claim store, so no start of B asks one.
        world.git.init(OTHER, "main");
        world
            .kinds
            .set_kinds(OTHER, vec![kind("beta", false, stages)]);
        let bound = world.held(&a).expect("A").place.binding;
        let none = Binding {
            claims: None,
            ..bound
        };
        world.kinds.set_binding(OTHER, none);
        let given = Launch {
            repository: OTHER.into(),
            ..launch("beta", "b", Some("do it"))
        };
        let b = launched(&world.engine.launch(&given)).expect("B").place;
        world.settle(&b);
        assert!(at(&world, &b, "one", StageState::Begun));
        world.host.advance(60);
        world.keep_watch();
        let gate = Opens(world.claim_store.hold_asks());
        delivers(&world, "paper", "a", "a.md");
        on_host(|tasks| async move {
            let settling = {
                let (world, a) = (world.clone(), a.clone());
                let tasks = tasks.clone();
                tokio::spawn(async move { core(&tasks, move || world.settle(&a)).await })
            };
            let waits = until(|| gate.0.waiting() == 1).await;
            assert!(waits, "the settle asks the claim store nothing");
            let message = {
                let (world, a) = (world.clone(), a.clone());
                core(&tasks, move || world.engine().message(&a, "go on"))
            };
            let answer = tokio::time::timeout(WITHIN, message).await;
            let answer = answer
                .expect("the message waits for the claim store")
                .expect("a core");
            assert!(answer.refusal().is_none(), "{answer:?}");
            let settle = {
                let (world, b) = (world.clone(), b.clone());
                core(&tasks, move || {
                    world.git.commit(OTHER, "beta/b", &["b.rs"]);
                    world.settle(&b);
                    world.settle(&b);
                })
            };
            let settled = tokio::time::timeout(WITHIN, settle).await;
            let settled = settled.expect("B's settle waits for the claim store");
            settled.expect("a core");
            assert!(at(&world, &b, "two", StageState::Begun), "B moved on");
            assert!(!settling.is_finished(), "A's settle is held");
            gate.0.open();
            let settled = settling.await.expect("A's settle ends");
            settled.expect("a core");
            let owing = world.owing();
            let stands = owing.in_order().filter(|of| of.message.ends_with("go on"));
            assert_eq!(stands.count(), 1, "the message stands once");
        });
    }

    /// hibernation's "A message while the claim store stays silent": the
    /// message to a talk that hibernates is taken at once, the talk's resume
    /// waits for the claim store beside every other start, and its one prompt
    /// carries the words once.
    #[test]
    fn a_silent_claim_store_holds_no_message_to_a_talk_and_no_other_start() {
        use flume_conformance::engine::proposing_stages::{conclude_of, talking_in};
        use flume_conformance::engine::world::{kind, launch, launched, stage, World};
        use flume_seams::{Binding, Deliverable, Identity, Launch, StageState};
        const OTHER: &str = "/other";
        const WORDS: &str = "go on with the second one";
        let world = Arc::new(World::new());
        let talk = talking_in(&world, true, None).expect("the talk");
        world.host.advance(60);
        let asleep = world.engine().hibernate(&talk, false);
        assert!(asleep.refusal().is_none(), "{asleep:?}");
        assert!(at(&world, &talk, "conclude", StageState::Hibernating));
        // The other repository binds no claim store.
        world.git.init(OTHER, "main");
        let stages = vec![stage("one", Some(Deliverable::Commits), "{{brief}}")];
        let kinds = vec![kind("beta", false, stages)];
        world.kinds.set_kinds(OTHER, kinds);
        let bound = world.held(&talk).expect("the talk").place.binding;
        let none = Binding {
            claims: None,
            ..bound
        };
        world.kinds.set_binding(OTHER, none);
        world.keep_watch();
        let gate = Opens(world.claim_store.hold_asks());
        on_host(|tasks| async move {
            let message = {
                let (world, talk) = (world.clone(), talk.clone());
                core(&tasks, move || world.engine().message(&talk, WORDS))
            };
            let answer = tokio::time::timeout(WITHIN, message).await;
            let answer = answer
                .expect("the message waits for the claim store")
                .expect("a core");
            assert!(answer.refusal().is_none(), "{answer:?}");

            // The queue of the seats starts the resume, which waits.
            let starting = {
                let (world, tasks) = (world.clone(), tasks.clone());
                tokio::spawn(
                    async move { core(&tasks, move || world.engine().start_waiting()).await },
                )
            };
            let waits = until(|| gate.0.waiting() == 1).await;
            assert!(waits, "the resume asks the claim store nothing");
            // Status says what the resume waits on.
            let status = {
                let (world, talk) = (world.clone(), talk.clone());
                core(&tasks, move || match world.engine().status(None) {
                    flume_core::Answer::Status { host, .. } => {
                        let mut queue = host.queue.into_iter();
                        queue.find(|queued| queued.place == talk)
                    }
                    _ => None,
                })
            };
            let status = tokio::time::timeout(WITHIN, status).await;
            let words = status.expect("the status waits for the claim store");
            let queued = words.expect("a core").expect("the talk waits");
            let words = queued.wants.words();
            assert!(words.contains("has not answered yet"), "{words}");
            let other = {
                let world = world.clone();
                core(&tasks, move || {
                    let given = Launch {
                        repository: OTHER.into(),
                        ..launch("beta", "b", Some("do it"))
                    };
                    launched(&world.engine().launch(&given))
                })
            };
            let other = tokio::time::timeout(WITHIN, other).await;
            let other = other.expect("the launch waits for the claim store");
            let b = other.expect("a core").expect("the launch").place;
            assert!(until(|| at(&world, &b, "one", StageState::Begun)).await);
            assert!(!starting.is_finished(), "the resume is held");

            gate.0.open();
            let started = starting.await.expect("the starts end");
            started.expect("a core");
            let resumed = Identity {
                resume: 1,
                ..conclude_of(1)
            };
            let prompt = world.prompt(&talk, &resumed).expect("the talk resumed");
            assert_eq!(prompt.matches(WORDS).count(), 1, "{prompt}");
        });
    }

    /// Every core flume host builds through [`children`] shares its one
    /// halt, which its stop sets.
    #[test]
    fn a_stop_sets_the_halt_of_each_core_flume_host_builds() {
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let given = Arc::new(Mutex::new(Vec::<Halt>::new()));
            let over: BuildOver = {
                let given = given.clone();
                Arc::new(move |_, halt, _| {
                    given.lock().unwrap().push(halt);
                    Ok(flume_conformance::engine::world::World::new().engine())
                })
            };
            let (_children, _, build) = children(
                over,
                flume_fakes::FakeTerminalRecords::of_each(),
                kit.state(),
                kit.tasks(),
            )
            .await
            .expect("flume host's children");
            let _cores = (build().expect("a core"), build().expect("another"));
            let halts = given.lock().unwrap().clone();
            assert_eq!(halts.len(), 2);
            assert_eq!(halts[0], halts[1], "one halt for each core");
            assert!(!halts[0].halted(), "it is set before the stop");
            kit.tasks().token().cancel();
            tokio::time::timeout(WITHIN, halts[0].wait())
                .await
                .expect("the stop sets the halt");
            assert!(halts[1].halted());
        });
    }

    /// seam-contracts' "A halted call's end is words": a settle whose
    /// submit is halted on its core call's own thread, and a status whose
    /// reads of two repositories are halted side by side.
    #[test]
    fn a_halted_call_ends_its_core_call_with_its_words() {
        use flume_conformance::engine::world::{kind, launch, launched, stage, REPOSITORY};
        use flume_core::Answer;
        use flume_seams::{Deliverable, Launch, Phase};
        const WORDS: &str = "the wait for its answer ended, as this process stops";
        const OTHER: &str = "/other";
        // The panic hook counts the halted calls it is called for, on
        // whatever thread each ended.
        static HOOKED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if info.payload().is::<Halted>() {
                HOOKED.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }
            hook(info);
        }));
        let world = two_kinds();
        let a = launched_place(&world, "alpha", "a", "code");
        world.git.init(OTHER, "main");
        let stages = vec![stage("one", Some(Deliverable::Commits), "{{brief}}")];
        world
            .kinds
            .set_kinds(OTHER, vec![kind("beta", false, stages)]);
        world
            .kinds
            .set_binding(OTHER, world.held(&a).expect("A").place.binding);
        launched(&world.engine.launch(&Launch {
            repository: OTHER.into(),
            ..launch("beta", "b", Some("do it"))
        }))
        .expect("the other repository's place");
        delivers(&world, "alpha", "a", "a.rs");
        on_host(|tasks| async move {
            // The submit, on the call's own thread.
            let gate = Opens(world.queue.hold_submits());
            let (settling, place) = (world.clone(), a.clone());
            let submit = tokio::spawn({
                let tasks = tasks.clone();
                async move { core(&tasks, move || settling.settle(&place)).await }
            });
            assert!(until(|| gate.0.waiting() == 1).await, "the submit waits");
            let before = world.held(&a).expect("A");
            gate.0.halt(WORDS);
            assert_eq!(submit.await.expect("its task"), Err(WORDS.to_string()));
            // What stands is the claim written before the submit, and no
            // step after it ran.
            let after = world.held(&a).expect("A");
            let ours = &after.submission;
            assert!(ours.submitting, "{ours:?}");
            assert_eq!(
                (ours.submits, &ours.id, &ours.verdict),
                (0, &None, &None),
                "{ours:?}"
            );
            assert_eq!((after.phase, after.ends), (Phase::Live, before.ends));
            assert_eq!(world.queue.log.count("submit"), 0, "a submit it never got");

            // The reads of a status, one repository's beside the other's.
            let gate = Opens(world.queue.hold_repository_reads());
            let reading = world.clone();
            let status = tokio::spawn({
                let tasks = tasks.clone();
                async move { core(&tasks, move || reading.engine().status(None)).await }
            });
            assert!(
                until(|| gate.0.waiting() == 2).await,
                "the reads of {REPOSITORY} and {OTHER} wait side by side"
            );
            gate.0.halt(WORDS);
            let status: Result<Answer, String> = status.await.expect("its task");
            assert_eq!(status.err(), Some(WORDS.to_string()));
        });
        assert_eq!(
            HOOKED.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "a halted call is no panic"
        );
    }

    /// settling's "A submit waiting at a stop": the watch's settle submits
    /// A, whose submit waits at its merge queue, and the resident's stop
    /// halts it.
    #[test]
    fn a_stop_ends_a_settle_that_waits_on_its_merge_queue() {
        let world = two_kinds();
        let a = launched_place(&world, "alpha", "a", "code");
        let gate = Opens(world.queue.hold_submits());
        delivers(&world, "alpha", "a", "a.rs");
        on_host(|tasks| async move {
            // The halt that flume host's stop sets ends the calls at the
            // gate, as it ends an ask of the merge queue's resident.
            let halts = gate.0.clone();
            tasks.spawn(move |stop| async move {
                stop.cancelled().await;
                halts.halt("the submit ended, as this process stops");
            });
            let watch = Watch::new(world_cores(&world), 60, quiet(), tasks.clone());
            let ran = tasks.clone();
            tasks.spawn(move |_| async move {
                let ends = begin(&watch, &quiet()).await;
                run(
                    &watch,
                    Driven::default(),
                    MINUTE,
                    Changes::default(),
                    ends,
                    &ran,
                    quiet(),
                )
                .await;
            });
            assert!(until(|| gate.0.waiting() == 1).await, "A's submit waits");
            let before = world.held(&a).expect("A");
            let stopped = tasks.stop(Duration::from_secs(2)).await;
            assert!(stopped.is_ok(), "the tasks did not end within 2 seconds");
            let after = world.held(&a).expect("A");
            let ours = &after.submission;
            assert!(ours.submitting, "{ours:?}");
            assert_eq!((ours.submits, &ours.verdict), (0, &None), "{ours:?}");
            assert_eq!(after.ends, before.ends, "the ends of its recipients");
            assert_eq!(after.phase, flume_seams::Phase::Live);
            assert_eq!(world.queue.log.count("submit"), 0, "a submit it never got");
        });
    }

    /// The same, A's confirm of its landing held in place of its submit.
    #[test]
    fn a_place_held_at_its_confirm_holds_no_other_place() {
        use flume_conformance::engine::world::REPOSITORY;
        use flume_fakes::Plan;
        use flume_seams::StageState;
        let world = two_kinds();
        let a = launched_place(&world, "alpha", "a", "code");
        let b = launched_place(&world, "beta", "b", "one");
        world.queue.plan_submits(vec![Plan::Hold]);
        delivers(&world, "alpha", "a", "a.rs");
        world.settle(&a);
        assert_eq!(world.queue.log.count("submit"), 1, "A is submitted");
        world.queue.decide(REPOSITORY, "alpha/a", Plan::Land);
        world.host.advance(60);
        let gate = Opens(world.queue.hold_confirms());
        delivers(&world, "beta", "b", "b.rs");
        on_host(|tasks| async move {
            let watch = Watch::new(world_cores(&world), 60, quiet(), tasks.clone());
            assert!(
                watch_once(&watch).await,
                "the watch's settle waited on A's confirm"
            );
            assert!(
                watched(&world).is_some_and(|watched| watched.ended.is_some()),
                "the watch's end: {:?}",
                watched(&world)
            );
            assert!(
                until(|| at(&world, &b, "two", StageState::Begun)).await,
                "B's next stage did not start: {:?}",
                world.stage_state(&b, "two")
            );
            assert_eq!(gate.0.waiting(), 1, "A's confirm waits");
        });
    }

    /// The settling spec's scenario "One end settles one place": of three
    /// places at work, the end of one's agent settles that place once and no
    /// other, and an end that comes while the place's settle runs settles it
    /// once more after it.
    #[test]
    fn one_agents_end_settles_one_place() {
        use flume_conformance::engine::world::World;
        let world = two_kinds();
        let a = launched_place(&world, "alpha", "a", "code");
        let b = launched_place(&world, "beta", "b", "one");
        let c = launched_place(&world, "beta", "c", "one");
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say.clone(), tasks.clone());
            let mut ends = begin(&watch, &say).await;
            let counts = || [&a, &b, &c].map(|id| settled(&lines, id));
            let before = counts();
            world.terminal.kill(&World::identity("beta", "b", "one", 1));
            let end = tokio::time::timeout(WITHIN, ends.recv()).await;
            let end = end.expect("the end heard").expect("the end");
            assert_eq!(end.place, b);
            watch.ended(end);
            assert!(until(|| watch.settlings.held().places.is_empty()).await);
            assert_eq!(
                counts(),
                [before[0], before[1] + 1, before[2]],
                "the place of the end, and no other"
            );
            // A's settle waits at its submit as two more ends of A come.
            let gate = Opens(world.queue.hold_submits());
            delivers(&world, "alpha", "a", "a.rs");
            watch.ended(an_end(&a.0));
            assert!(until(|| gate.0.waiting() == 1).await, "A's submit waits");
            watch.ended(an_end(&a.0));
            watch.ended(an_end(&a.0));
            gate.0.open();
            assert!(until(|| watch.settlings.held().places.is_empty()).await);
            assert_eq!(settled(&lines, &a), before[0] + 2, "once more, and once");
        });
    }

    /// The settling spec's scenario "A word taken in": it settles its agent's
    /// place at once, with no minute passed, and no other. One that a settle
    /// began after is that settle's, and one that is taken in while the settle
    /// runs has the place settled once more.
    #[test]
    fn a_word_taken_in_settles_its_place_at_once() {
        let world = two_kinds();
        let a = launched_place(&world, "alpha", "a", "code");
        let b = launched_place(&world, "beta", "b", "one");
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            let next = async || {
                let next = watch.next(&BTreeSet::new()).await;
                next.expect("what the places wait for");
            };
            pass(&watch).await;
            next().await;
            settles_end(&watch).await;
            let counts = || [&a, &b].map(|id| settled(&lines, id));
            let before = counts();
            world.engine().word_taken(&a);
            next().await;
            settles_end(&watch).await;
            assert_eq!(counts(), [before[0] + 1, before[1]], "its place alone");
            next().await;
            settles_end(&watch).await;
            assert_eq!(counts(), [before[0] + 1, before[1]], "once");

            world.engine().word_taken(&b);
            world.settle(&b);
            next().await;
            settles_end(&watch).await;
            assert_eq!(counts()[1], before[1], "the settle after it read it");

            let gate = Opens(world.queue.hold_submits());
            delivers(&world, "alpha", "a", "a.rs");
            watch.ended(an_end(&a.0));
            assert!(until(|| gate.0.waiting() == 1).await, "A's submit waits");
            world.engine().word_taken(&a);
            next().await;
            gate.0.open();
            settles_end(&watch).await;
            assert_eq!(counts()[0], before[0] + 3, "once more after it");
        });
    }

    /// The settling spec's scenario "One seat comes free": the one agent that
    /// the host has room for ends, and one of the two stages that wait for its
    /// seat starts, with no settle of either place.
    #[test]
    fn a_seat_that_comes_free_starts_one_stage() {
        use flume_conformance::engine::world::{launch, launched, World};
        use flume_seams::StageState;
        let world = two_kinds();
        world.host.set_bound(Some(1));
        let a = launched_place(&world, "alpha", "a", "code");
        let waits = ["b", "c"].map(|name| {
            let launch = launch("beta", name, Some("do it"));
            launched(&world.engine.launch(&launch)).expect("the launch");
            World::id("beta", name)
        });
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say.clone(), tasks.clone());
            let mut ends = begin(&watch, &say).await;
            pass(&watch).await;
            let none = BTreeSet::new();
            watch.next(&none).await.expect("what the places wait for");
            let count = |state| {
                let states = waits.iter().map(|id| world.stage_state(id, "one"));
                states.filter(|held| *held == Some(state)).count()
            };
            let settles = || waits.each_ref().map(|id| settled(&lines, id));
            assert_eq!(count(StageState::WaitingForRoom), 2, "both wait");
            let before = settles();
            let of_a = settled(&lines, &a);
            world
                .terminal
                .kill(&World::identity("alpha", "a", "code", 1));
            let end = tokio::time::timeout(WITHIN, ends.recv()).await;
            watch.ended(end.expect("the end heard").expect("the end"));
            settles_end(&watch).await;
            // The look settled no place where nothing was pending
            // (a-settle-reads-only-the-places-where-something-is-pending).
            assert_eq!(settled(&lines, &a), of_a + 1, "the end's own settle");
            let next = watch.next(&none).await.expect("what the places wait for");
            assert!(next.seats, "the seat that came free wakes the seats");
            watch.seat();
            assert!(until(|| count(StageState::Begun) == 1).await, "one starts");
            assert_eq!(count(StageState::WaitingForRoom), 1, "one still waits");
            assert_eq!(settles(), before, "no settle of a place that waits");
            // The start itself frees no room.
            let next = watch.next(&none).await.expect("what the places wait for");
            assert!(!next.seats, "nothing came free since");
        });
    }

    /// The settling spec's scenario "A message": one that is recorded wakes the
    /// queue of the messages once, and the clock for no place.
    #[test]
    fn a_delivery_that_moves_wakes_the_messages_once() {
        let world = two_kinds();
        let a = launched_place(&world, "alpha", "a", "code");
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            // Cores that share one reading of the deliveries, as flume
            // host's do.
            let watch = Watch::new(hosts_cores(&world), 60, say, tasks.clone());
            pass(&watch).await;
            let wakes = async || {
                let next = watch.next(&BTreeSet::new()).await;
                next.expect("what the host waits for").messages
            };
            // The look wakes them, and what a round of them records may once
            // more.
            assert!(wakes().await, "at the look");
            watch.messages();
            assert!(until(|| !watch.messages.held().0).await, "the round ends");
            wakes().await;
            assert!(!wakes().await, "nothing moved since");
            let before = settled(&lines, &a);
            delivered(&*world.drive, "fix--two/0a1b2c3d/stage/code/1/delivered");
            assert!(wakes().await, "the delivery wakes them");
            assert!(!wakes().await, "once");
            assert_eq!(settled(&lines, &a), before, "no place settles for it");
        });
    }

    /// While A's settle still runs, the next watch's settle passes A over
    /// and settles B again, and A's settle never runs twice at once.
    #[test]
    fn a_place_whose_settle_runs_is_passed_over() {
        use flume_seams::StageState;
        let world = two_kinds();
        let a = launched_place(&world, "alpha", "a", "code");
        let b = launched_place(&world, "beta", "b", "one");
        let gate = Opens(world.queue.hold_submits());
        delivers(&world, "alpha", "a", "a.rs");
        delivers(&world, "beta", "b", "b.rs");
        on_host(|tasks| async move {
            let watch = Watch::new(world_cores(&world), 60, quiet(), tasks.clone());
            assert!(watch_once(&watch).await, "the first watch's settle");
            assert!(until(|| at(&world, &b, "two", StageState::Begun)).await);
            assert!(until(|| gate.0.waiting() == 1).await, "A's submit waits");
            assert!(
                until(|| !watch.settlings.held().places.contains_key(&b)).await,
                "B's first settle did not end"
            );
            delivers(&world, "beta", "b", "b2.rs");
            world.host.advance(60);
            assert!(watch_once(&watch).await, "the second watch's settle");
            assert!(
                until(|| matches!(
                    world.stage_state(&b, "two"),
                    Some(StageState::Delivered | StageState::Finished)
                ))
                .await,
                "B's last stage was not read delivered: {:?}",
                world.stage_state(&b, "two")
            );
            assert_eq!(gate.0.waiting(), 1, "A's settle ran twice at once");
            gate.0.open();
            assert!(until(|| gate.0.passed() == 1).await);
            end(&tasks).await;
            assert_eq!(world.queue.log.count("submit"), 1, "A is submitted once");
            let _ = a;
        });
    }

    /// With the host's limit at one, B waits for A's settle, which holds
    /// the one place a settle may run.
    #[test]
    fn the_hosts_limit_holds_the_places_settled_at_once() {
        use flume_seams::StageState;
        let world = two_kinds();
        world.host.set_max_settles(1);
        let _a = launched_place(&world, "alpha", "a", "code");
        let gate = Opens(world.queue.hold_submits());
        delivers(&world, "alpha", "a", "a.rs");
        on_host(|tasks| async move {
            let watch = Watch::new(world_cores(&world), 60, quiet(), tasks.clone());
            assert!(watch_once(&watch).await, "the first watch's settle");
            assert!(until(|| gate.0.waiting() == 1).await, "A's submit waits");
            let b = {
                let world = world.clone();
                tasks
                    .core(move |_| launched_place(&world, "beta", "b", "one"))
                    .await
            };
            delivers(&world, "beta", "b", "b.rs");
            assert!(watch_once(&watch).await, "the second watch's settle");
            sleep(Duration::from_millis(500)).await;
            assert_eq!(
                world.stage_state(&b, "two"),
                Some(StageState::NotReached),
                "B settled while A held the host's one settle"
            );
            gate.0.open();
            assert!(
                until(|| at(&world, &b, "two", StageState::Begun)).await,
                "B's next stage did not start once A's settle ended: {:?}",
                world.stage_state(&b, "two")
            );
        });
    }

    /// Places of `kind`, each launched and settled by none since.
    fn launched_places(
        world: &flume_conformance::engine::world::World,
        kind: &str,
        count: usize,
    ) -> Vec<flume_seams::PlaceId> {
        use flume_conformance::engine::world::{launch, launched, World};
        let made = |at| {
            let name = format!("p{at}");
            launched(&world.engine.launch(&launch(kind, &name, Some("do it"))))
                .expect("the launch");
            World::id(kind, &name)
        };
        (0..count).map(made).collect()
    }

    /// Wakes each of `places` at once, waits for the end of their settles,
    /// and asserts that each settled once.
    async fn each_settles_once(
        watch: &Watch,
        lines: &Mutex<Vec<String>>,
        places: &[flume_seams::PlaceId],
    ) {
        for id in places {
            watch.wake(id, &flume_core::Stepped::default());
        }
        settles_end(watch).await;
        for id in places {
            assert_eq!(settled(lines, id), 1, "{id}: {:?}", lines.lock().unwrap());
        }
    }

    /// The lines that say flume host may open no more files.
    fn short_lines(lines: &Mutex<Vec<String>>) -> usize {
        let said = lines.lock().unwrap();
        let short = said
            .iter()
            .filter(|line| line.contains("open no more files"));
        short.count()
    }

    /// A host of more places than the files it may open settles each once,
    /// in lots that the limit allows, whatever its settings allow.
    #[test]
    fn a_start_opens_no_more_files_than_the_limit() {
        files::tests::under(64, "resident::tests::more_places_than_files");
    }

    #[test]
    #[ignore = "it needs a process of a low limit: a_start_opens_no_more_files_than_the_limit runs it"]
    fn more_places_than_files() {
        let world = two_kinds();
        let places = launched_places(&world, "beta", 100);
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let cores: Build = {
                let world = world.clone();
                // A settle's files, held for a while.
                Arc::new(move || {
                    let held = (0..12).map(|_| std::fs::File::open("/dev/null"));
                    let held: Result<Vec<_>, _> = held.collect();
                    let held = held.map_err(|error| error.to_string())?;
                    std::thread::sleep(Duration::from_millis(5));
                    drop(held);
                    Ok(world.engine())
                })
            };
            let watch =
                Watch::new(cores, 60, say, tasks.clone()).within(files::free, Arc::default());
            watch.settlings.at_once(100);
            each_settles_once(&watch, &lines, &places).await;
            assert_eq!(short_lines(&lines), 0, "{:?}", lines.lock().unwrap());
        });
    }

    /// A settle that finds no file free, in words or in a panic, is tried
    /// again, and the log says so once for them all.
    #[test]
    fn a_settle_that_finds_no_file_free_is_tried_again() {
        let world = two_kinds();
        let places = launched_places(&world, "beta", 3);
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let tries = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let cores: Build = {
                let world = world.clone();
                Arc::new(move || {
                    let short = std::io::Error::from_raw_os_error(libc::EMFILE);
                    match tries.fetch_add(1, std::sync::atomic::Ordering::SeqCst) {
                        0 | 2 => Err(format!("the configuration was not read: {short}")),
                        1 => panic!("a file was not opened: {short}"),
                        _ => Ok(world.engine()),
                    }
                })
            };
            let watch = Watch::new(cores, 60, say, tasks.clone());
            watch.settlings.at_once(3);
            each_settles_once(&watch, &lines, &places).await;
            assert_eq!(short_lines(&lines), 1, "{:?}", lines.lock().unwrap());
            assert_eq!(*watch.shortage.held(), 0, "none waits");
            assert!(watch.take_owed().is_empty(), "none is owed");
        });
    }

    /// With no file free, one place whose settle waits holds no other.
    #[test]
    fn a_slow_place_holds_no_other_where_files_are_few() {
        let world = two_kinds();
        let slow = launched_place(&world, "alpha", "a", "code");
        let places = launched_places(&world, "beta", 5);
        let gate = Opens(world.queue.hold_submits());
        delivers(&world, "alpha", "a", "a.rs");
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone())
                .within(|| 0, Arc::default());
            watch.settlings.at_once(8);
            watch.wake(&slow, &flume_core::Stepped::default());
            assert!(until(|| gate.0.waiting() == 1).await, "the submit waits");
            for id in &places {
                watch.wake(id, &flume_core::Stepped::default());
            }
            let every = || places.iter().all(|id| settled(&lines, id) == 1);
            assert!(until(every).await, "{:?}", lines.lock().unwrap());
            assert_eq!(settled(&lines, &slow), 0, "the slow one still waits");
            gate.0.open();
            settles_end(&watch).await;
        });
    }

    /// While A's settle runs, a caller's retry of B settles B at once.
    #[test]
    fn an_act_on_a_place_settles_it_while_another_places_settle_runs() {
        use flume_seams::StageState;
        let world = two_kinds();
        let _a = launched_place(&world, "alpha", "a", "code");
        let gate = Opens(world.queue.hold_submits());
        delivers(&world, "alpha", "a", "a.rs");
        on_host(|tasks| async move {
            let watch = Arc::new(Watch::new(world_cores(&world), 60, quiet(), tasks.clone()));
            {
                let watch = watch.clone();
                tasks.spawn(move |_| async move {
                    watch_once(&watch).await;
                });
            }
            assert!(until(|| gate.0.waiting() == 1).await, "A's submit waits");
            let b = {
                let world = world.clone();
                tasks
                    .core(move |_| launched_place(&world, "beta", "b", "one"))
                    .await
            };
            delivers(&world, "beta", "b", "b.rs");
            let retried = {
                let (world, b) = (world.clone(), b.clone());
                tokio::time::timeout(
                    WITHIN,
                    tasks.core(move |_| {
                        world
                            .engine()
                            .retry(&b, flume_core::Retry::Current, None, false)
                    }),
                )
                .await
            };
            assert!(retried.is_ok(), "the retry waited on A's settle");
            assert!(
                at(&world, &b, "one", StageState::Delivered)
                    || at(&world, &b, "one", StageState::Finished),
                "the retry did not settle B first: {:?}",
                world.held(&b).map(|held| held.stages)
            );
            assert_eq!(gate.0.waiting(), 1, "A's submit waits");
        });
    }

    /// Under flume host, a launch's readiness runs beside the task of its
    /// place: the launch answers while its readiness waits, the place
    /// still being made, and that readiness's end starts its first stage
    /// (a-readiness-runs-beside-its-places-task).
    #[test]
    fn a_launchs_readiness_runs_beside_its_places_task() {
        use flume_conformance::engine::world::{launch, World};
        use flume_seams::{Phase, StageState};
        let world = two_kinds();
        let gate = Opens(world.place.hold_readiness());
        on_host(|tasks| async move {
            let cores = besides(world_cores(&world), &tasks, quiet(), Arc::default());
            let launched = tokio::time::timeout(
                WITHIN,
                tasks.core(move |_| {
                    cores().map(|core| core.launch(&launch("beta", "b", Some("do it"))))
                }),
            )
            .await;
            assert!(
                matches!(launched, Ok(Ok(flume_core::Answer::Launched { .. }))),
                "the launch waited on its readiness: {launched:?}"
            );
            let b = World::id("beta", "b");
            assert!(until(|| gate.0.waiting() == 1).await, "the readiness waits");
            assert!(
                matches!(
                    world.held(&b).map(|held| held.phase),
                    Some(Phase::Making { .. })
                ),
                "{:?}",
                world.held(&b).map(|held| held.phase)
            );
            gate.0.open();
            assert!(
                until(|| at(&world, &b, "one", StageState::Begun)).await,
                "the readiness's end started no stage: {:?}",
                world.stage_state(&b, "one")
            );
            // The conclusion writes the place live after its stage's start,
            // in a write of its own.
            assert!(
                until(|| world.held(&b).map(|held| held.phase) == Some(Phase::Live)).await,
                "the readiness's end left the place not live: {:?}",
                world.held(&b).map(|held| held.phase)
            );
        });
    }

    /// The second repository of a test of two.
    const OTHER: &str = "/other";

    /// Declares in `world`'s `repository` the kind `train`, whose places
    /// are base places, and `mend`, the kind of its fixes, one code stage
    /// that lands.
    fn declares_trains(world: &flume_conformance::engine::world::World, repository: &str) {
        use flume_conformance::engine::world::{kind, stage};
        use flume_seams::{Deliverable, Kind};
        let train = Kind {
            fix: Some("mend".into()),
            ..kind("train", true, vec![])
        };
        let code = stage("code", Some(Deliverable::Commits), "{{brief}}");
        world
            .kinds
            .set_kinds(repository, vec![train, kind("mend", true, vec![code])]);
    }

    /// The base place `train--<name>` of `repository` launched on main.
    fn a_train(
        world: &flume_conformance::engine::world::World,
        repository: &str,
        name: &str,
    ) -> flume_seams::PlaceId {
        use flume_conformance::engine::world::{launch, launched};
        let launch = flume_seams::Launch {
            repository: repository.into(),
            ..launch("train", name, None)
        };
        launched(&world.engine.launch(&launch))
            .expect("the base place's launch")
            .place
    }

    /// Work on the branch of `train--<train>` of `repository`: the place
    /// `mend--<name>`, its code begun.
    fn works_on(
        world: &flume_conformance::engine::world::World,
        repository: &str,
        train: &str,
        name: &str,
    ) -> flume_seams::PlaceId {
        use flume_conformance::engine::world::{launch, launched};
        let launch = flume_seams::Launch {
            repository: repository.into(),
            base: format!("train/{train}"),
            ..launch("mend", name, Some("do it"))
        };
        let id = launched(&world.engine.launch(&launch))
            .expect("the work's launch")
            .place;
        world.settle(&id);
        id
    }

    /// Two repositories with one base place each, `train--spring` and
    /// `train--summer`, and work on both branches where `busy`, all a minute
    /// ago.
    fn two_trains(
        busy: bool,
    ) -> (
        Arc<flume_conformance::engine::world::World>,
        flume_seams::PlaceId,
        flume_seams::PlaceId,
    ) {
        use flume_conformance::engine::world::{World, REPOSITORY};
        let world = World::new();
        world.git.init(OTHER, "main");
        world.kinds.set_binding(
            OTHER,
            flume_seams::Binding {
                place: Some("trees".into()),
                change: Some("plans".into()),
                merge_queue: Some("queue".into()),
                claims: None,
            },
        );
        for repository in [REPOSITORY, OTHER] {
            declares_trains(&world, repository);
        }
        let spring = a_train(&world, REPOSITORY, "spring");
        let summer = a_train(&world, OTHER, "summer");
        if busy {
            works_on(&world, REPOSITORY, "spring", "one");
            works_on(&world, OTHER, "summer", "two");
        }
        world.host.advance(60);
        (Arc::new(world), spring, summer)
    }

    /// How many settles of `id` in its own task `lines` says ended.
    fn settled(lines: &Mutex<Vec<String>>, id: &flume_seams::PlaceId) -> usize {
        let line = format!("settled {id} in its own task");
        let said = lines.lock().unwrap();
        said.iter().filter(|said| **said == line).count()
    }

    /// Waits for the end of each settle that `watch` began.
    async fn settles_end(watch: &Watch) {
        assert!(
            until(|| watch.settlings.held().places.is_empty()).await,
            "a settle that began did not end"
        );
    }

    /// One look of `watch` over the host, and the end of each settle of a
    /// place whose time came.
    async fn pass(watch: &Watch) {
        tokio::time::timeout(WITHIN, watch.settle())
            .await
            .expect("the look ends")
            .expect("the look is asked");
        watch.ring().await;
        settles_end(watch).await;
    }

    /// `watch` hears that `branch` of `repository` moved, waiting for no
    /// settle that it begins.
    async fn hears(watch: &Watch, repository: &str, branch: &str) {
        let changes = branches(&[(repository, branch)]);
        tokio::time::timeout(WITHIN, watch.heard(&changes))
            .await
            .expect("the change is taken")
            .expect("its places are found");
    }

    /// A change heard in one repository settles that one's base place and
    /// not the other's, work standing on both branches.
    #[test]
    fn a_change_in_one_repository_settles_no_base_place_of_another() {
        use flume_conformance::engine::world::REPOSITORY;
        let (world, spring, summer) = two_trains(true);
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            pass(&watch).await;
            assert_eq!(
                (settled(&lines, &spring), settled(&lines, &summer)),
                (1, 1),
                "each base place settles at the start"
            );
            hears(&watch, REPOSITORY, "main").await;
            settles_end(&watch).await;
            assert_eq!(
                (settled(&lines, &spring), settled(&lines, &summer)),
                (2, 1),
                "the change is in train--spring's repository alone"
            );
        });
    }

    /// The settling spec's scenario "One decided branch": of five places,
    /// the merge queue decides an entry that lands on `train/spring`, and
    /// only the places on that branch settle, the base place that has it and
    /// the place whose entry it is.
    #[test]
    fn one_decided_branch_settles_the_places_on_it() {
        use flume_conformance::engine::world::{World, REPOSITORY};
        use flume_fakes::Plan;
        let (world, spring, summer) = two_trains(true);
        let one = World::id("mend", "one");
        let working = works_on(&world, REPOSITORY, "spring", "three");
        world.queue.plan_submits(vec![Plan::Hold]);
        delivers(&world, "mend", "one", "one.rs");
        world.settle(&one);
        let entry = world.held(&one).expect("mend--one").submission.id;
        let entry = entry.expect("its entry in the merge queue");
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            let counts = || [&spring, &one, &working, &summer].map(|id| settled(&lines, id));
            hears(&watch, REPOSITORY, "bolt/other").await;
            settles_end(&watch).await;
            assert_eq!(counts(), [0; 4], "a branch that no place is on");
            world.queue.decide_entry(REPOSITORY, &entry, Plan::Land);
            hears(&watch, REPOSITORY, "train/spring").await;
            settles_end(&watch).await;
            assert_eq!(counts(), [1, 1, 0, 0], "the places on the branch alone");
            let landed = world.held(&one).map(|held| held.phase);
            assert_ne!(
                landed,
                Some(flume_seams::Phase::Live),
                "it read its landing"
            );
        });
    }

    /// The names of places, of a repository and of the host that a settle, a
    /// change heard in the merge queue and a pass of the watch tell of.
    #[test]
    fn a_settle_and_a_heard_change_name_their_places() {
        use flume_conformance::engine::world::REPOSITORY;
        let (world, spring, summer) = two_trains(true);
        on_host(|tasks| async move {
            let changes = Changes::default();
            let watch = Watch::new(world_cores(&world), 60, quiet(), tasks.clone())
                .telling(changes.clone());
            pass(&watch).await;
            let settled = |place: &flume_seams::PlaceId| Named::Settled(place.0.clone());
            let named = changes.since(0);
            assert!(
                named.contains(&settled(&spring)) && named.contains(&settled(&summer)),
                "{named:?}"
            );
            // One place's settle names that place alone.
            let changes = Changes::default();
            let watch = watch.telling(changes.clone());
            hears(&watch, REPOSITORY, "main").await;
            settles_end(&watch).await;
            let named = changes.since(0);
            assert!(named.contains(&settled(&spring)), "{named:?}");
            assert!(!named.contains(&settled(&summer)), "{named:?}");

            // A change heard names its repository, and of the places there
            // the one that its merge queue can move.
            let changes = Changes::default();
            Heard::telling(changes.clone()).change(REPOSITORY, "main");
            let named = changes.since(0);
            assert_eq!(
                named,
                BTreeSet::from([Named::Repository(REPOSITORY.into())])
            );
            let asked = flume_core::PartsAsked {
                places: flume_core::PlacesAsked::Every,
                ..flume_core::PartsAsked::default()
            };
            let parts = world.engine().read_parts(&Default::default(), &asked);
            let moved = crate::kept_status::places_named(&parts, &named);
            let moved: Vec<_> = moved
                .iter()
                .filter_map(|id| parts.places[id].place())
                .collect();
            assert_eq!(moved, vec![&spring]);

            // A merge queue that goes away, and one that is back, name the host
            // once each, and a further try that reaches nothing names nothing.
            let changes = Changes::default();
            let watch = watch.telling(changes.clone());
            for (reached, tells) in [(true, false), (false, true), (false, false), (true, true)] {
                let before = changes.mark();
                watch.hears_none(reached).await;
                let expected = tells.then_some(Named::Host);
                let named = changes.since(before);
                assert_eq!(named, expected.into_iter().collect(), "reached {reached}");
            }

            // A pass names the host, and no place of its own.
            let changes = Changes::default();
            let (told, passes) = (changes.clone(), tasks.scope());
            let ran = passes.clone();
            passes.spawn(move |_| async move {
                let settles = Counted::new(&[]);
                let ends = begin(&settles, &quiet()).await;
                run(
                    &settles,
                    Driven::default(),
                    MINUTE,
                    told,
                    ends,
                    &ran,
                    quiet(),
                )
                .await;
            });
            assert!(until(|| !changes.since(0).is_empty()).await, "the pass");
            assert_eq!(changes.since(0), BTreeSet::from([Named::Host]));
            passes.token().cancel();
        });
    }

    /// The scenario "Rounds closer than a minute".
    #[test]
    fn every_part_is_read_once_a_minute_whatever_the_rounds() {
        use crate::kept_status::tests::Counting;
        use crate::kept_status::Keeper;
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let world = Arc::new(flume_conformance::engine::world::World::new());
            let changes = Changes::default();
            let reads = Arc::new(Counting::over(&world, &changes, kit.tasks()));
            let keeper = Arc::new(Keeper::new(changes.clone()));
            let (settles, queue) = (Counted::new(&["/repository"]), Driven::default());
            let tasks = kit.tasks().scope();
            {
                let (keeper, reads) = (keeper.clone(), reads.clone());
                tasks.spawn(move |stop| async move { keeper.rounds_until(&*reads, &stop).await });
                let (settles, queue, ran) = (settles.clone(), queue.clone(), tasks.clone());
                tasks.spawn(move |_| async move {
                    let ends = begin(&settles, &quiet()).await;
                    run(&settles, queue, MINUTE, changes, ends, &ran, quiet()).await;
                });
            }
            let began = Instant::now();
            for _ in 0..10 {
                sleep(Duration::from_secs(5)).await;
                queue.hear();
            }
            sleep_until(began + MINUTE - Duration::from_secs(1)).await;
            assert_eq!(settles.count(), 1, "the one at the start");
            assert!(!settles.told().is_empty(), "the changes heard");
            assert_eq!(reads.of_every_part(), 1, "within the minute");
            sleep_until(began + MINUTE + Duration::from_secs(1)).await;
            queue.hear();
            sleep(Duration::from_secs(5)).await;
            assert_eq!(reads.of_every_part(), 2, "the pass at the minute");
            end(&tasks).await;
        });
    }

    /// The scenario "A word that was missed".
    #[test]
    fn a_missed_word_mends_within_the_minute() {
        use crate::kept_status::tests::{binding_at, NAMED};
        use crate::served::tests::{client, line};
        use flume_conformance::engine::world::{launch, launched, World};
        use weir_resident::kit::{self, Setup};
        kit::run(Setup::default(), |kit| async move {
            let world = Arc::new(World::new());
            let one = launched(&world.engine.launch(&launch("fix", "one", Some("x"))));
            let one = one.expect("the launch").place;
            world.git.init(NAMED, "main");
            let old = binding_at(&world, NAMED);
            let opened = Arc::new(Opened::default());
            let changes = opened.changes().clone();
            let (asks, _led) = mpsc::unbounded_channel();
            let tasks = kit.tasks().scope();
            let reads = crate::served::CoreReads::with_store(
                world_cores(&world),
                tasks.clone(),
                asks,
                opened,
            );
            let socket = kit.state().join("host.sock");
            let listener = crate::served::bind(&socket).expect("the socket");
            let records = Arc::new(flume_fakes::FakeDriveStore::default());
            let (holder, _) = crate::host::repositories::Repositories::over(records);
            let (serving, told) = (tasks.clone(), changes.clone());
            tasks.spawn(move |_| async move {
                let (reads, holder) = (Arc::new(reads), Arc::new(holder));
                crate::served::serve(listener, reads, holder, told, &serving, quiet()).await;
            });
            let queue = Driven::default();
            let (hears, ran) = (queue.clone(), tasks.clone());
            tasks.spawn(move |_| async move {
                let settles = Counted::new(&["/elsewhere"]);
                let ends = begin(&settles, &quiet()).await;
                run(&settles, hears, MINUTE, changes, ends, &ran, quiet()).await;
            });
            let ask = serde_json::json!({"ask": "subscribe", "repositories": [NAMED]});
            let mut lines = client(&socket, &ask.to_string()).await;
            line(&mut lines).await.expect("its hello");
            let shown = |document: &serde_json::Value| {
                let status = &document["document"]["status"];
                (
                    status["places"][0]["priority"].as_i64(),
                    status["repositories"][0]["binding"]["read"]["revision"]
                        .as_str()
                        .map(str::to_string),
                )
            };
            let first = line(&mut lines).await.expect("the first document");
            assert_eq!(shown(&first), (Some(0), Some(old.to_string())));

            // Neither change is told of.
            let changing = world.clone();
            let place = one.clone();
            let priority = kit
                .tasks()
                .core(move |_| changing.engine.priority(&place, 5));
            assert_eq!(priority.await.refusal(), None);
            world.git.commit(NAMED, "main", &["a.rs"]);
            let new = binding_at(&world, NAMED);
            assert_ne!(old, new);
            // A pass within the minute reads neither.
            sleep(Duration::from_secs(20)).await;
            queue.hear_in("/elsewhere", "main");
            let early = tokio::time::timeout(Duration::from_secs(20), line(&mut lines)).await;
            assert!(early.is_err(), "before the minute's round: {early:?}");
            let mended = tokio::time::timeout(MINUTE, line(&mut lines)).await;
            let mended = mended.expect("the round's document").expect("a document");
            assert_eq!(shown(&mended), (Some(5), Some(new.to_string())));
            end(&tasks).await;
        });
    }

    /// The settling spec's scenario "A minute with no event": of the places
    /// of a host whose merge queue is heard, a minute settles only the one
    /// that has an agent at work, and reads the history of no other.
    #[test]
    fn a_minute_with_no_event_settles_no_place_with_no_agent_at_work() {
        use flume_conformance::engine::world::{World, REPOSITORY};
        use flume_fakes::Plan;
        let (world, spring, summer) = two_trains(true);
        let in_queue = World::id("mend", "one");
        world.queue.plan_submits(vec![Plan::Hold]);
        delivers(&world, "mend", "one", "one.rs");
        world.settle(&in_queue);
        let asks = works_on(&world, REPOSITORY, "spring", "asks");
        world
            .terminal
            .kill(&World::identity("mend", "asks", "code", 1));
        world.settle(&asks);
        let works = works_on(&world, REPOSITORY, "spring", "works");
        // Work whose place was dropped and is tidied.
        let gone = works_on(&world, OTHER, "summer", "three");
        assert!(world.engine().drop_place(&gone, true).refusal().is_none());
        let still = [&spring, &summer, &in_queue, &asks];
        world.host.advance(1);
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            pass(&watch).await;
            let mut first = QueueChanges::default();
            first.whole(REPOSITORY);
            first.whole(OTHER);
            watch.heard(&first).await.expect("the first readings");
            settles_end(&watch).await;
            pass(&watch).await;
            let counts = || still.map(|id| settled(&lines, id));
            let (before, worked) = (counts(), settled(&lines, &works));
            // No one took the end of the agent killed above.
            world.host.logged.clear();
            for minute in 1..=3 {
                world.drive.log.clear();
                world.host.advance(60);
                pass(&watch).await;
                assert_eq!(counts(), before, "minute {minute}");
                assert_eq!(settled(&lines, &works), worked + minute, "at work");
                let read = world.drive.log.of("events_of");
                for id in still {
                    let history = world.held(id).and_then(|held| held.trace);
                    let history = format!("events_of {}", history.expect("its trace").trace);
                    assert!(!read.contains(&history), "{id} in minute {minute}");
                }
                assert_eq!(faults(&world), Vec::<String>::new(), "minute {minute}");
            }
        });
    }

    /// The place `mend--<name>` on `base` of the first repository, its landing
    /// held by its merge queue, so it waits on its caller.
    fn a_held_landing(
        world: &flume_conformance::engine::world::World,
        base: &str,
        name: &str,
    ) -> flume_seams::PlaceId {
        use flume_conformance::engine::world::{launch, launched, REPOSITORY};
        world.queue.moves_on_its_own();
        world.queue.plan_submits(vec![flume_fakes::Plan::Held {
            words: "push declined".into(),
            recorded: true,
        }]);
        let launch = flume_seams::Launch {
            base: base.into(),
            ..launch("mend", name, Some("do it"))
        };
        let id = launched(&world.engine.launch(&launch)).expect("its launch");
        let id = id.place;
        world.settle(&id);
        delivers(world, "mend", name, &format!("{name}.rs"));
        world.settle(&id);
        world.queue.run_round(REPOSITORY, base);
        world.settle(&id);
        let held = world.held(&id).expect("the place");
        assert!(held.submission.landing_refused, "{:?}", held.submission);
        id
    }

    /// `watch` hears the first reading of each of `repositories`, and settles
    /// what that wakes.
    async fn hears_first(watch: &Watch, repositories: &[&str]) {
        let mut first = QueueChanges::default();
        for repository in repositories {
            first.whole(repository);
        }
        watch.heard(&first).await.expect("the first readings");
        settles_end(watch).await;
    }

    /// The settling spec's scenario "Many places that wait".
    #[test]
    fn a_quiet_minute_settles_none_of_many_places_that_wait() {
        use flume_conformance::engine::world::{World, REPOSITORY};
        let world = Arc::new(World::new());
        declares_trains(&world, REPOSITORY);
        for number in 0..26 {
            a_held_landing(&world, "main", &format!("held-{number}"));
        }
        for number in 0..96 {
            a_train(&world, REPOSITORY, &format!("base-{number}"));
        }
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            pass(&watch).await;
            hears_first(&watch, &[REPOSITORY]).await;
            let settles = || {
                let said = lines.lock().unwrap();
                said.iter()
                    .filter(|line| line.starts_with("settled "))
                    .count()
            };
            let before = settles();
            assert!(before >= 26 + 96, "each settles at the start: {before}");
            world.history.log.clear();
            world.host.advance(60);
            pass(&watch).await;
            assert_eq!(settles(), before, "a minute in which nothing moves");
            let read = world.history.log.of("refs_held");
            assert_eq!(
                read,
                vec![format!("refs_held {REPOSITORY}")],
                "one read of the repository"
            );
        });
    }

    /// The settling spec's scenarios "Five minutes of a kept place" and "A
    /// kept place whose tidy is asked".
    #[test]
    fn a_kept_places_settle_each_minute_ends_at_its_first_step() {
        use flume_conformance::engine::world::REPOSITORY;
        use flume_seams::{Holds, Kept, Phase};
        let (world, spring, _) = two_trains(true);
        let holds = |file: &str| Holds {
            untracked: vec![file.into()],
            ..Holds::default()
        };
        let kept = ["emptied", "asked"].map(|name| {
            let id = works_on(&world, REPOSITORY, "spring", name);
            let location = world.held(&id).expect("the work").place.location;
            world.place.set_holds(&location, holds("scratch.txt"));
            let dropped = world.engine().drop_place(&id, true);
            assert!(dropped.refusal().is_none(), "{dropped:?}");
            world.settle(&id);
            (id, location)
        });
        let of = world.clone();
        let keeps = move |id: &flume_seams::PlaceId, file: &str| {
            let phase = of.held(id).expect("the kept place").phase;
            assert!(
                matches!(&phase, Phase::Over { kept: Some(Kept::Holds { holds }), .. }
                    if holds.untracked == [file]),
                "{phase:?}"
            );
        };
        for (id, _) in &kept {
            keeps(id, "scratch.txt");
        }
        let works = works_on(&world, REPOSITORY, "spring", "works");
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            pass(&watch).await;
            hears_first(&watch, &[REPOSITORY, OTHER]).await;
            let reads = |location: &str| {
                let read = world.place.log.of("read");
                let of_it = format!("read {location}");
                read.iter().filter(|line| **line == of_it).count()
            };
            // Each settle that went past its first step says so.
            let settles = |id| settled(&lines, id);
            world.place.log.clear();
            let before = (settles(&works), settles(&spring));
            for minute in 1..=5 {
                // The host looks, and other places settle, within the minute.
                for _ in 0..3 {
                    world.host.advance(20);
                    hears(&watch, REPOSITORY, "train/spring").await;
                    settles_end(&watch).await;
                    pass(&watch).await;
                }
                for (id, location) in &kept {
                    assert_eq!(reads(location), minute, "{id} in minute {minute}");
                    assert_eq!(settles(id), 0, "{id} in minute {minute}");
                }
            }
            assert!(settles(&works) >= before.0 + 5, "the place at work");
            assert!(settles(&spring) >= before.1 + 15, "the base place");

            // What keeps it is another file now, and its state names that one.
            let [(emptied, folder), (asked, other)] = &kept;
            world.place.set_holds(folder, holds("notes.txt"));
            world.host.advance(60);
            pass(&watch).await;
            keeps(emptied, "notes.txt");
            assert_eq!(settles(emptied), 0, "it holds a file still");

            world.place.set_holds(folder, Holds::default());
            world.place.set_holds(other, Holds::default());
            let tidied = world.engine().tidy(Some(asked));
            assert!(tidied.refusal().is_none(), "{tidied:?}");
            assert!(!world.place.exists(other), "at once, as its tidy is asked");
            assert!(world.place.exists(folder), "until its minute's settle");
            world.host.advance(60);
            pass(&watch).await;
            assert_eq!(settles(emptied), 1, "it goes on to the tidy");
            assert!(!world.place.exists(folder), "gone within the minute");
        });
    }

    /// The settling spec's scenario "A held landing goes on".
    #[test]
    fn a_held_landing_that_goes_on_settles_its_place_at_once() {
        use flume_conformance::engine::world::REPOSITORY;
        let (world, _, summer) = two_trains(false);
        let held = a_held_landing(&world, "train/spring", "held");
        let other = a_held_landing(&world, "main", "other");
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            pass(&watch).await;
            hears_first(&watch, &[REPOSITORY, OTHER]).await;
            let counts = || [&held, &other, &summer].map(|id| settled(&lines, id));
            let before = counts();
            world
                .queue
                .push_again(REPOSITORY, "mend/held")
                .expect("its held landing");
            hears(&watch, REPOSITORY, "train/spring").await;
            settles_end(&watch).await;
            assert_eq!(counts(), [before[0] + 1, before[1], before[2]]);
            let phase = world.held(&held).map(|held| held.phase);
            assert_ne!(phase, Some(flume_seams::Phase::Live), "it read its landing");
        });
    }

    /// The settling spec's scenarios "A base moved by hand" and "A base moved
    /// with its merge queue's word".
    #[test]
    fn a_base_moved_by_hand_settles_its_base_place_within_the_minute() {
        use flume_conformance::engine::world::REPOSITORY;
        let (world, spring, summer) = two_trains(false);
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            pass(&watch).await;
            hears_first(&watch, &[REPOSITORY, OTHER]).await;
            let counts = || [&spring, &summer].map(|id| settled(&lines, id));
            assert_eq!(counts(), [2, 2], "at the start");
            for (branch, settles) in [("main", 3), ("train/spring", 4)] {
                world.commit(branch, &["by-hand.rs"]);
                world.host.advance(30);
                pass(&watch).await;
                assert_eq!(counts(), [settles, 2], "{branch} moved with no word");
                pass(&watch).await;
                assert_eq!(counts(), [settles, 2], "{branch} stands where it did");
            }
            let fetched = world.commit("elsewhere", &["fetched.rs"]);
            world.git.set_origin(REPOSITORY, "main", &fetched);
            pass(&watch).await;
            assert_eq!(counts(), [5, 2], "the copy of origin's main moved");

            world.commit("main", &["landed.rs"]);
            hears(&watch, REPOSITORY, "main").await;
            settles_end(&watch).await;
            assert_eq!(counts(), [6, 2], "at once, by the word");
            pass(&watch).await;
            assert_eq!(counts(), [6, 2], "the look settles it no second time");
        });
    }

    /// The settling spec's scenario "A restart in between": what moved while
    /// flume host did not run is read as it starts, its memory empty.
    #[test]
    fn a_restart_loses_no_base_moved_by_hand_and_no_held_landing() {
        use flume_conformance::engine::world::REPOSITORY;
        let (world, spring, _) = two_trains(false);
        let held = a_held_landing(&world, "main", "held");
        on_host(|tasks| async move {
            let before = Watch::new(world_cores(&world), 60, quiet(), tasks.clone());
            pass(&before).await;
            hears_first(&before, &[REPOSITORY, OTHER]).await;
            drop(before);
            world.commit("main", &["by-hand.rs"]);
            world
                .queue
                .push_again(REPOSITORY, "mend/held")
                .expect("its held landing");

            let states = Arc::new(flume_core::HeldStates::default());
            let anew = world.clone();
            let cores: Build = Arc::new(move || Ok(anew.engine().with_held_states(states.clone())));
            let (say, lines) = kept_lines();
            let watch = Watch::new(cores, 60, say, tasks.clone());
            pass(&watch).await;
            assert_eq!(settled(&lines, &spring), 1, "the base place");
            assert_eq!(settled(&lines, &held), 1, "the held landing");
            let phase = world.held(&held).map(|held| held.phase);
            assert_ne!(phase, Some(flume_seams::Phase::Live), "it read its landing");
        });
    }

    /// The faults of flume's own that the looks over `world` said.
    fn faults(world: &flume_conformance::engine::world::World) -> Vec<String> {
        let logged = world.host.logged.calls().into_iter();
        logged
            .filter(|line| line.contains("a fault of flume's own"))
            .collect()
    }

    /// The settling spec's scenario "An exit that nobody announced": the watch
    /// on an agent hears its exit where nobody takes it. The clock settles the
    /// place within the minute, and the look after it says the fault once.
    #[test]
    fn the_net_says_an_exit_that_nobody_announced() {
        use flume_conformance::engine::world::World;
        let world = two_kinds();
        let a = launched_place(&world, "alpha", "a", "code");
        on_host(|tasks| async move {
            // No one takes the ends, as [`begin`] did not run.
            let watch = Watch::new(world_cores(&world), 60, quiet(), tasks.clone());
            pass(&watch).await;
            assert_eq!(faults(&world), Vec::<String>::new(), "at the start");
            let agent = World::identity("alpha", "a", "code", 1);
            world.terminal.kill(&agent);
            for _ in 0..3 {
                world.host.advance(60);
                pass(&watch).await;
            }
            let said = faults(&world);
            assert_eq!(said.len(), 1, "{said:?}");
            assert!(
                said[0].contains(&a.0) && said[0].contains(&agent.to_string()),
                "{said:?}"
            );
        });
    }

    /// The settling spec's scenario "A ring that did not come".
    #[test]
    fn the_net_says_a_time_that_the_clock_did_not_ring_for() {
        let world = two_kinds();
        let a = launched_place(&world, "alpha", "a", "code");
        on_host(|tasks| async move {
            let watch = Watch::new(world_cores(&world), 60, quiet(), tasks.clone());
            pass(&watch).await;
            let next = watch.next(&BTreeSet::new()).await;
            assert!(next.expect("its time").rings.is_some(), "an agent at work");
            world.host.advance(60);
            watch.settle().await.expect("the look");
            assert_eq!(faults(&world), Vec::<String>::new(), "it is due now");
            let next = watch.next(&BTreeSet::new()).await;
            assert_eq!(next.expect("its time").rings, Some(Duration::ZERO));
            world.host.advance(120);
            watch.settle().await.expect("the look");
            let said = faults(&world);
            assert!(
                said.len() == 1 && said[0].contains(&a.0) && said[0].contains("did not ring"),
                "{said:?}"
            );
        });
    }

    /// The settling spec's scenario "A computer that slept": two places at
    /// work were due while it slept, and the look says one line of the sleep
    /// and no fault. A ring missed while it was awake is a fault as before.
    #[test]
    fn a_sleep_is_said_in_one_line_and_no_late_ring_is_a_fault() {
        let world = two_kinds();
        launched_place(&world, "alpha", "a", "code");
        launched_place(&world, "beta", "b", "one");
        on_host(|tasks| async move {
            let watch = Watch::new(world_cores(&world), 60, quiet(), tasks.clone());
            let slept = || {
                let logged = world.host.logged.calls().into_iter();
                let said = logged.filter(|line| line.contains("this computer slept"));
                said.collect::<Vec<_>>()
            };
            pass(&watch).await;
            watch.next(&BTreeSet::new()).await.expect("their times");
            world.host.advance(60);
            world.host.sleeps(3600);
            watch.settle().await.expect("the look");
            assert_eq!(faults(&world), Vec::<String>::new(), "due while it slept");
            let said = slept();
            assert!(
                said.len() == 1 && said[0].contains("3600 seconds"),
                "{said:?}"
            );
            let next = watch.next(&BTreeSet::new()).await;
            assert_eq!(next.expect("their times").rings, Some(Duration::ZERO));
            world.host.advance(120);
            watch.settle().await.expect("the look");
            assert_eq!(faults(&world).len(), 2, "{:?}", faults(&world));
            assert_eq!(slept().len(), 1, "one line for one sleep");
        });
    }

    /// A place whose stage `draft` waits on the person's round of `a@1`.
    fn waits_on_a_round() -> (
        Arc<flume_conformance::engine::world::World>,
        flume_seams::PlaceId,
    ) {
        use flume_conformance::engine::{proposing_stages, world::World};
        let world = World::new();
        let id = proposing_stages::drafting(&world, false).expect("draft begun");
        let waiting = flume_fakes::FakeClaimStore::waiting(&["a@1"]);
        proposing_stages::delivered_draft(&world, &id, waiting).expect("draft waits");
        (Arc::new(world), id)
    }

    /// A folder of its own for the store of the test `name`, and the log in it.
    fn claims_log(name: &str) -> (PathBuf, PathBuf) {
        let folder =
            std::env::temp_dir().join(format!("flume-claims-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("the store's folder");
        let log = folder.join("eventlog.db");
        std::fs::write(&log, "1").expect("the store's log");
        (folder, log)
    }

    /// The proposing-stages spec's scenario "An answer wakes its stage": while
    /// its store is heard, a round that goes on is read at no minute; the
    /// person's answer writes the store's log, whose event wakes the place with
    /// no look and no ring.
    #[test]
    fn an_answer_in_the_claim_store_wakes_the_stage_that_waits_on_it() {
        use flume_seams::StageState;
        let (world, id) = waits_on_a_round();
        // The settles before flume host started told nobody of draft's exit.
        world.restart();
        let (folder, log) = claims_log("wakes");
        world
            .claim_store
            .keeps_in(flume_core::drive::LOCAL_DRIVE, std::slice::from_ref(&log));
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            pass(&watch).await;
            watch.next(&BTreeSet::new()).await.expect("its store heard");
            settles_end(&watch).await;
            let reads = || world.claim_store.log.count("round");
            let (settles, read) = (settled(&lines, &id), reads());
            for minute in 1..=3 {
                world.host.advance(60);
                pass(&watch).await;
                watch
                    .next(&BTreeSet::new())
                    .await
                    .expect("what it waits for");
                settles_end(&watch).await;
                assert_eq!(settled(&lines, &id), settles, "minute {minute}");
                assert_eq!(reads(), read, "the reads of its round, minute {minute}");
            }
            assert_eq!(faults(&world), Vec::<String>::new());
            let at = flume_seams::Host::now(&*world.host);
            let accepted = flume_fakes::FakeClaimStore::accepted("ada", 12, at, &["a@1"]);
            world.answers(&id, accepted);
            std::fs::write(&log, "12").expect("the entry");
            let woken = async {
                while !self::at(&world, &id, "draft", StageState::Delivered) {
                    watch.moved().await;
                    watch
                        .next(&BTreeSet::new())
                        .await
                        .expect("what it waits for");
                }
            };
            let woken = tokio::time::timeout(WITHIN, woken).await;
            assert!(woken.is_ok(), "{:?}", world.stage_state(&id, "draft"));
            settles_end(&watch).await;
        });
        let _ = std::fs::remove_dir_all(folder);
    }

    /// The proposing-stages spec's scenario "A store that nobody hears": a round
    /// is read each minute while its store names no file, and while its last
    /// read did not run.
    #[test]
    fn a_round_that_nothing_tells_of_is_read_each_minute() {
        let (world, id) = waits_on_a_round();
        let (folder, log) = claims_log("unheard");
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            let minute = || async {
                world.host.advance(60);
                pass(&watch).await;
                watch
                    .next(&BTreeSet::new())
                    .await
                    .expect("what it waits for");
                settles_end(&watch).await;
                settled(&lines, &id)
            };
            let first = minute().await;
            assert_eq!(minute().await, first + 1, "its store names no file");
            let files = std::slice::from_ref(&log);
            world
                .claim_store
                .keeps_in(flume_core::drive::LOCAL_DRIVE, files);
            world
                .claim_store
                .cannot_read(Some("the store cannot be opened"));
            // Heard from now on, so it is read once more at once.
            assert_eq!(minute().await, first + 3);
            assert_eq!(minute().await, first + 4, "its read did not run");
            world.claim_store.cannot_read(None);
            assert_eq!(minute().await, first + 5, "its read runs again");
            assert_eq!(minute().await, first + 5, "it waits for its store");
        });
        let _ = std::fs::remove_dir_all(folder);
    }

    /// The settling spec's scenario "A place's own time": a base place whose
    /// merge queue is heard is settled as it stalls, at that second and not
    /// before, and one that nobody hears each minute.
    #[test]
    fn the_clock_rings_for_the_place_whose_time_comes() {
        use flume_conformance::engine::world::REPOSITORY;
        let (world, spring, summer) = two_trains(false);
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            pass(&watch).await;
            let mut first = QueueChanges::default();
            first.whole(REPOSITORY);
            watch.heard(&first).await.expect("the first reading");
            settles_end(&watch).await;
            let counts = || [&spring, &summer].map(|id| settled(&lines, id));
            assert_eq!(counts(), [2, 1], "once each, and the reading's own");
            // Both were launched a minute before the look.
            for minute in 1..=3 {
                world.host.advance(60);
                pass(&watch).await;
                assert_eq!(counts(), [2, 1 + minute], "minute {minute}");
            }
            world.host.advance(59);
            pass(&watch).await;
            assert_eq!(counts(), [2, 4], "a second before its five minutes");
            world.host.advance(1);
            pass(&watch).await;
            assert_eq!(counts(), [3, 5], "as it stalls");
            let ends = world.held(&spring).expect("train--spring").ends;
            let stall =
                |end: &flume_seams::EndHeld| matches!(end.of, flume_seams::EndOf::Stall { .. });
            assert!(ends.iter().any(stall), "{ends:?}");
            // Once the subscription ended nobody hears its merge queue, and the
            // first reading of the next one has that long to come.
            watch.hears_none(true).await;
            for seconds in [75, 60] {
                world.host.advance(seconds);
                pass(&watch).await;
            }
            assert_eq!(counts(), [5, 7], "each minute");
        });
    }

    /// The resident's own loop over `watch` and `queue`, which looks and holds
    /// its subscription again each `every`, in a task of its own.
    fn resides(
        watch: Arc<Watch>,
        queue: &Driven,
        every: Duration,
        tasks: &Tasks,
    ) -> tokio::task::JoinHandle<()> {
        let (tasks, queue) = (tasks.clone(), queue.clone());
        tokio::spawn(async move {
            let ends = begin(&*watch, &quiet()).await;
            let told = Changes::default();
            run(&*watch, queue, every, told, ends, &tasks, quiet()).await
        })
    }

    /// The first reading of a subscription, held again after one that broke
    /// among them, settles each base place once, over the resident's own loop,
    /// though each rested for longer than a minute as it broke; and each
    /// repository whose base places all have work on them is followed.
    #[test]
    fn a_subscription_held_again_settles_each_base_place_once() {
        use flume_conformance::engine::world::REPOSITORY;
        let (world, spring, summer) = two_trains(true);
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            let queue = Driven::default();
            let running = resides(Arc::new(watch), &queue, Duration::from_secs(1), &tasks);
            let settles = || (settled(&lines, &spring), settled(&lines, &summer));
            let follows = || queue.follows.lock().unwrap().last().cloned();
            let both = Some(BTreeSet::from([REPOSITORY.to_string(), OTHER.to_string()]));
            assert!(until(|| follows() == both).await, "{:?}", follows());
            assert!(until(|| settles() == (2, 2)).await, "{:?}", settles());
            world.host.advance(120);
            sleep(Duration::from_millis(1500)).await;
            assert_eq!(settles(), (2, 2), "two minutes heard");
            queue.end.notify_one();
            assert!(until(|| settles() == (3, 3)).await, "{:?}", settles());
            assert_eq!(*queue.holds.lock().unwrap(), 2, "held again");
            // The looks go on each second, and settle neither again.
            sleep(Duration::from_secs(3)).await;
            assert_eq!(settles(), (3, 3), "once each");
            tasks.token().cancel();
            running.await.unwrap();
        });
    }

    /// A take of main into `train/spring` that the merge queue made itself
    /// after a landing on main, in conflict; its id.
    fn a_take_in_conflict(world: &flume_conformance::engine::world::World) -> String {
        use flume_conformance::engine::world::REPOSITORY;
        let landed = world.commit("main", &["README.md"]);
        let conflict = flume_seams::SubmissionState::Conflict {
            files: vec!["README.md".into()],
            base: Some(landed),
            words: "README.md conflicts with train/spring".into(),
            with: vec![],
        };
        let taken = world
            .queue
            .hand_submission(REPOSITORY, "main", "train/spring", conflict);
        taken.id
    }

    /// A take that the merge queue made after a landing is held by the
    /// settle that its change begins: with no work on the branch its fix is
    /// launched there, and with work the fix waits for the branch, and is
    /// launched once the work ends, with no change heard.
    #[test]
    fn a_take_the_merge_queue_made_is_read_as_its_change_is_heard() {
        use flume_conformance::engine::world::REPOSITORY;
        for busy in [false, true] {
            let (world, spring, _) = two_trains(false);
            let work = busy.then(|| works_on(&world, REPOSITORY, "spring", "one"));
            on_host(|tasks| async move {
                let watch = Watch::new(world_cores(&world), 60, quiet(), tasks.clone());
                pass(&watch).await;
                let taken = a_take_in_conflict(&world);
                hears(&watch, REPOSITORY, "train/spring").await;
                settles_end(&watch).await;
                let held = world.held(&spring).expect("train--spring");
                assert_eq!((held.take.takes, &held.take.id), (1, &Some(taken)));
                assert!(
                    matches!(
                        held.take.verdict,
                        Some(flume_seams::Verdict::Conflict { .. })
                    ),
                    "{:?}",
                    held.take
                );
                assert_eq!(held.take.fix_waits, busy, "the fix waits for the branch");
                assert_eq!(held.fixes.len(), usize::from(!busy), "{:?}", held.fixes);
                let Some(work) = work else { return };
                let dropped = world.engine().drop_place(&work, true);
                assert!(dropped.refusal().is_none(), "{dropped:?}");
                pass(&watch).await;
                let held = world.held(&spring).expect("train--spring");
                assert_eq!(held.fixes.len(), 1, "launched once the branch is free");
            });
        }
    }

    /// Changes heard while a base place's settle runs settle it once more
    /// after it, however many they are.
    #[test]
    fn a_change_heard_while_a_base_places_settle_runs_settles_it_again() {
        use flume_conformance::engine::world::REPOSITORY;
        let (world, spring, _) = two_trains(false);
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            pass(&watch).await;
            let gate = Opens(world.place.hold_readiness());
            a_take_in_conflict(&world);
            hears(&watch, REPOSITORY, "main").await;
            assert!(
                until(|| gate.0.waiting() == 1).await,
                "its settle waits at the readiness of the fix it launches"
            );
            hears(&watch, REPOSITORY, "main").await;
            hears(&watch, REPOSITORY, "train/spring").await;
            assert_eq!(settled(&lines, &spring), 1, "its settle still runs");
            gate.0.open();
            settles_end(&watch).await;
            assert_eq!(settled(&lines, &spring), 3, "once more after it");
        });
    }

    /// A settle whose turn comes while another command holds the place's
    /// settle serves no change: the host's next settle begins it again.
    #[test]
    fn a_settle_another_command_kept_from_running_serves_no_change() {
        use flume_conformance::engine::world::REPOSITORY;
        use flume_seams::Host;
        let (world, spring, _) = two_trains(true);
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            pass(&watch).await;
            let (held, holds) = std::sync::mpsc::channel();
            let (let_go, waits) = std::sync::mpsc::channel::<()>();
            let another = {
                let (world, spring) = (world.clone(), spring.clone());
                std::thread::spawn(move || {
                    let _lock = world.host.settle_lock(&spring, false).expect("free");
                    held.send(()).expect("the test waits");
                    let _ = waits.recv();
                })
            };
            holds.recv().expect("another command's settle");
            hears(&watch, REPOSITORY, "main").await;
            settles_end(&watch).await;
            assert_eq!(settled(&lines, &spring), 1, "it did not run");
            drop(let_go);
            another.join().expect("the other command");
            pass(&watch).await;
            assert_eq!(settled(&lines, &spring), 2, "the change is still owed");
        });
    }

    /// A stalled base place whose branch gets work and loses it again waits
    /// anew: its wait is cleared while the work stands, and it stalls once
    /// more, five whole minutes after the work ended.
    #[test]
    fn a_stalled_base_place_waits_five_whole_minutes_after_new_work_ends() {
        use flume_conformance::engine::world::REPOSITORY;
        let (world, spring, _) = two_trains(false);
        on_host(|tasks| async move {
            let watch = Watch::new(world_cores(&world), 60, quiet(), tasks.clone());
            let stalls = || {
                let held = world.held(&spring).expect("train--spring");
                let stall = |end: &&flume_seams::EndHeld| {
                    matches!(end.of, flume_seams::EndOf::Stall { .. })
                };
                held.ends.iter().filter(stall).count()
            };
            let waiting = || world.held(&spring).expect("train--spring").waiting;
            pass(&watch).await;
            world.host.advance(300);
            pass(&watch).await;
            assert_eq!(stalls(), 1, "stalled");
            let work = works_on(&world, REPOSITORY, "spring", "one");
            pass(&watch).await;
            assert_eq!(waiting(), None, "it waits on the work");
            world.host.advance(20);
            let dropped = world.engine().drop_place(&work, true);
            assert!(dropped.refusal().is_none(), "{dropped:?}");
            pass(&watch).await;
            assert!(waiting().is_some_and(|waiting| !waiting.stalled));
            for _ in 0..29 {
                world.host.advance(10);
                pass(&watch).await;
                assert_eq!(stalls(), 1, "within its five minutes");
            }
            world.host.advance(10);
            pass(&watch).await;
            assert_eq!(stalls(), 2, "five minutes after the work ended");
            pass(&watch).await;
            assert_eq!(stalls(), 2, "one new stall");
        });
    }

    /// `minutes` minutes in which `watch` looks over `world` three times each,
    /// and works out what the places wait for. `after` is given each minute
    /// once it passed.
    async fn minutes_pass(
        world: &flume_conformance::engine::world::World,
        watch: &Watch,
        minutes: usize,
        after: impl Fn(usize),
    ) {
        for minute in 1..=minutes {
            for _ in 0..3 {
                world.host.advance(20);
                pass(watch).await;
                let next = tokio::time::timeout(WITHIN, watch.next(&BTreeSet::new())).await;
                next.expect("it ends").expect("what the places wait for");
            }
            after(minute);
        }
    }

    /// `watch` looks over `world` until each place that waits on its caller
    /// stalled, and then hears the first reading of both repositories.
    async fn settled_down(world: &flume_conformance::engine::world::World, watch: &Watch) {
        for _ in 0..2 {
            pass(watch).await;
            world.host.advance(300);
        }
        pass(watch).await;
        hears_first(
            watch,
            &[flume_conformance::engine::world::REPOSITORY, OTHER],
        )
        .await;
    }

    /// The settling spec's scenario "A second take that failed": the merge
    /// queue decides the open take, and a second one fails, before the settle
    /// that both changes begin.
    #[test]
    fn a_take_that_failed_behind_another_is_read_within_the_minute() {
        use flume_conformance::engine::world::REPOSITORY;
        use flume_fakes::Plan;
        use flume_seams::{SubmissionState, Verdict};
        let (world, spring, _) = two_trains(false);
        world.queue.plan_takes(vec![Plan::Hold]);
        let taken = world.engine().take_base(&spring);
        assert!(taken.refusal().is_none(), "{taken:?}");
        on_host(|tasks| async move {
            let watch = Watch::new(world_cores(&world), 60, quiet(), tasks.clone());
            pass(&watch).await;
            hears_first(&watch, &[REPOSITORY, OTHER]).await;
            let take = || world.held(&spring).expect("train--spring").take;
            assert!(take().open(), "{:?}", take());
            world
                .queue
                .decide_take(REPOSITORY, "train/spring", Plan::Land);
            let failed = SubmissionState::Failed {
                words: "a check failed".into(),
            };
            let second = world
                .queue
                .hand_submission(REPOSITORY, "main", "train/spring", failed);
            hears(&watch, REPOSITORY, "train/spring").await;
            settles_end(&watch).await;
            assert!(
                matches!(take().verdict, Some(Verdict::Landed { .. })),
                "the first one's end: {:?}",
                take()
            );
            world.host.advance(60);
            pass(&watch).await;
            assert_eq!(take().id, Some(second.id), "the second one");
            assert!(
                matches!(take().verdict, Some(Verdict::Failed { .. })),
                "{:?}",
                take()
            );
            let fixes = world.held(&spring).expect("train--spring").fixes;
            assert_eq!(fixes.len(), 1, "its fix: {fixes:?}");
        });
    }

    /// The settling spec's scenario "A conflict with entries that left": the
    /// wait that a forecast began ends in the same settle, and the next one
    /// forecasts the branch again.
    #[test]
    fn a_forecast_whose_entries_left_is_asked_again_within_the_minute() {
        use flume_conformance::engine::world::REPOSITORY;
        use flume_seams::{Contester, Forecast};
        let (world, spring, _) = two_trains(false);
        on_host(|tasks| async move {
            let watch = Watch::new(world_cores(&world), 60, quiet(), tasks.clone());
            pass(&watch).await;
            hears_first(&watch, &[REPOSITORY, OTHER]).await;
            let head = world.git.branch_head(REPOSITORY, "train/spring");
            let onto = world.git.branch_head(REPOSITORY, "main");
            let (head, onto) = (head.expect("its head"), onto.expect("main"));
            let forecast = |entries: Vec<Contester>| Forecast::Conflict {
                head: head.clone(),
                onto: onto.clone(),
                files: vec!["README.md".into()],
                with: entries.iter().map(Contester::named).collect(),
                words: "would conflict: README.md".into(),
                entries,
            };
            let answers = |answer| {
                world
                    .queue
                    .answer_forecast(REPOSITORY, "train/spring", answer);
            };
            // The merge queue holds no such entry any more.
            answers(forecast(vec![Contester {
                id: "9999".into(),
                from: "work".into(),
            }]));
            hears(&watch, REPOSITORY, "main").await;
            settles_end(&watch).await;
            let held = world.held(&spring).expect("train--spring");
            assert_eq!((held.contested, held.fixes.len()), (None, 0));
            answers(forecast(vec![]));
            world.host.advance(60);
            pass(&watch).await;
            let fixes = world.held(&spring).expect("train--spring").fixes;
            assert_eq!(fixes.len(), 1, "the fix of the conflict with the base");
        });
    }

    /// The settling spec's scenario "A write that the store refused".
    #[test]
    fn a_write_that_the_store_refused_is_made_within_the_minute() {
        use flume_conformance::engine::world::REPOSITORY;
        let (world, spring, summer) = two_trains(false);
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            settled_down(&world, &watch).await;
            let trace = world.held(&spring).and_then(|held| held.trace);
            let stored = trace.expect("its trace").trace;
            world
                .drive
                .refuse_place(&stored, Some("the disk of the store is full"));
            let taken = a_take_in_conflict(&world);
            hears(&watch, REPOSITORY, "train/spring").await;
            settles_end(&watch).await;
            let take = || world.held(&spring).expect("train--spring").take;
            assert_eq!(take().takes, 0, "nothing is written");
            let before = [&spring, &summer].map(|id| settled(&lines, id));
            minutes_pass(&world, &watch, 3, |minute| {
                assert_eq!(settled(&lines, &spring), before[0] + minute, "once each");
                assert_eq!(settled(&lines, &summer), before[1], "minute {minute}");
            })
            .await;
            world.drive.refuse_place(&stored, None);
            minutes_pass(&world, &watch, 1, |_| ()).await;
            assert_eq!((take().takes, take().id), (1, Some(taken)));
        });
    }

    /// The settling spec's scenario "Processes left by a start".
    #[test]
    fn the_processes_that_a_start_left_are_asked_to_end_each_minute() {
        use flume_conformance::engine::world::World;
        let (world, _, _) = two_trains(true);
        let one = World::id("mend", "one");
        let leaves = || world.host.leave_at_next_end("41 sleep");
        leaves();
        world
            .terminal
            .kill(&World::identity("mend", "one", "code", 1));
        world.settle(&one);
        let left = || {
            let holds = world.held(&one).expect("mend--one").start_holds;
            holds.iter().any(|hold| hold.ended_at.is_none())
        };
        assert!(left(), "its processes did not all end");
        on_host(|tasks| async {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks);
            let before = settled(&lines, &one);
            leaves();
            minutes_pass(&world, &watch, 2, |minute| {
                assert_eq!(settled(&lines, &one), before + minute, "once a minute");
                assert_eq!(left(), minute == 1, "minute {minute}");
            })
            .await;
            let ended = settled(&lines, &one);
            minutes_pass(&world, &watch, 1, |_| ()).await;
            assert_eq!(settled(&lines, &one), ended, "nothing is left of it");
        });
    }

    /// The settling spec's scenario "A merge queue that does not answer": its
    /// subscription stands, and what began each settle is not served.
    #[test]
    fn a_merge_queue_that_does_not_answer_is_asked_once_a_minute() {
        use flume_conformance::engine::world::REPOSITORY;
        let (world, spring, summer) = two_trains(false);
        let held = a_held_landing(&world, "main", "held");
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            settled_down(&world, &watch).await;
            let counts = || [&spring, &held, &summer].map(|id| settled(&lines, id));
            world
                .queue
                .push_again(REPOSITORY, "mend/held")
                .expect("its held landing");
            world.queue.unreadable("no answer");
            hears(&watch, REPOSITORY, "main").await;
            settles_end(&watch).await;
            let before = counts();
            minutes_pass(&world, &watch, 5, |minute| {
                let asked = [before[0] + minute, before[1] + minute, before[2]];
                assert_eq!(counts(), asked, "minute {minute}");
            })
            .await;
            world.queue.readable();
            minutes_pass(&world, &watch, 1, |_| ()).await;
            let phase = world.held(&held).map(|held| held.phase);
            assert_ne!(phase, Some(flume_seams::Phase::Live), "it read its landing");
            let after = counts();
            minutes_pass(&world, &watch, 2, |minute| {
                assert_eq!(counts()[0], after[0], "answered, in minute {minute}");
            })
            .await;
        });
    }

    /// The settling spec's scenarios "A merge queue away for five minutes" and
    /// "Moved by hand while it is away".
    #[test]
    fn a_merge_queue_that_cannot_be_reached_wakes_no_place() {
        use flume_conformance::engine::world::REPOSITORY;
        let (world, spring, summer) = two_trains(false);
        let held = a_held_landing(&world, "main", "held");
        world.queue.plan_takes(vec![flume_fakes::Plan::Hold]);
        let taken = world.engine().take_base(&spring);
        assert!(taken.refusal().is_none(), "{taken:?}");
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            settled_down(&world, &watch).await;
            let counts = || [&spring, &held, &summer].map(|id| settled(&lines, id));
            // Each rests for longer than a minute, but the one with a take.
            minutes_pass(&world, &watch, 2, |_| ()).await;
            let before = counts();
            world.queue.unreadable("nothing answers");
            // The subscription ended, and the next try reaches nothing.
            watch.hears_none(true).await;
            pass(&watch).await;
            assert_eq!(counts(), before, "as the subscription ends");
            minutes_pass(&world, &watch, 1, |_| ()).await;
            assert_eq!(counts(), before, "until the next try");
            watch.hears_none(false).await;
            minutes_pass(&world, &watch, 5, |minute| {
                assert_eq!(counts(), before, "minute {minute}");
            })
            .await;
            world.commit("main", &["by-hand.rs"]);
            minutes_pass(&world, &watch, 2, |_| ()).await;
            assert_eq!(counts(), [before[0] + 1, before[1], before[2]], "by hand");

            world.queue.readable();
            watch.hears_none(true).await;
            pass(&watch).await;
            assert_eq!(counts(), [before[0] + 1, before[1], before[2]], "unread");
            hears_first(&watch, &[REPOSITORY, OTHER]).await;
            let back = [before[0] + 2, before[1] + 1, before[2] + 1];
            assert_eq!(counts(), back, "once each as it is back");
            minutes_pass(&world, &watch, 2, |minute| {
                assert_eq!(counts()[1..], back[1..], "minute {minute}");
            })
            .await;
        });
    }

    /// The settling spec's scenario "Only the subscription is gone": the merge
    /// queue answers each ask, and each subscription held again ends before its
    /// first reading.
    #[test]
    fn a_merge_queue_that_answers_and_is_not_heard_settles_its_places_each_minute() {
        use flume_conformance::engine::world::REPOSITORY;
        let (world, spring, summer) = two_trains(false);
        let held = a_held_landing(&world, "main", "held");
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            settled_down(&world, &watch).await;
            let counts = || [&spring, &held, &summer].map(|id| settled(&lines, id));
            minutes_pass(&world, &watch, 2, |_| ()).await;
            let before = counts();
            for minute in 0..5 {
                watch.hears_none(true).await;
                minutes_pass(&world, &watch, 1, |_| ()).await;
                let settles = before.map(|before| before + minute);
                assert_eq!(counts(), settles, "after minute {}", minute + 1);
            }
            hears_first(&watch, &[REPOSITORY, OTHER]).await;
            let heard = before.map(|before| before + 5);
            assert_eq!(counts(), heard, "it is heard again");
            minutes_pass(&world, &watch, 2, |_| ()).await;
            assert_eq!(counts(), heard, "and none settles for it");
        });
    }

    /// The settling spec's scenario "A time that comes while it is away": a
    /// place whose landing its merge queue holds stalls at its time.
    #[test]
    fn a_time_that_comes_settles_a_place_whose_merge_queue_is_away() {
        use flume_conformance::engine::world::REPOSITORY;
        let (world, _, _) = two_trains(false);
        let held = a_held_landing(&world, "main", "held");
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            pass(&watch).await;
            hears_first(&watch, &[REPOSITORY, OTHER]).await;
            world.queue.unreadable("nothing answers");
            watch.hears_none(true).await;
            watch.hears_none(false).await;
            let before = settled(&lines, &held);
            minutes_pass(&world, &watch, 7, |minute| {
                // It waits on its caller, and stalls after five minutes.
                let stalled = usize::from(minute >= 5);
                assert_eq!(settled(&lines, &held), before + stalled, "minute {minute}");
            })
            .await;
            let ends = world.held(&held).expect("mend--held").ends;
            let stall =
                |end: &flume_seams::EndHeld| matches!(end.of, flume_seams::EndOf::Stall { .. });
            assert!(ends.iter().any(stall), "{ends:?}");
        });
    }

    /// The settling spec's scenario "A forecast that is always refused".
    #[test]
    fn a_forecast_that_is_always_refused_is_asked_later_each_time() {
        use flume_conformance::engine::world::REPOSITORY;
        use flume_seams::Forecast;
        let (world, spring, summer) = two_trains(false);
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            settled_down(&world, &watch).await;
            let refused = Forecast::CouldNotRead {
                reason: "no branch train/spring to forecast".into(),
            };
            let answers = |answer| {
                world
                    .queue
                    .answer_forecast(REPOSITORY, "train/spring", answer);
            };
            answers(refused);
            hears(&watch, REPOSITORY, "main").await;
            settles_end(&watch).await;
            let counts = || [&spring, &summer].map(|id| settled(&lines, id));
            let before = counts();
            // After one minute, two more and four more.
            minutes_pass(&world, &watch, 10, |minute| {
                let asked = [1, 3, 7].iter().filter(|at| **at <= minute).count();
                let settles = [before[0] + asked, before[1]];
                assert_eq!(counts(), settles, "minute {minute}");
            })
            .await;
            // A move of the branch by a hand settles it at the next look.
            let head = world.commit("train/spring", &["by-hand.rs"]);
            let onto = world.git.branch_head(REPOSITORY, "main").expect("main");
            answers(Forecast::Conflict {
                head,
                onto,
                files: vec!["README.md".into()],
                with: vec![],
                words: "would conflict: README.md".into(),
                entries: vec![],
            });
            minutes_pass(&world, &watch, 1, |_| ()).await;
            let fixes = world.held(&spring).expect("train--spring").fixes;
            assert_eq!(fixes.len(), 1, "the fix of its conflict: {fixes:?}");
        });
    }

    /// [`a_merge_queue_that_cannot_be_reached_wakes_no_place`] over the
    /// resident's own loop, which tries to reach the merge queue at each bound.
    #[test]
    fn a_merge_queue_that_is_back_settles_each_base_place_once() {
        let (world, spring, summer) = two_trains(true);
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            let queue = Driven::default();
            let running = resides(Arc::new(watch), &queue, Duration::from_secs(1), &tasks);
            let settles = || (settled(&lines, &spring), settled(&lines, &summer));
            assert!(until(|| settles() == (2, 2)).await, "{:?}", settles());
            world.host.advance(120);
            sleep(Duration::from_millis(1500)).await;
            assert_eq!(settles(), (2, 2), "two minutes heard");
            *queue.away.lock().unwrap() = true;
            queue.end.notify_one();
            let tries = || *queue.holds.lock().unwrap();
            assert!(until(|| tries() >= 3).await, "tried again each second");
            for minute in 1..=5 {
                world.host.advance(60);
                sleep(Duration::from_millis(1500)).await;
                assert_eq!(settles(), (2, 2), "minute {minute}");
            }
            *queue.away.lock().unwrap() = false;
            assert!(until(|| settles() == (3, 3)).await, "{:?}", settles());
            sleep(Duration::from_secs(3)).await;
            assert_eq!(settles(), (3, 3), "once each");
            tasks.token().cancel();
            running.await.unwrap();
        });
    }

    /// The settling spec's scenario "Refs that do not read".
    #[test]
    fn refs_that_do_not_read_settle_no_place_and_lose_no_move() {
        use flume_conformance::engine::world::REPOSITORY;
        let (world, spring, summer) = two_trains(false);
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            settled_down(&world, &watch).await;
            let counts = || [&spring, &summer].map(|id| settled(&lines, id));
            let before = counts();
            world.git.head_unread(REPOSITORY, "main", true);
            minutes_pass(&world, &watch, 5, |minute| {
                assert_eq!(counts(), before, "minute {minute}");
            })
            .await;
            world.commit("main", &["by-hand.rs"]);
            minutes_pass(&world, &watch, 1, |_| ()).await;
            assert_eq!(counts(), before, "main does not read yet");
            world.git.head_unread(REPOSITORY, "main", false);
            minutes_pass(&world, &watch, 2, |_| ()).await;
            assert_eq!(counts(), [before[0] + 1, before[1]], "once, as it reads");
        });
    }

    /// The settling spec's scenario "One ref that does not read".
    #[test]
    fn one_ref_that_does_not_read_hides_no_move_of_the_others_and_is_said_once() {
        use flume_conformance::engine::world::REPOSITORY;
        let (world, spring, summer) = two_trains(false);
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            settled_down(&world, &watch).await;
            let counts = || [&spring, &summer].map(|id| settled(&lines, id));
            let said = |what: &str| {
                let logged = world.host.logged.calls().into_iter();
                let words = format!("could not read {what},");
                logged.filter(|line| line.contains(&words)).count()
            };
            let origins = format!("refs/remotes/origin/main of {REPOSITORY}");
            let whole = format!("the refs of {REPOSITORY}");
            let before = counts();
            world.git.origin_unread(REPOSITORY, "main", true);
            minutes_pass(&world, &watch, 3, |minute| {
                assert_eq!(counts(), before, "minute {minute}");
                assert_eq!(said(&origins), 1, "minute {minute}");
            })
            .await;
            world.commit("main", &["by-hand.rs"]);
            minutes_pass(&world, &watch, 1, |_| ()).await;
            let moved = [before[0] + 1, before[1]];
            assert_eq!(counts(), moved, "main itself reads, and moved");

            // It reads again, and then does not: that is said anew.
            for unread in [false, true] {
                world.git.origin_unread(REPOSITORY, "main", unread);
                minutes_pass(&world, &watch, 1, |_| ()).await;
            }
            assert_eq!(said(&origins), 2);
            world.git.refs_unread(REPOSITORY, true);
            minutes_pass(&world, &watch, 3, |minute| {
                assert_eq!((said(&whole), said(&origins)), (1, 2), "minute {minute}");
            })
            .await;
            assert_eq!(counts(), moved, "what does not read settles no place");
        });
    }

    /// A world whose kinds are `train`, a base's, `mend`, which lands its one
    /// stage `code` and fixes a train, and `study`, which lands nothing.
    fn world_at_rest() -> Arc<flume_conformance::engine::world::World> {
        use flume_conformance::engine::world::{kind, stage, World, REPOSITORY};
        use flume_seams::{Deliverable, Kind};
        let world = World::new();
        let commits = || Some(Deliverable::Commits);
        let train = Kind {
            fix: Some("mend".into()),
            ..kind("train", true, vec![])
        };
        let mend = kind("mend", true, vec![stage("code", commits(), "{{brief}}")]);
        let study = kind("study", false, vec![stage("one", commits(), "{{brief}}")]);
        world.kinds.set_kinds(REPOSITORY, vec![train, mend, study]);
        Arc::new(world)
    }

    /// The place `<kind>--one`, its first stage's agent at work.
    fn one_works(
        world: &flume_conformance::engine::world::World,
        kind: &str,
    ) -> flume_seams::PlaceId {
        use flume_conformance::engine::world::{launch, launched, World};
        launched(&world.engine.launch(&launch(kind, "one", Some("do it")))).expect("the launch");
        let id = World::id(kind, "one");
        world.settle(&id);
        id
    }

    /// The next end of a start's processes leaves one of them.
    fn leaves_one(world: &flume_conformance::engine::world::World) {
        world.host.leave_at_next_end("41 sleep");
    }

    /// Whether a start of `id` that is over has processes left.
    fn has_left(
        world: &flume_conformance::engine::world::World,
        id: &flume_seams::PlaceId,
    ) -> bool {
        let holds = world.held(id).expect("the place").start_holds;
        holds.iter().any(|hold| hold.ended_at.is_none())
    }

    /// Waits until the resident looked over `world` as its clock stands, and
    /// each settle that `watch` began for that ended.
    async fn looked_over(world: &flume_conformance::engine::world::World, watch: &Watch) {
        use flume_seams::Host as _;
        let now = world.host.now();
        let looked = || watched(world).and_then(|watched| watched.ended) >= Some(now);
        assert!(until(looked).await, "no look over the host ended");
        // The resident works the times out again, and its clock rings.
        sleep(RECKONS * 4).await;
        settles_end(watch).await;
    }

    /// Five minutes pass over `world` in which nothing happens to `id`, in the
    /// resident's own loop, whose subscription stands: it is settled at most
    /// `most` times a minute, and `each` tells of it after each minute, given
    /// that minute and the settles of it since the first. Where `leaves`, each
    /// end of its processes leaves one.
    fn rests(
        world: &Arc<flume_conformance::engine::world::World>,
        id: &flume_seams::PlaceId,
        leaves: bool,
        most: usize,
        each: impl Fn(usize, usize) + Send + 'static,
    ) {
        let (world, id) = (world.clone(), id.clone());
        on_host(|tasks| async move {
            let (say, lines) = kept_lines();
            let watch = Watch::new(world_cores(&world), 60, say, tasks.clone());
            let watch = Arc::new(watch);
            let ready = || {
                if leaves {
                    leaves_one(&world);
                }
            };
            ready();
            settled_down(&world, &watch).await;
            ready();
            let queue = Driven::default();
            let running = resides(watch.clone(), &queue, Duration::from_millis(200), &tasks);
            // The first readings of what it follows come, and are served.
            sleep(GATHER * 2).await;
            looked_over(&world, &watch).await;
            world.place.log.clear();
            let before = settled(&lines, &id);
            for minute in 1..=5 {
                for _ in 0..3 {
                    ready();
                    world.host.advance(20);
                    looked_over(&world, &watch).await;
                }
                let settles = settled(&lines, &id) - before;
                assert!(
                    settles <= minute * most,
                    "{settles} settles in minute {minute}"
                );
                each(minute, settles);
            }
            tasks.token().cancel();
            running.await.unwrap();
        });
    }

    /// The settling spec's scenario "A kept place at rest".
    #[test]
    fn a_kept_place_at_rest_costs_one_read_a_minute() {
        use flume_seams::Holds;
        let world = world_at_rest();
        let kept = one_works(&world, "mend");
        let folder = world.held(&kept).expect("mend--one").place.location;
        let scratch = Holds {
            untracked: vec!["scratch.txt".into()],
            ..Holds::default()
        };
        world.place.set_holds(&folder, scratch);
        let dropped = world.engine().drop_place(&kept, true);
        assert!(dropped.refusal().is_none(), "{dropped:?}");
        world.settle(&kept);
        let of = world.clone();
        rests(&world, &kept, false, 0, move |minute, _| {
            let read = of.place.log.of("read");
            let line = format!("read {folder}");
            let reads = read.iter().filter(|read| **read == line).count();
            assert!(reads <= minute, "{reads} reads in minute {minute}");
            assert!(minute < 5 || reads > 0, "nobody reads its folder");
        });
    }

    /// The settling spec's scenario "A delivered place at rest".
    #[test]
    fn a_delivered_place_at_rest_is_not_settled() {
        use flume_conformance::engine::world::World;
        let world = world_at_rest();
        let id = one_works(&world, "study");
        delivers(&world, "study", "one", "found.md");
        world.settle(&id);
        // An agent that stays open holds room, so its place is no such one.
        world
            .terminal
            .kill(&World::identity("study", "one", "one", 1));
        world.settle(&id);
        assert!(at(&world, &id, "one", flume_seams::StageState::Delivered));
        let start = world.held(&id).expect("study--one").stages[0].start.clone();
        assert!(start.expect("its start").exited(), "its agent ended");
        rests(&world, &id, false, 0, |_, _| ());
    }

    /// The settling spec's scenario "A lost place at rest", with processes
    /// that its agent left, asked to end each minute, and with none.
    #[test]
    fn a_lost_place_at_rest_is_settled_only_for_what_its_agent_left() {
        use flume_conformance::engine::world::World;
        for leaves in [false, true] {
            let world = world_at_rest();
            let id = one_works(&world, "mend");
            if leaves {
                leaves_one(&world);
            }
            let agent = World::identity("mend", "one", "code", 1);
            world.terminal.kill(&agent);
            world.settle(&id);
            assert!(at(&world, &id, "code", flume_seams::StageState::Lost));
            assert_eq!(has_left(&world, &id), leaves);
            rests(&world, &id, leaves, usize::from(leaves), |_, _| ());
        }
    }

    /// The settling spec's scenario "A take under way at rest".
    #[test]
    fn a_base_place_with_a_take_under_way_is_settled_at_most_once_a_minute() {
        use flume_conformance::engine::world::REPOSITORY;
        let world = world_at_rest();
        let id = a_train(&world, REPOSITORY, "spring");
        world.queue.plan_takes(vec![flume_fakes::Plan::Hold]);
        let taken = world.engine().take_base(&id);
        assert!(taken.refusal().is_none(), "{taken:?}");
        let of = (world.clone(), id.clone());
        rests(&world, &id, false, 1, move |minute, _| {
            let take = of.0.held(&of.1).expect("train--spring").take;
            assert!(take.open(), "{take:?} in minute {minute}");
        });
    }

    /// The settling spec's scenario "A stage not reached at rest": the store
    /// refuses the start that a failed landing asks for, and the first start
    /// left processes.
    #[test]
    fn a_place_whose_stage_is_not_reached_is_settled_at_most_once_a_minute() {
        use flume_conformance::engine::selected::{ROOM_WAIT_BEGAN, STAGE_STARTED};
        use flume_conformance::engine::world::World;
        use flume_seams::StageState;
        let world = world_at_rest();
        let id = one_works(&world, "mend");
        let failed = flume_fakes::Plan::Fail("a check failed".into());
        world.queue.plan_submits(vec![failed]);
        delivers(&world, "mend", "one", "one.rs");
        // Its agent ended by itself, so the settle alone asks the end of its
        // processes: a close by flume asks it too, and what is left here is
        // left at one ask.
        world
            .terminal
            .kill(&World::identity("mend", "one", "code", 1));
        for name in [STAGE_STARTED, ROOM_WAIT_BEGAN] {
            let full = Some("the disk of the store is full");
            world.drive.refuse_holding(name, full);
        }
        for _ in 0..2 {
            leaves_one(&world);
            world.settle(&id);
        }
        assert!(at(&world, &id, "code", StageState::NotReached));
        assert!(has_left(&world, &id), "its first start left a process");
        let of = (world.clone(), id.clone());
        rests(&world, &id, true, 1, move |minute, _| {
            let stands = at(&of.0, &of.1, "code", StageState::NotReached);
            assert!(stands, "in minute {minute}");
        });
    }

    /// The settling spec's scenario "A place that ended short at rest", with
    /// processes that its agent left, asked to end each minute, and with none.
    #[test]
    fn a_place_that_ended_short_is_settled_only_for_what_its_agent_left() {
        use flume_seams::{StageState, StopKind};
        for leaves in [false, true] {
            let world = world_at_rest();
            let id = one_works(&world, "mend");
            let held = world.held(&id).expect("mend--one");
            let start = held.stages[0].start.clone().expect("its start");
            if leaves {
                leaves_one(&world);
            }
            let asked = world.engine().needs(
                &start.identity.to_string(),
                &start.secret.0,
                "Which base does this land on?",
                StopKind::NeedsAnswer,
            );
            assert!(asked.refusal().is_none(), "{asked:?}");
            world.terminal.kill(&start.identity);
            world.settle(&id);
            assert!(at(&world, &id, "code", StageState::EndedShort));
            rests(&world, &id, leaves, usize::from(leaves), |_, _| ());
        }
    }
}
