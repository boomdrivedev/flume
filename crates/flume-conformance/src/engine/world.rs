//! The fakes an engine scenario runs over, bound for one repository, and
//! the engine built over them.

use super::driven::{Driven, Host as WorldHost};
use crate::fake_harness::flumes_own;
use flume_core::{Answer, Defaults, Engine};
use flume_fakes::*;
use flume_seams::*;
use std::sync::Arc;

pub const REPOSITORY: &str = "/repository";

/// The recipient the calling command's environment names in every
/// world, so a launch that names none takes it (7, 193): the session no
/// terminal holds until a scenario adds it, its ends left pending.
pub const CALLER: &str = "caller";

/// Every fake, the resolver over them, and an engine for one command.
pub struct World {
    pub git: Arc<FakeGit>,
    pub host: Arc<FakeHost>,
    pub place: Arc<FakePlace>,
    pub kinds: Arc<FakeKinds>,
    pub change: Arc<FakeChange>,
    /// The terminal the engine is built with, the resolver's `fake`.
    pub terminal: Arc<FakeTerminal>,
    /// The resolver's `fake-window`, the fake host's terminal app where
    /// neither a stream nor the host names one.
    pub window: Arc<FakeWindow>,
    pub agent: Arc<FakeAgent>,
    pub queue: Arc<FakeMergeQueue>,
    pub store: Arc<FakeStore>,
    /// flume's store for the host's drive, which every engine of the
    /// world reads each place from and commits each act's events to
    /// (each-place-is-a-state-machine-built-from-its-events).
    pub drive: Arc<FakeDriveStore>,
    pub history: Arc<FakeHistory>,
    pub resolver: Arc<FakeResolver>,
    pub defaults: Defaults,
    /// The telemetry every engine of the world hands its signals to,
    /// sending nothing until a scenario sets what it sends (216).
    pub telemetry: Arc<FakeTelemetry>,
    /// The core as the world's flume host drives it.
    pub engine: Driven,
}

impl Default for World {
    fn default() -> Self {
        World::new()
    }
}

impl World {
    /// A repository on `main` binding the fake place, change and merge
    /// queue, flume's own kinds but change@4, change@5, chore@2 and fix@2,
    /// agents run by the fake agent, and the engine's own terminal and the
    /// fake window by the names the fake host's display gives where nothing
    /// names one.
    pub fn new() -> World {
        let git = FakeGit::new();
        git.init(REPOSITORY, "main");
        let host = Arc::new(FakeHost::default());
        host.set_recipient(Some(CALLER));
        let place = Arc::new(FakePlace::new(git.clone()));
        let kinds = Arc::new(FakeKinds::default());
        // The newest versions give their agents `full`, which the fake
        // agent maps to nothing until a scenario scripts it, so with them a
        // bare fix, chore or change would be refused for a mode the fake
        // cannot honour (core.39). A world holds the five versions before
        // them, and a scenario about the newest takes
        // `with_every_own_version` (162; records 0064, 0077).
        kinds.set_own(
            flumes_own()
                .into_iter()
                .filter(|kind| {
                    !matches!(
                        (kind.name.as_str(), kind.version),
                        ("change", 4) | ("change", 5) | ("chore", 2) | ("fix", 2)
                    )
                })
                .collect(),
        );
        kinds.set_binding(
            REPOSITORY,
            Binding {
                place: Some("trees".into()),
                change: Some("plans".into()),
                merge_queue: Some("queue".into()),
            },
        );
        let change = Arc::new(FakeChange::new(git.clone()));
        let terminal = Arc::new(FakeTerminal::new(host.clone()));
        let window = Arc::new(FakeWindow::default());
        let agent = Arc::new(FakeAgent::new(terminal.clone()));
        let queue = Arc::new(FakeMergeQueue::new(git.clone()));
        let store = Arc::new(FakeStore::default());
        let drive = Arc::new(FakeDriveStore::default());
        let history = Arc::new(FakeHistory::new(git.clone()));
        let resolver = Arc::new(FakeResolver::new(kinds.clone()));
        resolver.bind_no_tool_place(place.clone());
        resolver.bind_place("trees", place.clone());
        resolver.bind_change("plans", change.clone());
        resolver.bind_merge_queue("queue", queue.clone());
        resolver.bind_agent("agent", agent.clone());
        resolver.with_terminal("fake", terminal.clone());
        resolver.with_window("fake-window", window.clone());
        let defaults = Defaults {
            settings: Settings {
                program: Some("agent".into()),
                ..Settings::default()
            },
            send_backs: 2,
        };
        let telemetry = Arc::new(FakeTelemetry::default());
        let build: super::driven::Build = {
            let (resolver, terminal, store, drive, history, host, defaults, telemetry) = (
                resolver.clone(),
                terminal.clone(),
                store.clone(),
                drive.clone(),
                history.clone(),
                host.clone(),
                defaults.clone(),
                telemetry.clone(),
            );
            // The engines flume host builds for its calls share their
            // reading of the host's deliveries.
            let read = flume_core::DeliveriesRead::default();
            Arc::new(move |tasks| {
                Engine::new(
                    resolver.clone(),
                    terminal.clone(),
                    store.clone(),
                    drive.clone(),
                    history.clone(),
                    host.clone(),
                    defaults.clone(),
                )
                .with_telemetry(telemetry.clone())
                .with_deliveries_read(read.clone())
                .with_elsewhere(tasks)
            })
        };
        let engine = WorldHost::new(build, drive.clone()).driven();
        World {
            git,
            host,
            place,
            kinds,
            change,
            terminal,
            window,
            agent,
            queue,
            store,
            drive,
            history,
            resolver,
            defaults,
            telemetry,
            engine,
        }
    }

