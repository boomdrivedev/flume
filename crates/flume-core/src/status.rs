//! Status of one place or every place. Every fact of a deliverable, a
//! change or a submission is read where it lives when asked, at one head
//! per place, and nothing is written, sent or started
//! (status-reads-each-fact-where-it-lives-and-changes-nothing). A
//! repository is read as the host's copy holds it, with no call to a
//! remote, and each place gives the age of each copy of its repository
//! that its merge queue keeps, or the host's fetcher where it binds none
//! (a-host-fetches-only-for-an-act-even-under-load,
//! flume-reads-whether-a-host-runs-sluice-from-one-fact). One answer
//! waits a bounded time for the merge queue in all, and gives its part as
//! last read, with its age, where it does not answer
//! (no-wait-on-another-tool-holds-a-resident-past-its-bounds,
//! a-read-holds-each-change-before-its-ask-and-waits-for-no-pass). The
//! places are read side by side: each repository's merge queue once for
//! all its places asked, and each live agent once for its place and its
//! base's count. A place's kind is named by its identity and where it
//! came from, as its launch read them. A place whose held state keeps
//! neither gets none, and its `declared` then says its source
//! (a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them).
//!
//! flume host keeps the parts that such a read gives, one of each place
//! among them ([`crate::StatusParts`]). A change names the place that it
//! changed: a commit, a settle, a message or a file in the place's own
//! folder. flume host then reads that place again and the host's own part,
//! and no other place but one whose agent the host's part shows started or
//! ended. It reads every part at its start and once a minute, but that of a
//! place whose work is over: its git is read at the first ask that shows it, and
//! again only when a change or an ask names the place. It puts each answer together from the parts
//! (flume-host-answers-status-from-the-status-it-keeps).

use crate::base::{base_place, submission_open};
use crate::context::{left_out_of, lists_an_entry, Sources};
use crate::deliveries::AgentRead;
use crate::held::waiting_now;
use crate::joined::SharedState;
use crate::list::waits_on;
use crate::live::waits_on_session;
use crate::machine::asks::runs::{
    at_its_end, finish_words, holds_for_word, waits_for_finish, word_lapsed,
};
use crate::reading::{find_group, reads_change};
use crate::settings::program_name;
use crate::start::Starts;
use crate::subject::{subject_by, turns_on_default};
use crate::talk_round::sleeps;
use crate::under_way::FactsFrom;
use crate::{
    side_by_side, Act, AgentSettings, AgentStatus, AnswerStatus, Bound, ChartStageStatus,
    ChartStatus, CheckoutStatus, CopiesStatus, DegradedPart, EffortStatus, EndStatus, Engine,
    ExpiredEnd, GroupStatus, LastReadStatus, ModeStatus, ModelStatus, MoveStatus, OwnFileStatus,
    OwnStatus, OwnTaskStatus, PlaceLine, PlaceStatus, Queued, RegionStatus, SessionAnswer,
    SessionWait, SourceStatus, StageStatus, StageWait, SubmissionStatus, TextStatus, WaitingOn,
    Waits,
};
use flume_seams::*;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The program whose entry of `setting`'s table `start` took, none for a
/// value given whole, and the entry itself, as its command passed it;
/// none where the table names no entry for it, which no start passed.
fn entry_of(start: &StartHeld, setting: &PerProgram) -> Option<(Option<String>, String)> {
    let program = program_name(&start.program);
    let passed = setting.entry(program)?.to_string();
    Some((setting.is_table().then(|| program.to_string()), passed))
}

/// The model `start` passed, as its layer wrote it, with its layer and
/// the program whose table entry it took; none where no layer gave a
/// model (status-gives-each-fact-of-each-place-with-where-it-came-from).
fn model_status(start: &StartHeld) -> Option<ModelStatus> {
    let model = start.settings.model.as_ref()?;
    let given = start.from.get("model")?;
    let (entry, passed) = entry_of(start, model)?;
    Some(ModelStatus {
        name: model.written(),
        layer: given.layer,
        entry,
        passed,
    })
}

/// The effort `start` passed, with its layer, and `variable`, the one its
/// program reads over it, where its account's environment names it, by
/// its name alone; none where no layer gave an effort.
fn effort_status(start: &StartHeld, variable: Option<&'static str>) -> Option<EffortStatus> {
    let word = start.settings.effort.as_ref()?;
    let given = start.from.get("effort")?;
    let (entry, passed) = entry_of(start, word)?;
    let outranked_by = variable
        .filter(|name| {
            start
                .from
                .get(&format!("env.{name}"))
                .is_some_and(|given| given.layer == Layer::Account)
        })
        .map(str::to_string);
    Some(EffortStatus {
        word: word.written(),
        layer: given.layer,
        entry,
        passed,
        read_back: false,
        outranked_by,
    })
}

/// Why the answer to an act does not say whether a stage that delivers claims
/// delivered.
const NO_CLAIMS_ASKED: &str =
    "whether the stage delivered: this answer waits for no claim store, and `flume status` gives it";

/// Whether status reads a place's facts where they live: not for a place
/// being made, gone or tidied.
fn reads_facts(held: &HeldState) -> bool {
    !matches!(
        held.phase,
        Phase::Gone { .. } | Phase::Making { .. } | Phase::Tidied { .. }
    )
}

/// How long one status answer waits for the merge queue in all: for every
/// repository, every checkout and every line of its answers together, the
/// host's fetcher's copies among them. An ask of status waits for two
/// reads at most, so 40 of its client's 60 seconds stay for the rest
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
pub(crate) const MERGE_QUEUE_WITHIN: Duration = Duration::from_secs(10);

/// The moment by which a status answer begun now needs the merge queue's
/// answers, by the process's own monotonic clock.
pub(crate) fn merge_queue_by() -> Instant {
    Instant::now() + MERGE_QUEUE_WITHIN
}

/// What status reads of one place's repository: its submission where its
/// merge queue was read for it, and the copies of its repository, whose
/// last read, where they have one, is the submission's too; its sources
/// of context, where a stage of the place lists an entry; and its default
/// branch, where the place's subject turns on it and it could be read.
#[derive(Clone, Default)]
pub(crate) struct RepositoryReading {
    submission: Option<ReadAcross>,
    copies: CopiesReading,
    sources: Option<Arc<Sources>>,
    default_branch: Option<String>,
}

/// What one reading of the repositories gives: of each place, by its index,
/// and the copies of each repository named, in their order.
pub(crate) struct RepositoryReads {
    pub places: BTreeMap<usize, RepositoryReading>,
    pub named: Vec<CopiesReading>,
}

/// The copies of a repository as a status read them, none where nothing
/// that flume carries keeps them, and, where they are as last read, when
/// and why.
#[derive(Clone, Default)]
pub(crate) struct CopiesReading {
    pub copies: Option<CopiesStatus>,
    pub last_read: Option<LastReadStatus>,
}

impl CopiesReading {
    /// `copies`, as last read where `last_read` says so, at the host's
    /// clock `now`.
    fn of(copies: CopiesRead, last_read: Option<LastRead>, now: Seconds) -> CopiesReading {
        CopiesReading {
            copies: Some(CopiesStatus::of(copies, now)),
            last_read: last_read.map(|read| LastReadStatus::of(read, now)),
        }
    }
}

/// One repository's ask of the merge queue a binding names: the places it
/// reads for, each by its index, with its branch where its kind lands, so
/// its submission is read; and each repository named that it reads the
/// copies for, by its index.
struct Ask {
    repository: String,
    profile: String,
    queue: Arc<dyn MergeQueue>,
    places: Vec<(usize, Option<String>)>,
    named: Vec<usize>,
}

impl Ask {
    /// The one ask of `asks` of the merge queue `profile` about `repository`,
    /// begun with what `queue` gives where there is none yet; none where it
    /// gives none.
    fn of<'a>(
        asks: &'a mut Vec<Ask>,
        repository: &str,
        profile: &str,
        queue: impl FnOnce() -> Option<Arc<dyn MergeQueue>>,
    ) -> Option<&'a mut Ask> {
        let at = asks
            .iter()
            .position(|ask| ask.repository == repository && ask.profile == profile);
        let at = match at {
            Some(at) => at,
            None => {
                asks.push(Ask {
                    repository: repository.to_string(),
                    profile: profile.to_string(),
                    queue: queue()?,
                    places: vec![],
                    named: vec![],
                });
                asks.len() - 1
            }
        };
        asks.get_mut(at)
    }
}

/// What status read of a place where it lives: all that its status gives but
/// what comes from other places, from the deliveries and from the host, which
/// [`Engine::place_together`] adds.
#[derive(Clone)]
pub(crate) struct OwnFacts {
    pub status: PlaceStatus,
    /// The change at its head, where it was read.
    change: Option<ChangeFacts>,
    /// Whether its first agent asks a person.
    asking: bool,
    /// What a notice needs to know of the agent of its live start.
    pub agent: Option<AgentRead>,
    /// The life of each start that can hold room, by its identity.
    pub lives: Vec<(Identity, Observation)>,
    /// What keeps it where its work landed and only files that no commit holds
    /// do, and what ends it.
    kept: Option<String>,
    /// Where a tool that holds facts of the place did not answer, since when
    /// they stand.
    pub late: Option<Late>,
}

/// Facts of a place that were not read anew: when they were read last, none
/// where they never were.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Late(pub Option<Seconds>);

/// What a place's head, its change and its deliverable give its status.
#[derive(Default)]
struct FactsGiven {
    head: Option<Revision>,
    delivered: Option<bool>,
    change: Option<ChangeFacts>,
    tasks: Option<Vec<Task>>,
}

