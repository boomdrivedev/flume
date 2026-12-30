//! flume host's socket to the cloud of each account the host is attached
//! to (a-host-has-no-runner, each-host-has-one-host-object): the cloud
//! knows that the host is alive, and how much room its streams have, only
//! from this socket. Each `host.toml` of the accounts folder has a socket of
//! its own, and each carries the host's whole capacity, since a stream is
//! the host's and no account's
//! (flume-host-holds-a-socket-for-each-attached-account-and-sends-each-change-of-its-capacity-once,
//! hosts-are-registered-per-account-and-a-drive-is-served-by-any-host-of-its-stream).
//! With no `host.toml`, no socket runs and nothing reads a key
//! (no-open-source-tool-needs-the-cloud).
//!
//! The socket dials out (every-connection-of-a-host-dials-out): its address
//! and its `Authorization` header are weir's attachment crate's, so flume
//! forms no address and signs nothing of its own
//! (a-hosts-statement-for-each-call-and-the-sockets-upgrade-comes-from-weir-attach,
//! weir-attach-forms-the-address-of-each-socket-at-the-clouds-origin). Each
//! frame is text holding one message of a version of the socket's schema
//! that flume host speaks, `v1.Capacity`, `v2.Repositories`, `v4.Capacity`
//! `v5.Versions`, `v9.Kinds` or one of version 10's, each formed through
//! the Rust that weir writes from the cloud's schema
//! (flume-hosts-socket-is-a-hosts-call-with-a-pinned-schema,
//! a-tool-builds-each-schema-only-from-its-pinned-set). The capacity goes
//! first on each connection, and again only when it changes, under a new
//! id; the WebSocket protocol's own pings keep the socket
//! (flume-host-keeps-its-socket-alive-with-websocket-pings). A socket that
//! drops is opened again on a bounded backoff with jitter, each open
//! stopping at the family's limit
//! (an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit). A refusal
//! stops the account's socket until its `host.toml` is written again by
//! other than flume host's own write of its drives or their registered
//! repositories. One
//! line says when the cloud goes and one when it returns, each starting
//! with its time
//! (a-tool-says-one-line-when-the-cloud-goes-and-one-when-it-returns,
//! each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time).
//!
//! Each frame the cloud sends is checked against its version before it is
//! read (each-stores-schema-is-closed-json-schema-one-folder-per-version),
//! and flume host takes eight messages of it. `v2.Drives` gives the account's
//! drives whole: flume host keeps them in the account's `host.toml`, where
//! they differ from the file's, every other key as written, and drops the
//! registered repositories of each drive they leave out
//! (flume-host-keeps-each-attachments-drives-the-same-as-its-accounts). It
//! names no drive's stores, so each drive that the file named keeps those
//! that the attach wrote
//! (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
//! `v8.Drives` gives them whole too, each with the stores that the cloud
//! keeps for it: flume host keeps them the same way, each drive with the
//! message's stores, so a drive made or assigned after the attach, and a
//! tool's new store, sync with no new attach. The cloud sends the two
//! together, so flume host waits [`DRIVES_WITHIN`] at most after a
//! `v2.Drives` for the frame after it, and where that is a `v8.Drives` keeps
//! it alone: no drive stands in the file before its stores.
//! `v3.DriveRepositories` gives one drive's registered repositories whole:
//! flume host keeps them in the same file, beside its drives, in the
//! top-level table [`REGISTERED_REPOSITORIES`] keyed by the drive's id, each
//! drive's names once and sorted, where they differ from the file's and
//! only for a drive that the file names, so that each tool of the host
//! reads them there through weir's attachment crate and the runner clones
//! them
//! (a-connected-host-clones-each-repository-registered-to-its-drives,
//! flume-hosts-socket-version-3-carries-each-drives-registered-repositories,
//! flume-host-keeps-each-drives-registered-repositories-in-host-toml,
//! flume-host-keeps-only-the-repositories-its-drives-name). It leaves as it
//! is a `host.toml` that a person wrote, at each of the three messages
//! (flume-host-attach-writes-only-host-toml). `v4.Spoken` names the versions
//! of the socket that the cloud speaks, which the connection takes as
//! spoken for the rest of it, writing no file. `v7.DriveFollows` gives one
//! drive's follows that stand, whole: for a drive that the account's
//! `host.toml` names, the connection hands them with its account to the
//! keeper of the drives' follows ([`super::follows`]) and reads on at
//! once, writing no file, and for a drive that the file does not name it
//! says one line naming the account and the drive
//! (a-drive-follows-releases-by-one-choice-and-one-yes,
//! a-drives-follows-are-one-source-of-its-settings). A `v6.DriveFollows`,
//! which the cloud sends no more, is left unread as any other frame. A
//! `v8.DrivePhases`, which the cloud sends at each connection and flume host
//! has no use for, is passed over with nothing said. Any other frame is
//! left unread and said in one line, a message that flume host does not take
//! once on a connection, and the socket stays open. Once the cloud has sent a `v2.Drives` on a connection, and only then, the connection sends
//! each drive that the account's `host.toml` names the repositories a
//! client gave it, or, where no client gave any, those found on the
//! computer ([`super::repositories`]), when it reads the drives and
//! again for each drive whose repositories differ from those it last sent;
//! a list alike the last one goes on a new connection under the id it had,
//! so the cloud, which applies an id once, writes it once
//! (a-connected-host-registers-the-repositories-its-configuration-gives-each-drive,
//! each-tool-offers-only-schema-versions-the-cloud-speaks). So a cloud that
//! speaks version 1 alone reads `v1.Capacity` alone.
//!
//! Version 4 carries the host and the streams that version 1 carries, and
//! for each stream the account's stages that wait for room, in flume's
//! start order, each with its place's id in flume's store, its stage, its
//! place in line among every stage that waits in the stream, of any drive
//! or of none, and the room it lacks; a stage is the account's where its
//! place's drive is one that the account's `host.toml` names, which each
//! connection reads as it opens and after each `v2.Drives` and each
//! `v8.Drives`, and a stream lists the first [`WAITING_LIMIT`] of them, the
//! rest said in one line
//! (the-cloud-shows-flumes-own-start-order-of-the-waiting-stages,
//! flume-hosts-socket-version-4-carries-each-accounts-waiting-stages-and-the-clouds-spoken-versions).
//! A connection sends no `v4.Capacity` until the cloud names version 4 in a
//! `v4.Spoken` on it. At the first such `v4.Spoken` it sends the account's
//! `v4.Capacity`, under the id it was last sent the account with where it
//! is the same and under a new id where not, and from then on sends the
//! account's `v4.Capacity` under a new id at each change of it, and no
//! `v1.Capacity` (each-tool-offers-only-schema-versions-the-cloud-speaks).
//! A connection that speaks version 1 sends a `v1.Capacity` only where what
//! version 1 carries changed, so a change of the waiting stages alone sends
//! it nothing.
//!
//! Version 5 carries the host's versions: `set`, the managed layer's `[set]
//! version`, or null where the configuration gives no `[set]`, and `tools`,
//! each tool that `[set.tools]` names with its version but `flume`, and
//! `flume` at the version its package names, where it names one, each once
//! and sorted by name. They are the host's, so every account's socket
//! carries the same under the same id, read with the capacity at each
//! reading ([`HostVersions`]). A connection sends no `v5.Versions` until the
//! cloud names version 5 in a `v4.Spoken` on it. At the first such
//! `v4.Spoken` it sends the host's versions, after the account's
//! `v4.Capacity` where that `v4.Spoken` names 4 too, and from then on again
//! at each change of them, under a new id; a connection opened again sends
//! them whole, under the id they were last sent with where they did not
//! change. Where no tool is left to name, none goes, and the cloud keeps
//! the versions it last applied
//! (flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions,
//! each-machine-tells-the-cloud-its-sets-version-and-each-tools,
//! each-tool-offers-only-schema-versions-the-cloud-speaks,
//! the-host-object-keeps-each-hosts-last-versions).
//!
//! Version 9 carries the kinds that the host holds: each entry of the
//! host's own lock, its identity and its hash as they stand there, with the
//! label its package declares ([`HostKinds`]). They are the host's, so
//! every account's socket carries the same, and none that only a repository
//! declares is among them, since the drives of an account read the one list.
//! They are read with the capacity at each reading. A connection sends
//! `v9.Kinds` whole at the first `v4.Spoken` on it that names 9, after the
//! versions, and again at each change of the lock, each time under a new
//! id. An empty lock sends an empty list, since no message says that the
//! kinds are not known; so a lock that cannot be read sends nothing and is
//! said in one line (nothing-starts-on-a-kind-no-host-holds,
//! each-tool-offers-only-schema-versions-the-cloud-speaks).
//!
//! Version 10 carries the relays of agents' terminals to members' pages,
//! which [`super::relays`] answers
//! (a-launchs-terminal-is-relayed-encrypted-end-to-end). The cloud sends
//! `v10.RelayAsked`, `v10.RelayKeys` and `v10.RelayLeft`; flume host sends
//! `v10.RelayOffered`, `v10.RelayRefused`, `v10.RelayScreen` and
//! `v10.RelayEnded`, and once on each connection, at the first `v4.Spoken`
//! on it that names 10, after the kinds, `v10.Terminals`, which says that
//! this computer relays terminals: the key that signs an offer signed the
//! connection's upgrade. A relay is its connection's: it
//! ends with it, and as flume host stops each one's end is sent before the
//! close.
//!
//! Version 10 carries the amendments of a unit too, which
//! [`super::amendments`] takes
//! (an-amendment-reaches-a-running-agent-as-a-message-at-the-end-of-its-session).
//! flume host says once on each connection, after `v10.Terminals`, by
//! `v10.Amendments` that this computer takes them. The cloud sends each as a
//! `v10.Amendment`, those of a connection taken in the order that they came,
//! and flume host answers each by its id with `v10.AmendmentAnswered`. A
//! cloud that names version 10 and does not know `v10.Amendments` closes the
//! socket with `1008`, as for any frame that it does not take.
//!
//! Its tasks are weir-resident's, its waits tokio's, and the core's calls
//! run through [`Tasks::core`]
//! (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate,
//! a-residents-core-stays-synchronous-behind-a-tokio-edge). The cloud is no
//! seam: this module holds the code that reaches it, and the core gives the
//! capacity and the host's set alone (code-outside-a-profile-names-no-tool).

use super::amendments::{self, amendments_frame, Taker};
use super::attach::{account_files, Accounts};
use super::follows::Follows;
use super::relays::{terminals_frame, Asked, Desk, Relays};
use super::repositories::{Repositories, Tells};
use crate::commands::Build;
use crate::resident::Say;
use backon::{BackoffBuilder, ExponentialBackoff, ExponentialBuilder};
use flume_core::{HeldKind, HostCapacity, KindsHeld, RoomWanted, StreamCapacity};
use flume_host_socket::{v1, v10, v2, v3, v4, v5, v7, v8, v9};
use flume_seams::{Follow, FollowedRepository, LockEntry, SetVersions};
use futures::{SinkExt as _, StreamExt as _};
use livestore_schema::Event as _;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};
use tokio::net::TcpStream;
use tokio::sync::watch;
use tokio::time::{sleep, sleep_until, timeout, Instant, MissedTickBehavior};
use tokio_tungstenite::tungstenite::client::IntoClientRequest as _;
use tokio_tungstenite::tungstenite::http::header::AUTHORIZATION;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
use tokio_tungstenite::tungstenite::protocol::CloseFrame;
use tokio_tungstenite::tungstenite::{Error as WsError, Message};
use tokio_tungstenite::{Connector, MaybeTlsStream, WebSocketStream};
use weir_attach::{AttachmentError, CallLabels, KeyStore};
use weir_bounded::Halt;
use weir_bounded::TRY_FOR;
use weir_resident::tasks::{Clock, Tasks};

