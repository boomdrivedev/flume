//! A place's held state, read with its version and written at that
//! version. Every act reads the state, decides, and writes at the version
//! it read. When the version moved, the store refuses the write, and the
//! act reads and decides again. So two acts on one place leave it as one
//! of them would (flume-host-decides-each-places-events-in-turn).

use crate::answer_takes::answer_take;
use crate::base::base_place;
use crate::status::waiting_on;
use crate::telemetry::{signals_between, Tracing};
use crate::Engine;
use flume_seams::{
    Act, EndHeld, EndOf, HeldState, HoldOn, Over, Phase, PlaceId, Seconds, Signal, StageState,
    StartHeld, StopShortWaited, Verdict, Versioned, Waiting, WaitingOn, Waits, Written,
};

/// What an act decided to do with a place's held state.
pub enum Step<T> {
    /// Write the state as the act left it, then answer `T`.
    Write(T),
    /// Write nothing, and answer `T`.
    Keep(T),
}

/// How many times an act reads again after a refused write. After that
/// the act gives up.
const TRIES: usize = 32;

impl Engine {
    /// A place's held state and the version that flume read it at.
    pub fn held(&self, place: &PlaceId) -> Option<Versioned> {
        self.store.read(place).map(|read| Versioned {
            version: read.version,
            state: read.state.into_owned(),
        })
    }

    /// Writes a new place's first held state and answers its version. The
    /// state names the place's trace, the place's span and the launch's
    /// time (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
    /// It commits `PlaceLaunched` to flume's store first, with the place's
    /// stream and priority
    /// (an-act-is-done-only-after-its-event-is-committed,
    /// flumes-store-records-each-wait-for-room-and-each-priority). Then it writes
    /// the document, only if the place has none. When the store refuses
    /// the launch, it writes nothing and answers the store's words. When a
    /// held state already exists, it commits the launch's end, `refused`,
    /// and answers that the place exists
    /// (a-launch-makes-one-place-whole-or-leaves-nothing).
    pub fn create(&self, state: &HeldState) -> Result<u64, String> {
        self.create_under(state, None)
    }

    /// Writes a new place's first held state, as [`Engine::create`] does,
    /// its `PlaceLaunched` naming `lease` where it is given: the lease of
    /// the take that a place from an offer runs under
    /// (each-leased-event-names-its-lease-and-each-act-runs-once).
    pub(crate) fn create_under(
        &self,
        state: &HeldState,
        lease: Option<&flume_seams::LeaseFacts>,
    ) -> Result<u64, String> {
        let mut first = state.clone();
        let signals = self.trace(None, &mut first);
        let launched = crate::drive::launched_of(&first)
            .ok_or_else(|| format!("the launch of {} named no trace", state.place.id))?;
        let launched = crate::drive::under_lease(vec![launched], lease)
            .pop()
            .expect("one launch");
        self.commit(&first, launched)?;
        match self.store.write(&state.place.id, None, Some(&first)) {
            Written::Written { version } => {
                self.hand_on(signals);
                Ok(version)
            }
            Written::Moved => {
                self.commit_end(&first, "refused", None)?;
                Err(format!("the place {} already stands", state.place.id))
            }
        }
    }

    /// Refuses a launch that made no place, and answers its words. It first
    /// commits the launch's end, `refused`, and removes the first document.
    /// So no launch leaves a place that the store reads as live
    /// (a-launch-makes-one-place-whole-or-leaves-nothing). When the store
    /// refuses the end, the answer adds the store's words to `reason`.
    pub(crate) fn refuse_launch(&self, place: &PlaceId, reason: String) -> String {
        let ended = match self.store.read(place) {
            Some(read) => self.commit_end(&read.state, "refused", None),
            None => Ok(()),
        };
        self.remove_held(place);
        match ended {
            Ok(()) => reason,
            Err(why) => format!("{reason}; {why}"),
        }
    }

    /// Commits `event` of the place `held` to flume's store, under the
    /// lease that the store's launch of the place names. When the store
    /// refuses, it answers the store's words and names the place.
    fn commit(&self, held: &HeldState, event: flume_seams::Event) -> Result<(), String> {
        let drive = self.drive_of(&held.place);
        let events = self.leased(held, vec![event]);
        drive.commit(&events).map(|_| ()).map_err(|why| {
            format!(
                "flume's store {} refused the place {}: {why}",
                drive.id(),
                held.place.id
            )
        })
    }

