//! flume host's socket (flume-host-serves-status-and-its-subscription-on-
//! its-socket; residents-speak-json-lines-over-a-unix-socket): status, and
//! a subscription to status, served by the host's resident, and the client
//! every other surface asks it through.
//!
//! The socket is `host-<key>.sock` in the user's own directory, `/tmp`
//! resolved and `flume-<uid>`, or `$FLUME_USER_SCRATCH` where set, the key
//! the first 10 hex digits of the SHA-1 of flume's resolved state folder,
//! as the merge queue's resident names its own. Each line is one JSON
//! object. The client says `{"hello":"<client>/<version>"}`; flume host
//! answers `{"version", "protocol", "pid", "since"}`. The client then asks
//! one thing: `{"ask":"status"}`, answered by one `{"document": <answer>}`
//! line, the answer as `flume --json status` prints it, after which flume
//! host closes the connection; or `{"ask":"subscribe"}`, answered by a
//! `document` line at once and another each time the answer differs from
//! the last one sent, until the client closes it. Each ask may name a
//! `place`, by its location, and ask each place's `line`; and, asking no
//! line, may name `repositories` by their folders, each read beside the
//! places under the answer's `repositories`. Or the client asks
//! `{"ask":"settle","place":<location>}`, with `"on_quiet":true` where the
//! agent's own quiet asks it, answered by one `{"taken":true}` line, after
//! which flume host closes the connection and settles the place itself: a
//! settle a hook asks for is a request to flume host, so a terminal that
//! closes the agent's pane ends only the client (nothing-detached;
//! one-resident-per-tool). A line flume host cannot read gets `{"error":
//! <words>}`, and the connection closes. Or the client asks
//! `{"ask":"store"}`: flume host answers one `{"document": {"store": <id>,
//! "places": [...]}}` line, each place its id, its state and its events in
//! the order committed, and closes the connection
//! (each-tool-keeps-its-own-store-for-each-drive). Or the client asks
//! `{"ask":"act","request":<id>,"folder":<path>,"env":{...}, "act":<the
//! command>}`: flume host runs the command's act in the place's task, where
//! the command ran and with the variables it read, answers one
//! `{"document": <answer>}` line once the act's answer stands, or a hook's
//! own words as `{"printed": <words>, "code": <exit>}`, and closes the
//! connection; a relay's act holds the connection, each line of the
//! client's its input and each line of flume host's one the relay gives,
//! the answer's `document` line last.

use crate::resident::{Say, GATHER};
use flume_core::{Answer, Engine};
use flume_seams::PlaceId;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::watch;
use tokio::time::{sleep, timeout, Instant};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

/// The variable the tests and a host name the user's own directory in,
/// which flume host's socket is in.
pub const USER_SCRATCH: &str = "FLUME_USER_SCRATCH";

/// The version of the lines flume host speaks.
pub const PROTOCOL: u32 = 1;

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
    /// flume's store, its one document, then the connection closes.
    Store,
    /// A command's act, run in the place's task, its answer once it stands,
    /// then the connection closes.
    Act(Acting),
}

/// A command's act as it sends it flume host: the command as parsed, the
/// request's id, 32 hexadecimal digits, the folder it ran in and the
/// variables it reads; a hook's whole environment, the program its parent
/// runs and what it read on its standard input.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Acting {
    pub request: String,
    pub folder: PathBuf,
    #[serde(default)]
    pub env: std::collections::BTreeMap<String, String>,
    pub act: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ran: Option<PathBuf>,
}

/// Why a command's act came back with no answer: no flume host answered,
/// its connection ended before the answer, or the command refused itself
/// before asking.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unanswered {
    NoHost(String),
    Lost(String),
    Refused(String),
}

impl Unanswered {
    /// The words a command gives for it.
    pub fn words(&self) -> String {
        match self {
            Unanswered::NoHost(words) | Unanswered::Refused(words) => words.clone(),
            Unanswered::Lost(why) => format!(
                "the connection to flume host ended before its answer ({why}): whether flume host took the request is not known, and `flume status` gives the place"
            ),
        }
    }
}

/// The place a client asks flume host to settle, by its location, and
/// whether its agent's own quiet asks it, so flume host first reads the
/// agent until it is quiet (121).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Settling {
    pub place: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub on_quiet: bool,
    /// The place at its repository's `places` folder that its name may
    /// name instead, which flume host takes where its store holds no
    /// place at `place` and one there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub or: Option<String>,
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
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asked {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// The place at its repository's `places` folder that its name may
    /// name instead, which flume host takes where its store holds no
    /// place at `place` and one there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub or: Option<String>,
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
    let resolved = state.canonicalize().map_err(|error| {
        // The socket flume host will answer on once it runs, named by the
        // folder it then makes, so the words name it all the same.
        let would = user_dir(&var)
            .map(|dir| format!(" at {}", dir.join(format!("host-{}.sock", key(&resolved_as_made(&state)))).display()))
            .unwrap_or_default();
        format!(
            "flume host answers on no socket{would}: flume's state folder {} is not there ({error}), so flume host has never run as this user",
            state.display()
        )
    })?;
    Ok(user_dir(&var)?.join(format!("host-{}.sock", key(&resolved))))
}