/// The most characters of a stream's name that version 1 carries.
pub const NAME_LIMIT: usize = 64;

/// The most streams that version 1 carries.
pub const STREAMS_LIMIT: usize = 16;

/// The most of the account's waiting stages that version 4 lists in a
/// stream.
pub const WAITING_LIMIT: usize = 64;

/// The most kinds that version 9 carries.
pub const KINDS_LIMIT: usize = 256;

/// The most characters of a kind's label that version 9 carries.
pub const LABEL_LIMIT: usize = 64;

/// How often each socket sends a WebSocket ping, and how long it waits for
/// a frame after one before it takes the socket as dropped
/// (flume-host-keeps-its-socket-alive-with-websocket-pings).
pub const PING_EVERY: Duration = Duration::from_secs(30);

/// The first step of the backoff, which doubles at each try.
pub const FIRST_STEP: Duration = Duration::from_secs(1);

/// The longest step of the backoff.
pub const LONGEST_STEP: Duration = Duration::from_secs(30);

/// How long a socket stays open before the backoff begins again at its
/// first step, so a cloud that closes each socket at once is not tried
/// with no pause.
pub const STAYED_OPEN: Duration = Duration::from_secs(30);

/// How long a `v2.Drives` waits for the frame after it before it is kept: a
/// `v8.Drives` that comes in that time is kept in its place, so that the two
/// make one write at most, and any other frame ends the wait.
pub const DRIVES_WITHIN: Duration = Duration::from_secs(1);

/// What follows each refusal's words: the socket stays closed until its
/// `host.toml` is written again or flume host starts again.
const STAYS_CLOSED: &str =
    "it stays closed until its host.toml is written again or flume host starts again";

/// What version 1 carries of the host's capacity, and the words naming each
/// stream it leaves out and why.
#[derive(Clone, Debug)]
pub struct Carried {
    pub capacity: v1::Capacity,
    pub left_out: Vec<String>,
}

/// The streams of `capacity` that the socket carries, in its order,
/// status's: each stream whose name is longer than [`NAME_LIMIT`]
/// characters left out, then each stream past the first
/// [`STREAMS_LIMIT`]; and the words naming each stream left out and why.
/// Version 4 carries the streams that version 1 carries.
fn streams_carried(capacity: &HostCapacity) -> (Vec<&StreamCapacity>, Vec<String>) {
    let mut left_out = vec![];
    let named: Vec<_> = capacity
        .streams
        .iter()
        .filter(|stream| {
            let fits = stream.name.chars().count() <= NAME_LIMIT;
            if !fits {
                left_out.push(format!(
                    "the stream {}, whose name is longer than the {NAME_LIMIT} characters version 1 carries",
                    stream.name
                ));
            }
            fits
        })
        .collect();
    for stream in named.iter().skip(STREAMS_LIMIT) {
        left_out.push(format!(
            "the stream {}, past the {STREAMS_LIMIT} streams version 1 carries",
            stream.name
        ));
    }
    let carried = named.into_iter().take(STREAMS_LIMIT).collect();
    (carried, left_out)
}

/// The message of version 1 of the host's capacity: each stream whose name
/// is longer than [`NAME_LIMIT`] characters left out, then each stream
/// past the first [`STREAMS_LIMIT`], in the order the capacity gives them,
/// status's. The cloud then shows no room in a stream left out, so no
/// launch goes to it on this host, and the words name it.
pub fn carried(capacity: &HostCapacity) -> Carried {
    let (streams, left_out) = streams_carried(capacity);
    let streams = streams
        .into_iter()
        .map(|stream| v1::Stream {
            name: stream.name.clone(),
            priority: stream.priority,
            running: i64::from(stream.running),
            bound: stream.bound.map(i64::from),
            room: stream.room.map(i64::from),
        })
        .collect();
    Carried {
        capacity: v1::Capacity {
            running: i64::from(capacity.running),
            bound: capacity.bound.map(i64::from),
            room: capacity.room.map(i64::from),
            streams,
        },
        left_out,
    }
}

/// The account's capacity of version 4, and the words naming each stream
/// that leaves some of the account's waiting stages out and how many, none
/// where it leaves none out.
#[derive(Clone, Debug)]
pub struct Listed {
    pub capacity: v4::Capacity,
    pub left_out: Option<String>,
}

/// The room a waiting stage lacks in the words of
/// `the-cloud-shows-flumes-own-start-order-of-the-waiting-stages`: the
/// host's, its stream's, `label` for the room its stream's other labels
/// hold reserved past its label's share, which status names `kept-free`,
/// or its pool's. A stage whose stream a live control paused for its drive
/// lacks its stream's. A stage short of the host's room lacks the host's
/// whatever bound it names, and a stage waiting its turn, on a process of
/// its conversation or on its repository's rules lacks the host's too:
/// version 4 of the cloud's schema names no other room for any of them, and
/// the schema is the cloud's to publish.
pub fn lacks(wants: &RoomWanted) -> v4::WaitingStageLacks {
    match wants {
        RoomWanted::Host { .. }
        | RoomWanted::Turn { .. }
        | RoomWanted::Conversation { .. }
        | RoomWanted::Context { .. } => v4::WaitingStageLacks::Host,
        RoomWanted::Stream { .. } => v4::WaitingStageLacks::Stream,
        RoomWanted::KeptFree { .. } => v4::WaitingStageLacks::Label,
        RoomWanted::Pool { .. } => v4::WaitingStageLacks::Pool,
        // A stream a live control paused for the stage's drive lacks its
        // resume, a want of its stream's that the socket's version 4 names
        // as the stream's.
        // Neither is known to be free where the drive's live controls could
        // not be read.
        RoomWanted::Paused { .. } | RoomWanted::ControlsUnread { .. } => {
            v4::WaitingStageLacks::Stream
        }
    }
}

/// The capacity of version 4 that the account `account`, whose `host.toml`
/// names the drives `drives`, reads of the reading `capacity`: the host
/// and the streams that version 1 carries, each stream's `waiting` the
/// stages whose place's drive `drives` names and whose place has an id in
/// flume's store, each with the place in line that the core gave it, so
/// every stage that waits before it counts, the first [`WAITING_LIMIT`] of
/// them, and the words naming each stream that leaves some out and how
/// many. A stage of another drive, of `local` or of a place with no id in
/// the store is never named
/// (the-cloud-shows-flumes-own-start-order-of-the-waiting-stages,
/// a-places-drive-is-the-one-its-launch-names).
pub fn listed(capacity: &HostCapacity, drives: &BTreeSet<String>, account: &str) -> Listed {
    let (streams, _) = streams_carried(capacity);
    let mut left_out = vec![];
    let streams = streams
        .into_iter()
        .map(|stream| {
            let mut waiting: Vec<v4::WaitingStage> = stream
                .waiting
                .iter()
                .zip(1i64..)
                .filter(|(waiting, _)| drives.contains(&waiting.drive))
                .filter_map(|(waiting, line)| {
                    let place = waiting.store_id.clone()?;
                    Some(v4::WaitingStage {
                        place,
                        stage: waiting.stage.clone(),
                        line,
                        lacks: lacks(&waiting.wants),
                    })
                })
                .collect();
            if waiting.len() > WAITING_LIMIT {
                left_out.push(format!(
                    "{} of its stages waiting in the stream {}, past the {WAITING_LIMIT} version 4 lists",
                    waiting.len() - WAITING_LIMIT,
                    stream.name
                ));
                waiting.truncate(WAITING_LIMIT);
            }
            v4::Stream {
                name: stream.name.clone(),
                priority: stream.priority,
                running: i64::from(stream.running),
                bound: stream.bound.map(i64::from),
                room: stream.room.map(i64::from),
                waiting,
            }
        })
        .collect();
    Listed {
        capacity: v4::Capacity {
            running: i64::from(capacity.running),
            bound: capacity.bound.map(i64::from),
            room: capacity.room.map(i64::from),
            streams,
        },
        left_out: (!left_out.is_empty()).then(|| {
            format!(
                "the capacity sent to the cloud of the account {account} leaves out {}",
                left_out.join("; ")
            )
        }),
    }
}

/// One frame of the socket: its id, the message's full name and its args.
#[derive(serde::Serialize)]
struct Frame<'a, T> {
    id: &'a str,
    name: &'a str,
    args: &'a T,
}

/// The frame `{"id", "name": "v1.Capacity", "args"}` of `capacity` under
/// the id `id`, as its JSON.
pub fn frame(id: &str, capacity: &v1::Capacity) -> String {
    serde_json::to_string(&Frame {
        id,
        name: v1::Capacity::NAME,
        args: capacity,
    })
    .unwrap_or_else(|error| unreachable!("a capacity always writes as JSON: {error}"))
}

/// The frame `{"id", "name": "v4.Capacity", "args"}` of `capacity` under
/// the id `id`, as its JSON.
pub fn listed_frame(id: &str, capacity: &v4::Capacity) -> String {
    serde_json::to_string(&Frame {
        id,
        name: v4::Capacity::NAME,
        args: capacity,
    })
    .unwrap_or_else(|error| unreachable!("a capacity always writes as JSON: {error}"))
}

/// The name of flume's own tool among the host's versions.
pub const FLUME: &str = "flume";

/// The host's versions of version 5, formed from `set`, the managed
/// layer's `[set]`, and `own`, flume's own version, the one its package
/// names: `set` the set's version, null where there is no set; `tools` each
/// tool the set names with its version but `flume`, and `flume` at `own`
/// where it is given one, each once and sorted by name. None where no tool
/// is left, since version 5 carries at least one, and then the cloud shows
/// no version for the host
/// (flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions,
/// flume-reads-the-sets-versions-from-its-managed-layers-set-table,
/// a-tool-reads-its-version-from-the-package-that-installed-it).
pub fn versions(set: Option<&SetVersions>, own: Option<&str>) -> Option<v5::Versions> {
    let mut tools: BTreeMap<&str, &str> = set
        .map(|set| {
            set.tools
                .iter()
                .filter(|(name, _)| name.as_str() != FLUME)
                .map(|(name, version)| (name.as_str(), version.as_str()))
                .collect()
        })
        .unwrap_or_default();
    if let Some(own) = own {
        tools.insert(FLUME, own);
    }
    if tools.is_empty() {
        return None;
    }
    Some(v5::Versions {
        set: set.map(|set| set.version.clone()),
        tools: tools
            .into_iter()
            .map(|(name, version)| v5::Tool {
                name: name.to_string(),
                version: v5::Version(version.to_string()),
            })
            .collect(),
    })
}

/// The frame `{"id", "name": "v5.Versions", "args"}` of `versions` under
/// the id `id`, as its JSON.
pub fn versions_frame(id: &str, versions: &v5::Versions) -> String {
    serde_json::to_string(&Frame {
        id,
        name: v5::Versions::NAME,
        args: versions,
    })
    .unwrap_or_else(|error| unreachable!("versions always write as JSON: {error}"))
}

/// What version 9 carries of the host's kinds, and the words naming each
/// kind and each label it leaves out and why.
#[derive(Clone, Debug)]
pub struct KindsCarried {
    pub kinds: v9::Kinds,
    pub left_out: Vec<String>,
}

