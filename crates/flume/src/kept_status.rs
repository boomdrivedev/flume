//! The status that flume host keeps, in parts, and what says which of them
//! changed (flume-host-answers-status-from-the-status-it-keeps).
//!
//! flume host keeps one part for each place, one for each repository that a
//! subscription or an ask names, and one for the host. Each change says what
//! it changed ([`Named`]), and [`Changes`] numbers it. An ask is answered
//! from the parts. It waits only for a read of those that a change before it
//! named, and the asks that wait with it share that read
//! (one-read-in-flight). The host's part is read with each such read, from
//! the places' parts. Where it shows that an agent of another place started
//! or ended, that place is read too.
//!
//! An ask of one place reads every fact of that place alone. Of each other
//! place that a change named, it reads the held state and the agents, which
//! the host's part shows, and the rest stays due: the next ask that shows that
//! place reads it.
//!
//! flume host reads every part at its start, and again with the first pass of
//! its watch that begins a minute or more after the last such read began. Of
//! a place at rest, whose work is delivered or over, such a read takes the
//! held state and the agents alone, and the next ask that shows the place
//! reads its branch and its tree. So a place that nobody asks for costs no
//! read of git, and a change that nobody told of shows within the minute
//! (residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).
//! That read runs beside the asks' reads. No ask waits for it, and it takes
//! the place of no part that was read after it began
//! (a-read-holds-each-change-before-its-ask-and-waits-for-no-pass).

use crate::profiles::store::state_dir::{folder_name, HOST_FOLDER, PLACES};
use crate::served::Asked;
use flume_core::{
    Answer, Form, HeldStates, PartsAsked, PlacePart, PlacesAsked, Remembered, RepositoryAsked,
    StatusParts,
};
use flume_seams::PlaceId;
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::sync::watch;
use tokio::time::Instant;
use tokio_util::sync::CancellationToken;

/// What a change changed. It has no default, so whatever tells of a change
/// chooses.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Named {
    /// One place: by its id in flume's store, by its path, or by the name of
    /// its own folder in flume's state folder. No name of one kind reads as
    /// one of another.
    Place(String),
    /// A repository, by its folder: a change was heard in its merge queue.
    /// It names each place there that its merge queue can move too.
    Repository(String),
    /// The host, and no place.
    Host,
    /// Every part: what changed is not known.
    Everything,
}

impl Named {
    /// The parts that events name whose places are `places`: the place of
    /// each, and the host for one of none.
    pub fn of_each<'a>(places: impl Iterator<Item = Option<&'a str>>) -> BTreeSet<Named> {
        places
            .map(|place| place.map_or(Named::Host, |id| Named::Place(id.to_string())))
            .collect()
    }

    /// What a change of `path` names, a path within flume's state folder
    /// given from that folder: the place whose folder holds it, and the host
    /// for any other.
    pub(crate) fn of_path(path: &Path) -> Named {
        let mut parts = path.components().map(|part| part.as_os_str());
        match (parts.next(), parts.next()) {
            (Some(places), Some(folder)) if places == PLACES && folder != HOST_FOLDER => {
                Named::Place(folder.to_string_lossy().into_owned())
            }
            _ => Named::Host,
        }
    }
}

/// The changes that flume host makes or hears of. Each is numbered, and says
/// which parts of status it changed. A clone tells the same ones.
#[derive(Clone)]
pub struct Changes(Arc<Told>);

struct Told {
    numbers: Mutex<Numbers>,
    /// Moved by each change that is told, whatever it names.
    changed: watch::Sender<u64>,
    /// When the newest pass of the watch began, and how long after one read
    /// of every part the next is due.
    pass: watch::Sender<Option<(Instant, Duration)>>,
}

#[derive(Default)]
struct Numbers {
    newest: u64,
    /// The newest change that named each part.
    named: BTreeMap<Named, u64>,
    /// What the changes since [`Changes::taken`] last gave them named.
    untaken: BTreeSet<Named>,
}

impl std::fmt::Debug for Changes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Changes up to {}", self.newest())
    }
}

impl Default for Changes {
    fn default() -> Changes {
        Changes(Arc::new(Told {
            numbers: Mutex::default(),
            changed: watch::Sender::new(0),
            pass: watch::Sender::new(None),
        }))
    }
}

impl Changes {
    /// Tells of one change, of what `named` gives. Whoever follows the
    /// changes hears it. A change is told once it stands and before its asker
    /// is answered, so an ask that follows finds the word.
    pub fn tell(&self, named: impl IntoIterator<Item = Named>) {
        self.note(named);
        let changed = &self.0.changed;
        changed.send_modify(|moves| *moves = moves.wrapping_add(1));
    }

    /// Numbers one change of what `named` gives, with no word of it to those
    /// who follow the changes.
    fn note(&self, named: impl IntoIterator<Item = Named>) {
        let mut numbers = held(&self.0.numbers);
        numbers.newest += 1;
        let newest = numbers.newest;
        for part in named {
            numbers.untaken.insert(part.clone());
            numbers.named.insert(part, newest);
        }
    }

    /// A memory of the places and of the computer's own documents that tells
    /// of each change of what it holds.
    pub fn memory(&self) -> HeldStates {
        let told = self.clone();
        HeldStates::telling(move |of| {
            told.tell([match of {
                Remembered::Place(id) => Named::Place(id.to_string()),
                Remembered::Host => Named::Host,
            }]);
        })
    }

    /// Moves at each change that is told.
    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.0.changed.subscribe()
    }

    /// A pass of the watch begins, and every part is due to be read again
    /// where the last read of them all began `every` or more before it.
    pub fn pass(&self, every: Duration) {
        self.0.pass.send_replace(Some((Instant::now(), every)));
    }

    /// The number of a read that begins now, past that of each change that it
    /// holds and of each read that began before it.
    fn begin(&self) -> u64 {
        let mut numbers = held(&self.0.numbers);
        numbers.newest += 1;
        numbers.newest
    }

    /// What the changes named since this was last asked. flume host's watch
    /// alone asks, to wake the places that they moved.
    pub(crate) fn taken(&self) -> BTreeSet<Named> {
        std::mem::take(&mut held(&self.0.numbers).untaken)
    }

    /// The number that [`Changes::since`] gives the changes after now by.
    pub fn mark(&self) -> u64 {
        self.newest()
    }

    /// The number of the newest change or read.
    fn newest(&self) -> u64 {
        held(&self.0.numbers).newest
    }

    /// What the changes past `number` named.
    pub fn since(&self, number: u64) -> BTreeSet<Named> {
        let numbers = held(&self.0.numbers);
        let named = numbers.named.iter().filter(|(_, at)| **at > number);
        named.map(|(part, _)| part.clone()).collect()
    }

    /// Forgets what the changes up to `number` named, which every part that
    /// is kept holds.
    fn forget(&self, number: u64) {
        held(&self.0.numbers).named.retain(|_, at| *at > number);
    }
}

