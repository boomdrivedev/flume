//! A place's state, read from flume's store as its events give it, its
//! materials read from its own folder, and each act's decision committed
//! as the place's events
//! (`each-place-is-a-state-machine-built-from-its-events`). An act reads
//! the place, decides, and commits the events of its decision, each
//! holding only its own facts (`each-event-of-a-place-holds-its-own-facts`);
//! flume host decides one place's acts in turn, so no act decides against
//! a state another act has moved
//! (`flume-host-decides-each-places-events-in-turn`).

use crate::base::base_place;
use crate::status::waiting_on;
use crate::telemetry::{signals_between, Tracing};
use crate::{Engine, Outcome};
use flume_seams::{
    digest_of, place_event, Act, EffectAct, EndHeld, EndOf, HeldState, Over, Phase, PlaceId,
    Seconds, Signal, StageState, StartHeld, StopShortWaited, Verdict, Waiting, WaitingOn, Waits,
};
use serde_json::{json, Map, Value};

/// The event an act commits: its name, its own fields, and the bytes of
/// each material its fields name by digest, written before it is committed.
#[derive(Clone, Debug)]
pub struct Commit {
    name: &'static str,
    fields: Map<String, Value>,
    materials: flume_seams::Named,
}

impl Commit {
    /// The event `v1.<name>`, with no field of its own yet.
    pub fn of(name: &'static str) -> Commit {
        Commit {
            name,
            fields: Map::new(),
            materials: vec![],
        }
    }

    /// The event with its field `key` holding `value`, each material it
    /// holds named by its digest.
    pub fn with(mut self, key: &str, value: impl serde::Serialize) -> Commit {
        let (written, named) = flume_seams::named_with(|| serde_json::to_value(value));
        self.fields
            .insert(key.to_string(), written.unwrap_or(Value::Null));
        self.materials.extend(named);
        self
    }

    /// The event with its field `key` holding `value` where it has one.
    pub fn with_some(self, key: &str, value: Option<impl serde::Serialize>) -> Commit {
        match value {
            Some(value) => self.with(key, value),
            None => self,
        }
    }

    /// The event's name, `v1.<Name>`.
    /// Its fact `key`, where it holds one.
    pub(crate) fn field(&self, key: &str) -> Option<&Value> {
        self.fields.get(key)
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    /// The event's name, its own fields, and the digest and bytes of each
    /// material its fields name.
    pub fn into_parts(self) -> (&'static str, Map<String, Value>, flume_seams::Named) {
        (self.name, self.fields, self.materials)
    }

    /// The event naming the stage at `index` of `held`, by its index and
    /// its name.
    pub(crate) fn of_stage(self, held: &HeldState, index: usize) -> Commit {
        let name = held
            .stages
            .get(index)
            .map(|stage| stage.name.clone())
            .unwrap_or_default();
        self.with("index", index).with("stage", name)
    }

    /// The event naming the start of the stage at `index` of `held`, by
    /// its stage and its number.
    pub(crate) fn of_start(self, held: &HeldState, index: usize) -> Commit {
        let n = held
            .stages
            .get(index)
            .and_then(|stage| stage.start.as_ref())
            .map_or(1, |start| start.n);
        self.of_stage(held, index).with("start", n)
    }

    /// The event naming why the place's work is over: its word, and a
    /// landing's commit.
    pub(crate) fn with_over(self, over: &Over) -> Commit {
        match over {
            Over::Landed { commit } => self.with("over", "landed").with("commit", commit),
            Over::Dropped => self.with("over", "dropped"),
            Over::Done => self.with("over", "done"),
        }
    }

    /// Whether the event is a request of a caller or an agent, which
    /// carries the request's id.
    fn is_request(&self) -> bool {
        self.name.ends_with("Asked") || self.name == "v1.AnswerGiven" || self.name == "v1.NeedsSaid"
    }
}

/// The digest of a place's location, by which flume finds the place live
/// there.
pub fn location_digest(place: &PlaceId) -> String {
    digest_of(place.0.as_bytes())
}

impl Engine {
    /// A place's state as its events give it, its materials read, by its
    /// location; none where flume's store holds no place there.
    pub fn held(&self, place: &PlaceId) -> Option<HeldState> {
        let id = self.store_id_at(place)?;
        let mut held = self.drive.place(&id).ok()??;
        self.hydrate(&mut held);
        if held.place.materials.is_read() {
            held.place.id = place_id_of(&held);
        } else {
            held.place.id = place.clone();
        }
        Some(held)
    }

