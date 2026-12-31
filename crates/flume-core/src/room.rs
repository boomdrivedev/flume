//! The host's queue. A stage starts only while the agents running on the
//! host, every caller's and every stream's counted together, are under the
//! bound that its configuration states, its stream's agents are under the
//! stream's bound, and an account of its pool is usable. Otherwise it
//! waits for room
//! (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
//! Every settle starts the stages waiting, as many as there is room for:
//! the streams of higher priority first, within them the places of higher
//! priority, and equals in the order they came to wait. It passes over a
//! stage whose stream has no room, or whose pool has no usable account,
//! without holding the host's room for it, and ends no agent for one.
//! Within a stream, a stage of a label running fewer agents than it is
//! owed starts first. A stage starts only while its stream's room passes
//! what the stream's other labels hold reserved and do not use. A stream
//! whose labels are at fault starts no stage
//! (a-label-is-a-share-of-its-streams-agents-and-nothing-more). A place's
//! priority is its caller's, given at the launch and changed after, and a
//! stream's priority is the host's. A host that states no bound, in a
//! stream that states none, has no queue. A stage of a place whose stream
//! a live control paused for the place's drive waits for its resume, and
//! the queue passes over it as over a stage whose stream has no room
//! (a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place).

use crate::accounts::{spent_until, AccountRoom, PoolRoom, Programs, Readings, Usable, THRESHOLD};
use crate::answer::and_list;
use crate::clues::TerminalsRead;
use crate::context::{ContextUnread, ContextWait, ContextWanted, StageOf, StartContext};
use crate::deliveries::AgentRead;
use crate::joined::EveryPlace;
use crate::joined::SharedState;
use crate::live::waits_on_session;
use crate::machine::asks::requests::SetPriority;
use crate::proposed::StartClaims;
use crate::spent::account_document;
use crate::start::{Claim, ReadFirst, Unclaimed};
use crate::status::expired;
use crate::{
    AccountPast, AccountStatus, Act, Answer, CallerWait, Engine, HoldingAccount, HoldingStart,
    HostStatus, LabelStatus, PoolStatus, Queued, Reserves, RoomWanted, SpentWindow, StreamControls,
    StreamStart, StreamStatus, TitleFrom, TitleHeld,
};
use flume_seams::doors;
use flume_seams::limits::Name;
use flume_seams::*;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

/// How a claim admits a start, with the queue as the room lock found it.
#[derive(Clone, Copy)]
pub(crate) enum Admit<'a> {
    /// A stage due to start: it waits unless the host, its stream and its
    /// pool have room and no stage waiting that ranks ahead of it could
    /// start now.
    Queue(&'a Queue),
    /// A stage the queue admits from waiting for room.
    Waiting(&'a Queue),
}

impl<'a> Admit<'a> {
    pub fn queue(self) -> &'a Queue {
        match self {
            Admit::Queue(queue) | Admit::Waiting(queue) => queue,
        }
    }
}

/// The host's agents running, its bound, each stream's, each stream's
/// pool and each pool's accounts, and the stages waiting for room, in the
/// order they would start, read under the room lock.
pub(crate) struct Queue {
    pub running: u32,
    pub bound: Option<u32>,
    pub streams: BTreeMap<String, StreamRoom>,
    /// Each stream's pool, the stream's own or the host's, with where it
    /// came from, none when neither names one.
    pub stream_pools: BTreeMap<String, Option<PoolNamed>>,
    /// Each pool a stream takes its accounts from, by name, when the
    /// host's configuration declares it.
    pub pools: BTreeMap<String, PoolRoom>,
    pub waiting: Vec<Waiting>,
    /// Each stage of a live place that waits on its caller's word, as its kind says
    /// or on its place's failed readiness, with its stream, from the same
    /// read of every place, the earliest first.
    pub on_caller: Vec<(String, CallerWait)>,
    /// Each start that holds room, which the counts of `running`, of each
    /// stream, label and account were read from in one pass
    /// (a-start-holds-room-only-while-its-agent-lives).
    pub holding: Vec<HoldingStart>,
    /// Each drive's live controls on this host, by the drive's id: the
    /// drives whose places stand on the host, the host's own and those it
    /// is attached to, each that holds a mark or a record.
    pub controls: BTreeMap<String, DriveControls>,
    /// Why the live controls of a drive could not be read, by the drive's
    /// id: no stage of its places starts until they are.
    pub controls_unread: BTreeMap<String, String>,
}

/// A stream's agents running, its bound, its priority among streams, the
/// threshold it states on its pool's accounts, none where it states none,
/// the session it names, the sessions it names for kinds and their stages,
/// its labels' shares, whether what they are owed is held, and why its
/// labels refuse its starts. A stream that a live place runs in and that
/// the host's configuration no longer declares states no bound, ranks at
/// zero, names no session and has no labels.
#[derive(Clone, Default)]
pub(crate) struct StreamRoom {
    pub running: u32,
    /// Each live start the queue's read counted in `running`, with the
    /// label it started under.
    pub starts: Vec<StreamStart>,
    pub bound: Option<u32>,
    pub priority: i64,
    pub threshold: Option<u32>,
    pub session: Option<String>,
    pub kinds: BTreeMap<String, KindSessions>,
    pub labels: BTreeMap<String, LabelRoom>,
    /// What its labels are owed and hold reserved is held: it states a
    /// bound and its labels are at no fault.
    pub held: bool,
    /// Why its labels refuse every start of the stream, none when they
    /// do not.
    pub fault: Option<String>,
    /// Why its multiplexer runs no agent, a terminal profile the resolver
    /// does not carry, which refuses every start of the stream; none
    /// when it runs them.
    pub uncarried: Option<String>,
}

/// A label's share of its stream as the queue reads it: the stream's
/// agents it is owed, those of them it holds reserved, and its agents
/// running, each counted toward the label it started under until it ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct LabelRoom {
    pub owed: u32,
    pub reserved: u32,
    pub running: u32,
}

impl LabelRoom {
    /// The stream's agents it holds reserved and does not use: what it
    /// holds reserved less its agents running, from zero.
    pub fn reserved_unused(&self) -> u32 {
        self.reserved.saturating_sub(self.running)
    }
}

impl StreamRoom {
    /// The stream `name` as the host's configuration declares it, its
    /// labels running none yet.
    pub(crate) fn of(name: &str, stream: Stream) -> StreamRoom {
        let fault = fault_of(name, &stream);
        StreamRoom {
            running: 0,
            starts: vec![],
            held: stream.agents.is_some() && fault.is_none(),
            bound: stream.agents,
            priority: stream.priority,
            threshold: stream.threshold,
            session: stream.session,
            kinds: stream.kinds,
            labels: stream
                .labels
                .into_iter()
                .map(|(label, share)| {
                    (
                        doors::label(&label),
                        LabelRoom {
                            owed: share.owed,
                            reserved: share.reserved,
                            running: 0,
                        },
                    )
                })
                .collect(),
            fault,
            uncarried: None,
        }
    }

    /// The stream's agents that may yet start; none where it states no
    /// bound.
    pub fn room(&self) -> Option<u32> {
        self.bound.map(|bound| bound.saturating_sub(self.running))
    }

    /// Whether a stage of `label` starts before the stream's others: what
    /// its labels are owed is held and the label runs fewer agents than it
    /// is owed.
    pub fn below_owed(&self, label: Option<&str>) -> bool {
        self.held
            && label
                .and_then(|label| self.labels.get(label))
                .is_some_and(|room| room.running < room.owed)
    }

    /// The stream's agents its labels other than `label` hold reserved and
    /// do not use, and those labels, when what its labels are owed is
    /// held. A stage of no label counts every label's.
    pub fn reserved_for(&self, label: Option<&str>) -> (u32, Vec<String>) {
        if !self.held {
            return (0, vec![]);
        }
        let keeping: Vec<(&String, u32)> = self
            .labels
            .iter()
            .filter(|(name, _)| Some(name.as_str()) != label)
            .map(|(name, room)| (name, room.reserved_unused()))
            .filter(|(_, kept)| *kept > 0)
            .collect();
        (
            keeping.iter().map(|(_, kept)| kept).sum(),
            keeping.into_iter().map(|(name, _)| name.clone()).collect(),
        )
    }

    /// The stream `name`'s own session: the one it names, else the one
    /// named by its name, and, for the host's default stream naming none,
    /// the terminal's own.
    pub fn own_session(&self, name: &str) -> SessionHeld {
        match (&self.session, name) {
            (Some(session), _) => SessionHeld {
                name: Some(session.clone()),
                from: SessionFrom::Stream,
            },
            (None, DEFAULT_STREAM) => SessionHeld {
                name: None,
                from: SessionFrom::Own,
            },
            (None, _) => SessionHeld {
                name: Some(name.to_string()),
                from: SessionFrom::StreamName,
            },
        }
    }