/// What the host's part gives of a place's agents, which a status of another
/// place shows too: its first agent, what a notice needs to know of the agent
/// of its live start, and the life of each start that can hold room.
#[derive(Clone)]
pub(crate) struct AgentFacts {
    pub first: Option<FirstAgent>,
    pub agent: Option<AgentRead>,
    pub lives: Vec<(Identity, Observation)>,
}

/// The first agent of a place, by its identity, as a status read it.
#[derive(Clone)]
pub(crate) struct FirstAgent {
    pub identity: String,
    pub state: AgentState,
    pub observation: Observation,
}

impl OwnFacts {
    /// Says that a tool did not answer the read of the facts, which are those
    /// read at `since`, none where they never were. `claims` says that the
    /// claim store is one that was asked.
    pub(crate) fn as_of(&mut self, since: Option<Seconds>, claims: bool) {
        self.late = Some(Late(since));
        self.status.cannot_read.push(late_words(since, claims));
    }

    /// The facts as they were read, for `held` as it stands now: whether the
    /// stage delivered only where the same start of it is still the current
    /// one.
    fn given(&self, held: &HeldState) -> FactsGiven {
        let stage = |status: &PlaceStatus| {
            let current = status.current.as_ref()?;
            let stage = status.stages.iter().find(|stage| stage.name == *current)?;
            Some((stage.name.clone(), stage.starts))
        };
        let now = held.current.map(|at| &held.stages[at]);
        let now = now.map(|stage| (stage.name.clone(), stage.starts));
        FactsGiven {
            head: self.status.head.clone(),
            delivered: (self.status.delivered).filter(|_| stage(&self.status) == now),
            change: self.change.clone(),
            tasks: self.status.tasks.clone(),
        }
    }

    /// What the host's part gives of the place's agents.
    pub(crate) fn agents(&self) -> AgentFacts {
        AgentFacts {
            first: self.status.agent.as_ref().map(|agent| FirstAgent {
                identity: agent.identity.clone(),
                state: agent.state,
                observation: agent.observation.clone(),
            }),
            agent: self.agent,
            lives: self.lives.clone(),
        }
    }
}

/// Why a status gives facts that were read at `since`, or none.
fn late_words(since: Option<Seconds>, claims: bool) -> String {
    let tool = match claims {
        true => "the claim store, or another tool that flume asks for them,",
        false => "a tool that flume asks for them",
    };
    let stands = match since {
        Some(since) => format!("they are as read at {}", rfc3339_of(since)),
        None => "they are not known yet".into(),
    };
    format!("the head, the change and whether the stage delivered: {tool} has not answered, so {stands}")
}

/// What a notice needs to know of an agent read in `state` and `asking`.
fn agent_read(state: AgentState, asking: Reading) -> AgentRead {
    AgentRead {
        waits: state == AgentState::Waiting && asking == Reading::No,
        asks: state == AgentState::Asking || asking == Reading::Yes,
    }
}

/// What a place's status takes from elsewhere than the place.
pub(crate) struct Elsewhere<'a> {
    /// The places on its branch, of a base place.
    pub on_branch: Option<Vec<PlaceId>>,
    /// What the stores' deliveries owe.
    pub owing: &'a Owing,
    /// The host's queue of stages that wait for room.
    pub queued: &'a [Queued],
}

/// Each end expired for a recipient on the host, of every place and every
/// tidied document of `every`, as `owing`, one read of each store's
/// delivery events, gives them, each naming the drive of its store.
pub(crate) fn expired(every: &[SharedState], owing: &Owing) -> Vec<ExpiredEnd> {
    let mut expired = vec![];
    for held in every {
        let place = &held.place;
        for end in &held.ends {
            let Some(delivery) = end.delivery(place, owing) else {
                continue;
            };
            for owed in delivery.owed.iter().filter(|owed| owed.expired) {
                expired.push(ExpiredEnd {
                    place: PlaceId::new(place.location.clone()),
                    key: end.of.end_key(),
                    delivery: delivery.key.clone(),
                    drive: delivery.drive.clone(),
                    recipient: owed.recipient.clone(),
                    known: owed.known,
                    expires_at: delivery.expires_at,
                });
            }
        }
    }
    expired
}

impl Engine {
    /// What status reads of each of `held`'s repositories, by its index:
    /// for one whose facts are read and whose binding names a merge queue,
    /// the copies of its repository, at the host's clock now, and, where
    /// its kind lands, its submission; for one whose binding names none,
    /// the copies the host's fetcher keeps. The copies of each repository
    /// of `named` are read beside them, by its folder and its binding. Each repository's merge queue
    /// is read once for all its places, its submissions and its copies in
    /// one read, the repositories side by side, and the fetcher's copies
    /// of each repository once, with no call, each answered by `until`. The
    /// sources of context of each repository are read once too, for its
    /// places whose stages list an entry, and so is the default branch, for
    /// its places whose subject turns on it
    /// (a-host-fetches-only-for-an-act-even-under-load,
    /// flume-reads-whether-a-host-runs-sluice-from-one-fact).
    pub(crate) fn repository_reads(
        &self,
        held: &[&HeldState],
        named: &[(&str, &BindingHeld)],
        until: Instant,
    ) -> RepositoryReads {
        let mut asks: Vec<Ask> = vec![];
        let mut reads = RepositoryReads {
            places: BTreeMap::new(),
            named: named.iter().map(|_| CopiesReading::default()).collect(),
        };
        let mut fetched: BTreeMap<&str, CopiesReading> = BTreeMap::new();
        let mut fetch = |repository| {
            fetched
                .entry(repository)
                .or_insert_with(|| self.fetcher_copies(repository, until))
                .clone()
        };
        for (at, held) in held.iter().enumerate() {
            let place = &held.place;
            if !reads_facts(held) {
                continue;
            }
            let Some(profile) = place.binding.merge_queue.as_ref() else {
                let read = RepositoryReading {
                    copies: fetch(&place.repository),
                    ..RepositoryReading::default()
                };
                reads.places.insert(at, read);
                continue;
            };
            let Ok(Bound {
                merge_queue: Some(queue),
                ..
            }) = self.bound(place)
            else {
                continue;
            };
            let branch = (at, place.kind.lands.then(|| place.branch.clone()));
            Ask::of(&mut asks, &place.repository, profile, || Some(queue))
                .into_iter()
                .for_each(|ask| ask.places.push(branch.clone()));
        }
        for (at, (repository, binding)) in named.iter().enumerate() {
            let BindingHeld::Read { binding, .. } = binding else {
                continue;
            };
            match &binding.merge_queue {
                None => reads.named[at] = fetch(repository),
                Some(profile) => {
                    let queue = || self.resolver.merge_queue(profile);
                    if let Some(ask) = Ask::of(&mut asks, repository, profile, queue) {
                        ask.named.push(at);
                    }
                }
            }
        }
        let answered = side_by_side(&asks, |ask| {
            let branches: Vec<&str> = ask
                .places
                .iter()
                .filter_map(|(_, branch)| branch.as_deref())
                .collect();
            let read = ask.queue.read_repository(&ask.repository, &branches, until);
            let copies = CopiesReading::of(read.copies, read.last_read, self.host.now());
            (read.submissions, copies)
        });
        for (ask, (submissions, copies)) in asks.iter().zip(answered) {
            let mut submissions = submissions.into_iter();
            for (at, branch) in &ask.places {
                let read = RepositoryReading {
                    submission: branch.as_ref().and_then(|_| submissions.next()),
                    copies: copies.clone(),
                    ..RepositoryReading::default()
                };
                reads.places.insert(*at, read);
            }
            for at in &ask.named {
                reads.named[*at] = copies.clone();
            }
        }
        let mut listing: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        for (at, held) in held.iter().enumerate() {
            if lists_an_entry(held) {
                listing.entry(&held.place.repository).or_default().push(at);
            }
        }
        let listing: Vec<(&str, Vec<usize>)> = listing.into_iter().collect();
        let sources = side_by_side(&listing, |(repository, _)| {
            Arc::new(self.sources_of(repository))
        });
        for ((_, places), sources) in listing.into_iter().zip(sources) {
            for at in places {
                reads.places.entry(at).or_default().sources = Some(sources.clone());
            }
        }
        let mut defaults: BTreeMap<&str, Option<String>> = BTreeMap::new();
        for (at, held) in held.iter().enumerate() {
            let place = &held.place;
            if place.kind.lands && turns_on_default(place) {
                let default = defaults
                    .entry(&place.repository)
                    .or_insert_with(|| self.history.default_branch(&place.repository).ok());
                reads.places.entry(at).or_default().default_branch = default.clone();
            }
        }
        reads
    }

    /// The copies of `repository` that the host's fetcher keeps, answered
    /// by `until`, with their age at the host's clock, read with no call;
    /// none for an engine built with no fetcher
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    pub(crate) fn fetcher_copies(&self, repository: &str, until: Instant) -> CopiesReading {
        let Ok(fetcher) = self.fetcher() else {
            return CopiesReading::default();
        };
        let CopiesBy { copies, last_read } = fetcher.read_copies(repository, until);
        CopiesReading::of(copies, last_read, self.host.now())
    }

    /// The copies of `repository` that `queue` keeps, answered by `until`,
    /// with their age at the host's clock.
    pub(crate) fn queue_copies(
        &self,
        queue: &dyn MergeQueue,
        repository: &str,
        until: Instant,
    ) -> CopiesReading {
        let RepositoryRead {
            copies, last_read, ..
        } = queue.read_repository(repository, &[], until);
        CopiesReading::of(copies, last_read, self.host.now())
    }

