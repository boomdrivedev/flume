//! flume's one core, which every surface answers from
//! (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
//! A launch makes one place and starts, holds or leaves waiting its first
//! stage. Each stage starts one fresh agent with its prompt filled. A
//! stage ends only on its deliverable read at one head, its agent's
//! stop-short or a conversation's finish. A settle moves a place on and
//! submits a landing kind's place. The caller's acts and status answer
//! the caller, and a tidy removes what is over. The engine reaches every tool through
//! the seams alone (code-outside-a-profile-names-no-tool), and keeps its
//! state in the store
//! (flume-keeps-its-held-state-on-its-host-outside-every-repository).

mod accounts;
mod acts;
pub mod address;
mod again;
mod agent_acts;
pub mod amendments;
mod answer;
mod answer_takes;
pub mod atoms;
mod base;
mod batch;
mod chart;
mod clones;
mod close_requests;
mod clues;
pub mod command;
mod context;
mod deliver;
pub mod deliveries;
pub mod doors;
mod drafts;
pub mod drive;
mod elaborations;
mod end;
mod ends;
mod fixes;
mod glob;
mod held;
mod hibernate;
mod history_once;
mod holds;
mod joined;
mod kinds_lock;
mod launch;
mod launch_ids;
mod launches;
mod line;
mod list;
mod live;
mod live_controls;
pub mod machine;
mod member_messages;
mod merge_requests;
pub mod message;
mod notes;
mod observe;
mod offers;
mod open;
mod open_sessions;
mod own;
mod parted;
mod parts;
mod pending;
mod prompt;
mod proposed;
mod question_moves;
mod reading;
mod readings;
mod refresh;
mod relay;
mod repository;
mod requests;
mod room;
mod round;
mod said;
mod sending;
mod set_up;
mod settings;
mod settle;
mod spent;
mod standing;
mod standing_role;
mod start;
mod start_given;
mod start_record;
mod status;
mod subject;
mod submit;
mod take;
mod talk_round;
mod telemetry;
mod terminals;
mod tidy;
mod turned;
mod typed;
mod uncarried;
mod under_way;
mod unread;
mod unsettled;
mod wait;
mod wake;
mod wakes;
mod withdraw;
mod worktree_claims;

pub use accounts::{FRESH, NONE_REPORTED, NO_WINDOWS, RESET_NEAR, THRESHOLD};
pub use acts::{Answering, Retry};
pub use agent_acts::ANSWER_RECORDED_WITHIN;
pub use answer::*;
pub use answer_takes::take_words;
pub use close_requests::{close_cause, ClosesDone};
pub use context::ContextsUnread;
pub use deliveries::DeliveriesRead;
pub use ends::{carried_item, confirm_command, end_words, notice, notice_of, what_ended};
pub use fixes::cause_words;
pub use held::Step;
pub use joined::{Clock, HeldStates, Joined, Read, Remembered, SharedState, Standing, Writes};
pub use kinds_lock::{HeldKind, KindsHeld, KindsLock, LockOf};
pub use launch::{Cause, Lack, Lacking, PARAMS_FILE};
pub use line::{notes_words, wait_word, NOT_ITS_AGENT};
pub use live_controls::ControlsDone;
pub use member_messages::{MemberMessagesDone, Signature};
pub use merge_requests::{MergeAsk, MergesDone};
pub use observe::{HostStarted, Look, Watches};
pub use offers::{looks_again, LeaseLapses, OffersDecided, LOOKS_AGAIN};
pub use own::shaped_as_credential;
pub use parts::{
    FinishedAsked, Form, HostPart, PartsAsked, PlacePart, PlacesAsked, RepositoryAsked, StatusParts,
};
pub use prompt::{
    group_name, standing_prompt, way_to_stop_short, AMENDED, INTENT_AGAIN, KINDS_WORDS,
    LAYERS_APART, ONE_WAY_TO_ASK, WORDS_GIVEN,
};
pub use question_moves::{MemberMove, MovesDone};
pub use refresh::Refresh;
pub use relay::{
    GivenAsked, GivenLine, GivenRefused, RelayEnded, RelayLine, RelayLink, RelayNext, RelayStands,
    SizeAsked, PLACE_ENDED,
};
pub use repository::{KindLands, MergeQueueBound, RepositoryPart, RepositoryStatus};
pub use room::{HostCapacity, StreamCapacity, WaitingStage};
pub use settle::{Settled, WatchBegun};
pub use start_given::{MessageGiven, MessageKind, SessionGiven, StartGiven, SECRETS_HIDDEN};
pub use start_record::{
    read_record, record_path, variable_digest, AGENT_VARIABLE, CONFLICT_REVISION_VARIABLE,
    OF_ONE_START, PLACE_ID_VARIABLE, PLACE_VARIABLE, RECIPIENT_VARIABLE, RECORD_VARIABLE,
    STAGE_VARIABLE, TELEMETRYS_OWN, TERMINALS_OWN,
};
pub use turned::TAKE_GONE;
pub use typed::question_notes;
pub use under_way::UnderWay;
pub use wait::{session_words, unread_lines, WaitFor, WAIT_POLL};
pub use wakes::{ClaimsAt, QueueChanges};
pub use worktree_claims::WorktreeClaims;