    /// The session a stage `stage` of the kind `kind` opens in, in the
    /// stream `name`, when its launch names none: the one the stream names
    /// for the kind's stage, else for the kind, else its own
    /// (an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place).
    /// It is refused naming the table and the key when the stream's table
    /// for the kind, or for the stage, holds another key. It is refused
    /// naming both streams when the session it names is one that another
    /// stream of `others` gives by its word. A table for a kind or a stage
    /// that the place does not run is never read.
    pub fn session_for(
        &self,
        name: &str,
        kind: &str,
        stage: &str,
        others: &BTreeMap<String, StreamRoom>,
    ) -> Result<SessionHeld, String> {
        let Some(table) = self.kinds.get(kind) else {
            return Ok(self.own_session(name));
        };
        if let Some(refused) = kind_other_key(name, kind, table) {
            return Err(refused);
        }
        if let Some(staged) = table.stages.get(stage) {
            if let Some(refused) = stage_fault(name, kind, stage, staged, others) {
                return Err(refused);
            }
            if let Some(session) = &staged.session {
                return Ok(SessionHeld {
                    name: Some(session.clone()),
                    from: SessionFrom::StreamStage,
                });
            }
        }
        match &table.session {
            Some(session) => match kind_theirs(name, kind, session, others) {
                Some(refused) => Err(refused),
                None => Ok(SessionHeld {
                    name: Some(session.clone()),
                    from: SessionFrom::StreamKind,
                }),
            },
            None => Ok(self.own_session(name)),
        }
    }

    /// Each session the stream names for its kinds and their stages, by
    /// its name, with each kind and each `<kind>.<stage>` it names it for
    /// and the layer of `configuration` that names it.
    pub fn named_sessions(
        &self,
        name: &str,
        configuration: &HostConfiguration,
    ) -> Vec<NamedSession> {
        let mut sessions: BTreeMap<String, NamedSession> = BTreeMap::new();
        for (kind, table) in &self.kinds {
            if let Some(session) = &table.session {
                named_session(&mut sessions, session).kinds.push(NamedFor {
                    name: kind.clone(),
                    layer: layer_at(configuration, &["streams", name, "kinds", kind, "session"]),
                });
            }
            for (stage, staged) in &table.stages {
                if let Some(session) = &staged.session {
                    named_session(&mut sessions, session).stages.push(NamedFor {
                        name: format!("{kind}.{stage}"),
                        layer: layer_at(
                            configuration,
                            &["streams", name, "kinds", kind, "stages", stage, "session"],
                        ),
                    });
                }
            }
        }
        sessions.into_values().collect()
    }

    /// Each fault of the stream's tables for its kinds and their stages,
    /// once by its table, with the refusal it causes every start that
    /// reads it: another key it holds, else a session it names that
    /// another stream of `others` gives by its word.
    pub fn faults(&self, name: &str, others: &BTreeMap<String, StreamRoom>) -> Vec<TableFault> {
        let mut faults = vec![];
        for (kind, table) in &self.kinds {
            let refused = kind_other_key(name, kind, table).or_else(|| {
                let session = table.session.as_ref()?;
                kind_theirs(name, kind, session, others)
            });
            if let Some(refused) = refused {
                faults.push(TableFault {
                    table: format!("streams.{name}.kinds.{kind}"),
                    refused,
                });
            }
            for (stage, staged) in &table.stages {
                if let Some(refused) = stage_fault(name, kind, stage, staged, others) {
                    faults.push(TableFault {
                        table: format!("streams.{name}.kinds.{kind}.stages.{stage}"),
                        refused,
                    });
                }
            }
        }
        faults
    }

    /// Each session the stream `name`'s agents open in by its word, with
    /// how it gives it: its own, by its name when it names none, and
    /// each it names for a kind or a kind's stage.
    pub(crate) fn words(&self, name: &str) -> Vec<(String, String)> {
        let own = self.own_session(name);
        let mut words: Vec<(String, String)> = own
            .name
            .map(|session| {
                let word = match own.from {
                    SessionFrom::Stream => "its own session",
                    _ => "its own session, by its name",
                };
                (session, word.to_string())
            })
            .into_iter()
            .collect();
        for (kind, table) in &self.kinds {
            if let Some(session) = &table.session {
                words.push((
                    session.clone(),
                    format!("the session it names for the kind {kind}"),
                ));
            }
            for (stage, staged) in &table.stages {
                if let Some(session) = &staged.session {
                    words.push((
                        session.clone(),
                        format!("the session it names for the stage {kind}.{stage}"),
                    ));
                }
            }
        }
        words
    }
}

/// Why the stream `name`'s table for the stage `stage` of `kind`
/// refuses the stage's starts: another key it holds, else a session
/// it names that another stream of `others` gives by its word.
fn stage_fault(
    name: &str,
    kind: &str,
    stage: &str,
    staged: &StageSession,
    others: &BTreeMap<String, StreamRoom>,
) -> Option<String> {
    let at = format!("streams.{name}.kinds.{kind}.stages.{stage}");
    if let Some(key) = staged.unknown.first() {
        return Some(format!(
            "{at}.{key}: a stream's table for a kind's stage holds the session its agents \
             open in alone"
        ));
    }
    let session = staged.session.as_ref()?;
    theirs(
        name,
        session,
        &at,
        &format!("the stage {kind}.{stage}"),
        others,
    )
}

/// Why the session `session` the stream `name` names for `kind`
/// refuses the starts that open there: it is one another stream of
/// `others` gives by its word.
fn kind_theirs(
    name: &str,
    kind: &str,
    session: &str,
    others: &BTreeMap<String, StreamRoom>,
) -> Option<String> {
    theirs(
        name,
        session,
        &format!("streams.{name}.kinds.{kind}"),
        &format!("the kind {kind}"),
        others,
    )
}

/// Why the stream `name`'s table for `kind` refuses every start of the
/// kind: another key it holds.
fn kind_other_key(name: &str, kind: &str, table: &KindSessions) -> Option<String> {
    table.unknown.first().map(|key| {
        format!(
            "streams.{name}.kinds.{kind}.{key}: a stream's table for a kind holds the session \
             its agents open in and its stages' tables alone"
        )
    })
}

/// Why the session `session` the stream `name` names for `named_for` in
/// its table at `at` refuses the starts that open there: it is one
/// another stream of `others` gives by its word, which names both
/// streams; none when no other stream gives it.
fn theirs(
    name: &str,
    session: &str,
    at: &str,
    named_for: &str,
    others: &BTreeMap<String, StreamRoom>,
) -> Option<String> {
    if let Some(unfit) = unfit_name(&format!("{at}.session"), session) {
        return Some(unfit);
    }
    let (other, word) = others
        .iter()
        .filter(|(other, _)| other.as_str() != name)
        .find_map(|(other, room)| {
            room.words(other)
                .into_iter()
                .find(|(named, _)| named == session)
                .map(|(_, word)| (other, word))
        })?;
    Some(format!(
        "{at}.session: the session {session} the stream {name} names for {named_for} is the \
         stream {other}'s, {word}, and a session a stream names for a kind or a stage is that \
         stream's alone"
    ))
}

/// The session `session` among `sessions`, added naming no kind or stage
/// yet where it is not there.
fn named_session<'a>(
    sessions: &'a mut BTreeMap<String, NamedSession>,
    session: &str,
) -> &'a mut NamedSession {
    sessions
        .entry(session.to_string())
        .or_insert_with(|| NamedSession {
            name: session.to_string(),
            kinds: vec![],
            stages: vec![],
        })
}

/// The layer `configuration` gives the value at `path`, its dotted key
/// as the host's configuration writes it, each part bare where TOML
/// allows and quoted otherwise; managed when it gives none.
fn layer_at(configuration: &HostConfiguration, path: &[&str]) -> ConfigLayer {
    let key = path
        .iter()
        .map(|part| {
            if !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
            {
                (*part).to_string()
            } else {
                format!("{part:?}")
            }
        })
        .collect::<Vec<_>>()
        .join(".");
    configuration
        .values
        .iter()
        .find(|value| value.key == key)
        .map_or(ConfigLayer::Managed, |value| value.layer)
}

/// Why no event of a start could hold what the stream `name` is named by: its
/// own name, the session it gives or `pool`, the pool that its starts take
/// their accounts from. The configuration is read all the same, and only what
/// runs in the stream is refused.
pub(crate) fn unfit_of(name: &str, stream: &Stream, pool: Option<&str>) -> Option<String> {
    let session = stream.session.as_deref();
    Name::asked("the name of a stream", name)
        .err()
        .or_else(|| unfit_name(&format!("streams.{name}.session"), session?))
        .or_else(|| unfit_name(&format!("the pool of the stream {name}"), pool?))
}

/// Why no event could hold `name`, which `field` gives.
fn unfit_name(field: &str, name: &str) -> Option<String> {
    doors::configured(field, name).err()
}

/// Why the labels of the stream `name` refuse its starts: a label's table
/// holding another key, then a label holding more reserved than it is
/// owed, then what its labels are owed past the stream's bound; none when
/// none of them holds.
fn fault_of(name: &str, stream: &Stream) -> Option<String> {
    let other = stream.labels.iter().find_map(|(label, share)| {
        share.unknown.first().map(|key| {
            format!(
                "streams.{name}.labels.{label}.{key}: a label's table holds owed and reserved \
                 alone; its stream's pool, points and pace are its budget"
            )
        })
    });
    let more_reserved = || {
        stream.labels.iter().find_map(|(label, share)| {
            (share.reserved > share.owed).then(|| {
                format!(
                    "the label {label} of the stream {name} holds {} reserved of the {} it is \
                     owed, and a label holds reserved no more than it is owed",
                    share.reserved, share.owed
                )
            })
        })
    };
    let past_bound = || {
        let bound = stream.agents?;
        let total = stream
            .labels
            .values()
            .fold(0u32, |total, share| total.saturating_add(share.owed));
        (total > bound).then(|| {
            let each: Vec<String> = stream
                .labels
                .iter()
                .filter(|(_, share)| share.owed > 0)
                .map(|(label, share)| format!("{label} {}", share.owed))
                .collect();
            format!(
                "the stream {name}'s labels are owed {total} in all, {}, past its bound of {bound}",
                and_list(&each)
            )
        })
    };
    other.or_else(more_reserved).or_else(past_bound)
}