    /// Every fact of one place, as it stands when asked, the host's queue
    /// read once for it where a stage of it waits for room.
    pub(crate) fn place_status(&self, held: &HeldState) -> PlaceStatus {
        self.place_status_by(held, merge_queue_by())
    }

    /// [`Engine::place_status`], which waits for the merge queue until
    /// `until`.
    pub(crate) fn place_status_by(&self, held: &HeldState, until: Instant) -> PlaceStatus {
        self.place_status_from(held, until, FactsFrom::Tools)
    }

    /// [`Engine::place_status_by`], whose head, change and deliverable are
    /// read from what `from` says.
    pub(crate) fn place_status_from(
        &self,
        held: &HeldState,
        until: Instant,
        from: FactsFrom<'_>,
    ) -> PlaceStatus {
        let _pass = self.history.pass([&held.place]);
        let read = self
            .repository_reads(&[held], &[], until)
            .places
            .remove(&0)
            .unwrap_or_default();
        let on_branch = base_place(&held.place.kind).then(|| self.on_branch(&held.place));
        // Only a stage waiting for room gives its entry's reason, so a
        // place with none reads no other place for the queue.
        let queued = match held
            .stages
            .iter()
            .any(|stage| stage.state == StageState::WaitingForRoom)
        {
            true => self.queue().queued(),
            false => vec![],
        };
        let mut own = self.own_facts(held, read, until, from);
        self.read_shown(held, &mut own.status);
        let elsewhere = Elsewhere {
            on_branch,
            owing: &self.owing(),
            queued: &queued,
        };
        self.place_together(held, &own, elsewhere)
    }

    /// The status of the place `held` from its `own` facts, as they were
    /// read, and what `elsewhere` gives of it. It calls no seam of the place
    /// and none of its repository.
    pub(crate) fn place_together(
        &self,
        held: &HeldState,
        own: &OwnFacts,
        elsewhere: Elsewhere<'_>,
    ) -> PlaceStatus {
        let Elsewhere {
            on_branch,
            owing,
            queued,
        } = elsewhere;
        let place = &held.place;
        let mut status = own.status.clone();
        // The newer lease of its launch that waits for the place to go.
        if let Some(launch) = &place.launch_id {
            for (lease, words) in self.store.left_of(&place.drive, launch) {
                status.failures.push(format!(
                    "lease {lease} of the launch {launch} waits: {words}"
                ));
            }
        }
        for (index, stage) in status.stages.iter_mut().enumerate() {
            // What its start asks another tool for now says more than what held
            // it before, but where a source of its context was not read: the
            // place then waits on its caller, and the ask stands beside that.
            let asking = self.unread_contexts.asking(&(place.id.clone(), index));
            stage.waits = match (asking, stage_wait(held, index, queued)) {
                (Some((now, _)), Some(StageWait::Context { words, since })) => {
                    Some(StageWait::Context {
                        words: now.beside(&words),
                        since,
                    })
                }
                (Some((wants, at)), _) => Some(StageWait::Host {
                    wants,
                    since: Some(at),
                }),
                (None, waits) => waits,
            };
        }
        let count = on_branch.as_ref().map(Vec::len);
        let waiting = waiting_now(held, count);
        status.line = Engine::place_line(
            held,
            own.change.as_ref(),
            own.asking,
            count,
            None,
            status.elaboration.as_ref(),
        );
        if let Some(Late(since)) = own.late {
            status.line.full.push_str(crate::line::SEPARATOR);
            status.line.full.push_str(&match since {
                Some(since) => format!("as read at {}", rfc3339_of(since)),
                None => "not read yet".into(),
            });
        }
        status.waits_on = waits_on(held, &status.line.state, count);
        let on_queue = status.waits_on == Some(crate::WaitsOn::MergeQueue);
        status.merge_queue_unreached_since = on_queue.then(|| self.merge_queue_away()).flatten();
        status.stalled = waiting.as_ref().is_some_and(|waiting| waiting.stalled);
        status.waiting_on = waiting.map(|waiting| waiting.on);
        if let Some((on, kept)) = status.waiting_on.as_mut().zip(own.kept.as_ref()) {
            on.words = Some(match on.words.take() {
                Some(words) => format!("{words}. Besides, {kept}"),
                None => kept.clone(),
            });
        }
        status.on_branch = on_branch;
        status.messages = Self::address_of(held)
            .map(|address| self.messages_at(&address, Some(held), own.agent, None, owing))
            .unwrap_or_default();
        status.ends = held
            .ends
            .iter()
            .map(|end| {
                let mut status = EndStatus::of(end, place, owing);
                if let Some(delivery) = end.delivery(place, owing) {
                    for owed in &mut status.owed {
                        owed.noticed_at = self.last_noticed(delivery, &owed.recipient, owing);
                    }
                }
                status
            })
            .collect();
        status.label = self.label_of(place);
        status
    }

    /// The life of each start of `held` that can hold room, by its identity.
    fn lives_of(&self, held: &HeldState) -> Vec<(Identity, Observation)> {
        held.stages
            .iter()
            .filter_map(|stage| stage.start.as_ref())
            .filter(|start| !start.command && !start.exited())
            .map(|start| (start.identity.clone(), self.life(&held.place.id, start)))
            .collect()
    }

    /// What the host's part gives of the agents of `held`, as
    /// [`Engine::own_facts`] reads them, with nothing else of the place read:
    /// neither its history, its tree and its change, nor its merge queue.
    pub(crate) fn agent_facts(&self, held: &HeldState) -> AgentFacts {
        let id = &held.place.id;
        let first = held.live_starts().chain(self.left_agent(held)).next();
        let read = first.map(|(_, start)| {
            let life = self.life(id, start);
            let reading = self.read_agent(id, start);
            let first = FirstAgent {
                identity: start.identity.to_string(),
                state: reading.state,
                observation: self.whole_with(id, start, life, &reading),
            };
            (first, agent_read(reading.state, reading.asking))
        });
        let (first, agent) = read.unzip();
        AgentFacts {
            first,
            agent: held.live_start().and(agent),
            lives: self.lives_of(held),
        }
    }

