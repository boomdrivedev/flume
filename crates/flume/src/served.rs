//! flume host's socket. flume host's resident serves status, and a
//! subscription to status, on the socket. Every other surface asks flume
//! host through the client here
//! (flume-host-serves-status-and-its-subscription-on-its-socket,
//! residents-speak-json-lines-over-a-unix-socket).
//!
//! The socket is `host-<key>.sock` in the user's own directory. That
//! directory is `$FLUME_USER_SCRATCH` where it is set, else `flume-<uid>` in
//! `/tmp` resolved. The key is the first 10 hex digits of the SHA-1 of
//! flume's resolved state folder. The merge queue's resident names its own
//! socket the same way. Each line is one JSON object.
//!
//! The client sends `{"hello":"<client>/<version>"}` first; flume's own
//! hello adds its `revision` and `build` ([`crate::version::hello`]), and
//! flume host reads `hello` alone. flume host answers `{"version",
//! "revision", "build", "protocol", "pid", "since"}`: its version is its
//! package's, empty where it has none, and its revision and build are the
//! ones `flume --version` names
//! (`a-tool-reads-its-version-from-the-package-that-installed-it`). Then
//! the client asks one thing. A line that flume host cannot read gets `{"error": <words>}`,
//! and flume host closes the connection. Where a client closes the
//! connection after its hello, it asked nothing. It reached flume host, and
//! flume host says nothing of it.
//!
//! A client waits while flume host is busy. Where its socket would block,
//! the client waits until the socket is ready, at most [`WITHIN`] for each
//! line. It refuses only where that bound passes, and its words name the
//! bound, or where the socket fails.
//!
//! The client asks for status in one of two ways:
//!
//! - `{"ask":"status"}`: flume host answers one `{"document": <answer>}`
//!   line, then closes the connection. The answer is what
//!   `flume --json status` prints.
//! - `{"ask":"subscribe"}`: flume host answers one `document` line at once.
//!   It sends another line each time the answer differs from the last one
//!   sent, until the client closes the connection.
//!
//! flume host answers both from the status that it keeps, in parts: one for
//! each place, one for each repository that a client names, and one for the
//! host ([`crate::kept_status`]). Each change names the parts that it
//! changed: a commit, a settle, a message and a file event in a place's
//! folder their place, and a change heard in the merge queue its repository.
//! flume host reads those again and the host's own part, and no other place
//! but one whose agent the host's part shows started or ended. It reads
//! every part at its start and once a minute
//! (flume-host-answers-status-from-the-status-it-keeps). An age that grew is
//! no difference, so a subscription sends no document for it.
//!
//! An ask can name one `place` by its location, and can ask for each place's
//! `line`. An ask with no `line` can name `repositories` by their folders.
//! The answer gives each repository beside the places, under its
//! `repositories`.
//!
//! `{"ask":"settle","place":<location>}` asks flume host to settle a place.
//! The ask carries `"on_quiet":true` where the agent's own quiet asks for the
//! settle. flume host answers one `{"taken":true}` line and closes the
//! connection. Then flume host settles the place itself. So a settle that a
//! hook asks for is a request to flume host. A terminal that closes the
//! agent's pane ends only the client
//! (a-place-moves-on-as-soon-as-a-settle-reads-that-it-may, nothing-detached,
//! one-resident-per-tool).
//!
//! These asks read and write flume's stores, one store for each drive and
//! flume's store of the host, which belongs to no drive
//! (each-tool-keeps-its-own-store-for-each-drive,
//! reads-go-through-the-resident,
//! a-hosts-own-bookkeeping-stays-apart-from-every-drive). An ask that names
//! `host` in the place of a drive reaches the store of the host, and the
//! `drives` ask never answers it.
//!
//! - `{"ask":"read"}`: flume host brings each store into line. Then it
//!   answers one line and closes the connection:
//!   `{"document": {"stores": [{"store": <id>, "drive": <id>, "places": [...], "controls": [...], "merge_requests": [...], "sync": <sync>}, ...], "closed": [{"store": <id>, "drive": <id>, "why": <words>}, ...], "host": {"store": "flume_host", "sync": <sync>}}}`.
//!   `stores` holds each open store of a drive, in order of its drive's
//!   id, with its live controls in the store's settled order, each with
//!   each host's answer, and its `sync` read at the ask: `{"backend": "none"}`, or `{"backend":
//!   "cloud", "connected", "waiting", "last_error": {"words", "at"} | null,
//!   "token_refusal": <words> | null}`. `closed` holds each store of a
//!   drive that is not open, with why. `host` holds the store of the host
//!   apart from both, with its id and its sync read at the ask
//!   (flume-store-gives-each-open-stores-sync-read-at-the-ask).
//! - `{"ask":"place","drive":<id>,"place":<id>}`: flume host answers
//!   `{"place": <facts>}`, the facts of that one place from the store of that
//!   drive. It answers `{"place": null}` where the store does not hold the
//!   place.
//! - `{"ask":"places","drive":<id>}`: flume host answers `{"places": [...]}`,
//!   every place of that drive's store.
//! - `{"ask":"places-of","drive":<id>,"places":[<id>, ...]}`: flume host
//!   answers `{"places": [...]}`, those of that drive's store that the ids
//!   name, in order of id, and none for an id that it does not hold. It
//!   reads those places alone.
//! - `{"ask":"unanswered","drive":<id>}`: flume host answers
//!   `{"moves": [...]}`, each move of that drive's store with no answer, in
//!   order of its id.
//! - `{"ask":"commit","drive":<id>,"events":[...]}`: flume host commits the
//!   events through that drive's store in one batch. Each event is written
//!   whole as `{"name": "v<N>.<Name>", "args": {...}}`. An event can be of
//!   any version that the schema of flume's store holds, version 2's
//!   `StageEnded` among them. flume host answers `{"committed": <n>}`, the
//!   number of events that the store took. It answers `{"error": <words>}`
//!   where the store refuses them or is not open
//!   (each-command-of-flume-asks-flume-host). An event of a place is refused
//!   too, but for a member's move, since the place's queue alone decides it
//!   (flume-host-decides-each-places-events-in-turn).
//! - `{"ask":"drives"}`: flume host answers `{"drives": [<id>, ...]}`, each
//!   drive whose store is open, in order of its id, never `host`.
//! - `{"ask":"deliveries","drive":<id>,"after":<n>}`: flume host answers
//!   `{"deliveries": [{"number": <n>, "writer": <client id>, "name":
//!   "v4.<Name>", "args": {...}}, ...],
//!   "settled": <n>}`, a delivery's four events, `v4.Delivery`,
//!   `v4.Handover`, `v4.Confirmation` and `v4.Known`, that its own copy of
//!   that drive's store committed after the number, each with its number, read
//!   from the open store, and the number up to which that order is settled.
//!   An event past it waits for the cloud, and its number can still rise
//!   (a-reader-keeps-its-own-position).
//! - `{"ask":"launches","drive":<id>,"after":<n>}`: flume host answers
//!   `{"launches": [{"number": <n>, "name": "v<N>.<Name>", "args": {...}}, ...]}`,
//!   each `PlaceLaunched` and `PlaceEnded` of every writer that the store's
//!   settled order holds after the number, each with its number there,
//!   read from the open store (a-reader-keeps-its-own-position).
//! - `{"ask":"claims","op":"claim"|"read"|"answered"|"release",...}`: one
//!   call of the claims of the hand-overs in flight, which flume host holds
//!   in its memory alone. `claim` takes `"claims": [...]` and answers
//!   `{"claims": [...]}`, those taken; `read` answers every claim that
//!   stands; `answered` and `release` take `"which": [{"key", "recipient",
//!   "at"}, ...]` and answer `{"taken": true}`
//!   (flume-host-holds-the-claims-of-hand-overs-in-flight).
//!
//! `{"ask":"submitter","act":"claim"|"submit"|"take"|"release","place":<location>,"retried":<bool>,"lines":<bool>}`
//! asks flume host for one act of a place's submitter: the claim of the
//! place's worktree in the merge queue for flume host's socket, its
//! submission, a caller's retry with `"retried":true`, the take of a base
//! place's base, or the release of the claim. flume host makes the act in
//! its own engine, on the bounded blocking pool, with the checks that the
//! core makes for it. Then it answers one `{"taken":true}` line, or one
//! `{"error": <words>}` line where it could not make it, and closes the
//! connection. So the merge queue takes a place's work only from flume
//! host, whatever process asks for it
//! (a-worktree-names-its-one-submitter). An act can take longer than a
//! client's bound for a line, since a submit waits its turn in the merge
//! queue. So where the ask carries `"lines":true`, flume host sends one
//! `{"waiting": <words>}` line each [`LINE_EVERY`] until it answers, whose
//! words name the act, its place and how long since the ask. The client
//! bounds each line, and never the whole answer. A client that leaves stops
//! nothing: flume host makes the act to its end
//! (no-wait-on-another-tool-holds-a-resident-past-its-bounds,
//! a-client-waits-on-a-busy-flume-host). A connection that closes before
//! its hello, as the merge queue's check of which process serves the
//! socket does, asked nothing, and flume host says nothing of it.
//!
//! `{"ask":"command","id":<uuid>,"args":[...],"env":{...},"folder":<path>,"files":{...}}`
//! asks flume host to run one command of flume's for the process that asks
//! ([`crate::commands::asked`]): the words after the program's name, the
//! variables that a command reads of its caller, the folder it runs in, and
//! the text of each file that only that process can open. flume host runs
//! the command over its own engine and stores, and sends a `waiting` line
//! each [`LINE_EVERY`] until it ends. Then it sends what the command says,
//! `{"out": <line>}` for each line of its output and `{"err": <line>}` for
//! each of its error stream, and at last `{"exit": <code>}`, or one
//! `{"error": <words>}` line where it ran none, and closes the connection.
//! A client that leaves stops nothing but a `flume wait`. flume host runs
//! one `id` once while it runs, and an ask of an id that it was asked gets
//! the first ask's answer, so a client that got no answer asks again with
//! the same id. The environment holds an agent's secret, so no line of
//! flume host's and no refusal shows an ask, and a client sends one only to
//! a flume host of protocol 5 or later
//! (each-command-of-flume-asks-flume-host).
//!
//! `{"ask":"left","place":<path>}` says that a hook or a run's wrapper left
//! a message in the place's folder ([`crate::messages`]). flume host answers
//! `{"taken":true}` at once, closes the connection and takes the place's
//! messages in. It takes them in too before a settle that a client asks for,
//! and before it answers a `status` or a `subscribe`, those of the place
//! asked for or of every place.
//!
//! `{"ask":"registered"}` gives `{"registered":[...]}`, the id of each place
//! that flume's store of the host holds, or of the one at the `path` that
//! the ask names, `{"ask":"records-of","place":<id>}`
//! gives `{"records":[...]}`, that store's events of one place, each
//! `{"name","args"}`, `{"ask":"own-records","after":<n>}` gives
//! `{"records":[...]}`, that store's events of no place that are numbered
//! past the number, each `{"number","name","args"}`, and
//! `{"ask":"events-of","drive":...,"place":<id>}` gives `{"events":[...]}`, those of the drive's store. A process that
//! relays a place's terminal or opens the person's windows builds the
//! place's state from them. No ask writes to the store of the host's
//! records, since flume host alone does.
//!
//! flume host reads `place`, `places`, `places-of`, `unanswered`,
//! `deliveries` and `launches` from the open store, with no run of the lead.
//! The lead is the task that brings flume's stores into line. An ask of one
//! drive's store must name its drive, and flume host does not read a line
//! that names none. Where the drive's store is not
//! open, flume host opens it if flume host serves the drive. Otherwise it
//! answers an `error` that names the drive
//! (flume-host-serves-each-drive-an-attachment-or-a-held-place-names).
//!
//! `{"ask":"repositories","drives":{<drive id>:[<owner>/<name>, ...]}}`
//! gives the repositories of each drive that the client links. The ask is
//! whole: it replaces what an earlier ask gave, for every drive. flume host
//! keeps the repositories ([`crate::host::repositories`]). It answers one
//! `{"taken":true}` line, or one `{"error": <words>}` line that names each
//! drive and name that does not read. Then it closes the connection. Next,
//! flume host's socket to the cloud of each account sends each drive its
//! repositories, for each drive that the account's `host.toml` names
//! (a-connected-host-registers-the-repositories-its-configuration-gives-each-drive).

use crate::commands::asked::{Answers, CommandAsk, Said};
use crate::commands::Outcome;
use crate::git::ChildCall;
use crate::host::repositories::Repositories;
use crate::kept_status::{self, Changes, Keeper, Named, Reads, Stamp};
use crate::line::{Bounds, Lines, Until};
use crate::resident::LeadAsk;
use crate::resident::{Say, GATHER};
use flume_core::{Answer, Engine, PartsAsked, StatusParts};
use flume_seams::{
    CommittedDeliveries, DriveStore, DriveStores, Event, HostRecords, NotMade, PlaceFacts, PlaceId,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::watch;
use tokio::time::{sleep, timeout, Instant};
use tokio_util::sync::CancellationToken;
use weir_bounded::{Halt, GRACE};
use weir_resident::tasks::Tasks;

/// The variable that names the user's own directory, where flume host's
/// socket is. The tests and a host set it.
pub const USER_SCRATCH: &str = "FLUME_USER_SCRATCH";

/// The version of the lines that flume host speaks. An ask that a version
/// gains, or a field that an answer gains, leaves it as it is, since a
/// client that knows neither reads what it read
/// (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
/// From version 5 flume host runs a command that a client asks for. A
/// command's ask holds an agent's secret, and a flume host that cannot read
/// a line says the line in its log, so a client reads the version before it
/// sends one ([`COMMANDS`]).
pub const PROTOCOL: u32 = 5;

/// The first version of the lines in which flume host takes a `command`
/// ask.
const COMMANDS: u32 = 5;

/// How long each side waits for the other's hello or ask. A client also
/// waits this long for its answer, and for flume host to take each line
/// that the client sends. flume host puts no bound on how long a subscription
/// stays with nothing to send.
pub const WITHIN: Duration = Duration::from_secs(60);

/// How often flume host sends its client a `waiting` line while it makes a
/// submitter's act: the pace of the merge queue's resident's own lines while
/// it makes a change
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
pub const LINE_EVERY: Duration = Duration::from_secs(10);

/// flume host as the words of its client's refusals name it.
const PEER: &str = "flume host";

/// The words that begin flume host's refusal of a line that it cannot read.
/// A client knows by them an older flume host that has no such ask
/// ([`unknown`]), so they stay as they are.
const UNREAD: &str = "flume host cannot read the line";

/// The words that begin a client's refusal where flume host refused its ask.
const REFUSED: &str = "flume host refused the ask";

/// What a client asks after its hello.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "ask", rename_all = "kebab-case")]
pub enum Ask {
    /// One answer, then the connection closes.
    Status(Asked),
    /// An answer at once and one at each change, until the client closes.
    Subscribe(Asked),
    /// One `taken` line, then the connection closes and flume host
    /// settles the place.
    Settle(Settling),
    /// flume host brings flume's stores into line and answers their one
    /// document. Then the connection closes.
    Read,
    /// The facts of one place, by its id, from the store of the drive alone.
    /// flume host reads them with no run of the lead. Then the connection closes.
    Place { drive: String, place: String },
    /// Every place of the store of the drive, read with no run of the lead.
    /// Then the connection closes.
    Places { drive: String },
    /// Those places of the store of the drive that the ids `places` name,
    /// read alone, with no run of the lead. Then the connection closes.
    PlacesOf {
        drive: String,
        places: BTreeSet<String>,
    },
    /// Each move of the store of the drive with no answer, read with no run
    /// of the lead. Then the connection closes.
    Unanswered { drive: String },
    /// flume host commits the events through the store of the drive in one
    /// batch, and answers how many the store took. Then the connection closes.
    Commit { drive: String, events: Vec<Event> },
    /// Each drive whose store is open, then the connection closes.
    Drives,
    /// The id of each place that flume's store of the host holds, or of the
    /// one at `path`. Then the connection closes.
    Registered {
        /// The path of the one place asked of, none for every place.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        path: Option<String>,
    },
    /// The events of the place whose id is `place` in flume's store of the
    /// host, in the store's order. Then the connection closes.
    RecordsOf { place: String },
    /// The events of flume's store of the host that are of no place and are
    /// numbered past `after`, each with its number, in the store's order.
    /// Then the connection closes.
    OwnRecords { after: u64 },
    /// The events of the place whose id is `place` in the store of the drive
    /// that its state is built from, in the store's order. Then the
    /// connection closes.
    EventsOf { drive: String, place: String },
    /// A message was left in the folder of `place`. One `taken` line, then
    /// the connection closes and flume host takes the place's messages in
    /// ([`crate::messages`]).
    Left { place: String },
    /// The delivery events of the store of the drive after the number
    /// `after`, read from the open store. Then the connection closes.
    Deliveries { drive: String, after: u64 },
    /// The launch and end events of the store of the drive after the
    /// number `after`, read from the open store. Then the connection
    /// closes.
    Launches { drive: String, after: u64 },
    /// One call of the claims of the hand-overs in flight that flume host
    /// holds. Then the connection closes.
    Claims(ClaimsAsk),
    /// The repositories of each drive that a client links, by the drive's id.
    /// flume host keeps them whole, in place of the earlier ones. It answers one
    /// `taken` line, then the connection closes.
    Repositories {
        drives: BTreeMap<String, Vec<String>>,
    },
    /// One act of a place's submitter, which flume host makes in its own
    /// engine and answers once it is made, one `taken` line or one `error`
    /// line. Where `lines` is true, flume host sends a `waiting` line each
    /// [`LINE_EVERY`] until then. Then the connection closes
    /// (a-worktree-names-its-one-submitter).
    Submitter {
        #[serde(flatten)]
        act: flume_seams::SubmitterAct,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        lines: bool,
    },
    /// One command of flume's, which flume host runs in its own engine for
    /// the process that asks. It sends `waiting` lines until the command
    /// ends, then its `out` and `err` lines and its `exit`, or one `error`
    /// line. Then the connection closes
    /// (each-command-of-flume-asks-flume-host).
    Command(CommandAsk),
}

/// A call of the claims seam that a client asks flume host for, by its
/// `op`: a claim of each of `claims`, a read of every claim that stands,
/// the claims `which` names marked answered, or let go of
/// (flume-host-holds-the-claims-of-hand-overs-in-flight).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "kebab-case")]
pub enum ClaimsAsk {
    Claim { claims: Vec<flume_seams::Claim> },
    Read,
    Answered { which: Vec<flume_seams::Claimed> },
    Release { which: Vec<flume_seams::Claimed> },
}

/// The place that a client asks flume host to settle, by its location.
/// `on_quiet` says whether the agent's own quiet asks for the settle. If it
/// does, flume host first reads the agent until the agent is quiet
/// (a-place-moves-on-as-soon-as-a-settle-reads-that-it-may).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settling {
    pub place: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub on_quiet: bool,
}

/// The longest time that flume host, or `flume settle --on-quiet`, reads a
/// place's agent until the agent is quiet. The settle that the agent's
/// quiet asks for comes after that read
/// (a-place-moves-on-as-soon-as-a-settle-reads-that-it-may).
pub const ON_QUIET_WITHIN: Duration = Duration::from_secs(60);

/// How often flume host reads the agent while it waits for its quiet.
pub const QUIET_EVERY: Duration = Duration::from_secs(1);

/// The status that a client asks for. `place` names one place by its
/// location, and none asks for every place. `line` asks for each place's
/// line alone. `repositories` names repositories by their folders, and
/// flume host reads each beside the places. An ask for lines names no
/// repository.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Asked {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub line: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repositories: Vec<String>,
}

/// The socket that flume host answers on, for the process whose environment
/// `var` reads, or the words that say why there is none.
pub fn socket_from(var: impl Fn(&str) -> Option<OsString>) -> Result<PathBuf, String> {
    let state = match var("XDG_STATE_HOME").filter(|dir| !dir.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(var("HOME").ok_or("HOME is not set")?)
            .join(".local")
            .join("state"),
    }
    .join("flume");
    socket_in(&state, &var)
}

/// The socket of the flume host whose state folder is `state`. The socket is
/// in the user's own directory, as `var` names it.
fn socket_in(state: &Path, var: &impl Fn(&str) -> Option<OsString>) -> Result<PathBuf, String> {
    let state = state.canonicalize().map_err(|error| {
        format!(
            "flume's state folder {} is not there ({error}): flume host has never run as this user",
            state.display()
        )
    })?;
    Ok(user_dir(var)?.join(format!("host-{}.sock", key(&state))))
}

/// The socket of this process's own flume host.
pub fn socket() -> Result<PathBuf, String> {
    socket_from(|name| std::env::var_os(name))
}

/// The user's own directory: `$FLUME_USER_SCRATCH`, else `flume-<uid>` in
/// `/tmp` resolved.
fn user_dir(var: &impl Fn(&str) -> Option<OsString>) -> Result<PathBuf, String> {
    match var(USER_SCRATCH).filter(|dir| !dir.is_empty()) {
        Some(dir) => Ok(PathBuf::from(dir)),
        None => {
            let tmp = Path::new("/tmp")
                .canonicalize()
                .map_err(|error| format!("resolving /tmp: {error}"))?;
            // SAFETY: geteuid reads the process's effective user and
            // cannot fail.
            Ok(tmp.join(format!("flume-{}", unsafe { libc::geteuid() })))
        }
    }
}

