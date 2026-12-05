//! flume host's socket (flume-host-serves-status-and-its-subscription-on-
//! its-socket; residents-speak-json-lines-over-a-unix-socket): status, and
//! a subscription to status, served by the host's resident, and the client
//! every other surface asks it through.
//!
//! The socket is `host-<key>.sock` in the user's own directory, `/tmp`
//! resolved and `flume-<uid>`, or `$FLUME_USER_SCRATCH` where set, the
//! key the first 10 hex digits of the SHA-1 of flume's resolved state
//! folder, as the merge queue's resident names its own. Each line is one
//! JSON object.
//! The client says `{"hello":"<client>/<version>"}`; flume host answers
//! `{"version", "protocol", "pid", "since"}`. The client then asks one
//! thing: `{"ask":"status"}`, answered by one `{"document": <answer>}`
//! line, the answer as `flume --json status` prints it, after which flume
//! host closes the connection; or `{"ask":"subscribe"}`, answered by a
//! `document` line at once and another each time the answer differs from
//! the last one sent, until the client closes it. flume host answers each
//! from the status it keeps ([`Kept`]): it reads a status again only after
//! a change, and the asks of one status at once share one read. Each ask
//! may name a
//! `place`, by its location, and ask each place's `line`; and, asking no
//! line, may name `repositories` by their folders, each read beside the
//! places under the answer's `repositories`. Or the client asks
//! `{"ask":"settle","place":<location>}`, with `"on_quiet":true` where the
//! agent's own quiet asks it, answered by one `{"taken":true}` line, after
//! which flume host closes the connection and settles the place itself:
//! a settle a hook asks for is a request to flume host, so a terminal
//! that closes the agent's pane ends only the client (121;
//! nothing-detached; one-resident-per-tool). A line flume
//! host cannot read gets `{"error": <words>}`, and the connection closes.
//! Or the client asks `{"ask":"read"}`, which reads flume's stores: flume
//! host brings each store into line, answers one
//! `{"document": {"stores": [{"store": <id>, "drive": <id>, "places": [...]}, ...], "closed": [{"store": <id>, "drive": <id>, "why": <words>}, ...]}}`
//! line, each open store in order of its drive's id and each store that
//! is not open with why, and closes the connection; or
//! `{"ask":"place","drive":<id>,"place":<id>}`, answered with that place's
//! facts alone from the store of that drive, `{"place": <facts>}`, or
//! `{"place": null}` where the store does not hold it, and
//! `{"ask":"places","drive":<id>}`, answered with every place of that
//! drive's store, `{"places": [...]}`, each read from the open store with
//! no run of the lead (each-tool-keeps-its-own-store-for-each-drive,
//! reads-go-through-the-resident). Or the client asks
//! `{"ask":"commit","drive":<id>,"events":[...]}`, each event written whole
//! as `{"name": "v<N>.<Name>", "args": {...}}`, an event of any version that
//! flume's store's schema holds, version 2's `StageEnded` among them: flume
//! host commits them
//! through that drive's store in one batch and answers
//! `{"committed": <n>}`, how many the store took, or `{"error": <words>}`
//! where the store refuses them or is not open
//! (each-command-of-flume-asks-flume-host). A `place`, a `places` and a
//! `commit` ask each require their drive, and a line that names none is
//! not read; where its store is not open, flume host opens it where an
//! attachment of the host names the drive, and answers an `error` naming
//! the drive otherwise. Or the client asks
//! `{"ask":"drives"}`, answered by `{"drives": [<id>, ...]}`, each drive
//! whose store is open, in order of its id. Or the client asks
//! `{"ask":"repositories","drives":{<drive id>:[<owner>/<name>, ...]}}`,
//! the repositories of each drive it links, whole, in place of every
//! drive's that an ask gave before: flume host keeps them
//! ([`crate::host::repositories`]), answers one `{"taken":true}` line, or
//! one `{"error": <words>}` naming each drive and name that does not read,
//! and closes the connection; its socket to the cloud of each account then
//! sends each drive that the account's `host.toml` names its repositories
//! (a-connected-host-registers-the-repositories-its-configuration-gives-each-drive).
//! A client that closes after its hello asked nothing: it reached flume
//! host, which says nothing of it.

use crate::host::repositories::Repositories;
use crate::resident::LeadAsk;
use crate::resident::{Say, GATHER};
use flume_core::{Answer, Engine};
use flume_seams::{DriveStore, DriveStores, Event, PlaceFacts, PlaceId};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::watch;
use tokio::time::{sleep, timeout, Instant};
use tokio_util::sync::CancellationToken;
use weir_resident::tasks::Tasks;

/// The variable the tests and a host name the user's own directory in,
/// which flume host's socket is in.
pub const USER_SCRATCH: &str = "FLUME_USER_SCRATCH";

/// The version of the lines flume host speaks: 4 since the asks of flume's
/// stores name their drive, `drives` gives each open store's, and a
/// `read`'s document holds a list of stores. The `repositories` ask is one
/// more, which changes no answer an older client reads, so the protocol
/// stays 4 (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
pub const PROTOCOL: u32 = 4;

/// How long either side waits for the other's hello or ask, and a client
/// for its answer.
pub const WITHIN: Duration = Duration::from_secs(60);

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
    /// flume's stores brought into line, their one document, then the
    /// connection closes.
    Read,
    /// The facts of the place by its id in the store of the drive alone,
    /// read with no run of the lead, then the connection closes.
    Place { drive: String, place: String },
    /// Every place of the store of the drive, read with no run of the
    /// lead, then the connection closes.
    Places { drive: String },
    /// The events committed through the store of the drive in one batch,
    /// how many it took, then the connection closes.
    Commit { drive: String, events: Vec<Event> },
    /// Each drive whose store is open, then the connection closes.
    Drives,
    /// The repositories of each drive a client links, by the drive's id,
    /// whole in place of the earlier, kept; one `taken` line, then the
    /// connection closes.
    Repositories {
        drives: BTreeMap<String, Vec<String>>,
    },
}

/// The place a client asks flume host to settle, by its location, and
/// whether its agent's own quiet asks it, so flume host first reads the
/// agent until it is quiet (121).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settling {
    pub place: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub on_quiet: bool,
}