    /// Every fact of one place that lives in it or in its repository, as it
    /// stands when asked, its submission and the copies of its repository as
    /// `read` gives them where its repository was read for it, and what is
    /// asked of the merge queue here answered by `until`; but where its
    /// terminal shows its clues, which the caller reads for all its places
    /// at once. Its head, its change and its deliverable are read from what
    /// `from` says.
    pub(crate) fn own_facts(
        &self,
        held: &HeldState,
        read: RepositoryReading,
        until: Instant,
        from: FactsFrom<'_>,
    ) -> OwnFacts {
        let RepositoryReading {
            submission,
            copies,
            sources,
            default_branch,
        } = read;
        let CopiesReading {
            copies,
            mut last_read,
        } = copies;
        let place = &held.place;
        let mut cannot_read = vec![];
        let mut refused_acts = vec![];
        let current = held.current;
        let read_facts = reads_facts(held);
        let bound = match self.bound(place) {
            Ok(bound) => Some(bound),
            Err(reason) => {
                cannot_read.push(reason);
                None
            }
        };
        let with_start = current
            .filter(|index| held.stages[*index].start.is_some() && !held.declared(*index).talk());
        let base = base_place(&place.kind);
        let mut failures = held.failures.clone();
        // A make that was cut off, and what a person runs to clear it.
        if matches!(&held.phase, Phase::Making { by } if !self.host.alive(by)) {
            let cut_off = |bound: &Bound| crate::launch::cut_off(bound.place.as_ref(), place);
            failures.extend(bound.as_ref().and_then(cut_off));
        }
        let asks = !matches!(from, FactsFrom::Last(_));
        let index = with_start.filter(|_| !matches!(from, FactsFrom::NoClaims));
        let facts = bound
            .as_ref()
            .filter(|_| read_facts && !base && asks)
            .map(|bound| self.facts(held, bound, index));
        if matches!(from, FactsFrom::NoClaims) && with_start.is_some() {
            cannot_read.push(NO_CLAIMS_ASKED.into());
        }
        // A base place's head is read where the merge queue says its
        // branch lives, as the host's copy holds it, and nothing at its
        // location (a-host-fetches-only-for-an-act-even-under-load).
        let base_head = match bound.as_ref().and_then(|bound| bound.merge_queue.as_ref()) {
            Some(queue) if read_facts && base && asks => {
                match self.base_place_held(place, queue.as_ref()) {
                    Ok(head) => Some(head),
                    Err(reason) => {
                        cannot_read.push(format!("the head of {}: {reason}", place.branch));
                        None
                    }
                }
            }
            _ => None,
        };
        let change = match facts.as_ref().and_then(|facts| facts.change.as_ref()) {
            Some(ChangeRead::Read { facts }) => Some(facts.clone()),
            _ => None,
        };
        let tasks = match facts.as_ref().and_then(|facts| facts.change.as_ref()) {
            Some(ChangeRead::Read { facts }) => Some(facts.tasks.clone()),
            Some(ChangeRead::CouldNotRead { reason }) => {
                cannot_read.push(format!("the change: {reason}"));
                None
            }
            None => None,
        };
        let given = match from {
            FactsFrom::Last(last) => last
                .filter(|_| read_facts)
                .map(|(last, _)| last.given(held))
                .unwrap_or_default(),
            FactsFrom::Tools | FactsFrom::NoClaims => FactsGiven {
                head: facts
                    .as_ref()
                    .map(|facts| place.counts_from(&facts.head).clone())
                    .or(base_head),
                delivered: index.and(facts.as_ref().map(|facts| facts.delivered)),
                change,
                tasks,
            },
        };
        let change = given.change.as_ref();
        // A simple kind's place has one live agent at most; a statechart
        // place's every live session has its own.
        let live = if held.chart.is_some() { usize::MAX } else { 1 };
        // An agent flume left in a lost conversation's pane is given too,
        // as its caller's stop ends it.
        let left = self.left_agent(held);
        let agents: Vec<AgentStatus> = held
            .live_starts()
            .chain(left)
            .take(live)
            .map(|(index, start)| {
                // The life from the status's one reading of the start, and
                // what a living agent does and said from its one reading.
                let life = self.life(&place.id, start);
                let reading = self.read_agent(&place.id, start);
                let observation = self.whole_with(&place.id, start, life, &reading);
                cannot_read.extend(reading.unread());
                let folder = self.store.folder(&place.id);
                let mut last_words = None;
                let mut notes = vec![];
                let mut read_back = false;
                let mut reserved = vec![];
                let mut effort_variable = None;
                let mut degraded = vec![];
                if let Some(agent) = self.agent(&start.program) {
                    if let Guarded::Refused { acts } = agent.guard(&folder, &start.identity) {
                        refused_acts.extend(acts);
                    }
                    last_words = self.read_last_words(agent.as_ref(), &folder, start);
                    notes = agent.notes(&folder, &start.identity);
                    read_back = agent.mode_read_back() == Offered::Offered;
                    reserved = agent.reserved();
                    effort_variable = agent.effort_variable();
                    degraded = agent
                        .parts()
                        .degraded()
                        .into_iter()
                        .map(|part| DegradedPart {
                            part,
                            read: part.read().to_string(),
                        })
                        .collect();
                }
                let own = start.own.as_ref().map(|own| OwnStatus {
                    passed: own.passed.clone(),
                    read_back: false,
                    files: own
                        .files
                        .iter()
                        .map(|file| OwnFileStatus {
                            layer: file.layer,
                            written: file.written.clone(),
                            read: file.read.clone(),
                            left_out: file
                                .left_out
                                .iter()
                                .map(|key| Reserved {
                                    key: key.clone(),
                                    owner: reserved
                                        .iter()
                                        .find(|reserved| &reserved.key == key)
                                        .map_or_else(
                                            || "a setting its profile no longer names".to_string(),
                                            |reserved| reserved.owner.clone(),
                                        ),
                                })
                                .collect(),
                        })
                        .collect(),
                });
                let mode = start.start_record.mode.clone().map(|passed| ModeStatus {
                    passed,
                    entry: matches!(start.settings.mode, Some(ModeSetting::Programs(_)))
                        .then(|| program_name(&start.program).to_string()),
                    read_back,
                });
                let effort = effort_status(start, effort_variable);
                let starting = held.stages[index].state == StageState::Starting;
                AgentStatus {
                    identity: start.identity.to_string(),
                    stage: held.declared(index).name.clone(),
                    program: start.program.clone(),
                    settings: AgentSettings {
                        settings: start.settings.clone(),
                        env: start
                            .from
                            .keys()
                            .filter_map(|key| key.strip_prefix("env."))
                            .map(|name| (name.to_string(), flume_seams::SET.to_string()))
                            .collect(),
                        from: flume_seams::unvalued_from(&start.from),
                    },
                    account: start.account.clone(),
                    state: reading.state,
                    started: reading.started,
                    asking: reading.asking,
                    own_work: reading.own_work,
                    own_tasks: own_tasks(&reading.own_tasks, self.host.now()),
                    past_limit: start.past_limit,
                    screen: starting.then(|| self.agent_on(start).screen()).flatten(),
                    dialog: start.dialog.as_ref().map(|dialog| dialog.words.clone()),
                    printed: start.printed.clone(),
                    last_words,
                    notes,
                    mode,
                    conversation: start.conversation.clone(),
                    session: start.session.clone(),
                    terminal: start.terminal.clone(),
                    stream: start.stream.clone(),
                    left_in_pane: held.stages[index]
                        .end
                        .as_ref()
                        .is_some_and(|end| end.left_in_pane),
                    own,
                    effort,
                    model: model_status(start),
                    session_contents: start.holds.clone(),
                    degraded,
                    unscoped: held
                        .start_holds
                        .iter()
                        .find(|hold| hold.identity == start.identity)
                        .and_then(|hold| hold.unscoped.clone()),
                    recorded: start
                        .observed
                        .clone()
                        .filter(|kept| kept.observation.differs(&observation)),
                    since: start
                        .observed
                        .as_ref()
                        .filter(|kept| {
                            matches!(kept.observation, Observation::Unknown { .. })
                                && !kept.observation.differs(&observation)
                        })
                        .map(|kept| kept.at),
                    outlives_since: start.outlives_since.filter(|_| !start.exited()),
                    observation,
                }
            })
            .collect();
        let agent = agents.first().cloned();
        let agents = if held.chart.is_some() { agents } else { vec![] };
        let statechart = self.chart_status(held, &mut cannot_read);
        let agent_state = agent.as_ref().map(|agent| agent.state);
        let asking = agent
            .as_ref()
            .is_some_and(|agent| agent.asking == Reading::Yes);
        let submission = match (&bound, place.kind.lands) {
            (Some(bound), true) if read_facts => bound.merge_queue.as_ref().map(|queue| {
                let across = submission.unwrap_or_else(|| {
                    let read = queue.read_repository(&place.repository, &[&place.branch], until);
                    last_read = read
                        .last_read
                        .map(|read| LastReadStatus::of(read, self.host.now()));
                    read.submissions.into_iter().next().unwrap_or_else(|| {
                        SubmissionRead::CouldNotRead {
                            reason: format!("the merge queue gave no answer for {}", place.branch),
                        }
                        .into()
                    })
                });
                if let SubmissionRead::CouldNotRead { reason } = &across.read {
                    cannot_read.push(format!("the merge queue: {reason}"));
                }
                for over in &across.passed_over {
                    cannot_read.push(format!("the merge queue's {}: {}", over.branch, over.words));
                }
                // The inbox is read only while the submission is open,
                // so what it could not read is named only then.
                if crate::base::submission_open(held) {
                    if let Some(reason) = &held.submission.unread {
                        cannot_read.push(format!("the merge queue's inbox: {reason}"));
                    }
                    for over in &held.submission.passed_over {
                        cannot_read.push(format!(
                            "the merge queue's inbox, of {}: {}",
                            over.branch, over.words
                        ));
                    }
                }
                let read = crate::submit::own_read(held, across);
                SubmissionStatus {
                    read,
                    request: held.submission.request.clone(),
                    submits: held.submission.submits,
                    submitting: held.submission.submitting,
                    send_backs: held.submission.send_backs,
                    verdict: held.submission.verdict.clone(),
                    waiting: held.submission.waiting.clone(),
                    unanswered: held.submission.unanswered.clone(),
                    again_at: crate::submit::submits_again_at(&held.submission),
                }
            }),
            _ => None,
        };
        let queue = bound.as_ref().and_then(|bound| bound.merge_queue.as_ref());
        let read = submission.as_ref().map(|of: &SubmissionStatus| &of.read);
        let kept = queue.zip(read).and_then(|(queue, read)| match read {
            SubmissionRead::Found { submission } => {
                self.kept_by_files(held, queue.as_ref(), submission)
            }
            SubmissionRead::None | SubmissionRead::CouldNotRead { .. } => None,
        });
        if reads_change(&place.kind) && bound.as_ref().is_some_and(|bound| bound.change.is_none()) {
            cannot_read.push("the change: no change profile is bound".into());
        }
        let stages: Vec<StageStatus> = held
            .stages
            .iter()
            .enumerate()
            .map(|(index, stage)| (index, stage, held.declared(index)))
            .map(|(index, stage, declared)| StageStatus {
                name: stage.name.clone(),
                state: stage.state,
                starts: stage.starts,
                end: self.end_given(&place.id, stage),
                refused_part: stage.refused_part.clone(),
                refused_setting: stage.refused_setting.clone(),
                conversation: declared.talk(),
                group: change.and_then(|change| group_status(held, index, change)),
                answers: session_answers(held, index),
                hibernates: sleeps(held, index),
                hibernate_after: stage
                    .start
                    .as_ref()
                    .filter(|_| sleeps(held, index))
                    .and_then(|start| start.from.get("hibernate_after").cloned()),
                hibernated: stage
                    .start
                    .as_ref()
                    .and_then(|start| start.hibernated.clone()),
                resumes: stage
                    .start
                    .as_ref()
                    .map(|start| start.resumes.clone())
                    .unwrap_or_default(),
                round: round_status(held, index),
                waits: None,
            })
            .collect();
        let group = current.and_then(|index| stages[index].group.clone());
        let reading = held
            .live_start()
            .and(agent.as_ref())
            .map(|agent| agent_read(agent.state, agent.asking));
        let lives = self.lives_of(held);
        let status = PlaceStatus {
            place: place.id.clone(),
            store_id: crate::drive::store_id(held.trace.as_ref()),
            drive: place.drive.clone(),
            repository: place.repository.clone(),
            address: place.address.clone(),
            messages: vec![],
            agent_address: Self::address_of(held),
            claims_origin: place.claims_origin.clone(),
            elaboration: self
                .elaboration_status(held, agent_state == Some(AgentState::Waiting) && !asking),
            launch_id: place.launch_id.clone(),
            kind: place.kind.name.clone(),
            version: place.kind.version,
            declared: place.declared,
            identity: place
                .kind_from
                .as_ref()
                .map(|from| from.identity.spelled.clone()),
            kind_from: place.kind_from.clone(),
            name: place.name.clone(),
            title: place.title.clone(),
            subject: (place.kind.lands)
                .then(|| subject_by(place, default_branch.as_deref()))
                .flatten(),
            branch: place.branch.clone(),
            base: place.base.clone(),
            base_from: place.base_from,
            mark: place.mark.clone(),
            brief: place.brief.clone(),
            goals: place.goals.as_ref().map(TextStatus::of),
            intent_brief: place.intent_brief.as_ref().map(TextStatus::of),
            rules: place.rules.clone(),
            context_left_out: (sources.as_ref())
                .map_or(vec![], |sources| left_out_of(held, sources)),
            context_sources: (sources.as_ref())
                .map_or(vec![], |sources| self.sources_asked(held, sources)),
            params: place.params.clone(),
            lands: place.kind.lands,
            phase: held.phase.clone(),
            readiness: held.readiness.clone(),
            not_set_up: crate::set_up::not_set_up(place),
            stages,
            current: current.map(|index| held.stages[index].name.clone()),
            agent,
            head: given.head.clone(),
            delivered: given.delivered,
            tasks: given.tasks.clone(),
            submission,
            refused_acts,
            cannot_read,
            failures,
            recipients: place.recipients.clone(),
            recipients_from: place.recipients_from.clone(),
            waiting_on: None,
            stalled: false,
            answer_take: crate::answer_takes::answer_take(held),
            waits_on_session: session_wait(held),
            merge_queue_unreached_since: None,
            priority: held.priority,
            priority_from: held.priority_from.clone(),
            stream: place.stream.clone(),
            label: None,
            intent: place.intent.clone(),
            moves: held.moves.iter().map(MoveStatus::of).collect(),
            unsettled: held.unsettled.clone(),
            uncarried: held.uncarried.clone(),
            amendments: held
                .amendments
                .iter()
                .map(|of| of.amendment.clone())
                .collect(),
            amendments_held: crate::amendments::statuses(held),
            ends: vec![],
            role: held.role.clone(),
            clues: self.place_clues(held, agent_state, group.as_ref()),
            line: PlaceLine::default(),
            waits_on: None,
            worktree: base.then_some(false),
            on_branch: None,
            fix_kind: place.fixes_as.clone(),
            fix_limit: place
                .fixes_as
                .as_ref()
                .map(|_| place.kind.fix_limit.unwrap_or(self.defaults.send_backs)),
            forecast: held.forecast.clone(),
            fixes: held.fixes.clone(),
            fix_of: place.fix_of.clone(),
            notes_of: place.notes_of.clone(),
            statechart,
            agents,
            checkouts: self.checkouts_status(place, bound.as_ref(), until),
            take: base.then(|| crate::TakeStatus::of(&held.take)).flatten(),
            contested: base.then(|| held.contested.clone()).flatten(),
            copies,
            last_read,
            read_at: None,
        };
        let mut own = OwnFacts {
            status,
            change: given.change,
            asking,
            agent: reading,
            lives,
            kept,
            late: None,
        };
        if let FactsFrom::Last(last) = from {
            // Those of an earlier read that a tool did not answer are as old
            // as that one said.
            let since = last.and_then(|(last, at)| last.late.map_or(Some(at), |late| late.0));
            own.as_of(
                since,
                held.current.is_some_and(|at| held.declared(at).proposes()),
            );
        }
        own
    }