/// The path `folder` resolves to once it is made: its nearest folder that
/// stands, resolved, with the rest of its path after it.
fn resolved_as_made(folder: &Path) -> PathBuf {
    let mut rest: Vec<&std::ffi::OsStr> = vec![];
    let mut at = folder;
    loop {
        if let Ok(resolved) = at.canonicalize() {
            return rest
                .iter()
                .rev()
                .fold(resolved, |path, part| path.join(part));
        }
        match (at.parent(), at.file_name()) {
            (Some(parent), Some(name)) => {
                rest.push(name);
                at = parent;
            }
            _ => return folder.to_path_buf(),
        }
    }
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
pub(crate) fn unanswered(socket: &Path, error: impl std::fmt::Display) -> String {
    format!(
        "flume host answers on no socket at {} ({error})",
        socket.display()
    )
}

/// Asks the flume host answering on `socket` for `asked`'s status: the
/// answer's JSON as `flume --json status` prints it, or the words saying
/// why none came. It builds no core and starts no process.
pub fn status_at(socket: &Path, asked: &Asked) -> Result<String, String> {
    status_on(connected_at(socket)?, asked)
}

/// [`status_at`] over the connection `stream`.
fn status_on(stream: std::os::unix::net::UnixStream, asked: &Asked) -> Result<String, String> {
    let answer = ask_on(stream, &Ask::Status(asked.clone()))?;
    answer
        .get("document")
        .map(Value::to_string)
        .ok_or_else(|| format!("flume host gave no document: {answer}"))
}

/// A connection to the flume host answering on `socket`, or the words
/// saying why none answers.
fn connected_at(socket: &Path) -> Result<std::os::unix::net::UnixStream, String> {
    std::os::unix::net::UnixStream::connect(socket).map_err(|error| unanswered(socket, error))
}

/// Asks the flume host answering on `socket` for flume's store: its
/// document's JSON, the store's id and its places, or the words saying why
/// none came. It builds no core and opens no store
/// (reads-go-through-the-resident).
pub fn store_at(socket: &Path) -> Result<String, String> {
    store_on(connected_at(socket)?)
}

/// [`store_at`] over the connection `stream`.
fn store_on(stream: std::os::unix::net::UnixStream) -> Result<String, String> {
    let answer = ask_on(stream, &Ask::Store)?;
    answer
        .get("document")
        .map(Value::to_string)
        .ok_or_else(|| format!("flume host gave no document: {answer}"))
}

/// flume's store, from this host's flume host, started on a bare install
/// where none answers (the-service-manager-starts-each-resident).
pub fn store() -> Result<String, String> {
    crate::reach::connect(crate::reach::Starts::OnABareInstall).and_then(store_on)
}

/// Asks the flume host answering on `socket` to settle the place
/// `settling` names; the words saying why it did not take the ask. It
/// waits for no settle, builds no core and starts no process
/// (nothing-detached).
pub fn settle_at(socket: &Path, settling: &Settling) -> Result<(), String> {
    settle_on(connected_at(socket)?, settling)
}

/// [`settle_at`] over the connection `stream`.
fn settle_on(stream: std::os::unix::net::UnixStream, settling: &Settling) -> Result<(), String> {
    let answer = ask_on(stream, &Ask::Settle(settling.clone()))?;
    match answer.get("taken") {
        Some(Value::Bool(true)) => Ok(()),
        _ => Err(format!("flume host did not take the settle: {answer}")),
    }
}

/// Asks this host's flume host to settle the place `settling` names; the
/// words saying why it did not take the ask. An agent's quiet asks it, so
/// it starts no flume host where none answers.
pub fn settle(settling: &Settling) -> Result<(), String> {
    crate::reach::connect(crate::reach::Starts::Never)
        .and_then(|stream| settle_on(stream, settling))
}

/// How long a hook of flume's plugins waits for its act's answer: under
/// the 20 seconds its plugin gives it, so the agent goes on, the hook
/// saying so, where none came
/// (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).
pub const HOOK_WITHIN: Duration = Duration::from_secs(15);

/// Asks the flume host answering on `socket` the command's act `acting`,
/// holding the connection until its answer stands, however long the act
/// takes or within `within`: the answer's line, or why none came.
pub fn act_at(
    socket: &Path,
    acting: &Acting,
    within: Option<Duration>,
) -> Result<Value, Unanswered> {
    let stream = connected_at(socket).map_err(Unanswered::NoHost)?;
    act_on(stream, acting, within)
}

/// [`act_at`] over the connection `stream`.
fn act_on(
    stream: std::os::unix::net::UnixStream,
    acting: &Acting,
    within: Option<Duration>,
) -> Result<Value, Unanswered> {
    let (mut lines, writer) = acted_on(stream, acting)?;
    writer
        .set_read_timeout(within)
        .map_err(|error| Unanswered::Lost(format!("bounding the read: {error}")))?;
    let line = lines
        .next()
        .ok_or_else(|| Unanswered::Lost("it closed the connection".into()))?
        .map_err(|error| Unanswered::Lost(error.to_string()))?;
    let answer: Value = serde_json::from_str(&line)
        .map_err(|error| Unanswered::Lost(format!("its answer, {line}, is not JSON: {error}")))?;
    if let Some(words) = answer.get("error") {
        let words = words
            .as_str()
            .map_or_else(|| words.to_string(), str::to_string);
        return Err(Unanswered::Refused(format!(
            "flume host refused the ask: {words}"
        )));
    }
    Ok(answer)
}

/// The command's act `acting`, asked of this host's flume host, its
/// answer read within `within` where it gives one; flume host started
/// where none answers as `starts` allows.
pub fn act(
    acting: &Acting,
    within: Option<Duration>,
    starts: crate::reach::Starts,
) -> Result<Value, Unanswered> {
    let stream = crate::reach::connect(starts).map_err(Unanswered::NoHost)?;
    act_on(stream, acting, within)
}

/// The connection to this host's flume host, started where none answers as
/// `starts` allows, once its hello is read and the act `acting` is asked,
/// its lines and its writer, with no bound on the read, for an act that
/// holds it.
pub fn acted(
    acting: &Acting,
    starts: crate::reach::Starts,
) -> Result<
    (
        std::io::Lines<std::io::BufReader<std::os::unix::net::UnixStream>>,
        std::os::unix::net::UnixStream,
    ),
    Unanswered,
> {
    let stream = crate::reach::connect(starts).map_err(Unanswered::NoHost)?;
    acted_on(stream, acting)
}

/// [`acted`] over the connection `stream`.
fn acted_on(
    stream: std::os::unix::net::UnixStream,
    acting: &Acting,
) -> Result<
    (
        std::io::Lines<std::io::BufReader<std::os::unix::net::UnixStream>>,
        std::os::unix::net::UnixStream,
    ),
    Unanswered,
> {
    use std::io::{BufRead, Write};
    let mut writer = stream
        .try_clone()
        .map_err(|error| Unanswered::NoHost(format!("asking flume host: {error}")))?;
    let control = stream
        .try_clone()
        .map_err(|error| Unanswered::NoHost(format!("asking flume host: {error}")))?;
    control
        .set_read_timeout(Some(WITHIN))
        .map_err(|error| Unanswered::NoHost(format!("bounding the ask: {error}")))?;
    let mut lines = std::io::BufReader::new(stream).lines();
    let mut send = |line: &Value| {
        writeln!(writer, "{line}")
            .map_err(|error| Unanswered::NoHost(format!("writing to flume host: {error}")))
    };
    send(&json!({ "hello": format!("flume/{}", crate::VERSION) }))?;
    let hello = lines
        .next()
        .ok_or_else(|| Unanswered::NoHost("flume host closed before its hello".into()))?
        .map_err(|error| Unanswered::NoHost(format!("reading flume host's hello: {error}")))?;
    if serde_json::from_str::<Value>(&hello)
        .ok()
        .and_then(|hello| hello.get("version").cloned())
        .is_none()
    {
        return Err(Unanswered::NoHost(format!(
            "flume host's hello names no version: {hello}"
        )));
    }
    let ask = serde_json::to_value(Ask::Act(acting.clone()))
        .map_err(|error| Unanswered::Refused(error.to_string()))?;
    send(&ask)?;
    control
        .set_read_timeout(None)
        .map_err(|error| Unanswered::Lost(format!("unbounding the read: {error}")))?;
    Ok((lines, writer))
}

/// Says the hello to the flume host on the connection `stream`, asks
/// `ask`, and gives the first line of its answer; the words saying why
/// none came, or its refusal.
fn ask_on(stream: std::os::unix::net::UnixStream, ask: &Ask) -> Result<Value, String> {
    use std::io::{BufRead, Write};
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

/// The status `asked` names, from this host's flume host, started on a
/// bare install where none answers: its answer, or the refusal naming why
/// none came.
pub fn status(asked: &Asked) -> Answer {
    let read = crate::reach::connect(crate::reach::Starts::OnABareInstall)
        .and_then(|stream| status_on(stream, asked));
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
}

/// How flume host settles the place a client asks it to.
pub trait Settles: Send + Sync + 'static {
    /// Whether the place's agent is quiet: neither working nor asking,
    /// nor waiting on own work; a place with no agent is quiet (121).
    fn quiet(&self, place: &str) -> impl Future<Output = bool> + Send;
    /// Settles the place, as its agent's own quiet starts a settle where
    /// `on_quiet` (121, 212).
    fn settle(&self, place: &str, on_quiet: bool) -> impl Future<Output = ()> + Send;
    /// The place `settling` names, as flume's store reads it: the place at
    /// its repository's `places` folder only where the store holds none at
    /// the location and one there.
    fn resolve(&self, settling: &Settling) -> impl Future<Output = String> + Send {
        let place = settling.place.clone();
        async move { place }
    }
}

/// How flume host answers a `store` ask.
pub trait Stores: Send + Sync + 'static {
    /// flume's store's document's JSON: its id, and each place with its
    /// state and its events in the order committed; or the words saying
    /// why it gives none.
    fn store(&self) -> impl Future<Output = Result<String, String>> + Send;
}