/// The stamp of the held state: one sum for each place's folder, by its name,
/// and one for the rest of flume's state folder. A write there changes the
/// sum of its folder alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stamp {
    pub(crate) folders: BTreeMap<String, u64>,
    pub(crate) rest: u64,
}

impl Stamp {
    /// The stamp of the state folder `state`. It adds up a hash of each entry
    /// that [`counts`], outside flume's stores. The hash holds the entry's
    /// path, and a file's length and time of change. A command writes the
    /// held state itself, and the watch of the folder hears that write only
    /// after the command's next ask can arrive.
    pub fn of(state: &Path) -> Stamp {
        let mut stamp = Stamp::default();
        for (path, meta) in entries(state) {
            let name = path.file_name().unwrap_or_default();
            if name == crate::profiles::DRIVE_STORES {
                continue;
            }
            if name != PLACES || !meta.is_dir() {
                add(&path, &meta, &mut stamp.rest);
                continue;
            }
            for (path, meta) in entries(&path) {
                let folder = path.file_name().unwrap_or_default().to_string_lossy();
                if folder == HOST_FOLDER {
                    add(&path, &meta, &mut stamp.rest);
                } else {
                    let sum = stamp.folders.entry(folder.into_owned()).or_default();
                    add(&path, &meta, sum);
                }
            }
        }
        stamp
    }

    /// The stamp with `files` too, the host's two settings files, which lie
    /// outside the state folder and which the host's part is read from: so
    /// an ask after either is written says how it stands.
    pub fn with_settings(mut self, files: &[PathBuf]) -> Stamp {
        for file in files {
            if let Ok(meta) = std::fs::metadata(file) {
                add(file, &meta, &mut self.rest);
            }
        }
        self
    }

    /// What moved between the stamp `before` and this one.
    pub fn moved(&self, before: &Stamp) -> BTreeSet<Named> {
        let folders = self.folders.keys().chain(before.folders.keys());
        let mut moved: BTreeSet<Named> = folders
            .filter(|folder| self.folders.get(*folder) != before.folders.get(*folder))
            .map(|folder| Named::Place(folder.clone()))
            .collect();
        if self.rest != before.rest {
            moved.insert(Named::Host);
        }
        moved
    }
}

/// Whether a change to the entry `name` in flume's state folder changes
/// status. flume's log and the locks change nothing that status reads.
pub(crate) fn counts(name: &str) -> bool {
    name != "flume.log" && !name.ends_with(".lock")
}

/// Each entry of `dir` that [`counts`], with what the folder says of it.
fn entries(dir: &Path) -> Vec<(PathBuf, std::fs::Metadata)> {
    let entries = std::fs::read_dir(dir).into_iter().flatten().flatten();
    entries
        .filter(|entry| counts(&entry.file_name().to_string_lossy()))
        .filter_map(|entry| Some((entry.path(), entry.metadata().ok()?)))
        .collect()
}

/// Adds the hash of the entry at `path`, and of each entry within it, to
/// `sum`.
fn add(path: &Path, meta: &std::fs::Metadata, sum: &mut u64) {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::hash::DefaultHasher::new();
    path.hash(&mut hasher);
    if meta.is_dir() {
        for (path, meta) in entries(path) {
            add(&path, &meta, sum);
        }
    } else {
        (meta.len(), meta.modified().ok()).hash(&mut hasher);
    }
    *sum = sum.wrapping_add(hasher.finish());
}

/// The folders of the places in flume's state folder `state` in which a
/// message of a hook or of a run's wrapper stands. It reads the names in
/// those folders and no place.
pub(crate) fn messages_stand(state: &Path) -> BTreeSet<PathBuf> {
    let folders = std::fs::read_dir(state.join(PLACES)).into_iter().flatten();
    folders
        .flatten()
        .map(|folder| folder.path())
        .filter(|folder| crate::messages::stand(folder))
        .collect()
}

/// How flume host reads the parts of its status.
pub trait Reads: Send + Sync + 'static {
    /// Takes in each message that stands in the folder of `place`, or in any
    /// place's, before an ask is answered
    /// (each-command-of-flume-asks-flume-host).
    fn take_in(&self, place: Option<&str>) -> impl Future<Output = ()> + Send;
    /// `kept` with each part that `asked` names read again, or the words that
    /// say why nothing was read.
    fn read_parts(
        &self,
        kept: StatusParts,
        asked: PartsAsked,
    ) -> impl Future<Output = Result<StatusParts, String>> + Send;
    /// The answer to `asked` from `parts`.
    fn put_together(&self, parts: StatusParts, asked: Asked)
        -> impl Future<Output = Answer> + Send;
    /// The stamp of the held state as it stands now.
    fn stamp(&self) -> impl Future<Output = Stamp> + Send;
}

/// The keeper of flume host's status.
pub struct Keeper {
    changes: Changes,
    kept: Mutex<Kept>,
    /// Held by the one read that the asks wait for, and while the parts of a
    /// read of every part are taken.
    turn: tokio::sync::Mutex<()>,
    /// The stamp that began last of those taken, with its number.
    stamp: Mutex<Option<(u64, Stamp)>>,
    /// Each repository that has a part, or is to have one.
    named: Mutex<BTreeMap<String, Follows>>,
    /// Moved by each read of every part that ended.
    rounds: watch::Sender<u64>,
}

