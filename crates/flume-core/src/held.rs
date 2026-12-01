//! A place's state, read from flume's store as its events give it, its
//! materials read from its own folder, and each act's decision committed
//! as the place's events (each-place-is-a-state-machine-built-from-its-
//! events; design 1, 4, 6). An act reads the place, decides, and commits
//! the event of its decision with each part of the place it sets; flume
//! host decides one place's acts in turn, so no act decides against a
//! state another act has moved (flume-host-decides-each-places-events-in-
//! turn).

use crate::base::base_place;
use crate::status::waiting_on;
use crate::telemetry::{signals_between, Tracing};
use crate::Engine;
use flume_seams::{
    digest_of, place_event, Act, EffectAct, EndHeld, EndOf, HeldState, HoldOn, Over, Parts, Phase,
    PlaceId, Seconds, Signal, StageState, StartHeld, StopShortWaited, Verdict, Waiting, WaitingOn,
    Waits,
};
use serde_json::{json, Map, Value};

/// What an act decided of a place's state.
pub enum Decision<T> {
    /// Commit the act's event with the state as the act left it, then
    /// answer `T`.
    Commit(T),
    /// Commit nothing, and answer `T`.
    Keep(T),
}

/// The event an act commits: its name and its own fields, beside the
/// parts of the place it sets (design 3).
#[derive(Clone, Debug)]
pub struct Commit {
    name: &'static str,
    fields: Map<String, Value>,
}

impl Commit {
    /// The event `v1.<name>`, with no field of its own yet.
    pub fn of(name: &'static str) -> Commit {
        Commit {
            name,
            fields: Map::new(),
        }
    }

    /// The event with its field `key` holding `value`.
    pub fn with(mut self, key: &str, value: impl serde::Serialize) -> Commit {
        self.fields.insert(
            key.to_string(),
            serde_json::to_value(value).unwrap_or(Value::Null),
        );
        self
    }

    /// The event's name, `v1.<Name>`.
    pub fn name(&self) -> &'static str {
        self.name
    }

    /// Whether the event is a request of a caller or an agent, which
    /// carries the request's id (design 3).
    fn is_request(&self) -> bool {
        self.name.ends_with("Asked") || self.name == "v1.AnswerGiven" || self.name == "v1.NeedsSaid"
    }
}

/// The digest of a place's location, by which flume finds the place live
/// there (design 2).
pub fn location_digest(place: &PlaceId) -> String {
    digest_of(place.0.as_bytes())
}

impl Engine {
    /// A place's state as its events give it, its materials read, by its
    /// location; none where flume's store holds no place there (design
    /// 6).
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

    /// The id in flume's store of the place `place` names: the place at
    /// its location, one not tidied before one tidied; or, for a tidied
    /// place named `<location>@<at>`, the one tidied there then (43, 62).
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
    /// `<location>@<at>` (43, 62; design 6).
    pub(crate) fn read_every(&self) -> Vec<HeldState> {
        let mut every = self.drive.places().unwrap_or_default();
        for held in &mut every {
            self.hydrate(held);
            held.place.id = place_id_of(held);
        }
        every.sort_by(|a, b| a.place.id.cmp(&b.place.id));
        every
    }

    /// Every place flume's store holds and has not removed, as
    /// [`Engine::read_every`] reads them: what `flume store` and the list
    /// read (design 6, 9).
    pub fn every_place(&self) -> Vec<HeldState> {
        self.read_every()
    }

    /// Reads each material `held` names from its place's own folder, by
    /// its digest, kept in memory once read, since a material never
    /// changes; the place by its location once its launch's materials
    /// are read (design 1, 2).
    /// The place flume's store holds under `id`, as a command names it:
    /// by its location, a tidied place by `<location>@<at>`; none where
    /// the store holds none or its materials cannot be read (design 7).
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

