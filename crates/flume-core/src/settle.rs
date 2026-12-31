//! The settle, flume's one mover. It reads every fact of a place again
//! and takes each step that flume's rules then allow, collecting its
//! submission's outcomes first. It is safe to repeat
//! (a-place-moves-on-as-soon-as-a-settle-reads-that-it-may). It runs
//! inside a command of flume's, started by an agent going quiet, by a
//! caller keeping watch over the host, or by any other caller. A terminal
//! or a plugin of one never starts it, and it waits on no merge queue
//! (no-terminal-settles-a-place). A watch's settle settles only the
//! places where something is pending, read from held state alone. So does
//! the settle that an acting command or a wait runs first when no one
//! keeps watch. A settle that names no place and states no bound settles
//! every place (a-settle-reads-only-the-places-where-something-is-pending).
//! Each settle of a place holds the host's lock over that place's settle
//! while it runs, so no two settles of one place run at once, in any
//! command, while two places settle side by side. flume host settles each
//! place a watch's settle reads pending in the place's own task, and a
//! caller's retry or message under a watch settles its own place first
//! where a stage of it runs (flume-host-decides-each-places-events-in-turn,
//! places-are-independent).
//! Each end that a settle or an act reads is recorded once, as it is
//! written. The settle delivers each end pending for a recipient. Then it
//! wakes each role's address that an end is pending for and that has no
//! run. A role's run is done once its last stage delivers, with no
//! caller's word
//! (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).

use crate::base::{base_place, on_branch_in};
use crate::chart::first_at;
use crate::hibernate::hibernation_claimed;
use crate::machine::asks::runs::{at_its_end, run_over, CluesShown, NextStage, RunOver, StallRead};
use crate::machine::words::{clean, Known};
use crate::pending::{pending, waits_on_a_wake, BaseRead};
use crate::start::Starts;
use crate::{Answer, Engine, Tidied};
use flume_seams::*;
use std::collections::BTreeSet;

/// How many steps one settle of a place takes at most.
const STEPS: usize = 64;

/// How many times a write of the host's watch reads again where its
/// version moved.
const TRIES: usize = 8;

/// A watch's settle as flume host runs it, begun by
/// [`Engine::begin_watch`]: the host's watch it wrote, the places where
/// something was pending, which flume host settles each in its own task,
/// the places it reads only to wake, and how many places the host's
/// settings let settle at once (workers-within-their-tools-limit).
#[derive(Clone, Debug)]
pub struct WatchBegun {
    watched: Watched,
    pub places: Vec<PlaceId>,
    unread: Vec<PlaceId>,
    pub at_once: usize,
}

/// How far a settle of a place in its own task went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Settled {
    /// It took each step that the place allowed.
    Whole,
    /// It ended at its first step, the read of the folder of a place that is
    /// over and kept for what lies there, since something still keeps it.
    /// `changed` where what keeps it is not what was held.
    AtFirstStep { changed: bool },
}

/// An engine's hold on one place's settle, which lets go of the host's
/// lock over it once dropped, where it took one.
pub(crate) struct Settling<'a> {
    engine: &'a Engine,
    place: PlaceId,
    lock: Option<RoomGuard>,
}

/// Whom a settle of a place tells of what waits for them.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Tells {
    /// Each recipient of the place's ends, each role that they wake, and the
    /// place's own agent.
    Everyone,
    /// The place's own agent alone, as a caller's stop does.
    ItsOwnAgent,
}

impl Drop for Settling<'_> {
    fn drop(&mut self) {
        if let Some(lock) = self.lock.take() {
            crate::lock(&self.engine.settling).remove(&self.place);
            drop(lock);
        }
    }
}

impl Engine {
    /// Settles the place, or, naming none, every place on the host, a
    /// place with nothing pending among them, at a caller's or a person's
    /// asking. A move that a hand made outside flume, of a place that
    /// waits only on its caller, is read here and never by a watch. It
    /// hands on no reading of the host: only a settle of the watch's does.
    pub fn settle(&self, place: Option<&PlaceId>) -> Answer {
        self.settle_begins();
        let places: Vec<PlaceId> = match place {
            Some(id) => vec![id.clone()],
            None => self
                .store
                .read_every()
                .into_iter()
                .map(|read| read.state.place.id.clone())
                .collect(),
        };
        // One read of each repository serves every place with nothing
        // submitted.
        let unsubmitted = place.is_none().then(|| self.read_unsubmitted());
        let mut tidy = Tidied::default();
        for id in &places {
            tidy.add(self.settle_place(id));
        }
        drop(unsubmitted);
        if place.is_none() {
            self.settle_host();
        }
        Answer::Settled { places, tidy }
    }

    /// Settles the places where something is pending, as a caller's watch
    /// over the host whose bound is `bound`. First it writes the host's
    /// watch by compare-and-set: when this settle began, its bound and
    /// this command. Then it settles the places where something is
    /// pending, starts the stages waiting for room, reads the person's
    /// sends of notes on what the host's places proposed and launches each
    /// place they owe
    /// (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work),
    /// and hands on the host's reading. Last it writes when the settle ended, only when the
    /// watch held is still this settle's
    /// (a-settle-reads-only-the-places-where-something-is-pending). A
    /// caller keeps watch while its newest such settle runs, and until
    /// twice its bound after it ended, or after it began when its command
    /// died with no end. Only that settle renews the watch, and the watch
    /// decides nothing of what the settle does.
    pub fn settle_every(&self, bound: Seconds) -> Answer {
        let begun = match self.begin_watch(bound) {
            Ok(begun) => begun,
            Err(words) => return Answer::refused(words),
        };
        let mut tidy = Tidied::default();
        for id in &begun.places {
            tidy.add(self.settle_place(id));
        }
        self.end_watch_settle(&begun);
        Answer::Settled {
            places: begun.places,
            tidy,
        }
    }

    /// Begins a watch's settle whose bound is `bound`: it writes the host's
    /// watch as [`Engine::settle_every`] does and reads the places where
    /// something is pending, from held state alone, settling none.
    pub fn begin_watch(&self, bound: Seconds) -> Result<WatchBegun, String> {
        self.watch_begins(bound, false, || self.pending_places())
    }

    /// Begins flume host's look over all places, as its watch takes one each
    /// `bound`: it writes the host's watch as [`Engine::settle_every`] does,
    /// reads every place once, and from then on only those that did not read,
    /// and works out from memory when each place wakes ([`Engine::ring`]).
    /// It says first what moved a place and nobody announced, as a fault.
    /// It names one kind of place to settle: a base place whose branch or base
    /// a hand moved ([`Engine::moved_by_hand`]). flume host settles those, and
    /// each place that its clock rings for, in the place's own task, [`Engine::settle_beside`], no
    /// more at once than the host's settings give, so a place whose settle
    /// waits on another tool holds no other place and not the watch. It ends
    /// the look with [`Engine::end_look`] (places-are-independent,
    /// flume-host-decides-each-places-events-in-turn,
    /// workers-within-their-tools-limit).
    pub fn look(&self, bound: Seconds) -> Result<WatchBegun, String> {
        self.watch_begins(bound, true, || {
            self.say_missed();
            self.know_every();
            self.judge_the_last_moments();
            self.times_again();
            self.wake_the_hosts_queues();
            (self.moved_by_hand(), vec![])
        })
    }