    /// A world as `new` makes it holding every version of flume's own
    /// kinds, change@4, change@5, chore@2 and fix@2 among them, its fake agent
    /// mapping `full`, which those give each stage's agent, to `full`
    /// (22, 154, 162, 169; records 0064, 0077).
    pub fn with_every_own_version() -> World {
        let world = World::new();
        world.kinds.set_own(flumes_own());
        world.agent.map_mode(Mode::Full, "full");
        world
    }

    /// A new engine over the same fakes, as flume host builds one for the
    /// next command, driven by the world's flume host.
    pub fn engine(&self) -> Driven {
        self.engine.host().driven()
    }

    /// A new engine over the same fakes as flume host builds one, which
    /// the test drives itself: each side effect a place begins is left open
    /// for its reaction to run, and each act on another place goes to that
    /// place's task, which the world's flume host takes at its next rest.
    pub fn host_engine(&self) -> Engine {
        self.engine.host().engine()
    }

    /// A fake terminal of its own, which the resolver gives by `name` and
    /// the fake agent reads its agents in (190).
    pub fn other_terminal(&self, name: &str) -> Arc<FakeTerminal> {
        let terminal = Arc::new(FakeTerminal::new(self.host.clone()));
        self.resolver.with_terminal(name, terminal.clone());
        self.agent.also_on(terminal.clone());
        terminal
    }

    /// The place `<kind>--<name>` of the repository, where the fake place
    /// makes it.
    pub fn id(kind: &str, name: &str) -> PlaceId {
        PlaceId::new(place_location(REPOSITORY, &format!("{kind}--{name}")))
    }

    /// Every item handed to the session named `name`, in order: each text
    /// sent to it split at its blank lines, since a batch joins its items
    /// by one (43, 214).
    pub fn notice_items(&self, name: &str) -> Vec<String> {
        self.terminal
            .notices(name)
            .iter()
            .flat_map(|text| text.split("\n\n").map(str::to_string).collect::<Vec<_>>())
            .collect()
    }

    /// The place's state as a core reads it from flume's store, its
    /// materials read.
    pub fn held(&self, place: &PlaceId) -> Option<HeldState> {
        self.engine.held(place)
    }

    /// Every place flume's store holds, a tidied one by
    /// `<location>@<at>`, in order of its id in the store.
    pub fn places(&self) -> Vec<PlaceId> {
        self.engine
            .every_place()
            .into_iter()
            // A place whose make failed never stood: it is gone since no
            // time, its request, its make and its failure kept.
            .filter(|held| !matches!(held.phase, Phase::Gone { at: None, .. }))
            .map(|held| held.place.id)
            .collect()
    }

    /// The place's id in flume's store, its trace's.
    pub fn store_id(&self, place: &PlaceId) -> String {
        self.held(place)
            .and_then(|held| held.store_id().map(str::to_string))
            .or_else(|| self.launched_at(place))
            .unwrap_or_default()
    }

