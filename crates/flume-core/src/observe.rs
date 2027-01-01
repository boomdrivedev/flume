//! The one observation of a start's agent
//! (one-observation-says-whether-a-starts-agent-lives): coming up while
//! flume's opening command runs, before the terminal names the agent;
//! living until the watch its terminal armed on its exit hears the exit;
//! unknown while that watch's sender is out of reach; or exited, with why.
//! Whether it lives comes from the watch alone: no agent is asked and no
//! process read. A start begun before the host's last boot is exited by
//! the reboot, whatever its terminal answers for its identity: no process
//! flume recorded outlives a reboot, so no watch is armed for it and its
//! terminal is asked nothing
//! (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages). Read whole, a living agent's doing comes from its
//! terminal, a reading of it stopped while its watch heard no exit taken as
//! unknown, so it is never quiet by it, and what it said from its own
//! record. The record's observation is a cache the observation overrides
//! (flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now).
//!
//! The engine holds one watch for each start whose agent its terminal
//! named, armed at the start's first observation once it is named, kept
//! by the start's identity, and armed again at the first observation of
//! the settle after one that read its sender lost; none is armed for a
//! start whose record holds its exit, which is final
//! (an-agent-lives-until-its-machine-sends-its-exit). Each watch hands the
//! end that it hears, with its start and its place, to what flume host
//! gave the engine for them, and settles nothing
//! (no-terminal-settles-a-place).
//!
//! flume host's start observes every live start before it watches for
//! anything else: it closes each one whose agent exited as it stood, says
//! once what it cannot observe, and starts what waits on the room the
//! closes free. It reads each agent from its terminal and the host's own
//! records alone, and waits on no merge queue
//! (every-step-of-a-start-reads-whether-its-agent-lives-first,
//! places-are-independent).

use crate::machine::asks::runs::{CutOffFound, ObservationsRecorded, STOP_TAKES};
use crate::{lock, Engine, QUIET_LIMIT};
use flume_seams::*;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// How deep an observation reads: whether the agent lives alone, which
/// the room count, what is pending and the filter of the live starts
/// read, or whole, with what a living agent does and said, which status, a
/// stop, a message and each step that acts on the agent read. Both share
/// the reading of whether it lives, so they never disagree on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Life,
    Whole,
}

/// What flume host's start did, which it says in one line: how many live
/// starts it observed, how many of those it closed, their exits written,
/// and how many it read unknown
/// (every-step-of-a-start-reads-whether-its-agent-lives-first).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HostStarted {
    pub observed: usize,
    pub closed: usize,
    pub unknown: usize,
}

/// The watches the engine armed, each by its start's identity and secret,
/// so a place made again under a name gone never reads an earlier start's
/// watch, what takes the ends they hear, and how many settles began: flume host's one
/// memory, which it gives every engine it builds, or an engine's own.
///
/// It keeps too the last state that a terminal gave of each start's agent,
/// status's readings among them, until the start's exit. That is a clue of
/// what the agent does, and no step decides by it
/// (one-observation-says-whether-a-starts-agent-lives).
#[derive(Default)]
pub struct Watches {
    held: Mutex<BTreeMap<(Identity, String), Kept>>,
    ends: Arc<Mutex<Option<Ends>>>,
    last: Mutex<BTreeMap<(Identity, String), AgentState>>,
    settles: AtomicU64,
    /// Each exit that a settle read from a kept watch whose wake had told
    /// nobody of it by then.
    untold: Mutex<Vec<Untold>>,
    /// Whether flume host was asked to end, so it keeps its watch over the
    /// host no more and opens nothing more.
    over: AtomicBool,
    /// The stop that this run of flume host followed, none where it followed
    /// none that explains an end of the run before it.
    stopped: Mutex<Option<Stopped>>,
    /// The retries under way, by their place.
    retries: Mutex<BTreeMap<PlaceId, Retries>>,
}

/// The retries of one place that are under way.
#[derive(Clone, Copy, Default)]
struct Retries {
    count: usize,
    /// Whether one of them names the question that it answers.
    named: bool,
}

/// A retry of a place under way, until it is dropped.
pub(crate) struct Retrying<'a> {
    watches: &'a Watches,
    place: PlaceId,
}

impl Drop for Retrying<'_> {
    fn drop(&mut self) {
        let mut retries = lock(&self.watches.retries);
        if let Some(of) = retries.get_mut(&self.place) {
            // One that names its question runs alone.
            of.named = false;
            of.count -= 1;
            if of.count == 0 {
                retries.remove(&self.place);
            }
        }
    }
}

/// A stop of the computer, or a sign-out of its user, that ended flume host's
/// last run.
#[derive(Clone, Copy)]
struct Stopped {
    /// When that run ended.
    ended: Seconds,
    /// When the computer had started again, or its user signed in.
    until: Seconds,
    by: CutOff,
}

/// An exit that a settle read before anybody was told of it.
struct Untold {
    place: PlaceId,
    start: Identity,
    at: Seconds,
    told: Arc<AtomicBool>,
}

/// One watch kept, and the settle that first read its sender lost, none
/// while it has not.
struct Kept {
    watch: Box<dyn Watch>,
    lost_at: Option<u64>,
    /// Whether it heard its agent live, in this process.
    lived: bool,
    /// Whether its wake handed the end on.
    told: Arc<AtomicBool>,
}

impl Watches {
    /// flume host was asked to end: no look of it begins a watch over the
    /// host now, and no stage starts until its next run
    /// (a-lost-stage-waits-for-its-caller).
    pub fn over(&self) {
        self.over.store(true, Ordering::SeqCst);
    }

    pub(crate) fn are_over(&self) -> bool {
        self.over.load(Ordering::SeqCst)
    }