/// The message of version 9 of the kinds `held`, in the lock's order: each
/// kind's identity and hash as the lock records them, and its label. A
/// label longer than [`LABEL_LIMIT`] characters goes as null, and a kind
/// that version 9 does not take, or past the first [`KINDS_LIMIT`], is left
/// out, since the cloud closes the socket at a frame its schema refuses;
/// the words name each.
pub fn kinds_carried(held: &[HeldKind]) -> KindsCarried {
    let mut left_out = vec![];
    let mut kinds: Vec<v9::HeldKind> = vec![];
    for HeldKind { entry, label } in held {
        let kind = &entry.kind.spelled;
        let label = label.clone().filter(|label| {
            let fits = label.chars().count() <= LABEL_LIMIT;
            if !fits {
                left_out.push(format!(
                    "the label of the kind {kind}, longer than the {LABEL_LIMIT} characters version 9 carries"
                ));
            }
            fits
        });
        let one = v9::HeldKind {
            kind: kind.clone(),
            hash: entry.hash.clone(),
            label,
        };
        let alone = kinds_args(&v9::Kinds {
            kinds: vec![one.clone()],
        });
        if let Err(refused) = flume_host_socket::check(v9::Kinds::NAME, &alone) {
            left_out.push(format!("the kind {kind}: {refused}"));
        } else if kinds.len() == KINDS_LIMIT {
            left_out.push(format!(
                "the kind {kind}, past the {KINDS_LIMIT} kinds version 9 carries"
            ));
        } else {
            kinds.push(one);
        }
    }
    KindsCarried {
        kinds: v9::Kinds { kinds },
        left_out,
    }
}

/// The args of a `v9.Kinds` of `kinds`, as their JSON.
fn kinds_args(kinds: &v9::Kinds) -> Value {
    serde_json::to_value(kinds)
        .unwrap_or_else(|error| unreachable!("kinds always write as JSON: {error}"))
}

/// The frame `{"id", "name": "v9.Kinds", "args"}` of the args `kinds` under
/// the id `id`, as its JSON.
pub fn kinds_frame(id: &str, kinds: &Value) -> String {
    serde_json::to_string(&Frame {
        id,
        name: v9::Kinds::NAME,
        args: kinds,
    })
    .unwrap_or_else(|error| unreachable!("kinds always write as JSON: {error}"))
}

/// The frame `{"id", "name": "v2.Repositories", "args"}` of the drive
/// `drive` and its repositories `repositories` under the id `id`, as its
/// JSON.
pub fn repositories_frame(id: &str, drive: &str, repositories: &[String]) -> String {
    let args = v2::Repositories {
        drive: v2::DriveId(drive.to_string()),
        repositories: repositories
            .iter()
            .map(|name| v2::Repository(name.clone()))
            .collect(),
    };
    serde_json::to_string(&Frame {
        id,
        name: v2::Repositories::NAME,
        args: &args,
    })
    .unwrap_or_else(|error| unreachable!("repositories always write as JSON: {error}"))
}

/// The top-level key of `host.toml` under which flume host keeps each
/// drive's registered repositories, keyed by the drive's id
/// (flume-host-keeps-each-drives-registered-repositories-in-host-toml,
/// each-key-of-host-toml-names-what-it-holds).
pub const REGISTERED_REPOSITORIES: &str = "registered_repositories";

/// What a frame of the cloud's that flume host takes tells it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Told {
    /// `v2.Drives`: the account's drives whole, in the account's order,
    /// each with no stores, as the message names none.
    Drives(Vec<weir_attach::Drive>),
    /// `v8.Drives`: the account's drives whole, in the account's order,
    /// each with the stores that the cloud keeps for it, in its order.
    DrivesWithStores(Vec<weir_attach::Drive>),
    /// `v3.DriveRepositories`: one drive's registered repositories whole,
    /// taken as a set.
    Registered {
        drive: String,
        repositories: BTreeSet<String>,
    },
    /// `v4.Spoken`: the versions of the socket that the cloud speaks, taken
    /// as a set.
    Spoken(BTreeSet<i64>),
    /// `v7.DriveFollows`: one drive's follows that stand, whole, in the
    /// cloud's order, each with each repository it reads and its packages.
    Follows { drive: String, follows: Vec<Follow> },
    /// `v10.RelayAsked`: a member's page asks for an agent's terminal.
    RelayAsked(Box<Asked>),
    /// `v10.RelayKeys`: one line of a relay's page, sealed.
    RelayKeys {
        relay: String,
        number: i64,
        sealed: String,
    },
    /// `v10.RelayLeft`: the page left the relay of this id.
    RelayLeft(String),
    /// `v10.Amendment`: an amendment of a place's unit, whole.
    Amendment(Box<amendments::Sent>),
    /// `v8.DrivePhases`, which the cloud sends at each connection and flume
    /// host has no use for: passed over, with nothing said.
    PassedOver,
    /// A message that flume host does not take, with the words that name it.
    NotTaken(String),
}

/// What a frame of the cloud's tells, where flume host takes it: text
/// holding one JSON object with exactly `id`, `name` and `args`, its id a
/// string of 1 to 128 characters, its name `v2.Drives`,
/// `v3.DriveRepositories`, `v4.Spoken`, `v7.DriveFollows`, `v8.Drives`,
/// `v10.RelayAsked`, `v10.RelayKeys`, `v10.RelayLeft` or `v10.Amendment`,
/// and its args passing its version's file; one of any other name is
/// [`Told::NotTaken`]. Else the words of the check it failed, which hold
/// none of the frame's text but its message's name.
pub fn told_of(text: &str) -> Result<Told, String> {
    let value: Value =
        serde_json::from_str(text).map_err(|_| "it is not one JSON object".to_string())?;
    let object = value
        .as_object()
        .ok_or_else(|| "it is not one JSON object".to_string())?;
    let keys: BTreeSet<&str> = object.keys().map(String::as_str).collect();
    if keys != BTreeSet::from(["args", "id", "name"]) {
        return Err("its object does not hold exactly id, name and args".into());
    }
    if !object["id"]
        .as_str()
        .is_some_and(|id| (1..=128).contains(&id.chars().count()))
    {
        return Err("its id is no string of 1 to 128 characters".into());
    }
    let name = object["name"]
        .as_str()
        .ok_or_else(|| "its name is no string".to_string())?;
    if name == v8::DrivePhases::NAME {
        return Ok(Told::PassedOver);
    }
    let taken = [
        v2::Drives::NAME,
        v3::DriveRepositories::NAME,
        v4::Spoken::NAME,
        v7::DriveFollows::NAME,
        v8::Drives::NAME,
        v10::RelayAsked::NAME,
        v10::RelayKeys::NAME,
        v10::RelayLeft::NAME,
        v10::Amendment::NAME,
    ];
    if !taken.contains(&name) {
        let (last, others) = taken.split_last().unwrap_or((&"", &[]));
        return Ok(Told::NotTaken(format!(
            "it names {name}, and flume host takes only {} and {last} from the cloud",
            others.join(", ")
        )));
    }
    flume_host_socket::check(name, &object["args"]).map_err(|refused| refused.to_string())?;
    let unread = |error: serde_json::Error| format!("its {name} does not read: {error}");
    if name == v4::Spoken::NAME {
        let spoken: v4::Spoken = serde_json::from_value(object["args"].clone()).map_err(unread)?;
        return Ok(Told::Spoken(spoken.versions.into_iter().collect()));
    }
    if name == v10::RelayAsked::NAME {
        let asked: v10::RelayAsked =
            serde_json::from_value(object["args"].clone()).map_err(unread)?;
        return Ok(Told::RelayAsked(Box::new(Asked::of(asked))));
    }
    if name == v10::RelayKeys::NAME {
        let keys: v10::RelayKeys =
            serde_json::from_value(object["args"].clone()).map_err(unread)?;
        return Ok(Told::RelayKeys {
            relay: keys.relay.0,
            number: keys.number.0,
            sealed: keys.sealed,
        });
    }
    if name == v10::RelayLeft::NAME {
        let left: v10::RelayLeft =
            serde_json::from_value(object["args"].clone()).map_err(unread)?;
        return Ok(Told::RelayLeft(left.relay.0));
    }
    if name == v10::Amendment::NAME {
        // serde's words can quote a value of the amendment.
        let sent: v10::Amendment = serde_json::from_value(object["args"].clone())
            .map_err(|_| format!("its {name} does not read"))?;
        return Ok(Told::Amendment(Box::new(amendments::Sent::of(sent))));
    }
    if name == v7::DriveFollows::NAME {
        let told: v7::DriveFollows =
            serde_json::from_value(object["args"].clone()).map_err(unread)?;
        return Ok(Told::Follows {
            drive: told.drive.0,
            follows: told
                .follows
                .into_iter()
                .map(|follow| Follow {
                    id: follow.id.0,
                    channel: follow.channel.0,
                    repositories: follow
                        .repositories
                        .into_iter()
                        .map(|repository| FollowedRepository {
                            name: repository.name.0,
                            packages: repository
                                .packages
                                .into_iter()
                                .map(|package| package.0)
                                .collect(),
                        })
                        .collect(),
                })
                .collect(),
        });
    }
    if name == v3::DriveRepositories::NAME {
        let registered: v3::DriveRepositories =
            serde_json::from_value(object["args"].clone()).map_err(unread)?;
        return Ok(Told::Registered {
            drive: registered.drive.0,
            repositories: registered
                .repositories
                .into_iter()
                .map(|name| name.0)
                .collect(),
        });
    }
    if name == v8::Drives::NAME {
        let drives: v8::Drives = serde_json::from_value(object["args"].clone()).map_err(unread)?;
        return Ok(Told::DrivesWithStores(
            drives
                .drives
                .into_iter()
                .map(|drive| weir_attach::Drive {
                    id: drive.id,
                    name: drive.name,
                    stores: drive.stores.into_iter().map(|store| store.0).collect(),
                })
                .collect(),
        ));
    }
    let drives: v2::Drives = serde_json::from_value(object["args"].clone()).map_err(unread)?;
    Ok(Told::Drives(
        drives
            .drives
            .into_iter()
            .map(|drive| weir_attach::Drive {
                id: drive.id.0,
                name: drive.name,
                // `v2.Drives` names no drive's stores: `keep_drives` gives
                // each drive those of the file, as `Stores::OfTheFile` asks.
                stores: vec![],
            })
            .collect(),
    ))
}

/// The tools' own keys `tools` with each key of
/// [`REGISTERED_REPOSITORIES`] whose drive `named` leaves out dropped, and
/// the table itself where none is left; none where no such key stands. A
/// value of the key that is no table is left as it is.
fn dropping_unnamed(tools: &toml::Table, named: &BTreeSet<&str>) -> Option<toml::Table> {
    let toml::Value::Table(registered) = tools.get(REGISTERED_REPOSITORIES)? else {
        return None;
    };
    if registered
        .keys()
        .all(|drive| named.contains(drive.as_str()))
    {
        return None;
    }
    let kept: toml::Table = registered
        .iter()
        .filter(|(drive, _)| named.contains(drive.as_str()))
        .map(|(drive, names)| (drive.clone(), names.clone()))
        .collect();
    let mut tools = tools.clone();
    if kept.is_empty() {
        tools.remove(REGISTERED_REPOSITORIES);
    } else {
        tools.insert(REGISTERED_REPOSITORIES.into(), toml::Value::Table(kept));
    }
    Some(tools)
}

/// Where [`keep_drives`] takes each drive's stores from
/// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stores {
    /// From the file, for a `v2.Drives`, which names no store: each drive
    /// keeps those that the file gives the drive of its id, and a drive new
    /// to the file has none.
    OfTheFile,
    /// From the message, for a `v8.Drives`: each drive has those that the
    /// message gives it, in the message's order, and no other.
    OfTheMessage,
}

/// What a `v2.Drives` or a `v8.Drives` left the account's `host.toml` naming.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    /// The id of each drive the file names, in its order.
    pub drives: Vec<String>,
    /// Whether a person wrote the file, which was left as it is though its
    /// drives differ from the account's.
    pub person_wrote: bool,
    /// The modification time the file had after flume host wrote it, none
    /// where it wrote nothing.
    pub written: Option<SystemTime>,
}