    /// What flume host does for its messages, in their own queue, once each
    /// time that they wake ([`Engine::messages_wake`]): the host's own steps as
    /// [`Engine::settle_pending`] takes them, and the wake step of each place
    /// whose end stands pending for a role's address that has not read it.
    pub fn settle_messages(&self) {
        let owing = self.owing();
        let mut unread = self.known();
        unread.retain(|held| waits_on_a_wake(held, &owing));
        let ids: Vec<PlaceId> = unread.iter().map(|held| held.place.id.clone()).collect();
        self.settle_host_steps(&ids);
    }

    /// Writes that a watch's settle whose bound is `bound` began, flume host's
    /// `own` or a caller's, and then gives the places that `reads` gives: those
    /// to settle, and those whose wake step alone is owed.
    fn watch_begins(
        &self,
        bound: Seconds,
        own: bool,
        reads: impl FnOnce() -> (Vec<PlaceId>, Vec<PlaceId>),
    ) -> Result<WatchBegun, String> {
        if bound == 0 {
            return Err("a watch's bound is a positive duration, and 0 seconds is none".into());
        }
        self.settle_begins();
        let watched = Watched {
            began: self.host.now(),
            bound,
            by: Some(self.host.command()),
            ended: None,
            own,
        };
        self.keep_watch(watched.clone());
        let (places, unread) = reads();
        Ok(WatchBegun {
            watched,
            places,
            unread,
            at_once: self.settles_at_once(),
        })
    }

    /// How many places the host's settings let flume host settle at one
    /// time, at least one (workers-within-their-tools-limit).
    pub fn settles_at_once(&self) -> usize {
        self.host.max_settles().max(1)
    }

    /// Settles the place `id` in its own task, as flume host settles each
    /// place that wakes: as [`Engine::settle_place`] settles
    /// it, but for the stages that wait for room, or none where a settle of the
    /// place runs, which this one passes
    /// over (flume-host-decides-each-places-events-in-turn).
    /// The room that it frees wakes the seats' own queue, which starts what
    /// waits, so it looks over no other place for that.
    /// The first step for a place that is over and kept for what lies in its
    /// folder is one read of that folder. Where something still keeps the
    /// place, the settle ends there and reads nothing else; where nothing does,
    /// it goes on to the tidy ([`Engine::still_kept`]).
    pub fn settle_beside(&self, id: &PlaceId) -> Option<Settled> {
        let settling = self.settling(id, false)?;
        // Before the first read, so what moves the place meanwhile wakes it.
        self.store.wakes().settles(id, self.host.now());
        if let Some(changed) = self.still_kept(id) {
            return Some(Settled::AtFirstStep { changed });
        }
        self.settle_held(id, Some(settling), Tells::Everyone);
        Some(Settled::Whole)
    }

    /// Ends the watch's settle `begun` once each place it read pending is
    /// begun or passed over: the stages waiting for room started and the
    /// host's own steps taken once, as [`Engine::settle_pending`] takes
    /// them, the person's sends of notes read and the places they owe
    /// launched, the host's reading handed on, and last the watch's end
    /// written, only where the watch held is still this settle's.
    pub fn end_watch_settle(&self, begun: &WatchBegun) {
        self.settle_host_after(&begun.unread);
        self.read_sends();
        self.read_host();
        self.end_watch(&begun.watched);
    }

    /// Ends the look `begun` of flume host's: the person's sends of notes read
    /// and the places they owe launched, the host's reading handed on, and
    /// last the watch's end written. The seats and the messages have queues of
    /// their own.
    pub fn end_look(&self, begun: &WatchBegun) {
        self.read_sends();
        self.read_host();
        self.end_watch(&begun.watched);
    }

    /// The repositories where a change in their merge queue can move a
    /// place, each by the repository its places name: those of the live
    /// places whose submission is in flight, and those of the base places.
    /// It reads held state alone and asks no seam. A watch that hears its
    /// merge queue follows these, and no others
    /// (flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription).
    pub fn followed(&self) -> BTreeSet<String> {
        let followed: BTreeSet<String> = self
            .known()
            .into_iter()
            .filter(|held| crate::pending::moved_by_its_merge_queue(held))
            .map(|held| held.place.repository.clone())
            .collect();
        self.hears_of(&followed);
        followed
    }

    /// Writes the host's watch as `watched`, by compare-and-set, and reads
    /// it again when its version moved. It keeps a watch that began later
    /// and still stands.
    fn keep_watch(&self, watched: Watched) {
        for _ in 0..TRIES {
            // A look that a stop of flume host overtook begins no watch.
            if self.watches.are_over() {
                return;
            }
            let read = match self.store.read_host_or_why(&HostKey::Watch) {
                Ok(read) => read,
                Err(why) => return self.log(&format!("the host's watch was not written: {why}")),
            };
            if let Some(HostVersioned {
                document: HostDocument::Watch(standing),
                ..
            }) = &read
            {
                if standing.began > watched.began {
                    return;
                }
            }
            let at = read.map(|read| read.version);
            let next = HostDocument::Watch(watched.clone());
            match self
                .store
                .write_host_or_why(&HostKey::Watch, at, Some(&next))
            {
                Ok(Written::Written { .. }) => return,
                Ok(Written::Moved) => {}
                Err(why) => return self.log(&format!("the host's watch was not written: {why}")),
            }
        }
        self.log(&format!(
            "the host's watch was not written: its version moved {TRIES} times"
        ));
    }

    /// Writes when the watch's settle `watched` ended, by compare-and-set,
    /// reading it again where its version moved, only where the watch held
    /// still names its `began` and its command: a watch another settle
    /// wrote since is that settle's to end.
    fn end_watch(&self, watched: &Watched) {
        let unwritten = |why: String| {
            self.log(&format!(
                "the end of the host's watch was not written: {why}"
            ));
        };
        for _ in 0..TRIES {
            let read = match self.store.read_host_or_why(&HostKey::Watch) {
                Ok(Some(read)) => read,
                Ok(None) => return,
                Err(why) => return unwritten(why),
            };
            let HostDocument::Watch(standing) = read.document else {
                return;
            };
            let of = |of: &Watched| (of.began, of.by.clone(), of.own);
            if of(&standing) != of(watched) {
                return;
            }
            let ended = Watched {
                ended: Some(self.host.now()),
                ..standing
            };
            let (at, next) = (Some(read.version), HostDocument::Watch(ended));
            match self
                .store
                .write_host_or_why(&HostKey::Watch, at, Some(&next))
            {
                Ok(Written::Written { .. }) => return,
                Ok(Written::Moved) => {}
                Err(why) => return unwritten(why),
            }
        }
        unwritten(format!("its version moved {TRIES} times"));
    }