    /// The id in flume's store of the place last launched at the place's
    /// location, which the store keeps the events of once it is removed.
    pub fn launched_at(&self, place: &PlaceId) -> Option<String> {
        let digest = flume_core::location_digest(place);
        self.drive
            .every_event()
            .iter()
            .rev()
            .find(|event| {
                event.name() == "v1.LaunchAsked"
                    && event.json()["record"]["location"] == digest.as_str()
            })
            .and_then(|event| event.place().map(str::to_string))
    }

    /// The place's own folder, by its id in flume's store.
    pub fn folder(&self, place: &PlaceId) -> String {
        self.store.folder(&self.store_id(place))
    }

    /// Whether the place's own folder holds a line of what was made.
    pub fn holds_made(&self, place: &PlaceId) -> bool {
        self.store.holds_made(&self.store_id(place))
    }

    /// How many events of the place flume's store holds: what moves where
    /// anything of the place is committed.
    pub fn version(&self, place: &PlaceId) -> usize {
        self.drive.names(&self.store_id(place)).len()
    }

    /// A line written to the place's `made.jsonl`, as a stage's run records
    /// what it made.
    pub fn record_made(&self, place: &PlaceId, line: &str) {
        self.store.record_made(&self.store_id(place), line);
    }

    /// Drives the place as flume host drives it, in one thread: its
    /// reaction, then each effect left open run again and its outcome
    /// concluded, until no effect of the place is open.
    pub fn drive_place(&self, place: &PlaceId) {
        self.engine.host().react(place);
    }

    /// The answer `answer` once the world's flume host took each item that
    /// follows it, and, where it awaits a side effect its act began, the
    /// act's answer as flume host reads it.
    pub fn answered(&self, answer: Answer) -> Answer {
        self.engine.answered(answer)
    }

    /// Commits `facts`, events of the place `place` with their own facts,
    /// to flume's store, each material they name written first, as a test
    /// sets a place up by its events (seam-fakes).
    pub fn commit_facts(&self, place: &PlaceId, facts: Vec<flume_core::Commit>) {
        let id = self.store_id(place);
        let now = self.host.now();
        let mut events = vec![];
        for fact in facts {
            let (name, fields, materials) = fact.into_parts();
            for (_, bytes) in &materials {
                self.store
                    .write_material(&id, bytes)
                    .expect("a material written");
            }
            events.push(place_event(name, &id, now, fields).expect("an event"));
        }
        self.drive.commit(&events).expect("the place's events");
    }

