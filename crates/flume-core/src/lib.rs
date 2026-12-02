//! flume's one core (60): a launch makes one place and starts, holds or
//! leaves waiting its first stage; each stage starts one fresh agent with
//! its prompt filled; a stage ends only on its deliverable read at one
//! head, its agent's stop-short or a conversation's finish; a settle
//! moves a place on and submits a landing kind's place; the caller's acts
//! and status answer as Part A says; and a tidy removes what is over.
//! The engine reaches every tool through the seams alone (core.1, core.2)
//! and keeps its state in the store (core.16).

mod accounts;
mod acts;
pub mod address;
mod agent_acts;
mod answer;
pub mod atoms;
mod base;
mod batch;
mod chart;
mod close;
mod clues;
mod deliver;
pub mod deliveries;
pub mod drive;
mod effects;
mod end;
mod ends;
mod fixes;
mod glob;
mod hand;
mod held;
mod hibernate;
mod kinds_lock;
mod launch;
mod line;
mod list;
mod live;
pub mod machine;
pub mod message;
mod open;
mod open_sessions;
mod own;
mod pending;
mod prompt;
mod reading;
mod readings;
mod relay;
mod repository;
mod room;
mod settings;
mod settle;
pub use settle::Round;
mod spent;
mod standing;
mod standing_role;
mod start;
mod start_record;
mod status;
mod submit;
mod telemetry;
mod terminals;
mod tidy;
mod uncarried;
mod unsettled;
mod wait;
mod wake;

pub use accounts::{FRESH, NONE_REPORTED, NO_WINDOWS, THRESHOLD};
pub use acts::{Answering, Retry};
pub use answer::*;
pub use ends::{confirm_command, end_words, notice, notice_to, what_ended};
pub use fixes::cause_words;
pub use held::{location_digest, Commit};
pub use kinds_lock::{KindsLock, LockOf};
pub use line::NOT_ITS_AGENT;
pub use machine::{Asked, Outcome, Readings, Refused, Request, StopShortRead};
pub use own::shaped_as_credential;
pub use prompt::{group_name, way_to_stop_short, KINDS_WORDS, ONE_WAY_TO_ASK};
pub use relay::{RelayEnded, RelayLine, RelayLink, RelayNext};
pub use repository::{KindLands, MergeQueueBound, RepositoryStatus};
pub use start_record::{
    variable_digest, AGENT_VARIABLE, PLACE_VARIABLE, STAGE_VARIABLE, TERMINALS_OWN,
};
pub use wait::{session_words, WaitFor, WAIT_POLL};

use flume_seams::{
    Agent, Binding, Change, DriveStore, History, Host, MergeQueue, Place, PlaceRecord, Resolver,
    Seconds, Settings, Store, Telemetry, Terminal,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard};

/// A stage's quiet limit where its declaration sets none (44).
pub const QUIET_LIMIT: Seconds = 30 * 60;

/// How long an agent that stopped short is kept open for its answer
/// where no layer gives a `keep_open`: flume's own one hour, the default
/// layer's, written in whole hours (32, 198).
pub const KEEP_OPEN: Seconds = 60 * 60;
const _: () = assert!(
    KEEP_OPEN.is_multiple_of(60 * 60),
    "KEEP_OPEN is whole hours"
);

/// How long a conversation of a stage whose kind hibernates it may be
/// quiet before a settle hibernates it, where no layer gives a
/// `hibernate_after`: flume's own one hour, the default layer's, written
/// in whole hours (32, 212).
pub const HIBERNATE_AFTER: Seconds = 60 * 60;
const _: () = assert!(
    HIBERNATE_AFTER.is_multiple_of(60 * 60),
    "HIBERNATE_AFTER is whole hours"
);

/// How long after each sending flume reads whether a prompt was
/// received (38).
pub const RECEIVED_WITHIN: Seconds = 60;

/// How long a message waits for its agent where its caller gives no bound
/// (54).
pub const MESSAGE_BOUND: Seconds = 10 * 60;

/// How long a command waits on a readiness its act began beside the
/// place's task.
pub const READY_BOUND: Seconds = 60 * 60;