    /// Writes that flume host's own watch over the host ended now, as flume
    /// host stops, and keeps none after: its next start reads by it when this
    /// run ended ([`Engine::on_host_start`]). Where a caller's settle that this
    /// process ran stands in its place, a watch of flume's own begins and ends
    /// at that time, since a caller's has no end in the store. It writes
    /// nothing where this process began none.
    pub fn end_own_watch(&self) {
        let unwritten = |why: String| {
            self.log(&format!(
                "the end of flume host's own watch was not written: {why}"
            ));
        };
        self.watches.over();
        for _ in 0..TRIES {
            let read = match self.store.read_host_or_why(&HostKey::Watch) {
                Ok(Some(read)) => read,
                Ok(None) => return,
                Err(why) => return unwritten(why),
            };
            let HostDocument::Watch(standing) = read.document else {
                return;
            };
            if standing.by != Some(self.host.command()) {
                return;
            }
            let now = self.host.now();
            let ended = Watched {
                began: if standing.own { standing.began } else { now },
                bound: standing.bound,
                by: None,
                ended: Some(now),
                own: true,
            };
            let (at, next) = (Some(read.version), HostDocument::Watch(ended));
            match self
                .store
                .write_host_or_why(&HostKey::Watch, at, Some(&next))
            {
                Ok(Written::Written { .. }) => return,
                Ok(Written::Moved) => {}
                Err(why) => return unwritten(why),
            }
        }
        unwritten(format!("its version moved {TRIES} times"));
    }

    /// The host's watch as it is held, none where none is held.
    pub(crate) fn watched(&self) -> Option<Watched> {
        match self.store.read_host(&HostKey::Watch)?.document {
            HostDocument::Watch(watched) => Some(watched),
            _ => None,
        }
    }

    /// The host's watch as status gives it: the bound a caller keeping
    /// watch stated, or none; when its newest settle began; when that
    /// settle ended, none while it runs; and, while flume runs attended
    /// after a watch lapsed, when it lapsed, read from the watch held and
    /// whether the command running its settle lives.
    pub(crate) fn watch_status(
        &self,
    ) -> (HostWatch, Option<Seconds>, Option<Seconds>, Option<Seconds>) {
        let Some(watched) = self.watched() else {
            return (HostWatch::None, None, None, None);
        };
        let alive = |by: &str| self.host.alive(by);
        if watched.kept(self.host.now(), alive) {
            let watch = HostWatch::Bound {
                seconds: watched.bound,
            };
            (watch, Some(watched.began), watched.ended, None)
        } else {
            let lapsed = watched.lapses(alive);
            (HostWatch::None, Some(watched.began), watched.ended, lapsed)
        }
    }

    /// Whether flume runs attended: no caller keeps watch over the host,
    /// none being held or the newest lapsed, twice its bound having
    /// passed since its settle ended, or since it began where the command
    /// running it died with no end. No terminal is read.
    pub fn attended(&self) -> bool {
        !self
            .watched()
            .is_some_and(|watched| watched.kept(self.host.now(), |by| self.host.alive(by)))
    }

    /// Settles the places where something is pending: every document read
    /// once, the host's deliveries once and the clock once, each place
    /// where something is pending settled as [`Engine::settle_place`]
    /// settles it, reading nothing of any other, neither its merge queue,
    /// its terminal nor its agent; then the stages waiting for room the
    /// host now has started, whether or not a place was pending, every
    /// done delivery whose place has no document let go of, and the host's
    /// own steps of [`Engine::settle_host`], which read only the host's
    /// deliveries and the recipients a delivery is pending for; and last
    /// the wake step of each place it did not read whose end stands
    /// pending for a role's address nothing handed it to, which reads the
    /// host's roles and none of the place's seams. Gives the places it
    /// settled and what its tidies did
    /// (a-settle-reads-only-the-places-where-something-is-pending).
    pub(crate) fn settle_pending(&self) -> (Vec<PlaceId>, Tidied) {
        self.settle_begins();
        let (places, unread) = self.pending_places();
        let mut tidy = Tidied::default();
        for id in &places {
            tidy.add(self.settle_place(id));
        }
        self.settle_host_after(&unread);
        (places, tidy)
    }

    /// The places where something is pending, every document read once,
    /// the host's deliveries once and the clock once; and the places it
    /// reads only to wake, whose end stands pending for a role's address
    /// nothing handed it to. The places on each base place's branch, and
    /// the place of its fix, come from that one reading too.
    fn pending_places(&self) -> (Vec<PlaceId>, Vec<PlaceId>) {
        let every = self.store.every_place();
        for (place, why) in self.store.newly_unread(&every.unread) {
            self.log(&format!(
                "the place {place} cannot be read, and stands still: {why}"
            ));
        }
        let every = every.held;
        let owing = self.owing();
        let now = self.host.now();
        let live_base =
            |held: &HeldState| held.phase == Phase::Live && base_place(&held.place.kind);
        let (mut places, mut unread) = (vec![], vec![]);
        for held in &every {
            let base = live_base(held).then(|| BaseRead::of(held, every.iter()));
            if pending(held, &owing, now, base.as_ref(), false).is_some() {
                places.push(held.place.id.clone());
            } else if waits_on_a_wake(held, &owing) {
                unread.push(held.place.id.clone());
            }
        }
        (places, unread)
    }

    /// What a settle of the places where something is pending does once
    /// for the host after its places: the stages waiting for room started,
    /// the host's own steps, and the wake step of each place of `unread`.
    fn settle_host_after(&self, unread: &[PlaceId]) {
        self.start_waiting();
        self.settle_host_steps(unread);
    }

    /// The host's own steps, and the wake step of each place of `unread`.
    fn settle_host_steps(&self, unread: &[PlaceId]) {
        self.settle_host();
        // The wake step of each place not read whose end stands pending
        // for a role's address nothing handed it to, after the host's
        // batches were handed, as a place's settle wakes after it hands.
        for id in unread {
            self.wake_roles(id);
        }
    }

    /// What a settle of every place, and a settle of the places where
    /// something is pending, does once for the host, after each place's
    /// own steps: the sender of each message left unconfirmed at a place
    /// that ended told, once; each role's address with a message it has not
    /// read woken, where its source gives it a run and none stands; and
    /// every recipient told of what waits for it by one notice, so a
    /// standing agent or a session no place's settle reaches is told
    /// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice)
    /// (a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch).
    fn settle_host(&self) {
        self.tell_senders();
        self.wake_for_messages();
        self.hand_batches(None);
    }

    /// Where no caller keeps watch over the host, every command of
    /// flume's that acts on places settles the places where something is
    /// pending first, whatever terminals it binds, and hands on no reading
    /// of the host. When a caller keeps watch, its settles settle them.
    pub(crate) fn settle_attended(&self) -> Tidied {
        if self.attended() {
            return self.settle_pending().1;
        }
        Tidied::default()
    }

