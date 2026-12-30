//! What wakes a place of flume host: each event names the place that it is
//! for, or the branch whose places it can move, and wakes those alone
//! (flume-host-decides-each-places-events-in-turn,
//! a-settle-reads-only-the-places-where-something-is-pending).
//!
//! What moves with no event has a time instead. [`Wakes`] remembers each
//! place's held state as flume host's one memory of the places keeps it, and
//! from it the next time that something can be pending on the place. flume
//! host has one clock, set to the earliest of those times, which rings for
//! that place. A place's time is worked out again only once its state, a
//! place on its branch or what is heard of its merge queue changed.
//!
//! A place whose stage waits on the person's round waits for its claim store.
//! An entry of the store wakes each place whose round waits there
//! ([`Engine::claims_moved`]), and such a place has no time while flume host
//! hears its store (news-from-outside-wakes-a-tool-and-decides-nothing,
//! each-wait-names-whom-or-what-it-waits-on).
//!
//! A base place waits for its merge queue's word that a branch moved. A branch
//! that a hand moved gives none, so flume host's look reads the branches of
//! those places each minute, once for each repository, and wakes each place
//! whose branch or base stands elsewhere than when flume host last read it
//! ([`Engine::moved_by_hand`]). A ref or a repository that does not read is said
//! once, and the refs that do read are compared all the same.
//!
//! A settle that could not finish leaves the place owed another
//! ([`Engine::settles_again`], [`Engine::queue_unread`]): a store refused its
//! write, its merge queue did not answer, or a newer take stands behind the one
//! it acted on. The event that began it was served, and no other may come.
//! A forecast that is refused in the same words again and again is asked later
//! each time ([`Engine::forecast_refused`]).
//! While the merge queue cannot be reached at all, no place waits for a time on
//! its account: flume host tries to reach it once a minute, and the first
//! reading once it is back settles each such place ([`Engine::hears_none`]).
//!
//! What an agent says writes no event of its place, so a place whose agent's
//! word was taken in is woken for it ([`Engine::word_taken`]).
//!
//! The seats of the host have a queue of their own beside the places'. It
//! wakes as a start gives its room back and as a stage comes to wait for room,
//! and starts what waits ([`Engine::start_waiting`]). So do its messages, which
//! wake as a delivery moves and as a place ends ([`Engine::settle_messages`]).