/// How often a command that waits on an agent reads it again.
pub const POLL: Seconds = 5;

/// What the statement leaves to flume's own default and the engine is
/// built with, holding no value of its own (design 10): the agent's
/// settings where no other layer gives them (32), and the
/// send-backs a kind allows where it sets none (23, 112).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Defaults {
    pub settings: Settings,
    pub send_backs: u32,
}

/// The repositories and bases whose queue a command, or a round of settles,
/// drove a round of.
pub type Steps = Arc<Mutex<BTreeSet<(String, String)>>>;

/// Where an act of one place makes another, a role's run its wake
/// launches or a base place's fix: flume host runs that make in the new
/// place's own task, the calling task waiting on it, so no two tasks
/// decide one place's events (`flume-host-decides-each-places-events-in-turn`).
pub trait Elsewhere: Send + Sync {
    /// The place `launch` makes, as [`Engine::make_place_here`] makes it,
    /// made in that place's task, its make begun; or why not.
    fn make_place(
        &self,
        launch: &flume_seams::Launch,
        role: Option<&str>,
        fix_of: Option<&flume_seams::FixOf>,
        checkouts: Option<&[flume_seams::CheckoutHeld]>,
    ) -> Result<flume_seams::HeldState, String>;

    /// How many commits of the place at `location` its edge has heard of,
    /// read before a read of the place that [`Elsewhere::after_commit`]
    /// waits on, so no commit between the two is missed.
    fn commits(&self, location: &str) -> u64;

    /// Does `then` once the place at `location` has a commit after the
    /// count `seen`, or a minute has passed with none, as a backstop
    /// (`residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop`):
    /// the edge's wait, so no core call waits on another place.
    fn after_commit(&self, location: &str, seen: u64, then: After);

    /// Runs `open`, the open of a start another place's act claimed, with
    /// an engine of its own in the task of the place at `location`, after
    /// the work before it there; it returns at once, so two places opening
    /// each other's starts wait on neither.
    fn open_in(&self, location: &str, open: Box<dyn FnOnce(&Engine) + Send>);
}

/// The engine, built over a resolver from profile names to seams, the
/// host's terminal and store, flume's store for the host's drive, git's
/// history and the host, and the telemetry it hands its signals to, which
/// sends nothing where it is given none. It reads each place from flume's
/// store and commits each act's events there
/// (each-place-is-a-state-machine-built-from-its-events).
pub struct Engine {
    resolver: Arc<dyn Resolver>,
    terminal: Arc<dyn Terminal>,
    store: Arc<dyn Store>,
    drive: Arc<dyn DriveStore>,
    history: Arc<dyn History>,
    host: Arc<dyn Host>,
    defaults: Defaults,
    telemetry: Arc<dyn Telemetry>,
    /// The repositories and bases whose queue this command drove a round
    /// of, each at most once, shared by the engines of one round of
    /// settles.
    stepped: Steps,
    /// Whether the engine runs a reaction to a change, which drives no
    /// merge queue a round: the watch's settles and a caller's do.
    reacting: std::sync::atomic::AtomicBool,
    /// The host's deliveries as this engine last read or wrote them, and
    /// what they owe, kept while their version stands (43; core.15).
    reading: Arc<Mutex<deliveries::Reading>>,
    /// Each material read or written, by its digest, kept while the engine
    /// runs, since a material never changes.
    materials: Mutex<BTreeMap<String, Vec<u8>>>,
    /// Each material written, by its place's id in the store and its
    /// digest: a material is written once to each place's folder.
    written: Mutex<BTreeSet<(String, String)>>,
    /// The id of the request being asked, where a command asked one.
    asking: Mutex<Option<String>>,
    /// The event of the request being asked, by its place's id in flume's
    /// store, until its act's first commit of that place carries it, so a
    /// request its act refuses before it commits commits nothing.
    pending: Mutex<Option<(String, Commit)>>,
    /// The store's words refusing the commit that carried the asked
    /// request, after which its act commits nothing more.
    halted: Mutex<Option<String>>,
    /// Where an act on another place runs: flume host's task for that
    /// place. An engine given none acts on no other place.
    elsewhere: Option<Arc<dyn Elsewhere>>,
    /// The store's words refusing the last commit, until an act answers
    /// with them.
    refusal: Mutex<Option<String>>,
    /// Each side effect this engine began, shared with the other engines
    /// of the act it serves.
    begun: Begun,
}