    /// What a caller's retry or message of `place`, an answer by either
    /// among them, settles first: where no caller keeps watch, the places
    /// where something is pending, as [`Engine::settle_attended`] settles
    /// them; where one does, `place` alone where a stage of it runs, whose
    /// agent may have moved with no call to flume, at once, waiting only
    /// for a settle of that place that runs and for no other place's. So
    /// the act reads its agent as it stands, whatever another place's
    /// settle waits on (places-are-independent,
    /// a-place-moves-on-as-soon-as-a-settle-reads-that-it-may).
    pub(crate) fn settle_acting(&self, place: &PlaceId) -> Tidied {
        if self.attended() {
            return self.settle_pending().1;
        }
        let runs = self.store.read(place).is_some_and(|read| {
            read.state.phase == Phase::Live && read.state.live_start().is_some()
        });
        if !runs {
            return Tidied::default();
        }
        self.settle_begins();
        // What waits for room is another place's, which the watch starts.
        self.settle_steps(place)
    }

    /// What a caller's stop of `place` settles first: `place` alone, never
    /// another, whoever keeps watch, and only where an agent of it lives
    /// that no watch settles, or a start of it whose open went unanswered is
    /// not exited. It starts nothing that waits for room, and tells and wakes
    /// nobody but the place's own agent, so a stop waits on nothing that
    /// another place does (places-are-independent,
    /// a-stop-ends-the-agent-and-nothing-else). What it leaves is the next
    /// settle's.
    pub(crate) fn settle_stopping(&self, place: &PlaceId) {
        let attended = self.attended();
        let settles = self.store.read(place).is_some_and(|read| {
            read.state.phase == Phase::Live
                && read
                    .state
                    .live_starts()
                    .any(|(_, start)| attended || start.unanswered.is_some())
        });
        if settles {
            self.settle_begins();
            self.settle_held(place, self.settling(place, true), Tells::ItsOwnAgent);
        }
    }

    /// What a caller's drop or done of `place` settles first: the
    /// places where something is pending where no caller keeps watch, as
    /// [`Engine::settle_attended`] settles them; where one does, `place`
    /// alone, and only where a start of it whose open went unanswered is
    /// not exited, so the act reads the terminal's newest answer for it
    /// (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
    pub(crate) fn settle_ending(&self, place: &PlaceId) -> Tidied {
        if self.attended() {
            return self.settle_pending().1;
        }
        let unanswered = self.store.read(place).is_some_and(|read| {
            read.state.phase == Phase::Live
                && read
                    .state
                    .live_starts()
                    .any(|(_, start)| start.unanswered.is_some())
        });
        if !unanswered {
            return Tidied::default();
        }
        self.settle_begins();
        self.settle_place(place)
    }