/// How flume host runs a command's act.
pub trait Acts: Send + Sync + 'static {
    /// The act's answer line, once it stands: run in the task of the place
    /// it is of, beside every place's where it reads alone, and alone on
    /// the host where it is of no one place.
    fn act(&self, acting: Acting) -> impl Future<Output = Value> + Send;
    /// A relay's act: each line of `input` the person's input, each line
    /// the relay gives sent to `output`, and the answer's line last.
    fn relay(
        &self,
        acting: Acting,
        input: std::sync::mpsc::Receiver<String>,
        output: tokio::sync::mpsc::UnboundedSender<Value>,
    ) -> impl Future<Output = Value> + Send;
}

/// The reads, settles and acts of the host's own core, over flume's store,
/// which flume host alone leads: each builds the core afresh on tokio's
/// blocking pool (a-residents-core-stays-synchronous-behind-a- tokio-edge),
/// and each settle and act of a place runs in that place's task.
pub struct CoreReads {
    core: crate::resident::Core,
    lanes: Arc<crate::resident::Lanes>,
    drive: Arc<dyn flume_seams::DriveStore>,
}

impl CoreReads {
    pub fn new(
        core: crate::resident::Core,
        lanes: Arc<crate::resident::Lanes>,
        drive: Arc<dyn flume_seams::DriveStore>,
    ) -> CoreReads {
        CoreReads { core, lanes, drive }
    }
}