/// The key that names a folder's socket: the first 10 hex digits of the
/// SHA-1 of the bytes of the folder's path. The merge queue's resident keys
/// its own socket the same way.
fn key(folder: &Path) -> String {
    use sha1::{Digest, Sha1};
    use std::os::unix::ffi::OsStrExt as _;
    Sha1::digest(folder.as_os_str().as_bytes())
        .iter()
        .take(5)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// The words a client gives where no flume host answers on `socket`.
fn unanswered(socket: &Path, error: impl std::fmt::Display) -> String {
    format!(
        "flume host answers on no socket at {} ({error}); the host's service manager runs flume host",
        socket.display()
    )
}

/// Asks the flume host on `socket` for the status that `asked` names. It
/// gives the answer's JSON as `flume --json status` prints it, or the words
/// that say why no answer came. It builds no core and starts no process.
pub fn status_at(socket: &Path, asked: &Asked) -> Result<String, String> {
    let answer = ask_at(socket, Some(&Ask::Status(asked.clone())))?;
    answer
        .get("document")
        .map(Value::to_string)
        .ok_or_else(|| format!("flume host gave no document: {answer}"))
}

/// Asks the flume host on `socket` to read flume's stores. It gives the JSON
/// of their document, with each store's id, drive and places, or the words
/// that say why no document came. It builds no core and opens no store
/// (reads-go-through-the-resident).
pub fn store_at(socket: &Path) -> Result<String, String> {
    let answer = ask_at(socket, Some(&Ask::Read))?;
    answer
        .get("document")
        .map(Value::to_string)
        .ok_or_else(|| format!("flume host gave no document: {answer}"))
}

/// flume's stores, as this host's flume host reads them.
pub fn store() -> Result<String, String> {
    socket().and_then(|socket| store_at(&socket))
}

/// The socket of the flume host whose state folder is `state`. The socket is
/// in the user's own directory, as this process's environment names it.
pub fn socket_of(state: &Path) -> Result<PathBuf, String> {
    socket_in(state, &|name: &str| std::env::var_os(name))
}

/// The drive store seam over flume host's socket. Every process of flume's
/// except flume host reaches flume's store of a drive, `flume_<drive>`,
/// through it. A `places` ask reads every place of the store, a `places-of`
/// ask those of some ids, a `place` ask one place, and an `unanswered` ask
/// the moves with no answer. None of them runs the lead. A `commit` ask
/// commits events. Each ask names the drive
/// (reads-go-through-the-resident, each-command-of-flume-asks-flume-host).
/// A store's live controls are read through flume host's `read` ask, in
/// the stores' document. A store's sync is read there too, and no store of
/// this seam gives it.
pub struct SocketDrive {
    socket: Result<PathBuf, String>,
    id: String,
    drive: String,
}

impl SocketDrive {
    /// The store of the drive `drive`, through the flume host on `socket`. Where
    /// there is no socket, `socket` holds the words that say why, and each read
    /// and commit answers with those words.
    pub fn new(socket: Result<PathBuf, String>, drive: &str) -> SocketDrive {
        SocketDrive {
            socket,
            id: flume_core::drive::store_id_of(drive),
            drive: drive.to_string(),
        }
    }

    fn ask(&self, ask: &Ask) -> Result<Value, String> {
        ask_at(self.socket.as_ref().map_err(Clone::clone)?, Some(ask))
    }

    /// What the open store of the drive gives as `part` in the stores'
    /// document, from flume host's `read`: `named` names it in the words of a
    /// refusal. Or why the store is not open.
    fn of_document<T: serde::de::DeserializeOwned>(
        &self,
        part: &str,
        named: &str,
    ) -> Result<T, String> {
        let answer = self.ask(&Ask::Read)?;
        let document = answer
            .get("document")
            .ok_or_else(|| format!("flume host gave no document: {answer}"))?;
        let of_drive = |stores: &str| {
            document
                .get(stores)
                .and_then(Value::as_array)
                .and_then(|stores| {
                    stores
                        .iter()
                        .find(|store| store["drive"].as_str() == Some(self.drive.as_str()))
                })
        };
        if let Some(store) = of_drive("stores") {
            return serde_json::from_value(store[part].clone()).map_err(|error| {
                format!(
                    "flume host's {named} of {}, {}, are not flume's: {error}",
                    self.id, store[part]
                )
            });
        }
        let why = of_drive("closed")
            .and_then(|closed| closed["why"].as_str())
            .unwrap_or("flume host serves no such drive");
        Err(format!(
            "flume's store {} of the drive {} is not open: {why}",
            self.id, self.drive
        ))
    }

    /// The answer to `ask`, whose name on the wire is `name`; none where
    /// flume host is of an older version and does not know the ask. Any
    /// other refusal is given as it is.
    fn ask_if_known(&self, ask: &Ask, name: &str) -> Result<Option<Value>, String> {
        match self.ask(ask) {
            Ok(answer) => Ok(Some(answer)),
            Err(words) if unknown(&words, name) => Ok(None),
            Err(words) => Err(words),
        }
    }
}

/// Whether `words`, a client's refusal, say that flume host does not know
/// the ask `name`: that it could not read the line, for a name that is none
/// of its asks.
fn unknown(words: &str, name: &str) -> bool {
    words.starts_with(&format!("{REFUSED}: {UNREAD} "))
        && words.contains(&format!("unknown variant `{name}`"))
}

/// The places that a line of flume host's holds under `places`.
fn places_in(answer: &Value) -> Result<Vec<PlaceFacts>, String> {
    serde_json::from_value(answer["places"].clone())
        .map_err(|error| format!("flume host's places, {answer}, are not flume's: {error}"))
}

/// The stores of the host's drives over flume host's socket. Each store is a
/// [`SocketDrive`] of its drive, and flume's store of the host is the
/// [`SocketDrive`] of `host`, whose asks name `"drive": "host"`. A `drives`
/// ask gives the drives whose stores flume host holds open, never `host`
/// (reads-go-through-the-resident,
/// a-hosts-own-bookkeeping-stays-apart-from-every-drive).
pub struct SocketDrives {
    socket: Result<PathBuf, String>,
    /// Each store given, by its drive, so each call gives the same one.
    stores: Mutex<BTreeMap<String, Arc<SocketDrive>>>,
}

impl SocketDrives {
    /// The stores of the flume host on `socket`. Where there is no socket,
    /// `socket` holds the words that say why, and each read and commit answers
    /// with those words.
    pub fn new(socket: Result<PathBuf, String>) -> SocketDrives {
        SocketDrives {
            socket,
            stores: Mutex::default(),
        }
    }
}

impl DriveStores for SocketDrives {
    fn store(&self, drive: &str) -> Arc<dyn DriveStore> {
        self.stores
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .entry(drive.to_string())
            .or_insert_with(|| Arc::new(SocketDrive::new(self.socket.clone(), drive)))
            .clone()
    }

    /// flume's store of the host, read through flume host's socket.
    fn host_records(&self) -> Arc<dyn HostRecords> {
        Arc::new(SocketRecords {
            socket: self.socket.clone(),
        })
    }

    fn drives(&self) -> Result<Vec<String>, String> {
        let socket = self.socket.as_ref().map_err(Clone::clone)?;
        let answer = ask_at(socket, Some(&Ask::Drives))?;
        serde_json::from_value(answer["drives"].clone())
            .map_err(|error| format!("flume host's drives, {answer}, are not flume's: {error}"))
    }
}

/// The computer's own records over flume host's socket: read alone, since
/// flume host alone writes them
/// (a-hosts-own-bookkeeping-stays-apart-from-every-drive). Where no flume
/// host answers, each read is refused with the words that say why.
struct SocketRecords {
    socket: Result<PathBuf, String>,
}

impl SocketRecords {
    /// What flume host's answer to `ask` holds under `part`.
    fn read(&self, ask: &Ask, part: &str) -> Result<Vec<Value>, String> {
        let mut answer = ask_at(self.socket.as_ref().map_err(Clone::clone)?, Some(ask))?;
        match answer.get_mut(part).map(Value::take) {
            Some(Value::Array(lines)) => Ok(lines),
            _ => Err(format!("flume host's answer holds no {part}")),
        }
    }
}

impl SocketRecords {
    /// The id of each place that flume host holds, or of the one at `path`.
    fn ids(&self, path: Option<String>) -> Result<Vec<String>, String> {
        self.read(&Ask::Registered { path }, "registered")?
            .into_iter()
            .map(|id| match id {
                Value::String(id) => Ok(id),
                _ => Err("flume host gave a place's id that is no text".into()),
            })
            .collect()
    }
}

/// The event of flume's store of the host that `line` holds.
fn record_in(mut line: Value) -> Result<flume_events::host::Event, String> {
    let args = line["args"].take();
    let name = line["name"].as_str().unwrap_or_default();
    flume_events::host::Event::read(name, args).map_err(|refused| refused.to_string())
}

impl HostRecords for SocketRecords {
    fn registered(&self) -> Result<Vec<String>, String> {
        self.ids(None)
    }

    fn registered_at(&self, path: &str) -> Result<Option<String>, String> {
        Ok(self.ids(Some(path.to_string()))?.pop())
    }

    fn records_of(&self, place: &str) -> Result<Vec<flume_events::host::Event>, String> {
        let ask = Ask::RecordsOf {
            place: place.to_string(),
        };
        self.read(&ask, "records")?
            .into_iter()
            .map(|line| {
                record_in(line).map_err(|refused| {
                    format!("flume host's record of the place {place} does not read: {refused}")
                })
            })
            .collect()
    }

    fn own_records(&self, after: u64) -> Result<Vec<(u64, flume_events::host::Event)>, String> {
        self.read(&Ask::OwnRecords { after }, "records")?
            .into_iter()
            .map(|line| {
                let number = line["number"]
                    .as_u64()
                    .ok_or("flume host gave a record of its own store with no number")?;
                let record = record_in(line).map_err(|refused| {
                    format!(
                        "flume host's record {number} of its own store does not read: {refused}"
                    )
                })?;
                Ok((number, record))
            })
            .collect()
    }

    fn record(&self, _: &[flume_events::host::Event]) -> Result<(), String> {
        Err("flume host alone writes this computer's own store, and takes no record over its socket".into())
    }
}

impl DriveStore for SocketDrive {
    fn id(&self) -> &str {
        &self.id
    }

    /// The events of the place `place`, which flume host reads from its open
    /// store.
    fn events_of(&self, place: &str) -> Result<Vec<Event>, String> {
        let mut answer = self.ask(&Ask::EventsOf {
            drive: self.drive.clone(),
            place: place.to_string(),
        })?;
        serde_json::from_value(answer["events"].take()).map_err(|error| {
            format!("flume host's events of the place {place} are not flume's: {error}")
        })
    }

    fn places(&self) -> Result<Vec<PlaceFacts>, String> {
        places_in(&self.ask(&Ask::Places {
            drive: self.drive.clone(),
        })?)
    }

    /// The places that `ids` name, which flume host reads alone. An older
    /// flume host that does not know the ask is asked for every place, and
    /// those that `ids` name are taken from its answer.
    fn places_of(&self, ids: &BTreeSet<String>) -> Result<Vec<PlaceFacts>, String> {
        let ask = Ask::PlacesOf {
            drive: self.drive.clone(),
            places: ids.clone(),
        };
        if let Some(answer) = self.ask_if_known(&ask, "places-of")? {
            return places_in(&answer);
        }
        let mut places = self.places()?;
        places.retain(|place| ids.contains(&place.id));
        Ok(places)
    }

    fn place(&self, id: &str) -> Result<Option<PlaceFacts>, String> {
        let answer = self.ask(&Ask::Place {
            drive: self.drive.clone(),
            place: id.to_string(),
        })?;
        let place = answer
            .get("place")
            .ok_or_else(|| format!("flume host gave no place: {answer}"))?;
        serde_json::from_value(place.clone())
            .map_err(|error| format!("flume host's place, {place}, is not flume's: {error}"))
    }

    /// Each move with no answer, which flume host reads alone. An older
    /// flume host that does not know the ask is asked for every place, and
    /// the moves are taken from its answer.
    fn unanswered(&self) -> Result<Vec<flume_seams::MoveFacts>, String> {
        let ask = Ask::Unanswered {
            drive: self.drive.clone(),
        };
        if let Some(answer) = self.ask_if_known(&ask, "unanswered")? {
            return serde_json::from_value(answer["moves"].clone()).map_err(|error| {
                format!("flume host's moves, {answer}, are not flume's: {error}")
            });
        }
        Ok(flume_seams::unanswered_of(&self.places()?))
    }

    /// The store's live controls with their answers, from flume host's
    /// `read` of the stores' document: the open store of the drive's
    /// `controls`, or why the store is not open.
    fn controls(&self) -> Result<Vec<flume_seams::ControlFacts>, String> {
        self.of_document("controls", "live controls")
    }

    /// The store's requests to merge with their statuses, as
    /// `controls` reads the live controls: the open store of the drive's
    /// `merge_requests`.
    fn merge_requests(&self) -> Result<Vec<flume_seams::MergeRequestFacts>, String> {
        self.of_document("merge_requests", "requests to merge")
    }

    /// The store's delivery events after `after`, from flume host's open
    /// store of the drive, each written `{"number", "name", "args"}` and
    /// read back through weir-delivery's JSON.
    /// flume host alone decides a drive's offers, so a command asks it for
    /// none: the socket's client refuses them, naming the store
    /// (a-launch-is-offered-only-to-hosts-that-can-take-it).
    fn offers(&self) -> Result<Vec<flume_seams::OfferFacts>, String> {
        Err(format!(
            "the store {} gives no offers through flume host's socket: flume host alone reads a drive's offers",
            self.id
        ))
    }

    fn deliveries(&self, after: u64) -> Result<CommittedDeliveries, String> {
        let answer = self.ask(&Ask::Deliveries {
            drive: self.drive.clone(),
            after,
        })?;
        let deliveries = answer
            .get("deliveries")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("flume host gave no deliveries: {answer}"))?;
        let events = deliveries
            .iter()
            .map(numbered_of)
            .collect::<Result<_, _>>()?;
        let settled = answer.get("settled").and_then(Value::as_u64);
        let settled =
            settled.ok_or_else(|| format!("flume host gave no settled number: {answer}"))?;
        Ok(CommittedDeliveries { events, settled })
    }

    /// The store's launch and end events after `after`, from flume host's
    /// open store of the drive, each written `{"number", "name", "args"}`
    /// and read back as flume's event.
    fn launches(&self, after: u64) -> Result<Vec<flume_seams::NumberedEvent>, String> {
        let answer = self.ask(&Ask::Launches {
            drive: self.drive.clone(),
            after,
        })?;
        let launches = answer
            .get("launches")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("flume host gave no launches: {answer}"))?;
        launches.iter().map(event_of).collect()
    }

    fn commit(&self, events: &[Event]) -> Result<u64, String> {
        let answer = self.ask(&Ask::Commit {
            drive: self.drive.clone(),
            events: events.to_vec(),
        })?;
        answer
            .get("committed")
            .and_then(Value::as_u64)
            .ok_or_else(|| format!("flume host gave no count of the events it took: {answer}"))
    }

    /// No command builds its core to read a store's sync: flume host's
    /// `read` ask gives each open store's sync in the stores' document.
    fn sync(&self) -> Result<flume_seams::StoreSync, String> {
        Err(format!(
            "flume's store {} gives its sync through flume host's read ask, as `flume store` prints it",
            self.id
        ))
    }
}

/// Commits the `events` of a `commit` ask, or answers why not: each event of
/// a place is its queue's to write, but for a member's move, which no queue
/// decides (flume-host-decides-each-places-events-in-turn).
async fn committing<S: Drives>(reads: &S, drive: &str, events: Vec<Event>) -> Result<u64, String> {
    let queued = events.iter().find_map(|event| match event {
        Event::MoveMade(_) => None,
        _ => event.place().map(|place| (event.name(), place)),
    });
    if let Some((name, place)) = queued {
        return Err(format!(
            "{name} is not committed: the queue of the place {place} alone writes its events"
        ));
    }
    reads.commit(drive, events).await
}

/// A delivery event as flume host's socket writes it:
/// `{"number": <n>, "name": "v4.<Name>", "args": {...}}`, its arguments as
/// weir-delivery's JSON spells them
/// (weir-delivery-alone-spells-a-deliverys-records).
pub fn numbered_line(numbered: &weir_delivery::Numbered) -> Value {
    let args: Value =
        serde_json::from_str(&weir_delivery::json::write(&numbered.event)).unwrap_or(Value::Null);
    json!({
        "number": numbered.number.get(),
        "writer": numbered.writer,
        "name": format!("v{}.{}", flume_seams::DELIVERIES, numbered.event.name()),
        "args": args,
    })
}

/// The delivery event that a line of flume host's `deliveries` answer
/// holds, or why it is not one.
fn numbered_of(line: &Value) -> Result<weir_delivery::Numbered, String> {
    let number = line
        .get("number")
        .and_then(Value::as_u64)
        .and_then(|number| weir_delivery::Number::new(number).ok())
        .ok_or_else(|| format!("flume host gave a delivery event with no number: {line}"))?;
    let writer = line
        .get("writer")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("flume host gave a delivery event with no writer: {line}"))?;
    let args = line
        .get("args")
        .ok_or_else(|| format!("flume host gave a delivery event with no args: {line}"))?;
    let event = weir_delivery::json::read(&args.to_string())
        .map_err(|refused| format!("flume host gave a delivery event weir refuses, {refused}"))?;
    Ok(weir_delivery::Numbered {
        number,
        writer: writer.to_string(),
        event,
    })
}

/// An event of flume's store with its number, as flume host's socket writes
/// it: `{"number": <n>, "name": "v<N>.<Name>", "args": {...}}`.
pub fn event_line(numbered: &flume_seams::NumberedEvent) -> Value {
    json!({
        "number": numbered.number,
        "name": numbered.event.name(),
        "args": numbered.event.args(),
    })
}

/// The event of flume's store that a line of flume host's `launches` answer
/// holds, with its number, or why it is not one.
fn event_of(line: &Value) -> Result<flume_seams::NumberedEvent, String> {
    let number = line
        .get("number")
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("flume host gave an event with no number: {line}"))?;
    let name = line
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("flume host gave an event with no name: {line}"))?;
    let args = line
        .get("args")
        .ok_or_else(|| format!("flume host gave an event with no args: {line}"))?;
    let event = Event::read(name, args.clone())
        .map_err(|refused| format!("flume host gave an event flume's store refuses, {refused}"))?;
    Ok(flume_seams::NumberedEvent { number, event })
}

/// The claims seam over flume host's socket: each call asks flume host,
/// which holds every claim in its memory
/// (flume-host-holds-the-claims-of-hand-overs-in-flight,
/// each-command-of-flume-asks-flume-host).
pub struct SocketClaims {
    socket: Result<PathBuf, String>,
}

impl SocketClaims {
    /// The claims of the flume host on `socket`. Where there is no socket,
    /// `socket` holds the words that say why, and each call answers with
    /// those words.
    pub fn new(socket: Result<PathBuf, String>) -> SocketClaims {
        SocketClaims { socket }
    }

    fn ask(&self, ask: ClaimsAsk) -> Result<Value, String> {
        ask_at(
            self.socket.as_ref().map_err(Clone::clone)?,
            Some(&Ask::Claims(ask)),
        )
    }

    fn claims_of(answer: &Value) -> Result<Vec<flume_seams::Claim>, String> {
        serde_json::from_value(answer["claims"].clone())
            .map_err(|error| format!("flume host's claims, {answer}, are not flume's: {error}"))
    }
}

impl flume_seams::Claims for SocketClaims {
    fn claim(&self, claims: &[flume_seams::Claim]) -> Result<Vec<flume_seams::Claim>, String> {
        SocketClaims::claims_of(&self.ask(ClaimsAsk::Claim {
            claims: claims.to_vec(),
        })?)
    }

    fn read(&self) -> Result<Vec<flume_seams::Claim>, String> {
        SocketClaims::claims_of(&self.ask(ClaimsAsk::Read)?)
    }

    fn answered(&self, which: &[flume_seams::Claimed]) -> Result<(), String> {
        self.ask(ClaimsAsk::Answered {
            which: which.to_vec(),
        })
        .map(drop)
    }

    fn release(&self, which: &[flume_seams::Claimed]) -> Result<(), String> {
        self.ask(ClaimsAsk::Release {
            which: which.to_vec(),
        })
        .map(drop)
    }
}

/// The submitter seam over flume host's socket: each act asks flume host,
/// which makes it in its own engine with the core's checks, and the client
/// waits for its answer as a client of flume host waits: at most its bound
/// for each line, with no bound on the whole act while flume host's
/// `waiting` lines come
/// (a-worktree-names-its-one-submitter, each-command-of-flume-asks-flume-host,
/// a-client-waits-on-a-busy-flume-host).
pub struct SocketSubmitter {
    socket: Result<PathBuf, String>,
    within: Duration,
}

impl SocketSubmitter {
    /// The submitter that is the flume host on `socket`. Where there is no
    /// socket, `socket` holds the words that say why, and each act answers
    /// with those words.
    pub fn new(socket: Result<PathBuf, String>) -> SocketSubmitter {
        SocketSubmitter {
            socket,
            within: WITHIN,
        }
    }
}

impl flume_seams::Submitter for SocketSubmitter {
    /// An act that flume host refused, or that no flume host was asked, is
    /// refused; one that it was asked and gave no answer to is unanswered,
    /// since flume host may have made it.
    fn act(&self, act: &flume_seams::SubmitterAct) -> Result<(), NotMade> {
        let socket = self
            .socket
            .as_ref()
            .map_err(|words| NotMade::Refused(words.clone()))?;
        let ask = Ask::Submitter {
            act: act.clone(),
            lines: true,
        };
        let answer = lines_at(socket, Some(&ask), self.within)?;
        match answer.get("taken") {
            Some(Value::Bool(true)) => Ok(()),
            _ => Err(NotMade::Unanswered(format!(
                "flume host did not take the {} of {}: {answer}",
                act.word(),
                act.place()
            ))),
        }
    }
}

/// Asks the flume host on `socket` to settle the place that `settling`
/// names. Where flume host does not take the ask, it gives the words that
/// say why. It waits for no settle, builds no core and starts no process
/// (nothing-detached).
pub fn settle_at(socket: &Path, settling: &Settling) -> Result<(), String> {
    settle_bounded(socket, settling, Bounds::each(WITHIN))
}

/// Asks as [`settle_at`] does, and waits at most `within` in all, for the
/// connection, the hello and the answer together. A hook that an agent
/// waits on asks so
/// (each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up).
pub fn settle_within(socket: &Path, settling: &Settling, within: Duration) -> Result<(), String> {
    let bounds = Bounds {
        until: Some(Until::new(std::time::Instant::now() + within)),
        ..Bounds::each(within)
    };
    settle_bounded(socket, settling, bounds)
}

fn settle_bounded(socket: &Path, settling: &Settling, bounds: Bounds) -> Result<(), String> {
    let answer = asked_within(socket, Some(&Ask::Settle(settling.clone())), bounds)?;
    match answer.get("taken") {
        Some(Value::Bool(true)) => Ok(()),
        _ => Err(format!("flume host did not take the settle: {answer}")),
    }
}

/// Asks this host's flume host to settle the place that `settling` names.
/// Where flume host does not take the ask, it gives the words that say why.
pub fn settle(settling: &Settling) -> Result<(), String> {
    socket().and_then(|socket| settle_at(&socket, settling))
}

/// How long in all one who left a message waits on flume host to hear of it.
/// An agent waits on its hook, and a message that flume host did not hear of
/// is taken in at its next look
/// (each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up).
const LEFT_WITHIN: Duration = Duration::from_secs(5);

/// Tells the flume host on `socket` that a message was left in the folder of
/// `place`, and waits for none of it to be taken in. Where flume host does
/// not answer, it gives the words that say why; the message stands.
pub fn left_at(socket: &Path, place: &str) -> Result<(), String> {
    let bounds = Bounds {
        until: Some(Until::new(std::time::Instant::now() + LEFT_WITHIN)),
        ..Bounds::each(LEFT_WITHIN)
    };
    let ask = Ask::Left {
        place: place.to_string(),
    };
    asked_within(socket, Some(&ask), bounds).map(drop)
}

/// Tells this host's flume host, as [`left_at`] does.
pub fn left(place: &str) -> Result<(), String> {
    socket().and_then(|socket| left_at(&socket, place))
}

/// Reaches the flume host on `socket`. It sends the hello, reads the answer
/// and closes the connection, and asks nothing. Where nothing answers, it
/// refuses with the words that [`status_at`] gives, which name the socket
/// and the host's service manager. It builds no core and starts no process
/// (each-command-of-flume-asks-flume-host).
pub fn reach_at(socket: &Path) -> Result<(), String> {
    ask_at(socket, None).map(drop)
}

/// Reaches this host's flume host, as [`reach_at`] does.
pub fn reach() -> Result<(), String> {
    socket().and_then(|socket| reach_at(&socket))
}

/// The version the flume host on `socket` names in its hello, the host's
/// release as `flume mcp` reads it
/// (an-older-flume-mcp-server-refuses-each-call). It sends the hello, reads
/// the answer's `version` and closes the connection, and asks nothing, as
/// [`reach_at`] does. Where nothing answers, or the answer names no version,
/// it refuses with the words [`reach_at`] gives. It builds no core and starts
/// no process (residents-speak-json-lines-over-a-unix-socket).
pub fn version_at(socket: &Path) -> Result<String, String> {
    let named = ask_at(socket, None)?;
    named
        .get("version")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("flume host's hello names no version: {named}"))
}

/// The version this host's flume host names in its hello, as
/// [`version_at`] reads it.
pub fn version() -> Result<String, String> {
    socket().and_then(|socket| version_at(&socket))
}

/// Sends the hello to the flume host on `socket`, and asks `ask` where it is
/// given, as [`asked_at`] does, each line waited for at most [`WITHIN`].
fn ask_at(socket: &Path, ask: Option<&Ask>) -> Result<Value, String> {
    asked_at(socket, ask, WITHIN)
}

/// Sends the hello to the flume host on `socket`, and asks `ask` where it is
/// given. It gives the first line of the answer that is no `waiting` line,
/// or the hello where it asks nothing. Otherwise it gives the words that say
/// why no answer came, or flume host's refusal. It waits at most `within`
/// for each line, and puts no bound on the whole answer.
fn asked_at(socket: &Path, ask: Option<&Ask>, within: Duration) -> Result<Value, String> {
    asked_within(socket, ask, Bounds::each(within))
}

/// Asks as [`asked_at`] does, its waits bounded by `bounds`.
fn asked_within(socket: &Path, ask: Option<&Ask>, bounds: Bounds) -> Result<Value, String> {
    lines_within(socket, ask, bounds).map_err(|not_made| not_made.words().to_string())
}

/// [`asked_at`], telling a refusal from no answer: refused where flume host
/// said so, or was never given the ask, and unanswered where it was given
/// the ask and no answer came.
fn lines_at(socket: &Path, ask: Option<&Ask>, within: Duration) -> Result<Value, NotMade> {
    lines_within(socket, ask, Bounds::each(within))
}

/// Asks as [`lines_at`] does, its waits bounded by `bounds`.
fn lines_within(socket: &Path, ask: Option<&Ask>, bounds: Bounds) -> Result<Value, NotMade> {
    let mut host = Lines::connect(socket, PEER, bounds, |error| unanswered(socket, error))
        .map_err(NotMade::Refused)?;
    host.send(&crate::version::hello(), "the hello")
        .map_err(NotMade::Refused)?;
    let named = host.line("its hello").map_err(NotMade::Refused)?;
    if named.get("version").and_then(Value::as_str).is_none() {
        return Err(NotMade::Refused(format!(
            "flume host's hello names no version: {named}"
        )));
    }
    let Some(ask) = ask else {
        return Ok(named);
    };
    host.send(
        &serde_json::to_value(ask).map_err(|e| NotMade::Refused(e.to_string()))?,
        "the ask",
    )
    .map_err(NotMade::Unanswered)?;
    let mut answer = host.line("its answer").map_err(NotMade::Unanswered)?;
    while answer.get("waiting").is_some() {
        answer = host.line("its answer").map_err(NotMade::Unanswered)?;
    }
    if let Some(words) = answer.get("error") {
        let words = words
            .as_str()
            .map_or_else(|| words.to_string(), str::to_string);
        return Err(NotMade::Refused(format!("{REFUSED}: {words}")));
    }
    Ok(answer)
}