    /// This engine's hold on the settle of `id`: the host's lock over it,
    /// waited for where `waits`, and none where another settle holds it and
    /// it does not wait; a hold that takes no lock where the engine holds
    /// it already, so a settle that settles its own place again takes it no
    /// second time (flume-host-decides-each-places-events-in-turn).
    pub(crate) fn settling(&self, id: &PlaceId, waits: bool) -> Option<Settling<'_>> {
        if crate::lock(&self.settling).contains(id) {
            return Some(Settling {
                engine: self,
                place: id.clone(),
                lock: None,
            });
        }
        let lock = self.host.settle_lock(id, waits)?;
        crate::lock(&self.settling).insert(id.clone());
        Some(Settling {
            engine: self,
            place: id.clone(),
            lock: Some(lock),
        })
    }

    /// Settles one place, a base place's take, its wait on the entries its
    /// conflict named and its forecast read once its steps are taken,
    /// then starts what waits for room on the host, and gives what its
    /// tidy did. It holds the host's lock over the place's settle while it
    /// runs, but while it reaches another place's agent, so it waits for a
    /// settle of the place another task or command runs, and for that one
    /// alone. It asks the terminal of each agent of the place once, and
    /// again after an act on that agent, and reads the place's history so too
    /// ([`crate::history_once`]).
    pub(crate) fn settle_place(&self, id: &PlaceId) -> Tidied {
        let tidied = self.settle_steps(id);
        self.start_waiting();
        tidied
    }

    /// The steps of [`Engine::settle_place`] on the place itself.
    fn settle_steps(&self, id: &PlaceId) -> Tidied {
        self.settle_held(id, self.settling(id, true), Tells::Everyone)
    }

    /// The steps of a settle of `id` under `settling`, this engine's hold on
    /// it, which is let go of while the settle reaches anyone but the
    /// place's own agent ([`Engine::tell_all`]).
    fn settle_held<'a>(
        &'a self,
        id: &PlaceId,
        settling: Option<Settling<'a>>,
        tells: Tells,
    ) -> Tidied {
        self.store.wakes().settles(id, self.host.now());
        let read = self.store.read(id);
        if read.is_none() {
            self.settles_again(id);
        }
        let _pass = read
            .as_ref()
            .map(|read| self.history.pass([&read.state.place]));
        let _asked = read.map(|read| self.asked.settles(&read.state));
        let mut tidied = Tidied::default();
        // A statechart place's statechart ticks again after each tick
        // whose transitions were written, until one fires nothing.
        let mut ticked = false;
        let settling = self.tell_all(id, settling, tells, false);
        self.end_left_opens(id);
        self.end_closes_owed(id);
        // The record follows what each live start's watch heard, each exit
        // no step still reads among it, before any step reads the record
        // (flumes-record-of-an-agent-follows-what-it-reads-of-the-agent-now).
        self.record(id);
        // Where a live start's profile does not build own work, when this
        // settle read its agent waiting, before any step reads its own
        // work.
        self.read_waiting(id);
        // The hold of each start no longer live ends before any step can
        // start a stage, so a start replaced in this settle was ended
        // first, and each hold's end is asked once in the settle
        // (every-process-of-a-stages-agent-ends-with-the-agent).
        let mut asked = BTreeSet::new();
        self.end_live_holds(id, &mut asked);
        // A take on a stop-short's answer whose command ended on this
        // host, or that lapsed, is settled before any step, so an answer
        // it recorded carries its stage on in this settle.
        self.settle_takes(id);
        // Before any step, so a talk with a send back to read is not
        // hibernated in this settle.
        self.read_talks_rounds(id);
        // What waited as the elaboration was closed is withdrawn once its
        // agent ended, before the next stage starts, which waits for none of
        // it.
        let withdrew = self.withdraw_closed(id);
        for _ in 0..STEPS {
            if !self.step(id, &mut tidied, &mut ticked) {
                break;
            }
            // Each step's closes are recorded with the exits they read,
            // and the hold of each start whose exit is written ends at once
            // (every-process-of-a-stages-agent-ends-with-the-agent).
            self.record(id);
            self.end_live_holds(id, &mut asked);
        }
        self.record(id);
        self.end_live_holds(id, &mut asked);
        if !withdrew {
            self.withdraw_closed(id);
        }
        self.collect_take(id);
        self.contested(id);
        self.forecast_base(id);
        self.judge_place(id);
        self.stall(id);
        let _settling = self.tell_all(id, settling, tells, true);
        self.show(id);
        tidied
    }

    /// Tells whom `tells` names of what waits for them, and where `wakes`
    /// wakes each role's address that an end of the place is pending for.
    /// Either can open another place's agent or launch another place, which
    /// takes minutes where that place's worktree or terminal is slow. So the
    /// hold `settling` on this place's settle is let go of first, wherever
    /// anyone but the place's own agent is reached, and taken again after:
    /// a stop of this place waits for none of it (places-are-independent).
    /// Each hand-over is claimed and each launch makes one place, so two
    /// settles that reach the same recipient at once reach it once.
    fn tell_all<'a>(
        &'a self,
        id: &PlaceId,
        settling: Option<Settling<'a>>,
        tells: Tells,
        wakes: bool,
    ) -> Option<Settling<'a>> {
        let Some(of) = self.told_by_settle(id) else {
            return settling;
        };
        let own = of.own.into_iter().collect();
        if tells == Tells::ItsOwnAgent {
            self.hand_batches_to(own);
            return settling;
        }
        if !of.reaches {
            self.hand_batches_to(own);
            if wakes {
                self.wake_roles(id);
            }
            return settling;
        }
        let version = || self.store.read(id).map(|read| read.version);
        let before = version();
        drop(settling);
        self.hand_batches_to(of.others);
        if wakes {
            self.wake_roles(id);
        }
        let settling = self.settling(id, true);
        // Its agent can have committed meanwhile, and an act on the place, a
        // stop among them, can have ended the agent that this settle read.
        self.history.anew();
        if version() != before {
            self.asked.forget_all();
        }
        self.hand_batches_to(own);
        settling
    }

    /// Reads the move that a live place waits on its caller for, and
    /// records it stalled once its bound has passed
    /// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
    /// A base place's wait is read now, from the live places on its branch.
    fn stall(&self, id: &PlaceId) {
        let Some(read) = self.store.read(id) else {
            return;
        };
        let on_branch = self.on_branch_count(&read.state);
        let unread = StallRead {
            on_branch,
            answerer: None,
        };
        // The sources are read only for a stall that reaches the answerer.
        if self.ask(id, unread) == Some(true) {
            let answerer = Some(self.stall_answerer(&read.state));
            self.ask(
                id,
                StallRead {
                    on_branch,
                    answerer,
                },
            );
        }
    }

    /// Whom a stall of the place reaches besides its recipients and the
    /// role its stop-short named, read from the sources as the stall is
    /// recorded: the answerer behind the place's own stream, never a role's
    /// run's own address, so the door's own run's stall reaches no one;
    /// none where no role, or two, stand behind it
    /// (the-answerer-behind-a-stream-gets-each-stall-of-its-places).
    fn stall_answerer(&self, held: &HeldState) -> Option<String> {
        match self.host.answerer(&held.place.stream.name)? {
            StreamAnswerer::Stands(by) if held.role.as_ref() != Some(&by.address) => {
                Some(by.address)
            }
            _ => None,
        }
    }

    /// Shows the place's clues where they changed since last shown: its
    /// current stage, a repeating one with its group's place, and that
    /// stage's state, the short form of the place's line, read from its
    /// held state, the change at its head and its agent's asking mark as
    /// `flume status --line` reads them, and the count of the places of
    /// its repository on its base, in the place's terminal. A clue is
    /// display only: one that fails is logged and fails nothing, and
    /// nothing reads one back. The count is kept in memory and in no event:
    /// it moves with other places, and an event of it would make each settle
    /// of this place cost more for them
    /// (a-settle-reads-only-the-places-where-something-is-pending).
    fn show(&self, id: &PlaceId) {
        let Some(read) = self.store.read(id) else {
            return;
        };
        let held = read.state;
        let group = self.current_group(&held);
        let Some(mut clues) = self.clues(&held, None, group.as_ref()) else {
            return;
        };
        // A clue is display only, so memory gives both counts: a settle, which
        // each event of a place causes, reads no other place for them.
        let every = self.known();
        clues.base = self.base_count(&every, &held.place);
        let on_branch =
            base_place(&held.place.kind).then(|| on_branch_in(&every, &held.place).len());
        clues.line = self.line_with(&held, on_branch, None).short;
        let place = &held.place;
        let key = format!("{} · {}; {}", clues.stage, clues.state, clues.line);
        // As the event that says so holds it, so what is compared is what was
        // stored.
        let host = Known {
            home: self.host.login("HOME"),
            ..Known::default()
        };
        let key = clean(&key, &crate::joined::known(&held, &host)).words;
        let store_id = crate::drive::store_id(held.trace.as_ref());
        let base_shown = store_id.as_ref().and_then(|id| self.store.base_shown(id));
        let recorded = held.shown.as_ref() == Some(&key);
        if recorded && base_shown == Some(clues.base) {
            return;
        }
        let shown = match self.place_terminal(&held) {
            Ok(terminal) => terminal.show(&place.place_ref(), &clues),
            Err(reason) => Shown::Failed { reason },
        };
        match shown {
            Shown::Failed { reason } => {
                self.log(&format!("the clues of {id} did not show: {reason}"));
            }
            Shown::Shown | Shown::ShowsNone => {
                if let Some(id) = store_id {
                    self.store.keep_base_shown(id, clues.base);
                }
                if !recorded {
                    self.ask(id, CluesShown { key });
                }
            }
        }
    }

    /// One step the place allows; true when it changed something. A
    /// statechart place's sessions are stepped by their indices and its
    /// statechart ticked, where `ticked` says its last tick of this settle
    /// did not end its ticking, in place of a current stage's step.
    fn step(&self, id: &PlaceId, tidied: &mut Tidied, ticked: &mut bool) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        match &held.phase {
            // What a refused launch made is still to go.
            Phase::Making { .. } if self.refused(id) => {
                return self.undo(&held, "its launch was refused");
            }
            Phase::Making { by } if self.host.alive(by) => return false,
            Phase::Making { .. } if self.finishes(&held) => return self.finish_launch(&held),
            Phase::Making { .. } => {
                return self.undo(&held, "the command that launched it died");
            }
            Phase::Over { .. } | Phase::Gone { .. } => return self.tidy_place(id, tidied),
            Phase::Tidied { .. } => return self.settle_tidied(id, tidied),
            Phase::Live => {}
        }
        if crate::elaborations::runs_nothing_more(&held) {
            return self.end_closed(id, &held);
        }
        if self.submission(&held) {
            return true;
        }
        if let Some(changed) = self.setup_goes_on(id, &held) {
            return changed;
        }
        if held.chart.is_some() {
            return (at_its_end(&held) && self.run_over(id)) || self.chart_step(id, &held, ticked);
        }
        let Some(index) = held.current else {
            return self.start_again(id, &held, 0);
        };
        // A hibernation claimed on the current start, its agent not yet
        // recorded ended, is carried on before anything else reads the
        // agent.
        if hibernation_claimed(&held, index) {
            return self.carry_hibernation_on(id, index);
        }
        let stepped = match held.stages[index].state {
            StageState::Delivered | StageState::Finished | StageState::Repeating => {
                self.end_finished(id, &held, index) || self.run_over(id) || self.advance(id)
            }
            StageState::EndedShort => {
                self.found_work(id, held.current) || self.close_step(id, &held, index)
            }
            // A hibernating stage takes no step and no agent of it is read:
            // it is never stuck, lost or past its limit, and waits on a
            // resume, a message or its caller's act; one that hibernates by
            // the person's round has its round read once
            // (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
            StageState::Hibernating => self.read_round(id, index),
            StageState::NotReached => self.start_again(id, &held, index),
            _ => self.close_step(id, &held, index),
        };
        // A stage that stands still takes no step of its own, and the
        // person's round on it may have ended all the same.
        stepped || self.round_of_a_still_stage(id, &held, index)
    }

    /// The step by its state of the stage at `index` whose agent ran, the
    /// one dispatch that a simple kind's step, a statechart's session step
    /// and flume host's start each take: a session of a stage that no
    /// longer works ended, and a command's run read; else `deliver` for a
    /// starting or started stage, which closes it never begun or lost at
    /// its agent's exit; `begun_after` for a never-begun one, then
    /// `end_never_begun`, which ends its own living agent once quiet, and
    /// `brought_back`, which ends what stands in its pane once quiet, or
    /// leaves it for a person in a conversation's; `read_end`
    /// for a begun, stuck or lost one, which closes it delivered or lost,
    /// or ends what stands in a lost stage's pane once quiet;
    /// `close_session` for one ended short, which lets its agent go; and
    /// `end_finished` for one its caller finished on its question. It
    /// reads the agent and the place's deliverable, and never the merge
    /// queue (every-step-of-a-start-reads-whether-its-agent-lives-first,
    /// places-are-independent). True when it changed something.
    pub(crate) fn close_step(&self, id: &PlaceId, held: &HeldState, index: usize) -> bool {
        let stage = &held.stages[index];
        if held.chart.is_some() {
            if stage.session.is_some() && !crate::chart::works(held, index) {
                return self.end_left(id, held, index);
            }
            // A command stage's session is no agent: its run is read from
            // its records.
            if stage
                .session
                .as_ref()
                .is_some_and(|session| !session.command.is_empty())
            {
                // One whose run went unanswered is closed already: what it
                // left is ended once found.
                if let Some(start) = stage
                    .start
                    .as_ref()
                    .filter(|start| !start.exited() && start.unanswered.is_some())
                {
                    return self.end_late_run(id, start);
                }
                return matches!(
                    stage.state,
                    StageState::Starting | StageState::Started | StageState::Begun
                ) && self.read_run(id, index);
            }
        }
        let at = Some(index);
        match stage.state {
            StageState::Starting | StageState::Started => self.deliver(id, at),
            StageState::NeverBegun => {
                self.begun_after(id, at)
                    || self.limit_after(id, index)
                    || self.end_never_begun(id, at)
                    || self.brought_back(id, at)
            }
            StageState::Begun | StageState::Stuck | StageState::Lost => self.read_end(id, at),
            StageState::EndedShort => self.close_session(id, at),
            StageState::Delivered | StageState::Finished => self.end_finished(id, held, index),
            _ => false,
        }
    }

    /// Ends, once quiet, the agent of the stage at `index` that its caller
    /// finished while it waited on an answer, where the finish ended the
    /// stage and not its agent. Until then the place starts and submits
    /// nothing. True once its exit is heard
    /// (a-conversation-ends-only-on-its-callers-finish,
    /// flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    pub(crate) fn end_finished(&self, id: &PlaceId, held: &HeldState, index: usize) -> bool {
        let Some(start) = left_by_finish(held, index) else {
            return false;
        };
        // A close ends it whatever it does (an-elaboration-stays-open-until-it-is-closed).
        let forced = held.closed.is_some() && held.stages[index].state == StageState::Finished;
        if self.observe(id, start, crate::Look::Life).exited()
            || !(forced || self.read_agent(id, start).quiet())
            || self.close_agent(id, start).is_err()
        {
            return false;
        }
        self.record_of(id, Some(&start.identity));
        self.observe(id, start, crate::Look::Life).exited()
    }

    /// Closes each start of the place `id` under `exited`, which flume
    /// host's start observed exited, as it stood, and takes no other step
    /// of the place: it holds the host's lock over the place's settle, as a
    /// settle does; writes the place's observations; takes each such
    /// start's close by its stage's state, [`Engine::close_step`], or the
    /// hibernation claimed on it, until the close changes nothing; and
    /// writes the observations again and ends the hold of each start whose
    /// exit is written. No submission's outcome, take, forecast, read of a
    /// conflict's entries, tidy, stall, clue or start of a stage is taken
    /// here: the merge queue's part of the place and its other moves wait
    /// for the place's own settle once flume host's watch runs, so a merge
    /// queue that does not answer holds no place at the host's start
    /// (every-step-of-a-start-reads-whether-its-agent-lives-first,
    /// places-are-independent). Gives how many of those starts' records
    /// hold their exit after it.
    pub(crate) fn close_exited(&self, id: &PlaceId, exited: &[Identity]) -> usize {
        let _settling = self.settling(id, true);
        let mut asked = BTreeSet::new();
        self.record(id);
        for _ in 0..STEPS {
            let Some(read) = self.store.read(id) else {
                break;
            };
            let held = read.state;
            if held.phase != Phase::Live {
                break;
            }
            let stepped = if let Some(index) = first_at(&held, hibernation_claimed) {
                self.carry_hibernation_on(id, index)
            } else {
                exited
                    .iter()
                    .filter_map(|identity| held.index_of(identity))
                    .any(|index| self.close_step(id, &held, index))
            };
            if !stepped {
                break;
            }
            self.record(id);
            self.end_live_holds(id, &mut asked);
        }
        self.record(id);
        self.end_live_holds(id, &mut asked);
        let Some(read) = self.store.read(id) else {
            return 0;
        };
        let held = read.state;
        exited
            .iter()
            .filter(|identity| {
                held.index_of(identity)
                    .and_then(|index| held.stages[index].start.as_ref())
                    .is_some_and(StartHeld::exited)
            })
            .count()
    }

    /// Starts the stage at `index` of a live place that an act was to start
    /// and that stands not reached, because flume's store refused the
    /// start's run and its wait for room. It is the first stage, with no
    /// stage current, where the act was its launch, and the current stage
    /// otherwise. So the settle after the store takes commits again reads
    /// the start again
    /// (a-settle-starts-a-live-places-first-stage-that-its-launch-did-not-start,
    /// flume-confirms-an-outcome-only-once-it-acted-on-it,
    /// an-act-is-done-only-after-its-event-is-committed,
    /// a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it).
    /// It answers whether it changed the place.
    fn start_again(&self, id: &PlaceId, held: &HeldState, index: usize) -> bool {
        let current = held.current;
        let due = |held: &HeldState| {
            held.phase == Phase::Live
                && held.current == current
                && held
                    .stages
                    .get(index)
                    .is_some_and(|stage| stage.state == StageState::NotReached)
        };
        if !due(held) {
            return false;
        }
        let words = crate::acts::untaken_words(&held.stages[index]);
        // The place may have moved since `held` was read.
        if !self.store.read(id).is_some_and(|read| due(&read.state)) {
            return false;
        }
        self.start_due(id, index, words)
    }

    /// After a stage delivered and its agent ended, starts the next stage,
    /// unless the ended one is manual and its caller did not finish it, and
    /// the place waits on its caller's word before it goes on
    /// (a-stages-end-takes-the-policy-auto-or-manual)
    /// (a-delivered-stage-ends-once-its-agent-is-quiet-and-the-next-stage-follows).
    /// After a repetition delivered its group with a task still unticked,
    /// starts the same stage again, waiting for room like any start
    /// (a-repeating-stage-works-one-task-group-at-a-time). The ask reads
    /// the current stage again, and nothing starts unless it still stands
    /// delivered, finished or repeating there. A settle beside this one may
    /// have moved the place on since this one read it, with its next stage
    /// refused at its start and current, and the stage after that is not
    /// this settle's to start.
    fn advance(&self, id: &PlaceId) -> bool {
        // The ended stage's agent's exit its watch heard is written first:
        // the next stage starts once it is recorded.
        self.record(id);
        let next = self.ask(id, NextStage);
        match next.flatten() {
            // A place past its lease's expiry starts nothing, and nothing
            // starts while flume host ends, and this settle takes no further
            // step for it.
            Some(next) => !matches!(
                self.start_stage(id, next, None),
                crate::start::Start::Lapsed(_) | crate::start::Start::Stopping(_)
            ),
            None => false,
        }
    }

    /// A place whose kind lands nothing, at its kind's end with its agent
    /// ended, declared done with no caller's word, as its caller's done
    /// would declare it, so the steps after tidy it, and the next end
    /// pending for a role's address wakes another run
    /// (a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done).
    /// One that waited there under an earlier version of flume is over at its
    /// first settle. A place whose kind lands is submitted. The ask reads the
    /// place again, so a settle beside this one that moved it on is not undone.
    /// A place that its caller drops or declares done now is left to that act.
    fn run_over(&self, id: &PlaceId) -> bool {
        if crate::lock(&self.ending).contains(id) {
            return false;
        }
        self.record(id);
        let Some(read) = self.store.read(id).filter(|read| run_over(&read.state)) else {
            return false;
        };
        let head = self.kept_head(&read.state.place);
        // Where the store refuses the write, the run stays live, and the
        // next settle reads it again.
        self.ask(id, RunOver { head }).unwrap_or(false)
    }

    /// Whether the launch of the place ended as refused.
    fn refused(&self, id: &PlaceId) -> bool {
        self.store
            .place_state(id)
            .is_some_and(|state| state.refused)
    }

    /// Ends the launch of `held`, which is undone for `why`.
    fn undone(&self, held: &HeldState, why: &str) -> Result<(), String> {
        let id = crate::drive::store_id(held.trace.as_ref());
        let id = id.ok_or_else(|| format!("{} names no trace", held.place.id))?;
        self.end_launch(&held.place.id, &id, why)
    }

    /// A place whose launching command is gone while it was made, and that
    /// is not finished ([`Engine::finishes`]), or that cannot be: what the
    /// launch made is removed, so nothing of it is left. Where its make was
    /// refused, what stands there is left as it is, and flume's log names it,
    /// since it can be somebody else's work. A
    /// branch that the launch took up stays as it stands, with its record, as
    /// does one whose launch the drive granted again. A base place's
    /// branch is closed by the merge queue into its base, where its open
    /// made it, and nothing is asked of the place seam. A standing role's
    /// checkouts made so far, and what stands at its location, are removed
    /// by the place seam with no teardown, and no branch is removed. The
    /// launch's end, `refused`, for `why`, is committed before anything is removed,
    /// so no launch leaves a place the store reads as live. A base place's
    /// fix is then written refused onto its base place, so its number is
    /// not launched again. When a store refuses either, nothing is removed,
    /// and the next settle tries again
    /// (a-launch-makes-one-place-whole-or-leaves-nothing).
    pub(crate) fn undo(&self, held: &HeldState, why: &str) -> bool {
        let place = &held.place;
        let Ok(bound) = self.bound(place) else {
            return false;
        };
        // What stands is the launch's own, since nothing stood there before it
        // was recorded, but where its make was refused, or where a worktree on
        // another branch stands that nothing says it made. The store holds that
        // before the launch ends, so a removal that was cut off goes on.
        let id = crate::drive::store_id(held.trace.as_ref()).unwrap_or_default();
        let others = !place.standing_role()
            && !self.stood_made(&place.id)
            && matches!(
                bound.place.read(&place.place_ref()),
                PlaceRead::Live { branch, .. } if branch != place.branch
            );
        if others {
            self.store.keep_unmade(&id);
        }
        if !self.refused(&place.id) && !self.store.unmade(&id) {
            if let Err(why) = self.stands_made(&place.id) {
                self.log(&why);
                return false;
            }
        }
        if let Err(refused) = self.undone(held, why) {
            self.log(&format!(
                "the launch of {}, refused since {why}, was not undone: {refused}",
                place.id
            ));
            return false;
        }
        if !self.fix_refused(held, why) {
            return false;
        }
        let made = self.stood_made(&place.id);
        if place.standing_role() && made {
            let checkouts = crate::standing_role::checkouts(place);
            if let Removed::Refused { step, words } =
                bound.place.remove_checkouts(&place.location, &checkouts)
            {
                self.log(&format!(
                    "the checkouts of {}, whose wake died, were kept at {step}: {words}",
                    place.id
                ));
                return false;
            }
            return self.remove_held(&place.id);
        }
        if !made {
            self.log(&format!(
                "the launch of {} was undone, and what stands at {} or on the branch {} is left: \
                 no record says that the launch made it",
                place.id, place.location, place.branch
            ));
            self.forget_worktree(&place.id);
            return self.remove_held(&place.id);
        }
        if crate::base::base_place(&place.kind) {
            // A branch taken up is not the launch's to close, nor is one that
            // a newer lease goes on from.
            let opened = place.take_up.is_none() && !self.launch_goes_on(place).unwrap_or(true);
            if let Some(queue) = bound.merge_queue.as_ref().filter(|_| opened) {
                if let BranchClosed::Kept { reason } =
                    queue.close(&place.repository, &place.branch, &place.base)
                {
                    self.log(&format!(
                        "the branch {} of {}, whose launch died, was kept: {reason}",
                        place.branch, place.id
                    ));
                }
            }
            return self.remove_held(&place.id);
        }
        let at = place.place_ref();
        if let PlaceRead::Live { .. } = bound.place.read(&at) {
            // The claim flume host may have taken of the worktree is
            // released before it is removed (a-worktree-names-its-one-submitter).
            if let Some(words) = self.release_worktree(&place.id) {
                self.log(&format!(
                    "the claim of {}, whose launch died, was not released: {words}",
                    place.id
                ));
            }
            if let Removed::Refused { .. } = crate::set_up::removed(bound.place.as_ref(), place) {
                return false;
            }
        }
        self.forget_worktree(&place.id);
        if place.take_up.is_none() && !self.launch_goes_on(place).unwrap_or(false) {
            bound
                .place
                .remove_branch(&place.repository, &place.branch, &place.base, None);
        }
        self.remove_held(&place.id)
    }
}