    /// Commits the end of the work of the place `held`. The event is
    /// `PlaceEnded` with the word `word`, the commit that landed, and the
    /// time now. When the store refuses, it answers the store's words and
    /// names the place. The store takes nothing of an end that it already
    /// holds (every-act-of-flume-is-safe-to-repeat).
    pub(crate) fn commit_end(
        &self,
        held: &HeldState,
        word: &str,
        commit: Option<&flume_seams::Revision>,
    ) -> Result<(), String> {
        let ended = crate::drive::ended_of(held, word, commit, self.host.now())
            .ok_or_else(|| format!("the place {} names no trace", held.place.id))?;
        self.commit(held, ended)
    }

    /// Reads the place's held state, lets `decide` change it, and writes it
    /// at the version read. After a refused write, it reads and decides
    /// again. A write that changes nothing is made only where an end's
    /// delivery waits to be recorded. It answers none when the place has
    /// no held state. It also answers none when flume's store refuses an
    /// end of a run, a wait for room's begin or end, or an end's delivery
    /// that the write records, or the store of its drive cannot be read
    /// for the delivery. Then nothing is written, and the next read finds
    /// the end or the wait again
    /// (flume-confirms-an-outcome-only-once-it-acted-on-it,
    /// an-ends-delivery-is-committed-with-the-write-that-records-the-end).
    pub fn update<T>(
        &self,
        place: &PlaceId,
        decide: impl FnMut(&mut HeldState) -> Step<T>,
    ) -> Option<T> {
        self.update_or_why(place, decide).ok().flatten()
    }

    /// [`Engine::update`], which answers the store's words where flume's
    /// store refused the write's events, and nothing is written.
    pub(crate) fn update_or_why<T>(
        &self,
        place: &PlaceId,
        mut decide: impl FnMut(&mut HeldState) -> Step<T>,
    ) -> Result<Option<T>, String> {
        for _ in 0..TRIES {
            let Some(read) = self.store.read(place) else {
                return Ok(None);
            };
            let mut next = read.state.clone();
            match decide(&mut next) {
                Step::Keep(answer) => return Ok(Some(answer)),
                Step::Write(answer) => {
                    if next == read.state && !self.owes_deliveries(&next) {
                        return Ok(Some(answer));
                    }
                    let signals = self.stamp(&read.state, &mut next)?;
                    match self.store.write(place, Some(read.version), Some(&next)) {
                        Written::Written { .. } => {
                            self.hand_on(signals);
                            return Ok(Some(answer));
                        }
                        Written::Moved => continue,
                    }
                }
            }
        }
        Ok(None)
    }

    /// Prepares `next` for its write, and answers the signals that the
    /// write makes. It does these things:
    ///
    /// - It stamps since when each stage is in its state, and since when
    ///   the place waits on its caller, where an act changed them. So
    ///   status says since when a place waits
    ///   (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
    /// - It reads a base place's wait from the live places on its branch.
    /// - It records each end that the state shows. It commits each new end
    ///   of a run to flume's store first
    ///   (a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone).
    /// - It reads each stage's wait for room from `next` alone, and commits
    ///   the begin of each wait that the store does not hold and the end of
    ///   each that it holds and that `next` no longer shows, with the ends
    ///   of runs, ends of runs first, in one batch
    ///   (a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it).
    /// - It commits, after the run ends and the waits in that batch, the
    ///   `v4.Delivery` of each end with recipients whose delivery `next`
    ///   does not mark recorded, where the store of its place's drive
    ///   speaks the version of deliveries, and marks each end recorded,
    ///   one whose key the store holds with no commit. flume's log names
    ///   each delivery once its store numbers it
    ///   (an-ends-delivery-is-committed-with-the-write-that-records-the-end,
    ///   a-delivery-is-recorded-once-per-key-and-never-changes).
    /// - It names the spans of the trace that the write opens. The signals
    ///   go only once the write lands
    ///   (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
    ///
    /// When the store refuses the batch, holds no run that an end ends, or
    /// cannot be read for an end's delivery, it answers the store's words.
    fn stamp(&self, was: &HeldState, next: &mut HeldState) -> Result<Vec<Signal>, String> {
        let now = self.host.now();
        for (index, stage) in next.stages.iter_mut().enumerate() {
            if was.stages.get(index).map(|was| was.state) != Some(stage.state) {
                stage.since = Some(now);
            }
        }
        let submission = &mut next.submission;
        if submission.waiting.is_none() {
            submission.waiting_since = None;
        } else if submission.waiting != was.submission.waiting {
            submission.waiting_since = Some(now);
        }
        let on_branch = self.on_branch_count(next);
        refresh_waiting(next, now, on_branch);
        let recorded = record_ends(next, now);
        let ends = self.run_ends(next, recorded, now)?;
        let waits = self.room_waits(next, now);
        let to_record = self.end_deliveries(next)?;
        let mut deliveries = vec![];
        let mut keys = vec![];
        for record in &to_record {
            if let Some(delivery) = &record.delivery {
                deliveries.push(flume_seams::event_of_delivery(&delivery.clone().into())?);
                keys.push(record.key.clone());
            }
        }
        self.commit_write(next, ends, waits, deliveries)?;
        for record in &to_record {
            next.ends[record.at].delivery_recorded = true;
        }
        self.log_recorded(
            crate::drive::drive_of(&next.place),
            &format!("of {}", next.place.id),
            &keys,
        );
        Ok(self.trace(Some(was), next))
    }