/// How long flume host, or `flume settle --on-quiet`, reads a place's
/// agent for until it is quiet, before a settle its quiet asks for (121;
/// design 14).
pub const ON_QUIET_WITHIN: Duration = Duration::from_secs(60);

/// How often flume host reads the agent while it waits for its quiet.
pub const QUIET_EVERY: Duration = Duration::from_secs(1);

/// What status a client asks: one place's by its location, or every
/// place's, each place's line alone where `line`; and each repository it
/// names by its folder, read beside the places, which a line asks none of.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Asked {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub line: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repositories: Vec<String>,
}

/// The socket flume host answers on for the process whose environment
/// `var` reads, or the words saying why there is none.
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

/// The socket of the flume host whose state folder is `state`, in the
/// user's own directory as `var` names it.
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

/// The user's own directory: `$FLUME_USER_SCRATCH`, else `/tmp` resolved
/// and `flume-<uid>`.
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

/// The key a folder names its socket by: the first 10 hex digits of the
/// SHA-1 of its path's bytes, as the merge queue's resident keys its own.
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

/// Asks the flume host answering on `socket` for `asked`'s status: the
/// answer's JSON as `flume --json status` prints it, or the words saying
/// why none came. It builds no core and starts no process.
pub fn status_at(socket: &Path, asked: &Asked) -> Result<String, String> {
    let answer = ask_at(socket, Some(&Ask::Status(asked.clone())))?;
    answer
        .get("document")
        .map(Value::to_string)
        .ok_or_else(|| format!("flume host gave no document: {answer}"))
}

/// Asks the flume host answering on `socket` to read flume's stores: its
/// document's JSON, each store's id, its drive and its places, or the
/// words saying why none came. It builds no core and opens no store
/// (reads-go-through-the-resident).
pub fn store_at(socket: &Path) -> Result<String, String> {
    let answer = ask_at(socket, Some(&Ask::Read))?;
    answer
        .get("document")
        .map(Value::to_string)
        .ok_or_else(|| format!("flume host gave no document: {answer}"))
}

/// flume's store, from this host's flume host.
pub fn store() -> Result<String, String> {
    socket().and_then(|socket| store_at(&socket))
}

/// The socket of the flume host whose state folder is `state`, in the user's
/// own directory as this process's environment names it.
pub fn socket_of(state: &Path) -> Result<PathBuf, String> {
    socket_in(state, &|name: &str| std::env::var_os(name))
}

/// The drive store seam over flume host's socket: every process of
/// flume's but flume host reaches flume's store of a drive,
/// `flume_<drive>`, through it, reading its places by a `read` ask of its
/// `places`, one place by a `read` ask naming it, neither running the
/// lead, and committing by a `commit` ask, each naming the drive
/// (reads-go-through-the-resident, each-command-of-flume-asks-flume-host).
pub struct SocketDrive {
    socket: Result<PathBuf, String>,
    id: String,
    drive: String,
}

impl SocketDrive {
    /// The store of the drive `drive` of the flume host answering on
    /// `socket`, or the words saying why there is no socket, which each
    /// read and commit answers.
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
}

/// The stores of the host's drives over flume host's socket, each a
/// [`SocketDrive`] of its drive, and the drives whose stores flume host
/// holds open by a `drives` ask (reads-go-through-the-resident).
pub struct SocketDrives {
    socket: Result<PathBuf, String>,
}

impl SocketDrives {
    /// The stores of the flume host answering on `socket`, or the words
    /// saying why there is no socket, which each read and commit answers.
    pub fn new(socket: Result<PathBuf, String>) -> SocketDrives {
        SocketDrives { socket }
    }
}

impl DriveStores for SocketDrives {
    fn store(&self, drive: &str) -> Arc<dyn DriveStore> {
        Arc::new(SocketDrive::new(self.socket.clone(), drive))
    }

    fn drives(&self) -> Result<Vec<String>, String> {
        let socket = self.socket.as_ref().map_err(Clone::clone)?;
        let answer = ask_at(socket, Some(&Ask::Drives))?;
        serde_json::from_value(answer["drives"].clone())
            .map_err(|error| format!("flume host's drives, {answer}, are not flume's: {error}"))
    }
}

impl DriveStore for SocketDrive {
    fn id(&self) -> &str {
        &self.id
    }