/// How many times a client asks flume host for one command where it gets no
/// answer.
const ASKS: usize = 3;

/// The flume host that a command was given to, by the `pid` and the `since`
/// of its hello.
type Host = Option<(Value, Value)>;

/// Asks the flume host on `socket` to run the command `ask`, and gives what
/// the command said, or the words that say why flume host ran none. Where
/// no answer comes, it asks the same flume host again with the same id,
/// which gives the first ask's answer. It never asks another flume host,
/// which could run the command a second time. It builds no core, opens no
/// store and starts no process, and no words of its show the ask. `waits` is
/// given the words of each `waiting` line, as it comes
/// (each-command-of-flume-asks-flume-host).
pub fn command_at(
    socket: &Path,
    ask: &CommandAsk,
    waits: &dyn Fn(&str),
) -> Result<Outcome, String> {
    let mut given: Host = None;
    let mut unanswered = String::new();
    for _ in 0..ASKS {
        match command_once(socket, ask, waits, &mut given) {
            Ok(said) => return Ok(said.outcome()),
            Err(NotMade::Unanswered(words)) => unanswered = words,
            // Refused before any flume host was given the ask, or by the
            // one that was.
            Err(NotMade::Refused(words)) if unanswered.is_empty() => return Err(words),
            Err(NotMade::Refused(words)) => {
                unanswered = format!("{unanswered}; asked again, {words}");
                break;
            }
        }
    }
    Err(format!(
        "flume host was given the command and gave no answer, so whether it was done is not known: {unanswered}. Read flume status before you run it again"
    ))
}

/// One ask of [`command_at`]: refused where flume host was not given
/// the ask or said that it ran none, and unanswered where it was given the
/// ask and no whole answer came. `given` holds the flume host that was
/// given an earlier ask of the same id, and then the one given this.
fn command_once(
    socket: &Path,
    ask: &CommandAsk,
    waits: &dyn Fn(&str),
    given: &mut Host,
) -> Result<Said, NotMade> {
    let mut host = Lines::connect(socket, PEER, Bounds::each(WITHIN), |error| {
        unanswered(socket, error)
    })
    .map_err(NotMade::Refused)?;
    host.send(&crate::version::hello(), "the hello")
        .map_err(NotMade::Refused)?;
    let named = host.line("its hello").map_err(NotMade::Refused)?;
    let takes = named["protocol"].as_u64().unwrap_or_default();
    if takes < u64::from(COMMANDS) {
        return Err(NotMade::Refused(format!(
            "the flume host on {} is of an earlier version, which runs no command for another process: start it again as this version",
            socket.display()
        )));
    }
    let this = (named["pid"].clone(), named["since"].clone());
    if given.as_ref().is_some_and(|given| *given != this) {
        return Err(NotMade::Refused(
            "the flume host that was given it has stopped, and another runs".into(),
        ));
    }
    let line = serde_json::to_value(Ask::Command(ask.clone()))
        .map_err(|_| NotMade::Refused("the command could not be written as JSON".into()))?;
    *given = Some(this);
    host.send(&line, "the ask").map_err(NotMade::Unanswered)?;
    let mut said = Said::default();
    loop {
        let line = host.line("its answer").map_err(NotMade::Unanswered)?;
        if let Some(words) = line.get("waiting") {
            waits(words.as_str().unwrap_or_default());
        } else if let Some(words) = line.get("out").and_then(Value::as_str) {
            said.out.push(words.into());
        } else if let Some(words) = line.get("err").and_then(Value::as_str) {
            said.err.push(words.into());
        } else if let Some(code) = line.get("exit").and_then(Value::as_u64) {
            said.code = u8::try_from(code).unwrap_or(1);
            return Ok(said);
        } else if let Some(words) = line.get("error").and_then(Value::as_str) {
            return Err(NotMade::Refused(format!("{REFUSED}: {words}")));
        } else {
            return Err(NotMade::Unanswered(format!(
                "flume host's answer holds a line that is none of a command's: {line}"
            )));
        }
    }
}

/// The status that `asked` names, from this host's flume host. Where no
/// answer comes, it gives the refusal that says why.
pub fn status(asked: &Asked) -> Answer {
    let read = socket().and_then(|socket| status_at(&socket, asked));
    match read.and_then(|json| {
        serde_json::from_str::<Answer>(&json)
            .map_err(|error| format!("flume host's answer, {json}, is not flume's: {error}"))
    }) {
        Ok(answer) => answer,
        Err(words) => Answer::refused(words),
    }
}

/// How flume host settles the place that a client asks it to settle.
pub trait Settles: Send + Sync + 'static {
    /// Whether the place's agent is quiet: neither working, nor asking, nor
    /// waiting on its own work. A place with no agent is quiet.
    fn quiet(&self, place: &str) -> impl Future<Output = bool> + Send;
    /// Settles the place. Where `on_quiet` is true, it settles the place as the
    /// agent's own quiet starts a settle
    /// (a-place-moves-on-as-soon-as-a-settle-reads-that-it-may).
    fn settle(&self, place: &str, on_quiet: bool) -> impl Future<Output = ()> + Send;
    /// Makes `act` of a place's submitter in flume host's own engine, with
    /// the checks the core makes for it, and answers once it is made, or
    /// the words why not (a-worktree-names-its-one-submitter). One that
    /// makes no such act refuses each, naming it.
    fn submitter(
        &self,
        act: flume_seams::SubmitterAct,
    ) -> impl Future<Output = Result<(), String>> + Send {
        async move {
            Err(format!(
                "this flume host makes no {} of a place's submitter",
                act.word()
            ))
        }
    }
    /// What the command that `ask` holds says, run in flume host's own
    /// engine, once for each id, or the words why it ran none. `left` is set
    /// once the client that asked left, which ends a `flume wait` that no
    /// other client waits for, and nothing else
    /// (each-command-of-flume-asks-flume-host). One that runs no command
    /// refuses each.
    fn command(
        &self,
        ask: CommandAsk,
        left: Halt,
    ) -> impl Future<Output = Result<Said, String>> + Send {
        async move {
            drop((ask, left));
            Err("this flume host runs no command for another process".into())
        }
    }
}

/// How flume host answers the asks of its stores: `read`, `place`, `places`,
/// `places-of`, `unanswered`, `commit` and `drives`. It answers through the lead of flume's stores of
/// its drives, and through each open store.
pub trait Drives: Send + Sync + 'static {
    /// Brings flume's stores into line, then gives the JSON of their document,
    /// as [`crate::resident::stores_document`] builds it: each open store
    /// with its places and its sync, read now, and each store that is not
    /// open with why. Where it gives none, it gives the words that say why.
    fn document(&self) -> impl Future<Output = Result<String, String>> + Send;
    /// Every place of the store of `drive`, read from the open store with no run
    /// of the lead. Where it gives none, it gives the words that say why.
    fn places(&self, drive: &str) -> impl Future<Output = Result<Vec<PlaceFacts>, String>> + Send;
    /// Those places of the store of `drive` that `ids` name, read alone from
    /// the open store with no run of the lead, or the words that say why the
    /// store cannot be read.
    fn places_of(
        &self,
        drive: &str,
        ids: BTreeSet<String>,
    ) -> impl Future<Output = Result<Vec<PlaceFacts>, String>> + Send;
    /// Each move of the store of `drive` with no answer, read from the open
    /// store with no run of the lead, or the words that say why the store
    /// cannot be read.
    fn unanswered(
        &self,
        drive: &str,
    ) -> impl Future<Output = Result<Vec<flume_seams::MoveFacts>, String>> + Send;
    /// The place with the id `id` in the store of `drive`, read from the open
    /// store with no run of the lead. It is none where the store does not hold
    /// the place. Where the read fails, it gives the words that say why.
    fn place(
        &self,
        drive: &str,
        id: &str,
    ) -> impl Future<Output = Result<Option<PlaceFacts>, String>> + Send;
    /// Commits `events` through the open store of `drive` in one batch. It
    /// gives how many events the store took, or the words that say why it took
    /// none.
    fn commit(
        &self,
        drive: &str,
        events: Vec<Event>,
    ) -> impl Future<Output = Result<u64, String>> + Send;
    /// Each drive whose store is open, in order of its id, or the words that
    /// say why the drives cannot be read.
    fn drives(&self) -> impl Future<Output = Result<Vec<String>, String>> + Send;
    /// The id of each place that flume's store of the host holds, or the
    /// words that say why the store cannot be read. One that holds no such
    /// store refuses.
    fn registered(
        &self,
        _path: Option<String>,
    ) -> impl Future<Output = Result<Vec<String>, String>> + Send {
        async { Err("this flume host gives no records of its own store".into()) }
    }
    /// The events of the place with the id `place` in flume's store of the
    /// host, or the words that say why the store cannot be read.
    fn records_of(
        &self,
        place: String,
    ) -> impl Future<Output = Result<Vec<flume_events::host::Event>, String>> + Send {
        async move {
            Err(format!(
                "this flume host gives no records of the place {place}"
            ))
        }
    }
    /// The events of no place in flume's store of the host that are numbered
    /// past `after`, or the words that say why the store cannot be read.
    fn own_records(
        &self,
        after: u64,
    ) -> impl Future<Output = Result<Vec<(u64, flume_events::host::Event)>, String>> + Send {
        async move {
            Err(format!(
                "this flume host gives no records of its own past {after}"
            ))
        }
    }
    /// The events of the place with the id `place` in the store of `drive`,
    /// or the words that say why the store cannot be read.
    fn events_of(
        &self,
        drive: String,
        place: String,
    ) -> impl Future<Output = Result<Vec<Event>, String>> + Send {
        async move {
            Err(format!(
                "this flume host gives no events of the place {place} of {drive}"
            ))
        }
    }
    /// The delivery events of the open store of `drive` after `after`, or
    /// the words that say why the store cannot be read
    /// (a-reader-keeps-its-own-position).
    fn deliveries(
        &self,
        drive: &str,
        after: u64,
    ) -> impl Future<Output = Result<CommittedDeliveries, String>> + Send;
    /// The launch and end events of the open store of `drive` after
    /// `after`, of every writer, or the words that say why the store cannot
    /// be read (a-reader-keeps-its-own-position).
    fn launches(
        &self,
        drive: &str,
        after: u64,
    ) -> impl Future<Output = Result<Vec<flume_seams::NumberedEvent>, String>> + Send;
    /// The claims of the hand-overs in flight that flume host holds in its
    /// memory (flume-host-holds-the-claims-of-hand-overs-in-flight).
    fn claims(&self) -> Arc<dyn flume_seams::Claims>;
}

/// flume host's answer to a call of its claims: the claims taken or read,
/// `{"claims": [...]}`, or `{"taken": true}` once claims are marked
/// answered or let go of; or the words that say why
/// (flume-host-holds-the-claims-of-hand-overs-in-flight).
fn claims_answer(claims: &dyn flume_seams::Claims, ask: ClaimsAsk) -> Result<Value, String> {
    Ok(match ask {
        ClaimsAsk::Claim { claims: wanted } => json!({ "claims": claims.claim(&wanted)? }),
        ClaimsAsk::Read => json!({ "claims": claims.read()? }),
        ClaimsAsk::Answered { which } => {
            claims.answered(&which)?;
            json!({ "taken": true })
        }
        ClaimsAsk::Release { which } => {
            claims.release(&which)?;
            json!({ "taken": true })
        }
    })
}

/// The reads and settles of the host's own core. A status read builds the
/// core again through [`Tasks::core`], as a settle does, and asks the core
/// for the status or the settle
/// (a-residents-core-stays-synchronous-behind-a-tokio-edge). A `read` ask
/// goes to the task that leads flume's stores. So does the opening of a
/// drive's store that an ask names and flume host does not hold open. A
/// read or a commit of one drive's store gets its answer on
/// [`Tasks::core`], from flume host's open store of that drive.
pub struct CoreReads {
    build: crate::commands::Build,
    tasks: Tasks,
    store: tokio::sync::mpsc::UnboundedSender<LeadAsk>,
    opened: Arc<crate::resident::Opened>,
    state: Option<PathBuf>,
    /// Where flume host says each refusal of a worktree's claim that a
    /// `submitter` ask left unsaid.
    say: Say,
    /// What builds the core of a command that a client asks for, and the
    /// child call its git runs through; none where flume host runs none.
    commands: Option<(crate::commands::Build, ChildCall)>,
    /// The answers of the commands that clients asked for, by their ids.
    answers: Answers,
}

impl CoreReads {
    /// The core's reads on `tasks`. Each `read` ask and each opening of a store
    /// goes to `store`. Each read of a place and each commit goes through the
    /// stores that `opened` holds.
    pub fn with_store(
        build: crate::commands::Build,
        tasks: Tasks,
        store: tokio::sync::mpsc::UnboundedSender<LeadAsk>,
        opened: Arc<crate::resident::Opened>,
    ) -> CoreReads {
        CoreReads {
            build,
            tasks,
            store,
            opened,
            state: None,
            say: Arc::new(|_| {}),
            commands: None,
            answers: Answers::default(),
        }
    }

    /// The reads, running each command that a client asks for over a core
    /// that `build` gives, its git through `calls`. `build` gives flume
    /// host's cores over its open stores, with none of a launch's readiness
    /// beside the call, since a command answers once what it began has
    /// ended (each-command-of-flume-asks-flume-host).
    pub fn commanding(self, build: crate::commands::Build, calls: ChildCall) -> CoreReads {
        CoreReads {
            commands: Some((build, calls)),
            ..self
        }
    }

    /// The reads, saying each refusal of a worktree's claim that a
    /// `submitter` ask leaves unsaid by `say`
    /// (a-worktree-names-its-one-submitter).
    pub fn saying(self, say: Say) -> CoreReads {
        CoreReads { say, ..self }
    }

    /// The reads, with each status stamped with the held state in flume's state
    /// folder `state`.
    pub fn stamping(self, state: &Path) -> CoreReads {
        CoreReads {
            state: Some(state.to_path_buf()),
            ..self
        }
    }

    /// The open store of `drive`. Where the store is not open, the lead of the
    /// stores opens it if flume host serves the drive. The lead reads the
    /// attachments again to decide. Otherwise it gives the words that say why,
    /// which name the drive
    /// (flume-host-serves-each-drive-an-attachment-or-a-held-place-names).
    async fn store_of(&self, drive: &str) -> Result<Arc<dyn DriveStore>, String> {
        if let Some(store) = self.opened.open_store(drive) {
            return Ok(store);
        }
        let (answer, answered) = tokio::sync::oneshot::channel();
        self.store
            .send(LeadAsk::Open(drive.to_string(), answer))
            .map_err(|_| "flume host's stores are no longer led".to_string())?;
        answered
            .await
            .map_err(|_| "flume host's stores ended before they answered".to_string())??;
        Ok(self.opened.store(drive))
    }
}

impl Drives for CoreReads {
    async fn registered(&self, path: Option<String>) -> Result<Vec<String>, String> {
        let records = self.opened.host_records();
        let ids = move || match path {
            Some(path) => Ok(records.registered_at(&path)?.into_iter().collect()),
            None => records.registered(),
        };
        crate::resident::core(&self.tasks, ids).await?
    }

    async fn records_of(&self, place: String) -> Result<Vec<flume_events::host::Event>, String> {
        let records = self.opened.host_records();
        crate::resident::core(&self.tasks, move || records.records_of(&place)).await?
    }

    async fn own_records(
        &self,
        after: u64,
    ) -> Result<Vec<(u64, flume_events::host::Event)>, String> {
        let records = self.opened.host_records();
        crate::resident::core(&self.tasks, move || records.own_records(after)).await?
    }

    async fn events_of(&self, drive: String, place: String) -> Result<Vec<Event>, String> {
        let drive = self.store_of(&drive).await?;
        crate::resident::core(&self.tasks, move || drive.events_of(&place)).await?
    }

    async fn document(&self) -> Result<String, String> {
        let asks = &self.store;
        let (answer, answered) = tokio::sync::oneshot::channel();
        asks.send(LeadAsk::Read(answer))
            .map_err(|_| "flume host's stores are no longer led".to_string())?;
        answered
            .await
            .map_err(|_| "flume host's stores ended before they answered".to_string())?
    }

    async fn places(&self, drive: &str) -> Result<Vec<PlaceFacts>, String> {
        let drive = self.store_of(drive).await?;
        crate::resident::core(&self.tasks, move || drive.places()).await?
    }

    async fn places_of(
        &self,
        drive: &str,
        ids: BTreeSet<String>,
    ) -> Result<Vec<PlaceFacts>, String> {
        let drive = self.store_of(drive).await?;
        crate::resident::core(&self.tasks, move || drive.places_of(&ids)).await?
    }

    async fn unanswered(&self, drive: &str) -> Result<Vec<flume_seams::MoveFacts>, String> {
        let drive = self.store_of(drive).await?;
        crate::resident::core(&self.tasks, move || drive.unanswered()).await?
    }

    async fn place(&self, drive: &str, id: &str) -> Result<Option<PlaceFacts>, String> {
        let drive = self.store_of(drive).await?;
        let id = id.to_string();
        crate::resident::core(&self.tasks, move || drive.place(&id)).await?
    }

    async fn commit(&self, drive: &str, events: Vec<Event>) -> Result<u64, String> {
        let drive = self.store_of(drive).await?;
        crate::resident::core(&self.tasks, move || drive.commit(&events)).await?
    }

    async fn drives(&self) -> Result<Vec<String>, String> {
        self.opened.drives()
    }

    async fn deliveries(&self, drive: &str, after: u64) -> Result<CommittedDeliveries, String> {
        let drive = self.store_of(drive).await?;
        crate::resident::core(&self.tasks, move || drive.deliveries(after)).await?
    }

    async fn launches(
        &self,
        drive: &str,
        after: u64,
    ) -> Result<Vec<flume_seams::NumberedEvent>, String> {
        let drive = self.store_of(drive).await?;
        crate::resident::core(&self.tasks, move || drive.launches(after)).await?
    }

    fn claims(&self) -> Arc<dyn flume_seams::Claims> {
        self.opened.claims()
    }
}

impl Reads for CoreReads {
    /// With a state folder it asks the core only where the names in the
    /// places' folders show a message.
    async fn take_in(&self, place: Option<&str>) {
        let (build, say, state) = (self.build.clone(), self.say.clone(), self.state.clone());
        let place = place.map(PlaceId::new);
        // A core that cannot be built leaves each message for the next look,
        // and the ask that follows says why.
        let _ = crate::resident::core(&self.tasks, move || {
            let take_in = |core: &Engine, place: Option<&PlaceId>| {
                crate::messages::take_in_every(core, place, &say);
            };
            let Some(state) = state else {
                if let Ok(core) = build() {
                    take_in(&core, place.as_ref());
                }
                return;
            };
            let stand = kept_status::messages_stand(&state);
            if stand.is_empty() {
                return;
            }
            let Ok(core) = build() else {
                return;
            };
            let stands = |of: &PlaceId| stand.contains(Path::new(&core.place_folder(of)));
            match (place, core.place_ids()) {
                (Some(place), _) if stands(&place) => take_in(&core, Some(&place)),
                (Some(_), _) => {}
                (None, Ok(places)) => {
                    for place in places.iter().filter(|place| stands(place)) {
                        take_in(&core, Some(place));
                    }
                }
                (None, Err(_)) => take_in(&core, None),
            }
        })
        .await;
    }

    async fn read_parts(
        &self,
        kept: StatusParts,
        asked: PartsAsked,
        under: flume_core::UnderWay,
    ) -> Result<StatusParts, String> {
        let build = self.build.clone();
        crate::resident::core(&self.tasks, move || {
            build().map(|core| core.read_parts_by(&kept, &asked, &under))
        })
        .await?
    }

    async fn put_together(&self, parts: StatusParts, asked: Asked) -> Answer {
        let build = self.build.clone();
        crate::resident::core(&self.tasks, move || {
            build().map(|core| answer_of(&core, &parts, &asked))
        })
        .await
        .and_then(|answer| answer)
        .unwrap_or_else(Answer::refused)
    }

    async fn stamp(&self) -> Stamp {
        let Some(state) = self.state.clone() else {
            return Stamp::default();
        };
        crate::resident::core(&self.tasks, move || {
            use crate::host::config::{config_file, local_config_file};
            let settings = [config_file(), local_config_file()];
            Stamp::of(&state).with_settings(&settings.into_iter().flatten().collect::<Vec<_>>())
        })
        .await
        .unwrap_or_default()
    }
}

impl Settles for CoreReads {
    async fn quiet(&self, place: &str) -> bool {
        let build = self.build.clone();
        let place = PlaceId::new(place);
        crate::resident::core(&self.tasks, move || {
            build().map_or(true, |core| crate::commands::quiet(&core, &place))
        })
        .await
        .unwrap_or(true)
    }

    async fn settle(&self, place: &str, on_quiet: bool) {
        let build = self.build.clone();
        let named = Named::Place(place.to_string());
        let place = PlaceId::new(place);
        let _ = crate::resident::core(&self.tasks, move || {
            let Ok(core) = build() else {
                return;
            };
            if on_quiet {
                core.settle_on_quiet(&place);
            } else {
                core.settle(Some(&place));
            }
        })
        .await;
        self.opened.changes().tell([named]);
    }

    async fn submitter(&self, act: flume_seams::SubmitterAct) -> Result<(), String> {
        let (build, say) = (self.build.clone(), self.say.clone());
        let named = Named::Place(act.place().0.clone());
        let made = crate::resident::core(&self.tasks, move || {
            let core = build()?;
            let made = core.act_as_submitter(&act);
            crate::resident::say_refusals(&core, &say);
            made
        })
        .await;
        // What the merge queue holds of the place may have moved.
        self.opened.changes().tell([named]);
        made?
    }

    async fn command(&self, ask: CommandAsk, left: Halt) -> Result<Said, String> {
        let Some((build, calls)) = self.commands.clone() else {
            return Err("this flume host runs no command for another process".into());
        };
        if uuid::Uuid::parse_str(&ask.id).is_err() {
            return Err(
                "a command's ask names its request by a UUID, and this one does not".into(),
            );
        }
        let (id, waits) = (ask.id.clone(), crate::commands::waits(&ask.args));
        let lists = crate::commands::lists(&ask.args);
        let stop = self.tasks.token().clone();
        self.answers
            .once(&id, left, |unattended| async move {
                let said = crate::resident::core(&self.tasks, move || {
                    // Only a wait asks whether anyone still waits, and one
                    // that is told no is run anew where its id is asked
                    // again.
                    let over = || waits && (stop.is_cancelled() || unattended());
                    crate::commands::asked::run(&ask, &*build, &calls, &over)
                })
                .await
                .and_then(|said| said);
                // The command's signals go once it ended, and its answer
                // waits for none of them
                // (flumes-telemetry-goes-only-where-the-hosts-managed-layer-says).
                // flume host holds its settles' signals beside them, so the
                // list, which has none of its own, sends nothing: they go
                // with the next command that acts
                // (status-reads-each-fact-where-it-lives-and-changes-nothing).
                if lists {
                    return said;
                }
                let tasks = self.tasks.clone();
                self.tasks.spawn(move |_| async move {
                    let _ = crate::resident::core(&tasks, crate::telemetry::finish).await;
                });
                said
            })
            .await
    }
}

/// The status that `asked` names, as one whole read of the core that `build`
/// gives answers it, as JSON.
pub fn read_core(build: &dyn Fn() -> Result<Engine, String>, asked: &Asked) -> String {
    if let Some(refused) = kept_status::refused(asked) {
        return refused.to_json();
    }
    let answer = build().map(|core| {
        let place = asked.place.as_deref().map(PlaceId::new);
        if asked.line {
            return core.lines(place.as_ref());
        }
        let answer = core.status_of(place.as_ref(), &asked.repositories);
        with_left(&core, answer)
    });
    answer.unwrap_or_else(Answer::refused).to_json()
}

/// The answer to `asked` that `core` puts together from `parts`.
fn answer_of(core: &Engine, parts: &StatusParts, asked: &Asked) -> Answer {
    with_left(core, core.put_together(parts, &kept_status::form(asked)))
}

/// `answer` with each message that stands in a place's folder said beside
/// what of the place cannot be read.
fn with_left(core: &Engine, mut answer: Answer) -> Answer {
    if let Answer::Status { places, .. } = &mut answer {
        for status in places {
            let folder = core.place_folder(&status.place);
            let left = crate::messages::left_standing(&folder);
            status.cannot_read.extend(left);
        }
    }
    answer
}

/// When flume host started, for its hello.
fn since() -> &'static str {
    static SINCE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    SINCE.get_or_init(|| {
        chrono::DateTime::<chrono::Utc>::from(std::time::SystemTime::now())
            .to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
    })
}