    /// Begins a retry of `place`, `named` where it names the question that it
    /// answers; none where it cannot run beside one under way. A retry that
    /// names its question runs alone: it reads that the question is open, and
    /// ends each agent of the place after, which would be the fresh one of
    /// another retry that answered the question in between
    /// (each-wait-of-a-place-on-its-caller-is-one-question).
    pub(crate) fn retries(&self, place: &PlaceId, named: bool) -> Option<Retrying<'_>> {
        let mut retries = lock(&self.retries);
        let of = retries.get(place).copied().unwrap_or_default();
        if of.named || (named && of.count > 0) {
            return None;
        }
        let count = of.count + 1;
        retries.insert(place.clone(), Retries { count, named });
        Some(Retrying {
            watches: self,
            place: place.clone(),
        })
    }

    /// The wake that the watch on the start `start` of the place `place` is
    /// given: it hands that start's end to whatever the engine's `on_exit`
    /// set when it is called, and to nothing before. `told` says so once it
    /// did.
    fn waker(&self, place: &PlaceId, start: &Identity, told: &Arc<AtomicBool>) -> Wake {
        let (ends, told) = (self.ends.clone(), told.clone());
        let end = AgentEnd {
            place: place.clone(),
            start: start.clone(),
        };
        Arc::new(move || {
            let ends = lock(&ends).clone();
            if let Some(ends) = ends {
                told.store(true, Ordering::SeqCst);
                ends(end.clone());
            }
        })
    }

    /// Notes that a settle at `at` read the exit of `start`, of the place
    /// `place`, from its watch, where `told` says that nobody was told of it.
    /// Its wake can be under way, so what it says later counts.
    fn reads_exit(&self, place: &PlaceId, start: &Identity, at: Seconds, told: &Arc<AtomicBool>) {
        let mut untold = lock(&self.untold);
        if !told.load(Ordering::SeqCst) && !untold.iter().any(|of| of.start == *start) {
            untold.push(Untold {
                place: place.clone(),
                start: start.clone(),
                at,
                told: told.clone(),
            });
        }
    }

    /// Takes each exit that a settle before `now` read from a watch and that
    /// nobody was told of since.
    pub(crate) fn never_told(&self, now: Seconds) -> Vec<(PlaceId, Identity)> {
        let mut untold = lock(&self.untold);
        untold.retain(|of| !of.told.load(Ordering::SeqCst));
        let (before, later) = std::mem::take(&mut *untold)
            .into_iter()
            .partition(|of| of.at < now);
        *untold = later;
        let before: Vec<Untold> = before;
        before.into_iter().map(|of| (of.place, of.start)).collect()
    }

    /// Whether a watch is held for `identity`.
    #[cfg(test)]
    pub(crate) fn holds(&self, identity: &Identity) -> bool {
        lock(&self.held).keys().any(|(held, _)| held == identity)
    }

    /// Keeps `state` as the last known one of the agent of `start`, unless
    /// the start is exited.
    pub(crate) fn note(&self, start: &StartHeld, state: AgentState) {
        if !start.exited() {
            let key = (start.identity.clone(), start.secret.0.clone());
            lock(&self.last).insert(key, state);
        }
    }

    /// The last known state of the agent of `start`, unknown where no
    /// terminal gave one since flume host started.
    pub(crate) fn last_known(&self, start: &StartHeld) -> AgentState {
        let key = (start.identity.clone(), start.secret.0.clone());
        let last = lock(&self.last).get(&key).copied();
        last.unwrap_or(AgentState::Unknown)
    }

    /// Drops each watch of `identity`, ending whatever it holds, and its
    /// agent's last known state.
    pub(crate) fn forget(&self, identity: &Identity) {
        lock(&self.last).retain(|(held, _), _| held != identity);
        let dropped: Vec<Kept> = {
            let mut held = lock(&self.held);
            let keys: Vec<(Identity, String)> = held
                .keys()
                .filter(|(held, _)| held == identity)
                .cloned()
                .collect();
            keys.into_iter()
                .filter_map(|key| held.remove(&key))
                .collect()
        };
        drop(dropped);
    }
}

/// The room a start's agent holds while it lives, in words: its stream,
/// its label or none, and its account or none, as `in the stream <stream>,
/// the label <label>, on the account <pool>/<account>`
/// (a-start-holds-room-only-while-its-agent-lives).
pub(crate) fn room_words(stream: &str, start: &StartHeld) -> String {
    let label = match &start.label {
        Some(label) => format!("the label {}", label.name),
        None => "no label".to_string(),
    };
    let account = match &start.account {
        Some(account) => format!("on the account {}/{}", account.pool, account.name),
        None => "on no account".to_string(),
    };
    format!("in the stream {stream}, {label}, {account}")
}

/// One status's memo of each start's life, by its identity and secret:
/// the first reader of a start observes its life and every later reader
/// takes that observation, so one status reads each start's watch once and
/// its counts of room and its places' agents never disagree on whether an
/// agent lives (one-observation-says-whether-a-starts-agent-lives).
#[derive(Default)]
pub(crate) struct Seen(Mutex<BTreeMap<(Identity, String), Observation>>);

impl Seen {
    /// `start`'s life, observed once.
    pub(crate) fn life(&self, engine: &Engine, id: &PlaceId, start: &StartHeld) -> Observation {
        let key = (start.identity.clone(), start.secret.0.clone());
        if let Some(seen) = lock(&self.0).get(&key) {
            return seen.clone();
        }
        // Observed out of the lock, as arming a watch is a bounded call on
        // the terminal; where another reader observed it meanwhile, its
        // observation is kept.
        let life = engine.life(id, start);
        lock(&self.0).entry(key).or_insert(life).clone()
    }
}

/// While it stands, the engine's observations read through its status's
/// memo; the memo the engine read through before comes back at its drop.
pub(crate) struct Seeing<'a> {
    engine: &'a Engine,
    before: Option<Arc<Seen>>,
}

impl Drop for Seeing<'_> {
    fn drop(&mut self) {
        *lock(&self.engine.seen) = self.before.take();
    }
}

/// What the terminal answered of the agents of each place that this engine
/// settles now, by the start's identity and secret, so one settle asks it
/// once of its own place's agent. An act on an agent forgets its answer,
/// and nothing is kept outside a settle.
#[derive(Default)]
pub(crate) struct Asked(Mutex<AskedOf>);

#[derive(Default)]
struct AskedOf {
    /// Each settle that runs, by the place it settles.
    settles: Vec<PlaceNamed>,
    answers: BTreeMap<(Identity, String), AgentState>,
}

/// A place as its agents' identities name it: its short name and its
/// repository's id, none while the place has no start.
#[derive(Clone, PartialEq, Eq)]
struct PlaceNamed {
    short: String,
    repository: Option<String>,
}

impl PlaceNamed {
    fn holds(&self, agent: &Identity) -> bool {
        self.short == agent.place
            && self
                .repository
                .as_ref()
                .is_none_or(|repository| *repository == agent.repository)
    }
}

impl Asked {
    /// What the terminal answered of the agent of `start` in this settle.
    pub(crate) fn answer(&self, start: &StartHeld) -> Option<AgentState> {
        let key = (start.identity.clone(), start.secret.0.clone());
        lock(&self.0).answers.get(&key).copied()
    }

    /// Keeps `state` while a settle of the start's own place runs.
    pub(crate) fn keep(&self, start: &StartHeld, state: AgentState) {
        let mut asked = lock(&self.0);
        if asked
            .settles
            .iter()
            .any(|place| place.holds(&start.identity))
        {
            let key = (start.identity.clone(), start.secret.0.clone());
            asked.answers.insert(key, state);
        }
    }

    /// Forgets the answer of the agent of `start`, and gives it.
    pub(crate) fn forget(&self, start: &StartHeld) -> Option<AgentState> {
        let key = (start.identity.clone(), start.secret.0.clone());
        lock(&self.0).answers.remove(&key)
    }

    /// Forgets every answer, as flume waited since.
    pub(crate) fn forget_all(&self) {
        lock(&self.0).answers.clear();
    }