    /// The id in flume's store of the place `place` names: the place at its
    /// location, one not tidied before one tidied; or, for a tidied place
    /// named `<location>@<at>`, the one tidied there then.
    pub(crate) fn store_id_at(&self, place: &PlaceId) -> Option<String> {
        if let Some((location, at)) = tidied_name(place) {
            return self
                .drive
                .places()
                .ok()?
                .into_iter()
                .find(|held| {
                    held.place.location_digest == digest_of(location.as_bytes())
                        && matches!(held.phase, Phase::Tidied { at: tidied, .. } if tidied == at)
                })
                .and_then(|held| held.store_id().map(str::to_string));
        }
        let id = self.drive.at(&location_digest(place)).ok().flatten()?;
        let tidied = self
            .drive
            .place(&id)
            .ok()
            .flatten()
            .is_some_and(|held| matches!(held.phase, Phase::Tidied { .. }));
        (!tidied).then_some(id)
    }

    /// Every place flume's store holds and has not removed, each with its
    /// materials read, in order of its id; a tidied one named
    /// `<location>@<at>`.
    pub(crate) fn read_every(&self) -> Vec<HeldState> {
        let mut every = self.drive.places().unwrap_or_default();
        for held in &mut every {
            self.hydrate(held);
            held.place.id = place_id_of(held);
        }
        every.sort_by(|a, b| a.place.id.cmp(&b.place.id));
        every
    }

    /// The place whose events hold the request `id`, a removed place's
    /// too: its state as the store's tables hold it, or, once it is
    /// removed, as its events gave it before its removal.
    pub(crate) fn holding(&self, id: &str) -> Option<HeldState> {
        let store = self.drive.asked(id).ok()??;
        let mut held = match self.drive.place(&store).ok()? {
            Some(held) => held,
            None => {
                let events = self.drive.events(&store).ok()?;
                HeldState::of(
                    events
                        .iter()
                        .take_while(|event| event.name() != "v1.PlaceRemoved"),
                )?
            }
        };
        self.hydrate(&mut held);
        if held.place.materials.is_read() {
            held.place.id = place_id_of(&held);
        }
        Some(held)
    }

    /// Every place flume's store holds and has not removed, as
    /// [`Engine::read_every`] reads them: what `flume store` and the list
    /// read.
    pub fn every_place(&self) -> Vec<HeldState> {
        self.read_every()
    }

    /// Reads each material `held` names from its place's own folder, by its
    /// digest, kept in memory once read, since a material never changes;
    /// the place by its location once its launch's materials are read. The
    /// place flume's store holds under `id`, as a command names it: by its
    /// location, a tidied place by `<location>@<at>`; none where the store
    /// holds none or its materials cannot be read.
    pub fn place_of_store_id(&self, id: &str) -> Option<PlaceId> {
        let mut held = self.drive.place(id).ok()??;
        self.hydrate(&mut held);
        held.place.materials.is_read().then(|| place_id_of(&held))
    }

    pub(crate) fn hydrate(&self, held: &mut HeldState) {
        let Some(id) = held.store_id().map(str::to_string) else {
            return;
        };
        held.each_material(&mut |slot| {
            if slot.slot_read() {
                return;
            }
            let digest = slot.slot_digest().to_string();
            let cached = crate::lock(&self.materials).get(&digest).cloned();
            let bytes = cached.or_else(|| {
                let bytes = self.store.material(&id, &digest)?;
                crate::lock(&self.materials).insert(digest.clone(), bytes.clone());
                Some(bytes)
            });
            if let Some(bytes) = bytes {
                let _ = slot.slot_fill(&bytes);
            }
        });
        if held.place.materials.is_read() && !held.place.materials.location.is_empty() {
            held.place.id = PlaceId::new(held.place.materials.location.clone());
        }
    }

    /// Writes each material of `named`, by its digest and bytes, into the
    /// own folder of the place `id` in flume's store, before an event that
    /// names it is committed; once each, kept in memory once written; or
    /// why not.
    pub(crate) fn write_named(&self, id: &str, named: &[(String, Vec<u8>)]) -> Result<(), String> {
        for (digest, bytes) in named {
            let key = (id.to_string(), digest.clone());
            if crate::lock(&self.written).contains(&key) {
                continue;
            }
            self.store
                .write_material(id, bytes)
                .map_err(|why| self.refused(&why))?;
            crate::lock(&self.written).insert(key);
            crate::lock(&self.materials).insert(digest.clone(), bytes.clone());
        }
        Ok(())
    }

    /// The place's own folder, by its id in flume's store; the folder of no
    /// place where none stands at its location.
    pub fn folder(&self, place: &PlaceId) -> String {
        let id = self.store_id_at(place).unwrap_or_default();
        self.store.folder(&id)
    }

    /// Every line of `made.jsonl` in the place's own folder.
    pub(crate) fn made_of(&self, place: &PlaceId) -> Vec<String> {
        let id = self.store_id_at(place).unwrap_or_default();
        self.store.made(&id)
    }