/// Binds flume host's socket at `socket`. It makes the socket's folder the
/// user's alone. It first removes an old socket, which no process answers
/// on. Where it cannot bind, it gives the words that say why. The caller
/// holds the resident's lock, so it removes no other flume host's socket.
pub fn bind(socket: &Path) -> Result<UnixListener, String> {
    use std::os::unix::fs::PermissionsExt as _;
    let dir = socket
        .parent()
        .ok_or_else(|| format!("the socket {} has no folder", socket.display()))?;
    std::fs::create_dir_all(dir).map_err(|error| format!("making {}: {error}", dir.display()))?;
    let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    if socket.exists() {
        std::fs::remove_file(socket)
            .map_err(|error| format!("taking away {}: {error}", socket.display()))?;
    }
    UnixListener::bind(socket).map_err(|error| {
        format!(
            "no room for flume host's socket at {}: {error}",
            socket.display()
        )
    })
}

/// Serves `listener` until the token of `tasks` is cancelled. Each
/// connection runs on a task of its own, on a scope of `tasks`. Each status
/// comes from the parts that flume host keeps ([`Keeper`]), whose changes
/// `changes` tells of. They are all read at once here, and again with the
/// passes of the watch on a task of the scope. A subscription asks again at
/// each change and after each such read, and the changes that come within
/// [`GATHER`] of the first one make one ask. A settle runs on its
/// connection's task. `repositories` keeps the repositories that a client
/// gives. `serve` returns once the task of each connection has ended
/// (workers-end-with-their-owner). A stop waits for no idle client: a
/// connection that waits for its client's line ends there, and a client
/// that takes no line is given [`GRACE`] more
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
pub async fn serve<R: Reads + Settles + Drives>(
    listener: UnixListener,
    reads: Arc<R>,
    repositories: Arc<Repositories>,
    changes: Changes,
    tasks: &Tasks,
    say: Say,
) {
    let connections = tasks.scope();
    let stop = tasks.token().clone();
    let keeper = Arc::new(Keeper::new(changes.clone()));
    {
        let (keeper, reads) = (keeper.clone(), reads.clone());
        connections.spawn(move |stop| async move {
            keeper.rounds_until(&*reads, &stop).await;
        });
    }
    loop {
        tokio::select! {
            _ = stop.cancelled() => break,
            accepted = listener.accept() => match accepted {
                Ok((stream, _)) => {
                    let reads = reads.clone();
                    let keeper = keeper.clone();
                    let changed = changes.subscribe();
                    let say = say.clone();
                    let given = Given {
                        repositories: repositories.clone(),
                        tasks: connections.clone(),
                    };
                    connections.spawn(move |stop| async move {
                        if let Err(words) = connection(stream, &*reads, &keeper, &given, changed, stop).await {
                            say(&format!("a client's connection ended: {words}"));
                        }
                    });
                }
                Err(error) => say(&format!("accepting a client: {error}")),
            },
        }
    }
    crate::resident::end(&connections).await;
}

/// The repositories that a client gives, kept by their holder through the
/// core's calls on `tasks`.
struct Given {
    repositories: Arc<Repositories>,
    tasks: Tasks,
}