    /// Keeps the answers of the agents of `held`'s place until the guard it
    /// gives drops, none of them from before.
    pub(crate) fn settles(&self, held: &HeldState) -> AskedWhile<'_> {
        let mut starts = held.stages.iter().filter_map(|stage| stage.start.as_ref());
        let place = PlaceNamed {
            short: held.place.short(),
            repository: starts.next().map(|start| start.identity.repository.clone()),
        };
        let mut asked = lock(&self.0);
        asked.answers.retain(|(agent, _), _| !place.holds(agent));
        asked.settles.push(place.clone());
        AskedWhile { asked: self, place }
    }
}

/// One settle's keeping of its terminal's answers.
pub(crate) struct AskedWhile<'a> {
    asked: &'a Asked,
    place: PlaceNamed,
}

impl Drop for AskedWhile<'_> {
    fn drop(&mut self) {
        let mut asked = lock(&self.asked.0);
        if let Some(at) = asked.settles.iter().position(|place| *place == self.place) {
            asked.settles.remove(at);
        }
        asked
            .answers
            .retain(|(agent, _), _| !self.place.holds(agent));
    }
}

/// The watch of an agent whose terminal no profile answers for: its sender
/// out of reach, naming why, and its wake never called.
pub(crate) struct Unreached(pub String);

impl Watch for Unreached {
    fn heard(&self) -> Heard {
        Heard::Lost {
            why: self.0.clone(),
        }
    }
}

impl Engine {
    /// Forgets what this pass read of the agent of `start`, whose answer it
    /// gives, and of git's history, before an act on that agent.
    pub(crate) fn acts_on(&self, start: &StartHeld) -> Option<AgentState> {
        self.history.anew();
        self.asked.forget(start)
    }

    /// Forgets what this pass read of every agent and of git's history, as
    /// flume waited since.
    pub(crate) fn reads_anew(&self) {
        self.history.anew();
        self.asked.forget_all();
    }

    /// The observation of `start`'s agent in the place `id`, read as deep
    /// as `look` says.
    pub fn observe(&self, id: &PlaceId, start: &StartHeld, look: Look) -> Observation {
        let life = self.life(id, start);
        match (look, life) {
            (Look::Whole, Observation::Lives { .. }) => Observation::Lives {
                doing: Some(self.doing(id, start)),
                said: Some(self.said(id, start)),
            },
            (_, life) => life,
        }
    }