    fn places(&self) -> Result<Vec<PlaceFacts>, String> {
        let answer = self.ask(&Ask::Places {
            drive: self.drive.clone(),
        })?;
        serde_json::from_value(answer["places"].clone())
            .map_err(|error| format!("flume host's places, {answer}, are not flume's: {error}"))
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

    /// Each move with no answer, from flume host's read of every place.
    fn unanswered(&self) -> Result<Vec<flume_seams::MoveFacts>, String> {
        Ok(flume_seams::unanswered_of(&self.places()?))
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
}

/// Asks the flume host answering on `socket` to settle the place
/// `settling` names; the words saying why it did not take the ask. It
/// waits for no settle, builds no core and starts no process
/// (nothing-detached).
pub fn settle_at(socket: &Path, settling: &Settling) -> Result<(), String> {
    let answer = ask_at(socket, Some(&Ask::Settle(settling.clone())))?;
    match answer.get("taken") {
        Some(Value::Bool(true)) => Ok(()),
        _ => Err(format!("flume host did not take the settle: {answer}")),
    }
}

/// Asks this host's flume host to settle the place `settling` names; the
/// words saying why it did not take the ask.
pub fn settle(settling: &Settling) -> Result<(), String> {
    socket().and_then(|socket| settle_at(&socket, settling))
}

/// Reaches the flume host answering on `socket`: says the hello, reads
/// its answer and closes, asking nothing; or is refused with the words
/// [`status_at`] gives where nothing answers, naming the socket and the
/// host's service manager. It builds no core and starts no process
/// (each-command-of-flume-asks-flume-host).
pub fn reach_at(socket: &Path) -> Result<(), String> {
    ask_at(socket, None).map(drop)
}

/// Reaches this host's flume host, as [`reach_at`] does.
pub fn reach() -> Result<(), String> {
    socket().and_then(|socket| reach_at(&socket))
}

/// Says the hello to the flume host answering on `socket`, asks `ask`
/// where given, and gives the first line of its answer, or its hello
/// where it asks nothing; the words saying why none came, or its refusal.
fn ask_at(socket: &Path, ask: Option<&Ask>) -> Result<Value, String> {
    use std::io::{BufRead, Write};
    let stream =
        std::os::unix::net::UnixStream::connect(socket).map_err(|e| unanswered(socket, e))?;
    stream
        .set_read_timeout(Some(WITHIN))
        .and_then(|()| stream.set_write_timeout(Some(WITHIN)))
        .map_err(|error| format!("bounding the ask of flume host: {error}"))?;
    let mut writer = stream
        .try_clone()
        .map_err(|error| format!("asking flume host: {error}"))?;
    let mut lines = std::io::BufReader::new(stream).lines();
    let mut send = |line: &Value| {
        writeln!(writer, "{line}").map_err(|error| format!("writing to flume host: {error}"))
    };
    let mut next = |what: &str| -> Result<Value, String> {
        let line = lines
            .next()
            .ok_or_else(|| format!("flume host closed the connection before {what}"))?
            .map_err(|error| format!("reading {what} from flume host: {error}"))?;
        serde_json::from_str(&line)
            .map_err(|error| format!("flume host's {what}, {line}, is not JSON: {error}"))
    };
    send(&json!({ "hello": format!("flume/{}", crate::VERSION) }))?;
    let named = next("its hello")?;
    if named.get("version").and_then(Value::as_str).is_none() {
        return Err(format!("flume host's hello names no version: {named}"));
    }
    let Some(ask) = ask else {
        return Ok(named);
    };
    send(&serde_json::to_value(ask).map_err(|e| e.to_string())?)?;
    let answer = next("its answer")?;
    if let Some(words) = answer.get("error") {
        let words = words
            .as_str()
            .map_or_else(|| words.to_string(), str::to_string);
        return Err(format!("flume host refused the ask: {words}"));
    }
    Ok(answer)
}

/// The status `asked` names, from this host's flume host: its answer, or
/// the refusal naming why none came.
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

/// How flume host reads the status a client asks.
pub trait Reads: Send + Sync + 'static {
    /// The answer's JSON, as `flume --json status` prints it.
    fn read(&self, asked: &Asked) -> impl Future<Output = String> + Send;
    /// The stamp of the held state that a read reads beside flume's
    /// store, which each write to it changes; none where it reads none.
    fn stamp(&self) -> impl Future<Output = u64> + Send {
        async { 0 }
    }
}

/// How flume host settles the place a client asks it to.
pub trait Settles: Send + Sync + 'static {
    /// Whether the place's agent is quiet: neither working nor asking,
    /// nor waiting on own work; a place with no agent is quiet (121).
    fn quiet(&self, place: &str) -> impl Future<Output = bool> + Send;
    /// Settles the place, as its agent's own quiet starts a settle where
    /// `on_quiet` (121, 212).
    fn settle(&self, place: &str, on_quiet: bool) -> impl Future<Output = ()> + Send;
}

/// How flume host answers a `read` ask, a `commit` ask and a `drives`
/// ask: through its lead of flume's stores of its drives, and through
/// each open store.
pub trait Drives: Send + Sync + 'static {
    /// flume's stores brought into line, then their document's JSON; or
    /// the words saying why it gives none.
    fn document(&self) -> impl Future<Output = Result<String, String>> + Send;
    /// Every place of the store of `drive`, read from the open store with
    /// no run of the lead; or the words saying why it gives none.
    fn places(&self, drive: &str) -> impl Future<Output = Result<Vec<PlaceFacts>, String>> + Send;
    /// The place of the id `id` in the store of `drive`, read from the open
    /// store with no run of the lead, none where the store does not hold
    /// it; or the words saying why it gives none.
    fn place(
        &self,
        drive: &str,
        id: &str,
    ) -> impl Future<Output = Result<Option<PlaceFacts>, String>> + Send;
    /// `events` committed through the open store of `drive` in one batch:
    /// how many it took, or the words saying why it took none.
    fn commit(
        &self,
        drive: &str,
        events: Vec<Event>,
    ) -> impl Future<Output = Result<u64, String>> + Send;
    /// Each drive whose store is open, in order of its id; or the words
    /// saying why they cannot be read.
    fn drives(&self) -> impl Future<Output = Result<Vec<String>, String>> + Send;
}

/// The reads and settles of the host's own core: each builds the core
/// afresh through [`Tasks::core`], as a settle does, and asks it status or
/// a settle (a-residents-core-stays-synchronous-behind-a-tokio-edge); a
/// `read` ask, and the opening of a drive's store that an ask names and
/// flume host holds not open, handed to the task that leads flume's
/// stores; and a `read` that names a place and a `commit` answered from
/// flume host's open store of their drive, on [`Tasks::core`].
pub struct CoreReads {
    build: crate::commands::Build,
    tasks: Tasks,
    store: tokio::sync::mpsc::UnboundedSender<LeadAsk>,
    opened: Arc<crate::resident::Opened>,
    state: Option<PathBuf>,
}

impl CoreReads {
    /// The core's reads on `tasks`, with each `read` ask and each opening
    /// of a store handed to `store`, and each read of a place and each
    /// commit made through the stores `opened` holds.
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
        }
    }

    /// The reads, each status stamped with the held state in flume's
    /// state folder `state`.
    pub fn stamping(self, state: &Path) -> CoreReads {
        CoreReads {
            state: Some(state.to_path_buf()),
            ..self
        }
    }

    /// The open store of `drive`; where it is not open, opened by the lead
    /// of the stores where flume host serves the drive, the attachments
    /// read again; or the words saying why not, naming the drive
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
}

impl Reads for CoreReads {
    async fn read(&self, asked: &Asked) -> String {
        let build = self.build.clone();
        let asked = asked.clone();
        crate::resident::core(&self.tasks, move || read_core(&*build, &asked))
            .await
            .unwrap_or_else(|words| Answer::refused(words).to_json())
    }

