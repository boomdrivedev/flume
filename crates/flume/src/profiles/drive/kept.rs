//! What the profile keeps of an open store: each event of its log that has
//! its place in the store's order for good, checked once, with the events
//! after them, which a rebase can still move and which each read of a moved
//! log reads anew
//! (a-settle-reads-only-the-places-where-something-is-pending).
//!
//! [`rule_of`] is the one list that says where each event belongs. The
//! materializers of the store's tables read it too, so a place's events here
//! are those that the table `place_events` keeps of it, in its order.

use super::livestore::OFFER_EVENTS;
use flume_events::{host, name_of, Checkers, Event};
use flume_seams::{MoveFacts, Offers, PlaceFacts, Places, UnreadFacts};
use livestore_core::SeqNum;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::LazyLock;

/// Where an event belongs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Rule {
    /// To the place that its field `place` names. `makes` is the field of
    /// what the event makes, by which another event or an ask finds the
    /// place: a run, a question or a move, or the path of a registration.
    Place {
        place: &'static str,
        makes: Option<&'static str>,
    },
    /// To the place whose event starts the run that it names. An end of a
    /// run of versions 1 and 2 names no place.
    Run,
    /// To the place that the live control it asks names, if any.
    Asked,
    /// To the place that the first ask of its live control names, if any.
    Answered,
    /// To no place, but to the computer whose own store holds it.
    Own,
    /// To the store's log alone.
    Log,
}

/// Where the event `name` belongs.
pub(super) fn rule_of(name: &str) -> Rule {
    use flume_events::{v1, v10, v2, v8};
    let place = |place, makes| Rule::Place { place, makes };
    let starts = [
        name_of::<v1::StageStarted>(),
        name_of::<v8::StageStarted>(),
        name_of::<v10::StageStarted>(),
    ];
    let ends = [name_of::<v1::StageEnded>(), name_of::<v2::StageEnded>()];
    let makes_id = [name_of::<v1::QuestionAsked>(), name_of::<v1::MoveMade>()];
    let offers = [
        name_of::<v1::LaunchOffered>(),
        name_of::<v1::LeaseTaken>(),
        name_of::<v10::LaunchOffered>(),
        name_of::<v10::LaunchDeclined>(),
    ];
    let version = name.split('.').next().unwrap_or_default();
    let names = if version == "v10" {
        "place_id"
    } else {
        "place"
    };
    match name {
        _ if starts.contains(&name) => place(names, Some("run_id")),
        _ if ends.contains(&name) => Rule::Run,
        _ if makes_id.contains(&name) => place(names, Some("id")),
        _ if name == name_of::<v10::QuestionAsked>() => place(names, Some("question_id")),
        _ if name == PLACED => place(names, Some("path")),
        _ if name == name_of::<v1::LiveControlAsked>() => Rule::Asked,
        _ if name == name_of::<v1::LiveControlAnswered>() => Rule::Answered,
        _ if OWN.contains(&name) => Rule::Own,
        _ if offers.contains(&name) || NOT_ACTED_ON.contains(&name) => Rule::Log,
        // A delivery's events, a decline, an account's reading, and what
        // flume does nothing of; a status of a request to merge is read from
        // the log.
        _ if ["v4", "v5", "v6", "v7", "v9"].contains(&version) => Rule::Log,
        _ => place(names, None),
    }
}

/// The events of version 10 that name a launch or a member's message, and no
/// place. flume keeps them and does nothing of them yet.
const NOT_ACTED_ON: [&str; 3] = [
    name_of::<flume_events::v10::ElaborationCloseRequested>(),
    name_of::<flume_events::v10::MemberMessageAnswered>(),
    name_of::<flume_events::v10::MemberMessageSent>(),
];

/// The name of a place's registration on this computer, and of its end.
pub(super) const PLACED: &str = name_of::<host::v1::PlaceRegistered>();
pub(super) const UNPLACED: &str = name_of::<host::v1::PlaceUnregistered>();