    /// Reads every observation through `seen` while the guard it gives
    /// stands: a status's one memo of each start's life.
    pub(crate) fn seeing(&self, seen: Arc<Seen>) -> Seeing<'_> {
        let before = lock(&self.seen).replace(seen);
        Seeing {
            engine: self,
            before,
        }
    }

    /// Whether `start`'s agent lives, through the memo of the status the
    /// engine answers where it answers one, so that status observes it
    /// once.
    pub(crate) fn life(&self, id: &PlaceId, start: &StartHeld) -> Observation {
        let Some(seen) = lock(&self.seen).clone() else {
            let life = self.life_now(id, start);
            if life.exited() && !start.exited() {
                self.history.exit_heard(start);
            }
            return life;
        };
        let key = (start.identity.clone(), start.secret.0.clone());
        if let Some(life) = lock(&seen.0).get(&key) {
            return life.clone();
        }
        let life = self.life_now(id, start);
        let kept = lock(&seen.0).entry(key).or_insert(life).clone();
        kept
    }

    /// Whether `start`'s agent lives: coming up while flume's opening
    /// command runs; exited, never opened, where no agent was named once it
    /// ran no more and no unanswered open is recorded, since an open the
    /// terminal did not answer may have left an agent, which its watch says
    /// as a named one's does; its recorded exit, which is final; exited by the
    /// reboot where it began before the host's last boot, its terminal
    /// asked nothing; else what its watch heard, a watch with no sender yet
    /// coming up until its stage's limit passes from its start and exited,
    /// never renewed, after.
    fn life_now(&self, id: &PlaceId, start: &StartHeld) -> Observation {
        if self.opens(start) {
            return Observation::ComingUp;
        }
        if !start.named && start.unanswered.is_none() {
            return Observation::Exited {
                exit: Exit::NeverOpened,
            };
        }
        if let Some(observed) = start.observed.as_ref().filter(|_| start.exited()) {
            return observed.observation.clone();
        }
        // No process flume recorded outlives a reboot, whatever the
        // terminal brought back under the start's identity
        // (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
        if self
            .host
            .booted_at()
            .is_some_and(|booted| start.started_at < booted)
        {
            return Observation::Exited {
                exit: Exit::Rebooted,
            };
        }
        match self.heard(id, start) {
            Heard::Nothing => Observation::lives(),
            Heard::NotYet if self.host.now() >= start.started_at + self.limit_of(id, start) => {
                Observation::Exited {
                    exit: Exit::NeverRenewed,
                }
            }
            Heard::NotYet => Observation::ComingUp,
            Heard::Exited { exit } => Observation::Exited { exit },
            Heard::Lost { why } => Observation::Unknown { why },
        }
    }

    /// What cut off the agent of `start`, a start of the place `id` that is
    /// closed now as lost or never begun: the computer's stop, where the start
    /// began before its last boot; or its user's sign-out, where it began
    /// before their present sign-in and its agent does not live. None for any
    /// other end: for an exit that was recorded before the boot or the
    /// sign-in, for an agent that this process heard live, since that one
    /// outlived the sign-out, for one that its caller asked to stop, though
    /// it had not ended by then, and where flume host alone started again
    /// (a-lost-stage-waits-for-its-caller).
    pub(crate) fn cut_off(&self, id: &PlaceId, start: &StartHeld) -> Option<CutOff> {
        if start.stop_asked {
            return None;
        }
        let exited_at = start
            .observed
            .as_ref()
            .filter(|_| start.exited())
            .map(|observed| observed.at);
        let over = |stop: Seconds| {
            start.started_at < stop && exited_at.is_none_or(|exited_at| exited_at >= stop)
        };
        if self.host.booted_at().is_some_and(over) {
            return Some(CutOff::ComputerStopped);
        }
        if !self.host.signed_in_at().is_some_and(over) || !self.life(id, start).exited() {
            return None;
        }
        let key = (start.identity.clone(), start.secret.0.clone());
        let lived = lock(&self.watches.held)
            .get(&key)
            .is_some_and(|kept| kept.lived);
        (!lived).then_some(CutOff::UserSignedOut)
    }

    /// Whether a command of flume's opens `start`'s agent now: the one that
    /// its opening names lives, or, where a read of the place's events names
    /// their act in its place, this process began that act and it has no end.
    pub(crate) fn opens(&self, start: &StartHeld) -> bool {
        let opening = start.opening.as_ref();
        opening.is_some_and(|by| self.host.alive(by) || self.store.began(by))
    }

    /// The quiet limit of `start`'s stage, flume's own where its
    /// declaration sets none or the place is no longer read.
    fn limit_of(&self, id: &PlaceId, start: &StartHeld) -> Seconds {
        use crate::start::Starts;
        self.store
            .read(id)
            .and_then(|read| {
                let index = read.state.index_of(&start.identity)?;
                read.state.declared(index).quiet_limit
            })
            .unwrap_or(QUIET_LIMIT)
    }

    /// What the watch on `start`, a start of the place `id`, heard, arming it first where none is held; a
    /// watch whose sender an earlier settle read lost is dropped and armed
    /// again, the one read that may hear the exit at once.
    fn heard(&self, id: &PlaceId, start: &StartHeld) -> Heard {
        let settle = self.watches.settles.load(Ordering::SeqCst);
        let key = (start.identity.clone(), start.secret.0.clone());
        let mut lived = false;
        {
            let mut held = lock(&self.watches.held);
            if let Some(kept) = held.get_mut(&key) {
                let heard = kept.watch.heard();
                kept.lived |= matches!(heard, Heard::Nothing);
                lived = kept.lived;
                match (&heard, kept.lost_at) {
                    (Heard::Lost { .. }, Some(at)) if at < settle => {
                        held.remove(&key);
                    }
                    (Heard::Lost { .. }, None) => {
                        kept.lost_at = Some(settle);
                        return heard;
                    }
                    (Heard::Exited { .. }, _) => {
                        let (now, told) = (self.host.now(), kept.told.clone());
                        let start = &start.identity;
                        self.watches.reads_exit(id, start, now, &told);
                        return heard;
                    }
                    _ => return heard,
                }
            }
        }
        // Armed out of the lock, as arming is a bounded call on the
        // terminal; where another observation armed it meanwhile, its
        // watch is kept and this one dropped.
        let told = Arc::new(AtomicBool::new(false));
        let wake = self.watches.waker(id, &start.identity, &told);
        let watch = self.agent_on(start).watch(wake.clone());
        let heard = watch.heard();
        {
            let mut held = lock(&self.watches.held);
            if let Some(kept) = held.get(&key) {
                return kept.watch.heard();
            }
            let lost_at = matches!(heard, Heard::Lost { .. }).then_some(settle);
            held.insert(
                key,
                Kept {
                    watch,
                    lost_at,
                    lived: lived || matches!(heard, Heard::Nothing),
                    told: told.clone(),
                },
            );
        }
        // A terminal gives an agent that ended before its watch was armed a
        // watch that calls no wake. A settle of the start's own place that
        // armed it takes the exit now; any other reader hands the end on.
        if matches!(heard, Heard::Exited { .. }) {
            if lock(&self.settling).contains(id) {
                told.store(true, Ordering::SeqCst);
            } else if !told.load(Ordering::SeqCst) {
                wake();
            }
        }
        heard
    }

    /// What a living agent does, as its terminal reads it: asking only
    /// where its profile's mark says it asks, or its profile does not build
    /// asking; and stopped read as unknown, so it is not quiet.
    fn doing(&self, id: &PlaceId, start: &StartHeld) -> Doing {
        let agent = self.agent(&start.program);
        let folder = self.store.folder(id);
        match self.terminal_state(agent.as_deref(), &folder, start) {
            AgentState::Working => Doing::Working,
            AgentState::Waiting => Doing::Waiting,
            AgentState::Asking => Doing::Asking,
            AgentState::Stopped | AgentState::Unknown => Doing::Unknown,
        }
    }

    /// The observation whole from `life`, the start's life as one reading
    /// gave it, and `reading`, what a living agent does and said as a step
    /// or status read it, so its terminal is read once for both
    /// (one-observation-says-whether-a-starts-agent-lives).
    pub(crate) fn whole_with(
        &self,
        id: &PlaceId,
        start: &StartHeld,
        life: Observation,
        reading: &crate::reading::AgentReading,
    ) -> Observation {
        match life {
            Observation::Lives { .. } => Observation::Lives {
                doing: Some(match reading.state {
                    AgentState::Working => Doing::Working,
                    AgentState::Waiting => Doing::Waiting,
                    AgentState::Asking => Doing::Asking,
                    AgentState::Stopped | AgentState::Unknown => Doing::Unknown,
                }),
                said: Some(Said {
                    started: reading.started,
                    received: self.received_of(id, start),
                    asking: reading.asking,
                }),
            },
            life => life,
        }
    }

    /// What a living agent said, from its own record: its word that it
    /// started, its prompt's receipt and its asking, each as the settles
    /// read them; each unknown where no profile answers for its program.
    fn said(&self, id: &PlaceId, start: &StartHeld) -> Said {
        let Some(agent) = self.agent(&start.program) else {
            return Said {
                started: Reading::Unknown,
                received: Reading::Unknown,
                asking: Reading::Unknown,
            };
        };
        let folder = self.store.folder(id);
        Said {
            started: self.started(agent.as_ref(), id, start),
            received: self.received_of(id, start),
            asking: self.read_asking(agent.as_ref(), &folder, start),
        }
    }

    /// Whether the start's prompt was received: read where a settle read
    /// it, else from its profile where it builds received, else not yet.
    fn received_of(&self, id: &PlaceId, start: &StartHeld) -> Reading {
        let Some(agent) = self.agent(&start.program) else {
            return Reading::Unknown;
        };
        let folder = self.store.folder(id);
        if start.prompt.received_at.is_some() {
            Reading::Yes
        } else if agent.parts().builds(Part::Received) {
            match agent.received(&folder, &start.identity, &start.prompt.text) {
                Received::Received { .. } => Reading::Yes,
                Received::NotReceived { .. } => Reading::No,
                Received::Unknown => Reading::Unknown,
            }
        } else {
            Reading::No
        }
    }

    /// The start of a conversation's lost or never-begun stage, the
    /// place's current, whose pane holds an agent the terminal brought
    /// back, which flume left there for a person, and of such a stage's
    /// retry waiting beside it: its caller's stop ends it, and status gives
    /// it (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    pub(crate) fn left_agent<'a>(&self, held: &'a HeldState) -> Option<(usize, &'a StartHeld)> {
        let index = held.current?;
        let stage = &held.stages[index];
        let in_pane = stage.end.as_ref().is_some_and(|end| end.left_in_pane);
        let left = match stage.state {
            StageState::Lost | StageState::NeverBegun => in_pane,
            StageState::WaitingForRoom | StageState::NotReached => stage
                .room
                .as_ref()
                .and_then(|room| room.left.as_ref())
                .zip(stage.start.as_ref())
                .is_some_and(|(left, start)| *left == start.identity),
            _ => false,
        };
        let start = stage.start.as_ref().filter(|_| left)?;
        (self.stands(&held.place.id, start) != AgentState::Stopped).then_some((index, start))
    }

    /// Gives every watch `ends`, which takes the end of each agent that one
    /// hears exit or whose sender it loses: flume host's, which settles the
    /// end's place; none until it is set.
    pub fn on_exit(&self, ends: Ends) {
        *lock(&self.watches.ends) = Some(ends);
    }

    /// flume host's start, before it watches for anything else. It
    /// observes every start whose record holds no exit, in every place a
    /// tidy has not ended, arming each living one's watch, so each exit
    /// missed while no watch was armed, a reboot's among them, is heard at
    /// once (an-agent-lives-until-its-machine-sends-its-exit). It closes
    /// each start observed exited as it stood, through
    /// [`Engine::close_exited`], which takes no step of its place that
    /// reads the merge queue; writes each place where a start was observed
    /// unknown, said once; and starts the stages waiting for room once, on
    /// the room the closes freed. Before all that, it judges once more what
    /// its last run recorded in its last moments, by the stop that ended that
    /// run, which it keeps in memory for as long as it runs
    /// ([`Engine::judge_the_last_moments`])
    /// (every-step-of-a-start-reads-whether-its-agent-lives-first,
    /// a-start-holds-room-only-while-its-agent-lives, places-are-independent).
    pub fn on_host_start(&self) -> HostStarted {
        let mut started = HostStarted::default();
        let mut exited: BTreeMap<PlaceId, Vec<Identity>> = BTreeMap::new();
        let mut unknown: Vec<PlaceId> = vec![];
        // From here on memory holds every place.
        self.know_every();
        *lock(&self.watches.stopped) = self.stop_before();
        self.judge_the_last_moments();
        for held in self.known() {
            // A tidied place's tidy ended every agent of it.
            if matches!(held.phase, Phase::Tidied { .. }) {
                continue;
            }
            let id = &held.place.id;
            for start in held.stages.iter().filter_map(|stage| stage.start.as_ref()) {
                if start.exited() {
                    continue;
                }
                started.observed += 1;
                match self.observe(id, start, Look::Life) {
                    Observation::Exited { .. } => exited
                        .entry(id.clone())
                        .or_default()
                        .push(start.identity.clone()),
                    Observation::Unknown { .. } => {
                        started.unknown += 1;
                        if !unknown.contains(id) {
                            unknown.push(id.clone());
                        }
                    }
                    Observation::ComingUp | Observation::Lives { .. } => {}
                }
            }
        }
        for (id, identities) in &exited {
            started.closed += self.close_exited(id, identities);
        }
        for id in &unknown {
            self.record(id);
        }
        self.start_waiting();
        started
    }

    /// The stop that ended flume host's last run: the computer started again,
    /// or its user signed in, after that run wrote its end, and the system
    /// recorded a shutdown or a sign-out as it did. A run that wrote no end,
    /// as one that was killed, gives none, and neither does one that somebody
    /// ended by hand, however much later the computer did stop.
    fn stop_before(&self) -> Option<Stopped> {
        let ended = self.watched().filter(|watched| watched.own)?.ended?;
        let followed = |at: Option<Seconds>| at.filter(|at| *at > ended);
        let (until, by) = followed(self.host.booted_at())
            .map(|at| (at, CutOff::ComputerStopped))
            .or_else(|| followed(self.host.signed_in_at()).map(|at| (at, CutOff::UserSignedOut)))?;
        let from = ended.saturating_sub(STOP_TAKES);
        let to = ended.saturating_add(STOP_TAKES);
        let recorded = self.host.stopped_between(from, to);
        recorded.then_some(Stopped { ended, until, by })
    }

    /// Judges each place that flume host knows, as [`Engine::judge_place`]
    /// does. A stop asks every process to end at about one time, so an
    /// agent often ends before flume host, which then records its exit with
    /// nothing yet to explain it, and a terminal that ends fails what flume
    /// host asked it to open. Where nothing else does, the stage's
    /// question says now that the stop cut its agent off
    /// ([`CutOffFound::explains`]). flume host's start judges, and so does
    /// each of its looks, since a store that opened late gives its places only
    /// then
    /// (a-lost-stage-waits-for-its-caller,
    /// each-wait-of-a-place-on-its-caller-is-one-question).
    pub(crate) fn judge_the_last_moments(&self) {
        if lock(&self.watches.stopped).is_none() {
            return;
        }
        for held in self.known() {
            self.judge(&held);
        }
    }

    /// Judges once more the end of the stage that the place `id` waits on its
    /// caller for, where flume host's last run recorded it in its last moments
    /// and a stop ended that run. A place waits on one stage at a time, so of
    /// two that the stop cut off, each is judged once its place waits on it.
    pub(crate) fn judge_place(&self, id: &PlaceId) {
        if lock(&self.watches.stopped).is_none() {
            return;
        }
        if let Some(read) = self.store.read(id) {
            self.judge(&read.state);
        }
    }

    fn judge(&self, held: &HeldState) {
        use crate::start::Starts;
        let Some(Stopped { ended, until, by }) = *lock(&self.watches.stopped) else {
            return;
        };
        for start in held.stages.iter().filter_map(|stage| stage.start.as_ref()) {
            let found = CutOffFound {
                identity: start.identity.clone(),
                ended,
                until,
                by,
            };
            let index = held.index_of(&found.identity);
            if index.is_some_and(|index| found.explains(held, index)) {
                self.ask(&held.place.id, found);
            }
        }
    }

    /// Writes the observation of each start of the place `id` whose record
    /// holds no exit, where it differs from the record by its kind or why,
    /// never by its time alone, in one write; a watch whose exit it writes
    /// is dropped (flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now).
    /// The steps that read the observation take the close it implies; this
    /// writes what they read.
    pub(crate) fn record(&self, id: &PlaceId) {
        self.record_of(id, None);
    }

    /// [`Engine::record`] for the start under `only` alone, where it names
    /// one, as a close of that start writes what its watch heard.
    pub(crate) fn record_of(&self, id: &PlaceId, only: Option<&Identity>) {
        use crate::start::Starts;
        let Some(read) = self.store.read(id) else {
            return;
        };
        let seen: Vec<(Identity, Observation)> = read
            .state
            .live_starts()
            .filter(|(_, start)| only.is_none_or(|only| *only == start.identity))
            .filter_map(|(_, start)| {
                let observation = self.observe(id, start, Look::Life);
                let differs = start
                    .observed
                    .as_ref()
                    .is_none_or(|kept| kept.observation.differs(&observation));
                differs.then(|| (start.identity.clone(), observation))
            })
            .collect();
        if seen.is_empty() {
            return;
        }
        let written = self
            .ask(id, ObservationsRecorded { seen })
            .unwrap_or_default();
        for (identity, observation) in written {
            match &observation {
                Observation::Exited { .. } => self.forget_watch(&identity),
                // The one line of an unknown names the room the start
                // holds while it is (a-start-holds-room-only-while-its-agent-lives).
                Observation::Unknown { why } => {
                    let room = read
                        .state
                        .live_starts()
                        .find(|(_, start)| start.identity == identity)
                        .map(|(_, start)| room_words(&read.state.place.stream.name, start))
                        .unwrap_or_default();
                    self.log(&format!(
                        "the watch on the agent {identity}'s exit is out of reach: {why}; it holds room {room} until its exit is heard"
                    ));
                }
                Observation::ComingUp | Observation::Lives { .. } => {}
            }
        }
    }

    /// Ends every watch armed, as flume host stops.
    pub fn end_watches(&self) {
        let dropped = std::mem::take(&mut *lock(&self.watches.held));
        drop(dropped);
    }

    /// A settle begins: a watch whose sender an earlier settle read lost
    /// is armed again at its next observation.
    pub(crate) fn settle_begins(&self) {
        self.watches.settles.fetch_add(1, Ordering::SeqCst);
    }

    /// Drops the watch of `identity`: its exit is recorded, or its place
    /// tidied.
    pub(crate) fn forget_watch(&self, identity: &Identity) {
        self.watches.forget(identity);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::telemetry::tests::World;

    /// The place `fix--<name>` launched and settled until its stage began,
    /// over one engine, with its id and its start as held.
    fn begun(world: &World, engine: &Engine, name: &str) -> (PlaceId, StartHeld) {
        let id = world.launch(name);
        engine.settle(Some(&id));
        let held = world.store.held(&id).expect("the place");
        assert_eq!(held.stages[0].state, StageState::Begun, "{held:?}");
        (id, held.stages[0].start.clone().expect("its start"))
    }

    fn arms(world: &World, start: &StartHeld) -> usize {
        world
            .terminal
            .log
            .of("watch")
            .iter()
            .filter(|line| **line == format!("watch {}", start.identity))
            .count()
    }

    #[test]
    fn a_retry_that_names_its_question_runs_alone() {
        let watches = Watches::default();
        let (one, two) = (PlaceId::new("one"), PlaceId::new("two"));
        let named = watches.retries(&one, true).expect("the first");
        assert!(watches.retries(&one, true).is_none(), "another named");
        assert!(watches.retries(&one, false).is_none(), "one with no name");
        assert!(watches.retries(&two, true).is_some(), "another place's");
        drop(named);
        let first = watches.retries(&one, false).expect("one with no name");
        let second = watches.retries(&one, false).expect("another");
        drop(first);
        assert!(watches.retries(&one, true).is_none(), "one is under way");
        drop(second);
        assert!(watches.retries(&one, true).is_some(), "none is under way");
    }

    /// caller-acts' "A question answered since a retry read it": the write of a
    /// retry whose question another one answered takes nothing.
    #[test]
    fn a_retry_whose_question_was_answered_writes_nothing() {
        let world = World::new();
        let engine = world.engine();
        let (id, start) = begun(&world, &engine, "one");
        world.terminal.kill(&start.identity);
        engine.settle(Some(&id));
        let lost = world.store.held(&id).expect("the place");
        let waiting = lost.waiting.expect("it waits");
        let question = crate::drive::wait_key(&waiting.on).expect("a question");
        let taken = || crate::machine::asks::requests::RetryTaken {
            made: None,
            question: Some(question.clone()),
            stage: Some(0),
            words: None,
            by: None,
            forced: false,
            answer: None,
            wait: None,
        };
        let first = engine.ask_or_why(&id, taken()).expect("the store takes it");
        assert!(matches!(first, Some(Ok(_))), "{first:?}");
        let after = world.store.held(&id).expect("the place");
        let second = engine.ask_or_why(&id, taken()).expect("the store reads");
        let why = second.expect("the place").expect_err("a second retry");
        assert!(why.contains("it was answered"), "{why}");
        assert_eq!(world.store.held(&id), Some(after), "the place's state");
    }

    #[test]
    fn observe_a_start_coming_up_while_its_opening_runs() {
        let world = World::new();
        let engine = world.engine();
        let (id, mut start) = begun(&world, &engine, "one");
        start.named = false;
        start.opening = Some(world.host.command());
        assert_eq!(
            engine.observe(&id, &start, Look::Whole),
            Observation::ComingUp
        );
        start.opening = Some("a command that is gone".into());
        assert_eq!(
            engine.observe(&id, &start, Look::Life),
            Observation::Exited {
                exit: Exit::NeverOpened
            },
            "its opening gone with no agent named"
        );
        start.opening = None;
        assert_eq!(
            engine.observe(&id, &start, Look::Life),
            Observation::Exited {
                exit: Exit::NeverOpened
            },
            "no agent named and no opening"
        );
    }

    #[test]
    fn observe_a_living_agent_by_its_watch_armed_once() {
        let world = World::new();
        let engine = world.engine();
        let (id, start) = begun(&world, &engine, "one");
        assert!(start.named, "the open named its agent");
        world.terminal.log.clear();
        let engine = world.engine();
        assert_eq!(
            engine.observe(&id, &start, Look::Life),
            Observation::lives()
        );
        world
            .terminal
            .set_state(&start.identity, AgentState::Working);
        assert_eq!(
            engine.observe(&id, &start, Look::Whole),
            Observation::Lives {
                doing: Some(Doing::Working),
                said: Some(Said {
                    started: Reading::Yes,
                    received: Reading::Yes,
                    asking: Reading::No,
                }),
            }
        );
        assert_eq!(arms(&world, &start), 1, "one arm for its observations");
        assert!(engine.watches.holds(&start.identity));
        assert!(
            world.agent.log.of("live").is_empty() && world.terminal.log.of("process").is_empty(),
            "no process read and no agent asked whether it lives"
        );
    }

    /// stage-runs' "An agent's exit SHALL end what is known of it".
    #[test]
    fn an_exit_forgets_the_last_known_state() {
        let world = World::new();
        let engine = world.engine();
        let (id, start) = begun(&world, &engine, "one");
        world
            .terminal
            .set_state(&start.identity, AgentState::Working);
        engine.observe(&id, &start, Look::Whole);
        assert_eq!(engine.watches.last_known(&start), AgentState::Working);
        let mut again = start.clone();
        again.secret = Secret("another start's".into());
        assert_eq!(
            engine.watches.last_known(&again),
            AgentState::Unknown,
            "a start of the same identity made again"
        );
        world.terminal.kill(&start.identity);
        engine.settle(Some(&id));
        assert_eq!(
            engine.watches.last_known(&start),
            AgentState::Unknown,
            "once its exit is written"
        );
    }

    #[test]
    fn observe_a_pane_read_stopped_before_its_exit_as_living_and_unknown() {
        let world = World::new();
        let engine = world.engine();
        let (id, start) = begun(&world, &engine, "one");
        assert_eq!(
            engine.observe(&id, &start, Look::Life),
            Observation::lives()
        );
        world.terminal.hold_exit(&start.identity);
        world.terminal.kill(&start.identity);
        let Observation::Lives { doing, .. } = engine.observe(&id, &start, Look::Whole) else {
            panic!("a pane read stopped before its exit is heard reads living");
        };
        assert_eq!(doing, Some(Doing::Unknown), "not quiet");
        world
            .terminal
            .send_exit(&start.identity, Exit::Code { code: 3 });
        assert_eq!(
            engine.observe(&id, &start, Look::Whole),
            Observation::Exited {
                exit: Exit::Code { code: 3 }
            }
        );
    }

    #[test]
    fn observe_a_recorded_exit_with_no_watch_armed() {
        let world = World::new();
        let (id, mut start) = begun(&world, &world.engine(), "one");
        let engine = world.engine();
        start.observed = Some(Observed {
            observation: Observation::Exited { exit: Exit::Gone },
            at: 1,
        });
        world.terminal.log.clear();
        assert_eq!(
            engine.observe(&id, &start, Look::Whole),
            Observation::Exited { exit: Exit::Gone }
        );
        assert_eq!(arms(&world, &start), 0, "no watch armed on a recorded exit");
        // A record of it living is overridden by what its watch hears.
        start.observed = Some(Observed {
            observation: Observation::lives(),
            at: 1,
        });
        world.terminal.kill(&start.identity);
        assert_eq!(
            engine.observe(&id, &start, Look::Life),
            Observation::Exited { exit: Exit::Gone }
        );
    }

    #[test]
    fn observe_a_start_begun_before_the_hosts_boot_as_exited_by_the_reboot() {
        let world = World::new();
        let (id, start) = begun(&world, &world.engine(), "one");
        world.host.reboot();
        world
            .terminal
            .set_state(&start.identity, AgentState::Working);
        world.terminal.log.clear();
        let engine = world.engine();
        assert_eq!(
            engine.observe(&id, &start, Look::Whole),
            Observation::Exited {
                exit: Exit::Rebooted
            },
            "exited whatever its terminal answers"
        );
        assert!(
            world.terminal.log.calls().is_empty(),
            "no watch armed and its terminal asked nothing: {:?}",
            world.terminal.log.calls()
        );
        assert!(!engine.watches.holds(&start.identity));
    }

    /// The agent-observation spec's scenario "A start begun after the
    /// boot".
    #[test]
    fn observe_a_start_begun_after_the_hosts_boot_by_its_watch() {
        let world = World::new();
        world.host.reboot();
        let engine = world.engine();
        let (id, start) = begun(&world, &engine, "one");
        assert_eq!(
            engine.observe(&id, &start, Look::Life),
            Observation::lives()
        );
        assert!(engine.watches.holds(&start.identity), "by its watch");
    }

    #[test]
    fn observe_a_watch_with_no_sender_coming_up_until_its_limit() {
        let world = World::new();
        let engine = world.engine();
        let (id, start) = begun(&world, &engine, "one");
        world.terminal.no_sender(&start.identity);
        assert_eq!(
            engine.observe(&id, &start, Look::Life),
            Observation::ComingUp
        );
        world
            .host
            .advance(start.started_at + QUIET_LIMIT - world.host.now());
        assert_eq!(
            engine.observe(&id, &start, Look::Life),
            Observation::Exited {
                exit: Exit::NeverRenewed
            }
        );
    }

    #[test]
    fn observe_a_lost_sender_unknown_and_arm_it_again_at_the_next_settle() {
        let world = World::new();
        let engine = world.engine();
        let (id, start) = begun(&world, &engine, "one");
        let before = arms(&world, &start);
        assert_eq!(
            engine.observe(&id, &start, Look::Life),
            Observation::lives()
        );
        world.terminal.lose(&start.identity);
        let lost = Observation::Unknown {
            why: flume_fakes::FAKE_LOST.into(),
        };
        assert_eq!(engine.observe(&id, &start, Look::Life), lost);
        world.terminal.reach(&start.identity);
        assert_eq!(
            engine.observe(&id, &start, Look::Life),
            lost,
            "lost until the settle after"
        );
        assert_eq!(arms(&world, &start), before);
        engine.settle_begins();
        assert_eq!(
            engine.observe(&id, &start, Look::Life),
            Observation::lives()
        );
        assert_eq!(
            arms(&world, &start),
            before + 1,
            "armed again at the next settle"
        );
        engine.forget_watch(&start.identity);
        assert!(!engine.watches.holds(&start.identity));
    }

    #[test]
    fn observe_each_exit_names_its_start_and_its_place() {
        let world = World::new();
        let engine = world.engine();
        let (id, start) = begun(&world, &engine, "one");
        assert_eq!(
            engine.observe(&id, &start, Look::Life),
            Observation::lives()
        );
        let (other, second) = begun(&world, &engine, "two");
        assert_eq!(
            engine.observe(&other, &second, Look::Life),
            Observation::lives()
        );
        let heard: Arc<Mutex<Vec<AgentEnd>>> = Arc::default();
        let hears = heard.clone();
        engine.on_exit(Arc::new(move |end| lock(&hears).push(end)));
        world.terminal.kill(&start.identity);
        assert_eq!(
            *lock(&heard),
            [AgentEnd {
                place: id.clone(),
                start: start.identity.clone(),
            }],
            "the end of the one start, taken by what was set after its arm"
        );
        assert_eq!(
            engine.observe(&id, &start, Look::Life),
            Observation::Exited { exit: Exit::Ended }
        );
    }

    /// The settling spec's scenario "An agent that ended while flume host was
    /// down".
    #[test]
    fn an_exit_found_as_its_watch_is_armed_is_no_fault() {
        let world = World::new();
        let (one, first) = begun(&world, &world.engine(), "one");
        let (two, second) = begun(&world, &world.engine(), "two");
        world.host.restart();
        world.terminal.kill(&first.identity);
        let engine = world.engine();
        let heard: Arc<Mutex<Vec<AgentEnd>>> = Arc::default();
        let hears = heard.clone();
        engine.on_exit(Arc::new(move |end| lock(&hears).push(end)));
        assert_eq!(engine.on_host_start().closed, 1);
        let end = AgentEnd {
            place: one,
            start: first.identity,
        };
        assert_eq!(*lock(&heard), [end], "handed on once, by the host's start");
        // The second's watch is lost with its agent, and its place's own
        // settle arms the next one.
        engine.forget_watch(&second.identity);
        world.terminal.kill(&second.identity);
        lock(&heard).clear();
        engine.settle(Some(&two));
        assert_eq!(*lock(&heard), [], "the settle took it");
        let later = world.host.now() + 60;
        assert_eq!(engine.watches.never_told(later), [], "no fault");
    }

    #[test]
    fn a_start_that_ends_stopped_lets_go_of_its_claimed_hibernation() {
        // The end that a command's run and an agent of a stage that works no
        // more get. No command's run hibernates, so the claim is an agent's.
        let world = World::new();
        let engine = world.engine();
        let (id, start) = begun(&world, &engine, "one");
        let claimed = crate::machine::asks::runs::HibernationClaimed {
            index: 0,
            identity: start.identity.clone(),
            why: HibernatedBy::Caller,
        };
        assert_eq!(engine.ask_or_why(&id, claimed), Ok(Some(true)));
        let stopped = crate::machine::asks::runs::StartEnds::Stopped;
        let ended = engine.end_start_or_why(&id, &start.identity, stopped, None);
        assert_eq!(ended, Ok(()), "the core takes its own write");
        let held = world.store.held(&id).expect("the place");
        let recorded = held.stages[0].start.as_ref().expect("its start");
        assert_eq!(held.stages[0].state, StageState::Stopped);
        assert!(recorded.hibernated.is_none(), "{recorded:?}");
    }

    #[test]
    fn a_callers_stop_adds_no_end_to_a_stage_that_its_agents_exit_ended() {
        // A caller's stop read the stage starting, and closed its agent. The
        // settle of that exit ended the stage before the stop wrote.
        let world = World::new();
        let engine = world.engine();
        let (id, start) = begun(&world, &engine, "one");
        let of = &start.identity;
        let stopped = crate::machine::asks::runs::StartEnds::PlaceOver;
        assert_eq!(engine.end_start_or_why(&id, of, stopped, None), Ok(()));
        let read = StageEnd {
            screen: Some("the agent waits".into()),
            ..StageEnd::default()
        };
        let by_caller = crate::machine::asks::runs::StartEnds::StoppedByCaller;
        let ended = engine.end_start_or_why(&id, of, by_caller, Some(read));
        assert_eq!(ended, Ok(()), "the stop is not refused");
        let held = world.store.held(&id).expect("the place");
        assert_eq!(held.stages[0].state, StageState::Stopped);
        assert_eq!(held.stages[0].end, None);
    }

    #[test]
    fn a_rounds_wait_that_writes_an_exit_drops_its_watch() {
        // A stage that waits on the person's round once its agent exited
        // writes the exit with the round, and drops the start's watch as
        // every write of an exit does, rather than keeping it until the
        // place is tidied.
        let world = World::new();
        let engine = world.engine();
        let (id, start) = begun(&world, &engine, "one");
        assert_eq!(
            engine.observe(&id, &start, Look::Life),
            Observation::lives()
        );
        assert!(engine.watches.holds(&start.identity));
        world.terminal.kill(&start.identity);
        assert_eq!(engine.wait_on_round(&id, 0, &start, false), Ok(true));
        let held = world.store.held(&id).expect("the place");
        let recorded = held.stages[0].start.as_ref().expect("its start");
        assert!(recorded.exited(), "{recorded:?}");
        assert!(
            !engine.watches.holds(&start.identity),
            "its watch dropped with its exit"
        );
    }

    #[test]
    fn the_host_start_arms_each_start_whose_record_holds_no_exit() {
        let world = World::new();
        let (one, first) = begun(&world, &world.engine(), "one");
        let (two, second) = begun(&world, &world.engine(), "two");
        world.engine().update(&two, |held| {
            if let Some(start) = held.stages[0].start.as_mut() {
                start.observed = Some(Observed {
                    observation: Observation::Exited { exit: Exit::Gone },
                    at: 1,
                });
            }
            crate::Step::Write(())
        });
        world.terminal.log.clear();
        let engine = world.engine();
        engine.on_host_start();
        assert_eq!(arms(&world, &first), 1, "{one:?}'s start");
        assert_eq!(
            arms(&world, &second),
            0,
            "a start whose record holds its exit"
        );
        assert!(engine.watches.holds(&first.identity));
    }

    /// The settling spec's scenario "The host start frees room for what
    /// waits".
    #[test]
    fn the_host_start_closes_each_exited_start_and_starts_what_waits() {
        let world = World::new();
        world.host.set_bound(Some(2));
        let (one, first) = begun(&world, &world.engine(), "one");
        let (three, third) = begun(&world, &world.engine(), "three");
        // The first fix's code was starting when flume host stopped: its
        // agent had not said it started.
        world.store.again(&one, |held| {
            held.stages[0].state = StageState::Starting;
            if let Some(start) = held.stages[0].start.as_mut() {
                flume_fakes::not_begun(start);
            }
        });
        world.agent.set_started(&first.identity, Reading::No);
        let two = world.launch("two");
        world.engine().settle(Some(&two));
        assert_eq!(
            world.store.held(&two).expect("two").stages[0].state,
            StageState::WaitingForRoom
        );
        world.host.restart();
        world.terminal.kill(&first.identity);
        world.terminal.lose(&third.identity);
        world.terminal.log.clear();
        world.telemetry.clear();
        let engine = world.engine();
        let started = engine.on_host_start();
        let one_held = world.store.held(&one).expect("one");
        assert_eq!(one_held.stages[0].state, StageState::NeverBegun);
        assert!(
            one_held.stages[0]
                .start
                .as_ref()
                .is_some_and(StartHeld::exited),
            "its exit written"
        );
        assert!(
            world.store.held(&two).expect("two").stages[0]
                .state
                .running(),
            "the waiting fix's code started"
        );
        let third_held = world.store.held(&three).expect("three");
        assert_eq!(
            third_held.stages[0]
                .start
                .as_ref()
                .and_then(|start| start.observed.as_ref())
                .map(|observed| observed.observation.clone()),
            Some(Observation::Unknown {
                why: flume_fakes::FAKE_LOST.into()
            })
        );
        assert_eq!(
            world
                .telemetry
                .events()
                .iter()
                .filter(|event| *event == "agent unknown")
                .count(),
            1,
            "the unknown said once"
        );
        assert_eq!(world.terminal.log.count("close"), 0, "nothing stopped");
        assert_eq!(
            started,
            HostStarted {
                observed: 2,
                closed: 1,
                unknown: 1
            }
        );
    }

    /// The settling spec's scenario "The host start waits on no merge
    /// queue".
    #[test]
    fn the_host_start_waits_on_no_merge_queue() {
        let world = World::new();
        let (id, start) = begun(&world, &world.engine(), "one");
        world
            .git
            .commit(crate::telemetry::tests::REPOSITORY, "fix/one", &["fix.rs"]);
        world.host.restart();
        world.terminal.kill(&start.identity);
        world.queue.log.clear();
        let engine = world.engine();
        engine.on_host_start();
        let held = world.store.held(&id).expect("the place");
        assert_eq!(held.stages[0].state, StageState::Delivered);
        assert!(
            held.stages[0].start.as_ref().is_some_and(StartHeld::exited),
            "its exit written"
        );
        assert_eq!(engine.queue().running, 0, "its room free");
        assert!(
            world.queue.log.calls().is_empty(),
            "the merge queue asked {:?}",
            world.queue.log.calls()
        );
        world.engine().settle(Some(&id));
        assert_eq!(
            world.queue.log.count("submit"),
            1,
            "the settle after submits it: {:?}",
            world.queue.log.calls()
        );
    }
}