/// flume's store `drive`'s document: its id, and each place its tables
/// hold, by its id, with its state and its events in the order committed.
pub fn store_document(drive: &dyn flume_seams::DriveStore) -> Result<String, String> {
    let mut places = vec![];
    for state in drive.places()? {
        let id = state.store_id().unwrap_or_default().to_string();
        let events: Vec<Value> = drive
            .events(&id)?
            .iter()
            .map(|event| json!({ "name": event.name(), "event": event.json() }))
            .collect();
        let state = flume_seams::shown(|| serde_json::to_value(&state))
            .map_err(|error| format!("the place {id} could not be written: {error}"))?;
        places.push(json!({ "id": id, "state": state, "events": events }));
    }
    serde_json::to_string(&json!({ "store": drive.id(), "places": places }))
        .map_err(|error| error.to_string())
}

impl Stores for CoreReads {
    async fn store(&self) -> Result<String, String> {
        let drive = self.drive.clone();
        tokio::task::spawn_blocking(move || store_document(&*drive))
            .await
            .map_err(|error| format!("the store's read ended: {error}"))?
    }
}

impl CoreReads {
    /// Waits until none of `began`, side effects of the place at `lane`,
    /// stands open, read in the place's task once and again as each event
    /// of the place is committed, and each minute as a backstop, or until
    /// the bound of a readiness has passed.
    async fn ended(&self, lane: &str, began: BTreeSet<String>) {
        let until = Instant::now() + Duration::from_secs(flume_core::READY_BOUND);
        let mut commits = self.lanes.commits_of(lane);
        while Instant::now() < until {
            commits.borrow_and_update();
            let core = self.core.clone();
            let (at, began) = (lane.to_string(), began.clone());
            let open = self
                .lanes
                .on_place(
                    lane.to_string(),
                    Box::new(move || {
                        let open = core().ok().and_then(|core| core.held(&PlaceId::new(&at)));
                        json!(open.is_some_and(|held| began
                            .iter()
                            .any(|key| held.effects.contains_key(key))))
                    }),
                )
                .await;
            if open != json!(true) {
                return;
            }
            let _ =
                tokio::time::timeout_at(until, crate::resident::next_commit(&mut commits)).await;
        }
    }