    /// Writes each material `held` names that the core made, under the
    /// place's id in flume's store, before an event names it; or why not
    /// (design 2).
    fn write_materials(&self, held: &mut HeldState) -> Result<(), String> {
        let Some(id) = held.store_id().map(str::to_string) else {
            return Ok(());
        };
        let mut failed = None;
        held.each_material(&mut |slot| {
            if failed.is_some() || !slot.slot_read() {
                return;
            }
            let digest = slot.slot_digest().to_string();
            if crate::lock(&self.written).contains(&(id.clone(), digest.clone())) {
                return;
            }
            let bytes = slot.slot_bytes();
            match self.store.write_material(&id, &bytes) {
                Ok(_) => {
                    crate::lock(&self.written).insert((id.clone(), digest.clone()));
                    crate::lock(&self.materials).insert(digest, bytes);
                }
                Err(why) => failed = Some(why),
            }
        });
        failed.map_or(Ok(()), Err)
    }

    /// The place's own folder, by its id in flume's store; the folder of
    /// no place where none stands at its location (123; design 10).
    pub fn folder(&self, place: &PlaceId) -> String {
        let id = self.store_id_at(place).unwrap_or_default();
        self.store.folder(&id)
    }

    /// Every line of `made.jsonl` in the place's own folder (128, 129).
    pub(crate) fn made_of(&self, place: &PlaceId) -> Vec<String> {
        let id = self.store_id_at(place).unwrap_or_default();
        self.store.made(&id)
    }

    /// Writes `text` whole at `path` in the place's own folder (196).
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

    /// The own folder of the place `held` (123; design 10).
    pub(crate) fn folder_of(&self, held: &HeldState) -> String {
        self.store.folder(held.store_id().unwrap_or_default())
    }

    /// The request's id the act being asked carries, where a command
    /// asked it (design 4, 8).
    pub(crate) fn asked_id(&self) -> Option<String> {
        crate::lock(&self.asking).clone()
    }

    /// A new place's launch, its request committed before anything acts
    /// on it: its trace, its place's span and the launch's time named, its
    /// materials written, and its `LaunchAsked` committed; or why not, a
    /// place standing at its location or the store refusing the commit
    /// (17, 75, 103, 217; design 3, 4).
    pub fn ask_launch(&self, state: &HeldState) -> Result<(), String> {
        if self
            .held(&state.place.id)
            .is_some_and(|held| !matches!(held.phase, Phase::Gone { .. } | Phase::Tidied { .. }))
        {
            return Err(format!("the place {} already stands", state.place.id));
        }
        let mut first = state.clone();
        let signals = self.trace(None, &mut first);
        self.write_materials(&mut first)?;
        let id = first.store_id().unwrap_or_default().to_string();
        let request = self.asked_id().unwrap_or_else(|| request_id(&id, 0));
        let mut fields = Map::new();
        fields.insert("request".into(), json!(request));
        fields.insert("by".into(), json!(launched_by(&first)));
        fields.insert(
            "record".into(),
            serde_json::to_value(&first.place).map_err(|why| why.to_string())?,
        );
        fields.insert("priority".into(), json!(first.priority));
        fields.insert("stall_after".into(), json!(first.stall_after));
        if let Some(role) = &first.role {
            fields.insert("role".into(), json!(role));
        }
        let launch = place_event(
            "v1.LaunchAsked",
            &id,
            self.host.now(),
            fields,
            &Parts::whole(&first),
        )?;
        self.drive
            .commit(&[launch])
            .map_err(|why| self.refused(&why))?;
        self.hand_on(signals);
        Ok(())
    }

    /// Commits the request `commit` of a caller or an agent of the place,
    /// before anything acts on it, with its id: the id of the command's ask,
    /// or one of the place's own where none was asked; or why not, the
    /// place standing nowhere or the store refusing it, in the store's
    /// words (an-act-is-done-only-after-its-event-is-committed; design 4).
    pub(crate) fn commit_request(&self, place: &PlaceId, commit: Commit) -> Result<(), String> {
        let read = self
            .held(place)
            .ok_or_else(|| format!("no place {place} stands on this host"))?;
        // A request the command's ask committed is committed once.
        if self
            .asked_id()
            .is_some_and(|request| read.holds_request(&request))
        {
            return Ok(());
        }
        let id = read.store_id().unwrap_or_default().to_string();
        let count = self
            .drive
            .events(&id)
            .map(|events| events.len())
            .unwrap_or(0);
        let request = self.asked_id().unwrap_or_else(|| request_id(&id, count));
        let commit = commit.with("request", request);
        let event = place_event(
            commit.name,
            &id,
            self.host.now(),
            commit.fields,
            &Parts::default(),
        )
        .map_err(|why| self.refused(&why))?;
        self.drive
            .commit(&[event])
            .map_err(|why| self.refused(&why))
    }