/// Keeps `drives`, the account's as a `v2.Drives` or a `v8.Drives` names
/// them, in the `host.toml` at `path`, each with the stores that `stores`
/// says: those of the file, whatever stores `drives` hold, or those of
/// `drives` (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
/// Nothing is written where the file's drives are then alike in id, name,
/// stores and order and its registered repositories name no drive that
/// `drives` leaves out, or where the file is a person's; else the file is
/// written by weir's attachment crate, its drives replaced, the registered
/// repositories of each drive that `drives` leaves out dropped, and every
/// other key as read, and the modification time the write left is given
/// (flume-host-keeps-each-attachments-drives-the-same-as-its-accounts,
/// flume-host-keeps-only-the-repositories-its-drives-name). No file is no
/// attachment, and nothing is written.
pub fn keep_drives(
    path: &Path,
    mut drives: Vec<weir_attach::Drive>,
    stores: Stores,
) -> Result<Kept, String> {
    let ids = |drives: &[weir_attach::Drive]| -> Vec<String> {
        drives.iter().map(|drive| drive.id.clone()).collect()
    };
    let Some(mut attachment) =
        weir_attach::read_attachment(path).map_err(|error| error.to_string())?
    else {
        return Ok(Kept {
            drives: vec![],
            person_wrote: false,
            written: None,
        });
    };
    // Before the comparison, so that a `v2.Drives` never makes a write for
    // stores alone.
    if stores == Stores::OfTheFile {
        for drive in &mut drives {
            drive.stores = attachment
                .drives
                .iter()
                .find(|held| held.id == drive.id)
                .map(|held| held.stores.clone())
                .unwrap_or_default();
        }
    }
    let named: BTreeSet<&str> = drives.iter().map(|drive| drive.id.as_str()).collect();
    let tools = dropping_unnamed(&attachment.tools, &named);
    if attachment.drives == drives && tools.is_none() {
        return Ok(Kept {
            drives: ids(&drives),
            person_wrote: false,
            written: None,
        });
    }
    let person = |file: &[weir_attach::Drive]| Kept {
        drives: ids(file),
        person_wrote: true,
        written: None,
    };
    match weir_attach::can_write_attachment(path) {
        Ok(()) => {}
        Err(AttachmentError::NotTheAttachs { .. }) => return Ok(person(&attachment.drives)),
        Err(error) => return Err(error.to_string()),
    }
    let file = std::mem::replace(&mut attachment.drives, drives);
    if let Some(tools) = tools {
        attachment.tools = tools;
    }
    match weir_attach::write_attachment(path, &attachment) {
        Ok(()) => Ok(Kept {
            drives: ids(&attachment.drives),
            person_wrote: false,
            written: written(path),
        }),
        Err(AttachmentError::NotTheAttachs { .. }) => Ok(person(&file)),
        Err(error) => Err(error.to_string()),
    }
}

/// What a `v3.DriveRepositories` left in the account's `host.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Registered {
    /// No file is no attachment, and nothing was written.
    NoAttachment,
    /// The file names no such drive, and nothing was written.
    Unnamed,
    /// A person wrote the file, which was left as it is.
    PersonWrote,
    /// The file already gave the drive those repositories, and nothing was
    /// written.
    Alike,
    /// The file was written, and had this modification time after.
    Written(Option<SystemTime>),
}

/// The registered repositories that the tools' own keys `tools` give
/// `drive`, in the file's order; none where they give none, or not as an
/// array of strings. The one reading of [`REGISTERED_REPOSITORIES`] that
/// the socket's keeping and flume host's main checkouts share
/// (flume-host-keeps-each-drives-registered-repositories-in-host-toml).
pub(crate) fn registered_names(tools: &toml::Table, drive: &str) -> Option<Vec<String>> {
    tools
        .get(REGISTERED_REPOSITORIES)?
        .get(drive)?
        .as_array()?
        .iter()
        .map(|name| name.as_str().map(str::to_string))
        .collect()
}

/// The registered repositories that the tools' own keys `tools` give
/// `drive`, as a set; none where they give none, or not as an array of
/// strings.
fn registered_to(tools: &toml::Table, drive: &str) -> Option<BTreeSet<String>> {
    registered_names(tools, drive).map(|names| names.into_iter().collect())
}

/// Whether `table` holds an array of strings, and nothing else, at each
/// key: the form of [`REGISTERED_REPOSITORIES`].
pub(crate) fn holds_names(table: &toml::Table) -> bool {
    table.values().all(|names| {
        names
            .as_array()
            .is_some_and(|names| names.iter().all(toml::Value::is_str))
    })
}

/// Keeps `repositories`, those registered to `drive`, in the `host.toml` at
/// `path`, under [`REGISTERED_REPOSITORIES`]: nothing written where the
/// file names no such drive, where it already gives the drive those
/// repositories as a set, or where the file is a person's; else the file
/// written by weir's attachment crate, the drive's key given its names,
/// each once and sorted, and every other key as read. A value of the key
/// that is not a table of arrays of strings is replaced by a table that
/// holds `drive` alone
/// (flume-host-keeps-each-drives-registered-repositories-in-host-toml,
/// flume-host-keeps-only-the-repositories-its-drives-name). No file is no
/// attachment, and nothing is written.
pub fn keep_registered(
    path: &Path,
    drive: &str,
    repositories: &BTreeSet<String>,
) -> Result<Registered, String> {
    let Some(mut attachment) =
        weir_attach::read_attachment(path).map_err(|error| error.to_string())?
    else {
        return Ok(Registered::NoAttachment);
    };
    if !attachment.drives.iter().any(|named| named.id == drive) {
        return Ok(Registered::Unnamed);
    }
    if registered_to(&attachment.tools, drive).as_ref() == Some(repositories) {
        return Ok(Registered::Alike);
    }
    match weir_attach::can_write_attachment(path) {
        Ok(()) => {}
        Err(AttachmentError::NotTheAttachs { .. }) => return Ok(Registered::PersonWrote),
        Err(error) => return Err(error.to_string()),
    }
    let mut registered = match attachment.tools.remove(REGISTERED_REPOSITORIES) {
        Some(toml::Value::Table(table)) if holds_names(&table) => table,
        _ => toml::Table::new(),
    };
    let names = repositories
        .iter()
        .map(|name| toml::Value::from(name.as_str()))
        .collect();
    registered.insert(drive.to_string(), toml::Value::Array(names));
    attachment.tools.insert(
        REGISTERED_REPOSITORIES.into(),
        toml::Value::Table(registered),
    );
    match weir_attach::write_attachment(path, &attachment) {
        Ok(()) => Ok(Registered::Written(written(path))),
        Err(AttachmentError::NotTheAttachs { .. }) => Ok(Registered::PersonWrote),
        Err(error) => Err(error.to_string()),
    }
}

/// What one connection has read of the cloud and sent of the
/// repositories: whether the cloud sent a `v2.Drives` that flume host read,
/// the drives of the account's `host.toml` as the connection read them when
/// it opened and after each `v2.Drives` and each `v8.Drives`, each drive's repositories last
/// sent, the versions that each `v4.Spoken` named, and the words it said
/// once.
#[derive(Debug, Default)]
pub struct Reported {
    spoke: bool,
    drives: Vec<String>,
    sent: BTreeMap<String, Vec<String>>,
    spoken: BTreeSet<i64>,
    said: BTreeSet<String>,
}

impl Reported {
    /// A connection that has read nothing and sent nothing.
    pub fn new() -> Reported {
        Reported::default()
    }

    /// The account's `host.toml` names `drives`, as the connection read it
    /// when it opened or after it kept the cloud's drives.
    pub fn named(&mut self, drives: Vec<String>) {
        self.drives = drives;
    }

    /// The cloud sent a `v2.Drives` that flume host read, whether it or the
    /// `v8.Drives` after it is kept.
    pub fn spoke(&mut self) {
        self.spoke = true;
    }

    /// The cloud sent a `v4.Spoken` naming `versions`, which it speaks for
    /// the rest of the connection, with those named before: the cloud
    /// drops no version it speaks.
    pub fn speaks(&mut self, versions: BTreeSet<i64>) {
        self.spoken.extend(versions);
    }

    /// Whether the cloud named version 4 in a `v4.Spoken` on this
    /// connection.
    pub fn speaks_four(&self) -> bool {
        self.spoken.contains(&4)
    }

    /// Whether the cloud named version 5 in a `v4.Spoken` on this
    /// connection.
    pub fn speaks_five(&self) -> bool {
        self.spoken.contains(&5)
    }

    /// Whether the cloud named version 9 in a `v4.Spoken` on this
    /// connection.
    pub fn speaks_nine(&self) -> bool {
        self.spoken.contains(&9)
    }

    /// Whether the cloud named version 10 in a `v4.Spoken` on this
    /// connection.
    pub fn speaks_ten(&self) -> bool {
        self.spoken.contains(&10)
    }

    /// The drives of the account's `host.toml`, as a set.
    fn drives(&self) -> BTreeSet<String> {
        self.drives.iter().cloned().collect()
    }

    /// The frames due of `tells`: none before the cloud sent a `v2.Drives`;
    /// else one `v2.Repositories`, under the id that `last` gives, for each
    /// drive of the file, in its order, that `tells` knows the repositories
    /// of and whose repositories differ from those last sent on the
    /// connection, each then taken as sent. Comparing only its own sends
    /// keeps flume host from holding the cloud's registrations.
    pub fn due(&mut self, tells: &Tells, last: &mut LastTold) -> Vec<String> {
        if !self.spoke {
            return vec![];
        }
        let mut frames = vec![];
        for drive in &self.drives {
            let Some(repositories) = tells.of(drive) else {
                continue;
            };
            if self.sent.get(drive) == Some(&repositories) {
                continue;
            }
            let id = last.id_of(drive, &repositories);
            frames.push(repositories_frame(&id, drive, &repositories));
            self.sent.insert(drive.clone(), repositories);
        }
        frames
    }

    /// Whether `words` are said for the first time on this connection.
    fn first(&mut self, words: &str) -> bool {
        self.said.insert(words.to_string())
    }
}

/// Each drive's repositories last sent, kept across the connections of its
/// account's socket, with their id.
#[derive(Clone, Debug, Default)]
pub struct LastTold(BTreeMap<String, (Vec<String>, String)>);

impl LastTold {
    /// The id to send `repositories` of `drive` under, then taken as sent:
    /// the one they were last sent with where they are the same, so that a
    /// list sent again on a new connection is written once, else a new one,
    /// a random UUID of version 4.
    fn id_of(&mut self, drive: &str, repositories: &[String]) -> String {
        if let Some((_, id)) = self.0.get(drive).filter(|(last, _)| last == repositories) {
            return id.clone();
        }
        let id = uuid::Uuid::new_v4().to_string();
        self.0
            .insert(drive.to_string(), (repositories.to_vec(), id.clone()));
        id
    }
}

/// What an account's socket last sent, kept across its connections.
#[derive(Clone, Debug, Default)]
struct Lasts {
    listed: LastListed,
    told: LastTold,
}

/// The account's `v4.Capacity` last sent, kept across the connections of
/// its socket: its args and its id.
#[derive(Clone, Debug, Default)]
pub struct LastListed(Option<(Value, String)>);

impl LastListed {
    /// The frame due of the account's `listed`: on a connection that has
    /// sent none (`first`), the capacity under the id it was last sent with
    /// where it is the same, else under a new id, a random UUID of version
    /// 4; on one that has sent one, nothing where it is the same as the one
    /// last sent, else the capacity under a new id. Each frame then taken as
    /// sent, and with it whether its id is new.
    pub fn due(&mut self, listed: &v4::Capacity, first: bool) -> Option<(String, bool)> {
        let args = serde_json::to_value(listed)
            .unwrap_or_else(|error| unreachable!("a capacity always writes as JSON: {error}"));
        let same = self
            .0
            .as_ref()
            .filter(|(last, _)| *last == args)
            .map(|(_, id)| id.clone());
        let (id, new) = match (same, first) {
            (Some(_), false) => return None,
            (Some(id), true) => (id, false),
            (None, _) => (uuid::Uuid::new_v4().to_string(), true),
        };
        let frame = listed_frame(&id, listed);
        self.0 = Some((args, id));
        Some((frame, new))
    }
}