    /// Stands the place `id` in `phase` by the events that put it there:
    /// made, its work over and kept, gone, or tidied with its ends pending;
    /// a place making is launched anew, its launch's request alone, as a
    /// launch that has not made it leaves it (seam-fakes).
    pub fn set_phase(&self, id: &PlaceId, phase: Phase) {
        let over = |over: &Over| match over {
            Over::Landed { commit } => flume_core::Commit::of("x")
                .with("over", "landed")
                .with("commit", commit),
            Over::Dropped => flume_core::Commit::of("x").with("over", "dropped"),
            Over::Done => flume_core::Commit::of("x").with("over", "done"),
        };
        let with_over = |name: &'static str, of: &Over| {
            let (_, fields, _) = over(of).into_parts();
            fields
                .into_iter()
                .fold(flume_core::Commit::of(name), |fact, (key, value)| {
                    fact.with(&key, value)
                })
        };
        let facts = match &phase {
            Phase::Making { by } => {
                self.relaunch(id, by);
                return;
            }
            Phase::Live => vec![flume_core::Commit::of("v1.PlaceMade")],
            Phase::Over { over, kept } => {
                let mut facts = vec![with_over("v1.WorkOver", over)];
                if let Some(kept) = kept {
                    facts.push(flume_core::Commit::of("v1.PlaceKept").with("kept", kept));
                }
                facts
            }
            Phase::Gone { over, at } => {
                vec![with_over("v1.PlaceGone", over).with_some("gone_at", *at)]
            }
            Phase::Tidied {
                over,
                at,
                pending_for,
            } => {
                let held = self.held(id).expect("a place to tidy");
                let stopped: Vec<usize> = held
                    .stages
                    .iter()
                    .enumerate()
                    .filter(|(_, stage)| stage.start.is_some())
                    .map(|(index, _)| index)
                    .collect();
                vec![
                    flume_core::Commit::of("v1.EffectBegun").with(
                        "effect",
                        serde_json::json!({"act": "tidy", "key": "tidy/900"}),
                    ),
                    flume_core::Commit::of("v1.TidyEnded")
                        .with("effect", "tidy/900")
                        .with("removed", true)
                        .with("branches_kept", Vec::<String>::new())
                        .with("terminals_tidied", Vec::<String>::new()),
                    with_over("v1.PlaceTidied", over)
                        .with("tidied_at", at)
                        .with("pending_for", pending_for)
                        .with("stopped", stopped),
                ]
            }
        };
        self.commit_facts(id, facts);
    }

    /// The place `id` launched anew at its location, by `by`: removed, and
    /// its launch's request committed again under a trace of its own, so
    /// it stands making (seam-fakes).
    pub fn relaunch(&self, id: &PlaceId, by: &str) {
        let old = self.store_id(id);
        let events = self.drive.events(&old).expect("the place's events");
        let launch = events
            .iter()
            .find(|event| event.name() == "v1.LaunchAsked")
            .expect("its launch's request");
        let removed = place_event("v1.PlaceRemoved", &old, self.host.now(), Default::default())
            .expect("its removal");
        let again = digest_of(format!("{}#again", old).as_bytes())[..32].to_string();
        let mut json = launch.json();
        json["place"] = serde_json::json!(again);
        json["trace"]["trace"] = serde_json::json!(again);
        json["by"] = serde_json::json!(by);
        json["request"] = serde_json::json!(digest_of(again.as_bytes())[..32].to_string());
        let relaunched = Event::read("v1.LaunchAsked", json).expect("the launch again");
        if let Some(held) = self.held(id) {
            let mut held = held;
            held.each_material(&mut |slot| {
                if slot.slot_read() {
                    let _ = self.store.write_material(&again, &slot.slot_bytes());
                }
            });
        }
        self.drive
            .commit(&[removed, relaunched])
            .expect("the place launched anew");
    }

    /// A copy of the place `from` as the place `held` names, its record's
    /// name, branch, repository and location changed: each event of
    /// `from` committed again under the copy's id, its launch's request
    /// naming the copy's record, and each material written to the copy's
    /// folder; the copy's id (seam-fakes).
    pub fn copy_place(&self, from: &PlaceId, mut held: HeldState) -> PlaceId {
        held.place.location_digest =
            flume_core::location_digest(&PlaceId::new(held.place.materials.location.clone()));
        let id = PlaceId::new(held.place.materials.location.clone());
        let copy = digest_of(id.0.as_bytes())[..32].to_string();
        held.each_material(&mut |slot| {
            if slot.slot_read() {
                let _ = self.store.write_material(&copy, &slot.slot_bytes());
            }
        });
        let record = serde_json::to_value(&held.place).expect("the copy's record");
        let events: Vec<Event> = self
            .drive
            .events(&self.store_id(from))
            .expect("the place's events")
            .into_iter()
            .map(|event| {
                let mut json = event.json();
                json["place"] = serde_json::json!(copy);
                if event.name() == "v1.LaunchAsked" {
                    json["record"] = record.clone();
                    json["trace"]["trace"] = serde_json::json!(copy);
                }
                Event::read(event.name(), json).expect("an event copied")
            })
            .collect();
        self.drive.commit(&events).expect("the copy's events");
        id
    }

    /// The host's deliveries as the store holds them, in the order added
    /// (C.7; weir 112).
    pub fn deliveries(&self) -> Vec<weir_delivery::Record> {
        match self.store.host_document(&HostKey::Deliveries) {
            Some(HostDocument::Deliveries(deliveries)) => deliveries
                .records
                .into_iter()
                .map(|record| record.0)
                .collect(),
            _ => vec![],
        }
    }

    /// The end `end` of `held` as status gives it, its delivery read from
    /// the host's deliveries now (43).
    pub fn end_status(&self, held: &HeldState, end: &EndHeld) -> flume_core::EndStatus {
        flume_core::EndStatus::of(end, &held.place, &self.owing())
    }

    /// What the host's deliveries hold of each end's delivery now, as an
    /// engine reads them (43; weir 111).
    pub fn owing(&self) -> Owing {
        flume_core::deliveries::owing(&self.deliveries(), self.host.now())
    }

    /// The key of the newest delivery recorded of the end `end_key` of the
    /// place `short`, `<kind>--<name>`, as its launch's token keys it (43;
    /// weir 101).
    pub fn delivery_key(&self, short: &str, end_key: &str) -> Option<String> {
        let prefix = format!("{short}/");
        let suffix = format!("/{end_key}");
        self.deliveries()
            .into_iter()
            .rev()
            .find_map(|record| match record {
                weir_delivery::Record::Delivery(delivery)
                    if delivery.key().as_str().starts_with(&prefix)
                        && delivery.key().as_str().ends_with(&suffix)
                        && delivery.key().as_str().len() == prefix.len() + 8 + suffix.len() =>
                {
                    Some(delivery.key().to_string())
                }
                _ => None,
            })
    }

    /// `recipient` confirming the newest delivery of each end of the place
    /// `short`, `<kind>--<name>`, that `end_keys` name, by `flume confirm`,
    /// as a recipient that acts on an end does (43; weir 102).
    pub fn confirm(&self, recipient: &str, short: &str, end_keys: &[&str]) -> Result<(), String> {
        let keys = end_keys
            .iter()
            .map(|end_key| {
                self.delivery_key(short, end_key)
                    .ok_or(format!("no delivery recorded of {short} [{end_key}]"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        match self.engine().confirm(recipient, &keys) {
            flume_core::Answer::Confirmed { .. } => Ok(()),
            other => Err(format!("{recipient}'s confirmation answered {other:?}")),
        }
    }

    /// `recipient` confirming every end pending for it, by its inbox
    /// confirming on receipt, as a recipient that acts on what it collects
    /// does (43; weir 103).
    pub fn confirm_every(&self, recipient: &str) {
        self.engine().inbox(recipient, None, true);
    }

    /// Every recipient of every document on the host confirming every end
    /// pending for it, by its inbox confirming on receipt (43; weir 103).
    pub fn confirm_all(&self) {
        let mut recipients: Vec<String> = vec![];
        for read in self.engine.every_place() {
            for end in &read.ends {
                for recipient in end.recipients(&read.place.recipients) {
                    if !recipients.contains(&recipient) {
                        recipients.push(recipient);
                    }
                }
            }
        }
        for recipient in recipients {
            self.confirm_every(&recipient);
        }
    }

    /// A notice as it was sent to `recipient`, `flume: <kind>--<name> …
    /// [<end key>]; read: …`, with the way that recipient confirms its
    /// end's delivery after it, by its name and the key recorded for it
    /// (43; core.11).
    pub fn confirming(&self, notice: &str, recipient: &str) -> String {
        let short = notice
            .strip_prefix("flume: ")
            .and_then(|rest| rest.split(' ').next())
            .unwrap_or_default();
        let end_key = notice
            .rsplit_once('[')
            .and_then(|(_, rest)| rest.split_once(']'))
            .map(|(key, _)| key)
            .unwrap_or_default();
        match self.delivery_key(short, end_key) {
            Some(key) => format!("{notice}; confirm: flume confirm --recipient {recipient} {key}"),
            None => format!("{notice}; confirm: no delivery recorded of {short} [{end_key}]"),
        }
    }
}

/// A stage of a repository's or a launch's kind.
pub fn stage(name: &str, deliverable: Option<Deliverable>, prompt: &str) -> Stage {
    Stage {
        name: name.into(),
        prompt: prompt.into(),
        conversation: deliverable.is_none(),
        deliverables: deliverable.into_iter().collect(),
        agents: vec![Settings::default()],
        waits: false,
        quiet_limit: None,
        send_back_to: None,
        send_back_limit: None,
        makes: vec![],
        repeats: false,
        hibernates: false,
    }
}

/// A kind of a repository's or a launch's, at version 1.
pub fn kind(name: &str, lands: bool, stages: Vec<Stage>) -> Kind {
    Kind {
        name: name.into(),
        version: 1,
        branch_prefix: name.into(),
        starts_unready: false,
        lands,
        agents: KindSettings::default(),
        label: None,
        stages,
        fix: None,
        fix_limit: None,
        statechart: None,
    }
}

/// A statechart kind of a repository's or a launch's, at version 1, as its
/// kinds profile gives it: `text` its table spelled alone, which the fake
/// kinds reads back through weir's crate, landing where `text` says
/// `lands = true`, and `stages` each stage-template state's parameters by
/// its path (175).
pub fn chart_kind(name: &str, text: &str, stages: Vec<(&str, ChartStage)>) -> Kind {
    Kind {
        name: name.into(),
        version: 1,
        branch_prefix: name.into(),
        starts_unready: false,
        lands: text.contains("lands = true"),
        agents: KindSettings::default(),
        label: None,
        stages: vec![],
        fix: None,
        fix_limit: None,
        statechart: Some(KindStatechart {
            title: name.into(),
            text: text.into(),
            stages: stages
                .into_iter()
                .map(|(path, stage)| (path.to_string(), stage))
                .collect(),
        }),
    }
}

/// A stage template's parameters: `agents`, joined by all, delivering
/// `deliverable`, its sessions' prompt `prompt` (175, C.2).
pub fn chart_stage(agents: ChartAgents, deliverable: Deliverable, prompt: &str) -> ChartStage {
    ChartStage {
        agents,
        join: Join::All,
        deliverables: vec![deliverable],
        prompt: Some(prompt.into()),
        on_fail: None,
        send_back_limit: None,
    }
}

/// `n` agents listed, each of the layers' settings alone (175).
pub fn listed(n: usize) -> ChartAgents {
    ChartAgents::Entries(vec![Settings::default(); n])
}

/// The repository's kind `research`, landing nothing, its one stage
/// `talk` a conversation its kind hibernates, whose prompt asks for the
/// words a retry gives (109, 212).
pub fn research_that_hibernates() -> Kind {
    let mut talk = stage(
        "talk",
        None,
        "Talk {{name}} over.\n\n{{brief}}\n\n{{#words}}{{words}}\n\n{{/words}}{{needs}}",
    );
    talk.hibernates = true;
    kind("research", false, vec![talk])
}

/// The repository's kind `patch`, landing nothing, its one stage `code`
/// delivering commits, which its kind hibernates (212).
pub fn patch_that_hibernates() -> Kind {
    let mut code = stage(
        "code",
        Some(Deliverable::Commits),
        "Patch {{name}}.\n\n{{brief}}\n\n{{#words}}{{words}}\n\n{{/words}}{{needs}}",
    );
    code.hibernates = true;
    kind("patch", false, vec![code])
}

/// The source that declares a standing role, and where its packages
/// lie (132, 193).
pub const ACME: &str = "acme";
pub const ACME_KINDS: &str = "/kinds/acme";

/// The world's second repository, which a standing role reads beside
/// the world's own (193).
pub const BLUEPRINTS: &str = "/blueprints";

/// acme's source's kind `desk`, landing nothing, its one stage `talk` a
/// conversation its kind hibernates, as a standing role's kind is (193,
/// 212).
pub fn desk() -> Kind {
    let mut talk = stage(
        "talk",
        None,
        "Keep the desk {{name}} at {{place}}.\n\n{{#words}}{{words}}\n\n{{/words}}{{needs}}",
    );
    talk.hibernates = true;
    kind("desk", false, vec![talk])
}

impl World {
    /// acme holds each of `kinds` at its version, each locked in the
    /// host's lock, the host declaring acme as a source (155, 193;
    /// core.34).
    pub fn acme_holds(&self, kinds: Vec<Kind>) {
        use crate::seams::kinds::{entry, hash_of};
        self.host.set_source(ACME, ACME_KINDS);
        let mut entries = vec![];
        for kind in kinds {
            entries.push(entry(ACME, &kind.name, kind.version, &hash_of('d')));
            self.kinds.set_package(ACME_KINDS, kind, &hash_of('d'));
        }
        self.kinds.set_lock_file(flume_fakes::HOST_LOCK, entries);
    }

    /// The world's second repository, `/blueprints`, on `main` in the fake
    /// history, made where it was not: its `main`'s head (193).
    pub fn blueprints(&self) -> Revision {
        self.git
            .branch_head(BLUEPRINTS, "main")
            .unwrap_or_else(|| self.git.init(BLUEPRINTS, "main"))
    }
}

/// A launch of `kind` named `name` on `main` with `brief`.
pub fn launch(kind: &str, name: &str, brief: Option<&str>) -> Launch {
    Launch {
        repository: REPOSITORY.into(),
        kind: kind.into(),
        name: name.into(),
        base: "main".into(),
        brief: brief.map(str::to_string),
        ..Launch::default()
    }
}

/// The place an answer gives, or what the answer was.
pub fn launched(answer: &flume_core::Answer) -> Result<flume_core::PlaceStatus, String> {
    match answer {
        flume_core::Answer::Launched { place } => Ok(place.clone()),
        other => Err(format!("the launch answered {other:?}")),
    }
}

/// The refusal's reason an answer gives, or what the answer was.
pub fn refused(answer: &flume_core::Answer) -> Result<String, String> {
    answer
        .refusal()
        .map(str::to_string)
        .ok_or_else(|| format!("the act was taken: {answer:?}"))
}

impl World {
    /// The identity the engine gives a start in the repository, named by
    /// its id from the fake git's common directory (33, C.4).
    pub fn identity(kind: &str, name: &str, stage: &str, start: u32) -> Identity {
        Identity {
            repository: flume_core::repository_id(&format!("{REPOSITORY}/.git")),
            place: format!("{kind}--{name}"),
            stage: stage.into(),
            start,
            resume: 0,
        }
    }

    pub fn stage_state(&self, place: &PlaceId, stage: &str) -> Option<StageState> {
        self.held(place)?
            .stages
            .iter()
            .find(|held| held.name == stage)
            .map(|held| held.state)
    }

    /// The prompt the start under `identity` was opened with.
    pub fn prompt(&self, place: &PlaceId, identity: &Identity) -> Option<String> {
        let held = self.held(place)?;
        held.stages
            .iter()
            .filter_map(|stage| stage.start.as_ref())
            .find(|start| &start.identity == identity)
            .map(|start| start.prompt.text.value().clone())
    }
}

impl World {
    /// A commit on the place's branch touching `paths`, as its agent
    /// makes one.
    pub fn commit(&self, branch: &str, paths: &[&str]) -> Revision {
        self.git.commit(REPOSITORY, branch, paths)
    }

    /// A commit on `branch` to the change `name`, its planning complete
    /// and `ticked` of `total` tasks ticked.
    pub fn tick(&self, branch: &str, name: &str, ticked: usize, total: usize) -> Revision {
        let path = format!("plans/{name}/tasks.md");
        let revision = self.commit(branch, &[&path]);
        self.change.set(
            REPOSITORY,
            &revision,
            name,
            ChangeFacts {
                exists: true,
                planning_complete: true,
                tasks: (0..total)
                    .map(|task| Task {
                        text: format!("1.{} task", task + 1),
                        ticked: task < ticked,
                        group: None,
                    })
                    .collect(),
                archived: false,
                groups: vec![],
            },
        );
        revision
    }

    /// A commit on `branch` to the change `name`, its planning complete,
    /// written as task groups, each `(number, title, tasks)`, with the
    /// first `ticked` of its tasks ticked (86).
    pub fn tick_groups(
        &self,
        branch: &str,
        name: &str,
        groups: &[(&str, &str, usize)],
        ticked: usize,
    ) -> Revision {
        let path = format!("plans/{name}/tasks.md");
        let revision = self.commit(branch, &[&path]);
        self.change.set(
            REPOSITORY,
            &revision,
            name,
            FakeChange::groups(groups, ticked),
        );
        revision
    }

    /// Holds a caller's watch over the host from now for longer than any
    /// scenario's clock runs, settling nothing, so a command that acts on
    /// places settles none first and a scenario settles them itself (119,
    /// 208).
    pub fn keep_watch(&self) {
        let watched = Watched {
            began: self.host.now(),
            bound: 7 * 24 * 60 * 60,
            by: None,
            ended: None,
        };
        let at = self
            .store
            .read_host(&HostKey::Watch)
            .map(|read| read.version);
        self.store
            .write_host(&HostKey::Watch, at, Some(&HostDocument::Watch(watched)));
    }

    /// Settles the place as an agent going quiet or the watch does.
    pub fn settle(&self, place: &PlaceId) {
        self.engine().settle(Some(place));
    }

    /// The place's status, as status gives it.
    pub fn status(&self, place: &PlaceId) -> Result<flume_core::PlaceStatus, String> {
        match self.engine().status(Some(place)) {
            flume_core::Answer::Status { mut places, .. } if places.len() == 1 => {
                Ok(places.remove(0))
            }
            other => Err(format!("status answered {other:?}")),
        }
    }

    /// The research place `name`, of the kind whose talk hibernates,
    /// launched as `given` launches it and settled once, its talk begun
    /// (212).
    pub fn researching(&self, given: Launch) -> Result<PlaceId, String> {
        self.kinds.set_kinds(
            REPOSITORY,
            vec![research_that_hibernates(), patch_that_hibernates()],
        );
        let id = World::id("research", &given.name);
        launched(&self.engine.launch(&given))?;
        self.settle(&id);
        match self.stage_state(&id, "talk") {
            Some(StageState::Begun) => Ok(id),
            other => Err(format!("talk did not begin: {other:?}")),
        }
    }

    /// The patch place `name`, of the kind whose code hibernates,
    /// launched and settled once, its code begun (212).
    pub fn patching(&self, name: &str) -> Result<PlaceId, String> {
        self.kinds.set_kinds(
            REPOSITORY,
            vec![research_that_hibernates(), patch_that_hibernates()],
        );
        let id = World::id("patch", name);
        launched(&self.engine.launch(&launch("patch", name, Some("mend it"))))?;
        self.settle(&id);
        match self.stage_state(&id, "code") {
            Some(StageState::Begun) => Ok(id),
            other => Err(format!("code did not begin: {other:?}")),
        }
    }

    /// A one-stage kind of the repository's, `name`, delivering
    /// `deliverable`, launched as `place` and begun.
    pub fn begun(
        &self,
        kind_name: &str,
        deliverable: Option<Deliverable>,
        place: &str,
    ) -> Result<PlaceId, String> {
        self.kinds.set_kinds(
            REPOSITORY,
            vec![kind(
                kind_name,
                false,
                vec![stage("work", deliverable, "{{brief}}")],
            )],
        );
        launched(
            &self
                .engine
                .launch(&launch(kind_name, place, Some("do the work"))),
        )?;
        let id = World::id(kind_name, place);
        self.settle(&id);
        match self.stage_state(&id, "work") {
            Some(StageState::Begun) => Ok(id),
            other => Err(format!("the stage did not begin: {other:?}")),
        }
    }
}

/// The answer `answer`, or, where it awaits a side effect its act began,
/// the act's answer as flume host gives it over `engine`: the effect run
/// and its outcome concluded until it ends, and after an answer's hand the
/// place's reaction, in one thread, as flume host runs them beside the
/// place's task and in it.
pub fn answered_by(engine: &Engine, answer: Answer) -> Answer {
    let Answer::Awaiting {
        place, effect, act, ..
    } = &answer
    else {
        return answer;
    };
    // An answer's hand, once concluded, is followed by the place's
    // reaction, which reads the agent's end where it ended once it took the
    // answer.
    let answers = engine.held(place).is_some_and(|state| {
        matches!(
            state.effects.get(effect).map(|open| &open.act),
            Some(flume_seams::EffectAct::Hand { end: Some(_), .. })
        )
    });
    for _ in 0..4 {
        if engine.awaited(place, effect, *act).is_some() {
            break;
        }
        match engine.run_effect(place, effect) {
            Some(outcome) => {
                engine.conclude(place, outcome);
            }
            None => break,
        }
    }
    if answers {
        engine.react(place);
    }
    engine.awaited(place, effect, *act).unwrap_or(answer)
}

/// Work sent to another place's task under flume host, a work for each,
/// as an act of one place sends it: kept by that place's location, to
/// run once the test says, so a test sees that the act committed nothing
/// of the other place (`flume-host-decides-each-places-events-in-turn`).
#[derive(Default)]
pub struct OtherTasks {
    sent: std::sync::Mutex<Vec<OtherWork>>,
}

/// One work sent to the task of the place at its location.
type OtherWork = (String, Box<dyn FnOnce(&Engine) + Send>);

impl OtherTasks {
    /// The location of each place a work was sent to, in the order sent.
    pub fn locations(&self) -> Vec<String> {
        self.sent
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .map(|(location, _)| location.clone())
            .collect()
    }

    /// Runs each work sent, in the order sent, over `engine`, and keeps
    /// none.
    pub fn run(&self, engine: &Engine) {
        let sent = std::mem::take(
            &mut *self
                .sent
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        for (_, work) in sent {
            work(engine);
        }
    }
}

impl flume_core::Elsewhere for OtherTasks {
    fn make_place(
        &self,
        _: &Launch,
        _: Option<&str>,
        _: Option<&FixOf>,
        _: Option<&[CheckoutHeld]>,
    ) -> Result<HeldState, String> {
        Err("no place is made in another task here".into())
    }

    fn make_ended(&self, _: &HeldState) -> Result<HeldState, String> {
        Err("no place is made in another task here".into())
    }

    fn open_in(&self, location: &str, open: Box<dyn FnOnce(&Engine) + Send>) {
        self.sent
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push((location.to_string(), open));
    }
}
