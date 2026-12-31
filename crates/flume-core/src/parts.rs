//! Status in parts. A status is read in parts and put together from them:
//! one part for each place, one for each repository that its asker names, and
//! one for the host (flume-host-answers-status-from-the-status-it-keeps).
//!
//! Reading a place gives its [`PlacePart`]: its held state, each fact that
//! lives in it or its repository, and the moment of the read. The places
//! read together share one ask of each repository's merge queue and one
//! reading of each terminal. A place that does not read is a part too, with
//! why. A place that this computer registers no more has none.
//!
//! The host's part is read from the parts of every place, so it reads no
//! place and opens no repository. It counts each agent by its watch, as each
//! place's part does. A place whose part has another life of a start than
//! that watch now gives is read again with it, so the counts and the places
//! never disagree (one-observation-says-whether-a-starts-agent-lives).
//!
//! [`Engine::put_together`] gives the answer to one form of ask from the
//! parts. It works out what a place's status takes from other places and
//! from the deliveries, and calls no seam of a place. One status is one read
//! of every part, put together at once, and flume host keeps the parts
//! between its asks.
//!
//! The git of a finished place, one whose work is over ([`PlacePart::finished`]),
//! is read for an ask that shows it alone, and stands as it was read
//! ([`PlacePart::rests`]): a read of every place takes it from the parts that
//! it is given, while the place's held state is the same, and reads the
//! place's agents again. Its status says when it was read.
//!
//! No place's read stands before another's: flume host passes over one that
//! waits on a tool that does not answer ([`UnderWay`]). Its part then gives its
//! held state as it stands and the facts that were read of it last, and says
//! so ([`PlacePart::late`]).

use crate::answer::Ages;
use crate::base::{base_place, on_branch_in};
use crate::deliveries::AgentRead;
use crate::ends::is_tidied_at;
use crate::joined::{EveryPlace, FoundState, PlaceFound, SharedState};
use crate::observe::Seen;
use crate::pending::work_is_over;
use crate::repository::RepositoryPart;
use crate::status::{AgentFacts, CopiesReading, Elsewhere, OwnFacts};
use crate::under_way::{FactsFrom, UnderWay};
use crate::{side_by_side, Answer, Engine, HostStatus, PlaceStatus, UnreadPlace};
use flume_seams::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// One place as a read found it.
pub struct PlacePart {
    found: PlaceFound,
    /// What was read where the place lives; none for a place that does not
    /// read, and for one that a status of another place read the held state
    /// alone of, or its agents alone.
    own: Option<Arc<OwnFacts>>,
    /// Its agents, where a read took them alone.
    agents: Option<AgentFacts>,
    /// The facts read of it last and when, where the read took its agents
    /// alone.
    last: Option<(Arc<OwnFacts>, Seconds)>,
    read_at: Seconds,
}

impl PlacePart {
    /// Whether a tool that holds facts of the place has not answered, so the
    /// part gives those that were read last.
    pub fn late(&self) -> bool {
        self.own.as_ref().is_some_and(|own| own.late.is_some())
    }

    /// The part as it stands, saying that nothing of the place was read since:
    /// a tool did not answer the read of every part.
    pub fn as_read_last(&self) -> PlacePart {
        let mut own = self.own.clone().or_else(|| {
            let (last, _) = self.last.as_ref()?;
            Some(last.clone())
        });
        if let Some(own) = own.as_mut().filter(|own| own.late.is_none()) {
            let since = match &self.own {
                Some(_) => Some(self.read_at),
                None => self.last.as_ref().map(|(_, at)| *at),
            };
            Arc::make_mut(own).as_of(since, false);
        }
        PlacePart {
            own,
            agents: self.agents.clone(),
            found: self.found.clone(),
            last: self.last.clone(),
            read_at: self.read_at,
        }
    }

    /// The part, whose terminal was not read for it, with where `shown` gives
    /// that its clues show.
    pub fn shown_as(&self, shown: &PlacePart) -> PlacePart {
        let mut own = self.own.clone();
        if let (Some(own), Some(shown)) = (&mut own, &shown.own) {
            let clues = &mut Arc::make_mut(own).status.clues;
            if let (Some(clues), Some(shown)) = (clues, &shown.status.clues) {
                clues.shown_at.clone_from(&shown.shown_at);
            }
        }
        PlacePart {
            own,
            agents: self.agents.clone(),
            found: self.found.clone(),
            last: None,
            read_at: self.read_at,
        }
    }

    /// The facts read of the place last, and when.
    fn facts_read(&self) -> Option<(&Arc<OwnFacts>, Seconds)> {
        let own = self.own.as_ref().map(|own| (own, self.read_at));
        own.or_else(|| self.last.as_ref().map(|(own, at)| (own, *at)))
    }

    /// The place's path, or none where its own records do not read.
    pub fn place(&self) -> Option<&PlaceId> {
        self.found.place.as_ref()
    }

    /// The folder of the place's repository, none where the place does not
    /// read.
    pub fn repository(&self) -> Option<&str> {
        self.held().map(|held| held.place.repository.as_str())
    }

