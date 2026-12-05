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
//! frame is text holding one message of version 1 of the socket's schema,
//! `v1.Capacity`
//! (flume-hosts-socket-is-a-hosts-call-with-a-pinned-schema,
//! flume-hosts-socket-schema-is-a-crate-of-its-own). The capacity goes
//! first on each connection, and again only when it changes, under a new
//! id; the WebSocket protocol's own pings keep the socket
//! (flume-host-keeps-its-socket-alive-with-websocket-pings). A socket that
//! drops is opened again on a bounded backoff with jitter, each open
//! stopping at the family's limit
//! (an-unreachable-control-plane-is-tried-again-on-a-bounded-backoff,
//! no-try-of-weirs-call-to-a-remote-runs-past-the-familys-limit). A refusal
//! stops the account's socket until its `host.toml` is written again. One
//! line says when the cloud goes and one when it returns, each starting
//! with its time
//! (a-tool-says-one-line-when-the-cloud-goes-and-one-when-it-returns,
//! each-line-of-flume-host-about-the-cloud-starts-with-its-utc-time).
//!
//! Its tasks are weir-resident's, its waits tokio's, and the core's calls
//! run through [`Tasks::core`]
//! (a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate,
//! a-residents-core-stays-synchronous-behind-a-tokio-edge). The cloud is no
//! seam: this module holds the code that reaches it, and the core gives the
//! capacity alone (code-outside-a-profile-names-no-tool).

use super::attach::{account_files, Accounts};
use crate::commands::Build;
use crate::resident::Say;
use backon::{BackoffBuilder, ExponentialBackoff, ExponentialBuilder};
use flume_core::HostCapacity;
use flume_host_socket::v1;
use futures::{SinkExt as _, StreamExt as _};
use livestore_schema::Event as _;
use std::collections::BTreeMap;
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
use weir_attach::{KeyStore, Words};
use weir_bounded::TRY_FOR;
use weir_resident::tasks::{Clock, Tasks};

/// The most characters of a stream's name that version 1 carries.
pub const NAME_LIMIT: usize = 64;

/// The most streams that version 1 carries.
pub const STREAMS_LIMIT: usize = 16;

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

/// The message of version 1 of the host's capacity: each stream whose name
/// is longer than [`NAME_LIMIT`] characters left out, then each stream
/// past the first [`STREAMS_LIMIT`], in the order the capacity gives them,
/// status's. The cloud then shows no room in a stream left out, so no
/// launch goes to it on this host, and the words name it.
pub fn carried(capacity: &HostCapacity) -> Carried {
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
    let streams = named
        .into_iter()
        .take(STREAMS_LIMIT)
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

/// One frame of the socket: its id, the message's full name and its args.
#[derive(serde::Serialize)]
struct Frame<'a> {
    id: &'a str,
    name: &'a str,
    args: &'a v1::Capacity,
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

/// A capacity as each socket sends it: its id and its frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sent {
    pub id: String,
    pub frame: String,
}

/// The capacity that each socket follows: the last one read, and the
/// channel that holds it as it is sent, under its id.
pub struct Capacities {
    last: Option<HostCapacity>,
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
            sender: watch::Sender::new(None),
        }
    }

    /// The channel each socket follows.
    pub fn follow(&self) -> watch::Receiver<Option<Sent>> {
        self.sender.subscribe()
    }

    /// Takes a reading of the host's capacity. One that differs from the
    /// one before goes into the channel under a new id, a random UUID of
    /// version 4, and gives the words of each stream it leaves out; one
    /// equal to the one before changes nothing and gives none. flume host
    /// compares only its own readings, to find a change, and sends nothing
    /// for the cloud to compare.
    pub fn read(&mut self, capacity: HostCapacity) -> Option<Vec<String>> {
        if self.last.as_ref() == Some(&capacity) {
            return None;
        }
        let carried = carried(&capacity);
        let id = uuid::Uuid::new_v4().to_string();
        let frame = frame(&id, &carried.capacity);
        self.sender.send_replace(Some(Sent { id, frame }));
        self.last = Some(capacity);
        Some(carried.left_out)
    }
}

/// One account's attachment, whose socket [`hold`] holds: the account's
/// id, the path of its `host.toml`, the store that keeps its key and the
/// calls' words.
#[derive(Clone)]
pub struct Attached {
    pub account: String,
    pub host_toml: PathBuf,
    pub keys: Arc<dyn KeyStore + Send + Sync>,
    pub words: Words,
}

