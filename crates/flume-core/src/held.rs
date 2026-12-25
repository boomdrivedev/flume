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
use crate::joined::Writes;
use crate::machine::decide::{decide, Ask, Decides};
use flume_seams::{
    Act, EndHeld, EndOf, HeldState, Over, Phase, PlaceId, PlaceRecord, Seconds, Signal, StageEnd, StageState,
    StartHeld,    StopShortWaited, TraceHeld, Verdict, Versioned, Waiting, WaitingOn, Waits, Written,
};

pub use crate::machine::decide::Step;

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

    /// Makes the place `state` with its launch, and answers its version: the
    /// launch and all that it names in one write, so a store that refuses it
    /// leaves nothing (an-act-is-done-only-after-its-event-is-committed,
    /// a-launch-makes-one-place-whole-or-leaves-nothing). Refused where a
    /// place stands at its path.
    pub fn create(&self, state: &HeldState) -> Result<u64, String> {
        self.create_under(state, None)
    }

    /// [`Engine::create`] under `lease` where it is given: the lease of the
    /// take that a place from an offer runs under
    /// (each-leased-event-names-its-lease-and-each-act-runs-once).
    pub(crate) fn create_under(
        &self,
        state: &HeldState,
        lease: Option<&flume_seams::LeaseFacts>,
    ) -> Result<u64, String> {
        let mut first = state.clone();
        if first.trace.is_none() {
            let trace = self.id_of_new(&first.place);
            first.trace = Some(TraceHeld {
                span: crate::machine::state::span_id(&trace),
                trace,
                from: self.host.now(),
                ended: None,
            });
        }
        let version = self.store.launch(&first, lease, self.writes(vec![]))?;
        if let Some(read) = self.store.read(&first.place.id) {
            self.trace(None, &read.state);
        }
        Ok(version)
    }

    /// The id in the stores of a place that is launched now. A base place's
    /// fix has the one that its base's record of it names.
    fn id_of_new(&self, place: &PlaceRecord) -> String {
        let base = place.fix_of.as_ref().and_then(|of| {
            let base = self.store.id_of(&of.place)?;
            Some(crate::machine::turn::fix_place(&base, of.number))
        });
        base.unwrap_or_else(|| self.new_id(32))
    }

    /// What a write is given beside its state, `with` the events of others
    /// that go with it.
    fn writes(&self, with: Vec<flume_seams::Event>) -> Writes {
        self.writes_at(self.host.now(), with)
    }

    fn writes_at(&self, now: Seconds, with: Vec<flume_seams::Event>) -> Writes {
        Writes {
            now,
            cause: self.new_id(32),
            random: self.host.secret().0,
            home: None,
            with,
        }
    }

    /// Writes the place `held` as it stands, for a test that needs it in a
    /// state that acts would reach ([`crate::joined::Joined::put`]).
    pub fn put(&self, held: &HeldState) -> Result<(), String> {
        self.store.put(held, self.writes(vec![]))
    }

    /// Refuses a launch that made no place, and answers its words: the
    /// launch ends as refused, for them, and the place goes
    /// (a-launch-makes-one-place-whole-or-leaves-nothing). Where the store
    /// refuses the end, the place stands as it was, and the answer adds the
    /// store's words to `reason`.
    pub(crate) fn refuse_launch(&self, place: &PlaceId, reason: String) -> String {
        match self.let_go_of(place, Some(&reason)) {
            Ok(()) => reason,
            Err(why) => format!("{reason}; {why}"),
        }
    }

    /// Lets go of what a cut left between the stores
    /// ([`crate::joined::Joined::let_go_left`]), at flume host's start.
    pub(crate) fn let_go_left(&self) {
        if let Err(why) = self.store.let_go_left(None, &self.writes(vec![])) {
            self.log(&format!("what a cut left of places was not let go of: {why}"));
        }
    }

    /// Ends the launch of a place that was never made whole, for `why`, once.
    pub(crate) fn end_launch(&self, place: &PlaceId, why: &str) -> Result<(), String> {
        self.store.refuse(place, why, self.writes(vec![]))
    }

    /// Lets go of a place: `refused` is why its launch made none.
    pub(crate) fn let_go_of(&self, place: &PlaceId, refused: Option<&str>) -> Result<(), String> {
        self.store.remove(place, refused, self.writes(vec![]))
    }

    /// Asks `ask` of the place: one turn of the place, which decides it on
    /// the place's state and writes the events of what it decided, or
    /// nothing. Where the place moved on since its state was read, it is
    /// decided again. It answers what the asker is told, or none where no
    /// such place stands, or where a store refused the events or could not
    /// be read for them. Then nothing is written, and the next read finds
    /// again what the ask was for
    /// (flume-confirms-an-outcome-only-once-it-acted-on-it,
    /// an-ends-delivery-is-committed-with-the-write-that-records-the-end).
    pub(crate) fn ask<A: Decides>(&self, place: &PlaceId, ask: A) -> Option<A::Told> {
        self.ask_or_why(place, ask).unwrap_or_else(|why| {
            self.log(&why);
            None
        })
    }

    /// [`Engine::ask`], which answers the store's words where a store refused
    /// the events, and nothing is written.
    pub(crate) fn ask_or_why<A: Decides>(
        &self,
        place: &PlaceId,
        ask: A,
    ) -> Result<Option<A::Told>, String> {
        let ask: Ask = ask.into();
        let told = self.turn(place, |held, now| decide(held, &ask, now))?;
        Ok(told.map(|told| *told.downcast().expect("an ask tells what it says it tells")))
    }

    /// Changes the place by a closure, for a test that needs it in a state
    /// of its own.
    pub fn update<T>(
        &self,
        place: &PlaceId,
        mut change: impl FnMut(&mut HeldState) -> Step<T>,
    ) -> Option<T> {
        let turned = self.turn(place, |held, _| change(held));
        turned.unwrap_or_else(|why| {
            self.log(&why);
            None
        })
    }

    pub(crate) fn update_or_why<T>(
        &self,
        place: &PlaceId,
        mut change: impl FnMut(&mut HeldState) -> Step<T>,
    ) -> Result<Option<T>, String> {
        self.turn(place, |held, _| change(held))
    }

    /// One turn of the place: reads its state, lets `decide` change it at
    /// this time, and writes the events of the change at the version read.
    /// Where the place moved on since, it reads and decides again.
    fn turn<T>(
        &self,
        place: &PlaceId,
        mut decide: impl FnMut(&mut HeldState, Seconds) -> Step<T>,
    ) -> Result<Option<T>, String> {
        for _ in 0..TRIES {
            let Some(read) = self.store.read_or_why(place)? else {
                return Ok(None);
            };
            // The one time of the turn, which each of its events names.
            let now = self.host.now();
            let mut next = read.state.clone();
            match decide(&mut next, now) {
                Step::Keep(answer) => return Ok(Some(answer)),
                Step::Write(answer) => {
                    if next == read.state && !self.owes_deliveries(&next) {
                        return Ok(Some(answer));
                    }
                    let recorded = self.stamp(&read.state, &mut next, now)?;
                    let writes = self.writes_at(now, recorded.events);
                    match self.store.write(place, read.version, &next, writes)? {
                        Written::Written { .. } => {
                            self.log_recorded(
                                crate::drive::drive_of(&next.place),
                                &format!("of {}", next.place.id),
                                &recorded.keys,
                            );
                            if let Some(written) = self.store.read(&next.place.id) {
                                self.trace(Some(&read.state), &written.state);
                            }
                            return Ok(Some(answer));
                        }
                        Written::Moved => continue,
                    }
                }
            }
        }
        Ok(None)
    }

    /// Prepares `next` for its write, and answers the deliveries of its new
    /// ends, which go to the store in the same write:
    ///
    /// - Each stage is stamped with since when it is in its state, and the
    ///   place with since when it waits on its caller, where an act changed
    ///   them, so status says it
    ///   (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
    /// - A base place's wait is read from the live places on its branch.
    /// - Each end that the state shows is recorded, with its recipients'
    ///   delivery
    ///   (an-ends-delivery-is-committed-with-the-write-that-records-the-end,
    ///   a-delivery-is-recorded-once-per-key-and-never-changes).
    ///
    /// Where the store cannot be read for an end's delivery, it answers why.
    fn stamp(
        &self,
        was: &HeldState,
        next: &mut HeldState,
        now: Seconds,
    ) -> Result<Stamped, String> {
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
        record_ends(next, now);
        room_waits(next, now);
        let mut stamped = Stamped::default();
        for record in self.end_deliveries(next)? {
            next.ends[record.at].delivery_recorded = true;
            if let Some(delivery) = record.delivery {
                let event = flume_seams::event_of_delivery(&delivery.into())?;
                stamped.events.push(event);
                stamped.keys.push(record.key);
            }
        }
        Ok(stamped)
    }

    /// Hands on the signals that the write from `was` to `next` made, and
    /// keeps the waits that it left open. `was` is none for a launch's write. The agent seam reads a start's conversation in
    /// the place's own folder
    /// (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
    fn trace(&self, was: Option<&HeldState>, next: &HeldState) {
        let folder = self.store.folder(&next.place.id);
        let conversation = |start: &StartHeld| {
            self.agent(&start.program)
                .and_then(|agent| agent.conversation(&folder, &start.identity))
        };
        let (signals, waits) = signals_between(
            was,
            next,
            Tracing {
                now: self.host.now(),
                conversation: &conversation,
            },
        );
        self.store.keep_waits(&next.place.id, waits);
        self.hand_on(signals);
    }

    /// A new id of `digits` hex digits, made from a secret of the host. So
    /// the fakes give fixed ids.
    pub(crate) fn new_id(&self, digits: usize) -> String {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(self.host.secret().0.as_bytes());
        let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
        hex[..digits.min(hex.len())].to_string()
    }

    /// Hands `signals` to the engine's telemetry, after their write landed
    /// (each-place-is-one-trace-and-no-telemetry-carries-words-or-paths).
    pub(crate) fn hand_on(&self, signals: Vec<Signal>) {
        for signal in signals {
            self.telemetry.send(signal);
        }
    }

    /// Lets go of the place, whose work is over: this host registers it no
    /// more, and its folders go
    /// (flume-keeps-only-the-live-state-of-its-places).
    pub fn remove_held(&self, place: &PlaceId) -> bool {
        match self.let_go_of(place, None) {
            Ok(()) => true,
            Err(why) => {
                self.log(&format!("the place {place} was not let go of: {why}"));
                false
            }
        }
    }
}