    async fn stamp(&self) -> u64 {
        let Some(state) = self.state.clone() else {
            return 0;
        };
        crate::resident::core(&self.tasks, move || stamp(&state))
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
    }
}

/// `asked`'s status from the core `build` gives, as its JSON.
pub fn read_core(build: &dyn Fn() -> Result<Engine, String>, asked: &Asked) -> String {
    let place = asked.place.as_deref().map(PlaceId::new);
    if asked.line && !asked.repositories.is_empty() {
        return Answer::refused(
            "a status of lines names no repository: ask the repositories without line",
        )
        .to_json();
    }
    match build() {
        Ok(core) if asked.line => core.lines(place.as_ref()),
        Ok(core) => core.status_of(place.as_ref(), &asked.repositories),
        Err(words) => Answer::refused(words),
    }
    .to_json()
}

/// The status flume host keeps for each ask of it, the document its last
/// read gave. A read serves an ask where it began after the ask arrived,
/// or where nothing changed between its start and the ask: no move of
/// `changed`, which each settle and each commit of flume's store makes,
/// and the same stamp of the held state ([`Reads::stamp`]). Otherwise the
/// ask waits its turn for the next read, which the asks waiting with it
/// share. So many asks of one status make one read in flight, and each
/// answer holds every change made before its ask arrived
/// (reads-go-through-the-resident, one-read-in-flight,
/// flume-host-answers-status-from-the-status-it-keeps).
#[derive(Default)]
pub struct Kept {
    asks: Mutex<BTreeMap<Asked, Arc<Keeping>>>,
    ticks: AtomicU64,
}

/// One ask's kept status, and the turn to read it again.
#[derive(Default)]
struct Keeping {
    read: Mutex<Option<(Mark, String)>>,
    turn: tokio::sync::Mutex<()>,
}

/// When an ask arrived or a read began, in the order of [`Kept`]'s ticks,
/// with the move of `changed` and the stamp of the held state then.
#[derive(Clone, Copy)]
struct Mark {
    tick: u64,
    moves: u64,
    stamp: u64,
}

impl Keeping {
    /// The kept document, where its read serves the ask `arrived` marks.
    fn serves(&self, arrived: Mark) -> Option<String> {
        held(&self.read)
            .as_ref()
            .filter(|(began, _)| {
                began.tick > arrived.tick
                    || (began.moves, began.stamp) == (arrived.moves, arrived.stamp)
            })
            .map(|(_, document)| document.clone())
    }

    /// The move of `changed` that the kept read began at.
    fn moves(&self) -> Option<u64> {
        held(&self.read).as_ref().map(|(began, _)| began.moves)
    }
}

impl Kept {
    /// `asked`'s status as `reads` reads it, from a read that serves this
    /// ask. A status read before the newest move, which no ask waits on,
    /// is let go.
    pub async fn status<R: Reads>(
        &self,
        reads: &R,
        asked: &Asked,
        changed: &watch::Receiver<u64>,
    ) -> String {
        let arrived = self.mark(reads, changed).await;
        let keeping = {
            let mut asks = held(&self.asks);
            asks.retain(|_, keeping| {
                Arc::strong_count(keeping) > 1 || keeping.moves() == Some(arrived.moves)
            });
            asks.entry(asked.clone()).or_default().clone()
        };
        if let Some(document) = keeping.serves(arrived) {
            return document;
        }
        let _turn = keeping.turn.lock().await;
        if let Some(document) = keeping.serves(arrived) {
            return document;
        }
        let began = self.mark(reads, changed).await;
        let document = reads.read(asked).await;
        *held(&keeping.read) = Some((began, document.clone()));
        document
    }

    /// The mark of this moment.
    async fn mark<R: Reads>(&self, reads: &R, changed: &watch::Receiver<u64>) -> Mark {
        let tick = self.ticks.fetch_add(1, Ordering::SeqCst);
        let moves = *changed.borrow();
        let stamp = reads.stamp().await;
        Mark { tick, moves, stamp }
    }
}

/// What `lock` holds, though a thread panicked holding it.
fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Whether a change to the entry named `name` in flume's state folder
/// changes status: flume's log and the locks change nothing it reads.
fn counts(name: &str) -> bool {
    name != "flume.log" && !name.ends_with(".lock")
}

/// The stamp of the held state in flume's state folder `state`: the path
/// of each entry that [`counts`] outside flume's stores, and each file's
/// length and time of change, so each write to the held state changes it.
/// A command writes the held state itself, and the watch of the folder
/// hears that write only after the command's next ask can arrive.
pub fn stamp(state: &Path) -> u64 {
    use std::hash::{Hash, Hasher};
    fn walk(dir: &Path, top: bool, sum: &mut u64) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            let stores = top && name == crate::profiles::DRIVE_STORES;
            let (Ok(meta), true) = (entry.metadata(), counts(&name) && !stores) else {
                continue;
            };
            let path = entry.path();
            let mut hasher = std::hash::DefaultHasher::new();
            path.hash(&mut hasher);
            if meta.is_dir() {
                walk(&path, false, sum);
            } else {
                (meta.len(), meta.modified().ok()).hash(&mut hasher);
            }
            *sum = sum.wrapping_add(hasher.finish());
        }
    }
    let mut sum = 0;
    walk(state, true, &mut sum);
    sum
}

/// When flume host started, for its hello.
fn since() -> &'static str {
    static SINCE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    SINCE.get_or_init(|| {
        chrono::DateTime::<chrono::Utc>::from(std::time::SystemTime::now())
            .to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
    })
}

/// Binds flume host's socket at `socket`, its directory made the user's
/// alone, a socket no process answers on taken away first; the words
/// saying why not. The caller holds the resident's lock, so no other
/// flume host's socket is taken away.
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