/// The events of the computer's own store that are of no place.
const OWN: [&str; 16] = [
    name_of::<host::v1::AccountRead>(),
    name_of::<host::v1::AccountSpent>(),
    name_of::<host::v1::BranchKept>(),
    name_of::<host::v1::BranchReleased>(),
    name_of::<host::v1::NotesLaunchEnded>(),
    name_of::<host::v1::NotesLaunchOwed>(),
    name_of::<host::v1::NotesRead>(),
    name_of::<host::v1::OriginAdded>(),
    name_of::<host::v1::RepositoriesChanged>(),
    name_of::<host::v1::StreamDrained>(),
    name_of::<host::v1::StreamPaused>(),
    name_of::<host::v1::StreamResumed>(),
    name_of::<host::v1::TerminalRecordChanged>(),
    name_of::<host::v1::TerminalRecordRemoved>(),
    name_of::<host::v1::WatchFinished>(),
    name_of::<host::v1::WatchStarted>(),
];

/// The place that the live control whose ask has the arguments `args` names:
/// none for a control of a stream.
pub(super) fn place_asked(args: &Value) -> Option<&str> {
    args["control"]["place"].as_str()
}

/// The names of a delivery's four events, version 4's, which the profile
/// gives of the store's own client alone
/// (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it).
pub(super) const DELIVERY_EVENTS: [&str; 4] = [
    name_of::<flume_events::v4::Delivery>(),
    name_of::<flume_events::v4::Handover>(),
    name_of::<flume_events::v4::Confirmation>(),
    name_of::<flume_events::v4::Known>(),
];

/// Each event that a store of flume's can hold, by its name. The two stores'
/// schemas have no event of one name.
static NAMED: LazyLock<HashMap<&'static str, Rule>> = LazyLock::new(|| {
    let names = flume_events::NAMES.iter().chain(host::NAMES);
    names.map(|name| (*name, rule_of(name))).collect()
});

/// An event, read and checked.
enum Checked {
    Drive(Box<Event>),
    Host(Box<host::Event>),
    Delivery(weir_delivery::Event),
}

/// One event of the log, with its number there.
pub(super) struct Entry {
    pub(super) number: u64,
    /// The client that wrote it.
    pub(super) client: String,
    pub(super) name: &'static str,
    /// The event, or why it does not read. One that does not read holds back
    /// only the reads that would give it.
    event: Result<Checked, String>,
    /// What can be told of an offer, a take or a decline that does not read.
    unread: Option<Box<UnreadFacts>>,
}

impl Entry {
    /// Folds it into `offers`, an event of a launch's offers.
    fn fold_into(&self, offers: &mut Offers) {
        match (&self.event, &self.unread) {
            (Ok(Checked::Drive(event)), _) => offers.apply(event),
            (_, Some(unread)) => offers.pass_over((**unread).clone()),
            _ => {}
        }
    }

    fn checked(&self) -> Result<&Checked, String> {
        self.event.as_ref().map_err(Clone::clone)
    }

    pub(super) fn drive(&self) -> Result<Option<&Event>, String> {
        Ok(match self.checked()? {
            Checked::Drive(event) => Some(event),
            Checked::Host(_) | Checked::Delivery(_) => None,
        })
    }

    pub(super) fn host(&self) -> Result<Option<&host::Event>, String> {
        Ok(match self.checked()? {
            Checked::Host(event) => Some(event),
            Checked::Drive(_) | Checked::Delivery(_) => None,
        })
    }

    pub(super) fn delivery(&self) -> Result<Option<&weir_delivery::Event>, String> {
        Ok(match self.checked()? {
            Checked::Delivery(event) => Some(event),
            Checked::Drive(_) | Checked::Host(_) => None,
        })
    }

    /// Whether a place's state is built from it: an event of version 10,
    /// flume's answer of a move or of a live control, or the new words of a
    /// question.
    fn decides(&self) -> bool {
        self.name.starts_with("v10.")
            || self.name == name_of::<flume_events::v1::MoveAnswered>()
            || self.name == name_of::<flume_events::v1::LiveControlAnswered>()
            || self.name == name_of::<flume_events::v1::QuestionWordsChanged>()
    }
}

/// A place's events, by where each stands in its index.
#[derive(Default)]
struct OfPlace {
    every: Vec<usize>,
    /// Those that the place's state is built from.
    deciding: Vec<usize>,
}

/// Where a place is registered, by the number of its last registration, or
/// none where an unregistration followed.
type Registration = Option<(u64, String)>;

/// Events in the store's order, and what finds them.
#[derive(Default)]
struct Index {
    entries: Vec<Entry>,
    places: BTreeMap<String, OfPlace>,
    /// The places of each run, question and move, by its id, and of each
    /// registration, by its path.
    makes: HashMap<String, BTreeSet<String>>,
    /// The place that the first ask of each live control names.
    controls: HashMap<String, Option<String>>,
    names: HashMap<&'static str, Vec<usize>>,
    /// The offers, takes and declines of each launch, by its id.
    launches: HashMap<String, Vec<usize>>,
    /// Whether one of them does not read.
    unread_offers: bool,
    registrations: BTreeMap<String, Registration>,
}