/// A capacity as each socket sends it: the id and the frame of its
/// `v1.Capacity`, and the reading it was formed from, of which each socket
/// that speaks version 4 forms its account's `v4.Capacity`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sent {
    pub id: String,
    pub frame: String,
    pub reading: HostCapacity,
}

/// The capacity that each socket follows: the last one read, what version 1
/// carries of it, and the channel that holds it as it is sent, under its
/// id.
pub struct Capacities {
    last: Option<HostCapacity>,
    carried: Option<Value>,
    sender: watch::Sender<Option<Sent>>,
}

impl Default for Capacities {
    fn default() -> Capacities {
        Capacities::new()
    }
}

impl Capacities {
    /// No capacity read yet.
    pub fn new() -> Capacities {
        Capacities {
            last: None,
            carried: None,
            sender: watch::Sender::new(None),
        }
    }

    /// The channel each socket follows.
    pub fn follow(&self) -> watch::Receiver<Option<Sent>> {
        self.sender.subscribe()
    }

    /// Takes a reading of the host's capacity. One that differs from the
    /// one before goes into the channel: under a new id, a random UUID of
    /// version 4, where what version 1 carries of it differs too, giving the
    /// words of each stream it leaves out; under the id and with the frame
    /// before where it differs only in what version 1 does not carry, its
    /// waiting stages, giving no words. One equal to the one before changes
    /// nothing and gives none. flume host compares only its own readings,
    /// to find a change, and sends nothing for the cloud to compare.
    pub fn read(&mut self, capacity: HostCapacity) -> Option<Vec<String>> {
        if self.last.as_ref() == Some(&capacity) {
            return None;
        }
        let carried = carried(&capacity);
        let args = serde_json::to_value(&carried.capacity)
            .unwrap_or_else(|error| unreachable!("a capacity always writes as JSON: {error}"));
        let kept = self
            .sender
            .borrow()
            .clone()
            .filter(|_| self.carried.as_ref() == Some(&args));
        let (id, frame, words) = match kept {
            Some(sent) => (sent.id, sent.frame, vec![]),
            None => {
                let id = uuid::Uuid::new_v4().to_string();
                let frame = frame(&id, &carried.capacity);
                (id, frame, carried.left_out)
            }
        };
        self.sender.send_replace(Some(Sent {
            id,
            frame,
            reading: capacity.clone(),
        }));
        self.last = Some(capacity);
        self.carried = Some(args);
        Some(words)
    }
}

/// The host's versions as each socket sends them: the id and the frame of
/// their `v5.Versions`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SentVersions {
    pub id: String,
    pub frame: String,
}

/// The host's versions that each socket follows: flume's own version, the
/// one its package names, the args of the `v5.Versions` last formed, and
/// the channel that holds them as they are sent, under their id. The
/// channel is the host's, so it keeps the last versions and their id
/// across each socket's connections
/// (flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions).
pub struct HostVersions {
    own: Option<String>,
    last: Option<Value>,
    sender: watch::Sender<Option<SentVersions>>,
}

impl HostVersions {
    /// No versions formed yet, flume's own version `own`, none where its
    /// package names none
    /// (a-tool-reads-its-version-from-the-package-that-installed-it).
    pub fn of(own: Option<String>) -> HostVersions {
        HostVersions {
            own,
            last: None,
            sender: watch::Sender::new(None),
        }
    }

    /// The channel each socket follows.
    pub fn follow(&self) -> watch::Receiver<Option<SentVersions>> {
        self.sender.subscribe()
    }

    /// Forms the host's versions of `set`, the set as a reading of the
    /// host's configuration gives it, and flume's own version
    /// ([`versions`]). Versions that differ from those formed before go
    /// into the channel under a new id, a random UUID of version 4; where
    /// no tool is left to name, the channel holds none. Versions the same
    /// as those before keep their id and move nothing. Gives whether the
    /// channel moved. flume host compares only its own readings, to find a
    /// change.
    pub fn read(&mut self, set: Option<&SetVersions>) -> bool {
        let formed = versions(set, self.own.as_deref());
        let args = formed.as_ref().map(|versions| {
            serde_json::to_value(versions)
                .unwrap_or_else(|error| unreachable!("versions always write as JSON: {error}"))
        });
        if args == self.last {
            return false;
        }
        let sent = formed.map(|versions| {
            let id = uuid::Uuid::new_v4().to_string();
            let frame = versions_frame(&id, &versions);
            SentVersions { id, frame }
        });
        self.sender.send_replace(sent);
        self.last = args;
        true
    }
}

/// The host's kinds that each socket follows: the entries of the host's
/// lock last read, and the channel that holds the args of their `v9.Kinds`,
/// none until a lock is read. Each connection sends them under an id of its
/// own.
pub struct HostKinds {
    entries: Option<Vec<LockEntry>>,
    sender: watch::Sender<Option<Value>>,
}

impl Default for HostKinds {
    fn default() -> HostKinds {
        HostKinds::new()
    }
}

impl HostKinds {
    /// No lock read yet.
    pub fn new() -> HostKinds {
        HostKinds {
            entries: None,
            sender: watch::Sender::new(None),
        }
    }

    /// The channel each socket follows.
    pub fn follow(&self) -> watch::Receiver<Option<Value>> {
        self.sender.subscribe()
    }

    /// The entries of the lock last read, which the core's next reading
    /// compares with the lock's, none before the first.
    pub fn known(&self) -> Option<Vec<LockEntry>> {
        self.entries.clone()
    }

    /// Takes a reading of the host's lock, `held`, into the channel, which
    /// moves only where what version 9 carries differs from before, and
    /// gives the words of what version 9 leaves out ([`kinds_carried`]).
    pub fn read(&mut self, held: KindsHeld) -> Vec<String> {
        let carried = kinds_carried(&held.kinds);
        let args = Some(kinds_args(&carried.kinds));
        self.sender.send_if_modified(|before| {
            let moved = *before != args;
            if moved {
                *before = args;
            }
            moved
        });
        self.entries = Some(held.entries);
        carried.left_out
    }
}

/// What each socket follows of the host beside its capacity: its versions
/// ([`HostVersions::follow`]) and its kinds ([`HostKinds::follow`]), and
/// the host's relays, whose bound every socket shares, and the cores that
/// keep the amendments the cloud sends.
#[derive(Clone)]
pub struct HostReports {
    pub cores: Build,
    pub versions: watch::Receiver<Option<SentVersions>>,
    pub kinds: watch::Receiver<Option<Value>>,
    pub relays: Relays,
}

/// The modification time of an account's `host.toml` that flume host
/// knows as its own: the file's when [`carry`] started its socket, then
/// the one each write of its socket left, shared between the two so that
/// [`carry`] starts no socket again for flume host's own write.
#[derive(Clone, Debug, Default)]
pub struct Written(Arc<std::sync::Mutex<Option<SystemTime>>>);

impl Written {
    /// A record that knows `at` as flume host's own.
    pub fn at(at: Option<SystemTime>) -> Written {
        Written(Arc::new(std::sync::Mutex::new(at)))
    }

    /// The time known as flume host's own.
    pub fn get(&self) -> Option<SystemTime> {
        *self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Knows `at` as flume host's own, in place of the time before.
    fn set(&self, at: SystemTime) {
        *self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(at);
    }
}

/// One account's attachment, whose socket [`hold`] holds: the account's
/// id, the path of its `host.toml`, the store that keeps its key, the
/// calls' labels, and the modification time of the file that flume host
/// knows as its own.
#[derive(Clone)]
pub struct Attached {
    pub account: String,
    pub host_toml: PathBuf,
    pub keys: Arc<dyn KeyStore + Send + Sync>,
    pub labels: CallLabels,
    pub written: Written,
    /// Told of each write of the file by flume host, which changes what
    /// [`super::repositories::finder`] finds.
    pub stirs: Arc<tokio::sync::Notify>,
}

impl Attached {
    /// The attachment of the `host.toml` at `path` under `accounts`, its
    /// account the name of its folder, knowing no time of the file as
    /// flume host's own.
    pub fn of(accounts: &Accounts, path: &Path) -> Attached {
        let account = path
            .parent()
            .and_then(Path::file_name)
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        Attached {
            account,
            host_toml: path.to_path_buf(),
            keys: accounts.keys.clone(),
            labels: accounts.labels.clone(),
            written: Written::default(),
            stirs: Arc::default(),
        }
    }
}

/// How an account's socket ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ended {
    /// Its stop token was cancelled.
    Stopped,
    /// A refusal stopped it, with the line that said why.
    Refused(String),
}

/// A line of flume host about the cloud: its time, RFC 3339 in UTC to the
/// second, then `flume host:` and its words
/// (each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time).
pub(crate) fn line(clock: &Clock, words: &str) -> String {
    let at = chrono::DateTime::from_timestamp(clock.now().unix_timestamp(), 0)
        .map(|at| at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
        .unwrap_or_default();
    format!("{at} flume host: {words}")
}

/// The backoff of a socket's tries: steps from [`FIRST_STEP`], doubling to
/// [`LONGEST_STEP`], each pause its step and a random part of less than its
/// step, with no end.
fn backoff() -> ExponentialBackoff {
    ExponentialBuilder::default()
        .with_min_delay(FIRST_STEP)
        .with_max_delay(LONGEST_STEP)
        .with_factor(2.0)
        .with_jitter()
        .without_max_times()
        .build()
}

/// The rustls configuration of a connect, ring's provider and webpki's
/// roots, given to that connect alone, so no default of the process is set.
fn tls() -> Result<Arc<rustls::ClientConfig>, String> {
    let roots = rustls::RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    };
    let config = rustls::ClientConfig::builder_with_provider(Arc::new(
        rustls::crypto::ring::default_provider(),
    ))
    .with_safe_default_protocol_versions()
    .map_err(|error| format!("the socket's TLS: {error}"))?
    .with_root_certificates(roots)
    .with_no_client_auth();
    Ok(Arc::new(config))
}

type Socket = WebSocketStream<MaybeTlsStream<TcpStream>>;

/// Why an open did not give a socket.
enum Unopened {
    /// A refusal, which stops the account's socket: its words.
    Refused(String),
    /// A failure, which is tried again: its words.
    Failed(String),
}

/// One open of the account's socket at the address and with the
/// `Authorization` header that weir's attachment crate gives, asked at the
/// time of `clock`; its TCP connection, its TLS and its upgrade under one
/// timeout of [`TRY_FOR`], with no subprotocol.
async fn open(attached: &Attached, clock: &Clock) -> Result<Socket, Unopened> {
    let asked = attached.clone();
    let now = clock.now();
    let halt = Halt::default();
    let upgrade = weir_attach::socket_upgrade(
        &asked.labels,
        &asked.host_toml,
        asked.keys.as_ref(),
        now,
        &halt,
    )
    .await
    .map_err(|why| {
        Unopened::Refused(format!(
            "weir gave no statement for the socket of the account {}: {why}",
            attached.account
        ))
    })?;
    let mut request = upgrade
        .address()
        .into_client_request()
        .map_err(|error| Unopened::Failed(format!("its address does not read: {error}")))?;
    let mut authorization = HeaderValue::from_str(upgrade.authorization()).map_err(|_| {
        Unopened::Refused(format!(
            "weir gave a statement for the socket of the account {} that no header carries",
            attached.account
        ))
    })?;
    authorization.set_sensitive(true);
    request.headers_mut().insert(AUTHORIZATION, authorization);
    let connector = Connector::Rustls(tls().map_err(Unopened::Failed)?);
    let opened = timeout(
        TRY_FOR,
        tokio_tungstenite::connect_async_tls_with_config(request, None, true, Some(connector)),
    )
    .await;
    match opened {
        Ok(Ok((socket, _))) => Ok(socket),
        Ok(Err(WsError::Http(response))) if response.status().as_u16() == 401 => {
            let refused = response
                .body()
                .as_deref()
                .and_then(|body| serde_json::from_slice::<serde_json::Value>(body).ok())
                .and_then(|body| body["refused"].as_str().map(str::to_string))
                .unwrap_or_else(|| "no check named".into());
            Err(Unopened::Refused(format!(
                "the cloud refused the statement of the socket of the account {} with 401 ({refused})",
                attached.account
            )))
        }
        Ok(Err(WsError::Http(response))) => Err(Unopened::Failed(format!(
            "the cloud answered its upgrade {}",
            response.status().as_u16()
        ))),
        Ok(Err(error)) => Err(Unopened::Failed(error.to_string())),
        Err(_) => Err(Unopened::Failed(format!(
            "it did not open within {} seconds",
            TRY_FOR.as_secs()
        ))),
    }
}