    /// The answer `answer`, or, where it awaits a side effect the act
    /// began, the act's answer once that effect has ended and what
    /// followed it ran, read in the place's task after the work before it
    /// there, so a conclusion is read whole: once, and again as each event
    /// of the place is committed, and each minute as a backstop
    /// (`residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop`);
    /// refused once the effect's own bound has passed with it still open.
    pub(crate) async fn awaited(&self, answer: Value) -> Value {
        let Some(awaiting) = answer
            .get("document")
            .and_then(|document| document.get("awaiting"))
            .cloned()
        else {
            return answer;
        };
        let Ok(Answer::Awaiting {
            place,
            effect,
            act,
            until,
            trace,
            tidy,
        }) = serde_json::from_value::<Answer>(json!({ "awaiting": awaiting }))
        else {
            return answer;
        };
        // The wait until the next event of the place is committed, a minute
        // as a backstop, or the bound `until` passes.
        let next = |now: u64| Duration::from_secs(until.saturating_sub(now).saturating_add(1));
        // A tidy of every place waits on each tidy it names running, read
        // from flume's store, which each tidy's conclusion commits whole,
        // again as an event of any place is committed.
        if let Some(tidy) = tidy {
            let mut commits = self.lanes.every_commit();
            loop {
                commits.borrow_and_update();
                let core = self.core.clone();
                let report = tidy.clone();
                let read = tokio::task::spawn_blocking(move || match core() {
                    Ok(core) => json!({
                        "awaited": core.awaited_tidy(&report).map(|answer| answer.to_value()),
                        "now": core.now(),
                    }),
                    Err(words) => document_of(&Answer::refused(words)),
                })
                .await
                .unwrap_or_else(|error| {
                    document_of(&Answer::refused(format!("the tidy's read ended: {error}")))
                });
                let (Some(awaited), Some(now)) =
                    (read.get("awaited"), read.get("now").and_then(Value::as_u64))
                else {
                    return read;
                };
                match awaited {
                    Value::Null if now <= until => {}
                    Value::Null => {
                        return document_of(&Answer::refused(format!(
                            "the tidy {effect} of {place} did not end within its bound"
                        )))
                    }
                    answered => return json!({ "document": answered }),
                }
                let _ = timeout(next(now), crate::resident::next_commit(&mut commits)).await;
            }
        }
        let mut commits = self.lanes.commits_of(&place.0);
        loop {
            commits.borrow_and_update();
            let core = self.core.clone();
            let (at, key, trace) = (place.clone(), effect.clone(), trace.clone());
            let read = self
                .lanes
                .on_place(
                    place.0.clone(),
                    Box::new(move || match core() {
                        Ok(core) => json!({
                            "awaited": core
                                .awaited_in(&at, &key, act, trace.as_deref())
                                .map(|answer| answer.to_value()),
                            "now": core.now(),
                        }),
                        Err(words) => document_of(&Answer::refused(words)),
                    }),
                )
                .await;
            let (Some(awaited), Some(now)) =
                (read.get("awaited"), read.get("now").and_then(Value::as_u64))
            else {
                // The task's own refusal, as where flume host stopped.
                return read;
            };
            match awaited {
                Value::Null if now <= until => {}
                Value::Null => {
                    return document_of(&Answer::refused(format!(
                        "the act's side effect {effect} did not end within its bound"
                    )))
                }
                answered => return json!({ "document": answered }),
            }
            let _ = timeout(next(now), crate::resident::next_commit(&mut commits)).await;
        }
    }
}

/// The `document` line of `answer`.
fn document_of(answer: &Answer) -> Value {
    json!({ "document": answer.to_value() })
}

impl Acts for CoreReads {
    async fn act(&self, acting: Acting) -> Value {
        // A settle of every place, or a caller's watch, runs as a round:
        // each place's settle in that place's task.
        let asked = acting.clone();
        let round = tokio::task::spawn_blocking(move || crate::commands::round_of(&asked))
            .await
            .ok()
            .flatten();
        if let Some(bound) = round {
            return document_of(&crate::resident::round(&self.core, &self.lanes, bound).await);
        }
        // A tidy of every place runs as a round too: each place's tidy in
        // that place's task, its answer read once each tidy has ended.
        if crate::commands::tidies_every_place(&acting) {
            let answer =
                crate::resident::tidy_round(&self.core, &self.lanes, &acting.request).await;
            return self.awaited(document_of(&answer)).await;
        }
        let placed = acting.clone();
        let lanes_core = self.core.clone();
        let (lane, alone) = tokio::task::spawn_blocking(move || {
            // The place's name resolved by flume's store, so its act runs
            // in the task its reactions run in.
            let held = |place: &PlaceId| lanes_core().is_ok_and(|core| core.held(place).is_some());
            (
                crate::commands::lane_of(&placed, &held),
                crate::commands::reads_alone(&placed),
            )
        })
        .await
        .unwrap_or((None, false));
        let acted = acting.clone();
        let wakes = move |answer: &Value| crate::commands::wakes_its_place(&acted, answer);
        // The side effects the act began, as each engine of its calls
        // committed their `EffectBegun`.
        let begun = flume_core::Begun::default();
        let core: crate::resident::Core = {
            let (core, begun) = (self.core.clone(), begun.clone());
            Arc::new(move || core().map(|engine| engine.with_begun(begun.clone())))
        };
        let work = move || -> crate::resident::Work {
            let (acting, core) = (acting.clone(), core.clone());
            Box::new(move || crate::commands::act_sent(&acting, &*core))
        };
        let answer = match (lane.clone(), alone) {
            (lane, true) => {
                // An agent's started ack that came before its start's
                // outcome is asked again at its place's next commit, a
                // minute on at most, within the bound a hook waits.
                let mut commits = lane.as_deref().map(|lane| self.lanes.commits_of(lane));
                let until = Instant::now() + HOOK_WITHIN;
                let answer = loop {
                    if let Some(commits) = commits.as_mut() {
                        commits.borrow_and_update();
                    }
                    let answer = tokio::task::spawn_blocking(work())
                        .await
                        .unwrap_or_else(|error| ended(&error));
                    let again = answer.get("again") == Some(&json!(true));
                    match commits.as_mut() {
                        Some(commits) if again && Instant::now() < until => {
                            let _ = tokio::time::timeout_at(
                                until,
                                crate::resident::next_commit(commits),
                            )
                            .await;
                        }
                        _ => break answer,
                    }
                };
                // An agent's ack, or a hook that changed what its place's
                // settle reads, wakes its place's task, which reads it.
                if let Some(lane) = lane.filter(|_| wakes(&answer)) {
                    self.lanes.changed(&lane);
                }
                answer
            }
            (Some(lane), false) => {
                let answer = self.lanes.on_place(lane.clone(), work()).await;
                // A hook that changed what its place's settle reads wakes
                // its place's task after it, which reads what the agent did.
                if wakes(&answer) {
                    self.lanes.changed(&lane);
                }
                answer
            }
            (None, false) => self.lanes.on_host(work()).await,
        };
        // The command is answered once each side effect its act began has
        // ended, each run beside the place's task.
        let began = lane
            .as_deref()
            .map(|lane| begun.of(&PlaceId::new(lane)))
            .unwrap_or_default();
        if let (Some(lane), false) = (lane, began.is_empty()) {
            self.ended(&lane, began).await;
        }
        self.awaited(answer).await
    }