    /// Writes `text` whole at `path` in the place's own folder.
    pub(crate) fn write_file_at(
        &self,
        place: &PlaceId,
        path: &str,
        text: &str,
    ) -> Result<(), String> {
        let id = self
            .store_id_at(place)
            .ok_or_else(|| format!("no place {place} stands on this host"))?;
        self.store.write_file(&id, path, text)
    }

    /// The own folder of the place `held`.
    pub(crate) fn folder_of(&self, held: &HeldState) -> String {
        self.store.folder(held.store_id().unwrap_or_default())
    }

    /// The request's id the act being asked carries, where a command asked
    /// it.
    pub(crate) fn asked_id(&self) -> Option<String> {
        crate::lock(&self.asking).clone()
    }

    /// A new place's launch, its request committed before anything acts on
    /// it: its trace, its place's span and the launch's time named, its
    /// materials written, and its `LaunchAsked` committed; or why not, a
    /// place standing at its location or the store refusing the commit.
    pub fn ask_launch(
        &self,
        state: &HeldState,
        launch: &flume_seams::Launch,
    ) -> Result<(), String> {
        if self
            .held(&state.place.id)
            .is_some_and(|held| !matches!(held.phase, Phase::Gone { .. } | Phase::Tidied { .. }))
        {
            return Err(format!("the place {} already stands", state.place.id));
        }
        let mut first = state.clone();
        if first.trace.is_none() {
            first.trace = Some(crate::telemetry::new_trace(
                self.host.now(),
                &mut |digits| self.new_id(digits),
            ));
        }
        let signals = self.trace(None, &first);
        let id = first.store_id().unwrap_or_default().to_string();
        let request = self.asked_id().unwrap_or_else(|| request_id(&id, 0));
        // The launch's request, as the machine decides it from the place
        // its act resolved.
        let asked = crate::Asked {
            id: request,
            request: crate::Request::Launch(Box::new(launch.clone())),
        };
        let launch = match crate::machine::decide(&first, &asked, &crate::Readings::default()) {
            Ok(crate::machine::Decided::Commit(event)) => event,
            Ok(_) => return Err(format!("the place {} already stands", state.place.id)),
            Err(crate::Refused(why)) => return Err(why),
        };
        self.write_named(&id, &launch.materials)?;
        let launch = place_event(launch.name, &id, self.host.now(), launch.fields)?;
        self.drive
            .commit(&[launch])
            .map_err(|why| self.refused(&why))?;
        self.hand_on(signals);
        Ok(())
    }

    /// Commits the request `commit` of a caller or an agent of the place,
    /// before anything acts on it, with its id: the id of the command's
    /// ask, or one of the place's own where none was asked; or why not, the
    /// place standing nowhere or the store refusing it, in the store's
    /// words (an-act-is-done-only-after-its-event-is-committed).
    pub(crate) fn commit_request(&self, place: &PlaceId, commit: Commit) -> Result<(), String> {
        let read = self
            .held(place)
            .ok_or_else(|| format!("no place {place} stands on this host"))?;
        // The asked request's event waits for the act's first commit.
        if read.store_id().is_some_and(|id| self.pends(id)) {
            return Ok(());
        }
        // A request the command's ask committed is committed once.
        if self
            .asked_id()
            .is_some_and(|request| read.holds_request(&request))
        {
            return Ok(());
        }
        self.commit_facts(&read, vec![commit]).map(|_| ())
    }

    /// Commits the request of the place that is the whole of its act: the
    /// asked request's event, which the machine decided before the act,
    /// where it waits; else the event `decide` gives from the place's
    /// state, none, or its refusal. Nothing is decided twice, and nothing
    /// is committed where the place holds the asked request's id already.
    pub(crate) fn commit_whole_request(
        &self,
        place: &PlaceId,
        decide: impl FnOnce(&HeldState) -> Result<Option<Commit>, crate::Refused>,
    ) -> Result<(), String> {
        let read = self
            .held(place)
            .ok_or_else(|| format!("no place {place} stands on this host"))?;
        if read.store_id().is_some_and(|id| self.pends(id)) {
            return self.commit_facts(&read, vec![]).map(|_| ());
        }
        match decide(&read) {
            Err(crate::Refused(why)) => Err(why),
            Ok(None) => Ok(()),
            Ok(Some(commit)) => self.commit_request(place, commit),
        }
    }

    /// Keeps `event`, the asked request's of the place `id`, for the act's
    /// first commit of that place.
    pub(crate) fn pend(&self, id: &str, event: Commit) {
        *crate::lock(&self.pending) = Some((id.to_string(), event));
    }

    /// Whether the asked request's event of the place `id` waits for its
    /// act's first commit.
    fn pends(&self, id: &str) -> bool {
        crate::lock(&self.pending)
            .as_ref()
            .is_some_and(|(pending, _)| pending == id)
    }

    /// The asked request's event of the place `id`, taken where it waits.
    pub(crate) fn take_pending(&self, id: &str) -> Option<Commit> {
        let mut pending = crate::lock(&self.pending);
        if pending.as_ref().is_some_and(|(pending, _)| pending == id) {
            return pending.take().map(|(_, event)| event);
        }
        None
    }