/// How a connection ended.
enum Closed {
    /// Its stop token was cancelled, and it sent a close with `1001`.
    Stopped,
    /// The cloud closed it so that it is not opened again: its words.
    Refused(String),
    /// It dropped, and is opened again: its words.
    Dropped(String),
}

/// Sends `message` on `socket`, a send that does not end within
/// [`TRY_FOR`] failing.
async fn send(socket: &mut Socket, message: Message) -> Result<(), String> {
    match timeout(TRY_FOR, socket.send(message)).await {
        Ok(Ok(())) => Ok(()),
        Ok(Err(error)) => Err(format!("a send failed: {error}")),
        Err(_) => Err(format!(
            "a send did not end within {} seconds",
            TRY_FOR.as_secs()
        )),
    }
}

/// Reads `socket` to its end, the cloud's close among it, for no longer
/// than [`TRY_FOR`].
async fn finish(socket: &mut Socket) {
    let _ = timeout(TRY_FOR, async {
        while let Some(Ok(_)) = socket.next().await {}
    })
    .await;
}

/// What a connection reads and says with: the account's attachment, the
/// tasks whose core's calls it writes `host.toml` through, the keeper it
/// hands each drive's follows to, its lines and their clock.
struct Talk<'a> {
    attached: &'a Attached,
    tasks: &'a Tasks,
    follows: &'a Follows,
    say: &'a Say,
    clock: &'a Clock,
}

impl Talk<'_> {
    /// Says `words` in a line, where `reported` has not said them on this
    /// connection.
    fn once(&self, reported: &mut Reported, words: &str) {
        if reported.first(words) {
            (self.say)(&line(self.clock, words));
        }
    }

    /// Says `words` in a line, where `reported` has said nothing under
    /// `said` on this connection.
    fn once_as(&self, reported: &mut Reported, said: &str, words: &str) {
        if reported.first(said) {
            (self.say)(&line(self.clock, words));
        }
    }

    /// Says, once for each connection, whichever message met it first, that
    /// a person wrote the account's `host.toml`, which flume host leaves as
    /// it is (flume-host-attach-writes-only-host-toml).
    fn person_wrote(&self, reported: &mut Reported) {
        self.once(
            reported,
            &format!(
                "{} does not begin with the attach's line, so a person wrote it: flume host leaves it as it is and keeps none of the account {}'s drives or their registered repositories in it",
                self.attached.host_toml.display(),
                self.attached.account
            ),
        );
    }

    /// The words for a frame that is left unread, for `why`.
    fn left_unread(&self, why: &str) -> String {
        format!(
            "the cloud's frame on the socket of the account {} is left unread: {why}",
            self.attached.account
        )
    }

    /// Takes what one frame of the cloud's told: a `v2.Drives`, a
    /// `v8.Drives` or a `v3.DriveRepositories` kept in the account's
    /// `host.toml` through the core's calls, the time a write left known as flume host's own; a
    /// `v4.Spoken` kept by the connection alone, writing no file; a
    /// `v7.DriveFollows` handed to the keeper of the drives' follows,
    /// writing no file; a relay's ask, keys and end given to `desk`; an
    /// amendment given to `taker`, once the cloud named version 10; a
    /// `v8.DrivePhases` passed over with nothing said; any
    /// other frame left unread and said in one line, a message that flume
    /// host does not take once on a connection.
    async fn take(
        &self,
        reported: &mut Reported,
        desk: &mut Desk,
        taker: &Taker,
        told: Result<Told, String>,
    ) {
        match told {
            Ok(Told::Drives(drives)) => {
                self.drives(reported, drives, Stores::OfTheFile).await;
            }
            Ok(Told::DrivesWithStores(drives)) => {
                self.drives(reported, drives, Stores::OfTheMessage).await;
            }
            Ok(Told::Registered {
                drive,
                repositories,
            }) => self.registered(reported, drive, repositories).await,
            Ok(Told::Spoken(versions)) => reported.speaks(versions),
            Ok(Told::Follows { drive, follows }) => self.follows(reported, drive, follows).await,
            Ok(Told::RelayAsked(asked)) => desk.asked(*asked),
            Ok(Told::RelayKeys {
                relay,
                number,
                sealed,
            }) => desk.keys(&relay, number, sealed),
            Ok(Told::RelayLeft(relay)) => desk.left(&relay),
            Ok(Told::Amendment(sent)) if reported.speaks_ten() => taker.sent(*sent),
            Ok(Told::Amendment(sent)) => {
                let why = "the cloud did not name version 10 on this connection";
                let words = amendments::unanswered(self.attached, &sent, why);
                (self.say)(&line(self.clock, &words));
            }
            Ok(Told::PassedOver) => {}
            // A cloud sends some of these again for each drive, so each
            // name is said once for the connection.
            Ok(Told::NotTaken(why)) => self.once(reported, &self.left_unread(&why)),
            Err(why) => (self.say)(&line(self.clock, &self.left_unread(&why))),
        }
    }

    /// Reads the drives that the account's `host.toml` names, through weir's
    /// attachment crate in a call of the core, as the connection opens: none
    /// where there is no file, and a file that cannot be read said once on
    /// the connection, naming none.
    async fn named(&self, reported: &mut Reported) {
        let path = self.attached.host_toml.clone();
        let read = crate::resident::core(self.tasks, move || {
            weir_attach::read_attachment(&path).map_err(|error| error.to_string())
        })
        .await
        .and_then(|read| read);
        match read {
            Ok(attachment) => reported.named(
                attachment
                    .map(|attachment| {
                        attachment
                            .drives
                            .into_iter()
                            .map(|drive| drive.id)
                            .collect()
                    })
                    .unwrap_or_default(),
            ),
            Err(why) => self.once(
                reported,
                &format!(
                    "the drives of the account {}'s host.toml are not read: {why}",
                    self.attached.account
                ),
            ),
        }
    }

    /// Keeps the account's drives of a `v2.Drives`, or of a `v8.Drives`
    /// with its stores, as `stores` says, after which `reported` names the
    /// file's drives.
    async fn drives(
        &self,
        reported: &mut Reported,
        drives: Vec<weir_attach::Drive>,
        stores: Stores,
    ) {
        let account = &self.attached.account;
        let path = self.attached.host_toml.clone();
        let kept = crate::resident::core(self.tasks, move || keep_drives(&path, drives, stores))
            .await
            .and_then(|kept| kept);
        match kept {
            Ok(kept) => {
                if let Some(at) = kept.written {
                    self.attached.written.set(at);
                    self.attached.stirs.notify_one();
                }
                if kept.person_wrote {
                    self.person_wrote(reported);
                }
                reported.named(kept.drives);
            }
            Err(why) => self.once(
                reported,
                &format!("the drives of the account {account} are not kept: {why}"),
            ),
        }
    }

    /// Hands the follows of `drive` of a `v7.DriveFollows`, with the
    /// account, to the keeper of the drives' follows, where the account's
    /// `host.toml`, read through weir's attachment crate in a call of the
    /// core, names the drive, and reads on without waiting on the keeper.
    /// A drive that the file does not name is said once for each drive on
    /// each connection, and a file that cannot be read once for each drive
    /// on each connection, whatever its words; neither ends the connection
    /// (a-drives-follows-are-one-source-of-its-settings,
    /// no-drive-delays-another-drives-work).
    async fn follows(&self, reported: &mut Reported, drive: String, follows: Vec<Follow>) {
        let account = &self.attached.account;
        let path = self.attached.host_toml.clone();
        let read = crate::resident::core(self.tasks, move || {
            weir_attach::read_attachment(&path).map_err(|error| error.to_string())
        })
        .await
        .and_then(|read| read);
        match read {
            Ok(Some(attachment)) if attachment.drives.iter().any(|named| named.id == drive) => {
                self.follows.hand(account, &drive, follows);
            }
            Ok(_) => self.once(
                reported,
                &format!(
                    "the follows of the drive {drive} are kept nowhere: the account {account}'s host.toml does not name it"
                ),
            ),
            Err(why) => self.once_as(
                reported,
                &format!("the follows of the drive {drive} are not kept"),
                &format!(
                    "the follows of the drive {drive} of the account {account} are not kept: {why}"
                ),
            ),
        }
    }

    /// Keeps the registered repositories of `drive` of a
    /// `v3.DriveRepositories`. A drive that the file does not name is said
    /// once for each drive on each connection, and a write that fails once
    /// for each drive on each connection, whatever its words; neither ends
    /// the connection (flume-host-keeps-only-the-repositories-its-drives-name,
    /// no-drive-delays-another-drives-work).
    async fn registered(
        &self,
        reported: &mut Reported,
        drive: String,
        repositories: BTreeSet<String>,
    ) {
        let account = &self.attached.account;
        let path = self.attached.host_toml.clone();
        let asked = drive.clone();
        let kept = crate::resident::core(self.tasks, move || {
            keep_registered(&path, &asked, &repositories)
        })
        .await
        .and_then(|kept| kept);
        match kept {
            Ok(Registered::Written(at)) => {
                if let Some(at) = at {
                    self.attached.written.set(at);
                    self.attached.stirs.notify_one();
                }
            }
            Ok(Registered::PersonWrote) => self.person_wrote(reported),
            Ok(Registered::Unnamed) => self.once(
                reported,
                &format!(
                    "the registered repositories of the drive {drive} are kept nowhere: the account {account}'s host.toml does not name it"
                ),
            ),
            Ok(Registered::NoAttachment | Registered::Alike) => {}
            Err(why) => self.once_as(
                reported,
                &format!("the registered repositories of the drive {drive} are not kept"),
                &format!(
                    "the registered repositories of the drive {drive} of the account {account} are not kept: {why}"
                ),
            ),
        }
    }
}

/// What the message `frame` of the cloud's tells, as [`told_of`] gives it
/// for text; else the words that it is not text.
fn told_in(frame: &Message) -> Result<Told, String> {
    match frame {
        Message::Text(text) => told_of(text.as_str()),
        _ => Err("it is not text".into()),
    }
}

/// What one read of a socket gives: a message, an error, or none at its end.
type Read = Option<Result<Message, WsError>>;

/// Whether `read` is the end of its socket: the cloud's close, an error or
/// no more to read.
fn ends(read: &Read) -> bool {
    matches!(read, None | Some(Err(_) | Ok(Message::Close(_))))
}

/// The next read of `socket`: the one held in `ahead`, which it takes, else
/// the socket's own. It takes and gives the held one with no wait between,
/// so a call that is dropped while it waits loses none.
async fn next(socket: &mut Socket, ahead: &mut Option<Read>) -> Read {
    match ahead.take() {
        Some(read) => read,
        None => socket.next().await,
    }
}