/// Serves `listener` until the token of `tasks` is cancelled: each
/// connection on a task of its own, on a scope of `tasks`, each status
/// answered from the status it keeps ([`Kept`]), a subscription read
/// again at each move of `changed`, the moves that come within
/// [`GATHER`] of the first making one read, a settle asked run on its
/// connection's task, and the repositories a client gives kept by
/// `repositories`. It ends once every connection's task has
/// (workers-end-with-their-owner).
pub async fn serve<R: Reads + Settles + Drives>(
    listener: UnixListener,
    reads: Arc<R>,
    repositories: Arc<Repositories>,
    changed: watch::Receiver<u64>,
    tasks: &Tasks,
    say: Say,
) {
    let connections = tasks.scope();
    let stop = tasks.token().clone();
    let kept = Arc::new(Kept::default());
    loop {
        tokio::select! {
            _ = stop.cancelled() => break,
            accepted = listener.accept() => match accepted {
                Ok((stream, _)) => {
                    let reads = reads.clone();
                    let kept = kept.clone();
                    let changed = changed.clone();
                    let say = say.clone();
                    let given = Given {
                        repositories: repositories.clone(),
                        tasks: connections.clone(),
                    };
                    connections.spawn(move |stop| async move {
                        if let Err(words) = connection(stream, &*reads, &kept, &given, changed, stop).await {
                            say(&format!("a client's connection ended: {words}"));
                        }
                    });
                }
                Err(error) => say(&format!("accepting a client: {error}")),
            },
        }
    }
    connections.stop().await;
}

/// The repositories a client gives, kept by their holder through the
/// core's calls of `tasks`.
struct Given {
    repositories: Arc<Repositories>,
    tasks: Tasks,
}