/// What places a stage among those waiting: its stream, its stream's
/// priority then its place's, the order it came to wait, since when, and
/// whether its label runs fewer agents than it is owed.
struct Standing<'a> {
    stream: &'a str,
    rank: (i64, i64),
    order: u64,
    since: Option<Seconds>,
    below: bool,
}

/// The positions of `standings` in the order their stages start: by
/// their streams' priority, then their places', then the order they came
/// to wait; then, within each stream, its stages in the positions its
/// stages hold, a stage whose label runs fewer than it is owed first,
/// each part in that order.
fn start_order(standings: &[Standing<'_>]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..standings.len()).collect();
    order.sort_by(|&a, &b| {
        let (a, b) = (&standings[a], &standings[b]);
        b.rank
            .cmp(&a.rank)
            .then(a.order.cmp(&b.order))
            .then(a.since.cmp(&b.since))
    });
    let streams: BTreeSet<&str> = standings.iter().map(|standing| standing.stream).collect();
    for stream in streams {
        let positions: Vec<usize> = (0..order.len())
            .filter(|&at| standings[order[at]].stream == stream)
            .collect();
        let (below, rest): (Vec<usize>, Vec<usize>) = positions
            .iter()
            .map(|&at| order[at])
            .partition(|&index| standings[index].below);
        for (at, index) in positions.into_iter().zip(below.into_iter().chain(rest)) {
            order[at] = index;
        }
    }
    order
}

/// The order status gives the host's streams in: the higher priority
/// first, then by name.
fn status_order(a: (i64, &str), b: (i64, &str)) -> std::cmp::Ordering {
    b.0.cmp(&a.0).then(a.1.cmp(b.1))
}

/// The host's capacity: its agents running, its bound and its room, and
/// each of its streams in status's order, as one reading of the room
/// queue gives them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostCapacity {
    pub running: u32,
    pub bound: Option<u32>,
    pub room: Option<u32>,
    pub streams: Vec<StreamCapacity>,
}

/// One stream of the host's capacity: its name, its priority, its agents
/// running, its bound and its room, none of the last two when it states
/// no bound, and each stage that waits for room in it, in the order they
/// would start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamCapacity {
    pub name: String,
    pub priority: i64,
    pub running: u32,
    pub bound: Option<u32>,
    pub room: Option<u32>,
    /// Each stage that waits for room in the stream, of every drive, in
    /// the order of its stream's queue in status. A stage's place in line
    /// is its position here, from 1.
    pub waiting: Vec<WaitingStage>,
}

/// A stage that waits for room in a stream of the host's capacity: its
/// place, its place's id in flume's store, none where its document names
/// no trace, its place's drive, its stage, and the one reason that holds
/// it as status gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitingStage {
    pub place: PlaceId,
    pub store_id: Option<String>,
    pub drive: String,
    pub stage: String,
    pub wants: RoomWanted,
}

/// A stage waiting for room.
pub(crate) struct Waiting {
    pub place: PlaceId,
    /// Its place's id in flume's store, none where its document names no
    /// trace.
    pub store_id: Option<String>,
    /// Its place's drive.
    pub drive: String,
    pub index: usize,
    pub stage: String,
    pub stream: String,
    pub stream_priority: i64,
    /// The label its place resolves to as the queue reads it.
    pub label: Option<String>,
    /// The programs that can run it, by which its pool's accounts are
    /// usable: the one a layer names, or, where none above flume's default
    /// does, those of its pool's accounts that can run it; none where it
    /// has no pool or its settings name no program.
    pub programs: Option<Vec<String>>,
    pub priority: i64,
    pub order: u64,
    pub since: Option<Seconds>,
    pub words: Option<String>,
    /// It waits while a process runs the conversation its start would
    /// carry, or flume could not read whether one does, as the last settle
    /// read it: it starts only once a claim reads none.
    pub session: bool,
    /// Each process the last settle read running that conversation.
    pub live: Vec<LiveProcess>,
    /// What the last settle could not read of whether one runs it.
    pub live_unread: Option<String>,
    /// Whether its stream's word for where its kind or its stage opens
    /// refuses it.
    pub session_refused: bool,
    /// Its wait on a source of its context, where the last ask of it
    /// failed.
    pub context: Option<ContextWait>,
    /// Whether its place waits on its caller for that context, as its state
    /// says after a restart too, so it waits on no room.
    pub unread: bool,
    /// Whether its context is read now, for its start.
    pub reads_context: bool,
}

impl Waiting {
    /// The stage that waits: its place and its index there.
    fn key(&self) -> StageOf {
        (self.place.clone(), self.index)
    }

    /// Its rank: its stream's priority, then its place's.
    fn rank(&self) -> (i64, i64) {
        (self.stream_priority, self.priority)
    }

    /// Whether the room its claim would refuse it for has no bearing: its
    /// pool holds an account of a program that can run it, its stream's
    /// labels are at no fault, its stream's word for where it opens
    /// refuses it not and its stream's multiplexer runs agents.
    fn runs(&self, queue: &Queue) -> bool {
        let stream = queue.stream(&self.stream);
        queue.runs(&self.stream, self.programs.as_deref())
            && stream.fault.is_none()
            && !self.session_refused
            && stream.uncarried.is_none()
    }

    /// What holds it now short of its turn, none when it could start: a
    /// process of its conversation first, since nothing of the host's frees
    /// it while one runs; then what [`Waiting::room_wanted`] gives
    /// (status-gives-each-fact-of-each-place-with-where-it-came-from).
    fn wants(&self, queue: &Queue) -> Option<RoomWanted> {
        if self.session {
            return Some(RoomWanted::Conversation {
                processes: self.live.clone(),
                unread: self.live_unread.clone(),
            });
        }
        self.room_wanted(queue)
    }

    /// What holds it now, whatever runs its conversation: a source of its
    /// context that could not be asked, since nothing of the host's frees it
    /// either; then its stream's resume, where a live control paused the
    /// stream for its place's drive; then the room its queue reads it short of.
    fn room_wanted(&self, queue: &Queue) -> Option<RoomWanted> {
        if let Some(wait) = &self.context {
            return Some(wait.unread.wanted());
        }
        queue.paused(&self.stream, &self.drive).or_else(|| {
            queue.wants(
                &self.stream,
                self.label.as_deref(),
                self.programs.as_deref(),
            )
        })
    }
}

impl Queue {
    /// The agents that may yet start on the host; none where it states no
    /// bound.
    pub fn room(&self) -> Option<u32> {
        self.bound.map(|bound| bound.saturating_sub(self.running))
    }

    /// The want of a stage of `drive`'s places in `stream`, where a live
    /// control paused the stream for that drive on this host: the stream,
    /// the drive and the control; or where the drive's live controls could
    /// not be read, with why
    /// (a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place).
    pub fn paused(&self, stream: &str, drive: &str) -> Option<RoomWanted> {
        if let Some(why) = self.controls_unread.get(drive) {
            return Some(RoomWanted::ControlsUnread {
                drive: drive.to_string(),
                why: why.clone(),
            });
        }
        let mark = self.controls.get(drive)?.paused(stream)?;
        Some(RoomWanted::Paused {
            stream: stream.to_string(),
            drive: drive.to_string(),
            control: mark.control.clone(),
        })
    }

    /// Each drive's marks on the stream `stream`, in order of the drive's
    /// id, none for a drive that holds neither mark on it.
    pub fn stream_controls(&self, stream: &str) -> Vec<StreamControls> {
        self.controls
            .iter()
            .filter_map(|(drive, controls)| {
                let marks = controls.marks(stream).filter(|marks| !marks.is_empty())?;
                Some(StreamControls {
                    drive: drive.clone(),
                    paused: marks.paused.clone(),
                    draining: marks.draining.clone(),
                })
            })
            .collect()
    }

    /// The stream `name` as the queue reads it.
    pub fn stream(&self, name: &str) -> StreamRoom {
        self.streams.get(name).cloned().unwrap_or_default()
    }

    /// Where the stage `stage` of the kind `kind` in `stream` with
    /// `settings` opens: none beside the pane its settings name, else the
    /// session its launch names, else the one its stream names for the
    /// kind's stage, else for the kind, else the stream's own, as the
    /// host's configuration stands now
    /// (an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place).
    /// It is refused when the stream's word for the kind or the stage that
    /// it reads is at fault.
    pub fn session_of(
        &self,
        stream: &str,
        kind: &str,
        stage: &str,
        settings: &Settings,
    ) -> Result<Option<SessionHeld>, String> {
        if settings.beside.is_some() {
            return Ok(None);
        }
        match &settings.session {
            Some(name) => Ok(Some(SessionHeld {
                name: Some(name.clone()),
                from: SessionFrom::Launch,
            })),
            None => self
                .stream(stream)
                .session_for(stream, kind, stage, &self.streams)
                .map(Some),
        }
    }

    /// The pool a stage of `stream` takes its account from, none when
    /// neither the stream nor the host names one.
    pub fn pool_of(&self, stream: &str) -> Option<&str> {
        self.stream_pools
            .get(stream)?
            .as_ref()
            .map(|named| named.name.as_str())
    }

    /// Where the pool of `stream` came from, its own `pool` or the host's,
    /// none when neither names one
    /// (status-gives-each-fact-of-each-place-with-where-it-came-from).
    pub fn pool_from(&self, stream: &str) -> Option<PoolFrom> {
        self.stream_pools
            .get(stream)?
            .as_ref()
            .map(|named| named.from)
    }