use flume_seams::{
    Agent, Binding, Change, ClaimStore, Claims, DriveStore, DriveStores, Fetcher, HeldClaims,
    History, Host, MergeQueue, Place, PlaceId, PlaceRecord, Resolver, Seconds, Settings, Store,
    Submitter, Telemetry, Terminal,
};
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, MutexGuard};

/// A stage's quiet limit where its declaration sets none
/// (a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended).
pub const QUIET_LIMIT: Seconds = 30 * 60;

/// How long an agent that stopped short is kept open for its answer
/// where no layer gives a `keep_open`: flume's own one hour, the default
/// layer's, written in whole hours
/// (an-agent-that-needs-an-answer-is-kept-open-for-a-time).
pub const KEEP_OPEN: Seconds = 60 * 60;
const _: () = assert!(
    KEEP_OPEN.is_multiple_of(60 * 60),
    "KEEP_OPEN is whole hours"
);

/// How long a conversation of a stage whose kind hibernates it may be
/// quiet before a settle hibernates it, where no layer gives a
/// `hibernate_after`: flume's own one hour, the default layer's, written
/// in whole hours
/// (a-stage-that-hibernates-ends-its-agent-and-keeps-its-session-for-a-resume).
pub const HIBERNATE_AFTER: Seconds = 60 * 60;
const _: () = assert!(
    HIBERNATE_AFTER.is_multiple_of(60 * 60),
    "HIBERNATE_AFTER is whole hours"
);

/// How long after each sending flume reads whether a prompt was
/// received (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
pub const RECEIVED_WITHIN: Seconds = 60;

/// How long apart the first and last settles that read an agent waiting
/// lie before its own work is read none, where its profile does not build
/// own work (flume-runs-every-program-its-terminal-can-start-under-a-profile).
pub const OWN_WORK_AFTER: Seconds = 60;

/// How long an answer waits for the agent kept open to take it
/// (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
pub const ANSWER_BOUND: Seconds = 10 * 60;

/// How often a command that waits on an agent reads it again.
pub const POLL: Seconds = 5;

/// The defaults that the engine is built with, so the engine holds no
/// value of its own: the agent's settings where no other layer gives them
/// (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order),
/// and the send-backs a kind allows where it sets none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Defaults {
    pub settings: Settings,
    pub send_backs: u32,
}