    /// Reads the place, lets `decide` change it as the act decides, and
    /// commits `commit` with every part of the place as the act left it,
    /// each end it read recorded once and each wait it opened or ended,
    /// in one commit. None where the place has no state, or the store
    /// refused the commit, which [`Engine::take_refusal`] then gives
    /// (design 4, 6).
    pub fn decide<T>(
        &self,
        place: &PlaceId,
        commit: Commit,
        mut decide: impl FnMut(&mut HeldState) -> Decision<T>,
    ) -> Option<T> {
        let read = self.held(place)?;
        let mut next = read.clone();
        match decide(&mut next) {
            Decision::Keep(answer) => Some(answer),
            Decision::Commit(answer) => {
                if next == read {
                    return Some(answer);
                }
                match self.commit_decided(&read, &mut next, commit) {
                    Ok(()) => Some(answer),
                    Err(_) => None,
                }
            }
        }
    }

    /// As [`Engine::decide`], the event to commit named by `commit` from
    /// the act's answer and the place as it decided it, so an act whose
    /// decision begins a side effect commits its `EffectBegun`, and one
    /// that decides otherwise commits what it read (design 4).
    pub(crate) fn decide_as<T>(
        &self,
        place: &PlaceId,
        mut decide: impl FnMut(&mut HeldState) -> Decision<T>,
        commit: impl Fn(&T, &HeldState) -> Commit,
    ) -> Option<T> {
        let read = self.held(place)?;
        let mut next = read.clone();
        match decide(&mut next) {
            Decision::Keep(answer) => Some(answer),
            Decision::Commit(answer) => {
                if next == read {
                    return Some(answer);
                }
                let mut commit = commit(&answer, &next);
                if commit.name == "v1.EffectBegun" {
                    commit = self.keyed(&read, commit);
                }
                self.commit_decided(&read, &mut next, commit).ok()?;
                Some(answer)
            }
        }
    }

    /// The `EffectBegun` `commit` with its effect's key, `<act>/<n>`, `n`
    /// one more than the events the place holds (design 3, 5).
    fn keyed(&self, read: &HeldState, mut commit: Commit) -> Commit {
        let id = read.store_id().unwrap_or_default();
        let n = self
            .drive
            .events(id)
            .map(|events| events.len())
            .unwrap_or(0)
            + 1;
        if let Some(Value::Object(effect)) = commit.fields.get_mut("effect") {
            let act = effect
                .get("act")
                .and_then(Value::as_str)
                .unwrap_or("effect")
                .to_string();
            effect.insert("key".into(), json!(format!("{act}/{n}")));
        }
        commit
    }

    /// Begins the side effect `act` of the place: `decide` changes the
    /// place as the beginning sets it, and `EffectBegun` is committed with
    /// the effect's key; the key, or none where the place has no state or
    /// the store refused the commit (design 3, 5).
    pub(crate) fn begin(
        &self,
        place: &PlaceId,
        act: EffectAct,
        mut decide: impl FnMut(&mut HeldState),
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
        let mut next = read.clone();
        decide(&mut next);
        let commit = Commit::of("v1.EffectBegun").with("effect", Value::Object(effect));
        self.commit_decided(&read, &mut next, commit).ok()?;
        Some(key)
    }

    /// Commits the outcome `commit` of the effect `key`, `decide` changing
    /// the place as the outcome sets it; nothing where the effect is not
    /// open, so an outcome is committed once (design 5).
    pub(crate) fn end_effect<T>(
        &self,
        place: &PlaceId,
        key: &str,
        commit: Commit,
        mut decide: impl FnMut(&mut HeldState) -> T,
    ) -> Option<T> {
        let read = self.held(place)?;
        if !read.effects.contains_key(key) {
            return None;
        }
        let mut next = read.clone();
        let answer = decide(&mut next);
        next.effects.remove(key);
        self.commit_decided(&read, &mut next, commit.with("effect", key))
            .ok()?;
        Some(answer)
    }