    /// Commits the events of a write of the place `next` to flume's store
    /// in one batch, its ends of runs first, then its waits for room's
    /// begins and ends, each under the lease that the store's launch of
    /// the place names, then its ends' deliveries; it commits nothing where
    /// the write makes none. When the store refuses the batch, it answers
    /// the store's words and names the place.
    fn commit_write(
        &self,
        next: &HeldState,
        ends: Vec<flume_seams::Event>,
        waits: Vec<flume_seams::Event>,
        deliveries: Vec<flume_seams::Event>,
    ) -> Result<(), String> {
        if ends.is_empty() && waits.is_empty() && deliveries.is_empty() {
            return Ok(());
        }
        let what = if !ends.is_empty() {
            "an end of a run"
        } else if !waits.is_empty() {
            "a wait for room"
        } else {
            "an end's delivery"
        };
        let drive = self.drive_of(&next.place);
        let mut events = ends;
        events.extend(waits);
        let mut events = self.leased(next, events);
        events.extend(deliveries);
        drive.commit(&events).map(|_| ()).map_err(|why| {
            format!(
                "flume's store {} refused {what} of the place {}: {why}",
                drive.id(),
                next.place.id
            )
        })
    }

    /// The waits for room that the write of `next` begins and ends, read
    /// from `next` alone, for a place that names a trace
    /// (each-event-of-a-place-holds-its-own-facts,
    /// flume-confirms-an-outcome-only-once-it-acted-on-it,
    /// flumes-store-records-each-wait-for-room-and-each-priority).
    /// A stage waits for room where its state is `waiting-for-room` and its
    /// place is making or live:
    ///
    /// - Each stage that waits, with no `wait_recorded`, begins a wait at
    ///   its `since`, `now` where it has none, which `wait_recorded` takes.
    /// - Each stage with `wait_recorded` that does not wait ends its wait at
    ///   `now`, and `wait_recorded` goes: it started, was held, its place's
    ///   work is over, or it left the wait otherwise.
    ///
    /// So a stage that waits again begins a new wait at its new `since`.
    fn room_waits(&self, next: &mut HeldState, now: Seconds) -> Vec<flume_seams::Event> {
        if next.trace.is_none() {
            return vec![];
        }
        let open = matches!(next.phase, Phase::Making { .. } | Phase::Live);
        let mut began = vec![];
        let mut ended = vec![];
        for (index, stage) in next.stages.iter().enumerate() {
            let waits = open && stage.state == StageState::WaitingForRoom;
            match (waits, stage.wait_recorded) {
                (true, None) => began.push((index, stage.since.unwrap_or(now))),
                (false, Some(_)) => ended.push(index),
                _ => {}
            }
        }
        let mut events = vec![];
        for index in ended {
            events.extend(crate::drive::wait_ended_of(
                next,
                &next.stages[index].name,
                now,
            ));
            next.stages[index].wait_recorded = None;
        }
        for (index, at) in began {
            events.extend(crate::drive::wait_began_of(
                next,
                &next.stages[index].name,
                at,
            ));
            next.stages[index].wait_recorded = Some(at);
        }
        events
    }