/// The engine, built for one command over a resolver from profile names
/// to seams, the host's terminal and store, git's history and the host,
/// and the telemetry it hands its signals to, which sends nothing where
/// it is given none (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says).
pub struct Engine {
    resolver: Arc<dyn Resolver>,
    terminal: Arc<dyn Terminal>,
    /// The store seam's profile joined with flume's store, which every
    /// read of a place goes through (each-event-of-a-place-holds-its-own-facts,
    /// a-read-document-gives-no-fact-of-flumes-store-before-its-join).
    store: Arc<joined::Joined>,
    /// flume's stores of the drives the host serves, which the join reads
    /// each place of in the store of its drive, and which the core commits
    /// each place's events to, in the store of its drive
    /// (a-places-drive-is-the-one-its-launch-names).
    drives: Arc<dyn DriveStores>,
    /// Git's history, which a pass over a place reads once.
    history: history_once::HistoryOnce,
    host: Arc<dyn Host>,
    /// The host's fetcher, through which each act reads the head of its
    /// base and a launch records a default branch the copy lacks; none in
    /// an engine built with none, which refuses each act's read of its
    /// base (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    fetcher: Option<Arc<dyn Fetcher>>,
    defaults: Defaults,
    telemetry: Arc<dyn Telemetry>,
    /// The repositories and bases whose queue this command drove a round
    /// of, each at most once: the engine's own, or one watch's settle's,
    /// which flume host gives the core of each place that settle begins.
    stepped: Stepped,
    /// The places whose settle this engine holds the host's lock of, so a
    /// settle that settles its own place again takes it no second time
    /// (flume-host-decides-each-places-events-in-turn).
    settling: Mutex<BTreeSet<PlaceId>>,
    /// The places that this engine is dropping, or ending as done, whose
    /// work the settle before the act neither submits nor ends by itself
    /// (a-drop-or-a-done-makes-the-work-over).
    ending: Mutex<BTreeSet<PlaceId>>,
    /// Where flume host runs a launch's readiness beside the task of its
    /// place; none in an engine that runs it within the launch, as the
    /// engine over the fakes and each command's do
    /// (a-readiness-runs-beside-its-places-task).
    beside: Option<Beside>,
    /// Each store's delivery events as they were last read, and what one
    /// reading of them owes: flume host's one memory, which it gives every
    /// engine it builds, or the engine's own
    /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it,
    /// a-reader-keeps-its-own-position).
    reading: Arc<DeliveriesRead>,
    /// The claims of the hand-overs in flight, which flume host holds and
    /// every other process reaches through its socket; an engine built
    /// with none holds its own in its memory
    /// (flume-host-holds-the-claims-of-hand-overs-in-flight).
    claims: Arc<dyn Claims>,
    /// flume host, which makes each claim of a place's worktree, each
    /// submit, each take and each release for every other process; none
    /// in flume host's own engine, and in one a test builds, which make
    /// each act themselves (a-worktree-names-its-one-submitter).
    submitter: Option<Arc<dyn Submitter>>,
    /// Each place's worktree claim as the engine that makes the acts
    /// remembers it: flume host's one memory, which it gives every engine
    /// it builds, or the engine's own.
    worktree_claims: Arc<WorktreeClaims>,
    /// Each lease's expiry flume host said a place waits on: flume host's
    /// one memory, which it gives every engine it builds, or the engine's
    /// own.
    lapses: Arc<LeaseLapses>,
    /// Each stage that waits since a source of its context could not be asked:
    /// flume host's one memory, which it gives every engine it builds, or
    /// the engine's own.
    unread_contexts: Arc<ContextsUnread>,
    /// The watch armed on each start's agent's exit, and the wake each
    /// calls: flume host's one memory, which it gives every engine it
    /// builds, or the engine's own
    /// (an-agent-lives-until-its-machine-sends-its-exit).
    watches: Arc<Watches>,
    /// The queues of flume host's places, which take each turn of a place;
    /// none in an engine that takes them itself.
    turns: Option<Arc<dyn machine::queue::Turns>>,
    /// The memo of each start's life that the status this engine answers
    /// now reads through, so it reads each start's watch once; none
    /// outside a status (one-observation-says-whether-a-starts-agent-lives).
    seen: Mutex<Option<Arc<observe::Seen>>>,
    /// What the terminal answered of the agents of the place that this
    /// engine settles now, none outside a settle.
    asked: observe::Asked,
    /// What a settle that names no place read of the branches with nothing
    /// submitted, none outside such a settle.
    unsubmitted: submit::Unsubmitted,
    /// Takes in what a place's agent left for flume host, which a step
    /// calls once it reads the agent exited and before it judges the
    /// start, and a stop-short before it reads its prompt's receipt; none in an engine whose agents leave nothing
    /// (every-step-of-a-start-reads-whether-its-agent-lives-first).
    left: Option<Left>,
}

/// The repositories and bases whose queue a command, or one watch's
/// settle, drove a round of.
pub type Stepped = Arc<Mutex<BTreeSet<(String, String)>>>;

/// How flume host takes in what the agent of a place left in the place's
/// folder: it gives what it refused, in words for flume's log. It can be
/// called within the place's settle, so it neither settles nor waits on a settle.
pub type Left = Arc<dyn Fn(&Engine, &PlaceId) -> Vec<String> + Send + Sync>;