impl Attached {
    /// The attachment of the `host.toml` at `path` under `accounts`, its
    /// account the name of its folder.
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
            words: accounts.words.clone(),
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
async fn open(attached: &Attached, clock: &Clock, tasks: &Tasks) -> Result<Socket, Unopened> {
    let asked = attached.clone();
    let now = clock.now();
    let upgrade = crate::resident::core(tasks, move || {
        weir_attach::socket_upgrade(&asked.words, &asked.host_toml, asked.keys.as_ref(), now)
            .map_err(|error| error.to_string())
    })
    .await
    .and_then(|upgrade| upgrade)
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

/// One connection of the account's socket: the capacity the channel holds
/// first, then again at each change of the channel, a ping every
/// [`PING_EVERY`], until it drops, the cloud closes it, or `stop` is
/// cancelled, when it sends a close with `1001` and waits no longer than
/// [`TRY_FOR`] for the cloud's.
async fn connection(
    attached: &Attached,
    socket: &mut Socket,
    capacity: &mut watch::Receiver<Option<Sent>>,
    stop: &tokio_util::sync::CancellationToken,
) -> Closed {
    let first = capacity.borrow_and_update().clone();
    if let Some(sent) = first {
        if let Err(why) = send(socket, Message::text(sent.frame)).await {
            return Closed::Dropped(why);
        }
    }
    let mut pings = tokio::time::interval_at(Instant::now() + PING_EVERY, PING_EVERY);
    pings.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut awaiting: Option<Instant> = None;
    let mut following = true;
    loop {
        tokio::select! {
            biased;
            () = stop.cancelled() => {
                let close = CloseFrame {
                    code: CloseCode::Away,
                    reason: "flume host stops".into(),
                };
                let _ = timeout(TRY_FOR, async {
                    let _ = socket.close(Some(close)).await;
                    while let Some(Ok(_)) = socket.next().await {}
                })
                .await;
                return Closed::Stopped;
            }
            read = socket.next() => match read {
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
                Some(Ok(_)) => awaiting = None,
            },
            moved = capacity.changed(), if following => match moved {
                Ok(()) => {
                    let newest = capacity.borrow_and_update().clone();
                    if let Some(sent) = newest {
                        if let Err(why) = send(socket, Message::text(sent.frame)).await {
                            return Closed::Dropped(why);
                        }
                    }
                }
                Err(_) => following = false,
            },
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
/// through `say` and starting with its time.
pub async fn hold(
    attached: Attached,
    mut capacity: watch::Receiver<Option<Sent>>,
    tasks: Tasks,
    say: Say,
) -> Ended {
    let clock = Clock::system();
    let stop = tasks.token().clone();
    let mut pauses = backoff();
    let mut gone = false;
    loop {
        if stop.is_cancelled() {
            return Ended::Stopped;
        }
        let opened = tokio::select! {
            biased;
            () = stop.cancelled() => return Ended::Stopped,
            opened = open(&attached, &clock, &tasks) => opened,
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
                match connection(&attached, &mut socket, &mut capacity, &stop).await {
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
/// modification time its `host.toml` had when it started.
struct Holding {
    scope: Tasks,
    socket: tokio::task::JoinHandle<Ended>,
    written: Option<SystemTime>,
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
/// and the accounts folder of `accounts`. For each `host.toml` there it
/// holds one socket, [`hold`], in a scope of its own under the stop token
/// of `tasks`, each carrying the same capacity. A file that goes stops its
/// socket's scope; a file written again, by its modification time, starts
/// its socket again where a refusal stopped it. With no folder or no file,
/// no socket runs and nothing reads a key. Each capacity that leaves a
/// stream out is said in one line, and a capacity or a folder that cannot
/// be read is said once while its words stand.
pub async fn carry(
    build: Build,
    accounts: Accounts,
    mut changed: watch::Receiver<u64>,
    tasks: Tasks,
    say: Say,
) {
    let clock = Clock::system();
    let stop = tasks.token().clone();
    let mut capacities = Capacities::new();
    let mut held: BTreeMap<PathBuf, Holding> = BTreeMap::new();
    let mut unread: Option<String> = None;
    let mut following = true;
    loop {
        changed.borrow_and_update();
        let built = build.clone();
        let read = crate::resident::core(&tasks, move || built().map(|core| core.capacity()))
            .await
            .and_then(|read| read);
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
        if let Ok(capacity) = read {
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
                    holding.scope.stop().await;
                }
            }
            for (path, at) in standing {
                let due = match held.get(&path) {
                    None => true,
                    Some(holding) => holding.socket.is_finished() && holding.written != at,
                };
                if due {
                    let scope = tasks.scope();
                    let attached = Attached::of(&accounts, &path);
                    let follow = capacities.follow();
                    let (on, said) = (scope.clone(), say.clone());
                    let socket = scope.spawn(move |_| hold(attached, follow, on, said));
                    held.insert(
                        path,
                        Holding {
                            scope,
                            socket,
                            written: at,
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