impl Index {
    /// Adds `entry`, whose arguments are `args`, after those of `before` and
    /// its own.
    fn add(&mut self, before: Option<&Index>, entry: Entry, args: &Value, rule: Rule) {
        let at = self.entries.len();
        let field = |name: &str| args[name].as_str().map(str::to_string);
        let mut places = BTreeSet::new();
        match rule {
            Rule::Place { place, makes } => {
                places.extend(field(place));
                if let (Some(place), Some(made)) = (field(place), makes.and_then(field)) {
                    self.makes.entry(made).or_default().insert(place);
                }
            }
            Rule::Run => {
                let run = field("run_id").unwrap_or_default();
                let made = before.into_iter().chain([&*self]);
                let made = made.filter_map(|index| index.makes.get(&run));
                places.extend(made.flatten().cloned());
            }
            Rule::Asked => {
                let place = place_asked(args).map(str::to_string);
                let id = field("id").unwrap_or_default();
                if !before.is_some_and(|before| before.controls.contains_key(&id)) {
                    self.controls.entry(id).or_insert_with(|| place.clone());
                }
                places.extend(place);
            }
            Rule::Answered => {
                let id = field("id").unwrap_or_default();
                let mut asked = before.into_iter().chain([&*self]);
                places.extend(
                    asked
                        .find_map(|index| index.controls.get(&id))
                        .cloned()
                        .flatten(),
                );
            }
            Rule::Own | Rule::Log => {}
        }
        if [PLACED, UNPLACED].contains(&entry.name) {
            let path = field("path").filter(|_| entry.name == PLACED);
            for place in &places {
                let registration = path.clone().map(|path| (entry.number, path));
                self.registrations.insert(place.clone(), registration);
            }
        }
        for place in places {
            let of = self.places.entry(place).or_default();
            of.every.push(at);
            if entry.decides() {
                of.deciding.push(at);
            }
        }
        self.unread_offers |= entry.unread.is_some();
        if OFFER_EVENTS.contains(&entry.name) {
            // Version 10 names the launch in `launch_id`, each earlier one in
            // `launch`.
            if let Some(launch) = field("launch_id").or_else(|| field("launch")) {
                self.launches.entry(launch).or_default().push(at);
            }
        }
        self.names.entry(entry.name).or_default().push(at);
        self.entries.push(entry);
    }

    fn at<'a>(&'a self, places: &'a [usize]) -> impl Iterator<Item = &'a Entry> {
        places.iter().map(|at| &self.entries[*at])
    }

    fn of_place(&self, place: &str) -> impl Iterator<Item = &Entry> {
        self.at(self.places.get(place).map_or(&[], |of| &of.every))
    }

    fn count(&self, place: &str) -> (usize, usize) {
        let of = self.places.get(place);
        of.map_or((0, 0), |of| (of.every.len(), of.deciding.len()))
    }

    /// The events named one of `names` whose number is past `after`, in
    /// order. It looks at no other event.
    fn named(&self, names: &[&str], after: u64) -> impl Iterator<Item = &Entry> {
        let of = names.iter().filter_map(|name| self.names.get(name));
        let past = of.map(|of| {
            let first = of.partition_point(|at| self.entries[*at].number <= after);
            &of[first..]
        });
        let mut places: Vec<usize> = past.flatten().copied().collect();
        places.sort_unstable();
        places.into_iter().map(|at| &self.entries[at])
    }
}

/// What the profile read of its log since the store opened, and what it gave
/// out, each counted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadCounts {
    /// The rows of the log that it read.
    pub rows: u64,
    /// Those of them at a number up to which it had read before.
    pub read_before: u64,
    /// The events that it checked.
    pub checked: u64,
    /// The events that it gave to its callers, each a copy.
    pub given: u64,
}

/// The head of the store's log, and the border: the head that the store's
/// object confirmed, or none where the store has no backend, so that nothing
/// moves an event of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Heads {
    pub(super) head: SeqNum,
    pub(super) border: Option<SeqNum>,
}