/// How flume host runs work beside the task of a place: it runs each piece
/// given it in a core of its own, a launch's readiness and its conclusion
/// among them (a-readiness-runs-beside-its-places-task).
pub type Beside = Arc<dyn Fn(Box<dyn FnOnce(&Engine) + Send>) + Send + Sync>;

/// A repository's id from its common git directory's path: the first
/// twelve hex digits of the path's SHA-256. An agent's identity names it
/// (each-agent-carries-an-identity-that-no-other-live-agent-carries).
pub fn repository_id(common_dir: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(common_dir.as_bytes())
        .iter()
        .take(6)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The guard of the engine's own state, read through a panic a caller
/// caught.
pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// How many reads status runs at once, each on a thread of its own.
const SIDE_BY_SIDE: usize = 8;

/// `read` of each of `items`, in their order, read side by side on up to
/// [`SIDE_BY_SIDE`] threads, as status reads places. A panic in one read
/// is the caller's, as it would be read in turn.
pub(crate) fn side_by_side<T: Sync, R: Send>(items: &[T], read: impl Fn(&T) -> R + Sync) -> Vec<R> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    let threads = SIDE_BY_SIDE.min(items.len());
    if threads < 2 {
        return items.iter().map(read).collect();
    }
    let next = AtomicUsize::new(0);
    let mut read_each: Vec<Option<R>> = items.iter().map(|_| None).collect();
    std::thread::scope(|scope| {
        let reading: Vec<_> = (0..threads)
            .map(|_| {
                scope.spawn(|| {
                    let mut done = vec![];
                    loop {
                        let at = next.fetch_add(1, Ordering::Relaxed);
                        let Some(item) = items.get(at) else {
                            return done;
                        };
                        done.push((at, read(item)));
                    }
                })
            })
            .collect();
        for thread in reading {
            let done = thread
                .join()
                .unwrap_or_else(|panic| std::panic::resume_unwind(panic));
            for (at, value) in done {
                read_each[at] = Some(value);
            }
        }
    });
    read_each
        .into_iter()
        .map(|value| value.expect("every item is read by one thread"))
        .collect()
}

/// The seams a place's binding resolved to.
pub(crate) struct Bound {
    pub place: Arc<dyn Place>,
    pub change: Option<Arc<dyn Change>>,
    pub merge_queue: Option<Arc<dyn MergeQueue>>,
    /// The claims profile the binding names, which only a stage that
    /// proposes reaches (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
    pub claims: Option<Arc<dyn ClaimStore>>,
}

/// What reads the decisions that stand in a statechart's state, whether its run
/// is over, and which stages at work end it, by the kind's own files.
fn standing_by(resolver: &Arc<dyn Resolver>) -> joined::Standing {
    let resolver = resolver.clone();
    Arc::new(move |kind, held| {
        let of = kind.statechart.as_ref()?;
        let charts = resolver.kinds().read_statechart(of, &held.template).ok()?;
        let state = held.state.state();
        let decisions = weir_engine::decisions(&charts.chart, &charts.templates, &state).ok()?;
        let over = chart::is_over(&charts.chart, &state);
        Some(machine::state::StandingRead {
            decisions: flume_seams::DecisionHeld::of(&decisions),
            over,
            last: chart::last_at_work(of, &charts, &state),
        })
    })
}

/// The time of `host`, an id that it draws for each change, and the home
/// folder of its user.
fn clock_of(host: &Arc<dyn Host>) -> Clock {
    let host = host.clone();
    Arc::new(move || {
        let drawn = machine::materials::fingerprint(&host.secret().0);
        (host.now(), drawn[..32].to_string(), host.login("HOME"))
    })
}