/// The read after a `v2.Drives`, waited for no longer than
/// [`DRIVES_WITHIN`] and no longer than `stop`: none where neither a frame,
/// an error nor the socket's end came in that time. A ping or a pong is no
/// frame of the cloud's messages, so it ends no wait, and it counts as the
/// answer to flume host's own ping, `awaiting`, as any frame does.
async fn after_drives(
    socket: &mut Socket,
    stop: &tokio_util::sync::CancellationToken,
    awaiting: &mut Option<Instant>,
) -> Option<Read> {
    let until = Instant::now() + DRIVES_WITHIN;
    loop {
        let read = tokio::select! {
            biased;
            () = stop.cancelled() => return None,
            read = socket.next() => read,
            () = sleep_until(until) => return None,
        };
        match read {
            Some(Ok(Message::Ping(_) | Message::Pong(_))) => *awaiting = None,
            read => return Some(read),
        }
    }
}

/// Sends each frame of `frames` on `socket`, in order.
async fn send_all(socket: &mut Socket, frames: Vec<String>) -> Result<(), String> {
    for frame in frames {
        send(socket, Message::text(frame)).await?;
    }
    Ok(())
}

/// The account's `v4.Capacity` due on a connection where the cloud spoke
/// version 4, formed from `reading` with the drives `reported` names: its
/// frame, as [`LastListed::due`] gives it, and, where its id is new and it
/// leaves stages out, the line that says so, starting with its time.
fn listed_due(
    talk: &Talk<'_>,
    reported: &Reported,
    reading: Option<&HostCapacity>,
    last: &mut LastListed,
    first: bool,
) -> Option<String> {
    let reading = reading.filter(|_| reported.speaks_four())?;
    let listed = listed(reading, &reported.drives(), &talk.attached.account);
    let (frame, new) = last.due(&listed.capacity, first)?;
    if let Some(words) = listed.left_out.filter(|_| new) {
        (talk.say)(&line(talk.clock, &words));
    }
    Some(frame)
}

/// The host's `v5.Versions` due on a connection: none until the cloud named
/// version 5 in a `v4.Spoken` on it, or while `versions` holds none; else
/// the versions `versions` holds, where the connection has not sent them
/// under their id, `sent`, which then takes their id
/// (each-tool-offers-only-schema-versions-the-cloud-speaks).
fn versions_due(
    reported: &Reported,
    versions: &watch::Receiver<Option<SentVersions>>,
    sent: &mut Option<String>,
) -> Option<String> {
    if !reported.speaks_five() {
        return None;
    }
    let held = versions.borrow().clone()?;
    if sent.as_deref() == Some(held.id.as_str()) {
        return None;
    }
    *sent = Some(held.id);
    Some(held.frame)
}

/// The host's `v9.Kinds` due on a connection: none until the cloud named
/// version 9 in a `v4.Spoken` on it, or while `kinds` holds none; else the
/// kinds that `kinds` holds, whole under a new id, a random UUID of version
/// 4, where they differ from those the connection last sent, `sent`, which
/// then takes them (each-tool-offers-only-schema-versions-the-cloud-speaks).
fn kinds_due(
    reported: &Reported,
    kinds: &watch::Receiver<Option<Value>>,
    sent: &mut Option<Value>,
) -> Option<String> {
    if !reported.speaks_nine() {
        return None;
    }
    let held = kinds.borrow().clone()?;
    if sent.as_ref() == Some(&held) {
        return None;
    }
    let frame = kinds_frame(&uuid::Uuid::new_v4().to_string(), &held);
    *sent = Some(held);
    Some(frame)
}

/// One connection of the account's socket: the drives of the account's
/// `host.toml` read as it opens; the capacity of version 1 the channel
/// holds first, then again at each change of the channel that changes what
/// version 1 carries, until the cloud names version 4 in a `v4.Spoken`; from
/// then on the account's `v4.Capacity` ([`listed_due`]) at that `v4.Spoken`
/// and at each change of it, and no `v1.Capacity`; once the cloud names
/// version 5 in a `v4.Spoken`, the host's versions of `reports`
/// ([`versions_due`]) at that `v4.Spoken`, after the account's
/// `v4.Capacity`, and at each move of them to versions under an id
/// it has not sent; once it names version 9, the host's kinds of `reports`
/// ([`kinds_due`]) at that `v4.Spoken`, after the versions, and at each
/// change of them; once it names version 10, that the host relays
/// terminals and that it takes amendments, at that `v4.Spoken` alone, after
/// the kinds; each frame that a relay of the connection sends; the answer of
/// each amendment that the cloud sent; each frame of the cloud's read, a `v2.Drives` with the read after it ([`after_drives`]), which is
/// kept in its place where it is a `v8.Drives` that reads and is else
/// handled next as any other; and once the cloud has sent a `v2.Drives`,
/// the repositories due ([`Reported::due`]) after each `v2.Drives` or
/// `v8.Drives` and at each change of `repositories`; a ping every [`PING_EVERY`], until it drops, the cloud
/// closes it, or `stop` is cancelled, when it sends a close with `1001` and
/// waits no longer than [`TRY_FOR`] for the cloud's.
async fn connection(
    talk: &Talk<'_>,
    socket: &mut Socket,
    capacity: &mut watch::Receiver<Option<Sent>>,
    reports: &mut HostReports,
    repositories: &mut watch::Receiver<Tells>,
    last: &mut Lasts,
    stop: &tokio_util::sync::CancellationToken,
) -> Closed {
    let attached = talk.attached;
    let HostReports {
        versions,
        kinds,
        relays,
        cores,
    } = reports;
    let mut desk = Desk::new(relays, attached, talk.tasks, talk.say, talk.clock);
    let mut taker = Taker::new(cores, attached, talk.tasks, talk.say, talk.clock);
    // Whether this connection has sent a `v10.Terminals` and the
    // `v10.Amendments` after it.
    let mut told_terminals = false;
    let mut reported = Reported::new();
    talk.named(&mut reported).await;
    let first = capacity.borrow_and_update().clone();
    // The id of the `v1.Capacity` this connection last sent: a reading that
    // keeps it changed only what version 1 does not carry.
    let mut sent_v1: Option<String> = None;
    if let Some(sent) = first {
        if let Err(why) = send(socket, Message::text(sent.frame)).await {
            return Closed::Dropped(why);
        }
        sent_v1 = Some(sent.id);
    }
    // Whether this connection has sent a `v4.Capacity`.
    let mut listed_here = false;
    // The id of the `v5.Versions` this connection last sent.
    let mut sent_v5: Option<String> = None;
    // The kinds this connection last sent in a `v9.Kinds`.
    let mut sent_v9: Option<Value> = None;
    versions.borrow_and_update();
    kinds.borrow_and_update();
    repositories.borrow_and_update();
    let mut pings = tokio::time::interval_at(Instant::now() + PING_EVERY, PING_EVERY);
    pings.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut awaiting: Option<Instant> = None;
    let mut following = true;
    let mut versioning = true;
    let mut holding = true;
    let mut reporting = true;
    // What was read after a `v2.Drives` and is not handled yet.
    let mut ahead: Option<Read> = None;
    loop {
        tokio::select! {
            biased;
            () = stop.cancelled() => {
                let close = CloseFrame {
                    code: CloseCode::Away,
                    reason: "flume host stops".into(),
                };
                let _ = timeout(TRY_FOR, async {
                    let _ = send_all(socket, desk.stop()).await;
                    let _ = socket.close(Some(close)).await;
                    while let Some(Ok(_)) = socket.next().await {}
                })
                .await;
                return Closed::Stopped;
            }
            read = next(socket, &mut ahead) => match read {
                None => return Closed::Dropped("the cloud ended it with no close".into()),
                Some(Err(error)) => return Closed::Dropped(error.to_string()),
                Some(Ok(Message::Close(frame))) => {
                    finish(socket).await;
                    let (code, reason) = frame
                        .map(|frame| (u16::from(frame.code), frame.reason.to_string()))
                        .unwrap_or((1005, String::new()));
                    return match code {
                        1008 => Closed::Refused(format!(
                            "the cloud closed the socket of the account {} with 1008, for a frame it does not take ({reason})",
                            attached.account
                        )),
                        1000 => Closed::Refused(format!(
                            "a newer connection of the host replaced the socket of the account {}",
                            attached.account
                        )),
                        code => Closed::Dropped(format!("the cloud closed it with {code} ({reason})")),
                    };
                }
                Some(Ok(frame @ (Message::Text(_) | Message::Binary(_)))) => {
                    awaiting = None;
                    let mut told = told_in(&frame);
                    if let Ok(Told::Drives(_)) = told {
                        reported.spoke();
                        ahead = after_drives(socket, stop, &mut awaiting).await;
                        if let Some(Some(Ok(after))) = &ahead {
                            let after = told_in(after);
                            if let Ok(Told::DrivesWithStores(_)) = after {
                                told = after;
                                ahead = None;
                            }
                        }
                    }
                    talk.take(&mut reported, &mut desk, &taker, told).await;
                    // Nothing goes on a socket whose end is read: a send
                    // that fails there would hide the end's own meaning.
                    if ahead.as_ref().is_some_and(ends) {
                        continue;
                    }
                    let mut due = reported.due(&repositories.borrow_and_update(), &mut last.told);
                    let reading = capacity.borrow().as_ref().map(|sent| sent.reading.clone());
                    if let Some(frame) =
                        listed_due(talk, &reported, reading.as_ref(), &mut last.listed, !listed_here)
                    {
                        listed_here = true;
                        due.push(frame);
                    }
                    due.extend(versions_due(&reported, versions, &mut sent_v5));
                    due.extend(kinds_due(&reported, kinds, &mut sent_v9));
                    if reported.speaks_ten() && !told_terminals {
                        told_terminals = true;
                        due.push(terminals_frame());
                        due.push(amendments_frame());
                    }
                    if let Err(why) = send_all(socket, due).await {
                        return Closed::Dropped(why);
                    }
                }
                Some(Ok(_)) => awaiting = None,
            },
            moved = repositories.changed(), if reporting => match moved {
                Ok(()) => {
                    let due = reported.due(&repositories.borrow_and_update(), &mut last.told);
                    if let Err(why) = send_all(socket, due).await {
                        return Closed::Dropped(why);
                    }
                }
                Err(_) => reporting = false,
            },
            moved = capacity.changed(), if following => match moved {
                Ok(()) => {
                    let newest = capacity.borrow_and_update().clone();
                    let reading = newest.as_ref().map(|sent| &sent.reading);
                    let frame = if reported.speaks_four() {
                        let frame = listed_due(talk, &reported, reading, &mut last.listed, !listed_here);
                        listed_here |= frame.is_some();
                        frame
                    } else {
                        newest
                            .filter(|sent| sent_v1.as_ref() != Some(&sent.id))
                            .map(|sent| {
                                sent_v1 = Some(sent.id);
                                sent.frame
                            })
                    };
                    if let Some(frame) = frame {
                        if let Err(why) = send(socket, Message::text(frame)).await {
                            return Closed::Dropped(why);
                        }
                    }
                }
                Err(_) => following = false,
            },
            moved = versions.changed(), if versioning => match moved {
                Ok(()) => {
                    versions.borrow_and_update();
                    if let Some(frame) = versions_due(&reported, versions, &mut sent_v5) {
                        if let Err(why) = send(socket, Message::text(frame)).await {
                            return Closed::Dropped(why);
                        }
                    }
                }
                Err(_) => versioning = false,
            },
            moved = kinds.changed(), if holding => match moved {
                Ok(()) => {
                    kinds.borrow_and_update();
                    if let Some(frame) = kinds_due(&reported, kinds, &mut sent_v9) {
                        if let Err(why) = send(socket, Message::text(frame)).await {
                            return Closed::Dropped(why);
                        }
                    }
                }
                Err(_) => holding = false,
            },
            frame = desk.next() => {
                if let Err(why) = send(socket, Message::text(frame)).await {
                    return Closed::Dropped(why);
                }
            }
            frame = taker.next() => {
                if let Err(why) = send(socket, Message::text(frame)).await {
                    return Closed::Dropped(why);
                }
            }
            _ = pings.tick() => {
                if let Err(why) = send(socket, Message::Ping(Default::default())).await {
                    return Closed::Dropped(why);
                }
                awaiting.get_or_insert_with(Instant::now);
            }
            () = sleep_until(awaiting.map_or_else(Instant::now, |ping| ping + PING_EVERY)), if awaiting.is_some() => {
                return Closed::Dropped(format!(
                    "the cloud gave no frame within {} seconds of a ping",
                    PING_EVERY.as_secs()
                ));
            }
        }
    }
}