/// A place's facts, as they were folded from so many of its events.
struct Folded {
    /// How many events of the place were kept, how many stood after the
    /// border, and the reading of the log that those are of, if any.
    of: (usize, usize, Option<u64>),
    facts: Option<PlaceFacts>,
}

/// The kept events of an open store, and those after the border.
#[derive(Default)]
pub(super) struct Kept {
    kept: Index,
    /// The number of the last event read that is kept, by which the next
    /// read of the log begins.
    upto: i64,
    /// The events after the border, as the last read of the log gave them.
    after: Index,
    /// The heads at the last read of the log.
    seen: Option<Heads>,
    /// How many times the log was read.
    readings: u64,
    /// The greatest number read.
    greatest: i64,
    folded: HashMap<String, Folded>,
    counts: ReadCounts,
}

impl Kept {
    /// Reads what came to the log since the last read. `heads` is asked
    /// first, and `rows` for the events after a number only then, so an event
    /// that settles between the two is read as one that is not settled. In
    /// the other order, one could be kept at a number that a rebase then
    /// moves. Where neither head moved, no event is new and `rows` is not
    /// asked: a commit moves the log's head before it returns.
    pub(super) fn refresh(
        &mut self,
        store: &str,
        checkers: &(impl Checkers + ?Sized),
        heads: impl FnOnce() -> Heads,
        rows: impl FnOnce(i64) -> Result<Vec<livestore_core::Event>, String>,
    ) -> Result<(), String> {
        let heads = heads();
        if self.seen == Some(heads) {
            return Ok(());
        }
        let rows = rows(self.upto)?;
        self.after = Index::default();
        self.readings += 1;
        let before = self.greatest;
        for row in rows {
            let number = row.seq_num.global;
            self.counts.rows += 1;
            self.counts.read_before += u64::from(number <= before);
            self.greatest = self.greatest.max(number);
            let settled = heads.border.is_none_or(|border| number <= border.global);
            let at = number;
            // LiveStore's tables skip an event that the store does not know.
            let Some((&name, &rule)) = NAMED.get_key_value(row.name.as_str()) else {
                if settled {
                    self.upto = at;
                }
                continue;
            };
            self.counts.checked += 1;
            let event = checked(name, &row.args, checkers)
                .map_err(|refused| format!("flume's store {store} holds {refused}"));
            let (number, event) = match u64::try_from(number) {
                Ok(number) => (number, event),
                Err(_) => (
                    0,
                    Err(format!(
                        "flume's store {store} gives the event {name} no number"
                    )),
                ),
            };
            let refused = event.as_ref().err();
            let refused = refused.filter(|_| OFFER_EVENTS.contains(&name));
            let entry = Entry {
                unread: refused.map(|why| Box::new(UnreadFacts::of(name, &row.args, why))),
                number,
                client: row.client_id,
                name,
                event,
            };
            match settled {
                // Passed only once it is kept: flume host goes on after a panic
                // of a read, and the next read takes the event again.
                true => {
                    self.kept.add(None, entry, &row.args, rule);
                    self.upto = at;
                }
                false => self.after.add(Some(&self.kept), entry, &row.args, rule),
            }
        }
        self.seen = Some(heads);
        Ok(())
    }

    pub(super) fn counts(&self) -> ReadCounts {
        self.counts
    }

    /// The head that the store's object confirmed at the last read of the
    /// log, where the store has a backend.
    pub(super) fn border(&self) -> Option<SeqNum> {
        self.seen.and_then(|heads| heads.border)
    }

    /// The number of the last event read that is kept.
    #[cfg(test)]
    pub(super) fn upto(&self) -> i64 {
        self.upto
    }

    /// The id of each place that has an event, in order.
    pub(super) fn held(&self) -> Vec<String> {
        let held = self.kept.places.keys().chain(self.after.places.keys());
        held.cloned().collect::<BTreeSet<_>>().into_iter().collect()
    }

    /// Counts `events` as given to a caller.
    pub(super) fn give<T>(&mut self, events: Vec<T>) -> Vec<T> {
        self.counts.given += events.len() as u64;
        events
    }