impl Engine {
    /// The engine over its seams: `store`, the store seam's profile,
    /// read joined with `drives`, flume's stores of the host's drives,
    /// through which every process reaches them
    /// (each-event-of-a-place-holds-its-own-facts, reads-go-through-the-resident).
    pub fn new(
        resolver: Arc<dyn Resolver>,
        terminal: Arc<dyn Terminal>,
        store: Arc<dyn Store>,
        drives: Arc<dyn DriveStores>,
        history: Arc<dyn History>,
        host: Arc<dyn Host>,
        defaults: Defaults,
    ) -> Engine {
        let standing = standing_by(&resolver);
        let joined = Joined::new(store, drives.clone(), standing, clock_of(&host));
        Engine {
            resolver,
            terminal,
            store: Arc::new(joined),
            drives,
            history: history_once::HistoryOnce::new(history),
            host,
            fetcher: None,
            defaults,
            telemetry: Arc::new(flume_seams::telemetry::Off),
            stepped: Stepped::default(),
            settling: Mutex::default(),
            ending: Mutex::default(),
            beside: None,
            reading: Arc::default(),
            claims: Arc::new(HeldClaims::default()),
            submitter: None,
            worktree_claims: Arc::default(),
            lapses: Arc::default(),
            unread_contexts: Arc::default(),
            watches: Arc::default(),
            turns: None,
            seen: Mutex::default(),
            asked: observe::Asked::default(),
            unsubmitted: submit::Unsubmitted::default(),
            left: None,
        }
    }

    /// The engine driving a round of each repository's base at most once
    /// with every other engine given `stepped`, as the core of each place
    /// one watch's settle begins in flume host drives one, so a watch's
    /// settle drives each base once whatever task settles each place.
    pub fn with_stepped(self, stepped: Stepped) -> Engine {
        Engine { stepped, ..self }
    }

    /// The engine running each launch's readiness through `beside`, beside
    /// the task of its place, as flume host's settles do
    /// (a-readiness-runs-beside-its-places-task).
    pub fn with_beside(self, beside: Beside) -> Engine {
        Engine {
            beside: Some(beside),
            ..self
        }
    }

    /// The engine taking in through `left` what a place's agent left, once
    /// a step reads that agent exited or the agent stops short, as flume
    /// host's own do.
    pub fn with_left(self, left: Left) -> Engine {
        Engine {
            left: Some(left),
            ..self
        }
    }

    /// Takes in what the agent of the place `id` left before its exit, so
    /// the step that heard the exit reads the agent's record whole. The
    /// exit can be heard before flume host takes in the agent's last
    /// messages.
    pub(crate) fn take_left(&self, id: &PlaceId) {
        if let Some(left) = &self.left {
            for words in left(self, id) {
                self.log(&words);
            }
        }
    }

    /// The engine reading each act's base through `fetcher`, the host's
    /// fetcher, which the host's configuration names
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    pub fn with_fetcher(self, fetcher: Arc<dyn Fetcher>) -> Engine {
        Engine {
            fetcher: Some(fetcher),
            ..self
        }
    }

    /// The host's fetcher the engine was built with; refused, naming that
    /// it has none, for an engine built with none, so a builder that
    /// forgets it fails at once and never reads a copy that may lag
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    pub(crate) fn fetcher(&self) -> Result<&dyn Fetcher, String> {
        self.fetcher.as_deref().ok_or_else(|| {
            "this engine was built with no fetcher, so it reads no base for an act".to_string()
        })
    }

    /// The engine asking `submitter`, flume host's socket's client, for
    /// each claim of a place's worktree, each submit, each take and each
    /// release, making none of them itself
    /// (a-worktree-names-its-one-submitter).
    pub fn with_submitter(self, submitter: Arc<dyn Submitter>) -> Engine {
        Engine {
            submitter: Some(submitter),
            ..self
        }
    }

    /// The engine as flume host's own, making each claim, submit, take and
    /// release itself, whatever submitter it was built with
    /// (a-worktree-names-its-one-submitter).
    pub fn without_submitter(self) -> Engine {
        Engine {
            submitter: None,
            ..self
        }
    }

    /// The engine keeping each place's worktree claim in `worktree_claims`,
    /// flume host's one memory, shared by every engine it builds.
    pub fn with_worktree_claims(self, worktree_claims: Arc<WorktreeClaims>) -> Engine {
        Engine {
            worktree_claims,
            ..self
        }
    }

    /// The engine keeping each lease's expiry it said a place waits on in
    /// `lapses`, flume host's one memory, shared by every engine it builds.
    pub fn with_lease_lapses(self, lapses: Arc<LeaseLapses>) -> Engine {
        Engine { lapses, ..self }
    }