    /// The copies of `checkout`'s repository that the merge queue its
    /// binding names keeps, answered by `until`, with their age at the
    /// ask, or the host's fetcher's where it names none; none where the one it names does not
    /// bind.
    fn checkout_copies(&self, checkout: &CheckoutHeld, until: Instant) -> CopiesReading {
        if checkout.binding.merge_queue.is_none() {
            return self.fetcher_copies(&checkout.repository, until);
        }
        let queue = self
            .bind(&checkout.repository, &checkout.binding)
            .ok()
            .and_then(|bound| bound.merge_queue);
        match queue {
            Some(queue) => self.queue_copies(queue.as_ref(), &checkout.repository, until),
            None => CopiesReading::default(),
        }
    }

    /// Each checkout of a standing role's place as its held state keeps
    /// it, read through the place seam `bound` gives at the ask, or why it
    /// could not be, its copies answered by `until`; none for any other
    /// place.
    fn checkouts_status(
        &self,
        place: &PlaceRecord,
        bound: Option<&Bound>,
        until: Instant,
    ) -> Vec<CheckoutStatus> {
        place
            .checkouts
            .iter()
            .map(|checkout| (checkout, self.checkout_copies(checkout, until)))
            .map(|(checkout, copies)| CheckoutStatus {
                repository: checkout.repository.clone(),
                address: checkout.address.clone(),
                folder: checkout.folder.clone(),
                base: checkout.base.clone(),
                revision: checkout.revision.clone(),
                moved_at: checkout.moved_at,
                base_from: checkout.base_from,
                unmoved: checkout.unmoved.clone(),
                copies: copies.copies,
                last_read: copies.last_read,
                read: match bound {
                    Some(bound) => bound.place.read(&checkout.place_ref(&place.location)),
                    None => PlaceRead::CouldNotRead {
                        reason: format!(
                            "{} binds no place seam flume could read",
                            place.repository
                        ),
                    },
                },
            })
            .collect()
    }
}

impl Engine {
    /// Each source the host declares as it stands when asked, by name: its
    /// file, its packages' directory and every identity that directory
    /// holds, or why its file or its directory cannot be read; and its
    /// roles as `roles`, read once for the status, give them: its roles
    /// file, each address it declares, each entry that declares nothing,
    /// with why, or why the file cannot be read.
    pub(crate) fn host_sources(&self, roles: &HostRoles) -> Vec<SourceStatus> {
        let kinds = self.resolver.kinds();
        self.host
            .sources()
            .into_iter()
            .map(|(name, source)| {
                let declared = roles
                    .declared
                    .iter()
                    .filter(|(_, entry)| entry.source() == name)
                    .map(|(address, _)| address.clone())
                    .collect();
                let roles_refused = roles
                    .refused
                    .iter()
                    .filter(|refused| refused.source == name)
                    .cloned()
                    .collect();
                let roles_cannot_read = roles.unread.get(&name).map(|unread| unread.reason.clone());
                match source.read {
                    HostSourceRead::Read {
                        kinds_dir,
                        roles: roles_file,
                    } => {
                        let (kinds, cannot_read) = match kinds.read_source(&name, &kinds_dir) {
                            SourceRead::Read { kinds } => {
                                (kinds.into_iter().map(|kind| kind.spelled).collect(), None)
                            }
                            SourceRead::CouldNotRead { reason } => (vec![], Some(reason)),
                        };
                        SourceStatus {
                            name,
                            source_file: source.file,
                            kinds_dir: Some(kinds_dir),
                            kinds,
                            cannot_read,
                            roles_file,
                            roles: declared,
                            roles_refused,
                            roles_cannot_read,
                        }
                    }
                    HostSourceRead::CouldNotRead { reason } => SourceStatus {
                        name,
                        source_file: source.file,
                        kinds_dir: None,
                        kinds: vec![],
                        cannot_read: Some(reason),
                        roles_file: None,
                        roles: declared,
                        roles_refused,
                        roles_cannot_read,
                    },
                }
            })
            .collect()
    }

    /// The task group of the place's current stage where it repeats, as
    /// status gives it, read from the change at the branch's head.
    pub(crate) fn current_group(&self, held: &HeldState) -> Option<GroupStatus> {
        let index = held.current?;
        let place = &held.place;
        if !held.declared(index).repeats {
            return None;
        }
        let change = self.bound(place).ok()?.change?;
        let head = self
            .history
            .head(&place.repository, &place.branch)
            .unwrap_or_else(|| place.base_revision.clone());
        match self.change_read(change.as_ref(), place, &head) {
            ChangeRead::Read { facts } => group_status(held, index, &facts),
            ChangeRead::CouldNotRead { .. } => None,
        }
    }
}

/// The task group status gives the stage at `index` where it repeats,
/// read from `facts`, the change at the head: the group its repetition
/// works on, or ended short, stuck, lost, never begun or stopped on,
/// found there by its number and title; or, for a stage that waits on
/// its caller or for room, refused or between repetitions, the group its next
/// repetition would take, the first holding a task unticked. None for a
/// stage that does not repeat, has not reached its repetitions or has
/// delivered, and for a repetition given no group.
pub(crate) fn group_status(
    held: &HeldState,
    index: usize,
    facts: &ChangeFacts,
) -> Option<GroupStatus> {
    if !held.declared(index).repeats {
        return None;
    }
    let stage = &held.stages[index];
    let at = match stage.state {
        StageState::Starting
        | StageState::Started
        | StageState::Begun
        | StageState::Stuck
        | StageState::Lost
        | StageState::NeverBegun
        | StageState::Stopped
        | StageState::EndedShort
        | StageState::Hibernating => {
            let given = stage.start.as_ref()?.group.as_ref()?;
            find_group(facts, given)?
        }
        StageState::WaitingOnCaller
        | StageState::WaitingForRoom
        | StageState::WaitingOnReadiness
        | StageState::Refused
        | StageState::Repeating => facts.first_unticked_group()?,
        StageState::NotReached
        | StageState::Delivered
        | StageState::Finished
        | StageState::Failed
        | StageState::Exited => return None,
    };
    let group = &facts.groups[at];
    Some(GroupStatus {
        place: at + 1,
        of: facts.groups.len(),
        number: group.number.clone(),
        title: group.title.clone(),
    })
}