    /// The account `name` of the pool `pool`, as the queue reads it.
    pub fn account(&self, pool: &str, name: &str) -> Option<&AccountRoom> {
        self.pools.get(pool)?.account(name)
    }

    /// The threshold `stream` holds the accounts of `pool` past, where it
    /// is its pool and the stream states one below the pool's; none where
    /// the pool's alone holds
    /// (a-stream-may-hold-its-own-threshold-below-its-pools).
    fn held_below(&self, stream: &str, pool: &str) -> Option<u32> {
        if self.pool_of(stream) != Some(pool) {
            return None;
        }
        let own = self.pools.get(pool)?.threshold;
        self.streams
            .get(stream)?
            .threshold
            .filter(|threshold| *threshold < own)
    }

    /// The pool a stage of `stream` takes its account from, by its name,
    /// and its room as the stream reads it: the pool's own where the
    /// stream states no threshold or one at or above the pool's, else a
    /// copy whose every account's threshold is the stream's; none where
    /// neither the stream nor the host names a pool, and no room where
    /// the host does not declare it. A start counts on the pool's own room
    /// ([`Queue::take_account`]), so every stream reads it
    /// (a-stream-may-hold-its-own-threshold-below-its-pools).
    pub fn stream_pool(&self, stream: &str) -> Option<(&str, Option<Cow<'_, PoolRoom>>)> {
        let pool = self.pool_of(stream)?;
        let room = self
            .pools
            .get(pool)
            .map(|room| match self.held_below(stream, pool) {
                Some(threshold) => Cow::Owned(room.held_at(threshold)),
                None => Cow::Borrowed(room),
            });
        Some((pool, room))
    }

    /// Each account of `stream`'s pool that the stream's threshold alone
    /// holds past, whatever the pool's, with the window and until when,
    /// in the pool's order; none where the stream states no threshold or
    /// has no pool the host declares
    /// (a-stream-may-hold-its-own-threshold-below-its-pools).
    pub fn past_for(&self, stream: &str) -> Vec<AccountPast> {
        let threshold = self.streams.get(stream).and_then(|of| of.threshold);
        let room = self.pool_of(stream).and_then(|pool| self.pools.get(pool));
        let (Some(threshold), Some(room)) = (threshold, room) else {
            return vec![];
        };
        room.accounts
            .iter()
            .filter_map(|account| {
                account.held_at(threshold).past().map(|past| AccountPast {
                    account: account.account.name.clone(),
                    window: past.window,
                    until: past.until,
                })
            })
            .collect()
    }

    /// The account `name` of the pool `pool` as `stream` reads it, as
    /// [`Queue::stream_pool`] reads the stream's pool
    /// (a-stream-may-hold-its-own-threshold-below-its-pools).
    pub fn stream_account(
        &self,
        stream: &str,
        pool: &str,
        name: &str,
    ) -> Option<Cow<'_, AccountRoom>> {
        let room = self.account(pool, name)?;
        Some(match self.held_below(stream, pool) {
            Some(threshold) => Cow::Owned(room.held_at(threshold)),
            None => Cow::Borrowed(room),
        })
    }

    /// Whether a stage of `stream` that `programs` can run can start on
    /// its pool as the host's configuration declares it now: the pool
    /// holds an account of one of them, spent, full or neither; a stream
    /// with no pool, a pool the host does not declare, or no programs
    /// read, can.
    pub fn runs(&self, stream: &str, programs: Option<&[String]>) -> bool {
        let pool = self.stream_pool(stream).and_then(|(_, room)| room);
        match (pool, programs) {
            (Some(pool), Some(programs)) => pool.runs(programs),
            _ => true,
        }
    }

    /// The room a stage of `stream` and `label` that `programs` can run is
    /// short of now, none where the host and the stream have room and an
    /// account of one of them in its pool is usable for the stream: its
    /// stream's bound first, then its stream's room past what its other
    /// labels hold reserved, then the host's, at its bound, then its pool's
    /// accounts as the stream reads them, the soonest time one is back
    /// counting only accounts of them; room before an account, as each is
    /// the host's to give
    /// (status-gives-each-fact-of-each-place-with-where-it-came-from,
    /// a-stream-may-hold-its-own-threshold-below-its-pools). A pool that
    /// holds no account of any of `programs` gives no want: no room could
    /// start the stage, and its claim refuses it.
    pub fn wants(
        &self,
        stream: &str,
        label: Option<&str>,
        programs: Option<&[String]>,
    ) -> Option<RoomWanted> {
        let of = self.stream(stream);
        if let (Some(0), Some(bound)) = (of.room(), of.bound) {
            return Some(RoomWanted::Stream {
                stream: stream.to_string(),
                bound,
            });
        }
        if let (Some(room), (kept, labels)) = (of.room(), of.reserved_for(label)) {
            if kept > 0 && room <= kept {
                return Some(RoomWanted::KeptFree {
                    stream: stream.to_string(),
                    labels,
                });
            }
        }
        if self.room() == Some(0) {
            return Some(RoomWanted::Host { bound: self.bound });
        }
        let (Some((pool, room)), Some(programs)) = (self.stream_pool(stream), programs) else {
            return None;
        };
        match room.map(|room| room.usable(programs)) {
            Some(Usable::None(until)) => Some(RoomWanted::Pool {
                pool: pool.to_string(),
                until,
            }),
            _ => None,
        }
    }

    /// Whether a stage of `place` of `drive` in `stream` and `label` that
    /// `programs` can run at `priority` due to start waits: a live control
    /// paused its stream for its drive, the host or its stream
    /// is full, the room its stream's other labels hold reserved is all it has
    /// left, its pool has no usable account of them, or a stage of another
    /// place waits that stands before it in the order stages start and
    /// could start now, as [`Queue::ahead`] counts them.
    pub fn must_wait(
        &self,
        place: &PlaceId,
        drive: &str,
        stream: &str,
        label: Option<&str>,
        programs: Option<&[String]>,
        priority: i64,
    ) -> bool {
        if self.paused(stream, drive).is_some() || self.wants(stream, label, programs).is_some() {
            return true;
        }
        let standing = Standing {
            stream,
            rank: (self.stream(stream).priority, priority),
            order: self.next_order(),
            since: None,
            below: self.stream(stream).below_owed(label),
        };
        self.ahead(place, standing) > 0
    }

    /// How many stages of places other than `place` wait before `standing`
    /// in the order stages start and could start now: each one's pool
    /// holds an account of a program that can run it, no process last read
    /// running the conversation it would carry, its context
    /// neither unread nor read now, and it wants no room. The
    /// start and status read this one count, so the turn status gives is
    /// the one that held the start
    /// (flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone).
    fn ahead(&self, place: &PlaceId, standing: Standing<'_>) -> u32 {
        let others: Vec<&Waiting> = self
            .waiting
            .iter()
            .filter(|waiting| &waiting.place != place)
            .collect();
        let mut standings: Vec<Standing<'_>> = others
            .iter()
            .map(|waiting| self.standing(waiting))
            .collect();
        standings.push(standing);
        let ahead = start_order(&standings)
            .into_iter()
            .take_while(|&index| index < others.len())
            .filter(|&index| {
                let other = others[index];
                other.runs(self)
                    && !other.session
                    && !other.reads_context
                    && other.wants(self).is_none()
            })
            .count();
        u32::try_from(ahead).unwrap_or(u32::MAX)
    }

    /// Each stage waiting for room as status gives it, in the order they
    /// would start, each with the one reason that holds it.
    pub fn queued(&self) -> Vec<Queued> {
        self.waiting
            .iter()
            .map(|waiting| Queued {
                place: waiting.place.clone(),
                stage: waiting.stage.clone(),
                stream: waiting.stream.clone(),
                label: waiting.label.clone(),
                priority: waiting.priority,
                since: waiting.since,
                wants: self.want_of(waiting),
            })
            .collect()
    }

    /// The one reason that holds `waiting`, a stage of the queue: what it
    /// wants, else its turn with how many stages ahead of it can start,
    /// never the host's room by default
    /// (status-gives-each-fact-of-each-place-with-where-it-came-from).
    pub fn want_of(&self, waiting: &Waiting) -> RoomWanted {
        waiting.wants(self).unwrap_or_else(|| RoomWanted::Turn {
            ahead: self.ahead(&waiting.place, self.standing(waiting)),
        })
    }

    /// Where `waiting` stands among the stages waiting.
    fn standing<'a>(&self, waiting: &'a Waiting) -> Standing<'a> {
        Standing {
            stream: &waiting.stream,
            rank: waiting.rank(),
            order: waiting.order,
            since: waiting.since,
            below: self
                .stream(&waiting.stream)
                .below_owed(waiting.label.as_deref()),
        }
    }

    /// `waiting` in the order its stages start, as the queue's agents
    /// running stand now.
    pub fn ordered(&self, waiting: Vec<Waiting>) -> Vec<Waiting> {
        let order = start_order(
            &waiting
                .iter()
                .map(|waiting| self.standing(waiting))
                .collect::<Vec<_>>(),
        );
        let mut slots: Vec<Option<Waiting>> = waiting.into_iter().map(Some).collect();
        order
            .into_iter()
            .filter_map(|index| slots[index].take())
            .collect()
    }

    /// The order a stage that comes to wait now takes.
    pub fn next_order(&self) -> u64 {
        self.waiting
            .iter()
            .map(|waiting| waiting.order)
            .max()
            .map_or(1, |order| order + 1)
    }
}