/// The start of the stage at `index` that its caller finished while it waited
/// on an answer, where its record holds no exit of its agent: the finish ended
/// the stage and not the agent (a-conversation-ends-only-on-its-callers-finish).
pub(crate) fn left_by_finish(held: &HeldState, index: usize) -> Option<&StartHeld> {
    let stage = &held.stages[index];
    let ended = matches!(stage.state, StageState::Delivered | StageState::Finished);
    let start = stage
        .start
        .as_ref()
        .filter(|start| ended && !start.exited() && !start.command)?;
    let asked = EndKey::Stage {
        stage: stage.name.clone(),
        start: start.n,
        state: StageState::EndedShort,
        answered: start.answered,
    };
    let mut ends = held.ends.iter();
    let closed = held.closed.is_some() && stage.state == StageState::Finished;
    (closed || ends.any(|end| end.answer.is_none() && end.of.end_key() == asked)).then_some(start)
}

#[cfg(test)]
mod tests {
    use crate::machine::asks::runs::StageIdled;
    use crate::machine::decide::{Decides, Step};
    use crate::telemetry::tests::{World, REPOSITORY};
    use flume_seams::*;

    /// The place `fix--<name>` launched and settled until its stage began,
    /// its id and its start as held.
    fn begun(world: &World, name: &str) -> (PlaceId, StartHeld) {
        let id = world.launch(name);
        world.engine().settle(Some(&id));
        let held = world.store.held(&id).expect("the place");
        assert_eq!(held.stages[0].state, StageState::Begun, "{held:?}");
        (id, held.stages[0].start.clone().expect("its start"))
    }