    /// Runs `settle` with the asked request's event set aside, so no
    /// settle's commit carries it.
    pub(crate) fn aside<T>(&self, settle: impl FnOnce() -> T) -> T {
        let parked = crate::lock(&self.pending).take();
        let done = settle();
        *crate::lock(&self.pending) = parked;
        done
    }

    /// Reads the place, lets `decide` give its answer and the events of the
    /// act from what it reads, each holding its own facts, and commits them
    /// as [`Engine::commit_facts`] does; the answer, or none where the
    /// place has no state or the store refused the commit, which
    /// [`Engine::take_refusal`] then gives.
    pub(crate) fn act_on<T>(
        &self,
        place: &PlaceId,
        decide: impl FnOnce(&HeldState) -> (T, Vec<Commit>),
    ) -> Option<T> {
        let read = self.held(place)?;
        let (answer, facts) = decide(&read);
        if !facts.is_empty() {
            self.commit_facts(&read, facts).ok()?;
        }
        Some(answer)
    }

    /// Commits `facts`, the events of an act on the place read as `read`,
    /// in one commit, with what the place's state then calls for after
    /// them: each end it shows that it has not recorded, the move it waits
    /// on its caller for, and each wait it reads opened or ended
    /// (`flume_core::reactions`). Each request carries its id, each side
    /// effect begun its key, and each material a fact names is written
    /// first. The place as the events leave it; or the store's words
    /// refusing the commit.
    pub(crate) fn commit_facts(
        &self,
        read: &HeldState,
        facts: Vec<Commit>,
    ) -> Result<HeldState, String> {
        let now = self.host.now();
        let id = read.store_id().unwrap_or_default().to_string();
        if let Some(why) = crate::lock(&self.halted).clone() {
            return Err(why);
        }
        let mut facts = facts;
        let carries = match self.take_pending(&id) {
            Some(request) => {
                facts.insert(0, request);
                true
            }
            None => false,
        };
        let committed = self.commit_carried(read, &id, facts, now);
        // A refused commit that carried the asked request refuses the
        // request: nothing more of its act is committed.
        if let (Err(why), true) = (&committed, carries) {
            *crate::lock(&self.halted) = Some(why.clone());
        }
        committed
    }

    /// [`Engine::commit_facts`]'s commit of `facts`, the asked request's
    /// event among them where it carries it.
    fn commit_carried(
        &self,
        read: &HeldState,
        id: &str,
        facts: Vec<Commit>,
        now: Seconds,
    ) -> Result<HeldState, String> {
        let id = id.to_string();
        let count = self
            .drive
            .events(&id)
            .map(|events| events.len())
            .unwrap_or(0);
        let mut next = read.clone();
        let mut events = vec![];
        let add = |mut fact: Commit,
                   next: &mut HeldState,
                   events: &mut Vec<flume_seams::Event>|
         -> Result<(), String> {
            if fact.is_request() && !fact.fields.contains_key("request") {
                let request = self
                    .asked_id()
                    .filter(|request| !next.holds_request(request))
                    .unwrap_or_else(|| request_id(&id, count + events.len()));
                fact = fact.with("request", request);
            }
            if fact.name == "v1.EffectBegun" {
                if let Some(Value::Object(effect)) = fact.fields.get_mut("effect") {
                    if !effect.contains_key("key") {
                        let act = effect
                            .get("act")
                            .and_then(Value::as_str)
                            .unwrap_or("effect")
                            .to_string();
                        effect.insert(
                            "key".into(),
                            json!(format!("{act}/{}", count + events.len() + 1)),
                        );
                    }
                }
            }
            // Each material the fact names, written before its event is
            // committed, and read again into the place as it stands.
            self.write_named(&id, &fact.materials)?;
            let event =
                place_event(fact.name, &id, now, fact.fields).map_err(|why| self.refused(&why))?;
            HeldState::reads(&event).map_err(|why| self.refused(&why))?;
            next.apply(&event);
            self.hydrate(next);
            events.push(event);
            Ok(())
        };
        for fact in facts {
            add(fact, &mut next, &mut events)?;
        }
        // What the state calls for once the act's events stand, read from
        // that state alone; a second round takes what the first's events
        // call for in turn.
        for _ in 0..3 {
            let reactions = self.reactions(&next, now);
            if reactions.is_empty() {
                break;
            }
            for fact in reactions {
                add(fact, &mut next, &mut events)?;
            }
        }
        let waits = crate::telemetry::wait_facts(&next, now, &mut |digits| self.new_id(digits));
        for fact in waits {
            add(fact, &mut next, &mut events)?;
        }
        let signals = self.trace(Some(read), &next);
        // A refused commit names the place it was of, whatever the store's
        // words, so one refused place's answer names it and no other.
        self.drive.commit(&events).map_err(|why| {
            self.refused(&format!(
                "{why}: flume's store refused a commit of the place {}",
                read.place.id
            ))
        })?;
        self.hand_on(signals);
        Ok(next)
    }