/// How long a stage that waits for room keeps its turn while another tool is
/// asked for its start. The others start meanwhile where it takes longer.
const READ_FIRST: std::time::Duration = std::time::Duration::from_secs(2);

/// What the claim of a stage that waits for room wants read before it.
enum Wanted {
    Context(Box<ContextWanted>),
    Claims,
}

/// What a run of [`Engine::start_waiting`] read for the stages, by their stage.
#[derive(Default)]
struct WaitingRead {
    contexts: BTreeMap<StageOf, Result<StartContext, ContextUnread>>,
    claims: BTreeMap<StageOf, StartClaims>,
}

/// What was read for the start of a stage.
enum FirstRead {
    Context(Result<StartContext, ContextUnread>),
    Claims(StartClaims),
}

/// What was read for the start of a stage, or the panic of its read.
type ReadFor = (StageOf, std::thread::Result<FirstRead>);

impl WaitingRead {
    /// Takes what was `read`, whose stage can then be claimed, and gives how
    /// many reads ended: none where the time for it passed. A stage whose
    /// context was not read keeps its wait, and this run reads it no second
    /// time. A panic in the read is the caller's, as one that a stop of flume
    /// host halts it with.
    fn take(
        &mut self,
        read: Result<ReadFor, std::sync::mpsc::RecvTimeoutError>,
        tried: &mut BTreeSet<StageOf>,
    ) -> usize {
        let Ok((of, read)) = read else {
            return 0;
        };
        match read.unwrap_or_else(|panic| std::panic::resume_unwind(panic)) {
            FirstRead::Context(Err(_)) => {}
            FirstRead::Context(read) => {
                tried.remove(&of);
                self.contexts.insert(of, read);
            }
            FirstRead::Claims(claims) => {
                tried.remove(&of);
                self.claims.insert(of, claims);
            }
        }
        1
    }
}

impl Engine {
    /// A place's label as it resolves now: the first the host's selectors
    /// give, for its repository and kind, its kind, then its repository,
    /// with the selector that gave it, else the label its kind declares,
    /// as the launch read the kind, else none
    /// (the-hosts-selectors-give-a-places-stream-and-label-in-one-order,
    /// a-label-is-a-share-of-its-streams-agents-and-nothing-more).
    pub(crate) fn label_of(&self, place: &PlaceRecord) -> Option<LabelHeld> {
        let selected = self
            .host
            .label_for(&place.repository_name(), &place.kind.name);
        selected
            .map(|label| LabelHeld {
                name: doors::label(&label.name),
                ..label
            })
            .or_else(|| {
                place.kind.label.as_ref().map(|name| LabelHeld {
                    name: name.clone(),
                    from: LabelFrom::Kind,
                    selector: None,
                })
            })
    }

    /// The host's queue as the store holds it now, each account of each
    /// pool with its spent time and the reading its own document holds
    /// now, one read, beside the host's own reading of it where its
    /// `usage` names one, the older of the two kept so it holds what the
    /// newer does not end, asking nothing of its program; a reading that
    /// ends a spent pause leaves the account unspent
    /// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started,
    /// a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another,
    /// a-held-seat-takes-no-start-before-the-reset-its-reading-names).
    pub(crate) fn queue(&self) -> Queue {
        self.queue_seen(&self.every_held(), &crate::observe::Seen::default())
    }

    /// The host's queue as [`Engine::queue`] gives it, over `every`, one
    /// reading of the places, each start's life read through `seen`, so one
    /// status reads each start once whatever reads it
    /// (one-observation-says-whether-a-starts-agent-lives).
    pub(crate) fn queue_seen(&self, every: &[SharedState], seen: &crate::observe::Seen) -> Queue {
        let mut streams: BTreeMap<String, StreamRoom> = self
            .host_streams()
            .into_iter()
            .map(|(name, stream)| {
                let unfit = self.stream_unfit(&name, &stream);
                let of = StreamRoom::of(&name, stream);
                let room = StreamRoom {
                    uncarried: self.stream_terminal(&name).err(),
                    fault: unfit.or_else(|| of.fault.clone()),
                    ..of
                };
                (name, room)
            })
            .collect();
        // Each start that holds room. A command stage's run is no agent:
        // it counts against no bound of agents, and no agent's start waits
        // for it
        // (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
        // A start counts from when it takes room until its observation is
        // exited, whatever its close
        // (one-observation-says-whether-a-starts-agent-lives,
        // a-start-holds-room-only-while-its-agent-lives).
        let mut holding: Vec<HoldingStart> = vec![];
        for held in every {
            let stream = streams.entry(held.place.stream.name.clone()).or_default();
            for stage in &held.stages {
                let Some(start) = stage
                    .start
                    .as_ref()
                    .filter(|start| !start.command && !start.exited())
                else {
                    continue;
                };
                let observation = seen.life(self, &held.place.id, start);
                if observation.exited() {
                    continue;
                }
                stream.starts.push(StreamStart {
                    place: held.place.id.clone(),
                    stage: stage.name.clone(),
                    start: start.n,
                    label: start.label.as_ref().map(|label| label.name.clone()),
                });
                holding.push(HoldingStart {
                    place: held.place.id.clone(),
                    stage: stage.name.clone(),
                    identity: start.identity.to_string(),
                    state: stage.state,
                    stream: held.place.stream.name.clone(),
                    label: start.label.as_ref().map(|label| label.name.clone()),
                    account: start.account.as_ref().map(|account| HoldingAccount {
                        pool: account.pool.clone(),
                        name: account.name.clone(),
                    }),
                    observation,
                });
            }
        }
        // Every count is read from those starts in one pass: the host's,
        // each stream's, each label its stream declares and each account's.
        let mut running = 0u32;
        let mut on_accounts: BTreeMap<(String, String), u32> = BTreeMap::new();
        for start in &holding {
            running = running.saturating_add(1);
            let stream = streams.entry(start.stream.clone()).or_default();
            stream.running = stream.running.saturating_add(1);
            if let Some(room) = start
                .label
                .as_ref()
                .and_then(|label| stream.labels.get_mut(label))
            {
                room.running = room.running.saturating_add(1);
            }
            if let Some(account) = &start.account {
                let count = on_accounts
                    .entry((account.pool.clone(), account.name.clone()))
                    .or_default();
                *count = count.saturating_add(1);
            }
        }
        let stream_pools: BTreeMap<String, Option<PoolNamed>> = streams
            .keys()
            .map(|stream| (stream.clone(), self.host.pool_for(stream)))
            .collect();
        let now = self.host.now();
        let mut pools = BTreeMap::new();
        for name in stream_pools.values().flatten().map(|named| &named.name) {
            if pools.contains_key(name) {
                continue;
            }
            let Some(pool) = self.host.pool(name) else {
                continue;
            };
            let threshold = pool.threshold.unwrap_or(THRESHOLD);
            let accounts = pool
                .accounts
                .into_iter()
                .map(|account| {
                    let key = HostKey::Account {
                        pool: name.clone(),
                        account: account.name.clone(),
                    };
                    // An account of a name that no event of a start could
                    // hold takes none, and the pool's others go on.
                    let field = format!("the name of an account of the pool {name}");
                    let unfit = unfit_name(&field, &account.name);
                    let (document, unread) = match self.store.read_host_or_why(&key) {
                        _ if unfit.is_some() => (AccountDocument::default(), unfit),
                        Ok(read) => (account_document(read.as_ref()), None),
                        Err(why) => (
                            AccountDocument::default(),
                            Some(format!("its document cannot be read: {why}")),
                        ),
                    };
                    let Readings {
                        reading,
                        older,
                        usage_unread,
                    } = self.account_reading(&account, document.reading);
                    let (spent, spent_unread, spent_window) = match document
                        .spent
                        .and_then(|spent| Some((spent_until(&spent, &reading, now)?, spent)))
                    {
                        Some((until, spent)) => {
                            let window = spent.window.clone().map(|window| SpentWindow {
                                window,
                                words: spent.words.clone().unwrap_or_default(),
                            });
                            (Some(until), spent.words.filter(|_| spent.unread), window)
                        }
                        None => (None, None, None),
                    };
                    let running = on_accounts
                        .get(&(name.clone(), account.name.clone()))
                        .copied()
                        .unwrap_or_default();
                    AccountRoom {
                        reading,
                        older,
                        usage_unread,
                        account,
                        running,
                        spent,
                        spent_unread,
                        spent_window,
                        unread,
                        threshold,
                        now,
                    }
                })
                .collect();
            pools.insert(
                name.clone(),
                PoolRoom {
                    strategy: pool.strategy,
                    threshold,
                    accounts,
                },
            );
        }
        let mut on_caller: Vec<(String, CallerWait)> = every
            .iter()
            .flat_map(|held| {
                (0..held.stages.len()).filter_map(move |index| {
                    // No entry of the queue is read: a stage waiting for
                    // room gives none here.
                    let waits = crate::status::stage_wait(held, index, &[])?;
                    Some((
                        held.place.stream.name.clone(),
                        CallerWait {
                            place: held.place.id.clone(),
                            stage: held.stages[index].name.clone(),
                            label: self.label_of(&held.place).map(|label| label.name),
                            priority: held.priority,
                            waits,
                        },
                    ))
                })
            })
            .collect();
        on_caller.sort_by_key(|(_, wait)| {
            let since = wait.waits.since();
            (since.is_none(), since)
        });
        let (controls, controls_unread) = self.controls_on_host(every.iter().map(|held| &**held));
        let mut queue = Queue {
            running,
            bound: self.host.bound(),
            streams,
            stream_pools,
            pools,
            waiting: vec![],
            on_caller,
            holding,
            controls,
            controls_unread,
        };
        let as_read = &queue;
        let waiting: Vec<Waiting> = every
            .iter()
            .filter(|held| matches!(held.phase, Phase::Live | Phase::Making { .. }))
            .flat_map(|held| {
                let stream = held.place.stream.name.clone();
                let stream_priority = as_read.streams.get(&stream).map_or(0, |of| of.priority);
                held.stages
                    .iter()
                    .enumerate()
                    .filter(|(_, stage)| stage.state == StageState::WaitingForRoom)
                    .map(move |(index, stage)| {
                        let room = stage.room.clone().unwrap_or_default();
                        let declared = held.declared(index);
                        let resolved = self.resolve(&held.place, declared, None).ok();
                        // The programs that can run it, read once here: the
                        // one a layer names, or, where none above flume's
                        // default does, its pool's that can run it; none
                        // where its settings cannot be read, its claim
                        // refusing it.
                        let pool = as_read.stream_pool(&stream).and_then(|(_, room)| room);
                        let programs = match (pool, &resolved) {
                            (None, _) | (_, None) => None,
                            (Some(_), Some(resolved)) if resolved.names_program() => resolved
                                .settings
                                .program
                                .clone()
                                .map(|program| vec![program]),
                            (Some(pool), Some(_)) => Some(
                                Programs::of_pool(
                                    &self.runs_on(
                                        &held.place,
                                        declared,
                                        pool.accounts
                                            .iter()
                                            .map(|room| room.account.program.as_str()),
                                    ),
                                )
                                .able,
                            ),
                        };
                        let settings = resolved
                            .map(|resolved| resolved.settings)
                            .unwrap_or_default();
                        let session_refused = as_read
                            .session_of(&stream, &held.place.kind.name, &stage.name, &settings)
                            .is_err();
                        let of = (held.place.id.clone(), index);
                        Waiting {
                            context: self.unread_contexts.wait_of(&of),
                            reads_context: self.unread_contexts.reads(&of),
                            place: held.place.id.clone(),
                            store_id: crate::drive::store_id(held.trace.as_ref()),
                            drive: crate::drive::drive_of(&held.place).to_string(),
                            index,
                            stage: stage.name.clone(),
                            stream: stream.clone(),
                            stream_priority,
                            label: self.label_of(&held.place).map(|label| label.name),
                            programs,
                            priority: held.priority,
                            order: room.order,
                            since: stage.since,
                            session: waits_on_session(&room),
                            unread: room.context.is_some(),
                            live: room.live,
                            live_unread: room.live_unread,
                            words: room.words,
                            session_refused,
                        }
                    })
            })
            .collect();
        queue.waiting = queue.ordered(waiting);
        queue
    }