    fn start_of(world: &World, id: &PlaceId) -> (StageState, StartHeld) {
        let held = world.store.held(id).expect("the place");
        (
            held.stages[0].state,
            held.stages[0].start.clone().expect("its start"),
        )
    }

    fn running(world: &World) -> u32 {
        world.engine().queue().running
    }

    #[test]
    fn settle_writes_a_living_agents_observation_once() {
        let world = World::new();
        let (id, _) = begun(&world, "one");
        let (_, start) = start_of(&world, &id);
        let written = start.observed.clone().expect("an observation written");
        assert_eq!(written.observation, Observation::lives());
        world.host.advance(60);
        world.engine().settle(Some(&id));
        assert_eq!(
            start_of(&world, &id).1.observed,
            Some(written),
            "no write where only its time would differ"
        );
    }

    #[test]
    fn settle_reads_a_begun_start_lost_at_its_exit_and_frees_its_room() {
        let world = World::new();
        let (id, start) = begun(&world, "one");
        assert_eq!(running(&world), 1);
        world.terminal.kill(&start.identity);
        world.engine().settle(Some(&id));
        let (state, start) = start_of(&world, &id);
        assert_eq!(state, StageState::Lost);
        assert!(start.exited(), "{:?}", start.observed);
        assert_eq!(running(&world), 0, "its room free");
    }