/// Each answer the current start of the stage at `index` took in its
/// session, in the order it took them, each with the question it
/// answered, as the ends `held` records give them; none for a stage with
/// no start.
pub(crate) fn session_answers(held: &HeldState, index: usize) -> Vec<SessionAnswer> {
    let stage = &held.stages[index];
    let Some(start) = &stage.start else {
        return vec![];
    };
    held.ends
        .iter()
        .filter_map(|end| match &end.of {
            EndOf::Stage {
                stage: name,
                start: n,
                state: StageState::EndedShort,
                end: ended,
                ..
            } if *name == stage.name && *n == start.n => {
                let answer = end
                    .answer
                    .clone()
                    .filter(|answer| answer.session.is_some())?;
                Some(SessionAnswer {
                    question: ended.words.clone(),
                    answer,
                })
            }
            _ => None,
        })
        .collect()
}

/// Why the stage `name` waits, in the words that status, its line and its
/// question give it: its kind has it wait for its caller.
/// A stage that waited so under an older flume has the words that the place
/// waits with instead (each-wait-names-whom-or-what-it-waits-on).
fn kind_waits(held: &HeldState, name: &str) -> String {
    let on = held.waiting.as_ref().map(|waiting| &waiting.on);
    on.filter(|on| on.why == Waits::KindWaits && on.stage.as_deref() == Some(name))
        .and_then(|on| on.words.clone())
        .unwrap_or_else(|| format!("its kind has {name} wait for its caller"))
}

/// The one reason that holds the stage at `index` of `held` where it
/// waits to start, with since when: on its caller, as its kind says, or
/// since a source of its context could not be read; on its
/// place's failed readiness, with the step that failed as `waiting_on`
/// words it; or, waiting for room, the reason of its entry in `queued`,
/// the host's queue as status read it, and that entry's since. None for
/// any other stage, and for a caller or a readiness of a place that is not
/// live (status-gives-each-fact-of-each-place-with-where-it-came-from).
pub(crate) fn stage_wait(held: &HeldState, index: usize, queued: &[Queued]) -> Option<StageWait> {
    let stage = &held.stages[index];
    let live = held.phase == Phase::Live;
    let unread = stage.room.as_ref().and_then(|room| room.context.clone());
    match stage.state {
        StageState::WaitingOnCaller if live => Some(StageWait::Caller {
            words: Some(kind_waits(held, &stage.name)),
            since: stage.since,
        }),
        StageState::WaitingOnReadiness if live => Some(StageWait::Readiness {
            words: held
                .readiness
                .failed()
                .map(|step| format!("{}: {}", step.step, step.words)),
            since: stage.since,
        }),
        StageState::WaitingForRoom => queued
            .iter()
            .find(|queued| queued.place == held.place.id && queued.stage == stage.name)
            .map(
                |queued| match queued.wants.unread().or_else(|| unread.clone()) {
                    // It waits for no room: the place waits on its caller.
                    Some(words) => StageWait::Context {
                        words,
                        since: queued.since,
                    },
                    None => StageWait::Host {
                        wants: queued.wants.clone(),
                        since: queued.since,
                    },
                },
            ),
        _ => None,
    }
}

/// The stage of a live place that waits for room while a process runs
/// the conversation its start would carry, or flume could not read
/// whether one does, with what the last settle's live read and since
/// when, from its held state alone; none where no stage waits so.
pub(crate) fn session_wait(held: &HeldState) -> Option<SessionWait> {
    if held.phase != Phase::Live {
        return None;
    }
    held.stages.iter().find_map(|stage| {
        let room = stage
            .room
            .as_ref()
            .filter(|room| stage.state == StageState::WaitingForRoom && waits_on_session(room))?;
        Some(SessionWait {
            stage: stage.name.clone(),
            processes: room.live.clone(),
            unread: room.live_unread.clone(),
            since: stage.since,
        })
    })
}

/// The move a live place waits on its caller for, why, since when and
/// with what words, read from its held state alone, a person's answer to
/// the dialog its agent's program shows before it takes its prompt among
/// them, and for an answer whether its agent is kept open for it and
/// until when, or when and why it was let go and whether it is ended;
/// none where it waits on nobody, its next step being flume's or an
/// agent's, or the host's room
/// (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
/// A base place's is read from its submission and `on_branch`, the count
/// of the live places on its branch.
pub(crate) fn waiting_on(held: &HeldState, on_branch: Option<usize>) -> Option<WaitingOn> {
    if held.phase != Phase::Live {
        return None;
    }
    let place = &held.place;
    if base_place(&place.kind) {
        return base_waiting_on(held, on_branch.unwrap_or(0));
    }
    if held.chart.is_some() {
        return chart_waiting_on(held);
    }
    let last = held.stages.len().checked_sub(1)?;
    let waits = |act, stage: Option<usize>, why, since, words| {
        Some(WaitingOn {
            act,
            stage: stage.map(|index| held.stages[index].name.clone()),
            why,
            since,
            words,
            open_until: None,
            closed: None,
            cut_off_by: None,
        })
    };
    let submission = &held.submission;
    if let Some(words) = &submission.waiting {
        // A landing the forge refused: a retry of the kind's fix round, as
        // a place past its bound waits
        // (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands).
        if submission.landing_refused {
            return waits(
                Act::Retry,
                crate::submit::fix_round_of(held),
                Waits::ForgeRefused,
                submission.waiting_since,
                Some(words.clone()),
            );
        }
        let found = held.stages[last].state == StageState::EndedShort
            && held.stages[last].end.as_ref().and_then(|end| end.needs)
                == Some(StopKind::FoundWork);
        let failed = matches!(
            submission.verdict,
            Some(Verdict::Failed { .. } | Verdict::Conflict { .. })
        );
        if found || failed {
            return waits(
                Act::Retry,
                crate::submit::fix_round_of(held),
                Waits::PastBound,
                submission.waiting_since,
                Some(words.clone()),
            );
        }
        // A retry of the submission alone would be refused.
        if let Some(owed) = crate::amendments::owed(held).or_else(|| on_passed_over(held)) {
            return Some(owed);
        }
        return waits(
            Act::Retry,
            None,
            Waits::Submission,
            submission.waiting_since,
            Some(words.clone()),
        );
    }
    if let Some(owed) = crate::amendments::owed(held) {
        return Some(owed);
    }
    if let Some(index) = held.stages.iter().position(|stage| {
        matches!(
            stage.state,
            StageState::WaitingOnCaller | StageState::WaitingOnReadiness
        )
    }) {
        let stage = &held.stages[index];
        return match stage.state {
            StageState::WaitingOnCaller => waits(
                Act::Retry,
                Some(index),
                Waits::KindWaits,
                stage.since,
                Some(kind_waits(held, &stage.name)),
            ),
            _ => waits(
                Act::Retry,
                Some(index),
                Waits::Unready,
                stage.since,
                held.readiness
                    .failed()
                    .map(|step| format!("{}: {}", step.step, step.words)),
            ),
        };
    }
    let index = held.current?;
    let stage = &held.stages[index];
    match stage.state {
        StageState::Delivered | StageState::Finished if index == last => {
            // A place whose kind lands nothing is over by itself here,
            // unless its last stage is manual and still owes its word. One
            // whose kind lands is submitted, after its caller's finish where
            // that stage is manual, and after the retry of a stage that a
            // retry of a later one passed over.
            if let Some(passed) = on_passed_over(held) {
                Some(passed)
            } else if place.kind.lands {
                on_finish(held)
            } else if at_its_end(held) {
                None
            } else {
                Some(waits_for_done(stage.since))
            }
        }
        _ => stage_waits(held, index),
    }
}

impl Engine {
    /// A statechart place's run as status gives it, read from its held
    /// state, whether each region's state is final read from its statechart
    /// through the kinds seam, named among what status could not read where
    /// it cannot be; none for a simple kind's place.
    fn chart_status(&self, held: &HeldState, cannot_read: &mut Vec<String>) -> Option<ChartStatus> {
        let chart = held.chart.as_ref()?;
        let statechart = held.place.kind.statechart.as_ref()?;
        let charts = match self
            .resolver
            .kinds()
            .read_statechart(statechart, &chart.template)
        {
            Ok(charts) => Some(charts),
            Err(reason) => {
                cannot_read.push(format!("the statechart: {reason}"));
                None
            }
        };
        let state = chart.state.state();
        let regions = chart
            .state
            .regions
            .iter()
            .filter(|(path, _)| state.is_live(path))
            .map(|(path, held_state)| RegionStatus {
                region: path.clone(),
                state: held_state.clone(),
                since: chart.state.entered_at.get(path).copied(),
                is_final: charts
                    .as_ref()
                    .and_then(|charts| region_def(charts, path))
                    .and_then(|region| region.states.get(held_state))
                    .is_some_and(|state| state.is_final),
            })
            .collect();
        let answers = chart
            .answers
            .iter()
            .map(|given| AnswerStatus {
                given: given.clone(),
                applied: chart.state.applied.contains(&given.id),
            })
            .collect();
        let stages = chart
            .stages
            .iter()
            .map(|(path, recorded)| ChartStageStatus {
                stage: path.clone(),
                entry: recorded.entry,
                join: statechart
                    .stages
                    .get(path)
                    .map(|stage| stage.join)
                    .unwrap_or_default(),
                send_backs: recorded.send_backs,
                sessions: held
                    .stages
                    .iter()
                    .filter(|stage| {
                        stage
                            .session
                            .as_ref()
                            .is_some_and(|session| session.stage == *path)
                    })
                    .map(|stage| stage.name.clone())
                    .collect(),
            })
            .collect();
        Some(ChartStatus {
            regions,
            counters: chart.state.counters.clone(),
            over: chart.over,
            decisions: chart.decisions.clone(),
            answers,
            stages,
        })
    }
}