/// The side effects the engines of one act began, each by its place and
/// its key, as each engine's `EffectBegun` was committed: what the act's
/// command awaits.
#[derive(Clone, Default)]
pub struct Begun(Arc<Mutex<Vec<(flume_seams::PlaceId, String)>>>);

impl Begun {
    /// The keys of the effects begun on `place`.
    pub fn of(&self, place: &flume_seams::PlaceId) -> BTreeSet<String> {
        lock(&self.0)
            .iter()
            .filter(|(at, _)| at == place)
            .map(|(_, key)| key.clone())
            .collect()
    }

    /// Records the effect `key` begun on `place`.
    pub(crate) fn add(&self, place: &flume_seams::PlaceId, key: &str) {
        lock(&self.0).push((place.clone(), key.to_string()));
    }
}

/// What the edge does once a place it watches has a commit:
/// [`Elsewhere::after_commit`].
pub enum After {
    /// The reaction of the place at this location, which runs each of its
    /// open effects again.
    React(String),
    /// This work, with an engine of its own, in the task of the place at
    /// this location.
    Run(String, Box<dyn FnOnce(&Engine) + Send>),
}

/// The engines' shared reading of the host's deliveries, kept while their
/// version stands.
#[derive(Clone, Default)]
pub struct DeliveriesRead(Arc<Mutex<deliveries::Reading>>);

/// A repository's id from its common git directory's path: the first
/// twelve hex digits of the path's SHA-256 (33, C.4).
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
/// [`SIDE_BY_SIDE`] threads, as status reads places (58); a panic in one
/// read is the caller's, as it would be read in turn.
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

/// The seams a place's binding resolved to (105).
pub(crate) struct Bound {
    pub place: Arc<dyn Place>,
    pub change: Option<Arc<dyn Change>>,
    pub merge_queue: Option<Arc<dyn MergeQueue>>,
}

impl Engine {
    pub fn new(
        resolver: Arc<dyn Resolver>,
        terminal: Arc<dyn Terminal>,
        store: Arc<dyn Store>,
        drive: Arc<dyn DriveStore>,
        history: Arc<dyn History>,
        host: Arc<dyn Host>,
        defaults: Defaults,
    ) -> Engine {
        Engine {
            resolver,
            terminal,
            store,
            drive,
            history,
            host,
            defaults,
            telemetry: Arc::new(flume_seams::telemetry::Off),
            stepped: Steps::default(),
            reacting: std::sync::atomic::AtomicBool::new(false),
            reading: Arc::default(),
            materials: Mutex::default(),
            written: Mutex::default(),
            asking: Mutex::default(),
            pending: Mutex::default(),
            halted: Mutex::default(),
            elsewhere: None,
            refusal: Mutex::default(),
            begun: Begun::default(),
        }
    }

    /// flume's store for the host's drive, which the engine reads each
    /// place from and commits each act's events to.
    pub fn drive(&self) -> &Arc<dyn DriveStore> {
        &self.drive
    }

    /// The engine handing its signals to `telemetry` (216, 217; design
    /// 6).
    pub fn with_telemetry(self, telemetry: Arc<dyn Telemetry>) -> Engine {
        Engine { telemetry, ..self }
    }

    /// An engine for the next call over the same seams, the same host and
    /// the same telemetry, as flume host builds one for each call, sharing
    /// this one's reading of the host's deliveries: nothing else of this
    /// one's calls carried, and no act on another place's task until it is
    /// given one.
    pub fn again(&self) -> Engine {
        Engine::new(
            self.resolver.clone(),
            self.terminal.clone(),
            self.store.clone(),
            self.drive.clone(),
            self.history.clone(),
            self.host.clone(),
            self.defaults.clone(),
        )
        .with_telemetry(self.telemetry.clone())
        .with_deliveries_read(self.deliveries_read())
    }