/// The deliveries that a write records, and their keys.
#[derive(Default)]
struct Stamped {
    events: Vec<flume_seams::Event>,
    keys: Vec<String>,
}

/// Marks since when each stage of a place that is making or live waits for
/// room, and marks none that does not wait
/// (a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it).
fn room_waits(next: &mut HeldState, now: Seconds) {
    let open = matches!(next.phase, Phase::Making { .. } | Phase::Live);
    for stage in &mut next.stages {
        let waits = open && stage.state == StageState::WaitingForRoom;
        stage.wait_recorded = match stage.wait_recorded {
            Some(at) if waits => Some(at),
            None if waits => Some(stage.since.unwrap_or(now)),
            _ => None,
        };
    }
}

/// A stage's end as the place owes it. What becomes of the session after the
/// end is the stage's own, and no part of what is owed.
fn owed(end: &StageEnd) -> StageEnd {
    StageEnd {
        screen: None,
        open_until: None,
        idle_since: None,
        closed: None,
        ..end.clone()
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
pub(crate) fn record_ends(next: &mut HeldState, now: Seconds) -> std::ops::Range<usize> {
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
            end: Box::new(stage.end.as_ref().map(owed).unwrap_or_default()),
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
/// stalled. When the place waits on no move, the wait clears.
pub(crate) fn refresh_waiting(next: &mut HeldState, now: Seconds, on_branch: Option<usize>) {
    next.waiting = waiting_read(next, on_branch, Some(now));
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
/// its caller for its bound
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
    let since = waiting.on.since.unwrap_or(now);
    if waiting.stalled {
        read_earlier_stall(next, since, answerer);
        return;
    } else if now.saturating_sub(since) < next.stall_after {
        return;
    }
    let words = waiting.on.move_words();
    let stop_short = stop_short_waited(next, &waiting.on);
    let answerer = answerer(next);
    if let Some(waiting) = &mut next.waiting {
        waiting.stalled = true;
    }
    let of = EndOf::Stall {
        since,
        waiting: words,
        answerer,
        stop_short: stop_short.map(Box::new),
        answerer_read: true,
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