use crate::base::base_place;
use crate::deliveries::Read;
use crate::held::stalls_at;
use crate::joined::SharedState;
use crate::pending::{moved_by_its_merge_queue, pending, BaseRead, Pending};
use crate::submit::{submits_again_at, REQUEST_AGAIN};
use crate::Engine;
use flume_seams::{
    BranchRefs, HeldState, History, Owing, Phase, PlaceId, PlaceRecord, Revision, Seconds,
    StageState,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// How long after a settle of a place began the place is settled again, while
/// something is pending on it that no event tells of.
const AGAIN: Seconds = 60;

/// How long after a merge queue was last heard, or was reached again, the places
/// that wait for it are settled with no reading of it. The subscription is held
/// again after a minute, and its hello waits 10 seconds at most, so the first
/// reading, or the word that the merge queue is away, comes before.
const READS_AGAIN: Seconds = AGAIN + 15;

/// The longest that a place waits for its next forecast after one refused.
const REFUSED: Seconds = 60 * AGAIN;

/// The shortest sleep of the computer that the log names. Two clocks read in
/// whole seconds differ by a second or two with no sleep.
const SLEPT: Seconds = 5;

/// A store of claims that a round waits in: the claims profile that reaches
/// it, and its drive.
pub type ClaimsAt = (String, String);

/// The store that the round of `held` waits in, where a settle reads one for
/// its stage.
fn claims_at(held: &HeldState) -> Option<ClaimsAt> {
    if !crate::round::reads_round(held) {
        return None;
    }
    let profile = held.place.binding.claims.clone()?;
    Some((profile, held.place.drive.clone()))
}

/// What a merge queue was heard to change, by its repositories, each as the
/// places name it: the branches that moved, or the whole of a repository
/// where what moved in it is not known.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QueueChanges(BTreeMap<String, Moved>);

#[derive(Clone, Debug, PartialEq, Eq)]
enum Moved {
    Whole,
    Branches(BTreeSet<String>),
}

impl QueueChanges {
    /// `branch` of `repository` moved.
    pub fn branch(&mut self, repository: &str, branch: &str) {
        let moved = self.0.entry(repository.to_string());
        let moved = moved.or_insert_with(|| Moved::Branches(BTreeSet::new()));
        if let Moved::Branches(branches) = moved {
            branches.insert(branch.to_string());
        }
    }

    /// Any branch of `repository` may have moved.
    pub fn whole(&mut self, repository: &str) {
        self.0.insert(repository.to_string(), Moved::Whole);
    }

    /// What `others` holds too.
    pub fn extend(&mut self, others: QueueChanges) {
        for (repository, moved) in others.0 {
            match moved {
                Moved::Whole => self.whole(&repository),
                Moved::Branches(branches) => {
                    for branch in branches {
                        self.branch(&repository, &branch);
                    }
                }
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn holds(&self, repository: &str, branch: &str) -> bool {
        match self.0.get(repository) {
            Some(Moved::Whole) => true,
            Some(Moved::Branches(branches)) => branches.contains(branch),
            None => false,
        }
    }

    /// Whether `place` is on a branch that moved: the one that it lands on,
    /// where its submission waits, or, for a base place, its own, which
    /// takes its base in and which other places land on.
    fn reach(&self, place: &PlaceRecord) -> bool {
        self.holds(&place.repository, &place.base)
            || (base_place(&place.kind) && self.holds(&place.repository, &place.branch))
    }

    /// Whether these changes can move the place `held`.
    pub(crate) fn move_place(&self, held: &HeldState) -> bool {
        moved_by_its_merge_queue(held) && self.reach(&held.place)
    }
}

/// What flume host remembers of each place to know when it wakes, part of its
/// one memory of the places ([`crate::HeldStates`]). It calls nothing.
#[derive(Default)]
pub(crate) struct Wakes(Mutex<Memory>);

#[derive(Default)]
struct Memory {
    places: BTreeMap<String, Entry>,
    /// The places that this computer registers and that did not read, by
    /// their ids; none until every place was read once.
    unread: Option<BTreeSet<String>>,
    /// The repositories whose merge queue the standing subscription read.
    hears: BTreeSet<String>,
    /// Since when the merge queue cannot be reached: the first try that did not
    /// reach it, with none since that did.
    away: Option<Seconds>,
    /// When the merge queue of each repository was last heard before its
    /// subscription ended, or was reached again after it was away.
    back: BTreeMap<String, Seconds>,
    /// Each store of claims that flume host hears, with how it last stood.
    claims: BTreeMap<ClaimsAt, String>,
    /// The places whose agent's word was taken in, and which no settle read
    /// since.
    words: BTreeSet<PlaceId>,
    /// The host's clock and its waking clock at the last look.
    looked: Option<(Seconds, Seconds)>,
    /// Whether a start gave its room back, or a stage came to wait for room,
    /// since the seats last woke.
    seats: bool,
    /// Whether a start gave its room back since the host was last asked.
    freed: bool,
    /// Whether what the host does for its messages is due: a place ended, or
    /// the minute passed.
    messages: bool,
    /// What the last read of the base places' refs could not read, each said
    /// once.
    refs_unread: BTreeSet<UnreadRef>,
    /// The deliveries as they were last read.
    read: Option<Arc<Read>>,
}

struct Entry {
    held: SharedState,
    /// When its last settle that ran began, since flume host started.
    settled: Option<Seconds>,
    /// When the clock last rang for it, until a settle of it begins.
    rung: Option<Seconds>,
    /// A place on its branch came, went or ended since its last settle.
    woken: bool,
    /// Its last settle left something that no event tells of.
    owed: bool,
    /// Its merge queue did not answer its last settle.
    unread: bool,
    /// The refusal of its last forecast, while each is refused.
    refusal: Option<Refusal>,
    round: Round,
    time: Time,
    /// Where the branch and the base of a base place stood when flume host last
    /// read them, before the settle that the read began.
    stood: Option<Stood>,
}

/// Forecasts of one base place that its merge queue refused one after another in
/// the same words.
struct Refusal {
    words: String,
    times: u32,
    /// Whether the last settle that began asked and was refused.
    last: bool,
}

impl Refusal {
    /// How long after the settle that read the last one the next is asked:
    /// [`AGAIN`], and twice as long after each more, at most [`REFUSED`].
    fn wait(&self) -> Seconds {
        let doubled = 1 << self.times.saturating_sub(1).min(6);
        REFUSED.min(AGAIN * doubled)
    }
}

/// The refs of a base place's branch, and those of its base.
type Stood = (Refs, Refs);

/// The refs of one branch, each with the commit that it was last read at.
type Refs = BTreeMap<String, Revision>;

/// A ref that did not read: its repository, its branch and its name, the last
/// two empty where the repository did not read.
type UnreadRef = (String, String, String);

/// The refs that one read of each repository gave, by the repository and the
/// branch.
type RefsRead = BTreeMap<String, BTreeMap<String, BranchRefs>>;

/// Where the branch and the base of `place` stand, as `read` gives them, each
/// ref that did not read as it stood in `was`; none where the repository was not
/// read.
fn stands_at(read: &RefsRead, place: &PlaceRecord, was: Option<&Stood>) -> Option<Stood> {
    let of = read.get(&place.repository)?;
    let (branch, base) = (of.get(&place.branch)?, of.get(&place.base)?);
    let (of_branch, of_base) = (was.map(|was| &was.0), was.map(|was| &was.1));
    Some((refs_over(branch, of_branch), refs_over(base, of_base)))
}

/// The refs `read`, each that did not read as `was` holds it.
fn refs_over(read: &BranchRefs, was: Option<&Refs>) -> Refs {
    let over = read.iter().filter_map(|(name, commit)| {
        let commit = match commit {
            Ok(commit) => commit,
            Err(_) => was?.get(name)?,
        };
        Some((name.clone(), commit.clone()))
    });
    over.collect()
}

/// What is known of the person's round that a place's stage waits on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Round {
    /// The stage came to wait or to stand still, and no settle began since.
    New,
    /// The newest settle read no round that goes on: its read did not run, or
    /// what the round asks was not done.
    Unread,
    /// The newest settle read that the round goes on, or that the last one to
    /// end moves no stage that stands still.
    GoesOn,
}

/// When something is next pending on a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Time {
    /// To be worked out again.
    Unknown,
    /// At a time, or never while nothing tells flume host of it.
    Known(Option<Seconds>),
}

/// Whether `held` counts as a place on the branch of its base.
fn stands(held: &HeldState) -> bool {
    matches!(held.phase, Phase::Making { .. } | Phase::Live)
}

/// Whether the agent of `held`, a place whose work is not over, has `address`.
pub(crate) fn at_address(held: &HeldState, address: &str) -> bool {
    stands(held) && Engine::address_of(held).as_deref() == Some(address)
}

/// The starts of `held` that hold room.
fn holding(held: &HeldState) -> BTreeSet<String> {
    let starts = held.stages.iter().filter_map(|stage| stage.start.as_ref());
    starts
        .filter(|start| !start.command && !start.exited())
        .map(|start| start.identity.to_string())
        .collect()
}

/// The stages of `held` that wait for room.
fn waiting(held: &HeldState) -> BTreeSet<usize> {
    let stages = held.stages.iter().enumerate();
    stages
        .filter(|(_, stage)| stage.state == StageState::WaitingForRoom)
        .map(|(index, _)| index)
        .collect()
}

fn live_base(held: &HeldState) -> bool {
    held.phase == Phase::Live && base_place(&held.place.kind)
}

impl Memory {
    /// A place on `place`'s base came, went or ended: the base place that has
    /// that branch reads who is on it.
    fn wake_base(&mut self, place: &PlaceRecord) {
        for entry in self.places.values_mut() {
            let of = &entry.held.place;
            if live_base(&entry.held)
                && of.repository == place.repository
                && of.branch == place.base
                && of.id != place.id
            {
                entry.woken = true;
                entry.time = Time::Unknown;
            }
        }
    }

    fn waits(&self) -> bool {
        let mut places = self.places.values();
        places.any(|entry| !waiting(&entry.held).is_empty())
    }

    /// What a live base place's branch and fixes read now; none for any other
    /// place.
    fn base_read(&self, held: &HeldState) -> Option<BaseRead> {
        live_base(held).then(|| {
            let others = self.places.values().map(|entry| &entry.held);
            BaseRead::of(held, others)
        })
    }

    /// What flume host hears of what `held` waits on.
    fn hears_for(&self, held: &HeldState) -> Hears {
        Hears {
            queue: self.hears.contains(&held.place.repository),
            away: self.away.is_some() && !self.hears.contains(&held.place.repository),
            back: self.back.get(&held.place.repository).copied(),
            claims: claims_at(held).is_some_and(|at| self.claims.contains_key(&at)),
        }
    }

    /// Works out the time of each place that changed.
    fn times(&mut self, owing: &Owing, now: Seconds) {
        let changed = self.places.iter();
        let times: Vec<(String, Option<Seconds>)> = changed
            .filter(|(_, entry)| entry.time == Time::Unknown)
            .map(|(id, entry)| {
                let base = self.base_read(&entry.held);
                let hears = self.hears_for(&entry.held);
                (id.clone(), entry.next(owing, now, base.as_ref(), hears))
            })
            .collect();
        for (id, time) in times {
            if let Some(entry) = self.places.get_mut(&id) {
                entry.time = Time::Known(time);
            }
        }
    }
}

/// What flume host hears of what a place waits on.
#[derive(Clone, Copy, Debug, Default)]
struct Hears {
    /// Each change of its merge queue.
    queue: bool,
    /// Its merge queue cannot be reached, so its first reading once it is back
    /// is what can move the place.
    away: bool,
    /// When that merge queue was last heard, or reached again after it was away.
    /// Its next first reading comes after that.
    back: Option<Seconds>,
    /// Each entry of the store that its round waits in.
    claims: bool,
}

/// What the look over all places finds on a place that nobody announced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Missed {
    /// Its time came a minute or more ago, and the clock did not ring for it.
    Ring,
    /// Something is pending on it, and its time was not worked out again.
    Change,
}

impl Memory {
    /// What nobody announced of each place, by its time as it was last worked
    /// out and as `owing` and `now` give it. A place whose time is to be
    /// worked out again was announced. No clock rings while the computer sleeps,
    /// so a time is late by the time awake since: `slept` is how long it slept
    /// since the last look.
    fn missed(&self, owing: &Owing, now: Seconds, slept: Seconds) -> Vec<(PlaceId, Missed)> {
        let entries = self.places.values();
        let known = entries.filter(|entry| entry.time != Time::Unknown);
        let missed = known.filter_map(|entry| {
            let at = entry.at();
            let missed = if at.is_some_and(|at| at + AGAIN + slept <= now) {
                Missed::Ring
            } else {
                let base = self.base_read(&entry.held);
                let hears = self.hears_for(&entry.held);
                let next = entry.next(owing, now, base.as_ref(), hears);
                let due = next.is_some_and(|next| next <= now);
                (due && at.is_none_or(|at| at > now)).then_some(Missed::Change)?
            };
            Some((entry.held.place.id.clone(), missed))
        });
        missed.collect()
    }
}

impl Entry {
    fn new(held: SharedState) -> Entry {
        Entry {
            held,
            settled: None,
            rung: None,
            woken: false,
            owed: false,
            unread: false,
            refusal: None,
            round: Round::Unread,
            time: Time::Unknown,
            stood: None,
        }
    }

    fn at(&self) -> Option<Seconds> {
        match self.time {
            Time::Known(at) => at,
            Time::Unknown => None,
        }
    }

    /// When something is next pending on the place, as it stands at `now`. A
    /// place whose merge queue is heard (`hears`) waits for its change, and a
    /// place that waits on its caller for its stall. A round that goes on waits
    /// for its store, where that is heard. A place whose merge queue cannot be
    /// reached waits for its first reading. What nothing tells of, and what the
    /// last settle left owed, is
    /// read again [`AGAIN`] after its last settle began. A time that came and
    /// that a settle did not serve comes again as late, so no place is
    /// settled in a loop.
    fn next(
        &self,
        owing: &Owing,
        now: Seconds,
        base: Option<&BaseRead>,
        hears: Hears,
    ) -> Option<Seconds> {
        let held = &*self.held;
        let again = self.settled.map_or(0, |at| at + AGAIN);
        let unsettled = self.settled.is_none() && moved_by_its_merge_queue(held);
        // The first reading of a merge queue that is held again comes within
        // that time, and settles each place that waits for it.
        let back = hears.back.filter(|_| !hears.queue);
        let queue_again = back.map_or(again, |at| again.max(at + READS_AGAIN));
        let owed = self.owed.then_some(again);
        let unread = (self.unread && !hears.away).then_some(queue_again);
        let refusal = self.refusal.as_ref();
        let refused = refusal
            .filter(|refusal| refusal.last && !hears.away)
            .map(|refusal| self.settled.map_or(0, |at| at + refusal.wait()))
            .map(|at| at.max(queue_again));
        let asked = match pending(held, owing, now, base, hears.queue || hears.away) {
            _ if self.woken || unsettled => Some(0),
            None | Some(Pending::Time) => None,
            Some(Pending::Round) if self.round == Round::New => Some(0),
            Some(Pending::Round) if self.round == Round::GoesOn && hears.claims => None,
            // A submit that got no answer is asked again after a while.
            Some(Pending::Submission) if held.submission.cut_off => {
                Some(submits_again_at(&held.submission).map_or(again, |at| at.max(again)))
            }
            // What moves a base place is its merge queue's to say.
            Some(Pending::Base) if hears.away => None,
            Some(Pending::Base | Pending::Submission) => Some(queue_again),
            Some(_) => Some(again),
        };
        let submission = &held.submission;
        let request = (hears.queue && held.phase == Phase::Live && submission.request.is_some())
            .then(|| submission.request_read.map_or(0, |at| at + REQUEST_AGAIN))
            .map(|at| at.max(again));
        let stall = stalls_at(held, now, base.map(|base| base.on_branch)).map(|at| {
            let served = self.settled.is_some_and(|settled| settled >= at);
            if served {
                again
            } else {
                at
            }
        });
        // A tidied place is let go of as what its ends owe expires.
        let ends = matches!(held.phase, Phase::Tidied { .. }).then_some(&held.ends);
        let expires = ends
            .into_iter()
            .flatten()
            .filter_map(|end| end.delivery(&held.place, owing))
            .map(|delivery| delivery.expires_at)
            .filter(|at| *at > now)
            .min();
        let times = [asked, owed, unread, refused, request, stall, expires];
        let next = times.into_iter().flatten().min()?;
        Some(self.rung.map_or(next, |at| next.max(at + AGAIN)))
    }
}

impl Wakes {
    fn lock(&self) -> MutexGuard<'_, Memory> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The place `id` stands as `held` from now on.
    pub(crate) fn keeps(&self, id: &str, held: &SharedState) {
        let mut memory = self.lock();
        if let Some(unread) = &mut memory.unread {
            unread.remove(id);
        }
        let was = memory.places.get(id).map(|entry| entry.held.clone());
        let (held_room, waited) = was
            .as_deref()
            .map(|was| (holding(was), waiting(was)))
            .unwrap_or_default();
        let freed = !held_room.is_subset(&holding(held));
        memory.seats |= freed || !waiting(held).is_subset(&waited);
        memory.freed |= freed;
        let stood = was.as_deref().is_some_and(stands);
        let on_round = crate::round::reads_round;
        let new = on_round(held) && was.as_deref().is_some_and(|was| !on_round(was));
        memory.messages |= stood && !stands(held);
        let entry = memory.places.entry(id.to_string());
        let entry = entry
            .and_modify(|entry| {
                entry.held = held.clone();
                entry.time = Time::Unknown;
                if new {
                    entry.round = Round::New;
                }
            })
            .or_insert_with(|| Entry::new(held.clone()));
        if stood != stands(&entry.held) {
            memory.wake_base(&held.place);
        }
    }

    /// This computer registers the place `id` no more.
    pub(crate) fn forget(&self, id: &str) {
        let mut memory = self.lock();
        if let Some(entry) = memory.places.remove(id) {
            let freed = !holding(&entry.held).is_empty();
            memory.seats |= freed;
            memory.freed |= freed;
            if stands(&entry.held) {
                memory.messages = true;
                memory.wake_base(&entry.held.place);
            }
        }
        if let Some(unread) = &mut memory.unread {
            unread.remove(id);
        }
    }

    /// Every place was read, and those of `unread` did not read.
    pub(crate) fn know(&self, unread: BTreeSet<String>) {
        self.lock().unread = Some(unread);
    }

    /// What this memory lacks is not known, so every place is read again.
    pub(crate) fn unknow(&self) {
        self.lock().unread = None;
    }

    /// The places that did not read; none until every place was read once.
    pub(crate) fn unread(&self) -> Option<BTreeSet<String>> {
        self.lock().unread.clone()
    }

    /// Each place that reads, in order of the places; none until every place
    /// was read once.
    pub(crate) fn every(&self) -> Option<Vec<SharedState>> {
        let memory = self.lock();
        memory.unread.as_ref()?;
        let mut every: Vec<SharedState> = memory
            .places
            .values()
            .map(|entry| entry.held.clone())
            .collect();
        every.sort_by(|one, other| one.place.id.cmp(&other.place.id));
        Some(every)
    }

    /// The first place, in order of their ids, that `is` holds of; none where
    /// it holds of none, or until every place was read once. `is` reads the
    /// place alone.
    fn first(&self, is: impl Fn(&HeldState) -> bool) -> Option<PlaceId> {
        let memory = self.lock();
        memory.unread.as_ref()?;
        let mut places = memory.places.values().map(|entry| &entry.held);
        let found = places.find(|held| is(held));
        found.map(|held| held.place.id.clone())
    }

    /// Whether a stage of any place waits for room; none until every place was
    /// read once.
    pub(crate) fn any_waits(&self) -> Option<bool> {
        let memory = self.lock();
        memory.unread.as_ref()?;
        Some(memory.waits())
    }

    /// A settle of `place` begins at `now`, and reads whatever woke it.
    pub(crate) fn settles(&self, place: &PlaceId, now: Seconds) {
        let mut memory = self.lock();
        memory.words.remove(place);
        let mut of_place = memory.places.values_mut();
        if let Some(entry) = of_place.find(|entry| entry.held.place.id == *place) {
            entry.settled = Some(now);
            entry.rung = None;
            entry.woken = false;
            entry.owed = false;
            entry.unread = false;
            if let Some(refusal) = &mut entry.refusal {
                refusal.last = false;
            }
            entry.round = Round::Unread;
            entry.time = Time::Unknown;
        }
    }

    /// `leaves` marks on `place` what the settle that runs leaves undone.
    fn left(&self, place: &PlaceId, leaves: impl FnOnce(&mut Entry)) {
        let mut memory = self.lock();
        let mut of_place = memory.places.values_mut();
        if let Some(entry) = of_place.find(|entry| entry.held.place.id == *place) {
            leaves(entry);
            entry.time = Time::Unknown;
        }
    }

    /// The settle of `place` that runs read that its round goes on, so the next
    /// entry of its store is what can move it.
    pub(crate) fn round_goes_on(&self, place: &PlaceId) {
        let mut memory = self.lock();
        let mut of_place = memory.places.values_mut();
        if let Some(entry) = of_place.find(|entry| entry.held.place.id == *place) {
            entry.round = Round::GoesOn;
            entry.time = Time::Unknown;
        }
    }

    /// A look begins at `now` by the host's clock and at `awake` by its waking
    /// one: how long the computer slept since the last look, 0 at the first.
    fn looks(&self, now: Seconds, awake: Seconds) -> Seconds {
        let was = self.lock().looked.replace((now, awake));
        was.map_or(0, |(was_now, was_awake)| {
            let passed = now.saturating_sub(was_now);
            passed.saturating_sub(awake.saturating_sub(was_awake))
        })
    }

    /// The standing subscription read the merge queue of `repositories`, or of
    /// none where it ended.
    fn hears(&self, hears: impl FnOnce(&mut BTreeSet<String>)) {
        let mut memory = self.lock();
        let was = memory.hears.clone();
        hears(&mut memory.hears);
        let moved: BTreeSet<String> = was.symmetric_difference(&memory.hears).cloned().collect();
        for entry in memory.places.values_mut() {
            if moved.contains(&entry.held.place.repository) {
                entry.time = Time::Unknown;
            }
        }
    }
}

impl Engine {
    /// Reads every place once, or, once that was done, each place that did
    /// not read then, and says each that newly does not. From then on
    /// [`Engine::known`] gives them from memory. Every write of a place keeps
    /// the memory as it leaves the place.
    pub(crate) fn know_every(&self) {
        let unread = self.store.know_every();
        for (place, why) in self.store.newly_unread(&unread) {
            self.log(&format!(
                "the place {place} cannot be read, and stands still: {why}"
            ));
        }
    }

    /// Every place's held state, from memory once every place was read, and
    /// read from the stores until then.
    pub(crate) fn known(&self) -> Vec<SharedState> {
        let known = self.store.wakes().every();
        known.unwrap_or_else(|| self.every_held())
    }

    /// The place that `is` holds of, as the stores hold it now. Memory says
    /// which it is, so no other place is read; only where memory holds none, as
    /// for a place launched a moment ago, is each place read.
    pub(crate) fn place_where(&self, is: impl Fn(&HeldState) -> bool) -> Option<SharedState> {
        let named = self.store.wakes().first(&is);
        let read = named.and_then(|id| self.store.read(&id));
        let held = read.map(|read| read.state).filter(|held| is(held));
        held.or_else(|| self.every_held().into_iter().find(|held| is(held)))
    }

    /// The place whose agent has `address` and whose work is not over, as the
    /// stores hold it now, for what tells that agent something. Memory alone
    /// says which it is once every place was read, so an address of no place,
    /// as a role's standing agent has, reads none. A place launched a moment
    /// ago has no agent to tell yet, and the messages' next wake finds it.
    pub(crate) fn place_at(&self, address: &str) -> Option<SharedState> {
        let at = |held: &HeldState| at_address(held, address);
        if self.store.wakes().unread().is_none() {
            return self.place_where(at);
        }
        let id = self.store.wakes().first(at)?;
        let held = self.store.read(&id)?.state;
        at(&held).then_some(held)
    }

    /// Whether memory holds a place whose agent has `address` and whose work is
    /// not over. One whose work ends wakes the messages again.
    pub(crate) fn known_at(&self, address: &str) -> bool {
        let at = |held: &HeldState| at_address(held, address);
        self.store.wakes().first(at).is_some()
    }

    /// Reads again each of `places`, whose events grew: a place by its id in
    /// the stores or by its path. None where what changed is not known, after
    /// which every place is read again.
    pub fn moved(&self, places: Option<&BTreeSet<String>>) {
        let Some(places) = places else {
            self.store.wakes().unknow();
            return self.know_every();
        };
        for place in places {
            self.store.read_named(place);
        }
    }

    /// The places that `changes` of their merge queue can move: those on a
    /// branch that moved whose submission is in flight, and the base places
    /// of such a branch, chosen from held state alone. The merge queue of each
    /// repository that `changes` holds whole is heard from now on, so a place
    /// whose submission is in flight there waits for its change. Where the
    /// branches of those base places stand is read before any of their settles
    /// begins, so the look finds what moved after it and nothing before.
    pub fn moved_by(&self, changes: &QueueChanges) -> Vec<PlaceId> {
        let whole = changes
            .0
            .iter()
            .filter(|(_, moved)| **moved == Moved::Whole);
        let read: Vec<String> = whole.map(|(repository, _)| repository.clone()).collect();
        // First, so a place that comes meanwhile is woken, and not only read.
        self.keep_refs(|held| changes.move_place(held));
        let every = self.known().into_iter();
        let moved = every
            .filter(|held| changes.move_place(held))
            .map(|held| held.place.id.clone())
            .collect();
        self.store.wakes().hears(|hears| hears.extend(read));
        moved
    }

    /// The base places whose branch or base moved with no word of their merge
    /// queue, as by a hand, each to be settled now: those that stand elsewhere
    /// than when flume host last read them. It reads the refs of each
    /// repository of a live base place once, as the host's copy holds
    /// them, opens no worktree and calls no remote. A place that no settle
    /// read yet has its own ring. A ref that did not read moves no place, is
    /// said once, and is compared with what was read before once it reads
    /// again; the other refs of its branch are compared meanwhile
    /// (a-settle-reads-only-the-places-where-something-is-pending,
    /// residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).
    pub(crate) fn moved_by_hand(&self) -> Vec<PlaceId> {
        self.keep_refs(|_| true)
    }

    /// Reads where the branches of the live base places stand that `of` holds
    /// of, and keeps it. It gives the
    /// places that stand elsewhere than was kept, or that nothing was kept of,
    /// but for those that no settle read yet. What could not be read is kept as
    /// it was, so the next look compares with it.
    fn keep_refs(&self, of: impl Fn(&HeldState) -> bool) -> Vec<PlaceId> {
        let mut asked: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        {
            let memory = self.store.wakes().lock();
            let held = memory.places.values().map(|entry| &entry.held);
            for held in held.filter(|held| live_base(held) && of(held)) {
                let place = &held.place;
                let branches = asked.entry(place.repository.clone()).or_default();
                branches.extend([place.branch.clone(), place.base.clone()]);
            }
        }
        // Out of the lock, as git is read.
        let mut read = RefsRead::new();
        for (repository, branches) in asked {
            let refs = self.history.refs_held(&repository, &branches);
            self.say_unread_refs(&repository, &refs);
            if let Ok(refs) = refs {
                read.insert(repository, refs);
            }
        }
        let mut moved = vec![];
        let mut memory = self.store.wakes().lock();
        for entry in memory.places.values_mut() {
            if !live_base(&entry.held) || !of(&entry.held) {
                continue;
            }
            let Some(stands) = stands_at(&read, &entry.held.place, entry.stood.as_ref()) else {
                continue;
            };
            if entry.stood.as_ref() != Some(&stands) && entry.settled.is_some() {
                moved.push(entry.held.place.id.clone());
            }
            entry.stood = Some(stands);
        }
        moved
    }

    /// Says each ref of `refs`, one read of `repository`, that did not read, or
    /// that the repository did not, once until it reads again: a move of it by a
    /// hand is not seen meanwhile.
    fn say_unread_refs(
        &self,
        repository: &str,
        refs: &Result<BTreeMap<String, BranchRefs>, String>,
    ) {
        let key = |branch: &str, name: &str| -> UnreadRef {
            (repository.into(), branch.into(), name.into())
        };
        let unread: BTreeMap<UnreadRef, &String> = match refs {
            Err(why) => BTreeMap::from([(key("", ""), why)]),
            Ok(refs) => refs
                .iter()
                .flat_map(|(branch, refs)| {
                    refs.iter().map(move |(name, read)| (branch, name, read))
                })
                .filter_map(|(branch, name, read)| Some((key(branch, name), read.as_ref().err()?)))
                .collect(),
        };
        let mut memory = self.store.wakes().lock();
        // What this read did not ask, or could not, stands as it was said.
        memory.refs_unread.retain(|said| {
            let asked = refs.as_ref().is_ok_and(|refs| {
                said.0 == repository && (said.1.is_empty() || refs.contains_key(&said.1))
            });
            !asked || unread.contains_key(said)
        });
        let new: Vec<(UnreadRef, &String)> = unread
            .into_iter()
            .filter(|(of, _)| memory.refs_unread.insert(of.clone()))
            .collect();
        drop(memory);
        for ((repository, _, name), why) in new {
            let what = match name.as_str() {
                "" => format!("the refs of {repository}"),
                name => format!("{name} of {repository}"),
            };
            self.log(&format!(
                "the look over the branches of the base places could not read {what}, and sees no move of it by a hand until it reads again: {why}"
            ));
        }
    }

    /// The merge queue of each repository not in `followed` is heard no more.
    pub(crate) fn hears_of(&self, followed: &BTreeSet<String>) {
        let wakes = self.store.wakes();
        wakes.hears(|hears| hears.retain(|repository| followed.contains(repository)));
    }

    /// No merge queue is heard until a subscription reads it again. Where the
    /// merge queue was `reached`, it may answer all the same, so each place
    /// that waits for one is settled each minute meanwhile, from
    /// [`READS_AGAIN`] after it was last heard or was reached again: the first
    /// reading of a subscription held again comes before, and settles them. A
    /// further end with no reading between puts that off no more. Where the
    /// merge queue was not reached, no settle could read it, so those
    /// places wait for its first reading once it is back
    /// (flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription,
    /// a-settle-reads-only-the-places-where-something-is-pending).
    ///
    /// True where the merge queue went away or is reached again, which the status
    /// of each place that waits for it says.
    pub fn hears_none(&self, reached: bool) -> bool {
        let now = self.host.now();
        let mut memory = self.store.wakes().lock();
        let heard = std::mem::take(&mut memory.hears);
        let was_away = memory.away.is_some();
        memory.away = (!reached).then(|| memory.away.unwrap_or(now));
        let Memory { places, back, .. } = &mut *memory;
        for entry in places.values_mut() {
            let repository = &entry.held.place.repository;
            let ended = heard.contains(repository);
            if ended || (was_away && reached) {
                back.insert(repository.clone(), now);
            }
            if ended || was_away == reached {
                entry.time = Time::Unknown;
            }
        }
        was_away == reached
    }

    /// Since when the merge queue cannot be reached; none where it is.
    pub(crate) fn merge_queue_away(&self) -> Option<Seconds> {
        self.store.wakes().lock().away
    }

    /// The settle of `place` that runs left something that no event tells of, so
    /// the place is settled again a minute after that settle began
    /// (a-settle-reads-only-the-places-where-something-is-pending).
    pub(crate) fn settles_again(&self, place: &PlaceId) {
        self.store.wakes().left(place, |entry| entry.owed = true);
    }

    /// The merge queue did not answer the settle of `place` that runs, so what
    /// began that settle is not served, and the place is settled again a minute
    /// after it, or once a merge queue that cannot be reached is back.
    pub(crate) fn queue_unread(&self, place: &PlaceId) {
        self.store.wakes().left(place, |entry| entry.unread = true);
    }

    /// The merge queue refused the forecast that the settle of `place` that runs
    /// asked, in `words`. It is asked again a minute after that settle, and
    /// after twice as long each time the same words come again, at most an hour:
    /// what lifts such a refusal, a branch that is there again among it, moves
    /// a branch, which the merge queue tells or a look finds.
    pub(crate) fn forecast_refused(&self, place: &PlaceId, words: &str) {
        self.store.wakes().left(place, |entry| {
            let same = entry.refusal.take().filter(|was| was.words == words);
            entry.refusal = Some(Refusal {
                words: words.to_string(),
                times: same.map_or(1, |was| was.times.saturating_add(1)),
                last: true,
            });
        });
    }

    /// No forecast of `place` is refused now, so the next refusal is its first.
    pub(crate) fn forecast_reads(&self, place: &PlaceId) {
        self.store.wakes().left(place, |entry| entry.refusal = None);
    }

    /// The files that move with each store of claims that a place's round waits
    /// in, as its claims profile names them. It reads held state alone.
    pub fn claim_files(&self) -> BTreeMap<ClaimsAt, Vec<PathBuf>> {
        let known = self.known();
        let stores: BTreeSet<ClaimsAt> = known.iter().filter_map(|held| claims_at(held)).collect();
        let named = stores.into_iter().filter_map(|at| {
            let files = self.resolver.claims(&at.0)?.files(&at.1);
            (!files.is_empty()).then_some((at, files))
        });
        named.collect()
    }

    /// The places that wait on a round in a store of claims that moved, each to
    /// be settled now. `claims` is how each store that flume host hears stands.
    /// One heard from now on moved too, since what came before is not known. A
    /// place whose store is in `claims` no more is settled each minute.
    pub fn claims_moved(&self, claims: BTreeMap<ClaimsAt, String>) -> Vec<PlaceId> {
        let mut memory = self.store.wakes().lock();
        let was = std::mem::replace(&mut memory.claims, claims);
        let Memory { places, claims, .. } = &mut *memory;
        let mut moved = vec![];
        for entry in places.values_mut() {
            let Some(at) = claims_at(&entry.held) else {
                continue;
            };
            let stands = claims.get(&at);
            if stands != was.get(&at) {
                entry.time = Time::Unknown;
                if stands.is_some() {
                    moved.push(entry.held.place.id.clone());
                }
            }
        }
        moved
    }

    /// What an agent of `place` said was taken in, so the place is to be
    /// settled now: its word writes no event that would say so
    /// (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it).
    pub fn word_taken(&self, place: &PlaceId) {
        self.store.wakes().lock().words.insert(place.clone());
    }

    /// The places whose agent's word was taken in since this was last asked,
    /// each to be settled now. One that a settle began on meanwhile was read.
    pub fn words_taken(&self) -> BTreeSet<PlaceId> {
        std::mem::take(&mut self.store.wakes().lock().words)
    }

    /// The memory with the time of each place that changed worked out, and the
    /// second that it was worked out at. Where none changed it reads nothing.
    fn reckoned(&self) -> (MutexGuard<'_, Memory>, Seconds) {
        let (wakes, now) = (self.store.wakes(), self.host.now());
        let unknown = |entry: &Entry| entry.time == Time::Unknown;
        let changed = wakes.lock().places.values().any(unknown);
        let owing = changed.then(|| self.owing());
        let mut memory = wakes.lock();
        if let Some(owing) = owing {
            memory.times(&owing, now);
        }
        (memory, now)
    }

    /// How long until the clock rings for the first place, or for a stage whose
    /// source may be asked again, none where nothing waits for a time.
    pub fn rings_in(&self) -> Option<Seconds> {
        let (memory, now) = self.reckoned();
        let first = memory.places.values().filter_map(Entry::at).min();
        let first = first.map(|at| at.saturating_sub(now));
        first
            .into_iter()
            .chain(self.unread_contexts.next(now))
            .min()
    }

    /// The places that the clock rings for now, whose time has come, the
    /// earliest first. It rings for none of them again within a minute, unless
    /// a settle of the place begins. Where a source that a stage waits on may
    /// be asked again, it wakes the seats, which start the stage.
    pub fn ring(&self) -> Vec<PlaceId> {
        let (mut memory, now) = self.reckoned();
        memory.seats |= self.unread_contexts.rings(now);
        let mut rung: Vec<(Seconds, PlaceId)> = vec![];
        for entry in memory.places.values_mut() {
            if let Some(at) = entry.at().filter(|at| *at <= now) {
                rung.push((at, entry.held.place.id.clone()));
                entry.rung = Some(now);
                entry.time = Time::Unknown;
            }
        }
        rung.sort();
        rung.into_iter().map(|(_, place)| place).collect()
    }

    /// Whether the seats wake: a start gave its room back or a stage came to
    /// wait for room since this was last asked, and a stage waits.
    pub fn seats_wake(&self) -> bool {
        let mut memory = self.store.wakes().lock();
        std::mem::take(&mut memory.seats) && memory.waits()
    }

    /// Whether a start gave its room back since this was last asked, which a
    /// launch that the host left on offer waits for.
    pub fn room_freed(&self) -> bool {
        std::mem::take(&mut self.store.wakes().lock().freed)
    }

    /// Whether the messages wake: a delivery was recorded, handed over or
    /// confirmed, a place ended or a minute passed since this was last asked.
    /// Each delivery that moved can move a place that waits on what it owes, so
    /// the places' times are worked out again then.
    pub fn messages_wake(&self) -> bool {
        let read = self.read_deliveries();
        let mut memory = self.store.wakes().lock();
        let moved = !memory.read.as_ref().is_some_and(|held| held.same(&read));
        if moved {
            memory.read = Some(read);
            for entry in memory.places.values_mut() {
                entry.time = Time::Unknown;
            }
        }
        std::mem::take(&mut memory.messages) || moved
    }

    /// Wakes the queues of the seats and of the messages, each minute, for what
    /// moves with no event: an account's reset, a bound of the host's, a
    /// process that ran the conversation a start would carry, and a notice
    /// that is due again.
    pub(crate) fn wake_the_hosts_queues(&self) {
        let mut memory = self.store.wakes().lock();
        memory.seats = true;
        memory.messages = true;
    }

    /// The places that this computer registers, from memory where every one
    /// was read into it. Or why its own store cannot be read.
    pub fn known_places(&self) -> Result<Vec<PlaceId>, String> {
        if self.knows_each() {
            let held = self.known().into_iter();
            return Ok(held.map(|held| held.place.id.clone()).collect());
        }
        self.place_ids()
    }

    /// The drives that the held places name, as [`Engine::known_places`] reads
    /// the places.
    pub fn known_drives(&self) -> BTreeSet<String> {
        if self.knows_each() {
            let held = self.known().into_iter();
            return held.map(|held| held.place.drive.clone()).collect();
        }
        self.held_drives()
    }

    /// Whether memory holds each place that this computer registers.
    fn knows_each(&self) -> bool {
        let unread = self.store.wakes().unread();
        unread.is_some_and(|unread| unread.is_empty())
    }

    /// Says each thing that moved a place and that nobody announced, as a fault
    /// of flume's own, naming the place and what was missed. It reads memory
    /// alone, and nothing before every place was read into it. A computer that
    /// slept since the last look is said in one line, and what came due while
    /// it slept is no fault. Each place's
    /// time is worked out again after it, so what it found is settled at once
    /// (residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).
    pub(crate) fn say_missed(&self) {
        let now = self.host.now();
        let slept = self.store.wakes().looks(now, self.host.awake());
        if slept >= SLEPT {
            self.log(&format!(
                "this computer slept for {slept} seconds since the last look over all places, and what came due meanwhile is settled now"
            ));
        }
        let read = {
            let memory = self.store.wakes().lock();
            memory.unread.as_ref().and(memory.read.clone())
        };
        let mut missed: Vec<(PlaceId, String)> = vec![];
        if let Some(read) = read {
            let owing = self.owing_of(&read);
            let found = self.store.wakes().lock().missed(&owing, now, slept);
            missed.extend(found.into_iter().map(|(place, what)| {
                let words = match what {
                    Missed::Ring => "its time came, and the clock did not ring for it",
                    Missed::Change => "something is pending on it, and nothing said so",
                };
                (place, words.to_string())
            }));
        }
        let exits = self
            .watches
            .never_told(now.saturating_sub(slept))
            .into_iter();
        missed.extend(exits.map(|(place, start)| {
            let words = format!("the watch on {start} heard its agent's exit, and told nobody");
            (place, words)
        }));
        for (place, words) in missed {
            self.log(&format!(
                "a fault of flume's own, found by the look over all places: nobody announced a move of {place}: {words}"
            ));
        }
    }

    /// Works out every place's time again, as the host's deliveries stand now:
    /// one that expired moves a tidied place with no event.
    pub(crate) fn times_again(&self) {
        for entry in self.store.wakes().lock().places.values_mut() {
            entry.time = Time::Unknown;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_changes_of_a_repository_name_its_branches_until_one_is_not_known() {
        let mut changes = QueueChanges::default();
        assert!(changes.is_empty());
        changes.branch("/one", "main");
        assert!(changes.holds("/one", "main"));
        assert!(!changes.holds("/one", "bolt/a"));
        assert!(!changes.holds("/two", "main"));
        let mut more = QueueChanges::default();
        more.branch("/one", "bolt/a");
        more.whole("/two");
        changes.extend(more);
        assert!(changes.holds("/one", "bolt/a") && changes.holds("/two", "main"));
        changes.whole("/one");
        changes.branch("/one", "main");
        assert!(changes.holds("/one", "bolt/b"), "the whole stands");
    }

    /// A forecast refused in the same words waits twice as long each time, and
    /// an hour at most.
    #[test]
    fn a_refused_forecast_waits_longer_each_time_and_an_hour_at_most() {
        let waits = |times| {
            let words = "no branch train/one to forecast".into();
            let last = true;
            Refusal { words, times, last }.wait() / 60
        };
        let each = [1, 2, 3, 4, 5, 6, 7, 8, u32::MAX].map(waits);
        assert_eq!(each, [1, 2, 4, 8, 16, 32, 60, 60, 60]);
    }

    /// Counts, over a computer's own places, what each event wakes. It reads
    /// the held states in the folder that `FLUME_PLACES` names, a copy of the
    /// `places/*.json` of flume's state folder, writes nothing and says no
    /// name. `FLUME_PLACES=<copy> cargo test -p flume-core --lib
    /// what_each_event_wakes_among_real_places -- --ignored --nocapture`.
    #[test]
    #[ignore = "it reads a copy of a computer's own places, which FLUME_PLACES names"]
    fn what_each_event_wakes_among_real_places() {
        use flume_seams::{Exit, Observation};
        let folder = std::env::var("FLUME_PLACES").expect("FLUME_PLACES names the copy");
        let (mut every, mut unread) = (vec![], 0);
        for file in std::fs::read_dir(folder).expect("the copy") {
            let path = file.expect("a file of it").path();
            if path.extension().is_none_or(|of| of != "json") {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("a document");
            let mut document: serde_json::Value = serde_json::from_str(&text).expect("its JSON");
            match serde_json::from_value::<HeldState>(document["state"].take()) {
                Ok(held) => every.push(SharedState::from(held)),
                Err(_) => unread += 1,
            }
        }
        assert!(!every.is_empty(), "no document reads");
        let owing = Owing::default();
        // Past each time that any place waits for, so none comes in the count.
        let begun: Seconds = 4_000_000_000;
        let wakes = Wakes::default();
        for held in &every {
            wakes.keeps(&held.place.id.0, held);
        }
        wakes.know(BTreeSet::new());
        wakes.hears(|hears| hears.extend(every.iter().map(|held| held.place.repository.clone())));
        // The places that the clock rings for at `now`, each then settled.
        let settled = |now: Seconds| -> Vec<PlaceId> {
            let mut memory = wakes.lock();
            memory.times(&owing, now);
            let due = memory.places.values();
            let due = due.filter(|entry| entry.at().is_some_and(|at| at <= now));
            let due: Vec<PlaceId> = due.map(|entry| entry.held.place.id.clone()).collect();
            drop(memory);
            for id in &due {
                wakes.settles(id, now);
            }
            due
        };
        for held in &every {
            wakes.settles(&held.place.id, begun);
        }
        let of = |id: &PlaceId| every.iter().find(|held| held.place.id == *id);
        let at_work = |held: &SharedState| held.phase == Phase::Live && !holding(held).is_empty();
        let count =
            |is: &dyn Fn(&SharedState) -> bool| every.iter().filter(|held| is(held)).count();
        println!(
            "places {}, unread {unread}, live {}, base {}, agents at work {}, waiting for room {}",
            every.len(),
            count(&|held| held.phase == Phase::Live),
            count(&|held| live_base(held)),
            count(&at_work),
            count(&|held| !waiting(held).is_empty()),
        );
        let old = count(&|held| {
            let base = live_base(held).then(|| BaseRead::of(held, every.iter()));
            pending(held, &owing, begun, base.as_ref(), false).is_some()
        });
        println!("a settle of each place with something pending: {old}");

        let minute = settled(begun + AGAIN);
        let idle = minute.iter().filter_map(of).filter(|held| !at_work(held));
        let mut why: BTreeMap<String, usize> = BTreeMap::new();
        for held in idle {
            let base = live_base(held).then(|| BaseRead::of(held, every.iter()));
            let reason = pending(held, &owing, begun, base.as_ref(), true);
            *why.entry(format!("{reason:?}")).or_default() += 1;
        }
        println!(
            "a minute with no event: {} settle, of them with no agent at work {why:?}",
            minute.len()
        );

        let now = begun + AGAIN + 1;
        assert_eq!(settled(now), vec![], "nothing more comes in that minute");
        if let Some(held) = every.iter().find(|held| at_work(held)) {
            let mut ended = HeldState::clone(held);
            for start in ended.stages.iter_mut().filter_map(|at| at.start.as_mut()) {
                if let Some(observed) = start.observed.as_mut() {
                    observed.observation = Observation::Exited {
                        exit: Exit::Code { code: 0 },
                    };
                }
            }
            wakes.keeps(&held.place.id.0, &ended.into());
            wakes.settles(&held.place.id, now);
            let others = settled(now);
            println!("one agent's end: its place, and {} others", others.len());
            assert_eq!(others, vec![], "the end wakes its own place alone");
            let memory = wakes.lock();
            println!(
                "its seat: the seats wake {}, a stage waits {}",
                memory.seats,
                memory.waits()
            );
        }

        let mut branches: BTreeMap<(&str, &str), usize> = BTreeMap::new();
        for held in every.iter().filter(|held| moved_by_its_merge_queue(held)) {
            let place = &held.place;
            *branches
                .entry((&place.repository, &place.base))
                .or_default() += 1;
        }
        let mut most = 0;
        for (repository, branch) in branches.keys() {
            let mut changes = QueueChanges::default();
            changes.branch(repository, branch);
            let moved: Vec<_> = every
                .iter()
                .filter(|held| changes.move_place(held))
                .collect();
            let on = |held: &&SharedState| {
                let place = &held.place;
                place.repository == *repository
                    && (place.base == *branch || place.branch == *branch)
            };
            assert!(moved.iter().all(on), "a place off the branch moves");
            most = most.max(moved.len());
        }
        println!(
            "one decided branch: at most {most} settle, over {} branches",
            branches.len()
        );
    }
}