/// The parts, and what is known of when they were read.
#[derive(Default)]
struct Kept {
    parts: StatusParts,
    /// The number of the read that each place's part is of, by the place's
    /// id. A place that a read found no more has a number and no part.
    places: BTreeMap<String, u64>,
    repositories: BTreeMap<String, u64>,
    /// The parts hold each change up to this number; none before the first
    /// read of every part.
    holds: Option<u64>,
    /// When the last read of every part began.
    whole: Option<Instant>,
    /// The answer to each form of ask, put together from the parts as they
    /// stand, and when.
    answers: BTreeMap<Asked, (Answer, Instant)>,
}

/// Who names a repository.
#[derive(Default)]
struct Follows {
    subscriptions: usize,
    /// Whether an ask named it since the last read of every part began.
    asked: bool,
}

/// Who has the parts read.
enum Reader {
    /// The minute's round, or the read at the start: nobody asked.
    Round,
    /// An ask of the one place, or of every place for none.
    Ask(Option<PlaceId>),
}

/// A subscription's names of repositories, let go of once dropped.
pub struct Following<'a>(&'a Keeper, Vec<String>);

impl Drop for Following<'_> {
    fn drop(&mut self) {
        let mut named = held(&self.0.named);
        for repository in &self.1 {
            if let Some(follows) = named.get_mut(repository) {
                follows.subscriptions -= 1;
            }
        }
    }
}

impl Kept {
    /// The answer to `asked`, where it stands put together, with its ages as
    /// they are now.
    fn answer(&self, asked: &Asked) -> Option<Answer> {
        let (answer, at) = self.answers.get(asked)?;
        Some(answer.clone().aged(at.elapsed().as_secs()))
    }

    /// What a read of the parts that `moved` names reads, with each of
    /// `repositories` that has no part: every part where none was read yet.
    /// The host's part is read with each. For an ask of one place, each other
    /// place is read for the host's part alone. For a round, what an earlier
    /// read left of a place stays left.
    fn asks(
        &self,
        moved: &BTreeSet<Named>,
        repositories: &BTreeSet<String>,
        reader: Reader,
    ) -> PartsAsked {
        let round = matches!(reader, Reader::Round);
        if self.holds.is_none() || moved.contains(&Named::Everything) {
            return PartsAsked {
                host: true,
                round,
                ..every(repositories)
            };
        }
        let mut asked = places_named(&self.parts, moved);
        // One that no part is kept of, by its id: a new place, or one that
        // this computer registers no more.
        asked.extend(moved.iter().filter_map(|named| match named {
            Named::Place(id) if !id.contains(['/', '%']) => Some(id.clone()),
            _ => None,
        }));
        let repositories = repositories.iter().filter_map(|repository| {
            let asked = if !self.parts.repositories.contains_key(repository) {
                RepositoryAsked::Whole
            } else if moved.contains(&Named::Repository(repository.clone())) {
                RepositoryAsked::Heard
            } else {
                return None;
            };
            Some((repository.clone(), asked))
        });
        // What an earlier read left of a place is read with the ask that
        // shows it.
        let only = match reader {
            Reader::Round => None,
            Reader::Ask(only) => {
                asked.extend(self.parts.due(only.as_ref()).cloned());
                only
            }
        };
        PartsAsked {
            places: PlacesAsked::These(asked),
            only,
            repositories: repositories.collect(),
            host: true,
            round,
        }
    }

    /// Takes `parts`, which the read numbered `began` gave of what `asked`
    /// names, over the parts as they stood when it began.
    fn take(&mut self, parts: StatusParts, asked: &PartsAsked, began: u64) {
        let ids = self.parts.places.keys().chain(parts.places.keys());
        let moved: Vec<String> = ids
            .filter(|id| {
                let (was, is) = (self.parts.places.get(*id), parts.places.get(*id));
                !matches!((was, is), (Some(was), Some(is)) if Arc::ptr_eq(was, is))
            })
            .cloned()
            .collect();
        let named = match &asked.places {
            PlacesAsked::Every => BTreeSet::new(),
            PlacesAsked::These(ids) => ids.clone(),
        };
        let read = moved.into_iter().chain(named);
        self.places.extend(read.map(|id| (id, began)));
        let read = asked.repositories.keys();
        self.repositories
            .extend(read.map(|repository| (repository.clone(), began)));
        self.parts = parts;
        self.holds = Some(began);
        self.answers.clear();
    }

    /// Takes each of `parts`, which a read of every part numbered `began`
    /// gave, where the kept one's read began earlier. Of the repositories,
    /// those not in `named` have no part from here on.
    fn take_every(&mut self, parts: StatusParts, began: u64, named: &BTreeSet<String>) {
        let later = |read: &BTreeMap<String, u64>, of: &str| {
            read.get(of).is_some_and(|number| *number > began)
        };
        let StatusParts {
            mut places,
            mut repositories,
            ..
        } = parts;
        places.retain(|id, _| !later(&self.places, id));
        let kept = std::mem::take(&mut self.parts.places).into_iter();
        places.extend(kept.filter(|(id, _)| later(&self.places, id)));
        repositories.retain(|of, _| !later(&self.repositories, of));
        let kept = std::mem::take(&mut self.parts.repositories).into_iter();
        repositories.extend(kept.filter(|(of, _)| later(&self.repositories, of)));
        repositories.retain(|of, _| named.contains(of));
        self.places.retain(|_, number| *number > began);
        self.repositories.retain(|_, number| *number > began);
        for id in places.keys() {
            self.places.entry(id.clone()).or_insert(began);
        }
        for of in repositories.keys() {
            self.repositories.entry(of.clone()).or_insert(began);
        }
        self.parts.places = places;
        self.parts.repositories = repositories;
        self.holds = self.holds.max(Some(began));
        self.answers.clear();
    }
}

/// A round's read of every place, and of each of `repositories` whole.
fn every(repositories: &BTreeSet<String>) -> PartsAsked {
    let repositories = repositories.iter().cloned();
    PartsAsked {
        places: PlacesAsked::Every,
        only: None,
        repositories: repositories
            .map(|repository| (repository, RepositoryAsked::Whole))
            .collect(),
        host: false,
        round: true,
    }
}

/// The places of `parts` that `moved` names, by their ids.
pub(crate) fn places_named(parts: &StatusParts, moved: &BTreeSet<Named>) -> BTreeSet<String> {
    let places = parts.places.iter();
    places
        .filter(|(id, part)| names(moved, id, part))
        .map(|(id, _)| id.clone())
        .collect()
}