    async fn relay(
        &self,
        acting: Acting,
        input: std::sync::mpsc::Receiver<String>,
        output: tokio::sync::mpsc::UnboundedSender<Value>,
    ) -> Value {
        let core = self.core.clone();
        tokio::task::spawn_blocking(move || {
            crate::commands::relay_sent(&acting, &*core, input, output)
        })
        .await
        .unwrap_or_else(|error| ended(&error))
    }
}

/// The answer line of an act whose task ended before it answered.
fn ended(error: &tokio::task::JoinError) -> Value {
    json!({
        "document": serde_json::from_str::<Value>(
            &Answer::refused(format!("the act's task ended: {error}")).to_json()
        ).unwrap_or(Value::Null),
    })
}

impl Reads for CoreReads {
    async fn read(&self, asked: &Asked) -> String {
        let core = self.core.clone();
        let asked = asked.clone();
        tokio::task::spawn_blocking(move || read_core(&*core, &asked))
            .await
            .unwrap_or_else(|error| {
                Answer::refused(format!("the status's task ended: {error}")).to_json()
            })
    }
}

impl Settles for CoreReads {
    async fn resolve(&self, settling: &Settling) -> String {
        let core = self.core.clone();
        let (place, or) = (
            PlaceId::new(&settling.place),
            settling.or.as_deref().map(PlaceId::new),
        );
        tokio::task::spawn_blocking(move || {
            let held = |place: &PlaceId| core().is_ok_and(|core| core.held(place).is_some());
            crate::commands::place::resolved(place, or, &held).0
        })
        .await
        .unwrap_or_else(|_| settling.place.clone())
    }

    async fn quiet(&self, place: &str) -> bool {
        let core = self.core.clone();
        let place = PlaceId::new(place);
        tokio::task::spawn_blocking(move || {
            core().map_or(true, |core| crate::commands::quiet(&core, &place))
        })
        .await
        .unwrap_or(true)
    }

    async fn settle(&self, place: &str, on_quiet: bool) {
        let core = self.core.clone();
        let id = PlaceId::new(place);
        self.lanes
            .on_place(
                place.to_string(),
                Box::new(move || {
                    if let Ok(core) = core() {
                        if on_quiet {
                            core.settle_on_quiet(&id);
                        } else {
                            core.settle(Some(&id));
                        }
                    }
                    Value::Null
                }),
            )
            .await;
    }
}