    /// This engine's reading of the host's deliveries, which the engines
    /// flume host builds for its calls share, so a settle reads them whole
    /// again only once another wrote them.
    pub fn deliveries_read(&self) -> DeliveriesRead {
        DeliveriesRead(self.reading.clone())
    }

    /// The engine sharing the reading of the host's deliveries `read`.
    pub fn with_deliveries_read(self, read: DeliveriesRead) -> Engine {
        Engine {
            reading: read.0,
            ..self
        }
    }

    /// The engine driving each queue a round at most once with the other
    /// engines `stepped` is shared with: the engines of one round of
    /// settles, each place's in its own task.
    pub fn with_steps(self, stepped: Steps) -> Engine {
        Engine { stepped, ..self }
    }

    /// The engine recording each side effect it begins in `begun`, shared
    /// with the other engines of the act it serves.
    pub fn with_begun(self, begun: Begun) -> Engine {
        Engine { begun, ..self }
    }

    /// The engine making each other place an act makes through
    /// `elsewhere`, in that place's own task.
    pub fn with_elsewhere(self, elsewhere: Arc<dyn Elsewhere>) -> Engine {
        Engine {
            elsewhere: Some(elsewhere),
            ..self
        }
    }

    pub fn defaults(&self) -> &Defaults {
        &self.defaults
    }