/// Whether `moved` names the place `id`, whose part is `part`.
fn names(moved: &BTreeSet<Named>, id: &str, part: &PlacePart) -> bool {
    let named = |name: &str| moved.contains(&Named::Place(name.to_string()));
    let by_its_queue = || {
        part.moved_by_its_merge_queue()
            && part
                .repository()
                .is_some_and(|of| moved.contains(&Named::Repository(of.to_string())))
    };
    let by_path = |place: &PlaceId| named(&place.0) || named(&folder_name(place));
    named(id) || part.place().is_some_and(by_path) || by_its_queue()
}

/// The refusal of `asked`, where it asks what no status gives.
pub(crate) fn refused(asked: &Asked) -> Option<Answer> {
    (asked.line && !asked.repositories.is_empty()).then(|| {
        Answer::refused("a status of lines names no repository: ask the repositories without line")
    })
}

impl Keeper {
    /// The keeper of a status whose changes `changes` tells of, with nothing
    /// read yet.
    pub fn new(changes: Changes) -> Keeper {
        Keeper {
            changes,
            kept: Mutex::default(),
            turn: tokio::sync::Mutex::default(),
            stamp: Mutex::default(),
            named: Mutex::default(),
            rounds: watch::Sender::new(0),
        }
    }

    /// Moves after each read of every part.
    pub fn rounds(&self) -> watch::Receiver<u64> {
        self.rounds.subscribe()
    }

    /// Keeps a part of each of `repositories` until what this gives is
    /// dropped.
    pub fn follow(&self, repositories: &[String]) -> Following<'_> {
        let mut named = held(&self.named);
        for repository in repositories {
            named.entry(repository.clone()).or_default().subscriptions += 1;
        }
        Following(self, repositories.to_vec())
    }

    /// The status that `asked` names. It holds each change that was told
    /// before this ask, and each write to the held state before it. Where the
    /// parts do not hold one of them, the ask waits its turn for one read of
    /// the parts that the changes named by then, and the asks that wait with
    /// it take that read's parts.
    pub async fn status<R: Reads>(&self, reads: &R, asked: &Asked) -> Answer {
        if let Some(refused) = refused(asked) {
            return refused;
        }
        for repository in &asked.repositories {
            let mut named = held(&self.named);
            named.entry(repository.clone()).or_default().asked = true;
        }
        let arrived = self.stamped(reads).await;
        if let Some(answer) = self.served(asked, arrived) {
            return answer;
        }
        let _turn = self.turn.lock().await;
        if let Some(answer) = self.served(asked, arrived) {
            return answer;
        }
        if !self.serves(asked, arrived) {
            let only = asked.place.as_deref().map(PlaceId::new);
            if let Err(words) = self.read(reads, Reader::Ask(only)).await {
                return Answer::refused(words);
            }
        }
        let parts = held(&self.kept).parts.clone();
        let answer = reads.put_together(parts, asked.clone()).await;
        let kept = (answer.clone(), Instant::now());
        held(&self.kept).answers.insert(asked.clone(), kept);
        answer
    }

    /// Whether the parts serve an ask of `asked` that came at the number
    /// `arrived`: each repository that it names has one, no place that it shows
    /// is due to be read, and they hold each change before it.
    fn serves(&self, asked: &Asked, arrived: u64) -> bool {
        let kept = held(&self.kept);
        let repositories = &kept.parts.repositories;
        let mut named = asked.repositories.iter();
        let only = asked.place.as_deref().map(PlaceId::new);
        named.all(|repository| repositories.contains_key(repository))
            && kept.parts.due(only.as_ref()).next().is_none()
            && kept
                .holds
                .is_some_and(|holds| holds >= arrived || self.changes.since(holds).is_empty())
    }

    fn served(&self, asked: &Asked, arrived: u64) -> Option<Answer> {
        self.serves(asked, arrived)
            .then(|| held(&self.kept).answer(asked))
            .flatten()
    }

    /// Takes the stamp of the held state, numbers what moved since the last
    /// one as a change, and gives the number of this moment.
    async fn stamped<R: Reads>(&self, reads: &R) -> u64 {
        let began = self.changes.begin();
        let stamp = reads.stamp().await;
        let mut last = held(&self.stamp);
        // One that began later holds each write that this one does.
        if last.as_ref().is_none_or(|(number, _)| *number < began) {
            let moved = last.as_ref().map(|(_, before)| stamp.moved(before));
            if let Some(moved) = moved.filter(|moved| !moved.is_empty()) {
                self.changes.note(moved);
            }
            *last = Some((began, stamp));
        }
        self.changes.newest()
    }

    /// One read of the parts that the changes named since the last one, under
    /// the turn that its caller holds, for `reader`.
    async fn read<R: Reads>(&self, reads: &R, reader: Reader) -> Result<(), String> {
        let named = held(&self.named).keys().cloned().collect();
        let began = self.changes.begin();
        let (parts, asked) = {
            let mut kept = held(&self.kept);
            if kept.holds.is_none() {
                kept.whole = Some(Instant::now());
            }
            let moved = self.changes.since(kept.holds.unwrap_or_default());
            (kept.parts.clone(), kept.asks(&moved, &named, reader))
        };
        let parts = reads.read_parts(parts, asked.clone()).await?;
        held(&self.kept).take(parts, &asked, began);
        self.changes.forget(began);
        Ok(())
    }

    /// Reads every part at once, and again with each pass of the watch that
    /// begins as long after the last such read began as the pass says, until
    /// `stop`.
    pub async fn rounds_until<R: Reads>(&self, reads: &R, stop: &CancellationToken) {
        let mut passes = self.changes.0.pass.subscribe();
        let reading = async {
            self.first(reads).await;
            loop {
                let pass = *passes.borrow_and_update();
                let whole = held(&self.kept).whole;
                let due = pass.is_some_and(|(at, every)| {
                    whole.is_none_or(|whole| at.saturating_duration_since(whole) >= every)
                });
                if due {
                    self.round(reads).await;
                }
                if passes.changed().await.is_err() {
                    return;
                }
            }
        };
        tokio::select! {
            _ = stop.cancelled() => {}
            () = reading => {}
        }
    }

    /// The first read of every part, unless an ask had them read. The asks
    /// that come meanwhile wait for it.
    async fn first<R: Reads>(&self, reads: &R) {
        let _turn = self.turn.lock().await;
        if held(&self.kept).holds.is_none() {
            self.stamped(reads).await;
            // An ask reads again and says why where this could not.
            let _ = self.read(reads, Reader::Round).await;
        }
    }

    /// One read of every part, beside those that the asks wait for. It holds
    /// their turn only to take what it read, with the parts that changes
    /// named meanwhile and the host's part read from them all.
    async fn round<R: Reads>(&self, reads: &R) {
        let named: BTreeSet<String> = {
            let mut named = held(&self.named);
            named.retain(|_, follows| follows.subscriptions > 0 || follows.asked);
            for follows in named.values_mut() {
                follows.asked = false;
            }
            named.keys().cloned().collect()
        };
        self.stamped(reads).await;
        let began = self.changes.begin();
        held(&self.kept).whole = Some(Instant::now());
        // Where nothing was read, the parts stand, and each ask that a
        // change makes read says why.
        let read = reads.read_parts(StatusParts::default(), every(&named));
        let Ok(parts) = read.await else {
            return;
        };
        {
            let _turn = self.turn.lock().await;
            let named = held(&self.named).keys().cloned().collect();
            held(&self.kept).take_every(parts, began, &named);
            let _ = self.read(reads, Reader::Round).await;
        }
        self.rounds
            .send_modify(|rounds| *rounds = rounds.wrapping_add(1));
    }
}