    /// `StageEnded` for each end of a run in `next.ends` at `recorded`,
    /// read at `now`
    /// (a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone). It
    /// reads the store's place once and finds each run by its stage and
    /// start. Each end's number is one past the ends of that stage and start
    /// that `next` records before it. When the store cannot be read, or
    /// holds no run that an end ends, it answers why and names the place.
    fn run_ends(
        &self,
        next: &HeldState,
        recorded: std::ops::Range<usize>,
        now: Seconds,
    ) -> Result<Vec<flume_seams::Event>, String> {
        let of_run = |end: &EndHeld| match &end.of {
            EndOf::Stage {
                stage,
                start,
                state,
                ..
            } if state.ends_a_run() => Some((stage.clone(), *start, *state)),
            _ => None,
        };
        let ends: Vec<(usize, (String, u32, StageState))> = recorded
            .filter_map(|at| Some((at, of_run(&next.ends[at])?)))
            .collect();
        if ends.is_empty() {
            return Ok(vec![]);
        }
        let drive = self.drive_of(&next.place);
        let refused = |why: String| {
            format!(
                "flume's store {} refused an end of a run of the place {}: {why}",
                drive.id(),
                next.place.id
            )
        };
        let id = crate::drive::store_id(next.trace.as_ref())
            .ok_or_else(|| refused("the place names no trace".into()))?;
        let place = drive
            .place(&id)
            .map_err(refused)?
            .ok_or_else(|| refused("the store holds no launch of it".into()))?;
        let mut events = vec![];
        for (at, (stage, start, state)) in ends {
            let run = place.run(&stage, i64::from(start)).ok_or_else(|| {
                refused(format!(
                    "the store holds no run {start} of its stage {stage}"
                ))
            })?;
            let before = next.ends[..at]
                .iter()
                .filter_map(of_run)
                .filter(|(held, n, _)| (held, *n) == (&stage, start))
                .count();
            let end = u32::try_from(before + 1).unwrap_or(u32::MAX);
            events.extend(crate::drive::stage_ended_of(
                next,
                &run.run_id,
                end,
                state,
                now,
            ));
        }
        Ok(events)
    }