    /// What the place's state `next` calls for, read from it alone at
    /// `now`: each end it shows that its ends do not hold, and the move it
    /// waits on its caller for where that differs from the one it holds.
    pub(crate) fn reactions(&self, next: &HeldState, now: Seconds) -> Vec<Commit> {
        let mut facts = vec![];
        for end in ends_due(next, now) {
            facts.push(
                Commit::of("v1.EndRecorded")
                    .with("key", end.of.end_key().to_string())
                    .with("end", end),
            );
        }
        if crate::telemetry::trace_ends(next) {
            facts.push(Commit::of("v1.TraceEnded"));
        }
        let on_branch = self.on_branch_count(next);
        let waiting = waiting_read(next, on_branch, Some(now));
        if waiting != next.waiting {
            let moved = match (&next.waiting, &waiting) {
                (Some(was), Some(now)) => !was.on.same_move(&now.on),
                (Some(_), None) => true,
                (None, _) => false,
            };
            facts.push(
                Commit::of("v1.WaitingRead")
                    .with("waiting", &waiting)
                    .with("moved", moved),
            );
        }
        facts
    }

    /// Begins the side effect `act` of the place: `EffectBegun` committed
    /// with the effect's key and `facts` beside it, the facts of the
    /// beginning; the key, or none where the place has no state or the
    /// store refused the commit.
    pub(crate) fn begin(
        &self,
        place: &PlaceId,
        act: EffectAct,
        facts: Vec<Commit>,
    ) -> Option<String> {
        let read = self.held(place)?;
        let id = read.store_id()?.to_string();
        let key = format!(
            "{}/{}",
            act.word(),
            self.drive
                .events(&id)
                .map(|events| events.len())
                .unwrap_or(0)
                + 1
        );
        let mut effect = match serde_json::to_value(&act) {
            Ok(Value::Object(effect)) => effect,
            _ => Map::new(),
        };
        effect.insert("key".into(), json!(key));
        let mut begun = vec![Commit::of("v1.EffectBegun").with("effect", Value::Object(effect))];
        begun.extend(facts);
        self.commit_facts(&read, begun).ok()?;
        self.begun.add(place, &key);
        Some(key)
    }

    /// Commits `outcome`, the outcome of the effect `key`, naming the
    /// effect, with `facts` beside it; nothing where the effect is not
    /// open, so an outcome is committed once.
    pub(crate) fn end_effect(
        &self,
        place: &PlaceId,
        key: &str,
        outcome: Commit,
        facts: Vec<Commit>,
    ) -> Option<()> {
        let read = self.held(place)?;
        if !read.effects.contains_key(key) {
            return None;
        }
        let outcome = self.unpathed(&read, outcome);
        let mut ended = vec![outcome.with("effect", key)];
        ended.extend(facts);
        self.commit_facts(&read, ended).ok()?;
        Some(())
    }

    /// `outcome` as its event holds it: a failure's words naming the place
    /// by its name and its own folder as such, never by a path on the
    /// host, whether flume or a seam wrote them (`a-tools-store-holds-no-repository-content`).
    fn unpathed(&self, read: &HeldState, outcome: Commit) -> Commit {
        if outcome.name() != "v1.EffectFailed" {
            return outcome;
        }
        let Some(words) = outcome.field("words").and_then(Value::as_str) else {
            return outcome;
        };
        let folder = self.folder_of(read);
        let mut words = words.to_string();
        if !folder.is_empty() {
            words = words.replace(&folder, "the place's own folder");
        }
        let location = &read.place.materials.location;
        if !location.is_empty() {
            words = words.replace(location.as_str(), &read.place.short());
        }
        Commit::of("v1.EffectFailed").with("words", words)
    }

    /// Keeps `why`, the store's words refusing a commit, for the act to
    /// answer with, and gives them.
    fn refused(&self, why: &str) -> String {
        *crate::lock(&self.refusal) = Some(why.to_string());
        why.to_string()
    }

    /// The store's words refusing the last commit, once, where it refused
    /// one.
    pub fn take_refusal(&self) -> Option<String> {
        crate::lock(&self.refusal).take()
    }

    /// The signals the write from `was`, none for a launch's, to `next`
    /// makes, its spans named in `next`: each id from the host's source of
    /// secrets, and a start's conversation as its agent seam reads it in
    /// the place's own folder (217, 218; design 5, 7).
    fn trace(&self, was: Option<&HeldState>, next: &HeldState) -> Vec<Signal> {
        let folder_of = |next: &HeldState| self.folder_of(next);
        let folder = if next.trace.is_some() {
            Some(folder_of(next))
        } else {
            None
        };
        let conversation = |start: &StartHeld| {
            let folder = folder.clone()?;
            self.agent(&start.program)
                .and_then(|agent| agent.conversation(&folder, &start.identity))
        };
        signals_between(
            was,
            next,
            Tracing {
                now: self.host.now(),
                conversation: &conversation,
            },
        )
    }