    /// The events named one of `names` whose number is past `after`, in the
    /// store's order: up to the border alone where `settled`.
    pub(super) fn named<'a>(
        &'a self,
        names: &[&str],
        after: u64,
        settled: bool,
    ) -> impl Iterator<Item = &'a Entry> {
        let waiting = (!settled).then(|| self.after.named(names, after));
        let kept = self.kept.named(names, after);
        kept.chain(waiting.into_iter().flatten())
    }

    /// [`Kept::named`] of every number, each as an event of a drive's store. Or why one does
    /// not read.
    pub(super) fn drives(&self, names: &[&str], settled: bool) -> Result<Vec<&Event>, String> {
        let events = self.named(names, 0, settled).map(Entry::drive);
        events.filter_map(Result::transpose).collect()
    }

    /// The fold of the offers, takes and declines in the store's order, up to
    /// the border alone where `settled`. One that does not read holds up no
    /// other.
    pub(super) fn offers(&self, settled: bool) -> Offers {
        let mut offers = Offers::default();
        for entry in self.named(&OFFER_EVENTS, 0, settled) {
            entry.fold_into(&mut offers);
        }
        offers
    }

    /// Those of [`Kept::offers`] up to the border that do not read. It folds
    /// nothing where each reads.
    pub(super) fn unread_offers(&self) -> Vec<UnreadFacts> {
        match self.kept.unread_offers {
            true => self.offers(true).unread().to_vec(),
            false => vec![],
        }
    }

    /// The fold of the offers, takes and declines of the launch `launch`, in
    /// the store's order, up to the border alone.
    pub(super) fn offering(&self, launch: &str) -> Offers {
        let of = self
            .kept
            .launches
            .get(launch)
            .map_or(&[][..], Vec::as_slice);
        let mut offers = Offers::default();
        for entry in self.kept.at(of) {
            entry.fold_into(&mut offers);
        }
        offers
    }

    /// Every event of the place `place`, in the store's order.
    pub(super) fn of_place(&self, place: &str) -> impl Iterator<Item = &Entry> {
        let of = self.kept.of_place(place);
        of.chain(self.after.of_place(place))
    }

    /// The events that the state of the place `place` is built from. Or why
    /// one of the place does not read.
    pub(super) fn deciding(&self, place: &str) -> Result<Vec<&Event>, String> {
        let mut events = vec![];
        for entry in self.of_place(place) {
            let event = entry.drive()?;
            events.extend(event.filter(|_| entry.decides()));
        }
        Ok(events)
    }

    /// How many events the place `place` has, and how many of them its state
    /// is built from.
    pub(super) fn count(&self, place: &str) -> (usize, usize) {
        let (kept, after) = (self.kept.count(place), self.after.count(place));
        (kept.0 + after.0, kept.1 + after.1)
    }

    /// The places whose event makes the run, the question or the move `id`.
    pub(super) fn makers(&self, id: &str) -> impl Iterator<Item = &String> {
        let made = [&self.kept, &self.after].map(|index| index.makes.get(id));
        made.into_iter().flatten().flatten()
    }

    /// Each event of no place whose number is past `after`.
    pub(super) fn own(&self, after: u64) -> impl Iterator<Item = &Entry> {
        self.named(&OWN, after, false)
    }

    /// The facts of the place `id`, the fold of its events: folded once for
    /// the events that it has. None where they hold no launch of it.
    fn facts(&mut self, id: &str) -> Result<Option<&PlaceFacts>, String> {
        let (kept, after) = (self.kept.count(id).0, self.after.count(id).0);
        if kept + after == 0 {
            return Ok(None);
        }
        let of = (kept, after, (after > 0).then_some(self.readings));
        if self.folded.get(id).is_none_or(|folded| folded.of != of) {
            let events = self.of_place(id).map(Entry::drive);
            let events: Vec<&Event> = events
                .filter_map(Result::transpose)
                .collect::<Result<_, _>>()?;
            let facts = Places::of(events).get(id).cloned();
            self.folded.insert(id.to_string(), Folded { of, facts });
        }
        Ok(self.folded.get(id).and_then(|folded| folded.facts.as_ref()))
    }

    /// Each place that the store holds, in order of its id, or only those of
    /// `ids`.
    pub(super) fn places(
        &mut self,
        ids: Option<&BTreeSet<String>>,
    ) -> Result<Vec<PlaceFacts>, String> {
        let ids = ids.map_or_else(|| self.held(), |ids| ids.iter().cloned().collect());
        let mut places = vec![];
        for id in ids {
            places.extend(self.facts(&id)?.cloned());
        }
        Ok(places)
    }

    /// Each move with no answer, in order of its id.
    pub(super) fn unanswered(&mut self) -> Result<Vec<MoveFacts>, String> {
        let made = self.drives(&[name_of::<flume_events::v1::MoveMade>()], false)?;
        let places = made.into_iter().filter_map(Event::place);
        let places: BTreeSet<String> = places.map(str::to_string).collect();
        Ok(flume_seams::unanswered_of(&self.places(Some(&places))?))
    }

    /// The last registration of each place that no unregistration follows.
    fn registrations(&self) -> BTreeMap<&str, (u64, &str)> {
        let every = self.kept.registrations.iter();
        let last: BTreeMap<&String, &Registration> =
            every.chain(&self.after.registrations).collect();
        let standing = last.into_iter().filter_map(|(place, at)| {
            let (number, path) = at.as_ref()?;
            Some((place.as_str(), (*number, path.as_str())))
        });
        standing.collect()
    }

    /// The places that the computer registers, in order of their ids.
    pub(super) fn registered(&self) -> Vec<String> {
        self.registrations()
            .keys()
            .map(|id| id.to_string())
            .collect()
    }

    /// The first place registered at `path` that stands there.
    pub(super) fn registered_at(&self, path: &str) -> Option<String> {
        let last = |place: &str| {
            let after = self.after.registrations.get(place);
            after
                .or_else(|| self.kept.registrations.get(place))?
                .clone()
        };
        let standing = self.makers(path).filter_map(|place| {
            let (number, at) = last(place)?;
            (at == path).then_some((number, place))
        });
        standing.min().map(|(_, place)| place.clone())
    }
}