    /// The signals that the write from `was` to `next` makes. `was` is none
    /// for a launch's write. It names the spans in `next`. Each id comes
    /// from the host's source of secrets. The agent seam reads a start's
    /// conversation in the place's own folder
    /// (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
    fn trace(&self, was: Option<&HeldState>, next: &mut HeldState) -> Vec<Signal> {
        let folder = self.store.folder(&next.place.id);
        let conversation = |start: &StartHeld| {
            self.agent(&start.program)
                .and_then(|agent| agent.conversation(&folder, &start.identity))
        };
        let mut id = |digits: usize| self.new_id(digits);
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

    /// A new id of `digits` hex digits, made from a secret of the host. So
    /// the fakes give fixed ids.
    pub(crate) fn new_id(&self, digits: usize) -> String {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(self.host.secret().0.as_bytes());
        let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        hex[..digits.min(hex.len())].to_string()
    }

    /// A new run's id: a UUID version 7 of the host's clock and ten bytes
    /// of a digest of a secret of the host. So the fakes give fixed ids
    /// (a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone).
    pub(crate) fn new_run_id(&self) -> String {
        crate::drive::run_id_of(&self.host.secret().0, self.host.now())
    }

    /// Hands `signals` to the engine's telemetry, after their write landed
    /// (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
    pub(crate) fn hand_on(&self, signals: Vec<Signal>) {
        for signal in signals {
            self.telemetry.send(signal);
        }
    }

    /// Removes the place's held state and its folder, at the version read
    /// (flume-keeps-only-the-live-state-of-its-places).
    pub fn remove_held(&self, place: &PlaceId) -> bool {
        for _ in 0..TRIES {
            let Some(read) = self.store.read(place) else {
                return true;
            };
            if let Written::Written { .. } = self.store.write(place, Some(read.version), None) {
                return true;
            }
        }
        false
    }
}

/// Records in `ends` each end that the held state shows at `now` and has not
/// recorded yet. It records each end once, by its key. The ends are:
///
/// - A stage's start that delivered, ended short, finished, was lost or
///   never began. A command stage's run can also fail.
/// - A stage's start that is stuck, once what flume read of it is written.
///   The end holds what flume read.
/// - Each outcome of a submission that the merge queue gave, and a landing
///   read from the place's record.
/// - The end of each earlier submission, once read. The write that records
///   it lets go of that submission, so no later write tells it again
///   (flume-confirms-an-outcome-only-once-it-acted-on-it).
/// - A base place's take that failed, conflicted, was refused or was
///   withdrawn.
/// - A drop or a done, as the end of the place's work
///   (a-drop-or-a-done-makes-the-work-over). A place over with nothing left
///   to do has an end of its own already, which stands in place of a
///   done's.
///
/// A stage's end carries the answers that its start took in its session. So
/// a stop-short after an answer is an end of its own
/// (a-stage-that-needs-an-answer-waits-for-one-answer-and-goes-on-in-its-agents-session-while-kept-open).
/// The end is recorded in the same write that makes it. So any act or
/// settle that reads an end records it, and a repeat records nothing
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it,
/// every-act-of-flume-is-safe-to-repeat). It answers the range of `ends`
/// that it recorded.
fn record_ends(next: &mut HeldState, now: Seconds) -> std::ops::Range<usize> {
    let from = next.ends.len();
    if matches!(next.phase, Phase::Tidied { .. }) {
        return from..from;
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
            | StageState::NeverBegun
            | StageState::Failed => true,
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
    next.submission.earlier.retain(|earlier| {
        let Some(verdict) = &earlier.verdict else {
            return true;
        };
        read.push(EndOf::Submission {
            submit: earlier.submit,
            verdict: verdict.clone(),
            earlier: true,
        });
        false
    });
    let submit = next.submission.submits;
    match &next.submission.verdict {
        Some(Verdict::Refused { .. }) | None => {}
        Some(verdict) => read.push(EndOf::Submission {
            submit,
            verdict: verdict.clone(),
            earlier: false,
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
                earlier: false,
            });
        }
    }
    // A base place's take of its base that did not land is an end of its
    // own, by its number. A take that landed is no end
    // (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
    match &next.take.verdict {
        Some(Verdict::Landed { .. }) | None => {}
        Some(verdict) => read.push(EndOf::Take {
            take: next.take.takes,
            verdict: verdict.clone(),
        }),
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
        let nothing = |end: &EndHeld| matches!(end.of, EndOf::Nothing { .. });
        if !next.ends.iter().any(nothing) {
            read.push(EndOf::Over {
                over: over.clone(),
                words: None,
            });
        }
    }
    for of in read {
        if !next.ends.iter().any(|end| end.same(&of)) {
            next.ends.push(EndHeld {
                of,
                read_at: now,
                delivery_recorded: false,
                answer: None,
                claim: None,
            });
        }
    }
    from..next.ends.len()
}

/// Reads the move that the place waits on its caller for
/// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
/// It reads the held state alone. For a base place, `on_branch` gives the
/// count of the live places on its branch. A move read for the first time
/// keeps since when it began. The same move keeps its since and whether it
/// stalled. When the place waits on no move, the wait clears. When the
/// place waits on another move or none, the hold on the earlier move ends,
/// because the move was made.
pub(crate) fn refresh_waiting(next: &mut HeldState, now: Seconds, on_branch: Option<usize>) {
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

/// Whether the wait that the base place `held` holds is not the one that
/// `on_branch` places on its branch give at `now`.
pub(crate) fn wait_moved(held: &HeldState, on_branch: usize, now: Seconds) -> bool {
    waiting_read(held, Some(on_branch), Some(now)) != held.waiting
}

/// The move that the place waits on its caller for, as status, the place's
/// line and the list give it: none while a take on the answer to the
/// stop-short it waits on holds, as the last settle or act left it. It is
/// the move that the last settle or act wrote. For a base place, it reads the move again from `on_branch`, the
/// live places on its branch now
/// (status-reads-each-fact-where-it-lives-and-changes-nothing). When that
/// move is the one written, it keeps since when and whether it stalled.
pub(crate) fn waiting_now(held: &HeldState, on_branch: Option<usize>) -> Option<Waiting> {
    if answer_take(held).is_some() {
        return None;
    }
    if base_place(&held.place.kind) {
        waiting_read(held, on_branch, None)
    } else {
        held.waiting.clone()
    }
}

/// Reads again the move that `held` waits on its caller for. The same move
/// keeps its since and whether it stalled. A move read for the first time
/// takes `now` as its since, when `now` is given.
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

/// Reads whether the place is stalled. A place stalls when it waited on
/// its caller, with no hold's words, for its bound
/// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
/// It records the stall as an end once, with the stop-short that the
/// place waits on. The stall goes to each recipient, to the role that the
/// stop-short named, and to the answerer. `answerer` reads the answerer of
/// the place when the stall is recorded
/// (the-answerer-behind-a-stream-gets-each-stall-of-its-places).
///
/// A hold on the waiting move stops the stall until the hold's bound
/// passes. The settle that reads the bound passed lapses the hold, and
/// records when. That settle stalls the place again at once, and the stall
/// names the words of the lapsed hold.
///
/// An earlier flume recorded some stalls without the answerer and the
/// stop-short. The first settle that reads such a stall, while the place
/// still waits on the same move, reads them. The stall then goes out as a
/// new stall would.
///
/// A hold with words never stalls, nor a place while a take on the answer
/// to its stop-short holds. A stage that waits for room is no move
/// of its caller (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
/// A base place's wait on the places on its branch is also no move of its
/// caller.
pub(crate) fn read_stall(
    next: &mut HeldState,
    now: Seconds,
    on_branch: Option<usize>,
    answerer: &dyn Fn(&HeldState) -> Option<String>,
) {
    refresh_waiting(next, now, on_branch);
    // A place whose stop-short's answer is being taken waits on no move of
    // its caller's while the take holds, and its wait keeps its since.
    if answer_take(next).is_some() {
        return;
    }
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
            delivery_recorded: false,
            answer: None,
            claim: None,
        });
    }
}