    /// A new id of `digits` hex digits, read from a secret of the host's,
    /// so the fakes give fixed ones (217; design 5).
    pub(crate) fn new_id(&self, digits: usize) -> String {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(self.host.secret().0.as_bytes());
        let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        hex[..digits.min(hex.len())].to_string()
    }

    /// Hands `signals` to the engine's telemetry, once their write landed
    /// (216, 217).
    pub(crate) fn hand_on(&self, signals: Vec<Signal>) {
        for signal in signals {
            self.telemetry.send(signal);
        }
    }

    /// Begins the place's removal from flume's tables, its events kept, and
    /// of its own folder with its materials, which runs beside its task;
    /// true where it stands begun, or where no place stands at the name.
    pub fn remove_place(&self, place: &PlaceId) -> bool {
        self.remove(place, false)
    }

    /// Begins the place's removal, of what its make made first where
    /// `undo` says its launch is undone; true where it stands begun, or
    /// where no place stands at the name.
    pub(crate) fn remove(&self, place: &PlaceId, undo: bool) -> bool {
        // The place at the name, or the one tidied there: a tidy removes
        // the place it tidied, which its own name, `<location>@<at>`, reads.
        let id = self
            .store_id_at(place)
            .or_else(|| self.drive.at(&location_digest(place)).ok().flatten());
        let Some(id) = id else {
            return true;
        };
        let Some(named) = self.place_of_store_id(&id) else {
            return false;
        };
        if self.held(&named).is_some_and(|held| {
            held.effects
                .values()
                .any(|open| matches!(open.act, EffectAct::Remove { .. }))
        }) {
            return true;
        }
        self.effect(&named, EffectAct::Remove { undo }).is_ok()
    }

    /// Runs the removal `key` of the place `held` beside its task,
    /// committing nothing: where `undo` says its launch is undone, a
    /// standing role's checkouts made so far and what stands at its
    /// location removed by the place seam, with no teardown and no branch,
    /// or another place's worktree and branch. Each is removed again,
    /// finding nothing, where a restart runs it again. The place's own
    /// folder, whose materials name it, stays until its removal from the
    /// tables, so a restart still finds the place while its removal runs.
    pub(crate) fn run_remove(&self, held: &HeldState, key: &str, undo: bool) -> Outcome {
        let place = &held.place;
        if undo && !base_place(&place.materials.kind) {
            let bound = match self.bound(place) {
                Ok(bound) => bound,
                Err(why) => return Outcome::failed(key, why),
            };
            if place.standing_role() {
                let checkouts = crate::standing_role::checkouts(place);
                if let flume_seams::Removed::Refused { step, words } = bound
                    .place
                    .remove_checkouts(&place.materials.location, &checkouts)
                {
                    return Outcome::failed(
                        key,
                        format!(
                            "the checkouts of {}, whose launch died, were kept at {step}: {words}",
                            place.id
                        ),
                    );
                }
            } else {
                let at = place.place_ref();
                if let flume_seams::PlaceRead::Live { .. } = bound.place.read(&at) {
                    if let flume_seams::Removed::Refused { step, words } = bound.place.remove(&at) {
                        return Outcome::failed(
                            key,
                            format!(
                                "the worktree of {}, whose launch died, was kept at {step}: {words}",
                                place.id
                            ),
                        );
                    }
                }
                // A branch that holds commits its base lacks is kept, and
                // said so; one git would not remove fails the removal, which
                // a round runs again.
                match bound.place.remove_branch(
                    &place.materials.repository,
                    &place.branch,
                    &place.base,
                ) {
                    flume_seams::BranchRemoved::Refused { reason } => {
                        return Outcome::failed(
                            key,
                            format!(
                                "the branch {} of {}, whose launch died, was kept: {reason}",
                                place.branch,
                                place.short()
                            ),
                        );
                    }
                    flume_seams::BranchRemoved::Kept { commits } => self.log(&format!(
                        "the branch {} of {}, whose launch died, was kept: it holds {} commit{} its base lacks",
                        place.branch,
                        place.short(),
                        commits.len(),
                        if commits.len() == 1 { "" } else { "s" }
                    )),
                    flume_seams::BranchRemoved::Removed | flume_seams::BranchRemoved::Gone => {}
                }
            }
        }
        Outcome::of(key, Commit::of("v1.PlaceRemoved"))
    }