/// The region at `path` of a statechart read back, through its states'
/// own regions and the templates they run.
fn region_def<'a>(charts: &'a Charts, path: &str) -> Option<&'a weir_engine::Region> {
    let parts: Vec<&str> = path.split('.').collect();
    let mut region = charts.chart.regions.get(*parts.first()?)?;
    for pair in parts[1..].chunks(2) {
        let [state, name] = pair else {
            return None;
        };
        let state = region.states.get(*state)?;
        region = match state.regions.get(*name) {
            Some(own) => own,
            None => charts
                .templates
                .get(state.machine.as_deref()?)?
                .regions
                .get(*name)?,
        };
    }
    Some(region)
}

/// The move a statechart place waits on its caller for: the retry that gives
/// an amendment to an agent once the run is over; else its submission's,
/// where it waits on a retry of it; else the first of its sessions, in
/// the order recorded, of a stage that works, that waits on its caller,
/// as its kind says, delivered and manual, unready, asking, lost,
/// never begun, refused or stopped; none where none does. A session that
/// found work waits on no one: its stage's end is flume's to read.
fn chart_waiting_on(held: &HeldState) -> Option<WaitingOn> {
    if let Some(owed) = crate::amendments::owed(held) {
        return Some(owed);
    }
    let submission = &held.submission;
    if let Some(words) = &submission.waiting {
        return Some(WaitingOn {
            act: Act::Retry,
            stage: None,
            why: Waits::Submission,
            since: submission.waiting_since,
            words: Some(words.clone()),
            open_until: None,
            closed: None,
            cut_off_by: None,
        });
    }
    let session = (0..held.stages.len())
        .filter(|index| held.stages[*index].session.is_some() && crate::chart::works(held, *index))
        .find_map(|index| match holds_for_word(held, index) {
            true => Some(finish_of(held, index)),
            false => stage_waits(held, index),
        });
    if session.is_some() {
        return session;
    }
    let chart = held.chart.as_ref()?;
    // A decision standing waits on its caller's answer until one is given;
    // the next settle applies it.
    if let Some(decision) = chart
        .decisions
        .iter()
        .find(|decision| crate::chart::unapplied(chart, &decision.region).is_none())
    {
        return Some(WaitingOn {
            act: Act::Decide,
            stage: Some(decision.region.clone()),
            why: Waits::Decision,
            since: decision.since,
            words: Some(if decision.answers.is_empty() {
                decision.kind.clone()
            } else {
                format!("{}: {}", decision.kind, decision.answers.join(", "))
            }),
            open_until: None,
            closed: None,
            cut_off_by: None,
        });
    }
    // A session taken up again after the run's end is at work.
    if !chart.over || crate::amendments::holds_the_end(held) {
        return None;
    }
    // A run over whose kind lands nothing is over by itself, unless its last
    // stage is manual and not finished, whose word is its caller's done; one
    // that lands is submitted, and waits on the merge queue, after its
    // caller's finish where that stage is manual.
    if held.place.kind.lands {
        return on_finish(held);
    }
    if at_its_end(held) {
        return None;
    }
    let entered = chart.state.entered_at.iter();
    let regions = entered.filter(|(path, _)| !path.contains('.'));
    Some(waits_for_done(regions.map(|(_, at)| *at).max()))
}

/// The wait of a place whose kind lands on its caller's retry of a stage that a
/// retry of a later one passed over, once the last one ended: nothing of the
/// place is submitted before, a finish of the last one submits nothing, and no
/// landing ends the work. None while the merge queue has a submission of it.
fn on_passed_over(held: &HeldState) -> Option<WaitingOn> {
    let last = held.stages.len().checked_sub(1)?;
    let stage = &held.stages[last];
    let ended = matches!(stage.state, StageState::Delivered | StageState::Finished);
    if held.chart.is_some()
        || !held.place.kind.lands
        || held.current != Some(last)
        || !ended
        || held.submission.in_merge_queue()
    {
        return None;
    }
    let passed = crate::sending::stage_to_come(held)?;
    Some(WaitingOn {
        act: Act::Retry,
        stage: Some(held.stages[passed].name.clone()),
        why: Waits::Submission,
        since: stage.since,
        words: crate::sending::may_send(held).err(),
        open_until: None,
        closed: None,
        cut_off_by: None,
    })
}

/// The wait of a place whose kind lands on its caller's finish of its manual
/// last stage, which delivered; none where it waits for none, and while the
/// merge queue has a submission of it, but for one that a later commit passed
/// the word of
/// (a-stages-end-takes-the-policy-auto-or-manual).
fn on_finish(held: &HeldState) -> Option<WaitingOn> {
    let asks = !held.submission.in_merge_queue() || word_lapsed(held).is_some();
    let index = waits_for_finish(held).filter(|_| asks)?;
    Some(finish_of(held, index))
}

/// The wait on its caller's finish of the stage at `index`, which delivered.
fn finish_of(held: &HeldState, index: usize) -> WaitingOn {
    let stage = &held.stages[index];
    WaitingOn {
        act: Act::Finish,
        stage: Some(stage.name.clone()),
        why: Waits::Delivered,
        since: stage.since,
        words: Some(finish_words(held, index)),
        open_until: None,
        closed: None,
        cut_off_by: None,
    }
}

/// The wait of a place at its kind's end, since `since`, on its caller's
/// done.
pub(crate) fn waits_for_done(since: Option<Seconds>) -> WaitingOn {
    WaitingOn {
        act: Act::Done,
        stage: None,
        why: Waits::Delivered,
        since,
        words: None,
        open_until: None,
        closed: None,
        cut_off_by: None,
    }
}

/// The move the stage at `index` waits on its caller for from its own
/// state, a simple kind's or a statechart kind's session: a person's
/// answer to the dialog its agent's program shows; an answer to its
/// stop-short, but found work flume acts on; a retry where it is held, a
/// source of its context was not read, it is unready, lost, never begun,
/// refused or stopped, or where a command stage's run failed and no stage
/// took the failure on; none otherwise.
fn stage_waits(held: &HeldState, index: usize) -> Option<WaitingOn> {
    let stage = &held.stages[index];
    let on = |act, why, since, words| {
        Some(WaitingOn {
            act,
            stage: Some(stage.name.clone()),
            why,
            since,
            words,
            open_until: None,
            closed: None,
            cut_off_by: None,
        })
    };
    let retry = |why, words| on(Act::Retry, why, stage.since, words);
    // Its end closed with flume's own words where the computer's stop or its
    // user's sign-out made it, so a later stop changes nothing of it.
    let words = stage.end.as_ref().and_then(|end| end.words.as_deref());
    let cut_off_by = words.and_then(CutOff::of_words);
    let lost = |why| {
        let words = words.filter(|_| cut_off_by.is_some()).map(str::to_string);
        retry(why, words).map(|on| WaitingOn { cut_off_by, ..on })
    };
    match stage.state {
        StageState::Starting | StageState::Started => {
            let dialog = stage.start.as_ref()?.dialog.as_ref()?;
            on(
                Act::Answer,
                Waits::Dialog,
                Some(dialog.since),
                Some(dialog.words.clone()),
            )
        }
        StageState::EndedShort => {
            let found = stage.end.as_ref().and_then(|end| end.needs) == Some(StopKind::FoundWork);
            // No stage takes up what a session found that was started again
            // after the run's end.
            let taken = held.chart.is_some() && !crate::amendments::works_again(held, index);
            if crate::submit::sent_back_by(held, index) || (taken && found) {
                return None;
            }
            let end = stage.end.as_ref();
            let closed = end.and_then(|end| end.closed);
            retry(Waits::Answer, end.and_then(|end| end.words.clone())).map(|on| WaitingOn {
                open_until: end
                    .and_then(|end| end.open_until)
                    .filter(|_| closed.is_none()),
                closed,
                ..on
            })
        }
        StageState::WaitingOnCaller => retry(Waits::KindWaits, Some(kind_waits(held, &stage.name))),
        StageState::WaitingOnReadiness => retry(
            Waits::Unready,
            held.readiness
                .failed()
                .map(|step| format!("{}: {}", step.step, step.words)),
        ),
        // Its wait for room is none while a source of its context is not read.
        StageState::WaitingForRoom => {
            let unread = stage.room.as_ref().and_then(|room| room.context.clone());
            unread.and_then(|words| on(Act::Retry, Waits::Context, None, Some(words)))
        }
        StageState::Lost => lost(Waits::Lost),
        StageState::NeverBegun => lost(Waits::NeverBegun),
        StageState::Refused => retry(
            Waits::Refused,
            stage
                .refused_part
                .clone()
                .or_else(|| stage.refused_setting.clone()),
        ),
        StageState::Stopped => retry(Waits::Stopped, None),
        // A command stage's failed run whose stage still works, its failure
        // taken by no stage, waits on a retry or a drop from the end's
        // time, with the failure's words. So does an exit that its kind takes,
        // until the tick after its end takes it
        // (a-command-stages-failure-goes-on-only-where-its-kind-reads-it).
        StageState::Failed | StageState::Exited => {
            let failed = retry(Waits::Failed, words.map(str::to_string));
            failed.map(|on| WaitingOn { cut_off_by, ..on })
        }
        // A hibernating stage waits on no move of its caller's, and is
        // never stalled: a resume, a message or its answer wakes it.
        StageState::Hibernating => None,
        _ => None,
    }
}