    /// Whether a change in the merge queue of its repository can move it.
    pub fn moved_by_its_merge_queue(&self) -> bool {
        self.held()
            .is_some_and(|held| crate::pending::moved_by_its_merge_queue(held))
    }

    /// Whether the place's work is over with nothing of it open.
    pub fn finished(&self) -> bool {
        self.held().is_some_and(|held| work_is_over(held))
    }

    /// Whether what the part gives of git is of the same read as `other`'s.
    pub fn of_one_read(&self, other: &PlacePart) -> bool {
        match (&self.own, &other.own) {
            (Some(own), Some(other)) => Arc::ptr_eq(own, other),
            _ => false,
        }
    }

    /// Whether the place is finished and each fact of it was read. Such a part
    /// stands until something names the place
    /// (flume-host-answers-status-from-the-status-it-keeps).
    pub fn rests(&self) -> bool {
        self.own.is_some() && !self.late() && self.finished()
    }

    /// Whether the part serves the place `found` as it stands now: it rests,
    /// and the held state is the one that it was read with.
    fn stands_for(&self, found: &PlaceFound) -> bool {
        self.rests() && (self.held().zip(found.held())).is_some_and(|(read, now)| **read == **now)
    }

    /// Whether each fact of the place was read, or it does not read.
    fn whole(&self) -> bool {
        self.own.is_some() || self.held().is_none()
    }

    /// Whether a status of the place at `place` can show it: it stands there,
    /// or is a tidied one kept for it.
    pub fn shows(&self, place: &PlaceId) -> bool {
        self.place() == Some(place) || self.held().is_some_and(|held| is_tidied_at(held, place))
    }

    fn agents(&self) -> Option<AgentFacts> {
        let own = || self.own.as_ref().map(|own| own.agents());
        self.agents.clone().or_else(own)
    }

    fn held(&self) -> Option<&SharedState> {
        self.found.held()
    }
}

/// The host as a read found it.
pub struct HostPart {
    status: HostStatus,
    read_at: Seconds,
}

/// The parts of a status: each place by its id in the stores, each repository
/// by its folder, and the host. A clone shares each part.
#[derive(Clone, Default)]
pub struct StatusParts {
    pub places: BTreeMap<String, Arc<PlacePart>>,
    pub repositories: BTreeMap<String, Arc<RepositoryPart>>,
    pub host: Option<Arc<HostPart>>,
}

impl StatusParts {
    /// The places, by their ids, that a status of `place`, or of every place
    /// for none, shows and whose facts are still to read: a status of another
    /// place read their agents alone.
    pub fn due<'a>(&'a self, place: Option<&'a PlaceId>) -> impl Iterator<Item = &'a String> {
        let due = self
            .places
            .iter()
            .filter(move |(_, part)| !part.whole() && place.is_none_or(|place| part.shows(place)));
        due.map(|(id, _)| id)
    }

    /// The parts of the places in order of their paths, those of no known
    /// path first.
    fn in_order(&self) -> Vec<&Arc<PlacePart>> {
        let mut places: Vec<_> = self.places.values().collect();
        places.sort_by_key(|part| part.place());
        places
    }

    /// Why no part of a place that reads stands at `place`: a place there
    /// does not read, or none stands.
    fn no_place(&self, place: &PlaceId) -> String {
        let mut unread = self
            .places
            .values()
            .filter_map(|part| match &part.found.state {
                FoundState::Unread { why, .. } if part.place() == Some(place) => Some(why),
                _ => None,
            });
        match unread.next() {
            Some(why) => format!("the place {place} cannot be read: {why}"),
            None => format!("no place {place} stands on this host"),
        }
    }

    /// Every place, as [`crate::joined::Joined::every_place`] reads them.
    fn every(&self) -> EveryPlace {
        let places = self.in_order().into_iter();
        EveryPlace::of(places.map(|part| part.found.clone()).collect())
    }
}

/// The places that a read of parts reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlacesAsked {
    /// Every place that this computer registers, but each whose work is over
    /// and whose part in what the read is given stands for it.
    Every,
    /// Those of these ids in the stores.
    These(BTreeSet<String>),
}

impl Default for PlacesAsked {
    fn default() -> PlacesAsked {
        PlacesAsked::These(BTreeSet::new())
    }
}

/// The finished places of which a read of parts reads git, where it names no
/// one place in [`PartsAsked::only`]. Of each other one it reads what flume
/// holds and its agents, and the next ask that shows it reads its git
/// (flume-host-answers-status-from-the-status-it-keeps).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum FinishedAsked {
    /// Each that it reads, for an ask of every place.
    #[default]
    Each,
    /// The one place that an ask names.
    Of(PlaceId),
    /// None, for the start and each round of flume host.
    None,
}

/// How a read of parts reads a repository.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RepositoryAsked {
    /// All of it.
    Whole,
    /// What its merge queue answers, and what its commit gives only where its
    /// default branch stands at another one than its part was read at.
    Heard,
}