/// Holds the socket of the account `attached` until the stop token of
/// `tasks` is cancelled or a refusal stops it, carrying the capacity that
/// `capacity` holds: an open at once, then again after each drop or each
/// open that does not reach the cloud, after a pause of the backoff, which
/// begins again once a socket stayed open for [`STAYED_OPEN`]. An upgrade
/// answered 401, an upgrade weir does not give, and a close with `1008` or
/// with `1000` stop it, each said in one line naming the account and why.
/// One line says when the socket drops or its first open does not reach
/// the cloud, and one when it opens again, none for each try between, each
/// through `say` and starting with its time. Each connection reads the
/// cloud's frames, keeps its drives and their registered repositories in
/// the account's `host.toml` through the core's calls of `tasks`, hands
/// each drive's follows to `follows`, and sends the repositories that
/// `repositories` holds once the cloud has spoken version 2, the host's
/// versions of `reports` once it has spoken version 5, and the host's kinds
/// of `reports` once it has spoken version 9. It answers each ask of a relay
/// through the relays of `reports`. It keeps
/// the account's `v4.Capacity` and each drive's repositories last sent,
/// each with its id, across its connections, and `reports` keeps the host's versions and its kinds.
pub async fn hold(
    attached: Attached,
    mut capacity: watch::Receiver<Option<Sent>>,
    mut reports: HostReports,
    mut repositories: watch::Receiver<Tells>,
    follows: Follows,
    tasks: Tasks,
    say: Say,
) -> Ended {
    let clock = Clock::system();
    let stop = tasks.token().clone();
    let mut pauses = backoff();
    let mut gone = false;
    // The account's `v4.Capacity` and each drive's repositories last sent,
    // across its connections.
    let mut last = Lasts::default();
    loop {
        if stop.is_cancelled() {
            return Ended::Stopped;
        }
        let opened = tokio::select! {
            biased;
            () = stop.cancelled() => return Ended::Stopped,
            opened = open(&attached, &clock) => opened,
        };
        match opened {
            Ok(mut socket) => {
                if gone {
                    say(&line(
                        &clock,
                        &format!(
                            "the socket to the cloud of the account {} opened again",
                            attached.account
                        ),
                    ));
                }
                // Each end of the connection but a drop ends the socket,
                // and a drop is said: the socket is gone again.
                let since = Instant::now();
                let talk = Talk {
                    attached: &attached,
                    tasks: &tasks,
                    follows: &follows,
                    say: &say,
                    clock: &clock,
                };
                let closed = connection(
                    &talk,
                    &mut socket,
                    &mut capacity,
                    &mut reports,
                    &mut repositories,
                    &mut last,
                    &stop,
                )
                .await;
                match closed {
                    Closed::Stopped => return Ended::Stopped,
                    Closed::Refused(words) => {
                        let said = line(&clock, &format!("{words}; {STAYS_CLOSED}"));
                        say(&said);
                        return Ended::Refused(said);
                    }
                    Closed::Dropped(why) => {
                        say(&line(
                            &clock,
                            &format!(
                                "the socket to the cloud of the account {} dropped: {why}; it is opened again on a backoff",
                                attached.account
                            ),
                        ));
                        gone = true;
                        if since.elapsed() >= STAYED_OPEN {
                            pauses = backoff();
                        }
                    }
                }
            }
            Err(Unopened::Refused(words)) => {
                let said = line(&clock, &format!("{words}; {STAYS_CLOSED}"));
                say(&said);
                return Ended::Refused(said);
            }
            Err(Unopened::Failed(why)) => {
                if !gone {
                    say(&line(
                        &clock,
                        &format!(
                            "the socket to the cloud of the account {} did not reach the cloud: {why}; it is tried again on a backoff",
                            attached.account
                        ),
                    ));
                    gone = true;
                }
            }
        }
        let pause = pauses.next().unwrap_or(LONGEST_STEP);
        tokio::select! {
            biased;
            () = stop.cancelled() => return Ended::Stopped,
            () = sleep(pause) => {}
        }
    }
}

/// An account's socket as [`carry`] holds it: its scope, its task, and the
/// modification time of its `host.toml` known as flume host's own, the
/// file's when it started or the one its socket's last write left.
struct Holding {
    scope: Tasks,
    socket: tokio::task::JoinHandle<Ended>,
    written: Written,
}

/// The modification time of the file at `path`, none where it is not read.
fn written(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .ok()
}

/// Reads the host's capacity and holds a socket for each account the host
/// is attached to, until the stop token of `tasks` is cancelled: at its
/// start and at each move of `changed`, which moves after each settle, at
/// each commit a store takes and at each event in flume's state folder, it
/// reads the capacity from a core `build` builds, through [`Tasks::core`],
/// and the accounts folder of `accounts`. In the same call of the core as
/// the capacity it reads the host's set, of which and of flume's own
/// version, the one `versions` was given, it forms the host's
/// `v5.Versions` at each reading, into the channel of `versions` that
/// every account's socket follows: under a new id where they differ from
/// those before, keeping their id and moving nothing where they are the
/// same, and none where no tool is left to name
/// ([`HostVersions::read`];
/// flume-hosts-socket-version-5-carries-the-hosts-set-and-tool-versions,
/// flume-reads-the-sets-versions-from-its-managed-layers-set-table,
/// a-tool-reads-its-version-from-the-package-that-installed-it). So a
/// switch of the set that does not start flume host again still reaches
/// the cloud at its next reading. In the same call it reads the kinds of
/// the host's own lock, their packages only where the lock's entries
/// changed, into the channel of the host's kinds that every socket follows
/// ([`HostKinds::read`]). A lock that cannot be read leaves the kinds as
/// they were and is said once while its words stand, and what version 9
/// leaves out is said in one line. For each `host.toml` there it
/// holds one socket, [`hold`], in a scope of its own under the stop token
/// of `tasks`, each carrying the same capacity, versions and kinds,
/// following the same `repositories`, handing each drive's follows to
/// the same `follows` and answering each relay through `relays`. A file that goes stops its socket's scope; a file
/// written again, by its modification time, starts its socket again where a
/// refusal stopped it, and flume host's own write of its drives or their
/// registered repositories, whose time its socket keeps ([`Written`]),
/// starts nothing. Whether a socket ended
/// is read before the files' times, so a time read is never older than its
/// socket's last write. With no folder or no file, no socket runs and
/// nothing reads a key. Each capacity that leaves a stream out is said in
/// one line, and a capacity or a folder that cannot be read is said once
/// while its words stand.
#[allow(clippy::too_many_arguments)]
pub async fn carry(
    build: Build,
    mut versions: HostVersions,
    accounts: Accounts,
    repositories: Arc<Repositories>,
    follows: Follows,
    relays: Relays,
    mut changed: watch::Receiver<u64>,
    tasks: Tasks,
    say: Say,
) {
    let clock = Clock::system();
    let stop = tasks.token().clone();
    let mut capacities = Capacities::new();
    let mut kinds = HostKinds::new();
    let mut held: BTreeMap<PathBuf, Holding> = BTreeMap::new();
    let mut unread: Option<String> = None;
    let mut lock_unread: Option<String> = None;
    let mut following = true;
    loop {
        changed.borrow_and_update();
        let built = build.clone();
        let known = kinds.known();
        let read = crate::resident::core(&tasks, move || {
            built().map(|core| {
                (
                    core.capacity(),
                    core.set_versions(),
                    core.kinds_held(known.as_deref()),
                )
            })
        })
        .await
        .and_then(|read| read);
        let ended: BTreeSet<PathBuf> = held
            .iter()
            .filter(|(_, holding)| holding.socket.is_finished())
            .map(|(path, _)| path.clone())
            .collect();
        let folder = accounts.folder.clone();
        let files = crate::resident::core(&tasks, move || {
            account_files(&folder)
                .map(|paths| {
                    paths
                        .into_iter()
                        .map(|path| {
                            let at = written(&path);
                            (path, at)
                        })
                        .collect::<Vec<_>>()
                })
                .map_err(|error| {
                    format!(
                        "the accounts folder {} cannot be read: {error}",
                        folder.display()
                    )
                })
        })
        .await
        .and_then(|files| files);
        let words = match (&read, &files) {
            (Err(why), _) => Some(format!("the host's capacity could not be read: {why}")),
            (_, Err(why)) => Some(why.clone()),
            _ => None,
        };
        if words != unread {
            if let Some(words) = &words {
                say(&line(&clock, words));
            }
            unread = words;
        }
        if let Ok((capacity, set, locked)) = read {
            versions.read(set.as_ref());
            let refused = match locked {
                Ok(locked) => {
                    let left_out = locked.map(|locked| kinds.read(locked)).unwrap_or_default();
                    if !left_out.is_empty() {
                        say(&line(
                            &clock,
                            &format!(
                                "the kinds sent to the cloud leave out {}",
                                left_out.join("; ")
                            ),
                        ));
                    }
                    None
                }
                Err(why) => Some(format!(
                    "the kinds sent to the cloud stay as they were: {why}"
                )),
            };
            if refused != lock_unread {
                if let Some(words) = &refused {
                    say(&line(&clock, words));
                }
                lock_unread = refused;
            }
            if let Some(left_out) = capacities.read(capacity) {
                if !left_out.is_empty() {
                    say(&line(
                        &clock,
                        &format!(
                            "the capacity sent to the cloud leaves out {}",
                            left_out.join("; ")
                        ),
                    ));
                }
            }
        }
        if let Ok(files) = files {
            let standing: BTreeMap<PathBuf, Option<SystemTime>> = files.into_iter().collect();
            let gone: Vec<PathBuf> = held
                .keys()
                .filter(|path| !standing.contains_key(*path))
                .cloned()
                .collect();
            for path in gone {
                if let Some(holding) = held.remove(&path) {
                    crate::resident::end(&holding.scope).await;
                }
            }
            for (path, at) in standing {
                let due = match held.get(&path) {
                    None => true,
                    Some(holding) => ended.contains(&path) && holding.written.get() != at,
                };
                if due {
                    let scope = tasks.scope();
                    let written = Written::at(at);
                    let attached = Attached {
                        written: written.clone(),
                        stirs: repositories.stirs(),
                        ..Attached::of(&accounts, &path)
                    };
                    let follow = capacities.follow();
                    let reports = HostReports {
                        versions: versions.follow(),
                        kinds: kinds.follow(),
                        relays: relays.clone(),
                        cores: build.clone(),
                    };
                    let given = repositories.follow();
                    let (on, said, handed) = (scope.clone(), say.clone(), follows.clone());
                    let socket = scope
                        .spawn(move |_| hold(attached, follow, reports, given, handed, on, said));
                    held.insert(
                        path,
                        Holding {
                            scope,
                            socket,
                            written,
                        },
                    );
                }
            }
        }
        tokio::select! {
            biased;
            () = stop.cancelled() => break,
            moved = changed.changed(), if following => {
                if moved.is_err() {
                    following = false;
                }
            }
        }
        if !following {
            stop.cancelled().await;
            break;
        }
    }
    for holding in held.into_values() {
        let _ = holding.socket.await;
    }
}