/// `asked`'s status from the core `build` gives, as its JSON.
pub fn read_core(build: &dyn Fn() -> Result<Engine, String>, asked: &Asked) -> String {
    let held = |place: &PlaceId| build().is_ok_and(|core| core.held(place).is_some());
    let place = asked.place.as_deref().map(|place| {
        crate::commands::place::resolved(
            PlaceId::new(place),
            asked.or.as_deref().map(PlaceId::new),
            &held,
        )
    });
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

/// Serves `listener` until `stop` is cancelled: each connection on a task
/// of its own, a subscription read again at each move of `changed`, the
/// moves that come within [`GATHER`] of the first making one read, and a
/// settle asked run on its connection's task. It ends once every
/// connection's task has (workers-end-with-their-owner).
pub async fn serve<R: Reads + Settles + Stores + Acts>(
    listener: UnixListener,
    reads: Arc<R>,
    changed: watch::Receiver<u64>,
    stop: CancellationToken,
    say: Say,
) {
    let tasks = TaskTracker::new();
    loop {
        tokio::select! {
            _ = stop.cancelled() => break,
            accepted = listener.accept() => match accepted {
                Ok((stream, _)) => {
                    let reads = reads.clone();
                    let changed = changed.clone();
                    let stop = stop.clone();
                    let say = say.clone();
                    tasks.spawn(async move {
                        if let Err(words) = connection(stream, &*reads, changed, stop).await {
                            say(&format!("a client's connection ended: {words}"));
                        }
                    });
                }
                Err(error) => say(&format!("accepting a client: {error}")),
            },
        }
    }
    tasks.close();
    tasks.wait().await;
}

/// One client's connection: its hello, then its one ask.
async fn connection<R: Reads + Settles + Stores + Acts>(
    stream: UnixStream,
    reads: &R,
    mut changed: watch::Receiver<u64>,
    stop: CancellationToken,
) -> Result<(), String> {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();
    let hello = next_line(&mut lines)
        .await?
        .ok_or("the client closed before its hello")?;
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
    let line = next_line(&mut lines)
        .await?
        .ok_or("the client closed before its ask")?;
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
            let settling = Settling {
                place: reads.resolve(&settling).await,
                or: None,
                ..settling
            };
            settle_asked(reads, &settling, &stop).await;
            Ok(())
        }
        Ask::Status(asked) => {
            let document = reads.read(&asked).await;
            send(&mut writer, &document_line(&document)).await
        }
        Ask::Store => match reads.store().await {
            Ok(document) => send(&mut writer, &document_line(&document)).await,
            Err(words) => send(&mut writer, &json!({ "error": words })).await,
        },
        Ask::Act(acting) if crate::commands::relays(&acting) => {
            let (input, taken) = std::sync::mpsc::channel();
            let mut input = Some(input);
            let (output, mut given) = tokio::sync::mpsc::unbounded_channel();
            let relayed = reads.relay(acting, taken, output);
            tokio::pin!(relayed);
            loop {
                tokio::select! {
                    answer = &mut relayed => {
                        while let Ok(line) = given.try_recv() {
                            send(&mut writer, &line).await?;
                        }
                        return send(&mut writer, &answer).await;
                    }
                    line = given.recv() => {
                        if let Some(line) = line {
                            send(&mut writer, &line).await?;
                        }
                    }
                    line = lines.next_line(), if input.is_some() => match line {
                        Ok(Some(line)) => {
                            if let Some(input) = &input {
                                let _ = input.send(line);
                            }
                        }
                        _ => input = None,
                    },
                }
            }
        }
        Ask::Act(acting) => {
            let request = acting.request.clone();
            let answer = reads.act(acting).await;
            let sent = send(&mut writer, &answer).await;
            // The act's signals go once the command has its answer: once it
            // hangs up, or within a second of its answer where it does not.
            drop(writer);
            let _ = timeout(HUNG_UP_WITHIN, async {
                while let Ok(Some(_)) = lines.next_line().await {}
            })
            .await;
            tokio::task::spawn_blocking(move || crate::telemetry::answered(&request));
            sent
        }
        Ask::Subscribe(asked) => {
            changed.borrow_and_update();
            let mut last = reads.read(&asked).await;
            send(&mut writer, &document_line(&last)).await?;
            loop {
                tokio::select! {
                    _ = stop.cancelled() => return Ok(()),
                    line = next_line(&mut lines) => match line {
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
                        let now = reads.read(&asked).await;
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

/// The client's next line, none where it closed, within [`WITHIN`].
async fn next_line(
    lines: &mut tokio::io::Lines<BufReader<tokio::net::unix::OwnedReadHalf>>,
) -> Result<Option<String>, String> {
    timeout(WITHIN, lines.next_line())
        .await
        .map_err(|_| format!("no line within {} seconds", WITHIN.as_secs()))?
        .map_err(|error| format!("reading a client: {error}"))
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

/// How long flume host waits for a command to hang up after its answer
/// before it sends the act's signals.
const HUNG_UP_WITHIN: Duration = Duration::from_secs(1);

/// Writes `line` and a newline to the client.
async fn send(writer: &mut tokio::net::unix::OwnedWriteHalf, line: &Value) -> Result<(), String> {
    let mut bytes = line.to_string().into_bytes();
    bytes.push(b'\n');
    writer
        .write_all(&bytes)
        .await
        .map_err(|error| format!("writing to a client: {error}"))
}

/// Moves `changed` at each event in flume's state folder `state` that is
/// not its log or a lock, until `stop` is cancelled: each command of
/// flume's writes its places' state there
/// (residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop).
/// The words saying why it watches nothing.
pub fn watch_state(
    state: &Path,
    changed: watch::Sender<u64>,
) -> Result<notify::RecommendedWatcher, String> {
    use notify::Watcher as _;
    let roots: Vec<PathBuf> = std::iter::once(state.to_path_buf())
        .chain(state.canonicalize().ok())
        .collect();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        let Ok(event) = event else {
            return;
        };
        let counts = event.paths.iter().any(|path| {
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy())
                .unwrap_or_default();
            // flume's store's own files are written as each commit lands,
            // which the store's subscription tells of.
            let in_stores = roots
                .iter()
                .any(|root| path.starts_with(root.join(crate::profiles::DRIVE_STORES)));
            // flume's logs, flume host's among them, tell nothing a status
            // reads.
            let log = name == "flume.log"
                || name == crate::reach::LOG
                || name == crate::reach::LOG_BEFORE;
            !log && !name.ends_with(".lock") && !in_stores
        });
        if counts {
            changed.send_modify(|moves| *moves = moves.wrapping_add(1));
        }
    })
    .map_err(|error| format!("watching flume's state folder: {error}"))?;
    watcher
        .watch(state, notify::RecursiveMode::Recursive)
        .map_err(|error| format!("watching {}: {error}", state.display()))?;
    Ok(watcher)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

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
    }

    impl Reads for Held {
        async fn read(&self, asked: &Asked) -> String {
            self.reads.lock().unwrap().push(asked.clone());
            self.answer.lock().unwrap().clone()
        }
    }

    impl Stores for Held {
        async fn store(&self) -> Result<String, String> {
            Err("the test's flume host leads no store".into())
        }
    }

    impl Acts for Held {
        async fn act(&self, acting: Acting) -> Value {
            json!({ "document": { "acted": acting.request } })
        }

        async fn relay(
            &self,
            _: Acting,
            _: std::sync::mpsc::Receiver<String>,
            _: tokio::sync::mpsc::UnboundedSender<Value>,
        ) -> Value {
            json!(null)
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
        changed: watch::Sender<u64>,
        stop: CancellationToken,
        handle: tokio::task::JoinHandle<()>,
    }

    fn served(test: &str) -> Served {
        let socket = scratch(test).join("host.sock");
        let listener = bind(&socket).expect("the socket");
        let held = Arc::new(Held::default());
        *held.answer.lock().unwrap() = r#"{"status":{"n":1}}"#.into();
        let (changed, following) = watch::channel(0);
        let stop = CancellationToken::new();
        let handle = tokio::spawn(serve(
            listener,
            held.clone(),
            following,
            stop.clone(),
            quiet(),
        ));
        Served {
            socket,
            held,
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
        // Where flume's state folder is not there, the words name the
        // socket flume host will answer on once it makes it.
        let words = socket_from(|name| match name {
            "XDG_STATE_HOME" => Some(dir.join("none").into()),
            USER_SCRATCH => Some(dir.clone().into()),
            _ => None,
        })
        .unwrap_err();
        assert!(words.contains("flume host has never run"), "{words}");
        let made = dir.canonicalize().unwrap().join("none").join("flume");
        let socket = dir.join(format!("host-{}.sock", key(&made)));
        assert!(
            words.contains(&socket.display().to_string()),
            "{words} names no {}",
            socket.display()
        );
        // Where the service manager keeps flume host is the managed
        // refusal's to say, so this one never does.
        assert!(!words.contains("service manager"), "{words}");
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

    #[tokio::test(start_paused = true)]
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

    #[tokio::test(start_paused = true)]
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

    fn acting() -> Acting {
        Acting {
            request: "0123456789abcdef0123456789abcdef".into(),
            folder: PathBuf::from("/"),
            env: Default::default(),
            act: json!({ "json": true, "command": { "List": { "all": false } } }),
            input: None,
            ran: None,
        }
    }

    #[tokio::test(start_paused = true)]
    async fn an_act_is_answered_once_its_answer_stands() {
        let served = served("act");
        let socket = served.socket.clone();
        let answer = tokio::task::spawn_blocking(move || act_at(&socket, &acting(), None))
            .await
            .unwrap();
        assert_eq!(
            answer,
            Ok(json!({ "document": { "acted": "0123456789abcdef0123456789abcdef" } }))
        );
        served.stop.cancel();
        served.handle.await.unwrap();
    }

    #[test]
    fn a_connection_closed_before_the_answer_says_so() {
        // command-line: flume host took the ask and the
        // connection ended before its answer.
        use std::io::{BufRead, Write};
        let socket = scratch("closed").join("host.sock");
        let listener = std::os::unix::net::UnixListener::bind(&socket).expect("the socket");
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().expect("a client");
            let mut writer = stream.try_clone().expect("the writer");
            let mut lines = std::io::BufReader::new(stream).lines();
            lines.next();
            writeln!(writer, "{}", json!({ "version": "0", "protocol": 1 })).unwrap();
            lines.next();
        });
        let answer = act_at(&socket, &acting(), None);
        server.join().unwrap();
        let Err(unanswered @ Unanswered::Lost(_)) = answer else {
            panic!("{answer:?}");
        };
        let words = unanswered.words();
        assert!(
            words.contains("whether flume host took the request is not known")
                && words.contains("`flume status` gives the place"),
            "{words}"
        );
    }

    #[test]
    fn no_flume_host_is_named_with_its_socket() {
        let socket = scratch("none").join("host.sock");
        let words = status_at(&socket, &Asked::default()).unwrap_err();
        assert!(words.contains(&socket.display().to_string()), "{words}");
        assert!(!words.contains("service manager"), "{words}");
    }

    #[tokio::test(start_paused = true)]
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

    #[tokio::test(start_paused = true)]
    async fn the_client_asks_a_settle() {
        let served = served("settle-client");
        let socket = served.socket.clone();
        let asked = Settling {
            place: "/p".into(),
            ..Settling::default()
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
}