    /// Concludes the removal `outcome` of the place: `PlaceRemoved`,
    /// naming it, committed alone, nothing of the place read after it;
    /// then its own folder, which only flume's store reads, removed with
    /// it, and every record of its ends' deliveries let go of; or its
    /// failure committed and logged, the place left as it stood.
    pub(crate) fn conclude_removal(&self, place: &PlaceId, outcome: Outcome) -> bool {
        let Some(before) = self.held(place) else {
            return false;
        };
        if !before.effects.contains_key(&outcome.key) {
            return false;
        }
        let key = outcome.key.clone();
        if let Some(words) = outcome.failure() {
            self.log(&format!("{place} was not removed: {words}"));
            let (commit, facts) = outcome.into_parts();
            return self.end_effect(place, &key, commit, facts).is_some();
        }
        let Some(id) = before.store_id() else {
            return false;
        };
        let mut fields = Map::new();
        fields.insert("effect".into(), json!(key));
        let Ok(removed) = place_event("v1.PlaceRemoved", id, self.host.now(), fields) else {
            return false;
        };
        if self
            .drive
            .commit(&[removed])
            .map_err(|why| self.refused(&why))
            .is_err()
        {
            return false;
        }
        if let Err(why) = self.store.remove(id) {
            self.log(&format!("the folder of {place} was kept: {why}"));
        }
        self.let_go_of(&before);
        true
    }
}

/// The place as the core names it: by its location, and a tidied one by its
/// location and when it was tidied, `<location>@<at>`, kept apart from a
/// place live there since.
pub(crate) fn place_id_of(held: &HeldState) -> PlaceId {
    match &held.phase {
        Phase::Tidied { at, .. } => PlaceId::new(format!("{}@{at}", held.place.materials.location)),
        _ => PlaceId::new(held.place.materials.location.clone()),
    }
}

/// The location and the time a tidied place's name gives, where it is
/// one, `<location>@<at>`.
fn tidied_name(place: &PlaceId) -> Option<(&str, Seconds)> {
    let (location, at) = place.0.rsplit_once('@')?;
    Some((location, at.parse().ok()?))
}

/// A request's id where no command gave one: the SHA-256 of the place's id
/// and how many events it holds, 32 hexadecimal digits, so the same place
/// at the same point gives the same id.
pub(crate) fn request_id(place: &str, count: usize) -> String {
    digest_of(format!("{place}/{count}").as_bytes())[..32].to_string()
}

/// Each end the place's state `next` shows at `now` that its ends do not
/// hold, as [`ends_read`] records them: read from that one state, so a
/// repeat reads none.
pub(crate) fn ends_due(next: &HeldState, now: Seconds) -> Vec<EndHeld> {
    if matches!(
        next.phase,
        Phase::Tidied { .. } | Phase::Gone { at: None, .. }
    ) {
        return vec![];
    }
    let mut read: Vec<EndOf> = vec![];
    for stage in &next.stages {
        let Some(start) = &stage.start else {
            continue;
        };
        let ended = match stage.state {
            StageState::Delivered
            | StageState::EndedShort
            | StageState::Finished
            | StageState::Lost
            | StageState::NeverBegun => true,
            StageState::Stuck => stage.end.is_some(),
            _ => false,
        };
        if !ended {
            continue;
        }
        read.push(EndOf::Stage {
            stage: stage.name.clone(),
            start: start.n,
            state: stage.state,
            quiet_from: if stage.state == StageState::Stuck {
                start.first_quiet
            } else {
                None
            },
            answered: start.answered,
            end: Box::new(stage.end.clone().unwrap_or_default()),
        });
    }
    let submit = next.submission.submits;
    match &next.submission.verdict {
        Some(Verdict::Refused { .. }) | None => {}
        Some(verdict) => read.push(EndOf::Submission {
            submit,
            verdict: verdict.clone(),
        }),
    }
    if let Phase::Over {
        over: Over::Landed { commit },
        ..
    }
    | Phase::Gone {
        over: Over::Landed { commit },
        ..
    } = &next.phase
    {
        if !matches!(next.submission.verdict, Some(Verdict::Landed { .. })) {
            read.push(EndOf::Submission {
                submit,
                verdict: Verdict::Landed {
                    commit: commit.clone(),
                    place_removed: false,
                    branch_removed: false,
                },
            });
        }
    }
    if let Phase::Over {
        over: over @ (Over::Dropped | Over::Done),
        ..
    }
    | Phase::Gone {
        over: over @ (Over::Dropped | Over::Done),
        ..
    } = &next.phase
    {
        read.push(EndOf::Over { over: over.clone() });
    }
    let mut due: Vec<EndHeld> = vec![];
    for of in read {
        if !next.ends.iter().any(|end| end.same(&of)) && !due.iter().any(|end| end.same(&of)) {
            due.push(EndHeld {
                of,
                read_at: now,
                deliveries: vec![],
                answer: None,
                claim: None,
            });
        }
    }
    due
}

/// The move the place waits on its caller for as status, its line and
/// the list give it when asked: as the last settle or act wrote it, but
/// a base place's read again from `on_branch`, the live places on its
/// branch as they stand, keeping since when and whether it stalled where
/// the move is the one written (56, 58, 130, 203; core.15).
pub(crate) fn waiting_now(held: &HeldState, on_branch: Option<usize>) -> Option<Waiting> {
    if base_place(&held.place.materials.kind) {
        waiting_read(held, on_branch, None)
    } else {
        held.waiting.clone()
    }
}

/// The move `held` waits on its caller for, read again, the same move
/// keeping its since and whether it stalled, and a move read for the
/// first time since `now` where one is given.
pub(crate) fn waiting_read(
    held: &HeldState,
    on_branch: Option<usize>,
    now: Option<Seconds>,
) -> Option<Waiting> {
    waiting_on(held, on_branch).map(|mut on| match &held.waiting {
        Some(was) if was.on.same_move(&on) => {
            on.since = was.on.since;
            Waiting {
                on,
                stalled: was.stalled,
            }
        }
        _ => {
            on.since = on.since.or(now);
            Waiting { on, stalled: false }
        }
    })
}

/// Reads the place stalled where it has waited on its caller under no
/// hold's words for its bound, recording the stall as an end once, with
/// the stop-short the place waits on, to be delivered to each recipient,
/// to the role that stop-short named and to the answerer `answerer` reads
/// of the place as the stall is recorded (43, 130, 193; core.24). A hold
/// on the waiting move holds it from stalling until its bound passes:
/// the settle that reads it passed lapses it, recorded with when, and
/// stalls the place again at once, its stall naming the lapsed hold's
/// words. A hold with words never stalls, a stage waiting for room is
/// no move of its caller's (70), and nor is a base place's wait on the
/// places on its branch (203).
pub(crate) fn stall_facts(
    held: &HeldState,
    now: Seconds,
    on_branch: Option<usize>,
    answerer: &dyn Fn(&HeldState) -> Option<String>,
) -> Vec<Commit> {
    let waiting = waiting_read(held, on_branch, Some(now));
    let mut facts = vec![];
    if waiting != held.waiting {
        let moved = match (&held.waiting, &waiting) {
            (Some(was), Some(now)) => !was.on.same_move(&now.on),
            (Some(_), None) => true,
            (None, _) => false,
        };
        facts.push(
            Commit::of("v1.WaitingRead")
                .with_some("waiting", waiting.as_ref())
                .with("moved", moved),
        );
    }
    let Some(waiting) = &waiting else {
        return facts;
    };
    if waiting.on.why == Waits::OnHold && waiting.on.words.is_some() {
        return facts;
    }
    let mut since = waiting.on.since.unwrap_or(now);
    let mut lapsed = None;
    if let Some(hold) = held.waiting_hold() {
        match hold.bound {
            Some(bound) if now.saturating_sub(hold.since) >= bound => {
                lapsed = Some(hold.words.clone().unwrap_or_default());
                since = now;
            }
            _ => return facts,
        }
    } else if waiting.stalled || now.saturating_sub(since) < held.stall_after {
        return facts;
    }
    let of = EndOf::Stall {
        since,
        waiting: waiting.on.move_words(),
        answerer: answerer(held),
        stop_short: stop_short_waited(held, &waiting.on).map(Box::new),
        lapsed: lapsed.clone(),
    };
    // The stall's own end, as this settle read it; one of its key that
    // stands is kept as it is.
    let end = EndHeld {
        of,
        read_at: now,
        deliveries: vec![],
        answer: None,
        claim: None,
    };
    facts.push(
        Commit::of("v1.PlaceStalled")
            .with("end", end)
            .with("lapsed", lapsed.is_some()),
    );
    facts
}

/// The stop-short the move `waiting` answers: the end of the place's
/// current stage's start that ended short, where the move is a retry
/// that answers it, with its words, whether it needs an answer or found
/// work, its key and the role it named; none for any other move (41, 42,
/// 130).
pub(crate) fn stop_short_waited(held: &HeldState, waiting: &WaitingOn) -> Option<StopShortWaited> {
    if waiting.act != Act::Retry || !matches!(waiting.why, Waits::Answer | Waits::PastBound) {
        return None;
    }
    let stage = &held.stages[held.current?];
    if stage.state != StageState::EndedShort {
        return None;
    }
    held.ends.iter().rev().find_map(|end| match &end.of {
        EndOf::Stage {
            stage: name,
            start,
            state: StageState::EndedShort,
            end: read,
            ..
        } if *name == stage.name && *start == stage.starts => Some(StopShortWaited {
            words: read.words.clone(),
            needs: read.needs,
            key: end.of.end_key(),
            addressee: read.addressee.clone(),
        }),
        _ => None,
    })
}
