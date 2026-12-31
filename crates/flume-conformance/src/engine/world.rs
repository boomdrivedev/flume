//! The fakes an engine scenario runs over, bound for one repository, and
//! the engine built over them.

use crate::fake_harness::flumes_own;
use crate::kept::Kept;
use flume_core::machine::changes::{differences, unsaid};
use flume_core::{Defaults, Engine, Watches, WorktreeClaims};
use flume_fakes::*;
use flume_seams::*;
use std::sync::{Arc, Mutex};

pub const REPOSITORY: &str = "/repository";

/// The recipient the calling command's environment names in every
/// world, so a launch that names none takes it: the session no terminal
/// holds until a scenario adds it, its ends left pending
/// (a-launch-carries-its-callers-settings-holds-recipients-and-mark).
pub const CALLER: &str = "caller";

/// The end `of` as read at `read_at`, its delivery not recorded yet, with no
/// answer: what the events that make an end leave of it.
pub fn end_read(of: EndOf, read_at: Seconds) -> EndHeld {
    EndHeld {
        of,
        read_at,
        delivery_recorded: false,
        answer: None,
        claim: None,
    }
}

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
    /// The resolver's `claims`, the fake claim store, which the
    /// repository's binding names only where a scenario binds it
    /// ([`World::bind_claims`]).
    pub claim_store: Arc<FakeClaimStore>,
    /// The files of each place's folder and the host's own documents, with
    /// each place as the events of the stores make it.
    pub store: Arc<Kept>,
    /// flume's store of `local`, which every engine of the world reads
    /// each place of `local` from and commits its events to: the fake that
    /// a scenario of one store reads.
    pub drive: Arc<FakeDriveStore>,
    /// flume's stores of every drive a scenario opens, `local`'s the fake
    /// `drive`, which every engine of the world reads each place from and
    /// commits its events to, in the store of its drive
    /// (a-places-drive-is-the-one-its-launch-names).
    pub drives: Arc<FakeDriveStores>,
    pub history: Arc<FakeHistory>,
    /// The host's fetcher every engine of the world reads each act's base
    /// through, over the fake git on the fake host's clock
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    pub fetcher: Arc<FakeFetcher>,
    /// The claims of the hand-overs in flight, one list every engine of
    /// the world shares, as flume host holds them for every process
    /// (flume-host-holds-the-claims-of-hand-overs-in-flight).
    pub claims: Arc<FakeClaims>,
    /// Each place's worktree claim as flume host remembers it, one memory
    /// every engine of the world shares, as flume host gives the engines
    /// it builds (a-worktree-names-its-one-submitter).
    pub worktree_claims: Arc<WorktreeClaims>,
    /// What flume's log said once of a place that waits, which every engine
    /// of the world shares, as flume host's do.
    pub lapses: Arc<flume_core::LeaseLapses>,
    /// Each stage that waits since its repository's rules could not be read,
    /// one memory every engine of the world shares until flume host
    /// restarts.
    pub unread_contexts: Mutex<Arc<flume_core::ContextsUnread>>,
    /// The watch on each start's agent's exit, one memory every engine of
    /// the world shares, as flume host gives the engines it builds, until
    /// flume host restarts (an-agent-lives-until-its-machine-sends-its-exit).
    pub watches: Mutex<Arc<Watches>>,
    /// The submitter every engine of the world asks for each claim,
    /// submit, take and release, as a command's engine asks flume host,
    /// where a scenario builds the world over one
    /// ([`World::over_a_submitter`]); none where each engine makes each
    /// act itself, as flume host's does.
    pub submitter: Option<Arc<FakeSubmitter>>,
    pub resolver: Arc<FakeResolver>,
    pub defaults: Defaults,
    /// The telemetry every engine of the world hands its signals to,
    /// sending nothing until a scenario sets what it sends.
    pub telemetry: Arc<FakeTelemetry>,
    pub engine: Engine,
}

impl Default for World {
    fn default() -> Self {
        World::new()
    }
}