/// Completes a stall that an earlier flume recorded. The stall is of the
/// move that the place still waits on since `since`. It reads the answerer
/// behind the place's stream and the stop-short that the place waits on. So
/// the stall is pending for them
/// (the-answerer-behind-a-stream-gets-each-stall-of-its-places).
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

/// The stop-short that the move `waiting` answers. It is the end of the
/// start of the place's current stage that ended short, when the move is a
/// retry that answers it. It gives the stop-short's words, whether it needs
/// an answer or found work, its key and the role that it named
/// (an-agent-stops-short-only-through-flume-with-its-starts-secret). It is
/// none for any other move.
pub(crate) fn stop_short_waited(held: &HeldState, waiting: &WaitingOn) -> Option<StopShortWaited> {
    if waiting.act != Act::Retry || !matches!(waiting.why, Waits::Answer | Waits::PastBound) {
        return None;
    }
    let stage = &held.stages[held.current?];
    if stage.state != StageState::EndedShort {
        return None;
    }
    // Use the current start's own number. The stage's count of runs comes
    // from the store, and a run that was committed but never written makes
    // that count larger.
    let current = stage.start.as_ref()?.n;
    held.ends.iter().rev().find_map(|end| match &end.of {
        EndOf::Stage {
            stage: name,
            start,
            state: StageState::EndedShort,
            end: read,
            ..
        } if *name == stage.name && *start == current => Some(StopShortWaited {
            words: read.words.clone(),
            needs: read.needs,
            key: end.of.end_key(),
            addressee: read.addressee.clone(),
        }),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_seams::EarlierSubmission;

    /// end-delivery's "Recorded once".
    #[test]
    fn an_earlier_submissions_end_is_recorded_once() {
        let mut held = crate::telemetry::tests::held();
        held.submission.submits = 2;
        let withdrawn = EarlierSubmission {
            submit: 1,
            id: "5".into(),
            replaced: false,
            verdict: Some(Verdict::Withdrawn),
        };
        let open = EarlierSubmission {
            submit: 2,
            id: "6".into(),
            verdict: None,
            ..withdrawn.clone()
        };
        held.submission.earlier = vec![withdrawn.clone(), open.clone()];
        assert_eq!(record_ends(&mut held, 100).len(), 1);
        assert_eq!(
            held.submission.earlier,
            vec![open.clone()],
            "the one told goes, and the one with no end stays"
        );
        held.submission.earlier = vec![withdrawn, open];
        assert_eq!(record_ends(&mut held, 200).len(), 0, "told again");
        let ends: Vec<EndOf> = held.ends.iter().map(|end| end.of.clone()).collect();
        assert_eq!(
            ends,
            vec![EndOf::Submission {
                submit: 1,
                verdict: Verdict::Withdrawn,
                earlier: true,
            }]
        );
    }
}