    /// Starts the stages waiting for room on the host, in the queue's
    /// order, as many as there is room for. It passes over a stage whose
    /// stream has no room or whose pool has no usable account, and holds
    /// none of the host's room for it. Each start is written live under the
    /// room lock and opened after the lock is released, and only then is the
    /// next one claimed, so no start waits for the open of another. It ends
    /// no agent. After each start it reads the queue again, which counts that
    /// agent toward the host, its stream, its label and its account, and
    /// orders what is left again. So a
    /// label that reaches what it is owed goes back among its stream's
    /// others. Ahead of the host's room, it claims each stage waiting whose
    /// pool holds no account of its program, whose stream's labels are at
    /// fault, whose stream's word for where its kind or its stage opens is
    /// at fault, or whose stream's multiplexer names a terminal profile the
    /// resolver does not carry. That claim refuses the stage, whatever room
    /// the host has. For each stage waiting while a process runs the
    /// conversation its start would carry, it asks the agent profile's live
    /// again. It passes the stage over while the process runs, and claims
    /// it, room allowing, once live reads none. The sources that a
    /// stage's context asks are asked under no lock, and its claim is then
    /// made only where its turn still stands. A stage with a source that
    /// could not be asked is passed over for a minute, and the source is
    /// asked again after it once the room that the stage needs is free, or
    /// before it where the repository's or the host's sources changed. What
    /// the claim store gives a start is asked under no lock too. A stage keeps
    /// its turn for [`READ_FIRST`] of each such ask, and the others start
    /// meanwhile where it takes longer.
    /// Whether any stage waits comes from memory, once every place was read
    /// into it, so no place is read where none does.
    pub fn start_waiting(&self) {
        // Once flume host was asked to end, what waits keeps its wait.
        if self.watches.are_over() || self.store.wakes().any_waits() == Some(false) {
            return;
        }
        let waiting: BTreeSet<StageOf> = self
            .every_held()
            .iter()
            .flat_map(|held| {
                let stages = held.stages.iter().enumerate();
                stages
                    .filter(|(_, stage)| stage.state == StageState::WaitingForRoom)
                    .map(|(index, _)| (held.place.id.clone(), index))
            })
            .collect();
        self.unread_contexts.keep_only(&waiting);
        if waiting.is_empty() {
            return;
        }
        let now = self.host.now();
        (self.unread_contexts).sources_moved(now, |repository| self.sources_of(repository));
        let mut tried = BTreeSet::new();
        let mut first = WaitingRead::default();
        std::thread::scope(|scope| {
            let (reads, read) = std::sync::mpsc::channel();
            let mut asked = 0;
            loop {
                let (of, claim) = match self.claim_waiting(&mut tried, &first) {
                    Some(next) => next,
                    None if asked == 0 => return,
                    // A stage can come to wait, or room can come free, while
                    // another tool is asked.
                    None => {
                        asked -= first.take(read.recv_timeout(READ_FIRST), &mut tried);
                        continue;
                    }
                };
                let wanted = match claim {
                    Ok(claim) => {
                        self.open(&of.0, claim);
                        continue;
                    }
                    Err(wanted) => wanted,
                };
                let Some(held) = self.store.read(&of.0).map(|read| read.state) else {
                    continue;
                };
                let reading = match &wanted {
                    Wanted::Context(wanted) => self.begins_context(&of, wanted),
                    Wanted::Claims => self.begins_claims(&held, of.1),
                };
                // Another settle may read it now.
                let Some(reading) = reading else {
                    continue;
                };
                let reads = reads.clone();
                scope.spawn(move || {
                    let ask = || match &wanted {
                        Wanted::Context(wanted) => {
                            FirstRead::Context(self.context_again(&of, wanted))
                        }
                        Wanted::Claims => FirstRead::Claims(self.start_claims(&held, of.1)),
                    };
                    let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(ask));
                    // The stage is passed over while its read stands.
                    drop(reading);
                    let _ = reads.send((of, read));
                });
                asked += 1;
                asked -= first.take(read.recv_timeout(READ_FIRST), &mut tried);
            }
        });
    }

    /// Claims the next stage waiting for room that can start now, as
    /// [`Engine::start_waiting`] orders them, under the room lock. `tried`
    /// holds each stage that this run of it tried, which is once: its claim, or
    /// the process that runs the conversation its start would carry. `first`
    /// holds what this run read for a stage before its claim. Where a claim
    /// wants more read, that is given in place of it.
    fn claim_waiting(
        &self,
        tried: &mut BTreeSet<StageOf>,
        first: &WaitingRead,
    ) -> Option<(StageOf, Result<Claim, Wanted>)> {
        let _room = self.host.room();
        let mut queue = self.queue();
        let (mut runs, refused): (Vec<_>, Vec<_>) = std::mem::take(&mut queue.waiting)
            .into_iter()
            .filter(|waiting| !tried.contains(&waiting.key()))
            .partition(|waiting| waiting.runs(&queue));
        let claim = |waiting: Waiting, tried: &mut BTreeSet<_>| {
            let of = waiting.key();
            tried.insert(of.clone());
            let admit = Admit::Waiting(&queue);
            let read = ReadFirst {
                context: first.contexts.get(&of),
                claims: first.claims.get(&of),
            };
            let claim = self.claim(&waiting.place, waiting.index, waiting.words, admit, read);
            match claim {
                Ok(claim) => Some((of, Ok(claim))),
                Err(Unclaimed::Context(wanted)) => Some((of, Err(Wanted::Context(wanted)))),
                Err(Unclaimed::Claims) => Some((of, Err(Wanted::Claims))),
                Err(Unclaimed::Not(_)) => None,
            }
        };
        for waiting in refused {
            if let Some(claimed) = claim(waiting, tried) {
                return Some(claimed);
            }
        }
        let now = self.host.now();
        runs.retain(|waiting| !waiting.reads_context);
        for waiting in &mut runs {
            waiting.context = waiting.context.take().filter(|wait| !wait.due(now));
        }
        // A stage that waits on a process of the conversation its start would
        // carry is read again once it is the one to start, and passed over
        // while that process runs. So no terminal is asked about a stage that
        // the host has no room for.
        while queue.room() != Some(0) {
            runs = queue.ordered(runs);
            let at = runs
                .iter()
                .position(|waiting| waiting.room_wanted(&queue).is_none())?;
            let waiting = runs.remove(at);
            if waiting.session && self.session_again(&waiting, &queue) {
                tried.insert(waiting.key());
                continue;
            }
            if let Some(claimed) = claim(waiting, tried) {
                return Some(claimed);
            }
        }
        None
    }

    /// The name that the terminal of `display` knows `session` by, where it
    /// is another than the session's own; none where the resolver carries no
    /// such terminal.
    fn known_as(&self, session: &SessionHeld, display: &StreamDisplay) -> Option<String> {
        let name = session.name.as_deref()?;
        let terminal = self.resolver.terminal(&display.multiplexer.profile)?;
        Some(terminal.session_name(name)).filter(|known| known != name)
    }

    /// The host's part of status: the agents running, the bound, the room
    /// and the queue in the order it would start, each stage waiting with
    /// the one reason that holds it, and the same for each stream. What the
    /// terminals show and keep is as `terminals` read it. Each count gives
    /// the starts behind it, from the one reading the counts were read
    /// from, each start's observation the whole one `whole` gives by its
    /// identity, as status gave its place's agent, and its life otherwise
    /// (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it,
    /// one-observation-says-whether-a-starts-agent-lives).
    /// `every` is the one reading of the places the whole status takes, and
    /// `queue` the one read of the queue from it, which status gives each
    /// place's stages from, so a stage's reason and its entry's are one
    /// (status-reads-each-fact-where-it-lives-and-changes-nothing). `agents`
    /// is what was read of each place's agent.
    pub(crate) fn host_status(
        &self,
        queue: &Queue,
        every: &EveryPlace,
        terminals: TerminalsRead,
        whole: &BTreeMap<String, Observation>,
        owing: &Owing,
        agents: &BTreeMap<PlaceId, AgentRead>,
    ) -> HostStatus {
        let queued = queue.queued();
        let holding: Vec<HoldingStart> = queue
            .holding
            .iter()
            .cloned()
            .map(|start| match whole.get(&start.identity) {
                Some(observation) => HoldingStart {
                    observation: observation.clone(),
                    ..start
                },
                None => start,
            })
            .collect();
        let holding_of = |of: &dyn Fn(&HoldingStart) -> bool| -> Vec<HoldingStart> {
            holding.iter().filter(|start| of(start)).cloned().collect()
        };
        let declared = self.host_streams();
        let configuration = self.host.configuration();
        // The sources' roles are read once for the whole status.
        let roles = self.host.roles();
        let mut streams: Vec<StreamStatus> = queue
            .streams
            .iter()
            .map(|(name, stream)| {
                let display = self.host.display_for(name);
                let title = match declared.get(name).and_then(|stream| stream.title.clone()) {
                    Some(title) => TitleHeld {
                        title,
                        from: TitleFrom::Stream,
                    },
                    None => TitleHeld {
                        title: name.clone(),
                        from: TitleFrom::StreamName,
                    },
                };
                (name, stream, display, title)
            })
            .map(|(name, stream, display, title)| StreamStatus {
                name: name.clone(),
                session: stream.own_session(name),
                known_as: self.known_as(&stream.own_session(name), &display),
                sessions: stream.named_sessions(name, &configuration),
                faults: stream.faults(name, &queue.streams),
                refused: self.stream_refused(name, stream.fault.as_ref(), &display),
                view_refused: self.view_refused(name, &display),
                answerer: roles.answerer(name),
                controls: queue.stream_controls(name),
                multiplexer: display.multiplexer,
                view: display.view,
                terminal_app: display.terminal_app,
                title,
                priority: stream.priority,
                running: stream.running,
                starts: stream.starts.clone(),
                holding: holding_of(&|start| &start.stream == name),
                bound: stream.bound,
                room: stream.room(),
                queue: queued
                    .iter()
                    .filter(|queued| &queued.stream == name)
                    .cloned()
                    .collect(),
                labels: stream
                    .labels
                    .iter()
                    .map(|(label, room)| LabelStatus {
                        name: label.clone(),
                        owed: room.owed,
                        reserved: room.reserved,
                        reserve: room.owed,
                        keep_free: room.reserved,
                        running: room.running,
                        holding: holding_of(&|start| {
                            &start.stream == name && start.label.as_ref() == Some(label)
                        }),
                        waiting: queued
                            .iter()
                            .filter(|queued| {
                                &queued.stream == name && queued.label.as_ref() == Some(label)
                            })
                            .count()
                            .try_into()
                            .unwrap_or(u32::MAX),
                    })
                    .collect(),
                reserves: match (stream.labels.is_empty(), stream.bound) {
                    (true, _) => Reserves::None,
                    (false, None) => Reserves::PassedOver,
                    (false, Some(_)) => Reserves::Held,
                },
                pool: queue.pool_of(name).map(str::to_string),
                pool_from: queue.pool_from(name),
                threshold: stream.threshold,
                past: queue.past_for(name),
                waiting_on_caller: queue
                    .on_caller
                    .iter()
                    .filter(|(stream, _)| stream == name)
                    .map(|(_, wait)| wait.clone())
                    .collect(),
            })
            .collect();
        streams.sort_by(|a, b| status_order((a.priority, &a.name), (b.priority, &b.name)));
        let pools = queue
            .pools
            .iter()
            .map(|(name, pool)| PoolStatus {
                name: name.clone(),
                strategy: pool.strategy,
                threshold: pool.threshold,
                accounts: pool
                    .accounts
                    .iter()
                    .map(|room| {
                        let (home, home_unread) = self.account_home(&room.account);
                        AccountStatus {
                            name: room.account.name.clone(),
                            program: room.account.program.clone(),
                            running: room.running,
                            holding: holding_of(&|start| {
                                start.account.as_ref().is_some_and(|account| {
                                    &account.pool == name && account.name == room.account.name
                                })
                            }),
                            bound: room.account.agents,
                            spent_until: room.spent,
                            spent_unread: room.spent_unread.clone(),
                            spent_window: room.spent_window.clone(),
                            reading: room.reading_status(),
                            usage_unread: room.usage_unread.clone(),
                            past: room.past(),
                            home,
                            home_unread,
                        }
                    })
                    .collect(),
            })
            .collect();
        let (watch, watch_settled, watch_ended, watch_lapsed) = self.watch_status();
        HostStatus {
            running: queue.running,
            holding: holding.clone(),
            bound: queue.bound,
            room: queue.room(),
            queue: queued,
            streams,
            pools,
            terminal_kept: terminals.kept,
            addresses: self.addresses(&every.held, &roles, owing, agents),
            watch,
            watch_settled,
            watch_ended,
            watch_lapsed,
            terminals: terminals.terminals,
            bases: terminals.bases,
            terminal_setup: self.terminal.setup(),
            configuration,
            computer: Some(self.computer()),
            kinds_taken: self.host.kinds_taken().words(),
            sources: self.host_sources(&roles),
            expired: expired(&every.held, owing),
            undelivered: Self::undelivered(&every.held, owing),
            notes: self.notes_status(&every.drives),
            waiting_offers: self.store.waiting_offers(),
            unread_places: (every.unread.iter().cloned())
                .map(|(place, reason)| crate::UnreadPlace { place, reason })
                .collect(),
        }
    }

    /// The name that the host goes by, as status gives it.
    fn computer(&self) -> crate::ComputerName {
        crate::ComputerName {
            name: self.host.machine(),
            kept: self.host.machine_kept(),
        }
    }

    /// The host's name and the kinds that its settings take, a line each, as
    /// flume host says them at its start ([`crate::computer_lines`]).
    pub fn computer_said(&self) -> Vec<String> {
        let taken = self.host.kinds_taken().words();
        crate::computer_lines(Some(&self.computer()), taken.as_deref())
    }

    /// The host's capacity from one reading of the room queue, as status's
    /// host part reads it: the host's agents running, its bound and its
    /// room, and each stream's name, priority, agents running, bound and
    /// room, in status's order of streams
    /// (how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it).
    /// Each stream gives its stages that wait for room, of every drive, in
    /// the order of its queue in status, read from the same queue, each
    /// with its place's id in flume's store, its drive, its stage and the
    /// one reason status gives it; a stage's place in line is its
    /// position, from 1. It names no account and no version of the socket
    /// (the-cloud-shows-flumes-own-start-order-of-the-waiting-stages,
    /// a-label-is-a-share-of-its-streams-agents-and-nothing-more,
    /// a-places-drive-is-the-one-its-launch-names,
    /// a-place-is-named-in-flumes-store-by-its-trace).
    pub fn capacity(&self) -> HostCapacity {
        let queue = self.queue();
        let mut streams: Vec<StreamCapacity> = queue
            .streams
            .iter()
            .map(|(name, stream)| StreamCapacity {
                name: name.clone(),
                priority: stream.priority,
                running: stream.running,
                bound: stream.bound,
                room: stream.room(),
                waiting: queue
                    .waiting
                    .iter()
                    // One whose context was not read waits on its caller, and
                    // lacks no room.
                    .filter(|waiting| &waiting.stream == name && !waiting.unread)
                    .map(|waiting| WaitingStage {
                        place: waiting.place.clone(),
                        store_id: waiting.store_id.clone(),
                        drive: waiting.drive.clone(),
                        stage: waiting.stage.clone(),
                        wants: queue.want_of(waiting),
                    })
                    .collect(),
            })
            .collect();
        streams.sort_by(|a, b| status_order((a.priority, &a.name), (b.priority, &b.name)));
        HostCapacity {
            running: queue.running,
            bound: queue.bound,
            room: queue.room(),
            streams,
        }
    }

    /// The set of tools that the host runs together with flume, the
    /// managed layer's `[set]` as the host's configuration stands now, with
    /// its version and each tool's; none where it gives none. flume host's
    /// socket reads it in the same call of the core as [`Engine::capacity`],
    /// so the versions and the capacity are of one reading
    /// (flume-reads-the-sets-versions-from-its-managed-layers-set-table).
    pub fn set_versions(&self) -> Option<SetVersions> {
        self.host.set_versions()
    }

    /// Sets the place's priority, which orders only what has not started;
    /// refused once its work is over. flume assigns none itself. A change
    /// is a caller's request, so it commits `PlacePriorityChanged` first, and sets the priority only
    /// once the store takes it; where the store refuses, it keeps the
    /// state and answers the store's words, naming the place. The place's
    /// own priority writes and commits nothing
    /// (an-act-is-done-only-after-its-event-is-committed,
    /// flumes-store-records-each-wait-for-room-and-each-priority).
    pub fn priority(&self, place: &PlaceId, priority: i64) -> Answer {
        self.settle_attended();
        match self.set_priority(place, priority) {
            Ok(_) => self.acted(Act::Priority, place),
            Err(why) => Answer::refused(why),
        }
    }

    /// The act of [`Engine::priority`]. Where the priority stands as asked,
    /// it writes nothing. It answers the words of what it did, or why not.
    fn set_priority(&self, place: &PlaceId, priority: i64) -> Result<String, String> {
        let over = || format!("the work of the place {place} is over");
        let Some(read) = self.store.read(place) else {
            return Err(self.no_place(place));
        };
        if read.state.phase != Phase::Live {
            return Err(over());
        }
        let set = self
            .ask_or_why(place, SetPriority { priority })
            .map_err(|why| format!("the priority of the place {place} was not changed: {why}"))?;
        set.unwrap_or_else(|| Err(over()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::Reading;

    /// 16:00 and 17:00 of the host's first day.
    const NOW: Seconds = 16 * 3600;
    const FIVE: Seconds = 17 * 3600;
    /// The pool `weyland`'s threshold, below the 100 that holds where a
    /// pool states none.
    const POOL: u32 = 90;

    /// The fill-first pool `weyland` at 90 holding work-1, whose fresh
    /// reading gives its `five_hour` window 65% used, resetting at 17:00,
    /// taken by `vpp` at `threshold` and by `weyland` stating none.
    fn queue(threshold: u32) -> Queue {
        let account = AccountRoom {
            account: Account {
                name: "work-1".into(),
                program: "agent".into(),
                env: BTreeMap::new(),
                agents: None,
                usage: None,
            },
            running: 0,
            spent: None,
            spent_unread: None,
            spent_window: None,
            unread: None,
            usage_unread: None,
            older: None,
            reading: Reading::Taken(AccountReading {
                taken_at: NOW,
                agent: "flume:r:fix--one:code:1".into(),
                session: None,
                windows: vec![UsageWindow {
                    name: "five_hour".into(),
                    used: 6_500,
                    resets_at: Some(FIVE),
                }],
            }),
            threshold: POOL,
            now: NOW,
        };
        let stream = |threshold| StreamRoom {
            threshold,
            ..StreamRoom::default()
        };
        Queue {
            running: 0,
            bound: None,
            streams: BTreeMap::from([
                ("vpp".into(), stream(Some(threshold))),
                ("weyland".into(), stream(None)),
            ]),
            stream_pools: BTreeMap::from([
                (
                    "vpp".into(),
                    Some(PoolNamed {
                        name: "weyland".into(),
                        from: PoolFrom::Stream,
                    }),
                ),
                (
                    "weyland".into(),
                    Some(PoolNamed {
                        name: "weyland".into(),
                        from: PoolFrom::Stream,
                    }),
                ),
            ]),
            pools: BTreeMap::from([(
                "weyland".into(),
                PoolRoom {
                    strategy: Strategy::FillFirst,
                    threshold: POOL,
                    accounts: vec![account],
                },
            )]),
            waiting: vec![],
            on_caller: vec![],
            holding: vec![],
            controls: BTreeMap::new(),
            controls_unread: BTreeMap::new(),
        }
    }

    /// A stream's threshold below its pool's holds the stream's own
    /// starts, the pool's own room untouched; one at or above the pool's
    /// reads the pool's own room
    /// (a-stream-may-hold-its-own-threshold-below-its-pools).
    #[test]
    fn a_streams_threshold_holds_its_own_starts() {
        let agent = vec!["agent".to_string()];
        let queue = queue(60);
        let (pool, room) = queue.stream_pool("vpp").unwrap();
        assert_eq!(pool, "weyland");
        let room = room.unwrap();
        assert!(matches!(room, Cow::Owned(_)));
        let held = room.account("work-1").unwrap();
        assert!(!held.usable(&agent), "past vpp's 60");
        assert_eq!(held.back(), Some(FIVE));
        assert!(matches!(
            room.usable(&agent),
            Usable::None(Some(until)) if until == FIVE
        ));
        let account = queue.stream_account("vpp", "weyland", "work-1").unwrap();
        assert!(!account.usable(&agent));
        assert_eq!(account.back(), Some(FIVE));
        assert!(
            queue.account("weyland", "work-1").unwrap().usable(&agent),
            "the pool's own room, at 90"
        );
        let (_, room) = queue.stream_pool("weyland").unwrap();
        assert!(matches!(room, Some(Cow::Borrowed(_))));
        assert!(queue
            .stream_account("weyland", "weyland", "work-1")
            .unwrap()
            .usable(&agent));
        let queue = self::queue(95);
        let (_, room) = queue.stream_pool("vpp").unwrap();
        assert!(matches!(room, Some(Cow::Borrowed(_))), "95 over 90");
        assert!(room.unwrap().account("work-1").unwrap().usable(&agent));
    }

    /// The room a stage is short of in the claim's order: its stream's
    /// bound, then the room its other labels hold reserved, then the
    /// host's bound, naming it, then its pool, room before an account
    /// (status-gives-each-fact-of-each-place-with-where-it-came-from).
    #[test]
    fn the_wants_in_the_claims_order() {
        let agent = vec!["agent".to_string()];
        let mut queue = queue(60);
        assert_eq!(
            queue.wants("vpp", None, Some(&agent)),
            Some(RoomWanted::Pool {
                pool: "weyland".into(),
                until: Some(FIVE),
            }),
            "past vpp's 60, the pool alone"
        );
        queue.bound = Some(2);
        queue.running = 2;
        assert_eq!(
            queue.wants("vpp", None, Some(&agent)),
            Some(RoomWanted::Host { bound: Some(2) }),
            "the host's room before the pool"
        );
        let vpp = queue.streams.get_mut("vpp").unwrap();
        vpp.bound = Some(3);
        vpp.running = 1;
        vpp.held = true;
        vpp.labels = BTreeMap::from([(
            "operation".to_string(),
            LabelRoom {
                owed: 2,
                reserved: 2,
                running: 0,
            },
        )]);
        assert_eq!(
            queue.wants("vpp", None, Some(&agent)),
            Some(RoomWanted::KeptFree {
                stream: "vpp".into(),
                labels: vec!["operation".into()],
            }),
            "the room held reserved before the host's"
        );
        queue.streams.get_mut("vpp").unwrap().running = 3;
        assert_eq!(
            queue.wants("vpp", None, Some(&agent)),
            Some(RoomWanted::Stream {
                stream: "vpp".into(),
                bound: 3,
            }),
            "the stream's bound before all"
        );
        queue.running = 0;
        assert_eq!(
            queue.wants("weyland", None, Some(&agent)),
            None,
            "the host's room and a usable account"
        );
    }

    /// A stage `name` of the stream `weyland` that `agent` runs, at
    /// `priority`, come to wait in `order`, and waiting on process 4242 of
    /// its conversation where `session`.
    fn waiting(name: &str, priority: i64, order: u64, session: bool) -> Waiting {
        Waiting {
            place: PlaceId::new(format!("/r/places/fix--{name}")),
            store_id: None,
            drive: "local".into(),
            index: 0,
            stage: "code".into(),
            stream: "weyland".into(),
            stream_priority: 0,
            label: None,
            programs: Some(vec!["agent".into()]),
            priority,
            order,
            since: None,
            words: None,
            session,
            live: if session {
                vec![LiveProcess {
                    pid: 4242,
                    started: NOW,
                }]
            } else {
                vec![]
            },
            live_unread: None,
            session_refused: false,
            unread: false,
            context: None,
            reads_context: false,
        }
    }

    /// One count of the stages ahead serves the start and status: each
    /// stage of another place before it in the order stages start that
    /// could start now, never one that waits on its conversation's
    /// process; a stage that wants no room waits its turn with that count
    /// (flume-chooses-where-and-when-an-agent-runs-from-declared-settings-alone,
    /// status-gives-each-fact-of-each-place-with-where-it-came-from).
    #[test]
    fn the_stages_ahead_that_can_start() {
        let agent = vec!["agent".to_string()];
        let mut queue = queue(95);
        queue.waiting = queue.ordered(vec![
            waiting("c", 0, 3, false),
            waiting("a", 0, 1, false),
            waiting("b", 0, 2, true),
        ]);
        let wants: Vec<RoomWanted> = queue
            .waiting
            .iter()
            .map(|waiting| queue.want_of(waiting))
            .collect();
        assert_eq!(
            wants,
            vec![
                RoomWanted::Turn { ahead: 0 },
                RoomWanted::Conversation {
                    processes: vec![LiveProcess {
                        pid: 4242,
                        started: NOW,
                    }],
                    unread: None,
                },
                RoomWanted::Turn { ahead: 1 },
            ],
            "a, b and c in the order they start"
        );
        let place = PlaceId::new("/r/places/fix--d");
        assert!(
            queue.must_wait(&place, "local", "weyland", None, Some(&agent), 0),
            "a and c stand before d"
        );
        assert!(
            !queue.must_wait(&place, "local", "weyland", None, Some(&agent), 5),
            "d at a higher priority stands before them all"
        );
    }
}