/// `asked` as the core names a form of ask.
pub(crate) fn form(asked: &Asked) -> Form {
    Form {
        place: asked.place.as_deref().map(PlaceId::new),
        line: asked.line,
        repositories: asked.repositories.clone(),
    }
}

/// What `lock` holds, even where a thread panicked while it held the lock.
fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::commands::Build;
    use crate::resident::Opened;
    use crate::served::CoreReads;
    use flume_conformance::engine::world::{kind, launch, launched, stage, World, REPOSITORY};
    use flume_core::{CopiesStatus, PlaceStatus, RepositoryStatus, Retry};
    use flume_fakes::Plan;
    use flume_seams::{
        Binding, BindingHeld, CopiesRead, Deliverable, Exit, HeldFrom, Holds, Host as _, Launch,
        Phase, RemoteCopy, Revision, StageState,
    };
    use tokio::sync::Notify;
    use weir_resident::kit::{self, Setup};
    use weir_resident::tasks::Tasks;

    /// Another repository than the world's own.
    pub(crate) const NAMED: &str = "/named";

    /// flume host's reads over the world's cores, which keep what each was
    /// asked, and hold the next read of every part where the test says.
    pub(crate) struct Counting {
        core: CoreReads,
        asked: Mutex<Vec<PartsAsked>>,
        /// Notified once that read has read, and what lets it go.
        hold: Mutex<Option<(Arc<Notify>, Arc<Notify>)>>,
    }

    impl Counting {
        pub(crate) fn over(world: &Arc<World>, changes: &Changes, tasks: &Tasks) -> Counting {
            let (store, _) = tokio::sync::mpsc::unbounded_channel();
            let opened = Arc::new(Opened::telling(changes.clone()));
            let cores = world.clone();
            let build: Build = Arc::new(move || Ok(cores.engine()));
            Counting {
                core: CoreReads::with_store(build, tasks.clone(), store, opened),
                asked: Mutex::default(),
                hold: Mutex::default(),
            }
        }

        /// How many reads read every part.
        pub(crate) fn of_every_part(&self) -> usize {
            let asked = held(&self.asked);
            let every = asked.iter().filter(|of| of.places == PlacesAsked::Every);
            every.count()
        }
    }

    impl Reads for Counting {
        async fn take_in(&self, place: Option<&str>) {
            self.core.take_in(place).await;
        }

        async fn read_parts(
            &self,
            kept: StatusParts,
            asked: PartsAsked,
        ) -> Result<StatusParts, String> {
            held(&self.asked).push(asked.clone());
            let every = asked.places == PlacesAsked::Every;
            let parts = self.core.read_parts(kept, asked).await;
            let hold = every.then(|| held(&self.hold).take()).flatten();
            if let Some((read, go)) = hold {
                read.notify_one();
                go.notified().await;
            }
            parts
        }

        async fn put_together(&self, parts: StatusParts, asked: Asked) -> Answer {
            self.core.put_together(parts, asked).await
        }

        async fn stamp(&self) -> Stamp {
            self.core.stamp().await
        }
    }

    /// Has the binding of `repository`, which binds the world's merge queue,
    /// held at the head of its `main`, and gives that head.
    pub(crate) fn binding_at(world: &World, repository: &str) -> Revision {
        let head = world.git.branch_head(repository, "main").expect("a head");
        world.kinds.set_binding_held(
            repository,
            BindingHeld::Read {
                branch: "main".into(),
                revision: head.clone(),
                from: HeldFrom::Local,
                declaration: None,
                binding: bound(),
            },
        );
        head
    }

    fn bound() -> Binding {
        Binding {
            place: Some("trees".into()),
            change: Some("plans".into()),
            merge_queue: Some("queue".into()),
            claims: None,
        }
    }

    /// One copy of the remote `name`, whose fetch began `ago` seconds ago.
    pub(crate) fn copy(world: &World, name: &str, ago: u64) -> CopiesRead {
        CopiesRead::Read {
            copies: vec![RemoteCopy {
                remote: name.into(),
                began: Some(flume_seams::rfc3339_of(world.host.now() - ago)),
                ended: None,
                refused: None,
            }],
        }
    }

    struct Host {
        world: Arc<World>,
        changes: Changes,
        reads: Arc<Counting>,
        keeper: Arc<Keeper>,
        tasks: Tasks,
    }

    impl Host {
        fn over(world: World, tasks: &Tasks) -> Host {
            let (world, changes) = (Arc::new(world), Changes::default());
            Host {
                reads: Arc::new(Counting::over(&world, &changes, tasks)),
                keeper: Arc::new(Keeper::new(changes.clone())),
                world,
                changes,
                tasks: tasks.clone(),
            }
        }

        async fn status(&self, repositories: &[&str]) -> (Vec<PlaceStatus>, Vec<RepositoryStatus>) {
            let asked = Asked {
                repositories: repositories.iter().map(|of| of.to_string()).collect(),
                ..Asked::default()
            };
            match self.keeper.status(&*self.reads, &asked).await {
                Answer::Status {
                    places,
                    repositories,
                    ..
                } => (places, repositories),
                other => panic!("no status: {other:?}"),
            }
        }

        async fn prioritise(&self, place: &PlaceId, priority: i64) {
            let (world, place) = (self.world.clone(), place.clone());
            let done = self
                .tasks
                .core(move |_| world.engine().priority(&place, priority));
            assert_eq!(done.await.refusal(), None);
        }
    }

    fn launched_in(world: &World, repository: &str, name: &str) -> PlaceId {
        let launch = Launch {
            repository: repository.into(),
            ..launch("fix", name, Some("x"))
        };
        let status = launched(&world.engine.launch(&launch));
        status.expect("the launch").place
    }

    /// The scenario "An ask while the round runs".
    #[test]
    fn an_ask_after_a_change_waits_for_no_round() {
        kit::run(Setup::default(), |kit| async move {
            let host = Host::over(World::new(), kit.tasks());
            let one = launched_in(&host.world, REPOSITORY, "one");
            let priority = |places: &[PlaceStatus]| places[0].priority;
            assert_eq!(priority(&host.status(&[]).await.0), 0);

            // A round has read every part, and is held before it ends.
            let (read, go) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
            *held(&host.reads.hold) = Some((read.clone(), go.clone()));
            let round = {
                let (keeper, reads) = (host.keeper.clone(), host.reads.clone());
                tokio::spawn(async move { keeper.round(&*reads).await })
            };
            read.notified().await;
            host.prioritise(&one, 5).await;
            host.changes.tell([Named::Place(one.0.clone())]);
            assert_eq!(priority(&host.status(&[]).await.0), 5, "the change");
            assert!(!round.is_finished(), "the round is held");

            go.notify_one();
            round.await.expect("the round ends");
            assert_eq!(priority(&host.status(&[]).await.0), 5, "after the round");
            assert_eq!(
                host.reads.of_every_part(),
                2,
                "the first read and the round"
            );
        });
    }

    /// The scenario "An exit in another place".
    #[test]
    fn an_exit_in_another_place_shows_in_the_same_document() {
        kit::run(Setup::default(), |kit| async move {
            let host = Host::over(World::new(), kit.tasks());
            let one = launched_in(&host.world, REPOSITORY, "one");
            launched_in(&host.world, REPOSITORY, "two");
            // The change of the one settles no other place, so nothing but
            // the read finds the exit.
            host.world.keep_watch();
            // Each place's priority, and whether its agent exited.
            let shown = |places: &[PlaceStatus]| -> Vec<(i64, bool)> {
                let shown = places.iter().map(|place| {
                    let agent = place.agent.as_ref().expect("its agent");
                    (place.priority, agent.observation.exited())
                });
                shown.collect()
            };
            let before = host.status(&[]).await.0;
            assert_eq!(shown(&before), [(0, false), (0, false)]);

            let agent = World::identity("fix", "two", "code", 1);
            host.world.terminal.send_exit(&agent, Exit::Ended);
            host.prioritise(&one, 5).await;
            host.changes.tell([Named::Place(one.0.clone())]);
            let after = host.status(&[]).await.0;
            assert_eq!(shown(&after), [(5, false), (0, true)]);
            let asked = held(&host.reads.asked);
            let asked: Vec<&PlacesAsked> = asked.iter().map(|asked| &asked.places).collect();
            assert_eq!(asked.len(), 2, "one read holds both: {asked:?}");
            assert_ne!(asked[1], &PlacesAsked::Every);
        });
    }

    /// The scenario "One place asked for while others changed".
    #[test]
    fn a_status_of_one_place_reads_the_others_for_their_agents_alone() {
        kit::run(Setup::default(), |kit| async move {
            let host = Host::over(World::new(), kit.tasks());
            let [one, two, three] =
                ["one", "two", "three"].map(|name| launched_in(&host.world, REPOSITORY, name));
            host.status(&[]).await;
            let world = &host.world;
            let read = |log: &flume_fakes::Log, name: &str| {
                let calls = log.calls();
                calls.iter().filter(|call| call.contains(name)).count()
            };
            let history = |name: &str| read(&world.history.log, name);
            let head = |name: &str| history(&format!("head {REPOSITORY} fix/{name}"));
            let clear = || {
                world.history.log.clear();
                world.place.log.clear();
            };
            let ask = Asked {
                place: Some(one.0.clone()),
                ..Asked::default()
            };

            // Every place changed, and the agent of the second exited.
            let agent = World::identity("fix", "two", "code", 1);
            world.terminal.send_exit(&agent, Exit::Ended);
            let every = [&one, &two, &three].map(|place| Named::Place(place.0.clone()));
            host.changes.tell(every);
            clear();
            let answer = host.keeper.status(&*host.reads, &ask).await;
            let Answer::Status {
                places, host: of, ..
            } = answer
            else {
                panic!("no status");
            };
            assert_eq!(places.len(), 1);
            assert_eq!(places[0].place, one);
            assert_eq!(head("one"), 1, "the place's own head");
            for other in ["two", "three"] {
                assert_eq!(history(&format!("fix/{other}")), 0, "{other}'s history");
                let tree = format!("fix--{other}");
                assert_eq!(read(&world.place.log, &tree), 0, "{other}'s tree");
            }
            // The host's part is the one that a status of every place gives.
            let whole = host.keeper.status(&*host.reads, &Asked::default()).await;
            let Answer::Status {
                places,
                host: of_every,
                ..
            } = whole
            else {
                panic!("no status");
            };
            assert_eq!(of, of_every, "the host's part");
            assert_eq!(places.len(), 3);
            for other in ["two", "three"] {
                assert_eq!(head(other), 1, "{other}");
            }
            assert_eq!(head("one"), 1, "it was read already");

            // Nothing is due now, so neither ask reads.
            clear();
            host.keeper.status(&*host.reads, &ask).await;
            host.status(&[]).await;
            assert_eq!(world.history.log.calls(), Vec::<String>::new());
        });
    }

    /// The place `survey--<name>`, whose one stage delivered commits and waits
    /// for its caller's word, its agent gone.
    fn finished(world: &World, name: &str) -> PlaceId {
        let id = launched(&world.engine.launch(&launch("survey", name, Some("x"))));
        let id = id.expect("the launch").place;
        world.settle(&id);
        world.commit(&format!("survey/{name}"), &["found.md"]);
        world.settle(&id);
        let of = world.held(&id).expect("the place");
        assert_eq!(of.stages[0].state, StageState::Delivered, "{of:?}");
        let start = of.stages[0].start.as_ref().expect("its start");
        assert!(start.exited(), "{start:?}");
        id
    }

    /// A world with the kind of [`finished`], in which a scenario alone
    /// settles.
    fn surveyed() -> World {
        let world = World::new();
        let code = stage("code", Some(Deliverable::Commits), "Do {{name}}");
        let survey = kind("survey", false, vec![code]);
        world.kinds.set_kinds(REPOSITORY, vec![survey]);
        world.keep_watch();
        world
    }

    /// Each head that git's history was asked for since its log was cleared.
    fn heads(world: &World) -> Vec<String> {
        world.history.log.of("head")
    }

    fn head_of(branch: &str) -> String {
        format!("head {REPOSITORY} {branch}")
    }

    /// The scenarios "Many finished places and nobody asks", "A finished
    /// place asked for by name" and "Every place asked for".
    #[test]
    fn a_round_reads_no_git_of_a_place_at_rest() {
        kit::run(Setup::default(), |kit| async move {
            let world = surveyed();
            let names: Vec<String> = (0..30).map(|n| format!("s{n:02}")).collect();
            let places: Vec<PlaceId> = names.iter().map(|name| finished(&world, name)).collect();
            // One whose work is over, kept since its folder holds a file.
            let kept = finished(&world, "kept");
            let location = world.held(&kept).expect("the place").place.location;
            let untracked = vec!["mine.txt".to_string()];
            let holds = Holds {
                untracked,
                ..Holds::default()
            };
            world.place.set_holds(&location, holds);
            world.engine().drop_place(&kept, true);
            let phase = world.held(&kept).expect("it is kept").phase;
            assert!(matches!(phase, Phase::Over { .. }), "{phase:?}");

            let host = Host::over(world, kit.tasks());
            let world = &host.world;
            let clear = || {
                world.history.log.clear();
                world.place.log.clear();
            };
            let reads = || {
                let mut calls = world.history.log.calls();
                calls.extend(world.place.log.calls());
                calls
            };
            let none = Vec::<String>::new();
            clear();
            host.keeper.first(&*host.reads).await;
            host.keeper.round(&*host.reads).await;
            host.keeper.round(&*host.reads).await;
            assert_eq!(host.reads.of_every_part(), 3);
            assert_eq!(reads(), none, "nobody asked");

            let one = Asked {
                place: Some(places[0].0.clone()),
                ..Asked::default()
            };
            let shown = async || match host.keeper.status(&*host.reads, &one).await {
                Answer::Status { mut places, .. } if places.len() == 1 => places.remove(0),
                other => panic!("no status of the one: {other:?}"),
            };
            let first = shown().await;
            assert_eq!(first.delivered, Some(true));
            assert!(first.head.is_some());
            assert_eq!(heads(world), [head_of("survey/s00")]);
            clear();
            assert_eq!(shown().await.head, first.head);
            assert_eq!(reads(), none, "read already");

            let moved = world.commit("survey/s00", &["late.md"]);
            clear();
            host.keeper.round(&*host.reads).await;
            assert_eq!(reads(), none, "a branch moved by hand");
            assert_eq!(shown().await.head, Some(moved));
            assert_eq!(heads(world), [head_of("survey/s00")]);

            clear();
            assert_eq!(host.status(&[]).await.0.len(), 31);
            let mut others: Vec<String> = names[1..].to_vec();
            others.push("kept".into());
            others.sort();
            let others: Vec<String> = others
                .iter()
                .map(|name| head_of(&format!("survey/{name}")))
                .collect();
            let mut read = heads(world);
            read.sort();
            assert_eq!(read, others);
            clear();
            host.status(&[]).await;
            assert_eq!(reads(), none, "each was read already");
        });
    }

    /// The scenario "A submission sent back, and a retry".
    #[test]
    fn a_finished_place_that_is_sent_back_wakes_at_once() {
        kit::run(Setup::default(), |kit| async move {
            let world = surveyed();
            let retried = finished(&world, "retried");
            finished(&world, "rests");
            world.queue.plan_submits(vec![Plan::Hold]);
            let fix = launched_in(&world, REPOSITORY, "one");
            world.settle(&fix);
            world.commit("fix/one", &["fix.rs"]);
            world.settle(&fix);
            assert_eq!(world.queue.log.count("submit"), 1, "the submission");
            let host = Host::over(world, kit.tasks());
            let world = &host.world;
            host.keeper.first(&*host.reads).await;

            let start = |place: &PlaceId| {
                let held = world.held(place).expect("the place");
                held.stages[0].start.as_ref().expect("its start").n
            };
            assert_eq!((start(&fix), start(&retried)), (1, 1));
            let failed = Plan::Fail("check test-x failed".into());
            world.queue.decide(REPOSITORY, "fix/one", failed);
            world.settle(&fix);
            assert_eq!(start(&fix), 2, "sent back at the one settle");
            let again = Retry::Stage("code".into());
            let engine = world.engine();
            let answer = engine.retry(&retried, again, None, false);
            assert_eq!(answer.refusal(), None);
            world.settle(&retried);
            assert_eq!(start(&retried), 2, "retried");

            world.history.log.clear();
            host.keeper.round(&*host.reads).await;
            let mut read = heads(world);
            read.sort();
            assert_eq!(read, [head_of("fix/one"), head_of("survey/retried")]);
        });
    }

    /// The scenario "The default branch stands and then moves", and how long
    /// a repository has a part.
    #[test]
    fn a_repository_is_read_again_only_at_another_commit() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::new();
            for repository in [NAMED, "/other"] {
                world.git.init(repository, "main");
                binding_at(&world, repository);
            }
            let host = Host::over(world, kit.tasks());
            let world = &host.world;
            let bindings = || {
                let read = world.kinds.log.of("read_binding_held");
                read.iter().filter(|call| call.ends_with(NAMED)).count()
            };
            let heard = async |repository: &str| {
                host.changes.tell([Named::Repository(repository.into())]);
                let (_, repositories) = host.status(&[NAMED, "/other"]).await;
                match &repositories[0].binding {
                    BindingHeld::Read { revision, .. } => Some(revision.clone()),
                    _ => None,
                }
            };
            host.status(&[NAMED, "/other"]).await;
            assert_eq!(bindings(), 1, "the first read");
            let old = heard(NAMED).await;
            assert_eq!(bindings(), 1, "the default branch stands");
            world.git.commit(NAMED, "main", &["a.rs"]);
            let new = binding_at(world, NAMED);
            assert_eq!(heard(NAMED).await, Some(new.clone()));
            assert_ne!(old, Some(new));
            assert_eq!(bindings(), 2, "the default branch moved");
            heard("/other").await;
            assert_eq!(bindings(), 2, "a change in another repository");

            // An ask named both since the last round, and a subscription
            // names the one.
            let kept = || -> Vec<String> {
                let kept = held(&host.keeper.kept);
                kept.parts.repositories.keys().cloned().collect()
            };
            let following = host.keeper.follow(&[NAMED.to_string()]);
            host.keeper.round(&*host.reads).await;
            assert_eq!(kept(), vec![NAMED, "/other"]);
            host.keeper.round(&*host.reads).await;
            assert_eq!(kept(), vec![NAMED], "no ask named the other");
            drop(following);
            host.keeper.round(&*host.reads).await;
            assert_eq!(kept(), Vec::<String>::new());
        });
    }

    /// The scenario "A change heard in one of 30 repositories", with a place
    /// of it that a change names beside.
    #[test]
    fn a_heard_change_asks_the_merge_queue_about_its_repository_alone() {
        kit::run(Setup::default(), |kit| async move {
            let world = World::new();
            let names: Vec<String> = (0..30).map(|n| format!("/r{n:02}")).collect();
            for repository in &names {
                world.git.init(repository, "main");
                world.kinds.set_binding(repository, bound());
                binding_at(&world, repository);
                world.queue.set_copies(repository, copy(&world, "old", 9));
            }
            let places: Vec<PlaceId> = names[..9]
                .iter()
                .map(|repository| launched_in(&world, repository, "one"))
                .collect();
            let host = Host::over(world, kit.tasks());
            let world = &host.world;
            let named: Vec<&str> = names.iter().map(String::as_str).collect();
            let _following = host.keeper.follow(&names);
            host.status(&named).await;

            let changed = &names[7];
            world.queue.set_copies(changed, copy(world, "new", 1));
            world.queue.log.clear();
            world.kinds.log.clear();
            host.changes.tell([Named::Repository(changed.clone())]);
            host.changes.tell([Named::Place(places[7].0.clone())]);
            let (_, repositories) = host.status(&named).await;
            let calls = world.queue.log.calls();
            assert!(
                calls.iter().all(|call| call.contains(changed.as_str())),
                "{calls:?}"
            );
            for once in ["read_submission", "copies"] {
                assert_eq!(world.queue.log.count(once), 1, "{once} of {calls:?}");
            }
            assert_eq!(world.kinds.log.count("read_binding_held"), 0);
            let remotes: Vec<&str> = repositories
                .iter()
                .map(|repository| match &repository.copies {
                    Some(CopiesStatus::Read(copies)) => copies[0].remote.as_str(),
                    other => panic!("no copies: {other:?}"),
                })
                .collect();
            let new: Vec<usize> = (0..30).filter(|n| remotes[*n] == "new").collect();
            assert_eq!(new, vec![7]);
        });
    }

    /// The host's part is named once a settings file is made, written or
    /// removed.
    #[test]
    fn the_stamp_moves_with_the_hosts_settings() {
        kit::run(Setup::default(), |kit| async move {
            let state = kit.state().to_path_buf();
            let file = state.with_file_name("config.local.toml");
            let stamp = || Stamp::of(&state).with_settings(std::slice::from_ref(&file));
            let host = BTreeSet::from([Named::Host]);
            let none = stamp();
            std::fs::write(&file, "agents = ").unwrap();
            let wrong = stamp();
            assert_eq!(wrong.moved(&none), host, "made");
            std::fs::write(&file, "[streams.work]\nagents = 3\n").unwrap();
            let right = stamp();
            assert_eq!(right.moved(&wrong), host, "mended");
            assert_eq!(stamp().moved(&right), BTreeSet::new(), "as it was");
            std::fs::remove_file(&file).unwrap();
            assert_eq!(stamp().moved(&right), host, "removed");
        });
    }

    /// A stamp names the folder of a place that a write is in, and the host
    /// for any other write that counts.
    #[test]
    fn the_stamp_names_the_folder_that_moved() {
        kit::run(Setup::default(), |kit| async move {
            let state = kit.state().to_path_buf();
            let write = |path: &str, words: &str| {
                let path = state.join(path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, words).unwrap();
            };
            write("places/h%one/made.jsonl", "");
            write("places/h%two/made.jsonl", "");
            write("places/host/text", "");
            let first = Stamp::of(&state);
            assert_eq!(first.moved(&first), BTreeSet::new());
            let one = Named::Place("h%one".into());
            write("places/h%one/messages/a.json", "{}");
            let second = Stamp::of(&state);
            assert_eq!(second.moved(&first), BTreeSet::from([one.clone()]));
            write("places/host/text", "more");
            let third = Stamp::of(&state);
            assert_eq!(third.moved(&second), BTreeSet::from([Named::Host]));
            write("resident/run", "");
            std::fs::remove_dir_all(state.join("places/h%one")).unwrap();
            assert_eq!(
                Stamp::of(&state).moved(&third),
                BTreeSet::from([one, Named::Host])
            );
        });
    }
}