/// The event `name` with the arguments `args`, read and held to its version's
/// file by the checkers that the store holds; a delivery's, through
/// weir-delivery's JSON (weir-delivery-alone-spells-a-deliverys-records).
fn checked(
    name: &str,
    args: &Value,
    checkers: &(impl Checkers + ?Sized),
) -> Result<Checked, String> {
    if DELIVERY_EVENTS.contains(&name) {
        return weir_delivery::json::read(&args.to_string())
            .map(Checked::Delivery)
            .map_err(|refused| format!("the event {name}, which {refused}"));
    }
    if host::NAMES.contains(&name) {
        return host::Event::read_by(name, args.clone(), checkers)
            .map(|event| Checked::Host(Box::new(event)))
            .map_err(|refused| refused.to_string());
    }
    Event::read_by(name, args.clone(), checkers)
        .map(|event| Checked::Drive(Box::new(event)))
        .map_err(|refused| refused.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use weir_resident::check::HeldCheckers;

    /// A change of the priority of the place numbered `n`, the log's event
    /// `n`.
    fn row(n: i64) -> livestore_core::Event {
        let schema = flume_events::v3::SCHEMA.files.iter();
        let (_, file) = schema
            .copied()
            .find(|(name, _)| *name == "PlacePriorityChanged")
            .expect("the event's schema");
        let file: Value = serde_json::from_str(file).expect("a schema is JSON");
        let mut args = file["examples"][0].clone();
        args["place"] = format!("{n:032x}").into();
        livestore_core::Event {
            name: "v3.PlacePriorityChanged".into(),
            args,
            seq_num: SeqNum::new(n, 0, 0),
            parent_seq_num: SeqNum::new(n - 1, 0, 0),
            client_id: "client".into(),
            session_id: "session".into(),
        }
    }

    /// drive-store-profile's "A border that moves during a read": the cloud
    /// confirms the second event once the border is read and before the rows
    /// are, so the read gives that event and does not keep it.
    #[test]
    fn the_border_is_read_before_the_rows() {
        let checkers = HeldCheckers::new(flume_events::checker);
        let confirmed = RefCell::new(1);
        let asked = RefCell::new(vec![]);
        let heads = || Heads {
            head: SeqNum::new(2, 0, 0),
            border: Some(SeqNum::new(*confirmed.borrow(), 0, 0)),
        };
        let rows = |after: i64| {
            asked.borrow_mut().push(after);
            *confirmed.borrow_mut() = 2;
            Ok((after + 1..=2).map(row).collect())
        };
        let mut kept = Kept::default();
        let gives = |kept: &Kept| (1..=2).all(|n| kept.count(&format!("{n:032x}")).0 == 1);

        kept.refresh("flume_a", &checkers, heads, rows)
            .expect("a read");
        assert!(gives(&kept), "the read gives both events");
        assert_eq!(kept.upto, 1, "the event is kept at a number that may move");
        kept.refresh("flume_a", &checkers, heads, rows)
            .expect("a read");
        assert!(gives(&kept), "the next read gives both events");
        assert_eq!(kept.upto, 2, "the settled event is not kept");
        kept.refresh("flume_a", &checkers, heads, rows)
            .expect("a read");
        assert_eq!(*asked.borrow(), [0, 1], "nothing moved since");
        let counts = ReadCounts {
            rows: 3,
            read_before: 1,
            checked: 3,
            given: 0,
        };
        assert_eq!(kept.counts(), counts);
    }

    /// The new words of a question are a fact of its place's state, and the
    /// question's other events of version 1 are none.
    #[test]
    fn a_questions_new_words_are_among_what_a_place_is_built_from() {
        let checkers = HeldCheckers::new(flume_events::checker);
        let of = |n: i64, name: &str| {
            let mut files = flume_events::v1::SCHEMA.files.iter().copied();
            let (_, file) = files
                .find(|(known, _)| *known == name)
                .expect("the event's schema");
            let file: Value = serde_json::from_str(file).expect("a schema is JSON");
            let mut event = row(n);
            event.name = format!("v1.{name}");
            event.args = file["examples"][0].clone();
            event.args["place"] = format!("{:032x}", 1).into();
            event
        };
        let heads = || Heads {
            head: SeqNum::new(2, 0, 0),
            border: None,
        };
        let mut kept = Kept::default();
        kept.refresh("flume_a", &checkers, heads, |_| {
            Ok(vec![
                of(1, "QuestionMovesChanged"),
                of(2, "QuestionWordsChanged"),
            ])
        })
        .expect("a read");
        let place = format!("{:032x}", 1);
        let deciding = kept.deciding(&place).expect("the place's events");
        let names: Vec<_> = deciding.iter().map(|event| event.name()).collect();
        assert_eq!(names, ["v1.QuestionWordsChanged"]);
        assert_eq!(kept.count(&place), (2, 1));
    }

    /// An event that does not read holds back the reads of its own place and
    /// no other's, and one that the schemas do not name is passed over, as
    /// the store's tables pass it over.
    #[test]
    fn an_event_that_does_not_read_holds_back_its_place_alone() {
        let checkers = HeldCheckers::new(flume_events::checker);
        let mut broken = row(2);
        broken.args["priority"] = "high".into();
        let mut unknown = row(3);
        unknown.name = "v99.PlacePriorityChanged".into();
        let heads = || Heads {
            head: SeqNum::new(3, 0, 0),
            border: None,
        };
        let mut kept = Kept::default();
        kept.refresh("flume_a", &checkers, heads, |_| {
            Ok(vec![row(1), broken, unknown])
        })
        .expect("a read");
        let [first, second, third] = [1, 2, 3].map(|n| format!("{n:032x}"));
        assert_eq!(kept.deciding(&first), Ok(vec![]));
        let refused = kept.deciding(&second).expect_err("the broken event");
        assert!(
            refused.starts_with("flume's store flume_a holds "),
            "{refused}"
        );
        assert_eq!(kept.count(&third), (0, 0));
        assert_eq!(kept.upto, 3);
    }

    /// The checkers of a store, the first ask of which panics.
    struct PanicsOnce(HeldCheckers, std::cell::Cell<bool>);

    impl Checkers for PanicsOnce {
        fn checker(
            &self,
            name: &str,
        ) -> Result<std::sync::Arc<flume_events::Checker>, flume_events::Refused> {
            assert!(self.1.replace(true), "the first check panics");
            self.0.checker(name)
        }
    }

    /// A read that panics as it checks a settled event loses none: flume host
    /// goes on after it, and the next read of the open store keeps the event.
    #[test]
    fn a_read_that_panics_loses_no_event() {
        let checkers = PanicsOnce(HeldCheckers::new(flume_events::checker), Default::default());
        let heads = || Heads {
            head: SeqNum::new(2, 0, 0),
            border: None,
        };
        let rows = |after: i64| Ok((after + 1..=2).map(row).collect());
        let mut kept = Kept::default();
        let read = std::panic::AssertUnwindSafe(|| kept.refresh("flume_a", &checkers, heads, rows));
        assert!(std::panic::catch_unwind(read).is_err(), "no panic");
        kept.refresh("flume_a", &checkers, heads, rows)
            .expect("the next read");
        for n in 1..=2 {
            assert_eq!(kept.count(&format!("{n:032x}")).0, 1, "the event {n}");
        }
        assert_eq!(kept.upto, 2);
    }
}