    /// The engine keeping each stage that waits on a source of its context in
    /// `unread_contexts`, flume host's one memory, shared by every engine it
    /// builds.
    pub fn with_unread_contexts(self, unread_contexts: Arc<ContextsUnread>) -> Engine {
        Engine {
            unread_contexts,
            ..self
        }
    }

    /// The engine keeping each start's watch in `watches`, flume host's
    /// one memory, shared by every engine it builds, so a watch armed by
    /// one settle is read by the next.
    pub fn with_watches(self, watches: Arc<Watches>) -> Engine {
        Engine { watches, ..self }
    }

    /// The engine keeping what it read of each store's deliveries, and what
    /// they owe, in `reading`, flume host's one memory, shared by every
    /// engine it builds, so each store is read from 0 once
    /// (a-reader-keeps-its-own-position).
    pub fn with_deliveries_read(self, reading: Arc<DeliveriesRead>) -> Engine {
        Engine { reading, ..self }
    }

    /// The engine keeping the held state each read of a place joins in
    /// `states`, flume host's one memory, shared by every engine it builds,
    /// so a place whose document and facts stand is joined once.
    pub fn with_held_states(self, states: Arc<HeldStates>) -> Engine {
        Engine {
            store: Arc::new(self.store.with_states(states)),
            ..self
        }
    }

    /// The engine whose turns of places the queues `turns` take.
    pub fn with_turns(self, turns: Arc<dyn machine::queue::Turns>) -> Engine {
        Engine {
            turns: Some(turns),
            ..self
        }
    }

    /// The engine reaching the claims of the hand-overs in flight through
    /// `claims`: flume host's own, or its socket's client
    /// (flume-host-holds-the-claims-of-hand-overs-in-flight).
    pub fn with_claims(self, claims: Arc<dyn Claims>) -> Engine {
        Engine { claims, ..self }
    }

    /// The engine handing its signals to `telemetry`
    /// (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
    pub fn with_telemetry(self, telemetry: Arc<dyn Telemetry>) -> Engine {
        Engine { telemetry, ..self }
    }

    /// The engine reaching flume's stores through `drives`, every read of
    /// a place joined with the store of its drive and every event of a
    /// place committed to it.
    pub fn with_drives(self, drives: Arc<dyn DriveStores>) -> Engine {
        Engine {
            store: Arc::new(self.store.with_drives(drives.clone())),
            drives,
            ..self
        }
    }

    /// flume's store of the drive of `place`, which holds its events
    /// (a-places-drive-is-the-one-its-launch-names).
    pub(crate) fn drive_of(&self, place: &PlaceRecord) -> Arc<dyn DriveStore> {
        self.drives.store(drive::drive_of(place))
    }

    pub fn defaults(&self) -> &Defaults {
        &self.defaults
    }

    /// The seams a repository's binding names. An unbound place seam is
    /// the one that needs nothing beyond git, bound with the merge queue
    /// profile's data by the resolver. An unbound change or merge queue
    /// stays unbound (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
    pub(crate) fn bind(&self, repository: &str, binding: &Binding) -> Result<Bound, String> {
        let place =
            self.resolver
                .place(repository, binding)
                .ok_or_else(|| match &binding.place {
                    Some(name) => format!(
                        "no place profile is named {name}; the place profiles there are: {}",
                        self.resolver.place_profiles().join(", ")
                    ),
                    None => "no place profile needs nothing beyond git".to_string(),
                })?;
        let change = match &binding.change {
            Some(name) => Some(
                self.resolver
                    .change(name)
                    .ok_or_else(|| format!("no change profile is named {name}"))?,
            ),
            None => None,
        };
        let merge_queue = match &binding.merge_queue {
            Some(name) => Some(
                self.resolver
                    .merge_queue(name)
                    .ok_or_else(|| format!("no merge queue profile is named {name}"))?,
            ),
            None => None,
        };
        let claims = match &binding.claims {
            Some(name) => Some(
                self.resolver
                    .claims(name)
                    .ok_or_else(|| format!("no claims profile is named {name}"))?,
            ),
            None => None,
        };
        Ok(Bound {
            place,
            change,
            merge_queue,
            claims,
        })
    }