/// One client's connection: its hello, then its one ask.
async fn connection<R: Reads + Settles + Drives>(
    stream: UnixStream,
    reads: &R,
    keeper: &Keeper,
    given: &Given,
    mut changed: watch::Receiver<u64>,
    stop: CancellationToken,
) -> Result<(), String> {
    let (reader, writer) = stream.into_split();
    let mut writer = Writer {
        writer,
        stop: stop.clone(),
    };
    let mut lines = BufReader::new(reader).lines();
    // The client's next line; none where it closed the connection, and none
    // at a stop, which ends the connection with nothing said.
    let mut next = async || -> Result<Option<String>, String> {
        tokio::select! {
            _ = stop.cancelled() => Ok(None),
            line = timeout(WITHIN, lines.next_line()) => line
                .map_err(|_| format!("no line within {} seconds", WITHIN.as_secs()))?
                .map_err(|error| format!("reading a client: {error}")),
        }
    };
    // A connection closed before any hello is the merge queue's check of
    // which process serves flume host's socket, which writes nothing
    // (a-worktree-names-its-one-submitter). flume host says nothing of it.
    let Some(hello) = next().await? else {
        return Ok(());
    };
    if serde_json::from_str::<Value>(&hello)
        .ok()
        .and_then(|hello| hello.get("hello").cloned())
        .is_none()
    {
        let words = format!("flume host reads a hello first, and read {}", shown(&hello));
        send(&mut writer, &json!({ "error": words })).await?;
        return Err(words);
    }
    send(
        &mut writer,
        &json!({
            "version": crate::version::word(),
            "revision": crate::version::REVISION,
            "build": crate::version::BUILD,
            "protocol": PROTOCOL,
            "pid": std::process::id(),
            "since": since(),
        }),
    )
    .await?;
    // A client that closes the connection after its hello reached flume
    // host and asked nothing. flume host says nothing of it.
    let Some(line) = next().await? else {
        return Ok(());
    };
    let ask = match serde_json::from_str::<Ask>(&line) {
        Ok(ask) => ask,
        Err(error) => {
            let words = match shown(&line) {
                // serde's words can quote a value of the line.
                HIDDEN => format!("{UNREAD} of {HIDDEN}"),
                line => format!("{UNREAD} {line}: {error}"),
            };
            send(&mut writer, &json!({ "error": words })).await?;
            return Err(words);
        }
    };
    match ask {
        Ask::Settle(settling) => {
            send(&mut writer, &json!({ "taken": true })).await?;
            drop(writer);
            reads.take_in(Some(&settling.place)).await;
            settle_asked(reads, &settling, &stop).await;
            Ok(())
        }
        Ask::Left { place } => {
            send(&mut writer, &json!({ "taken": true })).await?;
            drop(writer);
            reads.take_in(Some(&place)).await;
            Ok(())
        }
        Ask::Status(asked) => {
            // The status is read after each message that stands now is taken
            // in, so it holds what they say.
            reads.take_in(asked.place.as_deref()).await;
            let document = keeper.status(reads, &asked).await;
            send(&mut writer, &document_line(&document.to_json())).await
        }
        Ask::Place { drive, place } => match reads.place(&drive, &place).await {
            Ok(place) => send(&mut writer, &json!({ "place": place })).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::Places { drive } => match reads.places(&drive).await {
            Ok(places) => send(&mut writer, &json!({ "places": places })).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::PlacesOf { drive, places } => match reads.places_of(&drive, places).await {
            Ok(places) => send(&mut writer, &json!({ "places": places })).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::Unanswered { drive } => match reads.unanswered(&drive).await {
            Ok(moves) => send(&mut writer, &json!({ "moves": moves })).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::Read => match reads.document().await {
            Ok(document) => send(&mut writer, &document_line(&document)).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::Commit { drive, events } => match committing(reads, &drive, events).await {
            Ok(committed) => send(&mut writer, &json!({ "committed": committed })).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::Registered { path } => match reads.registered(path).await {
            Ok(ids) => send(&mut writer, &json!({ "registered": ids })).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::RecordsOf { place } => match reads.records_of(place).await {
            Ok(records) => {
                let lines: Vec<Value> = records
                    .iter()
                    .map(|record| json!({ "name": record.name(), "args": record.args() }))
                    .collect();
                send(&mut writer, &json!({ "records": lines })).await
            }
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::OwnRecords { after } => match reads.own_records(after).await {
            Ok(records) => {
                let lines: Vec<Value> = records
                    .iter()
                    .map(|(number, record)| {
                        json!({ "number": number, "name": record.name(), "args": record.args() })
                    })
                    .collect();
                send(&mut writer, &json!({ "records": lines })).await
            }
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::EventsOf { drive, place } => match reads.events_of(drive, place).await {
            Ok(events) => send(&mut writer, &json!({ "events": events })).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::Drives => match reads.drives().await {
            Ok(drives) => send(&mut writer, &json!({ "drives": drives })).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::Deliveries { drive, after } => match reads.deliveries(&drive, after).await {
            Ok(CommittedDeliveries { events, settled }) => {
                let lines: Vec<Value> = events.iter().map(numbered_line).collect();
                send(
                    &mut writer,
                    &json!({ "deliveries": lines, "settled": settled }),
                )
                .await
            }
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::Launches { drive, after } => match reads.launches(&drive, after).await {
            Ok(launches) => {
                let lines: Vec<Value> = launches.iter().map(event_line).collect();
                send(&mut writer, &json!({ "launches": lines })).await
            }
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::Claims(ask) => match claims_answer(&*reads.claims(), ask) {
            Ok(answer) => send(&mut writer, &answer).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::Submitter { act, lines } => match submitting(reads, act, lines, &mut writer).await {
            Ok(()) => send(&mut writer, &json!({ "taken": true })).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::Command(ask) => commanding(reads, ask, &mut writer).await,
        Ask::Repositories { drives } => {
            let holder = given.repositories.clone();
            let taken = crate::resident::core(&given.tasks, move || holder.give(drives))
                .await
                .and_then(|taken| taken);
            match taken {
                Ok(()) => send(&mut writer, &json!({ "taken": true })).await,
                Err(words) => send(&mut writer, &json!({ "error": words })).await,
            }
        }
        Ask::Subscribe(asked) => {
            let _following = keeper.follow(&asked.repositories);
            let mut rounds = keeper.rounds();
            reads.take_in(asked.place.as_deref()).await;
            changed.borrow_and_update();
            let first = keeper.status(reads, &asked).await;
            send(&mut writer, &document_line(&first.to_json())).await?;
            // An age that grew is no difference.
            let mut last = first.ageless();
            loop {
                tokio::select! {
                    _ = stop.cancelled() => return Ok(()),
                    // No bound: a client that follows a quiet host sends
                    // nothing until it closes the connection.
                    line = lines.next_line() => match line {
                        Ok(Some(_)) => continue,
                        Ok(None) | Err(_) => return Ok(()),
                    },
                    moved = changed.changed() => if moved.is_err() {
                        return Ok(());
                    },
                    moved = rounds.changed() => if moved.is_err() {
                        return Ok(());
                    },
                }
                tokio::select! {
                    _ = stop.cancelled() => return Ok(()),
                    _ = sleep(GATHER) => {}
                }
                reads.take_in(asked.place.as_deref()).await;
                changed.borrow_and_update();
                rounds.borrow_and_update();
                let now = keeper.status_again(reads, &asked).await;
                let ageless = now.clone().ageless();
                if ageless != last {
                    send(&mut writer, &document_line(&now.to_json())).await?;
                    last = ageless;
                }
            }
        }
    }
}

/// Makes `act` of a place's submitter, and answers once it is made or why
/// not. Where the client asked for `lines`, it gets a `waiting` line each
/// [`LINE_EVERY`] until then. The act runs to its end whatever its client
/// does: a line the client does not take ends the lines, and never the act,
/// so an answer that reaches no client is still said in flume host's log
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
async fn submitting<S: Settles>(
    settles: &S,
    act: flume_seams::SubmitterAct,
    lines: bool,
    writer: &mut Writer,
) -> Result<(), String> {
    let asked = Instant::now();
    let (word, place) = (act.word(), act.place().clone());
    let making = settles.submitter(act);
    if !lines {
        return making.await;
    }
    let mut making = std::pin::pin!(making);
    let mut every = tokio::time::interval_at(asked + LINE_EVERY, LINE_EVERY);
    loop {
        tokio::select! {
            // The act is polled first, so its answer ends the lines at once.
            biased;
            made = &mut making => return made,
            _ = every.tick() => {}
        }
        let words = format!(
            "flume host still makes the {word} of {place}, {}s since the ask",
            asked.elapsed().as_secs()
        );
        if send(writer, &json!({ "waiting": words })).await.is_err() {
            // The client left. The lines end, and the act goes on.
            return making.await;
        }
    }
}

/// What flume host's words name a line by that it shows no part of.
const HIDDEN: &str = "a command's ask, which it does not show";

/// `line` as flume host's words show it: whole, unless it can hold a
/// command's ask, whose environment holds an agent's secret.
fn shown(line: &str) -> &str {
    let ask = serde_json::from_str::<Value>(line)
        .ok()
        .and_then(|line| line.get("ask").and_then(Value::as_str).map(str::to_string));
    let hides = match ask {
        Some(ask) => ask == "command",
        // A line cut short, or one of another form, can hold a part of one.
        None => ["\"command\"", "\"env\"", crate::commands::SECRET]
            .iter()
            .any(|part| line.contains(part)),
    };
    if hides {
        HIDDEN
    } else {
        line
    }
}

/// Runs the command that a client asks for, and sends the client a `waiting`
/// line each [`LINE_EVERY`] until it ends, then what it said and its exit,
/// or one `error` line. The command runs to its end whatever its client
/// does, but for a wait: a client that takes no line left, and a later ask
/// of its id gets the answer (each-command-of-flume-asks-flume-host).
async fn commanding<S: Settles>(
    settles: &S,
    ask: CommandAsk,
    writer: &mut Writer,
) -> Result<(), String> {
    let asked = Instant::now();
    let left = Halt::default();
    let mut running = std::pin::pin!(settles.command(ask, left.clone()));
    let mut every = tokio::time::interval_at(asked + LINE_EVERY, LINE_EVERY);
    let said = loop {
        tokio::select! {
            // The command is polled first, so its answer ends the lines at once.
            biased;
            said = &mut running => break said,
            _ = every.tick(), if !left.halted() => {}
        }
        // A terminal plugin's popup leaves the line out of its note by these
        // words, so they change there too.
        let words = format!(
            "flume host still runs the command, {}s since the ask",
            asked.elapsed().as_secs()
        );
        if send(writer, &json!({ "waiting": words })).await.is_err() {
            left.halt();
        }
    };
    if left.halted() {
        return Ok(());
    }
    match said {
        Ok(said) => {
            for line in &said.out {
                send(writer, &json!({ "out": line })).await?;
            }
            for line in &said.err {
                send(writer, &json!({ "err": line })).await?;
            }
            send(writer, &json!({ "exit": said.code })).await
        }
        Err(words) => send(writer, &json!({ "error": words })).await,
    }
}

/// Runs the settle that a client asked for. Where the agent's quiet asked
/// for it, it first reads the agent each [`QUIET_EVERY`] until the agent is
/// quiet or [`ON_QUIET_WITHIN`] passes. A stop in that time ends it with no
/// settle. Then it settles the place, and the settle runs to its end
/// (a-place-moves-on-as-soon-as-a-settle-reads-that-it-may,
/// workers-end-with-their-owner).
async fn settle_asked<S: Settles>(settles: &S, settling: &Settling, stop: &CancellationToken) {
    if settling.on_quiet {
        let until = Instant::now() + ON_QUIET_WITHIN;
        while !settles.quiet(&settling.place).await && Instant::now() < until {
            tokio::select! {
                _ = stop.cancelled() => return,
                _ = sleep(QUIET_EVERY) => {}
            }
        }
        if stop.is_cancelled() {
            return;
        }
    }
    settles.settle(&settling.place, settling.on_quiet).await;
}

/// The `document` line of an answer's JSON.
fn document_line(answer: &str) -> Value {
    let document = serde_json::from_str::<Value>(answer).unwrap_or_else(|_| json!(answer));
    json!({ "document": document })
}

/// The writing half of a client's connection, with flume host's stop, which
/// shortens the bound of a write.
struct Writer {
    writer: tokio::net::unix::OwnedWriteHalf,
    stop: CancellationToken,
}

/// Writes `line` and a newline to the client, which takes them within
/// [`WITHIN`], and once the stop has come within [`GRACE`] of it
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
async fn send(writer: &mut Writer, line: &Value) -> Result<(), String> {
    let mut bytes = line.to_string().into_bytes();
    bytes.push(b'\n');
    let Writer { writer, stop } = writer;
    let stopped = async {
        stop.cancelled().await;
        sleep(GRACE).await;
    };
    let untaken = |bound: Duration| {
        Err(format!(
            "a client did not take flume host's line within {}",
            weir_bounded::span(bound)
        ))
    };
    tokio::select! {
        biased;
        written = writer.write_all(&bytes) => {
            written.map_err(|error| format!("writing to a client: {error}"))
        }
        _ = sleep(WITHIN) => untaken(WITHIN),
        _ = stopped => untaken(GRACE),
    }
}

/// Tells `changes` of each event in flume's state folder `state` that
/// changes the folder, for as long as the watcher that it gives lives: of the
/// place whose own folder holds it, and of the host for any other. It
/// counts no event in flume's log, its locks or flume's stores. A hook and a
/// run script leave their messages in the folder, and flume host writes the
/// files of its places there
/// (residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).
/// The watch asks the system for no event of an open. It counts no event
/// that only says a file was opened or read ([`named_by`]). Where
/// it watches nothing, it gives the words that say why.
pub fn watch_state(state: &Path, changes: Changes) -> Result<notify::RecommendedWatcher, String> {
    use notify::Watcher as _;
    let roots: Vec<PathBuf> = std::iter::once(state.to_path_buf())
        .chain(state.canonicalize().ok())
        .collect();
    let heard = move |event: notify::Result<notify::Event>| {
        let named = event.map(|event| named_by(&event, &roots));
        if let Some(named) = named.ok().filter(|named| !named.is_empty()) {
            changes.tell(named);
        }
    };
    // notify's own default also asks inotify for each open of a file. Here
    // the watch would only count those events out.
    let config = notify::Config::default()
        .with_event_kinds(notify::EventKindMask::CORE | notify::EventKindMask::ACCESS_CLOSE);
    let mut watcher = notify::RecommendedWatcher::new(heard, config)
        .map_err(|error| format!("watching flume's state folder: {error}"))?;
    watcher
        .watch(state, notify::RecursiveMode::Recursive)
        .map_err(|error| format!("watching {}: {error}", state.display()))?;
    Ok(watcher)
}

/// Whether `event` says that a file changed, and not only that one was opened,
/// read, or closed after a read.
pub(crate) fn changes(event: &notify::Event) -> bool {
    use notify::event::{AccessKind, AccessMode, EventKind};
    !matches!(event.kind, EventKind::Access(access) if access != AccessKind::Close(AccessMode::Write))
}

/// What `event`, in the state folder that `roots` name, changed of the held
/// state: nothing, unless it changes a path there that counts
/// ([`kept_status::counts`]), outside flume's stores. An event that says that
/// some were lost names every part. flume host writes the files of the stores as it brings
/// them into line, and those files change nothing that status reads.
///
/// An event that only says a file was opened, read, or closed after a read
/// changes nothing. On Linux, inotify reports each open and read. Each
/// status and each run of the lead reads the places' documents here. If
/// such an event counted as a change, flume host would read the documents
/// again, which opens them again, with no end. A `read` ask would then wait
/// on the lead's runs. macOS's FSEvents reports no read. A close after a
/// write is a change. The merge queue's host counts file events by the same
/// rule.
fn named_by(event: &notify::Event, roots: &[PathBuf]) -> BTreeSet<Named> {
    if event.need_rescan() {
        return BTreeSet::from([Named::Everything]);
    }
    if !changes(event) {
        return BTreeSet::new();
    }
    let named = event.paths.iter().filter_map(|path| {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy())
            .unwrap_or_default();
        let within = roots.iter().find_map(|root| path.strip_prefix(root).ok());
        let within = within.unwrap_or(path);
        let in_stores = within.starts_with(crate::profiles::DRIVE_STORES);
        (kept_status::counts(&name) && !in_stores).then(|| Named::of_path(within))
    });
    named.collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use flume_conformance::seams::drive::launch_of;
    use flume_core::{HostStatus, PlacesAsked};
    use weir_resident::kit::{self, Setup};

    /// Reads that give the host that the test holds, and count themselves.
    /// Settles that record when they ran. The agent reads quiet from its
    /// `quiet_at`th read on, and never where `quiet_at` holds none.
    #[derive(Default)]
    struct Held {
        status: Mutex<HostStatus>,
        /// The host as the last read found it.
        found: Mutex<HostStatus>,
        reads: Mutex<Vec<PartsAsked>>,
        /// Each ask whose answer was put together.
        asked: Mutex<Vec<Asked>>,
        quiet_at: Mutex<Option<usize>>,
        quiet_reads: Mutex<Vec<(String, Instant)>>,
        settles: Mutex<Vec<(String, bool, Instant)>>,
        settled: tokio::sync::Notify,
        /// The stores the test's flume host holds open, by their drives.
        stores: Mutex<BTreeMap<String, Arc<dyn flume_seams::DriveStore>>>,
        /// How many runs of the lead the reads asked.
        led: Mutex<usize>,
        /// Where set, each read answers only once it is notified.
        gate: Mutex<Option<Arc<tokio::sync::Notify>>>,
        /// The claims the test's flume host holds in its memory.
        claims: Arc<flume_seams::HeldClaims>,
        /// How long each act of a place's submitter takes, and those made.
        making: Mutex<Duration>,
        made: Mutex<Vec<flume_seams::SubmitterAct>>,
        /// The store of the host the test's flume host holds open.
        host: HostSlot,
        /// The messages that stand, and how many were taken in, which is the
        /// stamp of the held state.
        standing: Mutex<Vec<String>>,
        taken: Mutex<u64>,
    }

    /// The store of the host the test's flume host holds open: an empty
    /// fake store `flume_host` unless a test gives another, as flume host
    /// holds its store of the host open while it serves.
    struct HostSlot(Mutex<Arc<dyn flume_seams::DriveStore>>);

    impl Default for HostSlot {
        fn default() -> HostSlot {
            HostSlot(Mutex::new(Arc::new(flume_fakes::FakeDriveStore::new(
                "flume_host",
            ))))
        }
    }

    /// A host with `running` agents.
    fn running(running: u32) -> HostStatus {
        HostStatus {
            running,
            ..HostStatus::default()
        }
    }

    /// The `document` line of a status of `host` and no place.
    fn document(host: HostStatus) -> Value {
        let answer = Answer::Status {
            places: vec![],
            host,
            repositories: vec![],
        };
        document_line(&answer.to_json())
    }

    impl Reads for Held {
        async fn read_parts(
            &self,
            kept: StatusParts,
            asked: PartsAsked,
            _: flume_core::UnderWay,
        ) -> Result<StatusParts, String> {
            self.reads.lock().unwrap().push(asked);
            let gate = self.gate.lock().unwrap().clone();
            if let Some(gate) = gate {
                gate.notified().await;
            }
            *self.found.lock().unwrap() = self.status.lock().unwrap().clone();
            Ok(kept)
        }

        async fn put_together(&self, _: StatusParts, asked: Asked) -> Answer {
            self.asked.lock().unwrap().push(asked);
            Answer::Status {
                places: vec![],
                host: self.found.lock().unwrap().clone(),
                repositories: vec![],
            }
        }

        async fn stamp(&self) -> Stamp {
            Stamp {
                rest: *self.taken.lock().unwrap(),
                ..Stamp::default()
            }
        }

        /// Each message that stands goes, and the answer holds what they say.
        async fn take_in(&self, _: Option<&str>) {
            let said = std::mem::take(&mut *self.standing.lock().unwrap());
            if !said.is_empty() {
                *self.taken.lock().unwrap() += said.len() as u64;
                self.status.lock().unwrap().terminal_kept = said;
            }
        }
    }

    /// The stand-in for flume host's lead of its stores. It gives the document
    /// of the stores that it holds, each open, through the builder that
    /// `DriveLead` gives it through.
    impl Drives for Held {
        async fn document(&self) -> Result<String, String> {
            *self.led.lock().unwrap() += 1;
            let held = self.stores.lock().unwrap().clone();
            let host = self.host.0.lock().unwrap().clone();
            crate::resident::stores_document(held.into_iter().collect(), vec![], Some(host))
        }

        async fn places(&self, drive: &str) -> Result<Vec<PlaceFacts>, String> {
            self.open(drive)?.places()
        }

        async fn places_of(
            &self,
            drive: &str,
            ids: BTreeSet<String>,
        ) -> Result<Vec<PlaceFacts>, String> {
            self.open(drive)?.places_of(&ids)
        }

        async fn unanswered(&self, drive: &str) -> Result<Vec<flume_seams::MoveFacts>, String> {
            self.open(drive)?.unanswered()
        }

        async fn place(&self, drive: &str, id: &str) -> Result<Option<PlaceFacts>, String> {
            self.open(drive)?.place(id)
        }

        async fn commit(&self, drive: &str, events: Vec<Event>) -> Result<u64, String> {
            self.open(drive)?.commit(&events)
        }

        async fn drives(&self) -> Result<Vec<String>, String> {
            Ok(self.stores.lock().unwrap().keys().cloned().collect())
        }

        async fn deliveries(&self, drive: &str, after: u64) -> Result<CommittedDeliveries, String> {
            self.open(drive)?.deliveries(after)
        }

        async fn launches(
            &self,
            drive: &str,
            after: u64,
        ) -> Result<Vec<flume_seams::NumberedEvent>, String> {
            self.open(drive)?.launches(after)
        }

        fn claims(&self) -> Arc<dyn flume_seams::Claims> {
            self.claims.clone()
        }
    }

    impl Held {
        /// The store of `drive` the test's flume host holds open; its store
        /// of the host for `host`.
        fn open(&self, drive: &str) -> Result<Arc<dyn flume_seams::DriveStore>, String> {
            if drive == flume_seams::HOST_STORE {
                return Ok(self.host.0.lock().unwrap().clone());
            }
            self.stores
                .lock()
                .unwrap()
                .get(drive)
                .cloned()
                .ok_or_else(|| format!("the test's flume host holds no store of {drive} open"))
        }

        /// Makes the test's flume host hold `store` open as the store of `drive`.
        fn hold(&self, drive: &str, store: Arc<dyn flume_seams::DriveStore>) {
            self.stores.lock().unwrap().insert(drive.to_string(), store);
        }

        /// Makes the test's flume host hold `store` open as its store of the
        /// host.
        fn hold_host(&self, store: Arc<dyn flume_seams::DriveStore>) {
            *self.host.0.lock().unwrap() = store;
        }
    }

    impl Settles for Held {
        async fn quiet(&self, place: &str) -> bool {
            let mut reads = self.quiet_reads.lock().unwrap();
            reads.push((place.to_string(), Instant::now()));
            self.quiet_at
                .lock()
                .unwrap()
                .is_some_and(|at| reads.len() >= at)
        }

        async fn settle(&self, place: &str, on_quiet: bool) {
            self.settles
                .lock()
                .unwrap()
                .push((place.to_string(), on_quiet, Instant::now()));
            self.settled.notify_one();
        }

        async fn submitter(&self, act: flume_seams::SubmitterAct) -> Result<(), String> {
            let making = *self.making.lock().unwrap();
            sleep(making).await;
            self.made.lock().unwrap().push(act);
            Ok(())
        }
    }

    fn scratch(test: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fsv-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the test's scratch");
        dir
    }

    fn quiet() -> Say {
        Arc::new(|_| {})
    }

    struct Served {
        socket: PathBuf,
        held: Arc<Held>,
        repositories: Arc<Repositories>,
        changes: Changes,
        stop: CancellationToken,
        handle: tokio::task::JoinHandle<()>,
    }

    fn served(test: &str) -> Served {
        let held = Arc::new(Held::default());
        *held.status.lock().unwrap() = running(1);
        serving(scratch(test).join("host.sock"), held, Tasks::new(), quiet())
    }

    /// Serves `held` on `socket`, on `tasks`. Each line that flume host says of
    /// its own goes to `say`.
    fn serving(socket: PathBuf, held: Arc<Held>, tasks: Tasks, say: Say) -> Served {
        let listener = bind(&socket).expect("the socket");
        let changes = Changes::default();
        let stop = tasks.token().clone();
        let (holder, _) = Repositories::over(Arc::new(flume_fakes::FakeDriveStore::default()));
        let repositories = Arc::new(holder);
        let (reads, given, serving) = (held.clone(), repositories.clone(), tasks.clone());
        let told = changes.clone();
        let handle = tasks.spawn(move |_| async move {
            serve(listener, reads, given, told, &serving, say).await;
        });
        Served {
            socket,
            held,
            repositories,
            changes,
            stop,
            handle,
        }
    }

    pub(crate) async fn client(
        socket: &Path,
        ask: &str,
    ) -> tokio::io::Lines<BufReader<UnixStream>> {
        let mut stream = UnixStream::connect(socket).await.expect("connected");
        stream
            .write_all(format!("{{\"hello\":\"test/1\"}}\n{ask}\n").as_bytes())
            .await
            .unwrap();
        BufReader::new(stream).lines()
    }

    pub(crate) async fn line(lines: &mut tokio::io::Lines<BufReader<UnixStream>>) -> Option<Value> {
        lines
            .next_line()
            .await
            .unwrap()
            .map(|line| serde_json::from_str(&line).unwrap())
    }

    #[test]
    fn the_socket_is_named_by_its_state_folders_digest() {
        let dir = scratch("socket");
        let state = dir.join("state");
        std::fs::create_dir_all(state.join("flume")).unwrap();
        let resolved = state.join("flume").canonicalize().unwrap();
        let socket = socket_from(|name| match name {
            "XDG_STATE_HOME" => Some(state.clone().into()),
            USER_SCRATCH => Some(dir.clone().into()),
            _ => None,
        })
        .unwrap();
        assert_eq!(socket, dir.join(format!("host-{}.sock", key(&resolved))));
        let words = socket_from(|name| match name {
            "XDG_STATE_HOME" => Some(dir.join("none").into()),
            _ => None,
        })
        .unwrap_err();
        assert!(words.contains("flume host has never run"), "{words}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn asks_read_back_as_written() {
        let ask: Ask = serde_json::from_str(r#"{"ask":"status"}"#).unwrap();
        assert_eq!(ask, Ask::Status(Asked::default()));
        let ask: Ask =
            serde_json::from_str(r#"{"ask":"subscribe","place":"/p","line":true}"#).unwrap();
        assert_eq!(
            ask,
            Ask::Subscribe(Asked {
                place: Some("/p".into()),
                line: true,
                ..Asked::default()
            })
        );
        let ask: Ask =
            serde_json::from_str(r#"{"ask":"subscribe","repositories":["/r","/s"]}"#).unwrap();
        assert_eq!(
            ask,
            Ask::Subscribe(Asked {
                repositories: vec!["/r".into(), "/s".into()],
                ..Asked::default()
            })
        );
        // The asks of one store must name their drive. flume host does not read a
        // line that names none.
        let ask: Ask = serde_json::from_str(r#"{"ask":"places","drive":"drv-a"}"#).unwrap();
        assert_eq!(
            ask,
            Ask::Places {
                drive: "drv-a".into()
            }
        );
        let ask: Ask =
            serde_json::from_str(r#"{"ask":"place","drive":"drv-a","place":"p"}"#).unwrap();
        assert_eq!(
            ask,
            Ask::Place {
                drive: "drv-a".into(),
                place: "p".into()
            }
        );
        for unnamed in [
            r#"{"ask":"places"}"#,
            r#"{"ask":"places-of","places":["p"]}"#,
            r#"{"ask":"unanswered"}"#,
            r#"{"ask":"place","place":"p"}"#,
            r#"{"ask":"commit","events":[]}"#,
        ] {
            assert!(
                serde_json::from_str::<Ask>(unnamed).is_err(),
                "{unnamed} names no drive"
            );
        }
        let ask: Ask = serde_json::from_str(r#"{"ask":"read"}"#).unwrap();
        assert_eq!(ask, Ask::Read);
        let ask: Ask = serde_json::from_str(r#"{"ask":"drives"}"#).unwrap();
        assert_eq!(ask, Ask::Drives);
        assert_eq!(
            serde_json::to_value(&Ask::Commit {
                drive: "local".into(),
                events: vec![],
            })
            .unwrap(),
            json!({"ask": "commit", "drive": "local", "events": []})
        );
    }

    #[tokio::test]
    async fn a_line_names_no_repository() {
        let asked = Asked {
            line: true,
            repositories: vec!["/r".into()],
            ..Asked::default()
        };
        let held = Held::default();
        let keeper = Keeper::new(Changes::default());
        let answer = keeper.status(&held, &asked).await.to_json();
        assert!(answer.contains("names no repository"), "{answer}");
        assert!(held.reads.lock().unwrap().is_empty(), "nothing is read");
    }

    #[tokio::test]
    async fn a_status_is_one_document_then_the_end() {
        let served = served("status");
        let mut lines = client(&served.socket, r#"{"ask":"status","line":true}"#).await;
        let named = line(&mut lines).await.unwrap();
        assert_eq!(named["version"], crate::version::word());
        assert_eq!(named["protocol"], PROTOCOL);
        assert_eq!(named["pid"], std::process::id());
        assert_eq!(line(&mut lines).await.unwrap(), document(running(1)));
        assert_eq!(line(&mut lines).await, None, "flume host closed it");
        assert_eq!(
            served.held.asked.lock().unwrap().clone(),
            vec![Asked {
                line: true,
                ..Asked::default()
            }]
        );
        served.stop.cancel();
        served.handle.await.unwrap();
    }

    #[tokio::test]
    async fn the_client_reads_the_document() {
        let served = served("client");
        let socket = served.socket.clone();
        let read = tokio::task::spawn_blocking(move || status_at(&socket, &Asked::default()))
            .await
            .unwrap();
        assert_eq!(document_line(&read.unwrap()), document(running(1)));
        served.stop.cancel();
        served.handle.await.unwrap();
    }

    #[tokio::test]
    async fn a_busy_flume_host_gives_its_whole_answer() {
        // flume host holds its read until the test lets it go. So for a
        // moment after the ask, a read of the client's socket would block.
        let held = Arc::new(Held::default());
        *held.status.lock().unwrap() = running(1);
        let gate = Arc::new(tokio::sync::Notify::new());
        *held.gate.lock().unwrap() = Some(gate.clone());
        let served = serving(
            scratch("busy").join("host.sock"),
            held,
            Tasks::new(),
            quiet(),
        );
        let socket = served.socket.clone();
        let read = tokio::task::spawn_blocking(move || status_at(&socket, &Asked::default()));
        while served.held.reads.lock().unwrap().is_empty() && !read.is_finished() {
            sleep(Duration::from_millis(10)).await;
        }
        sleep(Duration::from_millis(100)).await;
        gate.notify_one();
        assert_eq!(
            document_line(&read.await.unwrap().unwrap()),
            document(running(1))
        );
        served.stop.cancel();
        served.handle.await.unwrap();
    }

    /// A client's connection on one end of a pair of sockets, which waits at
    /// most `within` for each line, and flume host's end of the pair.
    fn paired(within: Duration) -> (Lines, std::os::unix::net::UnixStream) {
        let (client, host) = std::os::unix::net::UnixStream::pair().expect("a pair of sockets");
        (
            Lines::on(client, PEER, Bounds::each(within)).expect("the client's end"),
            host,
        )
    }

    #[test]
    fn an_answer_in_parts_is_read_whole() {
        let (mut asking, mut host) = paired(WITHIN);
        let host = std::thread::spawn(move || {
            use std::io::Write as _;
            host.write_all(br#"{"document":"#).unwrap();
            std::thread::sleep(Duration::from_millis(100));
            host.write_all(b"{\"status\":{\"n\":1}}}\n").unwrap();
            host
        });
        assert_eq!(
            asking.line("its answer").unwrap(),
            json!({"document": {"status": {"n": 1}}})
        );
        host.join().unwrap();
    }

    #[test]
    fn no_answer_within_the_bound_is_refused_naming_it() {
        use std::io::Write as _;
        let (mut asking, mut host) = paired(Duration::from_millis(50));
        host.write_all(br#"{"document":"#).unwrap();
        assert_eq!(
            asking.line("its answer").unwrap_err(),
            "flume host did not give its answer within 50ms, the most a client waits on its socket"
        );
    }

    #[test]
    fn a_host_that_takes_no_ask_within_the_bound_is_refused_naming_it() {
        // The ask is larger than the pair's buffers, and flume host reads none
        // of it.
        let (mut asking, _host) = paired(Duration::from_millis(50));
        let ask = json!({ "ask": "commit", "events": "x".repeat(4 << 20) });
        assert_eq!(
            asking.send(&ask, "the ask").unwrap_err(),
            "flume host did not take the ask within 50ms, the most a client waits on its socket"
        );
    }

    #[test]
    fn a_socket_that_fails_is_refused_with_its_error() {
        let (mut asking, host) = paired(WITHIN);
        drop(host);
        let words = asking
            .send(&json!({ "hello": "test/1" }), "the hello")
            .unwrap_err();
        assert!(words.starts_with("writing to flume host: "), "{words}");
        assert!(!words.contains("within"), "{words}");
    }

    #[test]
    fn a_hello_names_the_version_the_revision_and_the_build() {
        // flume's hello to a resident gives its version, empty where its
        // package names none, its revision and its build
        // (a-tool-reads-its-version-from-the-package-that-installed-it).
        let socket = scratch("hello").join("host.sock");
        let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        let heard = std::thread::spawn(move || {
            use std::io::{BufRead as _, Write as _};
            let (mut stream, _) = listener.accept().unwrap();
            let mut hello = String::new();
            std::io::BufReader::new(stream.try_clone().unwrap())
                .read_line(&mut hello)
                .unwrap();
            stream
                .write_all(b"{\"version\":\"\",\"protocol\":1}\n")
                .unwrap();
            serde_json::from_str::<Value>(&hello).unwrap()
        });
        assert_eq!(version_at(&socket), Ok(String::new()));
        let hello = heard.join().unwrap();
        assert_eq!(
            hello,
            json!({
                "hello": format!("flume/{}", crate::version::word()),
                "revision": crate::version::REVISION,
                "build": crate::version::BUILD,
            })
        );
        assert_eq!(hello, crate::version::hello());
    }

    #[tokio::test]
    async fn flume_hosts_answer_names_its_version_revision_and_build() {
        // flume host answers a hello with its version, empty where its
        // package names none, its revision and its build, beside its
        // protocol, its pid and when it started
        // (residents-speak-json-lines-over-a-unix-socket,
        // a-tool-reads-its-version-from-the-package-that-installed-it).
        let served = served("answer");
        let mut lines = client(&served.socket, r#"{"ask":"status"}"#).await;
        let named = line(&mut lines).await.unwrap();
        let mut fields: Vec<&str> = named
            .as_object()
            .expect("the answer's fields")
            .keys()
            .map(String::as_str)
            .collect();
        fields.sort_unstable();
        assert_eq!(
            fields,
            ["build", "pid", "protocol", "revision", "since", "version"]
        );
        assert_eq!(named["version"], crate::version::word());
        assert_eq!(named["revision"], crate::version::REVISION);
        assert_eq!(named["build"], crate::version::BUILD);
        assert_eq!(named["protocol"], PROTOCOL);
        assert_eq!(named["pid"], std::process::id());
        assert!(named["since"].is_string(), "{named}");
        served.stop.cancel();
        served.handle.await.unwrap();
    }

    #[tokio::test]
    async fn the_hello_gives_flume_hosts_release() {
        let served = served("version");
        let socket = served.socket.clone();
        let named = tokio::task::spawn_blocking(move || version_at(&socket))
            .await
            .unwrap();
        assert_eq!(named.unwrap(), crate::version::word());
        served.stop.cancel();
        served.handle.await.unwrap();
        // Where nothing listens, the words name the socket, as reach_at's do.
        let socket = scratch("version-none").join("host.sock");
        let words = version_at(&socket).unwrap_err();
        assert_eq!(words, reach_at(&socket).unwrap_err());
        assert!(words.contains(&socket.display().to_string()), "{words}");
        assert!(words.contains("service manager runs flume host"), "{words}");
    }

    #[test]
    fn no_flume_host_is_named_with_its_socket() {
        let socket = scratch("none").join("host.sock");
        let words = status_at(&socket, &Asked::default()).unwrap_err();
        assert!(words.contains(&socket.display().to_string()), "{words}");
        assert!(words.contains("service manager runs flume host"), "{words}");
    }

    #[tokio::test]
    async fn an_ask_it_cannot_read_is_an_error() {
        let served = served("error");
        let mut lines = client(&served.socket, r#"{"ask":"tidy"}"#).await;
        line(&mut lines).await.unwrap();
        let error = line(&mut lines).await.unwrap();
        assert!(error["error"].as_str().unwrap().contains("tidy"), "{error}");
        assert_eq!(line(&mut lines).await, None);
        served.stop.cancel();
        served.handle.await.unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn a_subscription_gets_each_change_once() {
        let served = served("subscribe");
        let mut lines = client(&served.socket, r#"{"ask":"subscribe"}"#).await;
        line(&mut lines).await.unwrap();
        assert_eq!(line(&mut lines).await.unwrap(), document(running(1)));
        // A move with the same answer sends nothing. A move with another answer
        // sends it, and the moves within the gather make one read.
        served.changes.tell([Named::Host]);
        sleep(GATHER * 2).await;
        *served.held.status.lock().unwrap() = running(2);
        for _ in 0..5 {
            served.changes.tell([Named::Host]);
        }
        assert_eq!(line(&mut lines).await.unwrap(), document(running(2)));
        assert_eq!(
            served.held.reads.lock().unwrap().len(),
            3,
            "the first read, the unchanged one and one for the five moves"
        );
        served.stop.cancel();
        served.handle.await.unwrap();
    }

    /// The scenario "A subscription with no change for minutes".
    #[tokio::test(start_paused = true)]
    async fn a_quiet_subscription_stays_until_its_client_closes_it() {
        let served = served("quiet-subscription");
        let mut lines = client(&served.socket, r#"{"ask":"subscribe"}"#).await;
        line(&mut lines).await.unwrap();
        assert_eq!(line(&mut lines).await.unwrap(), document(running(1)));
        let quiet = timeout(WITHIN * 3, line(&mut lines)).await;
        assert!(quiet.is_err(), "nothing changed: {quiet:?}");
        *served.held.status.lock().unwrap() = running(2);
        served.changes.tell([Named::Host]);
        assert_eq!(line(&mut lines).await, Some(document(running(2))));
        // Its connection's task holds the reads until it ends.
        let holding = Arc::strong_count(&served.held);
        drop(lines);
        sleep(Duration::from_secs(1)).await;
        assert_eq!(Arc::strong_count(&served.held), holding - 1);
        served.stop.cancel();
        served.handle.await.unwrap();
    }

    #[test]
    fn asks_at_once_share_one_read_and_a_change_reads_it_again() {
        kit::run(Setup::default(), |kit| async move {
            let held = Arc::new(Held::default());
            *held.status.lock().unwrap() = running(1);
            let served = serving(
                kit.state().join("host.sock"),
                held,
                kit.tasks().scope(),
                quiet(),
            );
            let ask = json!({"ask": "status"});
            assert_eq!(answer(&served, &ask).await, Some(document(running(1))));
            assert_eq!(served.held.reads.lock().unwrap().len(), 1, "the first");
            // Changes of two places, then three asks at once. The read of the
            // first ask waits until each connection waits, and only then
            // does the clock move.
            let gate = Arc::new(tokio::sync::Notify::new());
            *served.held.gate.lock().unwrap() = Some(gate.clone());
            *served.held.status.lock().unwrap() = running(2);
            for place in ["a", "b"] {
                served.changes.tell([Named::Place(place.into())]);
            }
            let mut asks = vec![];
            for _ in 0..3 {
                asks.push(client(&served.socket, &ask.to_string()).await);
            }
            sleep(Duration::from_secs(1)).await;
            assert_eq!(
                served.held.reads.lock().unwrap()[1..],
                [PartsAsked {
                    places: PlacesAsked::These(BTreeSet::from(["a".into(), "b".into()])),
                    host: true,
                    ..PartsAsked::default()
                }],
                "one read in flight, of the two places"
            );
            *served.held.gate.lock().unwrap() = None;
            gate.notify_one();
            for mut lines in asks {
                line(&mut lines).await.expect("its hello");
                assert_eq!(line(&mut lines).await, Some(document(running(2))));
            }
            // An ask with no change since gets its answer from what is kept.
            *served.held.status.lock().unwrap() = running(3);
            assert_eq!(answer(&served, &ask).await, Some(document(running(2))));
            assert_eq!(served.held.reads.lock().unwrap().len(), 2);
        });
    }

    /// settling's three asks of one status after one message: each answer
    /// holds the message, and the status is read once for the three. The
    /// status that was kept before the message serves none of them. The same
    /// ask while an act and a settle are held is in
    /// `tests/profiles/held_status.rs`.
    #[test]
    fn a_status_ask_takes_in_each_message_that_stands_for_asks_at_once() {
        kit::run(Setup::default(), |kit| async move {
            let held = Arc::new(Held::default());
            let served = serving(
                kit.state().join("host.sock"),
                held.clone(),
                kit.tasks().scope(),
                quiet(),
            );
            let ask = json!({"ask": "status"});
            assert_eq!(
                answer(&served, &ask).await,
                Some(document(HostStatus::default()))
            );
            assert_eq!(held.reads.lock().unwrap().len(), 1);

            let gate = Arc::new(tokio::sync::Notify::new());
            *held.gate.lock().unwrap() = Some(gate.clone());
            held.standing.lock().unwrap().push("started".into());
            let mut asks = vec![];
            for _ in 0..3 {
                asks.push(client(&served.socket, &ask.to_string()).await);
            }
            // The clock moves only once each ask waits: one for its read, and
            // two for that same read.
            sleep(Duration::from_secs(1)).await;
            assert_eq!(held.reads.lock().unwrap().len(), 2, "one read in flight");
            *held.gate.lock().unwrap() = None;
            gate.notify_one();
            for mut lines in asks {
                line(&mut lines).await.expect("its hello");
                assert_eq!(
                    line(&mut lines).await,
                    Some(document(HostStatus {
                        terminal_kept: vec!["started".into()],
                        ..HostStatus::default()
                    }))
                );
            }
            assert_eq!(held.reads.lock().unwrap().len(), 2, "the status's reads");
            assert_eq!(*held.taken.lock().unwrap(), 1, "the messages taken in");
        });
    }

    #[test]
    fn the_stamp_moves_with_the_held_state_alone() {
        kit::run(Setup::default(), |kit| async move {
            let state = kit.state().to_path_buf();
            let write = |path: &str, words: &str| {
                let path = state.join(path);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, words).unwrap();
            };
            write("places/one.json", "{}");
            let first = Stamp::of(&state);
            write("flume.log", "a line");
            write("places/one.lock", "");
            write(
                &format!("{}/flume_local/log", crate::profiles::DRIVE_STORES),
                "an event",
            );
            assert_eq!(Stamp::of(&state), first, "the log, a lock and the stores");
            write("places/one.json", r#"{"started":"yes"}"#);
            assert_ne!(Stamp::of(&state), first, "a write to the held state");
        });
    }

    /// The scenario "A change that names nothing": what each source of a
    /// change names.
    #[test]
    fn a_change_names_its_parts() {
        use crate::resident::Opened;
        use flume_conformance::engine::world::{launch, launched, World};
        use notify::event::{DataChange, EventKind, Flag, ModifyKind};
        let changes = Changes::default();
        let opened = Opened::telling(changes.clone());
        let told = |act: &dyn Fn()| {
            let before = changes.subscribe();
            let mark = changes.mark();
            act();
            assert!(before.has_changed().unwrap(), "whoever follows hears it");
            changes.since(mark)
        };
        let opens = told(&|| {
            opened.fill(
                "local",
                Ok(Arc::new(flume_fakes::FakeDriveStore::default())),
            );
        });
        assert_eq!(opens, BTreeSet::from([Named::Everything]), "a store opens");
        let shuts = told(&|| opened.fill("local", Err("gone".into())));
        assert_eq!(shuts, BTreeSet::from([Named::Everything]), "a store shuts");
        let mark = changes.mark();
        opened.fill("local", Err("still gone".into()));
        assert_eq!(changes.since(mark), BTreeSet::new(), "it stays shut");

        opened.fill(
            "local",
            Ok(Arc::new(flume_fakes::FakeDriveStore::default())),
        );
        let world = World::new();
        launched(&world.engine.launch(&launch("fix", "one", Some("x")))).expect("the launch");
        let events = world.drive.events();
        let place = events[0].place().expect("a launch names its place");
        let store = opened.store("local");
        let commits = |events: &[Event]| {
            told(&|| {
                store.commit(events).expect("the store takes them");
            })
        };
        assert_eq!(
            commits(&events[..1]),
            BTreeSet::from([Named::Place(place.to_string())]),
            "a commit of a place"
        );
        let now = flume_seams::Host::now(&*world.host);
        let offer = flume_conformance::engine::world::Offer::new("launch-a", 1, now + 60).event();
        assert_eq!(offer.place(), None);
        assert_eq!(commits(&[offer]), BTreeSet::from([Named::Host]), "of none");

        let state = PathBuf::from("/state/flume");
        let write = EventKind::Modify(ModifyKind::Data(DataChange::Any));
        let at = |path: &str| {
            let event = notify::Event::new(write).add_path(state.join(path));
            named_by(&event, std::slice::from_ref(&state))
        };
        assert_eq!(
            at("places/h%one/messages/a.json"),
            BTreeSet::from([Named::Place("h%one".into())]),
            "a file in a place's folder"
        );
        for path in ["places/host/text", "resident/run"] {
            assert_eq!(at(path), BTreeSet::from([Named::Host]), "{path}");
        }
        let lost = notify::Event::new(EventKind::Other).set_flag(Flag::Rescan);
        assert_eq!(
            named_by(&lost, &[state]),
            BTreeSet::from([Named::Everything]),
            "events that were lost"
        );
    }

    /// The scenario "Only an age grew".
    #[test]
    fn an_age_that_grew_sends_no_document() {
        use crate::kept_status::tests::{copy, NAMED};
        use crate::resident::Opened;
        use flume_conformance::engine::world::{launch, launched, World, REPOSITORY};
        kit::run(Setup::default(), |kit| async move {
            let world = Arc::new(World::new());
            let one = launched(&world.engine.launch(&launch("fix", "one", Some("x"))));
            let one = Named::Place(one.expect("the launch").place.0);
            world.git.init(NAMED, "main");
            crate::kept_status::tests::binding_at(&world, NAMED);
            for repository in [REPOSITORY, NAMED] {
                let copies = copy(&world, "origin", 5);
                world.queue.set_copies(repository, copies);
            }
            let changes = Changes::default();
            let (asks, _led) = tokio::sync::mpsc::unbounded_channel();
            let cores = world.clone();
            let tasks = kit.tasks().scope();
            let opened = Arc::new(Opened::telling(changes.clone()));
            let build: crate::commands::Build = Arc::new(move || Ok(cores.engine()));
            let reads = Arc::new(CoreReads::with_store(build, tasks.clone(), asks, opened));
            let socket = kit.state().join("host.sock");
            let listener = bind(&socket).expect("the socket");
            let records = Arc::new(flume_fakes::FakeDriveStore::default());
            let given = Arc::new(Repositories::over(records).0);
            let (serving, told) = (tasks.clone(), changes.clone());
            tasks.spawn(move |_| async move {
                serve(listener, reads, given, told, &serving, quiet()).await;
            });
            let ages = |document: &Value| {
                let status = &document["document"]["status"];
                let place = &status["places"][0]["copies"];
                let repository = &status["repositories"][0]["copies"];
                [place, repository].map(|copies| {
                    let copies = copies.get("read").unwrap_or(copies);
                    copies[0]["age"].as_u64()
                })
            };
            let asked = |ask: &str| json!({"ask": ask, "repositories": [NAMED]}).to_string();
            let mut lines = client(&socket, &asked("subscribe")).await;
            line(&mut lines).await.expect("its hello");
            let first = line(&mut lines).await.expect("the first document");
            assert_eq!(ages(&first), [Some(5); 2], "{first}");

            world.host.advance(30);
            changes.tell([one.clone()]);
            let sent = tokio::time::timeout(GATHER * 5, line(&mut lines)).await;
            assert!(sent.is_err(), "only the ages grew: {sent:?}");
            // Put together anew, so tokio's clock adds nothing to the ages.
            changes.tell([one]);
            let mut lines = client(&socket, &asked("status")).await;
            line(&mut lines).await.expect("its hello");
            let now = line(&mut lines).await.expect("the status");
            assert_eq!(ages(&now), [Some(35); 2], "{now}");
            crate::resident::end(&tasks).await;
        });
    }

    #[test]
    fn a_read_of_the_held_state_changes_nothing() {
        // On Linux, inotify reports each open and read of a file. Each read of the
        // held state opens the places' documents. When such an event counted as a
        // change, the lead ran again with no end, and a `store` ask waited on it
        // (residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).
        use notify::event::{
            AccessKind, AccessMode, CreateKind, DataChange, EventKind, ModifyKind, RemoveKind,
            RenameMode,
        };
        let state = PathBuf::from("/state/flume");
        let roots = [state.clone()];
        let at = |kind: EventKind, path: &str| {
            let event = notify::Event::new(kind).add_path(state.join(path));
            !named_by(&event, &roots).is_empty()
        };
        let document = "places/one.json";
        for read in [
            AccessKind::Any,
            AccessKind::Read,
            AccessKind::Open(AccessMode::Any),
            AccessKind::Open(AccessMode::Read),
            AccessKind::Close(AccessMode::Read),
            AccessKind::Other,
        ] {
            assert!(!at(EventKind::Access(read), document), "{read:?}");
        }
        for change in [
            EventKind::Create(CreateKind::File),
            EventKind::Modify(ModifyKind::Data(DataChange::Any)),
            EventKind::Modify(ModifyKind::Name(RenameMode::To)),
            EventKind::Remove(RemoveKind::File),
            EventKind::Access(AccessKind::Close(AccessMode::Write)),
        ] {
            assert!(at(change, document), "{change:?}");
        }
        let write = EventKind::Modify(ModifyKind::Data(DataChange::Any));
        assert!(!at(write, "flume.log"), "the log");
        assert!(!at(write, "places/one.lock"), "a lock");
        let store = format!("{}/flume_local/eventlog.db", crate::profiles::DRIVE_STORES);
        assert!(!at(write, &store), "flume's store");
    }

    /// Asks `ask` of `served` and reads the answer: the `taken` line, and then
    /// the end of the connection.
    async fn taken(served: &Served, ask: &str) {
        let mut lines = client(&served.socket, ask).await;
        line(&mut lines).await.unwrap();
        assert_eq!(line(&mut lines).await.unwrap(), json!({"taken": true}));
        assert_eq!(line(&mut lines).await, None, "flume host closed it");
    }

    #[tokio::test(start_paused = true)]
    async fn a_settle_is_taken_then_settled_with_no_read_of_the_agent() {
        let served = served("settle");
        let began = Instant::now();
        taken(&served, r#"{"ask":"settle","place":"/p"}"#).await;
        served.held.settled.notified().await;
        assert_eq!(
            served.held.settles.lock().unwrap().clone(),
            vec![("/p".to_string(), false, began)]
        );
        assert!(served.held.quiet_reads.lock().unwrap().is_empty());
        served.stop.cancel();
        served.handle.await.unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn a_settle_on_quiet_waits_for_the_agents_quiet() {
        let served = served("on-quiet");
        *served.held.quiet_at.lock().unwrap() = Some(3);
        let began = Instant::now();
        taken(&served, r#"{"ask":"settle","place":"/p","on_quiet":true}"#).await;
        served.held.settled.notified().await;
        let reads: Vec<Duration> = served
            .held
            .quiet_reads
            .lock()
            .unwrap()
            .iter()
            .map(|(place, at)| {
                assert_eq!(place, "/p");
                *at - began
            })
            .collect();
        assert_eq!(reads, [0, 1, 2].map(Duration::from_secs));
        assert_eq!(
            served.held.settles.lock().unwrap().clone(),
            vec![("/p".to_string(), true, began + QUIET_EVERY * 2)]
        );
        served.stop.cancel();
        served.handle.await.unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn an_agent_never_quiet_is_settled_at_the_bound() {
        let served = served("never-quiet");
        let began = Instant::now();
        taken(&served, r#"{"ask":"settle","place":"/p","on_quiet":true}"#).await;
        served.held.settled.notified().await;
        assert_eq!(
            served.held.settles.lock().unwrap().clone(),
            vec![("/p".to_string(), true, began + ON_QUIET_WITHIN)]
        );
        served.stop.cancel();
        served.handle.await.unwrap();
    }

    #[tokio::test(start_paused = true)]
    async fn a_stop_during_the_wait_for_quiet_settles_nothing() {
        let served = served("stopped");
        taken(&served, r#"{"ask":"settle","place":"/p","on_quiet":true}"#).await;
        sleep(QUIET_EVERY * 5).await;
        assert!(!served.held.quiet_reads.lock().unwrap().is_empty());
        served.stop.cancel();
        served.handle.await.unwrap();
        assert!(
            served.held.settles.lock().unwrap().is_empty(),
            "no settle after the stop"
        );
    }

    #[tokio::test]
    async fn the_client_asks_a_settle() {
        let served = served("settle-client");
        let socket = served.socket.clone();
        let asked = Settling {
            place: "/p".into(),
            on_quiet: false,
        };
        tokio::task::spawn_blocking(move || settle_at(&socket, &asked))
            .await
            .unwrap()
            .expect("flume host took the settle");
        served.held.settled.notified().await;
        assert_eq!(served.held.settles.lock().unwrap()[0].0, "/p");
        served.stop.cancel();
        served.handle.await.unwrap();
    }

    #[test]
    fn a_hooks_settle_ask_ends_at_its_moment() {
        // flume host accepts the connection and answers nothing.
        let socket = scratch("settle-silent").join("host.sock");
        let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        let accepted = std::thread::spawn(move || listener.accept().unwrap());
        let asked = Settling {
            place: "/p".into(),
            on_quiet: false,
        };
        let began = std::time::Instant::now();
        let words = settle_within(&socket, &asked, Duration::from_millis(300)).unwrap_err();
        let took = began.elapsed();
        assert_eq!(
            words,
            "flume host did not give its hello within 300ms, the most a client waits on its socket"
        );
        assert!(
            took >= Duration::from_millis(300) && took < Duration::from_secs(5),
            "the ask ended after {took:?}"
        );
        drop(accepted.join().unwrap());
    }

    /// command-line's "A read with a control": a `read` ask gives the
    /// document of the stores. flume host serves the store of `local`,
    /// which holds one place, a `pause` of `work` answered done and a request
    /// to merge with its status, and the empty store of an attached drive.
    /// The socket's client reads the controls and the requests from it.
    #[test]
    fn a_read_gives_the_stores_document() {
        kit::run(Setup::default(), |kit| async move {
            let place = a_place(ONE, "fix/store-drives");
            let mut pause = flume_seams::ControlFacts {
                id: "ctl-pause".into(),
                act: flume_seams::ControlActFacts::Pause {
                    stream: "work".into(),
                },
                at: "2026-12-11T09:00:00Z".into(),
                answers: vec![],
            };
            let answer = flume_seams::ControlAnswerFacts {
                done: true,
                words: Some("the stream work is paused for local's places on this host".into()),
                host: None,
                at: "2026-12-11T09:00:05Z".into(),
            };
            let local = Arc::new(flume_fakes::FakeDriveStore::new("flume_local"));
            let head = "056c3fe5cfcbc85096f914c1e68d74ea88856225";
            let queued = flume_seams::MergeStatusFacts {
                status: flume_seams::MergeStatusWord::Queued,
                place: Some(ONE.into()),
                active_places: vec![],
                head: Some(head.into()),
                reason: None,
                at: "2026-12-27T10:01:00Z".into(),
            };
            local.seed(&[
                launch_of(&place),
                pause.asked_event(),
                pause.answered_event(&answer),
                flume_seams::merge_requested_event("lch-1", 1, head, "2026-12-27T10:00:00Z"),
                queued.event("lch-1", 1),
            ]);
            let request = flume_seams::MergeRequestFacts {
                launch: "lch-1".into(),
                request_number: 1,
                head: Some(head.into()),
                at: "2026-12-27T10:00:00Z".into(),
                canceled: false,
                open: false,
                statuses: vec![queued],
            };
            pause.answers = vec![answer];
            let held = Arc::new(Held::default());
            held.hold("local", local);
            held.hold(
                "drv-a",
                Arc::new(flume_fakes::FakeDriveStore::new("flume_drv-a")),
            );
            let served = serving(
                kit.state().join("host.sock"),
                held,
                kit.tasks().scope(),
                quiet(),
            );
            let mut lines = client(&served.socket, r#"{"ask":"read"}"#).await;
            let named = line(&mut lines).await.unwrap();
            assert_eq!(named["protocol"], PROTOCOL);
            assert_eq!(
                line(&mut lines).await.unwrap(),
                json!({"document": {
                    "stores": [
                        {
                            "store": "flume_drv-a",
                            "drive": "drv-a",
                            "places": [],
                            "controls": [],
                            "merge_requests": [],
                            "sync": {"backend": "none"},
                        },
                        {
                            "store": "flume_local",
                            "drive": "local",
                            "places": [place],
                            "controls": [pause],
                            "merge_requests": [request],
                            "sync": {"backend": "none"},
                        },
                    ],
                    "closed": [],
                    "host": {"store": "flume_host", "sync": {"backend": "none"}},
                }})
            );
            assert_eq!(line(&mut lines).await, None, "flume host closed it");
            let drive = SocketDrive::new(Ok(served.socket.clone()), "local");
            let read = kit
                .tasks()
                .core(move |_| (drive.controls(), drive.merge_requests()))
                .await;
            assert_eq!(read, (Ok(vec![pause]), Ok(vec![request])));
        });
    }

    /// A message's `v4.Delivery` to `east/planner`, as a message's act
    /// records it.
    fn a_message() -> Event {
        let Ok(weir_delivery::Recorded::Add(delivery)) = weir_delivery::record(
            &[],
            "message/east/planner/0a1b2c3d",
            "ops messages:\nthe nightly job failed",
            &["east/planner"],
            "2026-12-13T09:20:00Z",
            604_800,
        ) else {
            panic!("the message was not recorded")
        };
        flume_seams::event_of_delivery(&delivery.into()).expect("a delivery's event")
    }

    /// A member's control that pauses the stream `work`, as it was asked,
    /// and this host's answer of it, which a store takes once.
    fn an_answered_pause() -> (Event, Event) {
        let asked = flume_seams::ControlFacts {
            id: "ctl-pause".into(),
            act: flume_seams::ControlActFacts::Pause {
                stream: "work".into(),
            },
            at: "2026-12-11T09:00:00Z".into(),
            answers: vec![],
        };
        let answer = flume_seams::ControlAnswerFacts {
            done: true,
            words: None,
            host: Some("this".into()),
            at: "2026-12-11T09:00:01Z".into(),
        };
        (asked.asked_event(), asked.answered_event(&answer))
    }

    /// command-line's "A read of a host's stores": the document of a
    /// `read` gives the store of the host apart, under `host`, with its id
    /// and its sync, and its `stores` hold `local`'s store alone, with its
    /// place (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
    #[test]
    fn a_read_gives_the_store_of_the_host_apart() {
        kit::run(Setup::default(), |kit| async move {
            let place = a_place(ONE, "fix/store-drives");
            let (served, _) = over_a_store(&kit, std::slice::from_ref(&place));
            let host = Arc::new(flume_fakes::FakeDriveStore::new("flume_host"));
            host.seed(&[a_message()]);
            served.held.hold_host(host);
            let document = answer(&served, &json!({"ask": "read"}))
                .await
                .expect("the document");
            let document = &document["document"];
            assert_eq!(
                document["host"],
                json!({"store": "flume_host", "sync": {"backend": "none"}}),
                "{document}"
            );
            assert_eq!(
                document["stores"],
                json!([{
                    "store": "flume_local",
                    "drive": "local",
                    "places": [place],
                    "controls": [],
                    "merge_requests": [],
                    "sync": {"backend": "none"},
                }]),
                "{document}"
            );
            assert_eq!(document["closed"], json!([]), "{document}");
        });
    }

    /// drive-stores' "Asks over the store of the host": a `commit` ask that
    /// names `host` commits a message's delivery to the store of the host,
    /// the `drives` ask answers `local` alone, and a `deliveries` ask gives
    /// the delivery for `host` and none for `local`; the socket's store of
    /// `host` asks as the store of the host
    /// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
    #[test]
    fn the_store_of_the_host_is_listed_as_no_drive() {
        kit::run(Setup::default(), |kit| async move {
            let (served, local) = over_a_store(&kit, &[]);
            let host = Arc::new(flume_fakes::FakeDriveStore::new("flume_host"));
            served.held.hold_host(host.clone());
            let message = a_message();
            assert_eq!(
                answer(
                    &served,
                    &json!({"ask": "commit", "drive": "host", "events": [message]})
                )
                .await,
                Some(json!({"committed": 1}))
            );
            assert_eq!(host.events(), vec![message.clone()]);
            assert_eq!(local.events(), vec![], "local's events");
            assert_eq!(
                answer(&served, &json!({"ask": "drives"})).await,
                Some(json!({"drives": ["local"]}))
            );
            let given = |drive: &str| {
                let served = &served;
                let drive = drive.to_string();
                async move {
                    answer(
                        served,
                        &json!({"ask": "deliveries", "drive": drive, "after": 0}),
                    )
                    .await
                    .expect("an answer")["deliveries"]
                        .as_array()
                        .map(Vec::len)
                }
            };
            assert_eq!(given("host").await, Some(1), "the host's deliveries");
            assert_eq!(given("local").await, Some(0), "local's deliveries");
            let drives = SocketDrives::new(Ok(served.socket.clone()));
            let (id, drives_read, deliveries) = kit
                .tasks()
                .core(move |_| {
                    let host = drives.store(flume_seams::HOST_STORE);
                    (
                        host.id().to_string(),
                        drives.drives(),
                        host.deliveries(0).map(|given| given.events.len()),
                    )
                })
                .await;
            assert_eq!(id, "flume_host");
            assert_eq!(drives_read, Ok(vec!["local".to_string()]));
            assert_eq!(deliveries, Ok(1));
        });
    }

    /// The document of a `read` gives each open store's sync as the store
    /// gives it: none for `local`'s, which has no backend, and each part of
    /// the cloud's for `drv-a`'s.
    #[test]
    fn a_read_gives_each_stores_sync() {
        kit::run(Setup::default(), |kit| async move {
            let held = Arc::new(Held::default());
            held.hold(
                "local",
                Arc::new(flume_fakes::FakeDriveStore::new("flume_local")),
            );
            let synced = Arc::new(flume_fakes::FakeDriveStore::new("flume_drv-a"));
            synced.set_sync(flume_seams::StoreSync::Cloud(flume_seams::CloudSync {
                connected: false,
                waiting: 2,
                last_error: Some(flume_seams::SyncFailure {
                    words: "the cloud refused the push".into(),
                    at: flume_seams::rfc3339_read("2026-12-07T10:00:00Z").unwrap(),
                }),
                token_refusal: Some("the store is not the host's".into()),
            }));
            held.hold("drv-a", synced);
            let served = serving(
                kit.state().join("host.sock"),
                held,
                kit.tasks().scope(),
                quiet(),
            );
            let mut lines = client(&served.socket, r#"{"ask":"read"}"#).await;
            line(&mut lines).await.unwrap();
            let document = line(&mut lines).await.unwrap();
            let syncs: Vec<(&Value, &Value)> = document["document"]["stores"]
                .as_array()
                .unwrap_or_else(|| panic!("no stores: {document}"))
                .iter()
                .map(|store| (&store["store"], &store["sync"]))
                .collect();
            assert_eq!(
                syncs,
                vec![
                    (
                        &json!("flume_drv-a"),
                        &json!({
                            "backend": "cloud",
                            "connected": false,
                            "waiting": 2,
                            "last_error": {
                                "words": "the cloud refused the push",
                                "at": "2026-12-07T10:00:00Z",
                            },
                            "token_refusal": "the store is not the host's",
                        })
                    ),
                    (&json!("flume_local"), &json!({"backend": "none"})),
                ],
                "{document}"
            );
        });
    }

    /// A place launched on `branch`, as the store gives it.
    fn a_place(id: &str, branch: &str) -> PlaceFacts {
        PlaceFacts::launched(
            id,
            None,
            flume_seams::LaunchFacts {
                name: "store-drives".into(),
                kind: "flume/fix@2".into(),
                repository: None,
                branch: branch.into(),
                base: "main".into(),
                launched_at: "2026-11-30T09:15:00Z".into(),
                stream: Some(flume_seams::DEFAULT_STREAM.into()),
                priority: Some(0),
                launch_id: None,
                elaboration: None,
            },
        )
    }

    const ONE: &str = "0af7651916cd43dd8448eb211c80319c";
    const TWO: &str = "4bf92f3577b34da6a3ce929d0e0e4736";

    /// flume host served in the kit over a fake store of `local` that holds
    /// `places`.
    fn over_a_store(
        kit: &kit::Kit,
        places: &[PlaceFacts],
    ) -> (Served, Arc<flume_fakes::FakeDriveStore>) {
        let store = Arc::new(flume_fakes::FakeDriveStore::new("flume_local"));
        let launches: Vec<Event> = places.iter().map(launch_of).collect();
        store.seed(&launches);
        let held = Arc::new(Held::default());
        held.hold("local", store.clone());
        let served = serving(
            kit.state().join("host.sock"),
            held,
            kit.tasks().scope(),
            quiet(),
        );
        (served, store)
    }

    /// The answer flume host gives `ask`, past its hello.
    async fn answer(served: &Served, ask: &Value) -> Option<Value> {
        let mut lines = client(&served.socket, &ask.to_string()).await;
        line(&mut lines).await.expect("its hello");
        let answer = line(&mut lines).await;
        assert_eq!(line(&mut lines).await, None, "flume host closed it");
        answer
    }

    /// A `place` ask gives the facts of that one place, and `null` for a
    /// place that the store does not hold. A `place` ask that names no drive
    /// gets an error. No ask runs the lead.
    #[test]
    fn a_read_of_a_place_gives_its_facts_alone() {
        kit::run(Setup::default(), |kit| async move {
            let (one, two) = (a_place(ONE, "fix/one"), a_place(TWO, "fix/two"));
            let (served, _) = over_a_store(&kit, &[one.clone(), two]);
            assert_eq!(
                answer(
                    &served,
                    &json!({"ask": "place", "drive": "local", "place": ONE})
                )
                .await,
                Some(json!({ "place": one }))
            );
            assert_eq!(
                answer(
                    &served,
                    &json!({"ask": "place", "drive": "local", "place": "ffffffffffffffffffffffffffffffff"})
                )
                .await,
                Some(json!({ "place": null }))
            );
            let refused = answer(&served, &json!({"ask": "place", "place": ONE}))
                .await
                .expect("an answer");
            assert!(refused["error"].is_string(), "{refused}");
            assert_eq!(*served.held.led.lock().unwrap(), 0, "the lead's runs");
        });
    }

    #[test]
    fn a_read_of_every_place_runs_no_lead() {
        kit::run(Setup::default(), |kit| async move {
            let (one, two) = (a_place(ONE, "fix/one"), a_place(TWO, "fix/two"));
            let (served, _) = over_a_store(&kit, &[one.clone(), two.clone()]);
            assert_eq!(
                answer(&served, &json!({"ask": "places", "drive": "local"})).await,
                Some(json!({ "places": [one, two] }))
            );
            assert_eq!(*served.held.led.lock().unwrap(), 0, "the lead's runs");
        });
    }

    /// merge-requests' "A read ask": a read of every place of a store that
    /// holds an open request to merge does no request, so the store holds no
    /// status of it.
    #[test]
    fn a_read_of_every_place_does_no_merge_request() {
        kit::run(Setup::default(), |kit| async move {
            let one = a_place(ONE, "fix/one");
            let (served, store) = over_a_store(&kit, std::slice::from_ref(&one));
            store.seed(&[flume_seams::merge_requested_event(
                "lch-none",
                1,
                "056c3fe5cfcbc85096f914c1e68d74ea88856225",
                "2026-12-27T10:00:00Z",
            )]);
            assert_eq!(
                answer(&served, &json!({"ask": "places", "drive": "local"})).await,
                Some(json!({ "places": [one] }))
            );
            assert_eq!(*served.held.led.lock().unwrap(), 0, "the lead's runs");
            let requests = store.merge_requests().expect("the store's requests");
            assert_eq!(requests.len(), 1);
            assert!(requests[0].open, "{requests:?}");
            assert_eq!(requests[0].statuses, vec![], "its statuses");
        });
    }

    #[test]
    fn a_commit_ask_commits_through_the_open_store() {
        kit::run(Setup::default(), |kit| async move {
            let (served, store) = over_a_store(&kit, &[]);
            let (control, answered) = an_answered_pause();
            store.seed(std::slice::from_ref(&control));
            let ask = json!({"ask": "commit", "drive": "local", "events": [answered]});
            assert_eq!(answer(&served, &ask).await, Some(json!({ "committed": 1 })));
            assert_eq!(answer(&served, &ask).await, Some(json!({ "committed": 0 })));
            assert_eq!(store.events(), vec![control, answered.clone()]);
            // A commit that names no drive is refused, and commits nothing.
            let refused = answer(&served, &json!({"ask": "commit", "events": [answered]}))
                .await
                .expect("an answer");
            assert!(refused["error"].is_string(), "{refused}");
            assert_eq!(store.commits().len(), 2, "the commits asked of the store");
        });
    }

    /// seam-contracts' "Through flume host's socket": a `v4.Delivery`
    /// committed to `local` through flume host's socket is given by a
    /// `deliveries` ask naming `local` after 0 with the number the store
    /// gave it, as the open store gives it; after its number, nothing; and
    /// each line reads back through the socket's client as the store gave
    /// it (a-reader-keeps-its-own-position).
    #[test]
    fn a_deliveries_ask_gives_the_stores_delivery_events() {
        kit::run(Setup::default(), |kit| async move {
            let (served, store) = over_a_store(&kit, &[a_place(ONE, "fix/one")]);
            let weir_delivery::Recorded::Add(delivery) = weir_delivery::record(
                &[],
                "fix--one/0a1b2c3d/over/dropped",
                "fix--one dropped",
                &["ops"],
                "2026-11-30T09:20:00Z",
                604_800,
            )
            .expect("recorded") else {
                panic!("a first record held its key");
            };
            let event = flume_seams::event_of_delivery(&delivery.into()).expect("its event");
            let ask = json!({"ask": "commit", "drive": "local", "events": [event]});
            assert_eq!(answer(&served, &ask).await, Some(json!({ "committed": 1 })));
            let given = store.deliveries(0).expect("the open store's deliveries");
            assert_eq!((given.events.len(), given.settled), (1, 2));
            assert_eq!(given.events[0].number.get(), 2, "the store's number");
            let lines: Vec<Value> = given.events.iter().map(numbered_line).collect();
            assert_eq!(
                answer(
                    &served,
                    &json!({"ask": "deliveries", "drive": "local", "after": 0})
                )
                .await,
                Some(json!({ "deliveries": lines, "settled": 2 }))
            );
            assert_eq!(
                answer(
                    &served,
                    &json!({"ask": "deliveries", "drive": "local", "after": 2})
                )
                .await,
                Some(json!({ "deliveries": [], "settled": 2 }))
            );
            assert_eq!(
                lines.iter().map(numbered_of).collect::<Result<Vec<_>, _>>(),
                Ok(given.events),
                "each line read back as the store gave it"
            );
            let refused = answer(
                &served,
                &json!({"ask": "deliveries", "drive": "elsewhere", "after": 0}),
            )
            .await
            .expect("an answer");
            assert!(refused["error"].is_string(), "{refused}");
        });
    }

    /// seam-contracts' "Through flume host's socket": a place's launch and
    /// its end in the store of `local` are given
    /// by a `launches` ask naming `local` after 0 with the numbers the store
    /// gave them, as the open store gives them, with no run of the lead;
    /// after the launch's number, the end alone; each line reads back
    /// through the socket's client as the store gave it; and a drive flume
    /// host does not serve is refused (a-reader-keeps-its-own-position).
    #[test]
    fn a_launches_ask_gives_the_stores_launch_and_end_events() {
        kit::run(Setup::default(), |kit| async move {
            let (served, store) = over_a_store(&kit, &[]);
            let mut place = a_place(ONE, "fix/one");
            let launched = launch_of(&place);
            place.ended = Some(flume_seams::EndedFacts {
                outcome: "dropped".into(),
                commit: None,
                ended_at: "2026-11-30T09:25:00Z".into(),
                launch_id: None,
                reason: None,
                head: None,
            });
            let ended = place.ended_event().expect("its end");
            assert_eq!(store.commit(&[launched.clone(), ended.clone()]), Ok(2));
            let given = store.launches(0).expect("the open store's launches");
            assert_eq!(
                given
                    .iter()
                    .map(|numbered| (numbered.number, numbered.event.clone()))
                    .collect::<Vec<_>>(),
                vec![(1, launched), (2, ended)],
                "the store's numbers"
            );
            let lines: Vec<Value> = given.iter().map(event_line).collect();
            assert_eq!(
                answer(
                    &served,
                    &json!({"ask": "launches", "drive": "local", "after": 0})
                )
                .await,
                Some(json!({ "launches": lines }))
            );
            assert_eq!(
                answer(
                    &served,
                    &json!({"ask": "launches", "drive": "local", "after": given[0].number})
                )
                .await,
                Some(json!({ "launches": [lines[1]] }))
            );
            assert_eq!(
                lines.iter().map(event_of).collect::<Result<Vec<_>, _>>(),
                Ok(given),
                "each line read back as the store gave it"
            );
            let refused = answer(
                &served,
                &json!({"ask": "launches", "drive": "elsewhere", "after": 0}),
            )
            .await
            .expect("an answer");
            assert!(refused["error"].is_string(), "{refused}");
            assert_eq!(*served.held.led.lock().unwrap(), 0, "the lead's runs");
        });
    }

    /// seam-contracts' "A claim through the seam" over flume host's socket:
    /// the claims scenario runs through the socket's client, and a claim of
    /// a delivery for `ops` that stands refuses a second, a `claims` ask of
    /// each kind answering as flume host's claims hold them
    /// (flume-host-holds-the-claims-of-hand-overs-in-flight).
    #[test]
    fn a_claims_ask_refuses_a_claim_that_stands() {
        kit::run(Setup::default(), |kit| async move {
            let (served, _) = over_a_store(&kit, &[]);
            let claim = json!({
                "drive": "local", "key": "fix--one/0a1b2c3d/over/dropped",
                "recipient": "ops", "at": 100, "sending": true,
            });
            let ask = json!({"ask": "claims", "op": "claim", "claims": [claim]});
            assert_eq!(
                answer(&served, &ask).await,
                Some(json!({ "claims": [claim] }))
            );
            assert_eq!(answer(&served, &ask).await, Some(json!({ "claims": [] })));
            let which =
                json!({"key": "fix--one/0a1b2c3d/over/dropped", "recipient": "ops", "at": 100});
            assert_eq!(
                answer(
                    &served,
                    &json!({"ask": "claims", "op": "answered", "which": [which]})
                )
                .await,
                Some(json!({ "taken": true }))
            );
            let mut answered = claim.clone();
            answered["sending"] = false.into();
            assert_eq!(
                answer(&served, &json!({"ask": "claims", "op": "read"})).await,
                Some(json!({ "claims": [answered] }))
            );
            assert_eq!(
                answer(
                    &served,
                    &json!({"ask": "claims", "op": "release", "which": [which]})
                )
                .await,
                Some(json!({ "taken": true }))
            );
            assert_eq!(
                answer(&served, &json!({"ask": "claims", "op": "read"})).await,
                Some(json!({ "claims": [] }))
            );
            struct OverTheSocket(std::path::PathBuf);
            impl flume_conformance::seams::claims::ClaimsHarness for OverTheSocket {
                fn seam(&self) -> Arc<dyn flume_seams::Claims> {
                    Arc::new(SocketClaims::new(Ok(self.0.clone())))
                }
            }
            let socket = served.socket.clone();
            kit.tasks()
                .core(move |_| {
                    flume_conformance::scenario::pass_all(
                        "claims over flume host's socket",
                        &flume_conformance::seams::claims::scenarios(),
                        || OverTheSocket(socket.clone()),
                    );
                })
                .await;
        });
    }

    /// A `commit` ask with an event of a place is refused whole, naming the
    /// place, and the store is asked for nothing: the place's queue alone
    /// writes its events (flume-host-decides-each-places-events-in-turn).
    #[test]
    fn a_commit_ask_takes_no_event_that_a_places_queue_writes() {
        kit::run(Setup::default(), |kit| async move {
            let (served, store) = over_a_store(&kit, &[]);
            let launched = launch_of(&a_place(ONE, "fix/one"));
            let refused = answer(
                &served,
                &json!({"ask": "commit", "drive": "local", "events": [a_message(), launched]}),
            )
            .await
            .expect("an answer");
            let words = refused["error"].as_str().expect("an error line");
            assert!(words.contains(ONE), "{refused}");
            assert_eq!(store.commits().len(), 0, "the commits asked of the store");
        });
    }

    #[test]
    fn the_socket_drive_reads_and_commits_through_flume_host() {
        kit::run(Setup::default(), |kit| async move {
            let (served, local) = over_a_store(&kit, &[]);
            let attached = Arc::new(flume_fakes::FakeDriveStore::new("flume_drv-a"));
            served.held.hold("drv-a", attached.clone());
            let drives = SocketDrives::new(Ok(served.socket.clone()));
            let place = a_place(ONE, "fix/one");
            let (control, answer) = an_answered_pause();
            local.seed(&[launch_of(&place), control]);
            let answered = kit
                .tasks()
                .core(move |_| {
                    let drive = drives.store("local");
                    let answer = [answer];
                    (
                        drive.id().to_string(),
                        drive.commit(&answer),
                        drive.commit(&answer),
                        drive.places(),
                        drive.place(ONE),
                        drive.place(TWO),
                        drives.store("drv-a").places(),
                        place,
                    )
                })
                .await;
            let (id, first, again, places, one, none, other, place) = answered;
            assert_eq!(id, "flume_local");
            assert_eq!((first, again), (Ok(1), Ok(0)));
            assert_eq!(places, Ok(vec![place.clone()]));
            assert_eq!((one, none), (Ok(Some(place)), Ok(None)));
            assert_eq!(other, Ok(vec![]), "the places of drv-a's store");
            assert_eq!(local.events().len(), 3, "local's events");
            assert_eq!(attached.events(), vec![], "drv-a's events");
            assert_eq!(*served.held.led.lock().unwrap(), 0, "the lead's runs");
            // A drive with no socket refuses each call with the words that say why.
            let unsocketed = SocketDrive::new(Err("no state folder".into()), "local");
            assert_eq!(unsocketed.places(), Err("no state folder".to_string()));
        });
    }

    /// A command reads those of a store's places that it names, through the
    /// socket's ask for the places of some ids, and gets what the store
    /// gives. The store reads no other place for it.
    #[test]
    fn the_socket_drive_reads_the_places_of_some_ids() {
        kit::run(Setup::default(), |kit| async move {
            let held = [a_place(ONE, "fix/one"), a_place(TWO, "fix/two")];
            let (served, local) = over_a_store(&kit, &held);
            let drives = SocketDrives::new(Ok(served.socket.clone()));
            let asked = local.clone();
            let (read, direct, none) = kit
                .tasks()
                .core(move |_| {
                    let two = BTreeSet::from([TWO.to_string()]);
                    let drive = drives.store("local");
                    (
                        drive.places_of(&two),
                        asked.places_of(&two),
                        drive.places_of(&BTreeSet::from(["f".repeat(32)])),
                    )
                })
                .await;
            assert_eq!(read, Ok(vec![held[1].clone()]));
            assert_eq!(read, direct);
            assert_eq!(none, Ok(vec![]));
            assert_eq!(local.log.count("places"), 0, "{:?}", local.log.calls());
            assert_eq!(local.log.count("places_of"), 3, "{:?}", local.log.calls());
        });
    }

    const THREE: &str = "7c1e5b0a92d34f6e8b1d2c3a4f5e6d70";

    /// The places of some ids through the socket are what the store gives:
    /// for two of its three places, for an id that no place has beside one
    /// that a place has, and for no id. A store that cannot be read is
    /// refused with its words, and flume host is asked for every place
    /// neither time.
    #[test]
    fn the_places_of_some_ids_through_the_socket_are_the_stores() {
        kit::run(Setup::default(), |kit| async move {
            let held = [
                a_place(ONE, "fix/one"),
                a_place(TWO, "fix/two"),
                a_place(THREE, "fix/three"),
            ];
            let (served, local) = over_a_store(&kit, &held);
            let drives = SocketDrives::new(Ok(served.socket.clone()));
            let store = local.clone();
            let refused = kit
                .tasks()
                .core(move |_| {
                    let drive = drives.store("local");
                    let nowhere = "f".repeat(32);
                    for (ids, given) in [
                        (vec![THREE, ONE], vec![&held[0], &held[2]]),
                        (vec![TWO, &nowhere], vec![&held[1]]),
                        (vec![], vec![]),
                    ] {
                        let ids: BTreeSet<String> = ids.into_iter().map(String::from).collect();
                        let read = drive.places_of(&ids);
                        assert_eq!(read, store.places_of(&ids), "{ids:?}");
                        assert_eq!(read, Ok(given.into_iter().cloned().collect()), "{ids:?}");
                    }
                    store.unreadable(Some("the store is shut"));
                    drive.places_of(&BTreeSet::from([ONE.to_string()]))
                })
                .await
                .expect_err("a store that cannot be read gave places");
            assert!(refused.contains("the store is shut"), "{refused}");
            assert_eq!(local.log.count("places"), 0, "{:?}", local.log.calls());
        });
    }

    /// A move on a question of the place `ONE`, with no answer.
    fn a_move(id: &str) -> flume_seams::MoveFacts {
        flume_seams::MoveFacts {
            id: id.into(),
            place: ONE.into(),
            question: "019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91".into(),
            r#move: "retry".into(),
            words: Some("again".into()),
            by: "member-7f3a".into(),
            made_at: "2026-11-30T09:30:00Z".into(),
            answer: None,
            answers: None,
            picked: None,
            said: vec![],
        }
    }

    /// The moves with no answer through the socket are what the store
    /// gives, the answered one not among them, and flume host reads no
    /// place for them.
    #[test]
    fn the_unanswered_moves_through_the_socket_are_the_stores() {
        kit::run(Setup::default(), |kit| async move {
            let place = a_place(ONE, "fix/one");
            let (served, local) = over_a_store(&kit, std::slice::from_ref(&place));
            let open = a_move("019ad3b0-1a00-7b11-8c22-3d44e55f6071");
            let done = a_move("019ad3b0-1a00-7b11-8c22-3d44e55f6072");
            let answer = flume_seams::MoveAnswerFacts {
                done: true,
                words: None,
                host: None,
                at: "2026-11-30T09:30:02Z".into(),
            };
            local.seed(&[
                place.made_event(&open),
                place.made_event(&done),
                place.move_answered_event(&done.id, &answer),
            ]);
            let drives = SocketDrives::new(Ok(served.socket.clone()));
            let store = local.clone();
            let (read, direct) = kit
                .tasks()
                .core(move |_| (drives.store("local").unanswered(), store.unanswered()))
                .await;
            assert_eq!(read, Ok(vec![open]));
            assert_eq!(read, direct);
            assert_eq!(local.log.count("places"), 0, "{:?}", local.log.calls());
        });
    }

    /// The places of `ids` that a command reads of `served`'s store of
    /// `local`, with the bytes that flume host sent for them, counted by a
    /// relay between the two.
    async fn read_with_its_bytes(
        kit: &kit::Kit,
        served: &Served,
        ids: &[&str],
    ) -> (Vec<PlaceFacts>, u64) {
        let socket = kit.state().join("relay.sock");
        let _ = std::fs::remove_file(&socket);
        let listener = UnixListener::bind(&socket).expect("the relay's socket");
        let relayed = async {
            let (client, _) = listener.accept().await.expect("a client");
            let host = UnixStream::connect(&served.socket)
                .await
                .expect("connected");
            let ((mut asks, mut to_client), (mut answers, mut to_host)) =
                (client.into_split(), host.into_split());
            tokio::select! {
                sent = tokio::io::copy(&mut answers, &mut to_client) => sent.expect("the answer"),
                _ = async {
                    let _ = tokio::io::copy(&mut asks, &mut to_host).await;
                    std::future::pending::<()>().await
                } => unreachable!("the asks' side never ends first"),
            }
        };
        let ids: BTreeSet<String> = ids.iter().map(|id| id.to_string()).collect();
        let drives = SocketDrives::new(Ok(socket.clone()));
        let read = kit
            .tasks()
            .core(move |_| drives.store("local").places_of(&ids));
        let (bytes, read) = tokio::join!(relayed, read);
        (read.expect("the places"), bytes)
    }

    /// The answer for one place holds that place alone: over a store that
    /// holds 200 more places, each ended, flume host sends as many bytes
    /// for it as over a store that holds no other.
    #[test]
    fn the_answer_for_one_place_does_not_grow_with_the_ended_ones() {
        kit::run(Setup::default(), |kit| async move {
            let one = a_place(ONE, "fix/one");
            let (served, local) = over_a_store(&kit, std::slice::from_ref(&one));
            let (alone, bytes) = read_with_its_bytes(&kit, &served, &[ONE]).await;
            for n in 0..200 {
                let mut place = a_place(&format!("{n:032x}"), &format!("fix/ended-{n}"));
                place.ended = Some(flume_seams::EndedFacts {
                    outcome: "landed".into(),
                    commit: Some("c".repeat(40)),
                    ended_at: "2026-11-30T10:00:00Z".into(),
                    launch_id: None,
                    reason: None,
                    head: None,
                });
                local.seed(&[
                    launch_of(&place),
                    place.ended_event().expect("the place's end"),
                ]);
            }
            let (among, bytes_among) = read_with_its_bytes(&kit, &served, &[ONE]).await;
            assert_eq!((&alone, &among), (&vec![one.clone()], &vec![one]));
            assert_eq!(bytes_among, bytes, "the bytes among 200 ended places");
        });
    }

    /// A flume host of an older version knows neither the ask for the
    /// places of some ids nor the one for the moves with no answer, and
    /// refuses each as a line it cannot read. The client then asks it for
    /// every place, and its answers are right.
    #[test]
    fn a_host_that_knows_neither_ask_still_gets_the_client_its_answer() {
        use std::io::{BufRead as _, Write as _};
        /// The one ask of an older flume host's that the stand-in answers.
        #[derive(Deserialize)]
        #[serde(tag = "ask", rename_all = "kebab-case")]
        enum Older {
            Places { drive: String },
        }
        let dir = scratch("older");
        let socket = dir.join("host.sock");
        let listener =
            std::os::unix::net::UnixListener::bind(&socket).expect("the stand-in's socket");
        let mut one = a_place(ONE, "fix/one");
        one.moves = vec![a_move("019ad3b0-1a00-7b11-8c22-3d44e55f6071")];
        let held = [one, a_place(TWO, "fix/two")];
        let places = json!({ "places": held });
        let host = std::thread::spawn(move || {
            let mut asked = vec![];
            loop {
                let (mut stream, _) = listener.accept().expect("a connection");
                let mut lines = std::io::BufReader::new(stream.try_clone().unwrap()).lines();
                // A connection with no hello ends the stand-in.
                let Some(Ok(_)) = lines.next() else {
                    return asked;
                };
                writeln!(stream, "{}", json!({ "version": "1.0.0" })).unwrap();
                let line = lines.next().unwrap().unwrap();
                let answer = match serde_json::from_str::<Older>(&line) {
                    Ok(Older::Places { drive }) => {
                        assert_eq!(drive, "local");
                        places.clone()
                    }
                    Err(error) => json!({
                        "error": format!("flume host cannot read the line {line}: {error}")
                    }),
                };
                writeln!(stream, "{answer}").unwrap();
                let ask: Value = serde_json::from_str(&line).unwrap();
                asked.push(ask["ask"].as_str().unwrap().to_string());
            }
        });
        let drive = SocketDrive::new(Ok(socket.clone()), "local");
        let ids = BTreeSet::from([TWO.to_string(), "f".repeat(32)]);
        let read = (drive.places_of(&ids), drive.unanswered());
        drop(std::os::unix::net::UnixStream::connect(&socket).expect("the stand-in"));
        let asked = host.join().expect("the stand-in");
        assert_eq!(read.0, Ok(vec![held[1].clone()]));
        assert_eq!(read.1, Ok(held[0].moves.clone()));
        assert_eq!(asked, ["places-of", "places", "unanswered", "places"]);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// A `drives` ask gives each drive whose store is open. flume host serves
    /// the stores of `local` and of one attached drive.
    #[test]
    fn a_drives_ask_gives_each_open_store() {
        kit::run(Setup::default(), |kit| async move {
            let (served, _) = over_a_store(&kit, &[]);
            served.held.hold(
                "drv-a",
                Arc::new(flume_fakes::FakeDriveStore::new("flume_drv-a")),
            );
            assert_eq!(
                answer(&served, &json!({"ask": "drives"})).await,
                Some(json!({ "drives": ["drv-a", "local"] }))
            );
            let drives = SocketDrives::new(Ok(served.socket.clone()));
            let read = kit.tasks().core(move |_| drives.drives()).await;
            assert_eq!(read, Ok(vec!["drv-a".to_string(), "local".to_string()]));
        });
    }

    /// The repositories that the holder of `served` holds, by drive.
    fn held_repositories(served: &Served) -> Option<BTreeMap<String, Vec<String>>> {
        served.repositories.held()
    }

    #[tokio::test]
    async fn a_repositories_ask_is_taken_then_the_end() {
        let served = served("repositories");
        let mut lines = client(
            &served.socket,
            r#"{"ask":"repositories","drives":{"drv-a":["boomdrivedev/flume","boomdrivedev/boom","boomdrivedev/flume"]}}"#,
        )
        .await;
        let hello = line(&mut lines).await.expect("the hello");
        assert_eq!(hello["protocol"], json!(PROTOCOL));
        assert_eq!(hello["version"], json!(crate::version::word()));
        assert!(hello["pid"].is_u64(), "{hello}");
        assert_eq!(line(&mut lines).await, Some(json!({"taken": true})));
        assert_eq!(line(&mut lines).await, None, "flume host closed it");
        assert_eq!(
            held_repositories(&served),
            Some(BTreeMap::from([(
                "drv-a".to_string(),
                vec!["boomdrivedev/boom".to_string(), "boomdrivedev/flume".into()]
            )]))
        );

        // A later ask stands in place of the earlier.
        taken(
            &served,
            r#"{"ask":"repositories","drives":{"drv-a":["boomdrivedev/flume"],"drv-b":["boomdrivedev/boom"]}}"#,
        )
        .await;
        taken(
            &served,
            r#"{"ask":"repositories","drives":{"drv-b":["boomdrivedev/weir"]}}"#,
        )
        .await;
        assert_eq!(
            held_repositories(&served),
            Some(BTreeMap::from([(
                "drv-b".to_string(),
                vec!["boomdrivedev/weir".to_string()]
            )]))
        );
        assert_eq!(
            serde_json::from_str::<Ask>(r#"{"ask":"repositories","drives":{}}"#).unwrap(),
            Ask::Repositories {
                drives: BTreeMap::new()
            }
        );
        served.stop.cancel();
        served.handle.await.unwrap();
    }

    /// Asks `ask` of `served` and reads the answer: the hello, one `error` line,
    /// and then the end of the connection. It gives the words of the `error`
    /// line.
    async fn refused(served: &Served, ask: &str) -> String {
        let mut lines = client(&served.socket, ask).await;
        line(&mut lines).await.expect("the hello");
        let answer = line(&mut lines).await.expect("an answer");
        assert_eq!(line(&mut lines).await, None, "flume host closed it");
        answer["error"]
            .as_str()
            .unwrap_or_else(|| panic!("no error line: {answer}"))
            .to_string()
    }

    #[tokio::test]
    async fn a_repositories_ask_that_does_not_read_is_an_error() {
        let served = served("repositories-refused");
        taken(
            &served,
            r#"{"ask":"repositories","drives":{"drv-a":["boomdrivedev/flume"]}}"#,
        )
        .await;
        let before = held_repositories(&served);

        let words = refused(
            &served,
            r#"{"ask":"repositories","drives":{"drv-a":["flume","boomdrivedev/boom"]}}"#,
        )
        .await;
        assert!(
            words.contains("drv-a") && words.contains("\"flume\""),
            "{words}"
        );
        assert_eq!(held_repositories(&served), before);

        let words = refused(
            &served,
            r#"{"ask":"repositories","drives":{"":["boomdrivedev/flume"]}}"#,
        )
        .await;
        assert!(words.contains("the drive \"\""), "{words}");
        assert_eq!(held_repositories(&served), before);

        let many: Vec<String> = (0..513).map(|n| format!("owner/repository-{n}")).collect();
        let ask = json!({ "ask": "repositories", "drives": { "drv-a": many } }).to_string();
        let words = refused(&served, &ask).await;
        assert!(words.contains("drv-a") && words.contains("513"), "{words}");
        assert_eq!(
            held_repositories(&served),
            before,
            "flume host holds what it held before"
        );
        served.stop.cancel();
        served.handle.await.unwrap();
    }

    #[test]
    fn a_reach_is_said_nothing_of() {
        kit::run(Setup::default(), |kit| async move {
            let said: Arc<Mutex<Vec<String>>> = Arc::default();
            let saying = said.clone();
            let say: Say = Arc::new(move |words| saying.lock().unwrap().push(words.into()));
            let held = Arc::new(Held::default());
            *held.status.lock().unwrap() = running(1);
            let served = serving(
                kit.state().join("host.sock"),
                held,
                kit.tasks().scope(),
                say,
            );
            let reached = served.socket.clone();
            kit.tasks()
                .core(move |_| reach_at(&reached))
                .await
                .expect("flume host answers the hello");
            let asked = served.socket.clone();
            let read = kit
                .tasks()
                .core(move |_| status_at(&asked, &Asked::default()))
                .await;
            let read = document_line(&read.unwrap());
            assert_eq!(read, document(running(1)), "the next client");
            // The server stopped, so each connection's task has ended.
            served.stop.cancel();
            served.handle.await.unwrap();
            assert_eq!(said.lock().unwrap().clone(), Vec::<String>::new());
        });
    }

    #[test]
    fn a_panic_in_a_status_read_is_answered_with_a_refusal() {
        kit::run(Setup::default(), |kit| async move {
            let build: crate::commands::Build =
                Arc::new(|| -> Result<Engine, String> { panic!("a core that panics") });
            let (store, _led) = tokio::sync::mpsc::unbounded_channel();
            let reads = Arc::new(CoreReads::with_store(
                build,
                kit.tasks().clone(),
                store,
                Arc::default(),
            ));
            let socket = kit.state().join("host.sock");
            let listener = bind(&socket).expect("the socket");
            let tasks = kit.tasks().scope();
            let serving = tasks.clone();
            let (holder, _) = Repositories::over(Arc::new(flume_fakes::FakeDriveStore::default()));
            let given = Arc::new(holder);
            let handle = tasks.spawn(move |_| async move {
                serve(
                    listener,
                    reads,
                    given,
                    Changes::default(),
                    &serving,
                    quiet(),
                )
                .await;
            });
            // Each ask gets the panic as a refusal. The second ask comes after the
            // first one panicked, so flume host serves on.
            for _ in 0..2 {
                let asked = socket.clone();
                let read = kit
                    .tasks()
                    .core(move |_| status_at(&asked, &Asked::default()))
                    .await
                    .expect("flume host answers the status ask");
                let answer: Answer = serde_json::from_str(&read).expect("an answer's JSON");
                assert_eq!(
                    answer.refusal(),
                    Some("the core panicked: a core that panics"),
                    "{read}"
                );
            }
            crate::resident::end(&tasks).await;
            handle.await.expect("flume host's server ends at its stop");
        });
    }

    #[test]
    fn a_reach_with_no_flume_host_names_the_socket_and_the_service_manager() {
        kit::run(Setup::default(), |kit| async move {
            let socket = kit.state().join("host.sock");
            let reached = socket.clone();
            let words = kit
                .tasks()
                .core(move |_| reach_at(&reached))
                .await
                .unwrap_err();
            assert!(words.contains(&socket.display().to_string()), "{words}");
            assert!(words.contains("service manager runs flume host"), "{words}");
        });
    }

    /// A world whose fix `fix/one` delivered its code, its first submit
    /// refused by the merge queue, so that it waits on its caller's retry,
    /// and the fix's id.
    fn a_fix_to_submit() -> (
        Arc<flume_conformance::engine::world::World>,
        flume_seams::PlaceId,
    ) {
        use flume_conformance::engine::world::{launch, World};
        let world = Arc::new(World::new());
        world
            .queue
            .plan_submits(vec![flume_fakes::Plan::Refuse("busy".into())]);
        let launched = world.engine.launch(&launch("fix", "one", Some("mend it")));
        assert!(launched.refusal().is_none(), "{launched:?}");
        let id = World::id("fix", "one");
        world.settle(&id);
        world.commit("fix/one", &["fix.rs"]);
        world.settle(&id);
        assert_eq!(world.queue.log.count("submit"), 1, "the refused submit");
        world.queue.log.clear();
        (world, id)
    }

    /// flume host serving the cores of `world` on `socket`, on `tasks`, each
    /// making the acts of a submitter itself, as flume host's own do.
    fn serving_world(
        world: &Arc<flume_conformance::engine::world::World>,
        socket: &Path,
        tasks: Tasks,
    ) {
        let listener = bind(socket).expect("the socket");
        let (holder, _) = Repositories::over(Arc::new(flume_fakes::FakeDriveStore::default()));
        let world = world.clone();
        let build: crate::commands::Build = Arc::new(move || Ok(world.engine()));
        let (store_asks, _) = tokio::sync::mpsc::unbounded_channel();
        let reads = Arc::new(CoreReads::with_store(
            build,
            tasks.clone(),
            store_asks,
            Arc::new(crate::resident::Opened::default()),
        ));
        let serving = tasks.clone();
        tasks.spawn(move |_| async move {
            serve(
                listener,
                reads,
                Arc::new(holder),
                Changes::default(),
                &serving,
                quiet(),
            )
            .await;
        });
    }

    /// The answer the flume host on `socket` gives `ask`, past its hello.
    async fn asked(socket: &Path, ask: &Value) -> Option<Value> {
        let mut lines = client(socket, &ask.to_string()).await;
        line(&mut lines).await.expect("its hello");
        let answer = line(&mut lines).await;
        assert_eq!(line(&mut lines).await, None, "flume host closed it");
        answer
    }

    /// place-submitter's "A submit made by flume host": the `submitter` ask
    /// of a delivered place's retried submit is made in flume host's engine,
    /// which the fake merge queue holds; one of a place flume host holds
    /// none of names the place, and an act it does not know names the act
    /// (a-worktree-names-its-one-submitter).
    #[test]
    fn a_submitter_ask_is_made_in_flume_hosts_engine() {
        kit::run(Setup::default(), |kit| async move {
            let (world, id) = a_fix_to_submit();
            let socket = kit.state().join("host.sock");
            serving_world(&world, &socket, kit.tasks().scope());
            let submit =
                json!({"ask": "submitter", "act": "submit", "place": id.0, "retried": true});
            assert_eq!(
                asked(&socket, &submit).await,
                Some(json!({ "taken": true }))
            );
            assert_eq!(
                world
                    .queue
                    .submissions(flume_conformance::engine::world::REPOSITORY, "fix/one")
                    .len(),
                1,
                "the fix's submissions the fake merge queue holds"
            );
            let nowhere = "/nowhere/places/fix--two";
            let none = asked(
                &socket,
                &json!({"ask": "submitter", "act": "submit", "place": nowhere, "retried": true}),
            )
            .await
            .expect("an answer");
            let words = none["error"].as_str().expect("an error line");
            assert!(words.contains(nowhere), "{none}");
            let unknown = asked(
                &socket,
                &json!({"ask": "submitter", "act": "merge", "place": id.0}),
            )
            .await
            .expect("an answer");
            let words = unknown["error"].as_str().expect("an error line");
            assert!(words.contains("merge"), "{unknown}");
        });
    }

    /// place-submitter's "A command's retry goes to flume host" and
    /// seam-contracts' "Each act through the seam": a command's engine,
    /// whose submitter is the client of a running flume host's socket and
    /// whose fake merge queue is its own, retries a delivered place's
    /// submission; flume host's engine makes the submit, which flume host's
    /// fake merge queue holds, and the command's logs no submit
    /// (a-worktree-names-its-one-submitter).
    #[test]
    fn a_commands_retry_is_submitted_by_flume_host() {
        use flume_conformance::engine::world::REPOSITORY;
        kit::run(Setup::default(), |kit| async move {
            let (world, id) = a_fix_to_submit();
            let socket = kit.state().join("host.sock");
            serving_world(&world, &socket, kit.tasks().scope());
            let own = Arc::new(flume_fakes::FakeMergeQueue::new(world.git.clone()));
            let resolver = Arc::new(flume_fakes::FakeResolver::new(world.kinds.clone()));
            resolver.bind_no_tool_place(world.place.clone());
            resolver.bind_place("trees", world.place.clone());
            resolver.bind_change("plans", world.change.clone());
            resolver.bind_merge_queue("queue", own.clone());
            resolver.bind_agent("agent", world.agent.clone());
            resolver.with_terminal("fake", world.terminal.clone());
            let command = Engine::new(
                resolver,
                world.terminal.clone(),
                world.store.clone(),
                world.drives.clone(),
                world.history.clone(),
                world.host.clone(),
                world.defaults.clone(),
            )
            .with_fetcher(world.fetcher.clone())
            .with_claims(world.claims.clone())
            .with_submitter(Arc::new(SocketSubmitter::new(Ok(socket))));
            let retried = kit
                .tasks()
                .core(move |_| command.retry(&id, flume_core::Retry::Submission, None, false))
                .await;
            assert!(retried.refusal().is_none(), "the retry: {retried:?}");
            assert_eq!(
                world.queue.submissions(REPOSITORY, "fix/one").len(),
                1,
                "the submissions flume host's fake merge queue holds"
            );
            assert_eq!(world.queue.log.count("submit"), 1, "flume host's submits");
            assert_eq!(own.log.count("submit"), 0, "the command's submits");
        });
    }

    /// place-submitter's "A refused submit over the socket": the retried
    /// submit that flume host's fake merge queue refuses is answered with an
    /// `error` line of its words
    /// (flume-confirms-an-outcome-only-once-it-acted-on-it).
    #[test]
    fn a_refused_submit_is_answered_with_its_words() {
        kit::run(Setup::default(), |kit| async move {
            let (world, id) = a_fix_to_submit();
            let words = "the queue is closed";
            world
                .queue
                .plan_submits(vec![flume_fakes::Plan::Refuse(words.into())]);
            let socket = kit.state().join("host.sock");
            serving_world(&world, &socket, kit.tasks().scope());
            let answer = asked(
                &socket,
                &json!({"ask": "submitter", "act": "submit", "place": id.0, "retried": true}),
            )
            .await
            .expect("an answer");
            let error = answer["error"].as_str().expect("an error line");
            assert!(error.contains(words), "{answer}");
            assert_eq!(world.queue.log.count("submit"), 1, "flume host's submits");
        });
    }

    /// place-submitter's "A socket that answers nothing": one that takes the
    /// ask and closes.
    #[test]
    fn a_client_with_no_answer_says_it_is_not_known_yet() {
        use flume_seams::{Submitter as _, SubmitterAct};
        use std::io::{BufRead as _, Write as _};
        let dir = scratch("closes");
        let socket = dir.join("h.sock");
        let listener =
            std::os::unix::net::UnixListener::bind(&socket).expect("the stand-in's socket");
        let host = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().expect("a connection");
            let mut lines = std::io::BufReader::new(stream.try_clone().unwrap()).lines();
            lines.next();
            writeln!(stream, "{}", json!({ "version": "1.0.0" })).unwrap();
            lines.next().expect("the ask").expect("the ask's line");
        });
        let not_made = SocketSubmitter::new(Ok(socket))
            .act(&SubmitterAct::Submit {
                place: PlaceId::new("/p"),
                retried: true,
            })
            .expect_err("an act with no answer was taken");
        assert!(matches!(not_made, NotMade::Unanswered(_)), "{not_made:?}");
        assert!(not_made.to_string().contains("not known yet"), "{not_made}");
        host.join().expect("the stand-in");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// place-submitter's "A submit that takes long" and "A client that
    /// reads one line", and a client that leaves before its answer.
    #[tokio::test(start_paused = true)]
    async fn a_long_submit_sends_its_client_a_line_every_ten_seconds() {
        let served = served("lines");
        *served.held.making.lock().unwrap() = Duration::from_secs(95);
        let ask = |lines: bool| {
            let mut ask = json!({"ask": "submitter", "act": "submit", "place": "/p"});
            if lines {
                ask["lines"] = json!(true);
            }
            ask.to_string()
        };

        let mut lines = client(&served.socket, &ask(true)).await;
        assert!(line(&mut lines).await.expect("the hello")["version"].is_string());
        let mut at = vec![];
        for n in 1..=9u64 {
            let sent = line(&mut lines).await.expect("a line");
            at.push(Instant::now());
            assert_eq!(
                sent,
                json!({ "waiting": format!(
                    "flume host still makes the submit of /p, {}s since the ask", n * 10
                ) })
            );
        }
        for pair in at.windows(2) {
            assert_eq!((pair[1] - pair[0]).as_secs(), 10, "ten seconds apart");
        }
        assert_eq!(line(&mut lines).await, Some(json!({ "taken": true })));
        assert_eq!(line(&mut lines).await, None);

        let mut alone = client(&served.socket, &ask(false)).await;
        assert!(line(&mut alone).await.expect("the hello")["version"].is_string());
        let asked = Instant::now();
        assert_eq!(line(&mut alone).await, Some(json!({ "taken": true })));
        assert_eq!(asked.elapsed().as_secs(), 95, "once the submit is made");
        assert_eq!(line(&mut alone).await, None);

        let mut leaves = client(&served.socket, &ask(true)).await;
        line(&mut leaves).await.expect("the hello");
        line(&mut leaves).await.expect("the first line");
        drop(leaves);
        sleep(Duration::from_secs(100)).await;
        assert_eq!(
            served.held.made.lock().unwrap().len(),
            3,
            "the act goes on where its client left"
        );
        served.stop.cancel();
        served.handle.await.unwrap();
    }

    /// place-submitter's "An answer past the bound for a line" and "Lines
    /// that stop".
    #[test]
    fn a_submit_answered_past_the_bound_for_a_line_is_taken() {
        use flume_seams::{Submitter as _, SubmitterAct};
        use std::io::{BufRead as _, Write as _};
        let dir = scratch("past");
        for (n, answers) in [(0, true), (1, false)] {
            let socket = dir.join(format!("h{n}.sock"));
            let listener =
                std::os::unix::net::UnixListener::bind(&socket).expect("the stand-in's socket");
            let host = std::thread::spawn(move || {
                let (mut stream, _) = listener.accept().expect("a connection");
                let mut lines = std::io::BufReader::new(stream.try_clone().unwrap()).lines();
                lines.next();
                writeln!(stream, "{}", json!({ "version": "1.0.0" })).unwrap();
                let ask: Value = serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap();
                let waits = if answers { 12 } else { 1 };
                for _ in 0..waits {
                    writeln!(stream, "{}", json!({ "waiting": "it still makes it" })).unwrap();
                    std::thread::sleep(Duration::from_millis(50));
                }
                if answers {
                    writeln!(stream, "{}", json!({ "taken": true })).unwrap();
                }
                // The client closes the connection once it has its answer.
                while let Some(Ok(_)) = lines.next() {}
                ask
            });
            let submitter = SocketSubmitter {
                within: Duration::from_millis(200),
                ..SocketSubmitter::new(Ok(socket))
            };
            let made = submitter.act(&SubmitterAct::Submit {
                place: PlaceId::new("/p"),
                retried: true,
            });
            match answers {
                true => assert_eq!(made, Ok(())),
                false => {
                    let not_made = made.expect_err("an act with no answer was taken");
                    assert!(
                        matches!(&not_made, NotMade::Unanswered(words) if words.contains("200ms")),
                        "no answer within the bound: {not_made:?}"
                    );
                }
            }
            let ask = host.join().expect("the stand-in");
            assert_eq!(
                ask,
                json!({"ask": "submitter", "act": "submit", "place": "/p", "retried": true, "lines": true})
            );
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The ask of the command `words` with the id `id`, whose environment
    /// holds [`HELD_SECRET`] as its agent's.
    fn command_ask(id: &str, words: &[&str]) -> CommandAsk {
        CommandAsk {
            id: id.into(),
            args: words.iter().map(|word| word.to_string()).collect(),
            env: [(crate::commands::SECRET.to_string(), HELD_SECRET.to_string())].into(),
            folder: Some("/".into()),
            files: BTreeMap::new(),
        }
    }

    const HELD_SECRET: &str = "5ec2e7-of-an-agent";

    /// Two ids of commands.
    const IDS: [&str; 2] = [
        "0b8f3a52-6f0e-4c55-9d5e-0d1f6a7b8c90",
        "1c904b63-7a1f-4d66-8e6f-1e207b8c9da1",
    ];

    /// flume host serving the commands of `world` on `socket`, on `tasks`,
    /// each line that it says kept.
    fn commanding_world(
        world: &Arc<flume_conformance::engine::world::World>,
        socket: &Path,
        tasks: Tasks,
    ) -> Arc<Mutex<Vec<String>>> {
        let said = Arc::new(Mutex::new(Vec::<String>::new()));
        let saying = said.clone();
        let say: Say = Arc::new(move |words| saying.lock().unwrap().push(words.into()));
        let listener = bind(socket).expect("the socket");
        let (holder, _) = Repositories::over(Arc::new(flume_fakes::FakeDriveStore::default()));
        let world = world.clone();
        let build: crate::commands::Build = Arc::new(move || Ok(world.engine()));
        let (store_asks, _) = tokio::sync::mpsc::unbounded_channel();
        let calls = ChildCall::of(Arc::new(kit::Scripted::default()));
        let reads = Arc::new(
            CoreReads::with_store(
                build.clone(),
                tasks.clone(),
                store_asks,
                Arc::new(crate::resident::Opened::default()),
            )
            .commanding(build, calls),
        );
        let serving = tasks.clone();
        tasks.spawn(move |_| async move {
            serve(
                listener,
                reads,
                Arc::new(holder),
                Changes::default(),
                &serving,
                say,
            )
            .await;
        });
        said
    }

    /// each-command-of-flume-asks-flume-host: a command asked twice with one
    /// id is done once, and its second ask gets the first's answer; the
    /// same command with another id is done again.
    #[test]
    fn a_command_asked_twice_with_one_id_is_done_once() {
        use flume_conformance::engine::world::{launch, World};
        kit::run(Setup::default(), |kit| async move {
            let world = Arc::new(World::new());
            let launched = world.engine.launch(&launch("fix", "one", Some("mend it")));
            assert!(launched.refusal().is_none(), "{launched:?}");
            let id = World::id("fix", "one");
            let socket = kit.state().join("host.sock");
            commanding_world(&world, &socket, kit.tasks().scope());
            let ask = async |id: &str, words: &[&str]| {
                let (socket, ask) = (socket.clone(), command_ask(id, words));
                kit.tasks()
                    .core(move |_| command_at(&socket, &ask, &|_| {}))
                    .await
                    .expect("flume host runs the command")
            };
            let dropping = ["drop", id.0.as_str(), "--force", "--json"];
            let first = ask(IDS[0], &dropping).await;
            assert_eq!((first.code, first.usage), (0, false), "{}", first.text);
            let closes = world.terminal.log.count("close");
            // The answer is the first's, though the words are others'.
            assert_eq!(ask(IDS[0], &dropping).await, first);
            assert_eq!(ask(IDS[0], &["priority", &id.0, "7"]).await, first);
            assert_eq!(world.terminal.log.count("close"), closes, "closes asked");
            let other = ask(IDS[1], &dropping).await;
            assert_ne!(other, first, "another id runs the command");
        });
    }

    /// A secret in a command's ask is in no line that flume host says, nor in
    /// what it answers, whether it runs the command, refuses it or cannot
    /// read it.
    #[test]
    fn a_commands_secret_is_in_no_line() {
        use flume_conformance::engine::world::World;
        kit::run(Setup::default(), |kit| async move {
            let world = Arc::new(World::new());
            let socket = kit.state().join("host.sock");
            let tasks = kit.tasks().scope();
            let said = commanding_world(&world, &socket, tasks.clone());
            let whole = |ask: &CommandAsk| {
                serde_json::to_string(&Ask::Command(ask.clone())).expect("the ask's line")
            };
            let runs = whole(&command_ask(IDS[0], &["drop", "/nowhere/fix--one"]));
            let refused = whole(&command_ask(IDS[1], &["host"]));
            let unnamed = whole(&command_ask("no-uuid", &["settle"]));
            let cut = runs[..runs.len() - 1].to_string();
            let misread = runs.replace("\"args\":[", "\"args\":[3,");
            let folder = runs.replace("\"env\":{", "\"env\":[{");
            for ask in [&runs, &refused, &unnamed, &cut, &misread, &folder] {
                assert!(ask.contains(HELD_SECRET), "{ask}");
                let mut lines = client(&socket, ask).await;
                let mut answers = 0;
                while let Some(answer) = line(&mut lines).await {
                    assert!(!answer.to_string().contains(HELD_SECRET), "{answer}");
                    answers += 1;
                }
                assert!(answers > 1, "the hello and an answer");
            }
            // One sent where flume host reads a hello.
            let mut stream = UnixStream::connect(&socket).await.expect("connected");
            stream
                .write_all(format!("{runs}\n").as_bytes())
                .await
                .unwrap();
            let mut lines = BufReader::new(stream).lines();
            let answer = line(&mut lines).await.expect("an error line");
            assert!(answer["error"].is_string(), "{answer}");
            assert!(!answer.to_string().contains(HELD_SECRET), "{answer}");
            crate::resident::end(&tasks).await;
            let said = said.lock().unwrap().join("\n");
            assert!(said.contains(HIDDEN), "the unread asks are said: {said}");
            assert!(!said.contains(HELD_SECRET), "{said}");
        });
    }

    /// A stand-in for flume host that takes one connection for each of
    /// `answers`: it says its hello of `protocol` and `since`, reads the ask
    /// and answers the lines given, and closes. It gives the lines it read
    /// after each hello.
    fn standing_in(
        socket: &Path,
        protocol: u32,
        answers: Vec<(&'static str, Vec<Value>)>,
    ) -> std::thread::JoinHandle<Vec<Option<Value>>> {
        use std::io::{BufRead as _, Write as _};
        let listener =
            std::os::unix::net::UnixListener::bind(socket).expect("the stand-in's socket");
        std::thread::spawn(move || {
            answers
                .into_iter()
                .map(|(since, answer)| {
                    let (mut stream, _) = listener.accept().expect("a connection");
                    let reading = stream.try_clone().expect("the stream");
                    let mut lines = std::io::BufReader::new(reading).lines();
                    lines.next();
                    let hello =
                        json!({"version": "", "protocol": protocol, "pid": 1, "since": since});
                    writeln!(stream, "{hello}").unwrap();
                    let ask = lines.next().and_then(Result::ok);
                    for line in answer {
                        let _ = writeln!(stream, "{line}");
                    }
                    ask.map(|ask| serde_json::from_str(&ask).expect("the ask's JSON"))
                })
                .collect()
        })
    }

    #[test]
    fn a_command_with_no_answer_is_asked_again_with_its_id() {
        // The first connection closes in the middle of the answer: what
        // came of it is let go, and the second gives the whole answer.
        let dir = scratch("again");
        let socket = dir.join("h.sock");
        let host = standing_in(
            &socket,
            PROTOCOL,
            vec![
                ("t", vec![json!({ "out": "one" })]),
                (
                    "t",
                    vec![
                        json!({ "waiting": "it runs" }),
                        json!({ "out": "one" }),
                        json!({ "out": "two" }),
                        json!({ "exit": 3 }),
                    ],
                ),
            ],
        );
        let ask = command_ask(IDS[0], &["settle"]);
        let waited = Mutex::new(vec![]);
        let waits = |words: &str| waited.lock().unwrap().push(words.to_string());
        let outcome = command_at(&socket, &ask, &waits).expect("the second answer");
        assert_eq!(
            *waited.lock().unwrap(),
            ["it runs"],
            "the lines it waits on"
        );
        assert_eq!(
            outcome,
            Outcome {
                text: "one\ntwo".into(),
                usage: false,
                code: 3
            }
        );
        let asked = host.join().expect("the stand-in");
        assert_eq!(asked.len(), 2);
        assert_eq!(asked[0], asked[1], "the same ask, by the same id");
        assert_eq!(asked[0].as_ref().unwrap()["id"], IDS[0]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_command_is_given_to_no_second_flume_host() {
        // Another flume host holds no answer of the first's, and would run
        // the command again.
        let dir = scratch("second");
        let socket = dir.join("h.sock");
        let host = standing_in(&socket, PROTOCOL, vec![("t", vec![]), ("later", vec![])]);
        let words = command_at(&socket, &command_ask(IDS[0], &["settle"]), &|_| {}).unwrap_err();
        assert!(words.contains("not known"), "{words}");
        assert!(!words.contains(HELD_SECRET), "{words}");
        let asked = host.join().expect("the stand-in");
        assert!(asked[0].is_some() && asked[1].is_none(), "{asked:?}");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_earlier_flume_host_is_sent_no_command() {
        let dir = scratch("earlier");
        let socket = dir.join("h.sock");
        let host = standing_in(&socket, COMMANDS - 1, vec![("t", vec![])]);
        let words = command_at(&socket, &command_ask(IDS[0], &["settle"]), &|_| {}).unwrap_err();
        assert!(words.contains(&socket.display().to_string()), "{words}");
        assert!(words.contains("earlier version"), "{words}");
        assert_eq!(host.join().expect("the stand-in"), [None]);
        let _ = std::fs::remove_dir_all(dir);
    }

    /// settling's "A client that says nothing", on the system's clock.
    #[tokio::test]
    async fn a_stop_waits_for_no_idle_client() {
        let held = Arc::new(Held::default());
        held.status.lock().unwrap().terminal_kept = vec!["a".repeat(8 << 20)];
        let socket = scratch("idle").join("host.sock");
        let served = serving(socket, held, Tasks::new(), quiet());
        let _silent = UnixStream::connect(&served.socket)
            .await
            .expect("connected");
        let mut said = UnixStream::connect(&served.socket)
            .await
            .expect("connected");
        said.write_all(b"{\"hello\":\"test/1\"}\n").await.unwrap();
        let mut said = BufReader::new(said).lines();
        line(&mut said).await.expect("the hello's answer");
        let mut reads_none = client(&served.socket, r#"{"ask":"status"}"#).await;
        line(&mut reads_none).await.expect("the hello's answer");
        // The status is read, and flume host writes it to a client that
        // reads none of it.
        while served.held.asked.lock().unwrap().is_empty() {
            sleep(Duration::from_millis(5)).await;
        }
        sleep(Duration::from_millis(100)).await;
        assert!(!served.handle.is_finished());
        served.stop.cancel();
        timeout(Duration::from_secs(3), served.handle)
            .await
            .expect("the server ends within 3 seconds")
            .unwrap();
    }
}