/// What a read of parts reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PartsAsked {
    pub places: PlacesAsked,
    /// The one place that the status shows, none for every place: of each
    /// other place that it reads, it reads the held state and the agents
    /// alone, which the host's part shows.
    pub only: Option<PlaceId>,
    /// The finished places whose git it reads, where `only` names no place.
    pub finished: FinishedAsked,
    /// Each repository to read, by its folder.
    pub repositories: BTreeMap<String, RepositoryAsked>,
    /// Whether the host's part is read, from every place's part.
    pub host: bool,
}

/// One form of ask of a status.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Form {
    /// The one place asked for, none for every place.
    pub place: Option<PlaceId>,
    /// Whether each place's line alone is asked for.
    pub line: bool,
    /// Each repository asked for beside the places.
    pub repositories: Vec<String>,
}

/// The places whose facts a status reads.
enum Facts<'a> {
    Every,
    /// The place at this path, or the tidied ones kept for it.
    Of(&'a PlaceId),
    /// As `Of`, with the agents of each other place, which the host's part
    /// gives.
    Shown(&'a PlaceId),
    /// Every place that is not finished, and the finished one of an ask's
    /// place, with the agents of each other.
    Unfinished(Option<&'a PlaceId>),
}

impl Engine {
    /// Status of the place, or of every place on the host; a place tidied
    /// whose document stays for its pending ends among them. Every place is
    /// read once for the whole answer, and the reading goes with it. A status
    /// of one place reads the held state alone of each other
    /// (status-reads-each-fact-where-it-lives-and-changes-nothing).
    pub fn status(&self, place: Option<&PlaceId>) -> Answer {
        self.status_of(place, &[])
    }

    /// Status of one place or every place, and of the host, with each of
    /// `repositories` read beside them, all that it asks of the merge
    /// queue and the host's fetcher answered by one moment
    /// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
    pub fn status_of(&self, place: Option<&PlaceId>, repositories: &[String]) -> Answer {
        // The named place first, so one tidied between the two reads is
        // found by one of them.
        let named = place.and_then(|place| self.store.find_at(place));
        let mut found = self.store.find_every();
        if let Some(named) = named {
            found.retain(|of| of.id != named.id);
            found.push(named);
        }
        let asked = PartsAsked {
            places: PlacesAsked::Every,
            only: None,
            finished: FinishedAsked::Each,
            repositories: repositories
                .iter()
                .map(|repository| (repository.clone(), RepositoryAsked::Whole))
                .collect(),
            host: true,
        };
        let facts = place.map_or(Facts::Every, Facts::Of);
        let parts = self.read_found(
            StatusParts::default(),
            found,
            &facts,
            &asked,
            &UnderWay::whole(),
        );
        let form = Form {
            place: place.cloned(),
            line: false,
            repositories: repositories.to_vec(),
        };
        self.put_together(&parts, &form)
    }

    /// `kept` with each part that `asked` names read again: a place that this
    /// computer registers no more has no part then, and every place read
    /// leaves none that is not registered. Every place read takes the part of
    /// `kept` of each whose work is over, as [`PlacePart::rests`] says, so a
    /// caller that wants one read again leaves it out of `kept`. All that it asks of the merge
    /// queue and the host's fetcher is answered by one moment.
    pub fn read_parts(&self, kept: &StatusParts, asked: &PartsAsked) -> StatusParts {
        self.read_parts_by(kept, asked, &UnderWay::whole())
    }

    /// [`Engine::read_parts`], which passes over the places that `under` names
    /// and tells it of each other as it asks for its facts
    /// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
    pub fn read_parts_by(
        &self,
        kept: &StatusParts,
        asked: &PartsAsked,
        under: &UnderWay,
    ) -> StatusParts {
        let mut kept = kept.clone();
        let found = match &asked.places {
            PlacesAsked::Every => {
                let mut was = std::mem::take(&mut kept.places);
                let mut found = self.store.find_every();
                // The git of a finished place stands as read, and its agents
                // are read again. One whose agent started or ended since is
                // read as any other.
                let mut rest = vec![];
                found.retain(|of| match was.remove(&of.id) {
                    Some(part) if part.stands_for(of) && !self.life_moved(&part) => {
                        rest.push((of.clone(), part));
                        false
                    }
                    _ => true,
                });
                let rest = side_by_side(&rest, |(found, part)| PlacePart {
                    found: found.clone(),
                    own: part.own.clone(),
                    agents: found.held().map(|held| self.agent_facts(held)),
                    last: None,
                    read_at: part.read_at,
                });
                let rest = rest.into_iter();
                let rest = rest.map(|part| (part.found.id.clone(), Arc::new(part)));
                kept.places.extend(rest);
                found
            }
            PlacesAsked::These(ids) => ids
                .iter()
                .filter_map(|id| {
                    kept.places.remove(id);
                    self.store.find_id(id)
                })
                .collect(),
        };
        let facts = match (&asked.only, &asked.finished) {
            (Some(only), _) => Facts::Shown(only),
            (None, FinishedAsked::Each) => Facts::Every,
            (None, FinishedAsked::Of(only)) => Facts::Unfinished(Some(only)),
            (None, FinishedAsked::None) => Facts::Unfinished(None),
        };
        self.read_found(kept, found, &facts, asked, under)
    }

    /// `parts` with the places `found`, whose facts `facts` says to read, and
    /// with the repositories and the host that `asked` names.
    fn read_found(
        &self,
        mut parts: StatusParts,
        found: Vec<PlaceFound>,
        facts: &Facts<'_>,
        asked: &PartsAsked,
        under: &UnderWay,
    ) -> StatusParts {
        // One read observes each start's life once, whatever reads it: its
        // places' agents, the counts of room and the bases' counts
        // (one-observation-says-whether-a-starts-agent-lives).
        let seen = Arc::new(Seen::default());
        let _seeing = self.seeing(seen.clone());
        let named: Vec<(&String, &RepositoryAsked)> = asked.repositories.iter().collect();
        let halves = side_by_side(&named, |(repository, asked)| {
            let part = parts.repositories.get(*repository);
            let committed = part
                .filter(|part| **asked == RepositoryAsked::Heard && self.stands_at_its_commit(part))
                .map(|part| part.committed.clone());
            let committed = committed.unwrap_or_else(|| Arc::new(self.committed(repository)));
            self.queued_half(repository, committed)
        });
        let bindings: Vec<(&str, &BindingHeld)> = halves
            .iter()
            .map(|half| (half.repository.as_str(), &half.committed.binding))
            .collect();
        let (mut fresh, copies) = self.read_places(found, facts, &bindings, under);
        let now = self.host.now();
        for (half, copies) in halves.into_iter().zip(copies) {
            let repository = half.repository.clone();
            let part = half.part(copies, now);
            parts.repositories.insert(repository, Arc::new(part));
        }
        if asked.host {
            // A place whose part has another life of a start than its watch
            // gives now is read again, so the counts agree with it.
            let moved = self
                .moved_lives(&parts)
                .into_iter()
                .filter_map(|id| {
                    parts.places.remove(&id);
                    self.store.find_id(&id)
                })
                .collect();
            let facts = match facts {
                Facts::Shown(id) => Facts::Shown(id),
                Facts::Unfinished(id) => Facts::Unfinished(*id),
                Facts::Every | Facts::Of(_) => Facts::Every,
            };
            let (moved, _) = self.read_places(moved, &facts, &[], under);
            fresh.extend(moved);
        }
        let host = self.read_shown_and_host(&parts, &mut fresh, &seen, asked.host);
        let fresh = fresh.into_iter();
        parts
            .places
            .extend(fresh.map(|part| (part.found.id.clone(), Arc::new(part))));
        parts.host = host.map(Arc::new).or(parts.host);
        parts
    }

    /// The parts of the places `found`, but where a terminal shows their
    /// clues, and the copies of each repository of `bindings`, all that they
    /// ask of one repository's merge queue in one read.
    fn read_places(
        &self,
        mut found: Vec<PlaceFound>,
        facts: &Facts<'_>,
        bindings: &[(&str, &BindingHeld)],
        under: &UnderWay,
    ) -> (Vec<PlacePart>, Vec<CopiesReading>) {
        found.sort_by(|one, other| one.place.cmp(&other.place));
        let held: Vec<_> = found.iter().map(PlaceFound::held).collect();
        let read: Vec<bool> = match facts {
            Facts::Every => held.iter().map(Option::is_some).collect(),
            Facts::Of(id) | Facts::Shown(id) => named(&held, id),
            Facts::Unfinished(id) => {
                let named = id.map_or(vec![false; held.len()], |id| named(&held, id));
                let each = held.iter().zip(named);
                each.map(|(held, named)| named || held.is_some_and(|held| !work_is_over(held)))
                    .collect()
            }
        };
        // One passed over is asked for nothing, so its facts are kept.
        let read: Vec<bool> = (found.iter().zip(read))
            .map(|(of, read)| read || (of.held().is_some() && under.passes(&of.id)))
            .collect();
        let agents_alone = matches!(facts, Facts::Shown(_) | Facts::Unfinished(_));
        let others: Vec<_> = (held.iter().zip(&read))
            .map(|(held, read)| held.filter(|_| agents_alone && !read))
            .collect();
        let agents = side_by_side(&others, |held| held.map(|held| self.agent_facts(held)));
        let read_at = self.host.now();
        let whole: Vec<&PlaceFound> = (found.iter().zip(&read))
            .filter_map(|(of, read)| (*read && of.held().is_some()).then_some(of))
            .collect();
        let held: Vec<&HeldState> = whole
            .iter()
            .filter_map(|of| of.held().map(|held| &**held))
            .collect();
        // One pass over them, so each one's history is read once.
        let _pass = self.history.pass(held.iter().map(|held| &held.place));
        let mut reads = self.repository_reads(&held, bindings, under.until());
        let asks: Vec<_> = (whole.iter().zip(&held))
            .enumerate()
            .map(|(at, (of, held))| (*of, *held, reads.places.remove(&at).unwrap_or_default()))
            .collect();
        let asked = asks.iter().filter(|(of, ..)| !under.passes(&of.id));
        under.to_ask(asked.map(|(of, held, _)| (of.id.clone(), asks_its_claims(held))));
        let mut own = side_by_side(&asks, |(of, held, read)| {
            let facts = |from| Arc::new(self.own_facts(held, read.clone(), under.until(), from));
            if under.passes(&of.id) {
                let last = under.last(&of.id).and_then(|part| part.facts_read());
                return Some(facts(FactsFrom::Last(last.map(|(own, at)| (&**own, at)))));
            }
            if !under.begins(&of.id) {
                return None;
            }
            let own = facts(FactsFrom::Tools);
            under.ends(&of.id, || PlacePart {
                own: Some(own.clone()),
                agents: None,
                found: (*of).clone(),
                last: None,
                read_at,
            });
            Some(own)
        })
        .into_iter();
        drop((asks, held, whole));
        let found = found.into_iter().zip(read).zip(agents);
        let parts = found.map(|((found, read), agents)| {
            let last = || {
                let (own, at) = under.last(&found.id)?.facts_read()?;
                Some((own.clone(), at))
            };
            PlacePart {
                last: if read { None } else { last() },
                own: read.then(|| own.next()).flatten().flatten(),
                agents,
                found,
                read_at,
            }
        });
        (parts.collect(), reads.named)
    }

    /// The places of `parts` with a start whose life is another than the one
    /// in its place's part, by their ids: what the starts' watches heard
    /// since. It reads no place.
    pub(crate) fn moved_lives(&self, parts: &StatusParts) -> Vec<String> {
        let places = parts.places.iter();
        places
            .filter(|(_, part)| self.life_moved(part))
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// Whether a start of the place of `part` has another life than the part
    /// gives.
    fn life_moved(&self, part: &PlacePart) -> bool {
        let (Some(held), Some(read)) = (part.found.held(), part.agents()) else {
            return false;
        };
        let mut starts = held.stages.iter().filter_map(|stage| stage.start.as_ref());
        starts.any(|start| {
            let life = read.lives.iter().find(|(of, _)| *of == start.identity);
            life.is_some_and(|(_, life)| self.life(&held.place.id, start).differs(life))
        })
    }

    /// One reading of each terminal: where it shows the clues of each place
    /// of `fresh`, given to its part, and, where `host` asks for it, what the
    /// host's part gives of the terminals. Then the host's part, from the
    /// parts of every place, those of `parts` and of `fresh`. It reads no
    /// place and no repository
    /// (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
    fn read_shown_and_host(
        &self,
        parts: &StatusParts,
        fresh: &mut [PlacePart],
        seen: &Seen,
        host: bool,
    ) -> Option<HostPart> {
        let read_at = self.host.now();
        let mut found: Vec<PlaceFound> = vec![];
        let mut states: BTreeMap<PlaceId, AgentState> = BTreeMap::new();
        let mut whole: BTreeMap<String, Observation> = BTreeMap::new();
        let mut agents: BTreeMap<PlaceId, AgentRead> = BTreeMap::new();
        if host {
            let every = parts.places.values().map(|part| &**part).chain(&*fresh);
            for part in every {
                found.push(part.found.clone());
                let (Some(held), Some(read)) = (part.held(), part.agents()) else {
                    continue;
                };
                let place = held.place.id.clone();
                if let Some(first) = read.first {
                    states.insert(place.clone(), first.state);
                    whole.insert(first.identity, first.observation);
                }
                agents.extend(read.agent.map(|read| (place, read)));
            }
            found.sort_by(|one, other| one.place.cmp(&other.place));
        }
        let every = EveryPlace::of(found);
        let shown = fresh
            .iter_mut()
            .filter_map(|part| match (&part.found.state, &mut part.own) {
                (FoundState::Held(held), Some(own)) => {
                    Some((&**held, &mut Arc::make_mut(own).status))
                }
                _ => None,
            })
            .collect();
        let terminals = self.read_terminals(shown, host.then_some((&every.held[..], &states)));
        let terminals = terminals?;
        let queue = self.queue_seen(&every.held, seen);
        let owing = self.owing();
        let status = self.host_status(&queue, &every, terminals, &whole, &owing, &agents);
        Some(HostPart { status, read_at })
    }

    /// The answer to `form` from `parts`: of each place, what its part holds
    /// and what the other places, the deliveries and the host give of it. It
    /// calls no seam of a place, and asks no merge queue anything. Each age
    /// is the part's own and the time since its read.
    pub fn put_together(&self, parts: &StatusParts, form: &Form) -> Answer {
        let now = self.host.now();
        let every = parts.every();
        let unread = |part: &PlacePart| {
            let held = part.held().filter(|_| part.own.is_none())?;
            Some((held.place.id.to_string(), NOT_YET_READ.to_string()))
        };
        let asked: Vec<&Arc<PlacePart>> = match &form.place {
            None => parts.in_order(),
            Some(id) => {
                let places = parts.in_order();
                let held: Vec<_> = places.iter().map(|part| part.held()).collect();
                let named = named(&held, id).into_iter();
                let asked: Vec<_> = (places.into_iter().zip(named))
                    .filter_map(|(part, named)| named.then_some(part))
                    .collect();
                if asked.is_empty() {
                    return Answer::refused(parts.no_place(id));
                }
                if let Some((place, why)) = asked.iter().find_map(|part| unread(part)) {
                    return Answer::refused(format!("the place {place} cannot be read: {why}"));
                }
                asked
            }
        };
        let owing = self.owing();
        let host = parts.host.as_deref();
        let queued = host.map_or(&[][..], |host| &host.status.queue);
        let places = side_by_side(&asked, |part| {
            let (held, own) = (part.found.held()?, part.own.as_ref()?);
            let elsewhere = Elsewhere {
                on_branch: base_place(&held.place.kind)
                    .then(|| on_branch_in(&every.held, &held.place)),
                owing: &owing,
                queued,
            };
            let mut status = self.place_together(held, own, elsewhere);
            status.older(now.saturating_sub(part.read_at));
            status.read_at = part.rests().then_some(part.read_at);
            Some(status)
        });
        let places: Vec<PlaceStatus> = places.into_iter().flatten().collect();
        if form.line {
            let lines = places.into_iter().map(|status| status.line).collect();
            return Answer::Lines { lines };
        }
        let mut status = host.map(|host| host.status.clone()).unwrap_or_default();
        status.older(now.saturating_sub(host.map_or(now, |host| host.read_at)));
        // A stage's reason and its entry's are one, as its start asks now.
        for queued in &mut status.queue {
            let held = every.held.iter().find(|held| held.place.id == queued.place);
            let index = held.and_then(|held| {
                let mut stages = held.stages.iter();
                stages.position(|stage| stage.name == queued.stage)
            });
            let asking = index.map(|index| (queued.place.clone(), index));
            if let Some((wants, _)) = asking.and_then(|of| self.unread_contexts.asking(&of)) {
                queued.wants = wants.after(&queued.wants);
            }
        }
        status.unread_places = every
            .unread
            .into_iter()
            .chain(asked.iter().filter_map(|part| unread(part)))
            .map(|(place, reason)| UnreadPlace { place, reason })
            .collect();
        let repositories = form.repositories.iter();
        let repositories = repositories
            .filter_map(|repository| parts.repositories.get(repository))
            .map(|part| {
                let mut status = part.status();
                status.older(now.saturating_sub(part.read_at));
                status
            })
            .collect();
        Answer::Status {
            places,
            host: status,
            repositories,
        }
    }
}

/// Why a status gives no facts of a place that flume holds.
const NOT_YET_READ: &str = "a tool that flume host asks about it has not answered yet";

/// Whether a read of the facts of `held` asks the claim store: its current
/// stage, which delivers claims, has started.
fn asks_its_claims(held: &HeldState) -> bool {
    let started = held.current.filter(|at| held.stages[*at].start.is_some());
    started.is_some_and(|at| held.declared(at).proposes())
}

/// Which of the places `held`, each none where it does not read, the path
/// `id` names: the one that stands there, and otherwise each tidied one kept
/// for it.
fn named(held: &[Option<&SharedState>], id: &PlaceId) -> Vec<bool> {
    let which = |is: &dyn Fn(&HeldState) -> bool| -> Vec<bool> {
        let each = held.iter();
        each.map(|held| held.is_some_and(|held| is(held))).collect()
    };
    let there = which(&|held| held.place.id == *id);
    match there.contains(&true) {
        true => there,
        false => which(&|held| is_tidied_at(held, id)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::telemetry::tests::{World, REPOSITORY};
    use crate::CopiesStatus;
    use flume_fakes::commit;

    /// Another repository than the world's own.
    const NAMED: &str = "/named";

    fn read(world: &World, kept: &StatusParts, asked: &PartsAsked) -> StatusParts {
        world.engine().read_parts(kept, asked)
    }

    /// Every part of the world's places, and of `repositories`.
    fn every(world: &World, repositories: &[&str]) -> StatusParts {
        let whole = |of: &&str| (of.to_string(), RepositoryAsked::Whole);
        let asked = PartsAsked {
            places: PlacesAsked::Every,
            only: None,
            finished: FinishedAsked::Each,
            repositories: repositories.iter().map(whole).collect(),
            host: true,
        };
        read(world, &StatusParts::default(), &asked)
    }

    fn places(ids: &[&str]) -> PartsAsked {
        PartsAsked {
            places: PlacesAsked::These(ids.iter().map(|id| id.to_string()).collect()),
            host: true,
            ..PartsAsked::default()
        }
    }

    /// The id in the stores of the place at `place`.
    fn id_of(world: &World, place: &PlaceId) -> String {
        let found = world.engine().store.find_at(place);
        found.expect("the place stands").id
    }

    fn status(answer: Answer) -> (Vec<PlaceStatus>, HostStatus) {
        match answer {
            Answer::Status { places, host, .. } => (places, host),
            other => panic!("no status: {other:?}"),
        }
    }

    /// Each call of a seam that the world's places, their repositories and
    /// their agents were read by.
    fn calls(world: &World) -> Vec<String> {
        let logs = [
            world.place.log.calls(),
            world.history.log.calls(),
            world.queue.log.calls(),
            world.agent.log.calls(),
            world.kinds.log.calls(),
            world.fetcher.log.calls(),
        ];
        logs.into_iter().flatten().collect()
    }

    fn clear(world: &World) {
        world.place.log.clear();
        world.history.log.clear();
        world.queue.log.clear();
        world.agent.log.clear();
        world.kinds.log.clear();
        world.fetcher.log.clear();
        world.terminal.log.clear();
    }

    /// The world's kind `bolt`, which lands and has no stages.
    fn with_bolts(world: &World) {
        let read = world.kinds.read_kinds(REPOSITORY, &Revision::new("any"));
        let KindsRead::Read { mut kinds, .. } = read else {
            panic!("the world's kinds");
        };
        let bolt = Kind {
            name: "bolt".into(),
            branch_prefix: "bolt".into(),
            stages: vec![],
            ..kinds[0].clone()
        };
        kinds.push(bolt);
        world.kinds.set_kinds(REPOSITORY, kinds);
    }

    fn launch(world: &World, kind: &str, name: &str, base: &str) -> PlaceId {
        let answer = world.engine().launch(&Launch {
            repository: REPOSITORY.into(),
            kind: kind.into(),
            name: name.into(),
            base: base.into(),
            brief: (kind == "fix").then(|| "mend it".to_string()),
            ..Launch::default()
        });
        assert!(matches!(answer, Answer::Launched { .. }), "{answer:?}");
        let location = flume_fakes::place_location(REPOSITORY, &format!("{kind}--{name}"));
        PlaceId::new(location)
    }

    /// The scenario "A place launched on a base place's branch".
    #[test]
    fn a_base_place_gives_a_new_place_without_being_read() {
        let world = World::new();
        with_bolts(&world);
        let bolt = launch(&world, "bolt", "spring", "main");
        let kept = every(&world, &[]);
        let fix = launch(&world, "fix", "one", "bolt/spring");
        let kept = read(&world, &kept, &places(&[&id_of(&world, &fix)]));
        clear(&world);
        let form = Form::default();
        let (given, _) = status(world.engine().put_together(&kept, &form));
        assert_eq!(calls(&world), Vec::<String>::new(), "the seams called");
        let of = |place: &PlaceId| given.iter().find(|status| status.place == *place);
        let bolt = of(&bolt).expect("the base place");
        assert_eq!(bolt.on_branch, Some(vec![fix.clone()]));
        assert!(of(&fix).is_some(), "the place launched");
        assert_eq!(
            Answer::Status {
                places: given,
                host: HostStatus::default(),
                repositories: vec![]
            }
            .ageless(),
            {
                let (places, _) = status(world.engine().status(None));
                Answer::Status {
                    places,
                    host: HostStatus::default(),
                    repositories: vec![],
                }
                .ageless()
            },
            "as one whole read gives them"
        );
    }

    /// The counts agree with the places on a start whose exit its watch heard
    /// since its place was read (one-observation-says-whether-a-starts-agent-lives).
    #[test]
    fn the_hosts_part_reads_no_place_and_names_each_exit() {
        let world = World::new();
        let one = world.launch("one");
        let two = world.launch("two");
        let kept = every(&world, &[]);
        let engine = world.engine();
        assert_eq!(engine.moved_lives(&kept), Vec::<String>::new());
        clear(&world);
        let host = read(&world, &kept, &places(&[]));
        assert_eq!(calls(&world), Vec::<String>::new(), "the seams called");
        let running = |parts: &StatusParts| {
            let (places, host) = status(world.engine().put_together(parts, &Form::default()));
            let stopped = places
                .iter()
                .filter(|place| {
                    place
                        .agent
                        .as_ref()
                        .is_some_and(|agent| agent.observation.exited())
                })
                .map(|place| place.place.clone())
                .collect::<Vec<_>>();
            (host.running, stopped)
        };
        assert_eq!(running(&host), (2, vec![]));

        let held = world.store.held(&two).expect("the place");
        let identity = held.stages[0]
            .start
            .as_ref()
            .expect("a start")
            .identity
            .clone();
        world.terminal.send_exit(&identity, Exit::Ended);
        assert_eq!(engine.moved_lives(&kept), vec![id_of(&world, &two)]);
        clear(&world);
        let host = read(&world, &kept, &places(&[]));
        assert_eq!(running(&host), (1, vec![two.clone()]), "the exit shows");
        let read: Vec<String> = calls(&world);
        assert!(
            read.iter().any(|call| call.contains("fix--two"))
                && !read
                    .iter()
                    .any(|call| call.contains("fix--one") || call.contains("fix/one")),
            "{read:?}"
        );
        assert!(Arc::ptr_eq(
            &kept.places[&id_of(&world, &one)],
            &host.places[&id_of(&world, &one)]
        ));
    }

    /// The scenario "The default branch stands and then moves".
    #[test]
    fn a_repositorys_part_stands_at_its_commit() {
        let world = World::new();
        let held = |revision: Revision, from| BindingHeld::Read {
            branch: "main".into(),
            revision,
            from,
            declaration: None,
            binding: Binding::default(),
        };
        let head = |repository: &str| world.git.branch_head(repository, "main").expect("a head");
        // One whose copy holds origin's branch, and one with no origin.
        world.git.init(NAMED, "main");
        world.git.set_origin(NAMED, "main", &head(NAMED));
        let own = head(REPOSITORY);
        world
            .kinds
            .set_binding_held(NAMED, held(head(NAMED), HeldFrom::Origin));
        world
            .kinds
            .set_binding_held(REPOSITORY, held(own, HeldFrom::Local));
        let unread = "/unread";
        world.kinds.set_binding_held(
            unread,
            BindingHeld::CouldNotRead {
                reason: "no default branch".into(),
            },
        );
        let all = [NAMED, REPOSITORY, unread];
        let kept = every(&world, &all);
        let heard = |kept: &StatusParts| {
            let heard = |of: &&str| (of.to_string(), RepositoryAsked::Heard);
            let asked = PartsAsked {
                repositories: all.iter().map(heard).collect(),
                ..PartsAsked::default()
            };
            world.kinds.log.clear();
            let next = read(&world, kept, &asked);
            let mut bindings = world.kinds.log.calls();
            bindings.retain(|call| call.starts_with("read_binding_held "));
            bindings.sort();
            (next, bindings)
        };
        let bindings = |of: &[&str]| -> Vec<String> {
            of.iter()
                .map(|of| format!("read_binding_held {of}"))
                .collect()
        };
        let (kept, read) = heard(&kept);
        assert_eq!(read, bindings(&[unread]), "no commit moved");

        // The repository's own branch moves, which its copy of origin's
        // outranks in the one, and which the other's binding is read at.
        world.git.commit(NAMED, "main", &["a.rs"]);
        world.git.commit(REPOSITORY, "main", &["a.rs"]);
        let (kept, read) = heard(&kept);
        assert_eq!(
            read,
            bindings(&[REPOSITORY, unread]),
            "its own branch moved"
        );
        world.git.set_origin(NAMED, "main", &head(NAMED));
        let (_, read) = heard(&kept);
        assert!(
            read.contains(&format!("read_binding_held {NAMED}")),
            "{read:?}"
        );
    }

    /// The scenario "A document put together", for each form of ask, with ages
    /// 30 seconds after the read.
    #[test]
    fn each_form_of_ask_is_put_together_from_the_parts() {
        let world = World::new();
        world.launch("one");
        let two = world.launch("two");
        let began = world.host.now();
        let copies = CopiesRead::Read {
            copies: vec![RemoteCopy {
                remote: "origin".into(),
                began: Some(flume_seams::rfc3339_of(began)),
                ended: None,
                refused: None,
            }],
        };
        world.queue.set_copies(REPOSITORY, copies);
        world.kinds.set_binding_held(
            REPOSITORY,
            BindingHeld::Read {
                branch: "main".into(),
                revision: commit(1),
                from: HeldFrom::Local,
                declaration: None,
                binding: Binding {
                    merge_queue: Some("queue".into()),
                    ..Binding::default()
                },
            },
        );
        world.host.advance(5);
        let kept = every(&world, &[REPOSITORY]);
        world.host.advance(30);
        clear(&world);
        let engine = world.engine();
        let named = Form {
            repositories: vec![REPOSITORY.into()],
            ..Form::default()
        };
        let one = Form {
            place: Some(two.clone()),
            ..Form::default()
        };
        let lines = Form {
            line: true,
            ..Form::default()
        };
        let line = Form {
            line: true,
            ..one.clone()
        };
        let forms = [&Form::default(), &named, &one, &lines, &line];
        let given = forms.map(|form| engine.put_together(&kept, form));
        let nowhere = Form {
            place: Some(PlaceId::new("/nowhere")),
            ..Form::default()
        };
        assert_eq!(
            engine.put_together(&kept, &nowhere).refusal(),
            engine.status(nowhere.place.as_ref()).refusal(),
            "a place that does not stand"
        );
        let mut whole = [
            engine.status(None),
            engine.status_of(None, &named.repositories),
            engine.status(Some(&two)),
            engine.lines(None),
            engine.lines(Some(&two)),
        ];
        // The core's status of one place reads the held state alone of the
        // other, so its host's part says less of that one's agent than the
        // parts do.
        let of_one = Answer::Status {
            places: status(whole[2].clone()).0,
            host: status(whole[0].clone()).1,
            repositories: vec![],
        };
        whole[2] = of_one;
        assert_eq!(
            given.each_ref().map(|answer| answer.to_json()),
            whole.map(|answer| answer.to_json())
        );
        let ages: Vec<Option<Seconds>> = match &given[1] {
            Answer::Status {
                places,
                repositories,
                ..
            } => {
                let places = places.iter().map(|place| &place.copies);
                places
                    .chain(repositories.iter().map(|repository| &repository.copies))
                    .map(|copies| match copies {
                        Some(CopiesStatus::Read(copies)) => copies[0].age,
                        other => panic!("no copies: {other:?}"),
                    })
                    .collect()
            }
            other => panic!("no status: {other:?}"),
        };
        assert_eq!(ages, vec![Some(35); 3]);
    }
}