impl World {
    /// A repository on `main` binding the fake place, change and merge
    /// queue, flume's own kinds but change@4 to change@15 and chore and fix
    /// from version 2, agents run by the fake agent, and the engine's own
    /// terminal and the fake window by the names the fake host's display
    /// gives where nothing names one.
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
        // cannot honour
        // (an-agents-mode-is-one-of-flumes-four-or-its-programs-own-mapped-exactly).
        // A world holds the five versions before them, and a scenario about
        // the newest takes `with_every_own_version`
        // (flumes-own-kinds-give-their-agents-full-and-one-way-to-ask).
        kinds.set_own(
            flumes_own()
                .into_iter()
                .filter(|kind| !newest(kind))
                .collect(),
        );
        kinds.set_binding(
            REPOSITORY,
            Binding {
                place: Some("trees".into()),
                change: Some("plans".into()),
                merge_queue: Some("queue".into()),
                claims: None,
            },
        );
        let change = Arc::new(FakeChange::new(git.clone()));
        let terminal = Arc::new(FakeTerminal::new(host.clone()));
        let window = Arc::new(FakeWindow::default());
        let agent = Arc::new(FakeAgent::new(terminal.clone()));
        let queue = Arc::new(FakeMergeQueue::new(git.clone()));
        queue.time_reads_by(&host);
        let claim_store = Arc::new(FakeClaimStore::new());
        let drives = Arc::new(FakeDriveStores::default());
        let kept = Kept::new(FakeStore::default(), drives.clone(), host.clone());
        let store = Arc::new(kept);
        let drive = drives.local();
        let claims = Arc::new(FakeClaims::default());
        let history = Arc::new(FakeHistory::new(git.clone()));
        let fetcher = Arc::new(FakeFetcher::new(git.clone(), host.clone()));
        let resolver = Arc::new(FakeResolver::new(kinds.clone()));
        resolver.bind_no_tool_place(place.clone());
        resolver.bind_place("trees", place.clone());
        resolver.bind_change("plans", change.clone());
        resolver.bind_merge_queue("queue", queue.clone());
        resolver.bind_claims("claims", claim_store.clone());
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
        let worktree_claims = Arc::new(WorktreeClaims::default());
        let lapses = Arc::new(flume_core::LeaseLapses::default());
        let unread_contexts = Arc::new(flume_core::ContextsUnread::default());
        let watches = Arc::new(Watches::default());
        let engine = Engine::new(
            resolver.clone(),
            terminal.clone(),
            store.clone(),
            drives.clone(),
            history.clone(),
            host.clone(),
            defaults.clone(),
        )
        .with_held_states(store.states())
        .with_fetcher(fetcher.clone())
        .with_telemetry(telemetry.clone())
        .with_claims(claims.clone())
        .with_worktree_claims(worktree_claims.clone())
        .with_lease_lapses(lapses.clone())
        .with_unread_contexts(unread_contexts.clone())
        .with_watches(watches.clone());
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
            claim_store,
            store,
            drive,
            drives,
            history,
            fetcher,
            claims,
            worktree_claims,
            lapses,
            unread_contexts: Mutex::new(unread_contexts),
            watches: Mutex::new(watches),
            submitter: None,
            resolver,
            defaults,
            telemetry,
            engine,
        }
    }

    /// A world as `new` makes it whose every engine asks a fake submitter
    /// for each claim, submit, take and release, as a command's engine
    /// asks flume host, and makes none of them itself
    /// (a-worktree-names-its-one-submitter).
    pub fn over_a_submitter() -> World {
        let mut world = World::new();
        world.submitter = Some(Arc::new(FakeSubmitter::default()));
        world.engine = world.engine();
        world
    }

    /// A world as `new` makes it holding every version of flume's own
    /// kinds, change@4 to change@15, chore@4 and fix@4 among them, its fake
    /// agent mapping `full`, which those give each stage's agent, to `full`
    /// (flumes-own-kinds-give-their-agents-full-and-one-way-to-ask).
    pub fn with_every_own_version() -> World {
        let world = World::new();
        world.kinds.set_own(flumes_own());
        world.agent.map_mode(Mode::Full, "full");
        world
    }

    /// The repository's binding names the fake claim store, `claims`, beside
    /// the fake place, change and merge queue.
    pub fn bind_claims(&self) {
        self.kinds.set_binding(
            REPOSITORY,
            Binding {
                place: Some("trees".into()),
                change: Some("plans".into()),
                merge_queue: Some("queue".into()),
                claims: Some("claims".into()),
            },
        );
    }

    /// The origin of what the place `id` proposes, as the newest launch at
    /// its path keeps it in flume's store, whether or not it stands.
    pub fn origin(&self, id: &PlaceId) -> String {
        let events = self.drive.events();
        let launches = events
            .iter()
            .rev()
            .filter(|event| event.name() == "v10.PlaceLaunched");
        launches
            .map(|event| event.args())
            .find(|args| {
                let (kind, name) = (args["kind"].as_str(), args["place_name"].as_str());
                kind.zip(name)
                    .is_some_and(|(kind, name)| World::id(kind, name) == *id)
            })
            .and_then(|args| args["claims_origin"].as_str().map(str::to_string))
            .unwrap_or_default()
    }

    /// The fake claim store answers `round` from now on the origin of the
    /// place `id`.
    pub fn answers(&self, id: &PlaceId, round: RoundRead) {
        self.claim_store.answer(&self.origin(id), round);
    }

    /// A new engine over the same fakes, as the next command builds one.
    pub fn engine(&self) -> Engine {
        let engine = Engine::new(
            self.resolver.clone(),
            self.terminal.clone(),
            self.store.clone(),
            self.drives.clone(),
            self.history.clone(),
            self.host.clone(),
            self.defaults.clone(),
        )
        .with_held_states(self.store.states())
        .with_fetcher(self.fetcher.clone())
        .with_telemetry(self.telemetry.clone())
        .with_claims(self.claims.clone())
        .with_worktree_claims(self.worktree_claims.clone())
        .with_lease_lapses(self.lapses.clone())
        .with_unread_contexts(
            self.unread_contexts
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone(),
        )
        .with_watches(
            self.watches
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .clone(),
        );
        match &self.submitter {
            Some(submitter) => engine.with_submitter(submitter.clone()),
            None => engine,
        }
    }

    /// Each `WorkSentBack` of the drive, in order: the stage that works next,
    /// what sent the work back, and how many times it went back by then.
    pub fn sent_backs(&self) -> Vec<(Option<String>, String, i64)> {
        let events = self.drive.events();
        let of = events.iter().filter(|of| of.name() == "v10.WorkSentBack");
        of.map(|of| {
            let args = of.args();
            (
                args["stage"].as_str().map(str::to_string),
                args["sent_back_by"].as_str().unwrap_or_default().into(),
                args["sent_back_count"].as_i64().unwrap_or_default(),
            )
        })
        .collect()
    }

    /// flume host restarts: every command of flume's that ran is gone, and
    /// every claim of a hand-over in flight with it
    /// (flume-host-holds-the-claims-of-hand-overs-in-flight).
    pub fn restart(&self) {
        self.host.restart();
        self.store.restart();
        self.claims.restart();
        *self
            .watches
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Arc::new(Watches::default());
        *self
            .unread_contexts
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Arc::default();
    }

    /// How many events the store of `local` and the store of the host took,
    /// and how many records the host's took.
    pub fn written(&self) -> (usize, usize, usize) {
        let host = self.drives.host();
        (
            self.drive.events().len(),
            host.events().len(),
            host.records().len(),
        )
    }

    /// flume host starts again, and the place reads from its events as it
    /// stood, but for what no event says and flume reads again from
    /// elsewhere, as [`unsaid`] lists it: the last look at an agent, or
    /// whether an end's delivery is recorded
    /// (each-event-of-a-place-holds-its-own-facts).
    pub fn restarts_as_it_stood(&self, place: &PlaceId) -> Result<(), String> {
        let before = self.held(place).ok_or("no held state")?;
        self.restart();
        let mut after = self
            .held(place)
            .ok_or("the place's held state was lost in a restart")?;
        unsaid(&before, &mut after);
        // The engine reads of the kind which stage at work ends its region, and
        // the store that this reads through reads no kind.
        if let (Some(before), Some(after)) = (&before.chart, &mut after.chart) {
            after.last.clone_from(&before.last);
        }
        match differences(&after, &before) {
            differ if differ.is_empty() => Ok(()),
            differ => Err(format!(
                "after a restart the place's events alone say {}",
                differ.join(", ")
            )),
        }
    }

    /// flume host starts again after a stop that ended a call at a gate of
    /// the fake merge queue's: the gates are gone, and what the last run
    /// left unanswered ends as not known, as it does where flume host opens
    /// its queues
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    pub fn restart_after_a_halt(&self) {
        self.restart();
        self.drive.comes_back();
        self.queue.hold_none();
        self.engine().end_acts_left();
    }

    /// Puts `held` at `place` as acts would have left it, by the events that
    /// make it: one made from another place's state is a place of its own,
    /// under a trace of its own (each-event-of-a-place-holds-its-own-facts).
    /// The held state as put.
    pub fn seed(&self, place: &PlaceId, mut held: HeldState) -> HeldState {
        if self.store.held(place).is_none() {
            held.trace = None;
        }
        self.store.put(place, held);
        self.held(place).expect("the place that was put")
    }

    /// Puts the place as the launch `by` left it while it still makes it, and
    /// gives its held state. No event takes back that a place was made, so it
    /// gets a history of its own.
    pub fn making(&self, place: &PlaceId, by: String) -> HeldState {
        self.store.again(place, |held| {
            held.waiting = None;
            held.phase = Phase::Making { by };
        });
        self.held(place).expect("the place that was put")
    }

    /// The launched place `place` as `by` left it before its first stage
    /// started: still being made, with no start.
    pub fn making_no_stage(&self, place: &PlaceId, by: String) -> HeldState {
        self.store.again(place, |held| {
            for stage in &mut held.stages {
                stage.state = StageState::NotReached;
                stage.start = None;
                stage.starts = 0;
                stage.since = None;
                stage.room = None;
                stage.wait_recorded = None;
                stage.counts = None;
            }
            held.start_holds = vec![];
            held.current = None;
            held.waiting = None;
            held.phase = Phase::Making { by };
        });
        self.held(place).expect("the place that was put")
    }

    /// A fake terminal of its own, which the resolver gives by `name` and
    /// the fake agent reads its agents in.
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

    /// The one line that tells `recipient` of the deliveries under `keys`,
    /// in the order recorded, as the stores hold them now.
    pub fn notice(&self, recipient: &str, keys: &[&str]) -> Result<String, String> {
        let owing = self.owing();
        let deliveries = keys
            .iter()
            .map(|key| {
                owing
                    .deliveries
                    .get(*key)
                    .ok_or_else(|| format!("no delivery under {key}"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(flume_core::notice_of(recipient, &deliveries))
    }

    /// The one line that tells `recipient` of the end whose delivery's
    /// message is `message`, where it alone waits; that no delivery holds
    /// the message where none does.
    pub fn told_of(&self, message: &str, recipient: &str) -> String {
        let owing = self.owing();
        let key = owing
            .in_order()
            .filter(|delivery| delivery.message == message)
            .last()
            .map(|delivery| delivery.key.clone());
        match key {
            Some(key) => self.notice(recipient, &[&key]).unwrap_or_else(|why| why),
            None => format!("no delivery's message is {message}"),
        }
    }

    /// The recipient's inbox reads all that it is owed, as its agent reads
    /// what a notice names, so its next notice waits on nothing before it.
    pub fn reads(&self, recipient: &str) {
        self.engine().inbox(recipient, None, true);
    }

    /// How many times a notice to `recipient` carried a delivery whose
    /// message holds `what`.
    pub fn noticed(&self, recipient: &str, what: &str) -> usize {
        self.owing()
            .deliveries
            .values()
            .filter(|delivery| delivery.message.contains(what))
            .flat_map(|delivery| &delivery.handovers)
            .filter(|handover| {
                handover.recipient == recipient && handover.by == DeliveredBy::Notice
            })
            .count()
    }

    /// Every notice typed into the agent's own session, in order: each text
    /// sent to it that is one line naming an inbox.
    pub fn typed(&self, agent: &Identity) -> Vec<String> {
        self.terminal
            .sent_to(agent)
            .into_iter()
            .filter(|text| text.starts_with("flume: ") && text.contains("flume inbox --recipient"))
            .collect()
    }

    /// The delivery under `key` as a prompt filled now carries it for
    /// `recipient`.
    pub fn carried(&self, key: &str, recipient: &str) -> Result<String, String> {
        self.owing()
            .deliveries
            .get(key)
            .map(|delivery| flume_core::carried_item(delivery, recipient, self.host.now()))
            .ok_or_else(|| format!("no delivery under {key}"))
    }

    /// Each hand-over of the delivery under `key`, to whom and by what, in
    /// the order added.
    pub fn handovers(&self, key: &str) -> Vec<(String, DeliveredBy)> {
        self.owing()
            .deliveries
            .get(key)
            .map(|delivery| {
                delivery
                    .handovers
                    .iter()
                    .map(|handover| (handover.recipient.clone(), handover.by))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The address of the place's agent, as status gives it.
    pub fn address(&self, place: &PlaceId) -> Result<String, String> {
        self.status(place)?
            .agent_address
            .ok_or_else(|| format!("{place}'s agent has no address"))
    }

    /// A message `words` to the place from `by`, taken: its key.
    pub fn message(&self, place: &PlaceId, by: &str, words: &str) -> Result<String, String> {
        let answering = flume_core::Answering {
            by: Some(by.into()),
            ..flume_core::Answering::default()
        };
        match self.engine().message_answering(place, words, &answering) {
            flume_core::Answer::Acted { key: Some(key), .. } => Ok(key),
            other => Err(format!("the message answered {other:?}")),
        }
    }

    pub fn held(&self, place: &PlaceId) -> Option<HeldState> {
        self.store.held(place)
    }

    /// The outcome the world's drive store holds the end of `held`'s
    /// place with, by its trace; none where it holds no end.
    pub fn ended(&self, held: &HeldState) -> Option<String> {
        let trace = &held.trace.as_ref()?.trace;
        Some(self.drive.place(trace).ok()??.ended?.outcome)
    }

    /// Every delivery event the stores of the world's drives hold, each
    /// open store's in order of its drive, and then the store of the
    /// host's, each in its store's order.
    pub fn deliveries(&self) -> Vec<weir_delivery::Event> {
        self.numbered()
            .into_iter()
            .flat_map(|(_, events)| events)
            .map(|numbered| numbered.event)
            .collect()
    }

    /// Each open store's delivery events with their numbers, by its drive,
    /// and then the store of the host's under `host`, as the store gives
    /// them; none of a store that cannot be read
    /// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
    pub fn numbered(&self) -> Vec<(String, Vec<weir_delivery::Numbered>)> {
        self.stores()
            .into_iter()
            .filter_map(|(drive, store)| Some((drive, store.delivery_events(0).ok()?.events)))
            .collect()
    }

    /// Each store the world's host keeps, by the word an engine reads it
    /// under: each open drive's store in order of its drive, and then the
    /// store of the host under `host`
    /// (a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host).
    pub fn stores(&self) -> Vec<(String, Arc<FakeDriveStore>)> {
        let mut stores = self.drives.open_stores();
        stores.push((HOST_STORE.to_string(), self.drives.host()));
        stores
    }

    /// The delivery event of each delivery under `key`, its hand-overs and
    /// its confirms, in the store that holds it, in its order.
    pub fn delivery_events(&self, key: &str) -> Vec<weir_delivery::Event> {
        self.deliveries()
            .into_iter()
            .filter(|event| match event {
                weir_delivery::Event::Delivery(delivery) => delivery.key().as_str() == key,
                weir_delivery::Event::Handover(handover) => handover.key.as_str() == key,
                weir_delivery::Event::Confirmation(confirmation) => {
                    confirmation.key.as_str() == key
                }
                weir_delivery::Event::Known(_) => false,
            })
            .collect()
    }

    /// The end `end` of `held` as status gives it, its delivery read from
    /// the stores now.
    pub fn end_status(&self, held: &HeldState, end: &EndHeld) -> flume_core::EndStatus {
        flume_core::EndStatus::of(end, &held.place, &self.owing())
    }

    /// What the stores hold of each delivery now, as an engine reads them,
    /// the store of the host's among them, each store that speaks the
    /// version of deliveries read whole and one that cannot be read named
    /// so, the host's readers with storage of their own kept apart
    /// (a-reader-keeps-its-own-position).
    pub fn owing(&self) -> Owing {
        let mut read = flume_core::deliveries::Read::default();
        for (drive, store) in self.stores() {
            if !store.speaks(DELIVERIES) {
                continue;
            }
            match store.delivery_events(0) {
                Ok(given) => {
                    read.stores.insert(
                        drive,
                        Arc::new(flume_core::deliveries::StoreEvents {
                            events: given.events,
                            settled: given.settled,
                        }),
                    );
                }
                Err(why) => {
                    read.unread.insert(drive, why);
                }
            }
        }
        flume_core::deliveries::owing(&read, self.host.now(), &self.host.readers_with_storage())
    }

    /// Records the delivery of `message` to `readers` under `key` in the
    /// store of `drive` now, through weir's `record` over that store's
    /// events, expiring a week after, as an act that recorded it would
    /// have; nothing where the store holds the key.
    pub fn record(
        &self,
        drive: &str,
        key: &str,
        message: &str,
        readers: &[&str],
    ) -> Result<(), String> {
        let store = self.drives.open(drive);
        let events = store.delivery_events(0)?.events;
        let at = flume_core::deliveries::time(self.host.now());
        match weir_delivery::record(&events, key, message, readers, &at, 604_800)
            .map_err(|refusal| refusal.to_string())?
        {
            weir_delivery::Recorded::Add(delivery) => {
                let event = event_of_delivery(&delivery.into())?;
                store.commit(&[event]).map(|_| ())
            }
            weir_delivery::Recorded::Held { .. } => Ok(()),
        }
    }

    /// The key of the newest delivery recorded of the end `end_key` of the
    /// place `short`, `<kind>--<name>`, as its launch's token keys it.
    pub fn delivery_key(&self, short: &str, end_key: &str) -> Option<String> {
        let prefix = format!("{short}/");
        let suffix = format!("/{end_key}");
        self.deliveries()
            .into_iter()
            .rev()
            .find_map(|event| match event {
                weir_delivery::Event::Delivery(delivery)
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
    /// as a recipient that acts on an end does
    /// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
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
    /// does.
    pub fn confirm_every(&self, recipient: &str) {
        self.engine().inbox(recipient, None, true);
    }

    /// Every recipient of every document on the host confirming every end
    /// pending for it, by its inbox confirming on receipt.
    pub fn confirm_all(&self) {
        let mut recipients: Vec<String> = vec![];
        for read in self.store.every_versioned() {
            for end in &read.state.ends {
                for recipient in end.recipients(&read.state.place.recipients) {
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
}

/// Whether `kind` is one of flume's newest versions, which a bare world
/// lacks.
fn newest(kind: &Kind) -> bool {
    matches!(
        (kind.name.as_str(), kind.version),
        ("change", 4..=15) | ("chore" | "fix", 2..=4)
    )
}

/// A stage of a repository's or a launch's kind.
pub fn stage(name: &str, deliverable: Option<Deliverable>, prompt: &str) -> Stage {
    Stage {
        name: name.into(),
        prompt: prompt.into(),
        policy: match deliverable {
            None | Some(Deliverable::Claims) => Policy::Manual,
            Some(_) => Policy::Auto,
        },
        deliverables: deliverable.into_iter().collect(),
        agents: vec![Settings::default()],
        quiet_limit: None,
        send_back_to: None,
        send_back_limit: None,
        makes: vec![],
        repeats: false,
        hibernates: false,
        standing: None,
        context: None,
    }
}

/// A kind of a repository's or a launch's, at version 1. One that lands
/// nothing ends in a manual stage where that stage delivers something, so its
/// place stands for its caller's word at its end and a scenario reads it there;
/// [`ends_by_itself`] gives the kind that asks for no word
/// (a-stages-end-takes-the-policy-auto-or-manual).
pub fn kind(name: &str, lands: bool, mut stages: Vec<Stage>) -> Kind {
    if let Some(last) = stages.last_mut().filter(|_| !lands) {
        last.policy = Policy::Manual;
    }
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
        lands_as: None,
        statechart: None,
    }
}

/// A statechart kind of a repository's or a launch's, at version 1, as its
/// kinds profile gives it: `text` its table spelled alone, which the fake
/// kinds reads back through weir's crate, landing where `text` says
/// `lands = true`, and `stages` each stage-template state's parameters by
/// its path. Each stage of one that lands nothing is manual, as [`kind`]'s
/// last is, but one whose pass goes on to another state.
pub fn chart_kind(name: &str, text: &str, stages: Vec<(&str, ChartStage)>) -> Kind {
    let lands = text.contains("lands = true");
    let policy = |path: &str| match lands || passes_on(text, path) {
        true => Policy::Auto,
        false => Policy::Manual,
    };
    Kind {
        name: name.into(),
        version: 1,
        branch_prefix: name.into(),
        starts_unready: false,
        lands,
        agents: KindSettings::default(),
        label: None,
        stages: vec![],
        fix: None,
        fix_limit: None,
        lands_as: None,
        statechart: Some(KindStatechart {
            title: name.into(),
            text: text.into(),
            stages: stages
                .into_iter()
                .map(|(path, stage)| {
                    let policy = policy(path);
                    (path.to_string(), ChartStage { policy, ..stage })
                })
                .collect(),
        }),
    }
}

/// Whether `text`, a statechart's table, takes the state at `path` to one that
/// is not final once its stage passed.
fn passes_on(text: &str, path: &str) -> bool {
    let body = |path: &str| {
        let parts: Vec<&str> = path.split('.').collect();
        let pairs = parts.chunks(2).map(|pair| pair.join(".states."));
        let header = format!(
            ".regions.{}]\n",
            pairs.collect::<Vec<_>>().join(".regions.")
        );
        let at = text.find(&header)? + header.len();
        text[at..].split("\n[").next()
    };
    let to = body(path)
        .and_then(|body| body.split_once("final = \"passed\" }, to = \""))
        .and_then(|(_, to)| to.split('"').next());
    let next = to
        .zip(path.rsplit_once('.'))
        .and_then(|(to, (region, _))| body(&format!("{region}.{to}")));
    next.is_some_and(|next| !next.contains("final = true"))
}

/// `kind` with each stage that delivers something auto, so a place of one that
/// lands nothing is over at its end with no caller's word
/// (a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done).
pub fn ends_by_itself(mut kind: Kind) -> Kind {
    for stage in &mut kind.stages {
        if !stage.deliverables.is_empty() && !stage.proposes() {
            stage.policy = Policy::Auto;
        }
    }
    for stage in kind
        .statechart
        .iter_mut()
        .flat_map(|of| of.stages.values_mut())
    {
        stage.policy = Policy::Auto;
    }
    kind
}

/// A stage template's parameters: `agents`, joined by all, delivering
/// `deliverable`, its sessions' prompt `prompt`.
pub fn chart_stage(agents: ChartAgents, deliverable: Deliverable, prompt: &str) -> ChartStage {
    ChartStage {
        policy: Policy::Auto,
        command: None,
        standing: None,
        context: None,
        agents,
        join: Join::All,
        deliverables: vec![deliverable],
        prompt: Some(prompt.into()),
        on_fail: None,
        send_back_limit: None,
    }
}

/// `n` agents listed, each of the layers' settings alone.
pub fn listed(n: usize) -> ChartAgents {
    ChartAgents::Entries(vec![Settings::default(); n])
}

/// The repository's kind `research`, landing nothing, its one stage
/// `talk` a conversation its kind hibernates, whose prompt asks for the
/// words a retry gives.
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
/// delivering commits, which its kind hibernates.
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
/// lie.
pub const ACME: &str = "acme";
pub const ACME_KINDS: &str = "/kinds/acme";

/// The world's second repository, which a standing role reads beside
/// the world's own.
pub const BLUEPRINTS: &str = "/blueprints";

/// acme's source's kind `desk`, landing nothing, its one stage `talk` a
/// conversation its kind hibernates, as a standing role's kind is.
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
    /// host's lock, the host declaring acme as a source
    /// (nothing-from-outside-runs-unlocked).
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
    /// history, made where it was not: its `main`'s head.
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
    /// its id from the fake git's common directory.
    pub fn identity(kind: &str, name: &str, stage: &str, start: u32) -> Identity {
        Identity {
            repository: flume_core::repository_id(&format!("{REPOSITORY}/.git")),
            place: format!("{kind}--{name}"),
            stage: stage.into(),
            start,
            resume: 0,
        }
    }

    /// The host's agents running, as status counts them against its room:
    /// each start whose observation is not exited
    /// (one-observation-says-whether-a-starts-agent-lives).
    pub fn queue_running(&self) -> u32 {
        match self.engine().status(None) {
            flume_core::Answer::Status { host, .. } => host.running,
            _ => u32::MAX,
        }
    }

    pub fn stage_state(&self, place: &PlaceId, stage: &str) -> Option<StageState> {
        self.held(place)?
            .stages
            .iter()
            .find(|held| held.name == stage)
            .map(|held| held.state)
    }

    /// Has the place `id` kept once its work is over, by a file that nobody
    /// committed, so its held state is read after its end.
    pub fn keeps(&self, id: &PlaceId) {
        let holds = Holds {
            untracked: vec!["kept.txt".into()],
            ..Holds::default()
        };
        self.place.set_holds(&id.0, holds);
    }

    /// The prompt the start under `identity` was opened with.
    pub fn prompt(&self, place: &PlaceId, identity: &Identity) -> Option<String> {
        let held = self.held(place)?;
        held.stages
            .iter()
            .filter_map(|stage| stage.start.as_ref())
            .find(|start| &start.identity == identity)
            .map(|start| start.prompt.text.clone())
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
    /// first `ticked` of its tasks ticked.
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
    /// places settles none first and a scenario settles them itself.
    pub fn keep_watch(&self) {
        let watched = Watched {
            began: self.host.now(),
            bound: 7 * 24 * 60 * 60,
            by: None,
            ended: None,
            own: true,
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
    /// launched as `given` launches it and settled once, its talk begun.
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
    /// launched and settled once, its code begun.
    pub fn patching(&self, name: &str) -> Result<PlaceId, String> {
        self.patching_unstalled(name, None)
    }

    /// The same, the place stalled only `stall_after` where it is given.
    pub fn patching_unstalled(
        &self,
        name: &str,
        stall_after: Option<Seconds>,
    ) -> Result<PlaceId, String> {
        self.kinds.set_kinds(
            REPOSITORY,
            vec![research_that_hibernates(), patch_that_hibernates()],
        );
        let id = World::id("patch", name);
        launched(&self.engine.launch(&Launch {
            stall_after,
            ..launch("patch", name, Some("mend it"))
        }))?;
        self.settle(&id);
        match self.stage_state(&id, "code") {
            Some(StageState::Begun) => Ok(id),
            other => Err(format!("code did not begin: {other:?}")),
        }
    }

    /// Has each stage of `stages` of flume's own kind `named`, none of them
    /// its first, wait for its caller's retry at each version the world
    /// holds: the stage before it is manual
    /// (a-stages-end-takes-the-policy-auto-or-manual).
    pub fn has_wait(&self, named: &str, stages: &[&str]) {
        self.with_own(named, |kind| {
            for next in 1..kind.stages.len() {
                if stages.contains(&kind.stages[next].name.as_str()) {
                    kind.stages[next - 1].policy = Policy::Manual;
                }
            }
        });
    }

    /// Has each version of flume's own kind `named` that the world holds
    /// be as `change` makes it.
    pub fn with_own(&self, named: &str, change: impl Fn(&mut Kind)) {
        let own = flumes_own()
            .into_iter()
            .filter(|kind| !newest(kind))
            .map(|mut kind| {
                if kind.name == named {
                    change(&mut kind);
                }
                kind
            })
            .collect();
        self.kinds.set_own(own);
    }

    /// Has the first stage of a place of flume's own kind `named`, launched
    /// into `repository`, stand unstarted until a retry names it: the
    /// readiness fails, and the kind starts no stage in an unready place. The
    /// retry starts it once [`World::stands_ready`] mended the readiness.
    pub fn stands_unready(&self, repository: &str, named: &str) {
        self.place
            .set_readiness(repository, &[("install", false, "no network")]);
        let own = flumes_own()
            .into_iter()
            .filter(|kind| !newest(kind))
            .map(|mut kind| {
                kind.starts_unready &= kind.name != named;
                kind
            })
            .collect();
        self.kinds.set_own(own);
    }

    /// Has the readiness of `repository`'s places pass.
    pub fn stands_ready(&self, repository: &str) {
        self.place
            .set_readiness(repository, &[("install", true, "")]);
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
                vec![stage(
                    "work",
                    deliverable,
                    "{{brief}}{{#words}}\n\n{{words}}{{/words}}",
                )],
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

/// The host's id that the `host.toml` of the drive planning offers into
/// names, of the cloud's form: `hst-` and 32 hexadecimal digits.
pub const HOST_ID: &str = "hst-0123456789abcdef0123456789abcdef";

/// Another host of the same drive, as the cloud names it.
pub const OTHER_HOST: &str = "hst-fedcba9876543210fedcba9876543210";

/// The drive planning offers launches into, which the host's attachments
/// name.
pub const OFFERED_DRIVE: &str = "drv-offers";

/// The repository's address that planning's offers name, whose clone the
/// fake host keeps at the world's repository where a scenario sets it
/// ([`World::keep_clone`]).
pub const OFFERED: &str = "acme/atlas";

/// One offer of planning's, as `v1.LaunchOffered` gives it, or as
/// `v7.LaunchOffered` does where it holds `parameters`, or as
/// `v9.LaunchOffered` does where it holds `work`, or as
/// `v10.LaunchOffered` does where it holds `elaboration`: by default
/// the kind `fix` named `store-drives` in `acme/atlas` on `main`, with a
/// brief, in no stream named, at priority 0.
#[derive(Clone, Debug)]
pub struct Offer {
    pub launch: String,
    pub lease: i64,
    pub expires_at: Seconds,
    pub repository: String,
    pub kind: String,
    pub name: String,
    pub brief: String,
    pub base: Option<String>,
    pub stream: Option<String>,
    pub priority: i64,
    pub intent: Option<String>,
    pub hold_submission: bool,
    /// Version 7's `parameters`, text or null. None in version 1.
    pub parameters: Option<serde_json::Value>,
    /// The name of version 9's `planned_work`, a bolt's for a base place and
    /// else a unit's, whose id [`made_up_work_id`] gives. None in versions 1
    /// and 7.
    pub work: Option<String>,
    /// The commit of version 9's `saved`, saved under lease 1 of
    /// `launch-saved`.
    pub saved: Option<String>,
    /// Version 10's `elaboration`, an id or null. None in the versions
    /// before it.
    pub elaboration: Option<Option<String>>,
    /// Version 10's `host`, given where `elaboration` is.
    pub host: Option<String>,
}

impl Offer {
    /// The offer of `launch` at the lease `lease`, expiring at
    /// `expires_at` by the fake host's clock.
    pub fn new(launch: &str, lease: i64, expires_at: Seconds) -> Offer {
        Offer {
            launch: launch.into(),
            lease,
            expires_at,
            repository: OFFERED.into(),
            kind: "fix".into(),
            name: "store-drives".into(),
            brief: "Give each drive its store.".into(),
            base: Some("main".into()),
            stream: None,
            priority: 0,
            intent: None,
            hold_submission: false,
            parameters: None,
            work: None,
            saved: None,
            elaboration: None,
            host: None,
        }
    }

    /// `v1.LaunchOffered` of the offer, `v7.LaunchOffered`,
    /// `v9.LaunchOffered` or `v10.LaunchOffered`.
    pub fn event(&self) -> Event {
        let mut args = serde_json::json!({
            "launch": self.launch,
            "lease": self.lease,
            "expires_at": rfc3339_of(self.expires_at),
            "repository": self.repository,
            "kind": self.kind,
            "name": self.name,
            "brief": self.brief,
            "base": self.base,
            "stream": self.stream,
            "priority": self.priority,
            "intent": self.intent,
            "hold_submission": self.hold_submission,
        });
        let name = match &self.parameters {
            parameters if self.elaboration.is_some() => {
                args["parameters"] = parameters.clone().unwrap_or_default();
                args["elaboration"] = serde_json::json!(self.elaboration.clone().flatten());
                args["host"] = serde_json::json!(self.host);
                for none in ["saved", "planned_work"] {
                    args[none] = serde_json::Value::Null;
                }
                let fields = args.as_object_mut().expect("an object");
                fields.remove("hold_submission");
                for (of_nine, of_ten) in [("launch", "launch_id"), ("lease", "lease_number")] {
                    let value = fields.remove(of_nine).expect("the offer's lease");
                    fields.insert(of_ten.into(), value);
                }
                name_of::<v10::LaunchOffered>()
            }
            parameters if self.work.is_some() || self.saved.is_some() => {
                args["parameters"] = parameters.clone().unwrap_or_default();
                let fields = args.as_object_mut().expect("an object");
                fields.remove("hold_submission");
                if let Some(work) = &self.work {
                    let id = made_up_work_id(work);
                    let type_ = if self.kind == "train" { "bolt" } else { "unit" };
                    args["planned_work"] = serde_json::json!({"type": type_, "id": id});
                }
                if let Some(head) = &self.saved {
                    args["saved"] = serde_json::json!({
                        "head": head, "launch": "launch-saved", "lease": 1, "stage": "code",
                    });
                }
                name_of::<v9::LaunchOffered>()
            }
            Some(parameters) => {
                args["parameters"] = parameters.clone();
                name_of::<v7::LaunchOffered>()
            }
            None => name_of::<v1::LaunchOffered>(),
        };
        Event::read(name, args)
            .unwrap_or_else(|refused| panic!("an offer that fits its schema: {refused}"))
    }
}

impl World {
    /// flume's store of the drive planning offers into, open, and the
    /// host's attachments naming the drive, as a `host.toml` of it does.
    pub fn offers_drive(&self) -> Arc<FakeDriveStore> {
        self.host.set_attached_drives(&[OFFERED_DRIVE]);
        self.drives.open(OFFERED_DRIVE)
    }

    /// The fake host keeps its clone of `acme/atlas` at the world's
    /// repository.
    pub fn keep_clone(&self) {
        self.host.set_clone(OFFERED, Some(REPOSITORY));
    }

    /// `branch` living on the merge queue's remote, at its head now.
    pub fn base_on_the_queues_remote(&self, branch: &str) -> Result<(), String> {
        let revision = self.git.branch_head(REPOSITORY, branch).ok_or("no head")?;
        self.git
            .set_remote(REPOSITORY, QUEUE_REMOTE, branch, &revision);
        let at = BaseRevision::At { revision };
        self.queue.set_base(REPOSITORY, branch, at);
        Ok(())
    }

    /// Planning's offer, brought into the offered drive's store settled,
    /// as its sync brings another writer's events.
    pub fn bring_offer(&self, offer: &Offer) {
        self.offers_drive().commit_as_another_host(&[offer.event()]);
    }

    /// `host`'s take of lease `lease` of `launch` for the place `place`,
    /// brought into the offered drive's store settled, as its sync brings
    /// another writer's events.
    pub fn bring_take(&self, launch: &str, lease: i64, place: &str, host: &str) {
        let take = lease_taken_event(
            launch,
            lease,
            place,
            Some(host),
            &rfc3339_of(self.host.now()),
        );
        self.offers_drive().commit_as_another_host(&[take]);
    }

    /// flume host decides the offered drive's offers as the host
    /// `HOST_ID`, as its lead does.
    pub fn decide_offers(&self) -> Result<flume_core::OffersDecided, String> {
        self.engine().decide_offers(OFFERED_DRIVE, HOST_ID)
    }

    /// Each take the offered drive's store's copy holds, settled or not,
    /// by its launch, its lease's number, its place and its host.
    pub fn takes(&self) -> Vec<(String, i64, String, Option<String>)> {
        self.offers_drive()
            .events()
            .into_iter()
            .filter_map(|event| match event {
                Event::LeaseTaken(take) => Some((
                    take.launch.0.clone(),
                    take.lease,
                    take.place.0.clone(),
                    take.host.clone(),
                )),
                _ => None,
            })
            .collect()
    }

    /// Each decline the offered drive's store's copy holds, settled or
    /// not, by its launch, its lease's number, its host, its reason and its
    /// words.
    pub fn declines(&self) -> Vec<(String, i64, String, String, String)> {
        self.offers_drive()
            .events()
            .into_iter()
            .filter_map(|event| match &event {
                Event::V10LaunchDeclined(decline) => Some((
                    decline.launch_id.0.clone(),
                    *decline.lease_number,
                    decline.host.clone(),
                    event.args()["reason"]
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                    decline.words.clone(),
                )),
                _ => None,
            })
            .collect()
    }
}

/// `act`, a call of the core whose merge queue's call a stop ends, run to
/// that end: the words it ended halted with, or that it ended otherwise
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
pub fn halted<T>(act: impl FnOnce() -> T) -> Result<String, String> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(act)) {
        Ok(_) => Err("the call was not halted".into()),
        Err(payload) => match payload.downcast::<Halted>() {
            Ok(halted) => Ok(halted.words),
            Err(payload) => std::panic::resume_unwind(payload),
        },
    }
}