    #[test]
    fn settle_closes_a_coming_up_start_whose_opening_ended_never_begun() {
        let world = World::new();
        let (id, begun_start) = begun(&world, "one");
        world.agent.set_started(&begun_start.identity, Reading::No);
        world.store.again(&id, |held| {
            held.stages[0].state = StageState::Starting;
            if let Some(start) = held.stages[0].start.as_mut() {
                start.named = false;
                flume_fakes::not_begun(start);
                start.opening = Some("a command that ended".into());
            }
        });
        world.engine().settle(Some(&id));
        let (state, start) = start_of(&world, &id);
        assert_eq!(state, StageState::NeverBegun);
        assert_eq!(
            start.observed.map(|observed| observed.observation),
            Some(Observation::Exited {
                exit: Exit::NeverOpened
            })
        );
        assert_eq!(running(&world), 0);
    }

    #[test]
    fn settle_frees_a_delivered_starts_room_once_its_exit_is_heard() {
        let world = World::new();
        let (id, start) = begun(&world, "one");
        world.terminal.hold_exit(&start.identity);
        world.git.commit(REPOSITORY, "fix/one", &["fix.rs"]);
        world.engine().settle(Some(&id));
        let (state, held) = start_of(&world, &id);
        assert_eq!(state, StageState::Delivered);
        assert!(!held.exited(), "closed while its agent's exit is held back");
        assert_eq!(running(&world), 1, "it holds room until its exit");
        world
            .terminal
            .send_exit(&start.identity, Exit::Code { code: 0 });
        world.engine().settle(Some(&id));
        // Its exit recorded, the place lands and goes with nothing live.
        assert!(
            world
                .store
                .held(&id)
                .is_none_or(|held| held.stages[0].start.as_ref().is_some_and(StartHeld::exited)),
            "its exit recorded"
        );
        assert_eq!(running(&world), 0, "its room free at its exit");
    }

    /// The clock moves at each reading here, so a limit that was counted from
    /// an earlier reading than the end's own is short of the span.
    #[test]
    fn an_agent_is_kept_open_its_whole_span_from_the_end_as_recorded() {
        flume_fakes::with_a_clock_that_moves(|| {
            let world = World::new();
            let (id, start) = begun(&world, "one");
            let answer = world.engine().needs(
                &start.identity.to_string(),
                &start.secret.0,
                "which way?",
                StopKind::NeedsAnswer,
            );
            assert!(answer.refusal().is_none(), "{answer:?}");
            let held = world.store.held(&id).expect("the place");
            let EndOf::Stage { end, .. } = &held.ends[0].of else {
                panic!("no end of the stop-short: {:?}", held.ends);
            };
            assert_eq!(
                end.open_until,
                Some(held.ends[0].read_at + crate::KEEP_OPEN)
            );
        });
    }

    #[test]
    fn a_stuck_stages_agent_is_kept_open_from_its_end_as_recorded() {
        let world = World::new();
        let (id, start) = begun(&world, "one");
        let mut held = world.store.held(&id).expect("the place");
        held.stages[0].state = StageState::Stuck;
        held.stages[0]
            .start
            .as_mut()
            .expect("its start")
            .first_quiet = Some(100);
        let idled = StageIdled {
            identity: start.identity,
            since: 100,
            keep_open: Some(5),
            end: StageEnd::default(),
        };
        assert_eq!(idled.decide(&mut held, 200), Step::Write(true));
        let end = held.stages[0].end.as_ref().expect("its end");
        assert_eq!(end.open_until, Some(205));
    }

    #[test]
    fn settle_lets_a_kept_open_agent_go_at_its_exit() {
        let world = World::new();
        let (id, start) = begun(&world, "one");
        let answer = world.engine().needs(
            &start.identity.to_string(),
            &start.secret.0,
            "which way?",
            StopKind::NeedsAnswer,
        );
        assert!(answer.refusal().is_none(), "{answer:?}");
        world.engine().settle(Some(&id));
        assert_eq!(start_of(&world, &id).0, StageState::EndedShort);
        world.terminal.kill(&start.identity);
        world.engine().settle(Some(&id));
        let held = world.store.held(&id).expect("the place");
        let closed = held.stages[0]
            .end
            .as_ref()
            .and_then(|end| end.closed)
            .expect("let go");
        assert_eq!(closed.by, ClosedBy::AgentEnded);
        assert!(held.stages[0].start.as_ref().is_some_and(StartHeld::exited));
        assert_eq!(running(&world), 0);
    }
}