/// The move a live base place waits on its caller for: none while a
/// place on its branch is live, since it waits on them and is never
/// stalled for it, or while its submission is open, since it waits on
/// the merge queue; else a retry of its submission, with the forge's
/// words where the merge queue holds its landing, which the forge
/// refused, with the merge queue's words where its last submission
/// failed, conflicted, was withdrawn or refused, and otherwise since the settle that
/// read none live
/// (a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live).
fn base_waiting_on(held: &HeldState, on_branch: usize) -> Option<WaitingOn> {
    let submission = &held.submission;
    let waits = |why, since, words| {
        Some(WaitingOn {
            act: Act::Retry,
            stage: None,
            why,
            since,
            words,
            open_until: None,
            closed: None,
            cut_off_by: None,
        })
    };
    if on_branch > 0 {
        return None;
    }
    // While its take is open, or it waits on the entries its conflict
    // named, it waits on the merge queue.
    if held.take.open() || held.contested.is_some() {
        return None;
    }
    if let Some(words) = &submission.waiting {
        let why = if submission.landing_refused {
            Waits::ForgeRefused
        } else {
            Waits::Submission
        };
        return waits(why, submission.waiting_since, Some(words.clone()));
    }
    // One being submitted for the first time is the merge queue's too.
    if submission_open(held) || submission.in_merge_queue() {
        return None;
    }
    waits(Waits::Unsubmitted, None, None)
}

/// The person's round the stage at `index` waits on, as status gives it;
/// none where it waits on none
/// (a-stage-that-proposes-waits-on-the-persons-round-in-boom).
fn round_status(held: &HeldState, index: usize) -> Option<crate::RoundStatus> {
    crate::round::waits_on_round(held, index).then_some(())?;
    let round = held.stages[index].round.as_ref()?;
    Some(crate::RoundStatus {
        origin: held.place.claims_origin.clone().unwrap_or_default(),
        waiting: round.waiting.clone(),
        since: round.since,
        ended: crate::round::idle_since(held, index),
        unread: round.unread.clone(),
    })
}

/// Each task of an agent's own work as status gives it, with how long it
/// had run at `now`, by the host's clock: none where its profile gives no
/// time it began
/// (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said).
fn own_tasks(tasks: &[OwnTask], now: Seconds) -> Vec<OwnTaskStatus> {
    tasks
        .iter()
        .map(|task| OwnTaskStatus {
            id: task.id.clone(),
            description: task.description.clone(),
            since: task.since,
            running: task.since.map(|since| now.saturating_sub(since)),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::telemetry::tests::{World, REPOSITORY};
    use crate::Answer;
    use crate::{Retry, Step};

    /// Another repository than the world's own, of the world's kinds.
    const OTHER: &str = "/other";

    /// A stage delivered before one its kind has wait starts nothing: the
    /// place waits on its caller's retry of the later one since the
    /// delivery, stalls once its bound has passed, and the retry starts it
    /// (each-wait-names-whom-or-what-it-waits-on).
    #[test]
    fn a_stage_that_its_kind_has_wait_is_a_question_to_the_caller() {
        let world = World::new();
        let KindsRead::Read { mut kinds, .. } =
            world.kinds.read_kinds(REPOSITORY, &Revision::new("any"))
        else {
            panic!("the world's kinds");
        };
        let fix = kinds
            .iter_mut()
            .find(|kind| kind.name == "fix")
            .expect("the fix kind");
        let check = Stage {
            name: "check".into(),
            ..fix.stages[0].clone()
        };
        fix.stages[0].policy = Policy::Manual;
        fix.stages.push(check);
        world.kinds.set_kinds(REPOSITORY, kinds);
        let id = world.launch("one");
        let engine = world.engine();
        engine.update(&id, |held| {
            crate::telemetry::tests::delivered(&mut held.stages[0]);
            Step::Write(())
        });
        let delivered_at = world.host.now();
        let settled = |engine: &Engine| {
            engine.settle(Some(&id));
            let held = world.store.held(&id).expect("the place");
            let waiting = held
                .waiting
                .unwrap_or_else(|| panic!("the place waits on nobody: {:?}", held.stages));
            let on = waiting.on;
            (
                held.stages[1].state,
                (on.act, on.stage, on.why, on.since),
                waiting.stalled,
            )
        };
        let on = (
            Act::Retry,
            Some("check".to_string()),
            Waits::KindWaits,
            Some(delivered_at),
        );
        assert_eq!(
            settled(&engine),
            (StageState::WaitingOnCaller, on.clone(), false),
            "once code delivered"
        );
        world.host.advance(STALL_AFTER);
        assert_eq!(
            settled(&engine),
            (StageState::WaitingOnCaller, on, true),
            "once the bound passed"
        );
        let answer = engine.retry(&id, Retry::Stage("check".into()), None, false);
        assert!(answer.refusal().is_none(), "{answer:?}");
        let held = world.store.held(&id).expect("the place");
        assert_eq!((held.stages[1].starts, held.waiting), (1, None));
    }

    /// place-status' "Every read of one answer shares the bound".
    #[test]
    fn every_read_of_a_status_shares_one_bound() {
        let world = World::new();
        world.git.init(OTHER, "main");
        let KindsRead::Read { kinds, .. } =
            world.kinds.read_kinds(REPOSITORY, &Revision::new("any"))
        else {
            panic!("the world's kinds");
        };
        let binding = |merge_queue: Option<&str>| Binding {
            place: Some("trees".into()),
            change: None,
            merge_queue: merge_queue.map(str::to_string),
            claims: None,
        };
        world.kinds.set_kinds(OTHER, kinds);
        world.kinds.set_binding(OTHER, binding(Some("queue")));
        let desk = world.launch("desk");
        world.launch("one");
        world.launch("two");
        let answer = world.engine().launch(&Launch {
            repository: OTHER.into(),
            kind: "fix".into(),
            name: "three".into(),
            base: "main".into(),
            brief: Some("mend it".into()),
            ..Launch::default()
        });
        assert!(matches!(answer, Answer::Launched { .. }), "{answer:?}");
        // The desk as a standing role's place, with a checkout whose
        // binding names the merge queue and one whose names none.
        let checkout = |folder: &str, merge_queue| CheckoutHeld {
            repository: format!("/code/{folder}"),
            address: None,
            folder: folder.into(),
            base: "main".into(),
            binding: binding(merge_queue),
            revision: flume_fakes::commit(1),
            base_from: Some(flume_seams::BaseFrom::NoOrigin),
            moved_at: None,
            unmoved: None,
        };
        let read = world.store.versioned(&desk).expect("the desk");
        world.store.write(&desk, Some(read.version), None);
        let mut held = read.state;
        held.trace = None;
        held.place.checkouts = vec![checkout("queued", Some("queue")), checkout("fetched", None)];
        world.store.put(&desk, held);
        world.kinds.set_binding_held(
            "/named",
            BindingHeld::Read {
                branch: "main".into(),
                revision: flume_fakes::commit(1),
                from: HeldFrom::Origin,
                declaration: None,
                binding: binding(Some("queue")),
            },
        );
        let already = world.queue.bounds().len();
        assert!(world.fetcher.bounds().is_empty());

        let before = Instant::now();
        let answer = world.engine().status_of(None, &["/named".to_string()]);
        let after = Instant::now();
        let Answer::Status { places, .. } = answer else {
            panic!("a status");
        };
        assert_eq!(places.len(), 4);
        let queued = world.queue.bounds().split_off(already);
        let mut read: Vec<&str> = queued.iter().map(|(at, _)| at.as_str()).collect();
        read.sort_unstable();
        assert_eq!(
            read,
            vec!["/code/queued", REPOSITORY, "/named", OTHER],
            "each repository read once"
        );
        let fetched = world.fetcher.bounds();
        assert_eq!(fetched.len(), 1, "{fetched:?}");
        assert_eq!(fetched[0].0, "/code/fetched");
        let bound = queued[0].1;
        assert!(
            queued.iter().chain(&fetched).all(|(_, at)| *at == bound),
            "one moment bounds them all: {queued:?} {fetched:?}"
        );
        assert_eq!(MERGE_QUEUE_WITHIN, Duration::from_secs(10));
        assert!(
            before + MERGE_QUEUE_WITHIN <= bound && bound <= after + MERGE_QUEUE_WITHIN,
            "10 seconds from the ask"
        );
    }

    /// caller-waits' "The move in status and in the stall": a simple
    /// kind's place, a statechart kind's and a base place's.
    #[test]
    fn a_submission_the_merge_queue_does_not_hold_is_the_callers_move() {
        let words = "the merge queue holds nothing of its submission";
        let at_ten = 36_000;
        let simple = {
            let mut held = crate::telemetry::tests::held();
            held.place.kind.lands = true;
            held.stages[0].state = StageState::Delivered;
            held
        };
        let mut charted = simple.clone();
        charted.chart = Some(
            serde_json::from_value(serde_json::json!({
                "state": { "regions": {}, "entered_at": {} },
                "template": "",
                "over": true,
            }))
            .unwrap(),
        );
        let mut base = simple.clone();
        base.place.kind.stages = vec![];
        base.stages = vec![];
        base.current = None;
        for (kind, mut held) in [("simple", simple), ("statechart", charted), ("base", base)] {
            held.submission.submits = 1;
            held.submission.waiting = Some(words.into());
            held.submission.waiting_since = Some(at_ten);
            for (minutes, stalls) in [(0, false), (4, false), (5, true)] {
                let now = at_ten + minutes * 60;
                crate::held::read_stall(&mut held, now, Some(0), &|_| None);
                let waiting = held.waiting.clone().expect("a wait");
                assert_eq!(
                    (
                        waiting.on.act,
                        waiting.on.stage.as_deref(),
                        waiting.on.why,
                        waiting.on.since,
                        waiting.on.words.as_deref(),
                    ),
                    (
                        Act::Retry,
                        None,
                        Waits::Submission,
                        Some(at_ten),
                        Some(words)
                    ),
                    "{kind}, {minutes} minutes on"
                );
                assert_eq!(waiting.stalled, stalls, "{kind}, {minutes} minutes on");
            }
        }
    }
}