/// One client's connection: its hello, then its one ask.
async fn connection<R: Reads + Settles + Drives>(
    stream: UnixStream,
    reads: &R,
    kept: &Kept,
    given: &Given,
    mut changed: watch::Receiver<u64>,
    stop: CancellationToken,
) -> Result<(), String> {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();
    let mut next = async || -> Result<Option<String>, String> {
        timeout(WITHIN, lines.next_line())
            .await
            .map_err(|_| format!("no line within {} seconds", WITHIN.as_secs()))?
            .map_err(|error| format!("reading a client: {error}"))
    };
    let hello = next().await?.ok_or("the client closed before its hello")?;
    if serde_json::from_str::<Value>(&hello)
        .ok()
        .and_then(|hello| hello.get("hello").cloned())
        .is_none()
    {
        let words = format!("flume host reads a hello first, and read {hello}");
        send(&mut writer, &json!({ "error": words })).await?;
        return Err(words);
    }
    send(
        &mut writer,
        &json!({
            "version": crate::VERSION,
            "protocol": PROTOCOL,
            "pid": std::process::id(),
            "since": since(),
        }),
    )
    .await?;
    // A client that closes after its hello reached flume host and asked
    // nothing, which flume host says nothing of.
    let Some(line) = next().await? else {
        return Ok(());
    };
    let ask = match serde_json::from_str::<Ask>(&line) {
        Ok(ask) => ask,
        Err(error) => {
            let words = format!("flume host cannot read the line {line}: {error}");
            send(&mut writer, &json!({ "error": words })).await?;
            return Err(words);
        }
    };
    match ask {
        Ask::Settle(settling) => {
            send(&mut writer, &json!({ "taken": true })).await?;
            drop(writer);
            settle_asked(reads, &settling, &stop).await;
            Ok(())
        }
        Ask::Status(asked) => {
            let document = kept.status(reads, &asked, &changed).await;
            send(&mut writer, &document_line(&document)).await
        }
        Ask::Place { drive, place } => match reads.place(&drive, &place).await {
            Ok(place) => send(&mut writer, &json!({ "place": place })).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::Places { drive } => match reads.places(&drive).await {
            Ok(places) => send(&mut writer, &json!({ "places": places })).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::Read => match reads.document().await {
            Ok(document) => send(&mut writer, &document_line(&document)).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::Commit { drive, events } => match reads.commit(&drive, events).await {
            Ok(committed) => send(&mut writer, &json!({ "committed": committed })).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::Drives => match reads.drives().await {
            Ok(drives) => send(&mut writer, &json!({ "drives": drives })).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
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
            changed.borrow_and_update();
            let mut last = kept.status(reads, &asked, &changed).await;
            send(&mut writer, &document_line(&last)).await?;
            loop {
                tokio::select! {
                    _ = stop.cancelled() => return Ok(()),
                    line = next() => match line {
                        Ok(None) => return Ok(()),
                        Ok(Some(_)) => {}
                        Err(_) => return Ok(()),
                    },
                    moved = changed.changed() => {
                        if moved.is_err() {
                            return Ok(());
                        }
                        tokio::select! {
                            _ = stop.cancelled() => return Ok(()),
                            _ = sleep(GATHER) => {}
                        }
                        changed.borrow_and_update();
                        let now = kept.status(reads, &asked, &changed).await;
                        if now != last {
                            send(&mut writer, &document_line(&now)).await?;
                            last = now;
                        }
                    }
                }
            }
        }
    }
}

/// The settle a client asked: where its agent's quiet asked it, the agent
/// read each [`QUIET_EVERY`] until it is quiet or [`ON_QUIET_WITHIN`] has
/// passed, a stop meanwhile ending it with no settle; then the place
/// settled, which runs to its end (121; workers-end-with-their-owner).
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

/// Writes `line` and a newline to the client.
async fn send(writer: &mut tokio::net::unix::OwnedWriteHalf, line: &Value) -> Result<(), String> {
    let mut bytes = line.to_string().into_bytes();
    bytes.push(b'\n');
    writer
        .write_all(&bytes)
        .await
        .map_err(|error| format!("writing to a client: {error}"))
}

/// Moves `changed` at each event in flume's state folder `state` that
/// changes it, outside its log, its locks and flume's stores, until
/// `stop` is cancelled: each command of flume's writes its places' state
/// there
/// (residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).
/// The watch asks the system for no event of an open, and counts no event
/// that only says a file was opened or read ([`changes_held_state`]).
/// The words saying why it watches nothing.
pub fn watch_state(
    state: &Path,
    changed: watch::Sender<u64>,
) -> Result<notify::RecommendedWatcher, String> {
    use notify::Watcher as _;
    let roots: Vec<PathBuf> = std::iter::once(state.to_path_buf())
        .chain(state.canonicalize().ok())
        .collect();
    let heard = move |event: notify::Result<notify::Event>| {
        if event.is_ok_and(|event| changes_held_state(&event, &roots)) {
            changed.send_modify(|moves| *moves = moves.wrapping_add(1));
        }
    };
    // notify's own default asks inotify for each open of a file as well,
    // which here would only be counted out.
    let config = notify::Config::default()
        .with_event_kinds(notify::EventKindMask::CORE | notify::EventKindMask::ACCESS_CLOSE);
    let mut watcher = notify::RecommendedWatcher::new(heard, config)
        .map_err(|error| format!("watching flume's state folder: {error}"))?;
    watcher
        .watch(state, notify::RecursiveMode::Recursive)
        .map_err(|error| format!("watching {}: {error}", state.display()))?;
    Ok(watcher)
}

/// Whether `event`, in the state folder that `roots` name, changes the
/// held state: it changes a path there that [`counts`], outside flume's
/// stores, whose own files flume host writes as it brings them into line
/// and which change nothing status reads. An event that only says a file
/// was opened, read or closed after a read changes nothing. On Linux,
/// inotify reports each open and read, and each status and each run of
/// the lead reads the places' documents here: such an event counted as a
/// change has flume host read them again, which opens them again, with no
/// end, and a `read` ask then waits on the lead's runs (macOS's FSEvents
/// reports no read). A close after a write is a change. The merge queue's
/// host counts file events by the same rule.
fn changes_held_state(event: &notify::Event, roots: &[PathBuf]) -> bool {
    use notify::event::{AccessKind, AccessMode, EventKind};
    if matches!(event.kind, EventKind::Access(access) if access != AccessKind::Close(AccessMode::Write))
    {
        return false;
    }
    event.paths.iter().any(|path| {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy())
            .unwrap_or_default();
        let in_stores = roots
            .iter()
            .any(|root| path.starts_with(root.join(crate::profiles::DRIVE_STORES)));
        counts(&name) && !in_stores
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use weir_resident::kit::{self, Setup};

    /// Reads that give the answer the test holds, counting themselves;
    /// and settles that record when they ran, the agent read quiet from
    /// its `quiet_at`th read on, and never where it holds none.
    #[derive(Default)]
    struct Held {
        answer: Mutex<String>,
        reads: Mutex<Vec<Asked>>,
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
    }

    impl Reads for Held {
        async fn read(&self, asked: &Asked) -> String {
            self.reads.lock().unwrap().push(asked.clone());
            let gate = self.gate.lock().unwrap().clone();
            if let Some(gate) = gate {
                gate.notified().await;
            }
            self.answer.lock().unwrap().clone()
        }
    }

    /// The stand-in for flume host's lead of its stores: the document of
    /// the stores it holds, as `DriveLead` gives it.
    impl Drives for Held {
        async fn document(&self) -> Result<String, String> {
            *self.led.lock().unwrap() += 1;
            let mut stores = vec![];
            let held = self.stores.lock().unwrap().clone();
            for (drive, store) in held {
                stores.push(json!({
                    "store": store.id(),
                    "drive": drive,
                    "places": store.places()?,
                }));
            }
            Ok(json!({ "stores": stores }).to_string())
        }

        async fn places(&self, drive: &str) -> Result<Vec<PlaceFacts>, String> {
            self.open(drive)?.places()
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
    }

    impl Held {
        /// The store of `drive` the test's flume host holds open.
        fn open(&self, drive: &str) -> Result<Arc<dyn flume_seams::DriveStore>, String> {
            self.stores
                .lock()
                .unwrap()
                .get(drive)
                .cloned()
                .ok_or_else(|| format!("the test's flume host holds no store of {drive} open"))
        }

        /// The test's flume host holding `store` open as the store of
        /// `drive`.
        fn hold(&self, drive: &str, store: Arc<dyn flume_seams::DriveStore>) {
            self.stores.lock().unwrap().insert(drive.to_string(), store);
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
        changed: watch::Sender<u64>,
        stop: CancellationToken,
        handle: tokio::task::JoinHandle<()>,
    }

    fn served(test: &str) -> Served {
        let held = Arc::new(Held::default());
        *held.answer.lock().unwrap() = r#"{"status":{"n":1}}"#.into();
        serving(scratch(test).join("host.sock"), held, Tasks::new(), quiet())
    }

    /// `held` served on `socket`, on `tasks`, saying each line of its own
    /// to `say`.
    fn serving(socket: PathBuf, held: Arc<Held>, tasks: Tasks, say: Say) -> Served {
        let listener = bind(&socket).expect("the socket");
        let (changed, following) = watch::channel(0);
        let stop = tasks.token().clone();
        let (holder, _) = Repositories::over(socket.parent().expect("the socket's folder"));
        let repositories = Arc::new(holder);
        let (reads, given, serving) = (held.clone(), repositories.clone(), tasks.clone());
        let handle = tasks.spawn(move |_| async move {
            serve(listener, reads, given, following, &serving, say).await;
        });
        Served {
            socket,
            held,
            repositories,
            changed,
            stop,
            handle,
        }
    }

    async fn client(socket: &Path, ask: &str) -> tokio::io::Lines<BufReader<UnixStream>> {
        let mut stream = UnixStream::connect(socket).await.expect("connected");
        stream
            .write_all(format!("{{\"hello\":\"test/1\"}}\n{ask}\n").as_bytes())
            .await
            .unwrap();
        BufReader::new(stream).lines()
    }

    async fn line(lines: &mut tokio::io::Lines<BufReader<UnixStream>>) -> Option<Value> {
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
        // The asks of one store require their drive: a line that names
        // none is not read.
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

    #[test]
    fn a_line_names_no_repository() {
        let asked = Asked {
            line: true,
            repositories: vec!["/r".into()],
            ..Asked::default()
        };
        let built = std::sync::atomic::AtomicBool::new(false);
        let answer = read_core(
            &|| {
                built.store(true, std::sync::atomic::Ordering::SeqCst);
                Err("no core".into())
            },
            &asked,
        );
        assert!(answer.contains("names no repository"), "{answer}");
        assert!(
            !built.load(std::sync::atomic::Ordering::SeqCst),
            "no core is built"
        );
    }

    #[tokio::test]
    async fn a_status_is_one_document_then_the_end() {
        let served = served("status");
        let mut lines = client(&served.socket, r#"{"ask":"status","line":true}"#).await;
        let named = line(&mut lines).await.unwrap();
        assert_eq!(named["version"], crate::VERSION);
        assert_eq!(named["protocol"], PROTOCOL);
        assert_eq!(named["pid"], std::process::id());
        assert_eq!(
            line(&mut lines).await.unwrap(),
            json!({"document": {"status": {"n": 1}}})
        );
        assert_eq!(line(&mut lines).await, None, "flume host closed it");
        assert_eq!(
            served.held.reads.lock().unwrap().clone(),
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
        assert_eq!(read.unwrap(), r#"{"status":{"n":1}}"#);
        served.stop.cancel();
        served.handle.await.unwrap();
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
        assert_eq!(
            line(&mut lines).await.unwrap(),
            json!({"document": {"status": {"n": 1}}})
        );
        // A move with the same answer sends nothing; one with another
        // answer sends it, the moves within the gather making one read.
        served.changed.send_modify(|n| *n += 1);
        sleep(GATHER * 2).await;
        *served.held.answer.lock().unwrap() = r#"{"status":{"n":2}}"#.into();
        for _ in 0..5 {
            served.changed.send_modify(|n| *n += 1);
        }
        assert_eq!(
            line(&mut lines).await.unwrap(),
            json!({"document": {"status": {"n": 2}}})
        );
        assert_eq!(
            served.held.reads.lock().unwrap().len(),
            3,
            "the first read, the unchanged one and one for the five moves"
        );
        served.stop.cancel();
        served.handle.await.unwrap();
    }

    #[test]
    fn asks_at_once_share_one_read_and_a_change_reads_it_again() {
        kit::run(Setup::default(), |kit| async move {
            let held = Arc::new(Held::default());
            *held.answer.lock().unwrap() = r#"{"status":{"n":1}}"#.into();
            let gate = Arc::new(tokio::sync::Notify::new());
            *held.gate.lock().unwrap() = Some(gate.clone());
            let served = serving(
                kit.state().join("host.sock"),
                held,
                kit.tasks().scope(),
                quiet(),
            );
            // Three asks at once, the first one's read held until each
            // connection waits: the clock moves only then.
            let mut asks = vec![];
            for _ in 0..3 {
                asks.push(client(&served.socket, r#"{"ask":"status"}"#).await);
            }
            sleep(Duration::from_secs(1)).await;
            assert_eq!(
                served.held.reads.lock().unwrap().len(),
                1,
                "one read in flight"
            );
            *served.held.gate.lock().unwrap() = None;
            gate.notify_one();
            for mut lines in asks {
                line(&mut lines).await.expect("its hello");
                assert_eq!(
                    line(&mut lines).await,
                    Some(json!({"document": {"status": {"n": 1}}}))
                );
            }
            // An ask with no change since is answered from the kept read,
            // and an ask after a change reads again.
            *served.held.answer.lock().unwrap() = r#"{"status":{"n":2}}"#.into();
            let ask = json!({"ask": "status"});
            assert_eq!(
                answer(&served, &ask).await,
                Some(json!({"document": {"status": {"n": 1}}}))
            );
            served.changed.send_modify(|n| *n += 1);
            assert_eq!(
                answer(&served, &ask).await,
                Some(json!({"document": {"status": {"n": 2}}}))
            );
            assert_eq!(served.held.reads.lock().unwrap().len(), 2);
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
            let first = stamp(&state);
            write("flume.log", "a line");
            write("places/one.lock", "");
            write(
                &format!("{}/flume_local/log", crate::profiles::DRIVE_STORES),
                "an event",
            );
            assert_eq!(stamp(&state), first, "the log, a lock and the stores");
            write("places/one.json", r#"{"started":"yes"}"#);
            assert_ne!(stamp(&state), first, "a write to the held state");
        });
    }

    #[test]
    fn a_read_of_the_held_state_changes_nothing() {
        // On Linux, inotify reports each open and read of a file, and each
        // read of the held state opens the places' documents: such an event
        // counted as a change had the lead run again with no end, and a
        // `store` ask waited on it (residents-learn-of-change-from-events-
        // and-poll-once-a-minute-as-a-backstop).
        use notify::event::{
            AccessKind, AccessMode, CreateKind, DataChange, EventKind, ModifyKind, RemoveKind,
            RenameMode,
        };
        let state = PathBuf::from("/state/flume");
        let roots = [state.clone()];
        let at = |kind: EventKind, path: &str| {
            changes_held_state(&notify::Event::new(kind).add_path(state.join(path)), &roots)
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

    /// Asks `ask` of `served` and reads its answer: the `taken` line, and
    /// then the connection's end.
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

    /// command-line's "A read": flume host served over the store of
    /// `local` holding one place and the empty store of an attached drive.
    #[test]
    fn a_read_gives_the_stores_document() {
        kit::run(Setup::default(), |kit| async move {
            let place = a_place(ONE, "fix/store-drives");
            let local = Arc::new(flume_fakes::FakeDriveStore::new("flume_local"));
            local.seed(&[place.launched_event()]);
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
                json!({"document": {"stores": [
                    {"store": "flume_drv-a", "drive": "drv-a", "places": []},
                    {"store": "flume_local", "drive": "local", "places": [place]},
                ]}})
            );
            assert_eq!(line(&mut lines).await, None, "flume host closed it");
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
            },
        )
    }

    const ONE: &str = "0af7651916cd43dd8448eb211c80319c";
    const TWO: &str = "4bf92f3577b34da6a3ce929d0e0e4736";

    /// flume host served in the kit over a fake store of `local` holding
    /// `places`.
    fn over_a_store(
        kit: &kit::Kit,
        places: &[PlaceFacts],
    ) -> (Served, Arc<flume_fakes::FakeDriveStore>) {
        let store = Arc::new(flume_fakes::FakeDriveStore::new("flume_local"));
        let launches: Vec<Event> = places.iter().map(PlaceFacts::launched_event).collect();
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

    /// command-line's "A read of one place" and "A read with no drive".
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

    #[test]
    fn a_commit_ask_commits_through_the_open_store() {
        kit::run(Setup::default(), |kit| async move {
            let (served, store) = over_a_store(&kit, &[]);
            let launch = a_place(ONE, "fix/one").launched_event();
            let ask = json!({"ask": "commit", "drive": "local", "events": [launch]});
            assert_eq!(answer(&served, &ask).await, Some(json!({ "committed": 1 })));
            assert_eq!(answer(&served, &ask).await, Some(json!({ "committed": 0 })));
            assert_eq!(store.events(), vec![launch.clone()]);
            // A commit that names no drive is refused, and commits nothing.
            let refused = answer(&served, &json!({"ask": "commit", "events": [launch]}))
                .await
                .expect("an answer");
            assert!(refused["error"].is_string(), "{refused}");
            assert_eq!(store.commits().len(), 2, "the commits asked of the store");
        });
    }

    /// command-line's "A failed run's end of version 2".
    #[test]
    fn a_commit_ask_takes_a_failed_end_of_version_two() {
        kit::run(Setup::default(), |kit| async move {
            let place = a_place(ONE, "update/one");
            let (served, store) = over_a_store(&kit, std::slice::from_ref(&place));
            let run = flume_seams::RunFacts {
                run_id: "019ad4c8-2b3c-7d4e-8f5a-6b7c8d9e0f1a".into(),
                run: 1,
                started_at: "2026-12-05T09:20:00Z".into(),
                ends: vec![],
            };
            let started = place.started_event("main.move#1/1", &run);
            let failed = flume_seams::RunEndFacts {
                end: 1,
                outcome: "failed".into(),
                ended_at: "2026-12-05T09:40:00Z".into(),
            };
            let ended = place.run_ended_event(&run, &failed);
            assert_eq!(ended.name(), "v2.StageEnded");
            for event in [started, ended] {
                let ask = json!({"ask": "commit", "drive": "local", "events": [event]});
                assert_eq!(answer(&served, &ask).await, Some(json!({ "committed": 1 })));
            }
            let held = store.place(ONE).expect("a read").expect("the place");
            let runs = &held.stage("main.move#1/1").expect("the stage").runs;
            assert_eq!(runs.len(), 1, "{held:?}");
            assert_eq!(runs[0].ends, vec![failed]);
        });
    }

    #[test]
    fn a_refused_commit_ask_commits_nothing() {
        kit::run(Setup::default(), |kit| async move {
            let (served, store) = over_a_store(&kit, &[]);
            let mut place = a_place(ONE, "fix/one");
            place.ended = Some(flume_seams::EndedFacts {
                outcome: "dropped".into(),
                commit: None,
                ended_at: "2026-11-30T09:55:00Z".into(),
            });
            let ended = place.ended_event().expect("its end");
            let refused = answer(
                &served,
                &json!({"ask": "commit", "drive": "local", "events": [ended]}),
            )
            .await
            .expect("an answer");
            let words = refused["error"].as_str().expect("an error line");
            assert!(words.contains(ONE), "{refused}");
            assert_eq!(store.events(), vec![]);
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
            let answered = kit
                .tasks()
                .core(move || {
                    let drive = drives.store("local");
                    let launch = [place.launched_event()];
                    (
                        drive.id().to_string(),
                        drive.commit(&launch),
                        drive.commit(&launch),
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
            assert_eq!(local.events().len(), 1, "local's events");
            assert_eq!(attached.events(), vec![], "drv-a's events");
            assert_eq!(*served.held.led.lock().unwrap(), 0, "the lead's runs");
            // A drive with no socket refuses each call with its words.
            let unsocketed = SocketDrive::new(Err("no state folder".into()), "local");
            assert_eq!(unsocketed.places(), Err("no state folder".to_string()));
        });
    }

    /// command-line's "The drives": flume host served over the stores of
    /// `local` and one attached drive.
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
            let read = kit.tasks().core(move || drives.drives()).await;
            assert_eq!(read, Ok(vec!["drv-a".to_string(), "local".to_string()]));
        });
    }

    /// The repositories `served`'s holder holds, by drive.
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
        assert_eq!(hello["version"], json!(crate::VERSION));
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

    /// Asks `ask` of `served` and reads its answer: the hello, one `error`
    /// line, whose words it gives, and then the connection's end.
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
            *held.answer.lock().unwrap() = r#"{"status":{"n":1}}"#.into();
            let served = serving(
                kit.state().join("host.sock"),
                held,
                kit.tasks().scope(),
                say,
            );
            let reached = served.socket.clone();
            kit.tasks()
                .core(move || reach_at(&reached))
                .await
                .expect("flume host answers the hello");
            let asked = served.socket.clone();
            let read = kit
                .tasks()
                .core(move || status_at(&asked, &Asked::default()))
                .await;
            assert_eq!(read.unwrap(), r#"{"status":{"n":1}}"#, "the next client");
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
            let (_changed, following) = watch::channel(0);
            let tasks = kit.tasks().scope();
            let serving = tasks.clone();
            let (holder, _) = Repositories::over(kit.state());
            let given = Arc::new(holder);
            let handle = tasks.spawn(move |_| async move {
                serve(listener, reads, given, following, &serving, quiet()).await;
            });
            // Each ask is answered with the panic as a refusal, the second
            // once the first panicked, so flume host serves on.
            for _ in 0..2 {
                let asked = socket.clone();
                let read = kit
                    .tasks()
                    .core(move || status_at(&asked, &Asked::default()))
                    .await
                    .expect("flume host answers the status ask");
                let answer: Answer = serde_json::from_str(&read).expect("an answer's JSON");
                assert_eq!(
                    answer.refusal(),
                    Some("the core panicked: a core that panics"),
                    "{read}"
                );
            }
            tasks.stop().await;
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
                .core(move || reach_at(&reached))
                .await
                .unwrap_err();
            assert!(words.contains(&socket.display().to_string()), "{words}");
            assert!(words.contains("service manager runs flume host"), "{words}");
        });
    }
}