    /// The seams a repository's binding names (105, core.3): an unbound
    /// place seam is the one that needs nothing beyond git, bound with the
    /// merge queue profile's data by the resolver, and an unbound change
    /// or merge queue stays unbound.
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
        Ok(Bound {
            place,
            change,
            merge_queue,
        })
    }

    /// The seams of a place's binding as its launch resolved it (21).
    pub(crate) fn bound(&self, place: &PlaceRecord) -> Result<Bound, String> {
        self.bind(&place.materials.repository, &place.materials.binding)
    }

    /// The agent profile a stage's settings name by its program (32,
    /// 105).
    pub(crate) fn agent(&self, program: &str) -> Option<Arc<dyn Agent>> {
        self.resolver.agent(program)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_fakes::*;
    use flume_seams::{
        Binding, Declared, HeldState, Kind, KindSettings, PlaceId, Readiness, Revision,
    };
    use std::collections::BTreeMap;

    pub(crate) fn record(binding: Binding) -> PlaceRecord {
        let kind = Kind {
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
            statechart: None,
        };
        PlaceRecord {
            id: PlaceId::new("/r/places/fix--one"),
            materials: flume_seams::Materials {
                repository: "/r".into(),
                location: "/r/places/fix--one".into(),
                kind: kind.clone(),
                kind_from: None,
                binding,
                brief: None,
                settings: BTreeMap::new(),
                every_stage: Settings::default(),
                repository_settings: KindSettings::default(),
                repository_agents: Settings::default(),
                fixes_as: None,
            }
            .into(),
            location_digest: crate::location_digest(&PlaceId::new("/r/places/fix--one")),
            repository_key: "0a1b2c3d4e5f".into(),
            address: None,
            kind: flume_seams::KindHeld::of(&kind, None),
            declared: Declared::Flume,
            name: "one".into(),
            branch: "fix/one".into(),
            base: "main".into(),
            base_revision: Revision::new("c1"),
            base_from: None,
            mark: None,
            hold: vec![],
            hold_submission: false,
            hold_words: BTreeMap::new(),
            recipients: vec![],
            recipients_from: None,
            stream: flume_seams::StreamHeld {
                name: flume_seams::DEFAULT_STREAM.into(),
                from: flume_seams::StreamFrom::Default,
            },
            intent: flume_seams::IntentKey::Launch {
                name: "one".into(),
                digest: "d1".into(),
            },
            fix_of: None,
            token: None,
            checkouts: Vec::new(),
        }
    }

    /// Sets `held` up in flume's store, as a test commits events to set a
    /// place up: its materials written, its launch's request and the
    /// reading that gives the rest of its state, its trace named from its
    /// location where it names none (seam-fakes).
    pub(crate) fn set_up(drive: &dyn flume_seams::DriveStore, store: &dyn Store, held: &HeldState) {
        let mut held = held.clone();
        if held.place.materials.location != held.place.id.0 {
            let location = held.place.id.0.clone();
            held.place
                .materials
                .edit(|materials| materials.location = location);
        }
        held.place.location_digest = crate::location_digest(&held.place.id);
        let trace = held.trace.get_or_insert_with(|| flume_seams::TraceHeld {
            trace: flume_seams::digest_of(held.place.id.0.as_bytes())[..32].to_string(),
            span: "b7ad6b7169203331".into(),
            from: 1,
            ended: None,
        });
        let id = trace.trace.clone();
        held.each_material(&mut |slot| {
            if slot.slot_read() {
                store
                    .write_material(&id, &slot.slot_bytes())
                    .expect("a material");
            }
        });
        // Its launch's request, its make's outcome, its first stage's
        // start begun and opened, its stop-short, and the move it waits on
        // its caller for: the events of a place as far as a test sets it.
        let mut facts = vec![
            crate::Commit::of("v1.LaunchAsked")
                .with("request", &id)
                .with("by", "set up")
                .with("record", &held.place)
                .with("priority", held.priority)
                .with("stall_after", held.stall_after)
                .with_some("role", held.role.as_ref())
                .with("trace", &held.trace),
            crate::Commit::of("v1.PlaceMade"),
        ];
        let stage = &held.stages[0];
        if let Some(start) = &stage.start {
            facts.push(
                crate::Commit::of("v1.EffectBegun")
                    .with(
                        "effect",
                        serde_json::json!({
                            "act": "start",
                            "key": "start/3",
                            "stage": stage.name,
                            "index": 0,
                            "identity": start.identity,
                            "span": start.span.clone().unwrap_or_else(|| "0".repeat(16)),
                            "account": null,
                            "mode": null,
                            "effort": null,
                            "settings": start.settings.digest(),
                        }),
                    )
                    .with("start", start)
                    .with("starts", stage.starts),
            );
            facts.push(
                crate::Commit::of("v1.AgentStarted")
                    .with("effect", "start/3")
                    .of_start(&held, 0)
                    .with("opened", false),
            );
            if stage.state == flume_seams::StageState::EndedShort {
                let words = stage
                    .end
                    .as_ref()
                    .and_then(|end| end.words.clone())
                    .unwrap_or_else(|| "Which base?".into());
                facts.push(
                    crate::Commit::of("v1.NeedsSaid")
                        .with(
                            "request",
                            flume_seams::digest_of(b"needs")[..32].to_string(),
                        )
                        .of_start(&held, 0)
                        .with("words", words)
                        .with("needs", flume_seams::StopKind::NeedsAnswer)
                        .with(
                            "made",
                            flume_seams::Material::new(Vec::<flume_seams::Made>::new()),
                        ),
                );
            }
        }
        if stage.start.is_none() && stage.state != flume_seams::StageState::NotReached {
            // The place's current stage, as waiting for room makes it.
            if held.current == Some(0) {
                facts.push(
                    crate::Commit::of("v1.RoomAwaited")
                        .of_stage(&held, 0)
                        .with("room", stage.room.clone().unwrap_or_default()),
                );
            }
            facts.push(
                crate::Commit::of("v1.StageEnded")
                    .of_start(&held, 0)
                    .with("state", stage.state)
                    .with_some("end", stage.end.as_ref())
                    .with("counts_cleared", false),
            );
        }
        if let Some(waiting) = &held.waiting {
            facts.push(
                crate::Commit::of("v1.WaitingRead")
                    .with("waiting", waiting)
                    .with("moved", false),
            );
        }
        let mut events = vec![];
        for fact in facts {
            let (name, fields, materials) = fact.into_parts();
            for (_, bytes) in &materials {
                store.write_material(&id, bytes).expect("a material");
            }
            events.push(
                flume_seams::place_event(name, &id, 1, fields).expect("an event of the set-up"),
            );
        }
        drive.commit(&events).expect("the place set up");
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
            Arc::new(flume_fakes::FakeDriveStore::default()),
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