    /// The seams of a place's binding as its launch resolved it
    /// (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
    pub(crate) fn bound(&self, place: &PlaceRecord) -> Result<Bound, String> {
        self.bind(&place.repository, &place.binding)
    }

    /// The agent profile a stage's settings name by its program.
    pub(crate) fn agent(&self, program: &str) -> Option<Arc<dyn Agent>> {
        self.resolver.agent(program)
    }
}

/// This crate by the name that the file of the tests' places knows it by.
#[cfg(test)]
extern crate self as flume_core;

#[cfg(test)]
// The conformance suite uses more of it than these tests.
#[allow(dead_code)]
#[path = "../../flume-conformance/src/kept.rs"]
pub(crate) mod kept;

#[cfg(test)]
mod tests {
    use super::*;
    use flume_fakes::*;
    use flume_seams::{Binding, Declared, Kind, KindSettings, PlaceId, Readiness};
    use std::collections::BTreeMap;

    pub(crate) fn record(binding: Binding) -> PlaceRecord {
        PlaceRecord {
            params: None,
            claims_origin: None,
            launch_id: None,
            elaboration: None,
            take_up: None,
            title: None,
            goals: None,
            intent_brief: None,
            rules: vec![],
            notes_of: None,
            id: PlaceId::new("/r/places/fix--one"),
            repository: "/r".into(),
            address: None,
            kind: Kind {
                name: "fix".into(),
                version: 1,
                branch_prefix: "fix".into(),
                starts_unready: true,
                lands: true,
                agents: KindSettings::default(),
                stages: vec![],
                label: None,
                fix: None,
                fix_limit: None,
                lands_as: None,
                statechart: None,
            },
            declared: Declared::Flume,
            kind_from: None,
            name: "one".into(),
            branch: "fix/one".into(),
            base: "main".into(),
            base_revision: flume_fakes::commit(1),
            base_from: None,
            location: "/r/places/fix--one".into(),
            binding,
            brief: None,
            mark: None,
            settings: BTreeMap::new(),
            every_stage: Settings::default(),
            repository_settings: KindSettings::default(),
            repository_agents: Settings::default(),
            recipients: vec![],
            recipients_from: None,
            stream: flume_seams::StreamHeld {
                name: flume_seams::DEFAULT_STREAM.into(),
                from: flume_seams::StreamFrom::Default,
                selector: None,
                control: None,
            },
            intent: flume_seams::IntentKey::Launch {
                name: "one".into(),
                digest: "d1".into(),
            },
            fix_of: None,
            fixes_as: None,
            token: None,
            checkouts: Vec::new(),
            drive: "local".into(),
        }
    }

    #[test]
    fn the_engine_is_built_over_the_resolver_and_the_hosts_seams() {
        let git = FakeGit::new();
        let host = Arc::new(FakeHost::default());
        let kinds = Arc::new(FakeKinds::default());
        let resolver = Arc::new(FakeResolver::new(kinds));
        let place = Arc::new(FakePlace::new(git.clone()));
        resolver.bind_no_tool_place(place.clone());
        resolver.bind_place("trees", place);
        resolver.bind_merge_queue("queue", Arc::new(FakeMergeQueue::new(git.clone())));
        let defaults = Defaults {
            settings: Settings {
                program: Some("agent".into()),
                ..Settings::default()
            },
            send_backs: 2,
        };
        let engine = Engine::new(
            resolver,
            Arc::new(FakeTerminal::new(host.clone())),
            Arc::new(FakeStore::default()),
            Arc::new(FakeDriveStores::default()),
            Arc::new(FakeHistory::new(git)),
            host,
            defaults.clone(),
        );
        assert_eq!(engine.defaults(), &defaults);
        let unbound = engine.bound(&record(Binding::default())).ok().unwrap();
        assert!(unbound.change.is_none() && unbound.merge_queue.is_none());
        let bound = engine
            .bound(&record(Binding {
                place: Some("trees".into()),
                change: None,
                merge_queue: Some("queue".into()),
                claims: None,
            }))
            .ok()
            .unwrap();
        assert!(bound.merge_queue.is_some());
        let unknown = engine.bound(&record(Binding {
            place: Some("other".into()),
            ..Binding::default()
        }));
        assert!(unknown.is_err());
        assert!(engine.agent("agent").is_none());
        let _ = Readiness::default();
    }
}