    /// Commits the failure of the effect `key` in `words`, `decide`
    /// changing the place as the failure sets it (design 3, 5).
    pub(crate) fn fail(
        &self,
        place: &PlaceId,
        key: &str,
        words: &str,
        decide: impl FnMut(&mut HeldState),
    ) -> Option<()> {
        self.end_effect(
            place,
            key,
            Commit::of("v1.EffectFailed").with("words", words),
            decide,
        )
    }

    /// Commits `commit` for the place read as `read`, decided as `next`:
    /// the trace's spans named, the materials it names written, the act's
    /// event with every part of the place as it was decided, then an
    /// `EndRecorded` for each end it read and a `WaitOpened` or
    /// `WaitEnded` for each wait it opened or ended, all in one commit;
    /// its signals handed on once it is committed (design 3, 6).
    pub(crate) fn commit_decided(
        &self,
        read: &HeldState,
        next: &mut HeldState,
        mut commit: Commit,
    ) -> Result<(), String> {
        let now = self.host.now();
        // Each stage stands in a state it entered now since now, as the
        // fold gives it from the event's time (56, 130; design 1).
        for (index, stage) in next.stages.iter_mut().enumerate() {
            if read.stages.get(index).map(|was| was.state) != Some(stage.state) {
                stage.since = Some(now);
            }
        }
        let on_branch = self.on_branch_count(next);
        read_waiting(next, now, on_branch);
        // A place gone while it was made had no work to end: its launch
        // was refused, and the launch's caller was answered so.
        if !(matches!(read.phase, Phase::Making { .. }) && matches!(next.phase, Phase::Gone { .. }))
        {
            ends_read(next, now);
        }
        let signals = self.trace(Some(read), next);
        self.write_materials(next)
            .map_err(|why| self.refused(&why))?;
        // A start begun names the span its trace named for it (217, 219).
        if let Some(Value::Object(effect)) = commit.fields.get_mut("effect") {
            if effect.get("act").and_then(Value::as_str) == Some("start") {
                let span = effect
                    .get("index")
                    .and_then(Value::as_u64)
                    .and_then(|index| next.stages.get(usize::try_from(index).ok()?))
                    .and_then(|stage| stage.start.as_ref()?.span.clone());
                if let Some(span) = span {
                    effect.insert("span".into(), json!(span));
                }
            }
        }
        let id = next.store_id().unwrap_or_default().to_string();
        if commit.is_request() && !commit.fields.contains_key("request") {
            let request = self
                .asked_id()
                .filter(|request| !read.holds_request(request));
            let count = self
                .drive
                .events(&id)
                .map(|events| events.len())
                .unwrap_or(0);
            commit = commit.with("request", request.unwrap_or_else(|| request_id(&id, count)));
        }
        let mut events =
            vec![
                place_event(commit.name, &id, now, commit.fields, &Parts::whole(next))
                    .map_err(|why| self.refused(&why))?,
            ];
        for end in &next.ends {
            if !read.ends.iter().any(|was| was.same(&end.of)) {
                let recorded = Commit::of("v1.EndRecorded")
                    .with("key", end.of.end_key().to_string())
                    .with("end", end);
                events.push(
                    place_event(recorded.name, &id, now, recorded.fields, &Parts::default())
                        .map_err(|why| self.refused(&why))?,
                );
            }
        }
        for wait in &next.waits {
            if !read.waits.iter().any(|was| was.span == wait.span) {
                let opened = Commit::of("v1.WaitOpened").with("span", &wait.span);
                events.push(
                    place_event(opened.name, &id, now, opened.fields, &Parts::default())
                        .map_err(|why| self.refused(&why))?,
                );
            }
        }
        for wait in &read.waits {
            if !next.waits.iter().any(|now| now.span == wait.span) {
                let ended = Commit::of("v1.WaitEnded").with("span", &wait.span);
                events.push(
                    place_event(ended.name, &id, now, ended.fields, &Parts::default())
                        .map_err(|why| self.refused(&why))?,
                );
            }
        }
        // The fold reads each event whole, so no meaning of it is missed
        // (design 1).
        for event in &events {
            HeldState::reads(event).map_err(|why| self.refused(&why))?;
        }
        self.drive
            .commit(&events)
            .map_err(|why| self.refused(&why))?;
        self.hand_on(signals);
        Ok(())
    }

    /// Keeps `why`, the store's words refusing a commit, for the act to
    /// answer with, and gives them (design 4).
    fn refused(&self, why: &str) -> String {
        *crate::lock(&self.refusal) = Some(why.to_string());
        why.to_string()
    }

    /// The store's words refusing the last commit, once, where it refused
    /// one (design 4).
    pub fn take_refusal(&self) -> Option<String> {
        crate::lock(&self.refusal).take()
    }

    /// The signals the write from `was`, none for a launch's, to `next`
    /// makes, its spans named in `next`: each id from the host's source of
    /// secrets, and a start's conversation as its agent seam reads it in
    /// the place's own folder (217, 218; design 5, 7).
    fn trace(&self, was: Option<&HeldState>, next: &mut HeldState) -> Vec<Signal> {
        let folder_of = |next: &HeldState| self.folder_of(next);
        let mut id = |digits: usize| self.new_id(digits);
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
                id: &mut id,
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

    /// Removes the place from flume's tables, its events kept, and its own
    /// folder with its materials (62, 103; design 9, 10).
    pub fn remove_place(&self, place: &PlaceId) -> bool {
        // The place at the name, or the one tidied there: a tidy removes
        // the place it tidied (62).
        let id = self
            .store_id_at(place)
            .or_else(|| self.drive.at(&location_digest(place)).ok().flatten());
        let Some(id) = id else {
            return true;
        };
        let removed = place_event(
            "v1.PlaceRemoved",
            &id,
            self.host.now(),
            Map::new(),
            &Parts::default(),
        );
        let Ok(removed) = removed else {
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
        let _ = self.store.remove(&id);
        true
    }
}

/// The place as the core names it: by its location, and a tidied one by
/// its location and when it was tidied, `<location>@<at>`, kept apart
/// from a place live there since (43, 62).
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

/// The command a launch's request names, as its making does.
fn launched_by(held: &HeldState) -> String {
    match &held.phase {
        Phase::Making { by } => by.clone(),
        _ => String::new(),
    }
}

/// A request's id where no command gave one: the SHA-256 of the place's id
/// and how many events it holds, 32 hexadecimal digits, so the same place
/// at the same point gives the same id (design 4).
pub(crate) fn request_id(place: &str, count: usize) -> String {
    digest_of(format!("{place}/{count}").as_bytes())[..32].to_string()
}

/// Records in `ends`, once each by its key, every end the place's state
/// shows at `now` that it has not recorded: each stage's start
/// delivered, ended short, finished, lost or never begun, or stuck once
/// what was read of it is written, with what was read; each outcome of
/// a submission the merge queue gave, and a landing read from its
/// record; and a drop or a done, as the end of the place's work. A
/// stage's end carries the answers its start had taken in its session,
/// so a stop-short after an answer is an end of its own (42). Written in
/// the same write as the end itself, so whatever act or settle reads an
/// end records it, and a repeat records nothing (43, 52, 74, 114, 133).
pub(crate) fn ends_read(next: &mut HeldState, now: Seconds) {
    if matches!(next.phase, Phase::Tidied { .. }) {
        return;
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
    for of in read {
        if !next.ends.iter().any(|end| end.same(&of)) {
            next.ends.push(EndHeld {
                of,
                read_at: now,
                deliveries: vec![],
                answer: None,
                claim: None,
                noticing: vec![],
            });
        }
    }
}

/// Reads, from the held state alone, and for a base place `on_branch`,
/// the count of the live places on its branch, the move the place waits
/// on its caller for: a move read for the first time is kept with since
/// when it stood so, the same move keeps its since and whether it
/// stalled, and none clears it; a hold on the move ends once the place
/// waits on another move or none, the move made (56, 130, 203; design 5,
/// 7).
pub(crate) fn read_waiting(next: &mut HeldState, now: Seconds, on_branch: Option<usize>) {
    let was = next.waiting.clone();
    next.waiting = waiting_read(next, on_branch, Some(now));
    let moved = match (&was, &next.waiting) {
        (Some(was), Some(now)) => !was.on.same_move(&now.on),
        (Some(_), None) => true,
        (None, _) => false,
    };
    if moved {
        next.holds.retain(|hold| hold.on != HoldOn::Waiting);
    }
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
fn waiting_read(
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
/// words. A stall an earlier flume recorded, which read neither the
/// answerer nor the stop-short, is read for them at the first settle that
/// reads it while the place still waits so, and delivered as a new stall
/// would be. A hold with words never stalls, a stage waiting for room is
/// no move of its caller's (70), and nor is a base place's wait on the
/// places on its branch (203).
pub(crate) fn read_stall(
    next: &mut HeldState,
    now: Seconds,
    on_branch: Option<usize>,
    answerer: &dyn Fn(&HeldState) -> Option<String>,
) {
    read_waiting(next, now, on_branch);
    let Some(waiting) = &next.waiting else {
        return;
    };
    if waiting.on.why == Waits::OnHold && waiting.on.words.is_some() {
        return;
    }
    let mut since = waiting.on.since.unwrap_or(now);
    let mut lapsed = None;
    if let Some(hold) = next.waiting_hold() {
        match hold.bound {
            Some(bound) if now.saturating_sub(hold.since) >= bound => {
                lapsed = Some(hold.words.clone().unwrap_or_default());
                since = now;
            }
            _ => return,
        }
    } else if waiting.stalled {
        read_earlier_stall(next, since, answerer);
        return;
    } else if now.saturating_sub(since) < next.stall_after {
        return;
    }
    let words = waiting.on.move_words();
    let stop_short = stop_short_waited(next, &waiting.on);
    let answerer = answerer(next);
    if lapsed.is_some() {
        for hold in &mut next.holds {
            if hold.on == HoldOn::Waiting && hold.lapsed.is_none() {
                hold.lapsed = Some(now);
            }
        }
    }
    if let Some(waiting) = &mut next.waiting {
        waiting.stalled = true;
    }
    let of = EndOf::Stall {
        since,
        waiting: words,
        answerer,
        stop_short: stop_short.map(Box::new),
        answerer_read: true,
        lapsed,
    };
    if !next.ends.iter().any(|end| end.same(&of)) {
        next.ends.push(EndHeld {
            of,
            read_at: now,
            deliveries: vec![],
            answer: None,
            claim: None,
            noticing: vec![],
        });
    }
}

/// Reads, for the stall of the move the place still waits on since
/// `since` that an earlier flume recorded, the answerer behind its stream
/// and the stop-short it waits on, so the stall stands pending for them
/// (130, 193).
fn read_earlier_stall(
    next: &mut HeldState,
    since: Seconds,
    answerer: &dyn Fn(&HeldState) -> Option<String>,
) {
    let earlier = |end: &EndHeld| {
        matches!(
            end.of,
            EndOf::Stall { since: at, answerer_read: false, .. } if at == since
        )
    };
    if !next.ends.iter().any(earlier) {
        return;
    }
    let Some(waiting) = &next.waiting else {
        return;
    };
    let read = stop_short_waited(next, &waiting.on);
    let found = answerer(next);
    let Some(EndOf::Stall {
        answerer,
        stop_short,
        answerer_read,
        ..
    }) = next
        .ends
        .iter_mut()
        .rev()
        .find(|end| earlier(end))
        .map(|end| &mut end.of)
    else {
        return;
    };
    if answerer.is_none() {
        *answerer = found;
    }
    if stop_short.is_none() {
        *stop_short = read.map(Box::new);
    }
    *answerer_read = true;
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
