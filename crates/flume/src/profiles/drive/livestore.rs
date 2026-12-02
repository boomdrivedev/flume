//! The drive store seam through LiveStore's Rust client
//! (the-shared-framework-is-livestore-and-effect): a drive's store in a
//! folder of the host's state directory, `stores/<store id>/`, its events
//! kept by LiveStore's leader in that folder with no sync backend, its
//! tables made from the events by flume's materializers, and one leader at
//! a time, which holds the folder's `leader.lock`. This is the one module
//! of flume that names LiveStore's store.
//!
//! LiveStore's store runs as tasks on the tokio runtime it is opened on.
//! The seam's calls are synchronous, so each is answered by one task of
//! that runtime which owns the store, tracked by the resident's tracker
//! and ended by its token: a call sends its ask and waits on the answer,
//! from a thread of the runtime's blocking pool or any thread outside the
//! runtime, never from one of its own
//! (a-residents-core-stays-synchronous-behind-a-tokio-edge,
//! a-resident-tracks-its-tasks-with-tokio-util-and-uses-no-actor-crate).

use flume_seams::{
    seconds_at, to_json, DriveStore, Event, HeldState, Op, Part, Phase, SubmissionHeld,
};
use futures::StreamExt as _;
use livestore::adapter::InMemoryAdapter;
use livestore::{create_store, Store, StoreOptions};
use livestore_schema::{Column, MaterializeError, Schema, SqlStatement, SqlValue, Table};
use livestore_sync::Storage;
use serde_json::{Map, Value};
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

/// The folder under the host's state directory that holds each drive's
/// store, one folder for each by its id.
pub const STORES: &str = "stores";

/// The lock a store's one leader holds in its folder while it is open.
pub const LEADER_LOCK: &str = "leader.lock";

/// The file in a store's folder that keeps its client's id, made at its
/// first opening.
pub const CLIENT_ID: &str = "client-id";

/// The session the store's one client opens.
const SESSION: &str = "flume-host";

/// How long a commit waits for the leader to take its events.
const TAKEN_WITHIN: Duration = Duration::from_secs(30);

/// One ask of the task that owns the store.
enum Ask {
    Commit(Vec<Event>, oneshot::Sender<Result<(), String>>),
    Place(String, oneshot::Sender<Result<Option<HeldState>, String>>),
    Places(oneshot::Sender<Result<Vec<HeldState>, String>>),
    At(String, oneshot::Sender<Result<Option<String>, String>>),
    Events(String, oneshot::Sender<Result<Vec<Event>, String>>),
    Asked(String, oneshot::Sender<Result<Option<String>, String>>),
    Subscribe(mpsc::UnboundedSender<Vec<String>>),
    Close(oneshot::Sender<()>),
}

/// A drive's store, open: its id, its folder, its client's id, and the
/// task that owns LiveStore's store on the runtime it was opened on. The
/// task holds the folder's lock until the store is shut down: once it is
/// closed, dropped, or its token is cancelled.
pub struct LiveStoreDrive {
    id: String,
    folder: PathBuf,
    client_id: String,
    asks: mpsc::UnboundedSender<Ask>,
}

impl LiveStoreDrive {
    /// Opens the store `store_id` in `<state>/stores/<store_id>/` on the
    /// current tokio runtime: its folder made, its lock taken, its client
    /// id read or made, LiveStore's store created over its folder with no
    /// sync backend, and the task that owns it started on `tasks`, which
    /// shuts the store down once `stop` is cancelled; or why not, naming
    /// the folder.
    pub async fn open(
        state: &Path,
        store_id: &str,
        tasks: &TaskTracker,
        stop: CancellationToken,
    ) -> Result<LiveStoreDrive, String> {
        let folder = state.join(STORES).join(store_id);
        let named = |why: String| format!("flume's store at {}: {why}", folder.display());
        std::fs::create_dir_all(&folder).map_err(|error| named(error.to_string()))?;
        let lock = take_lock(&folder.join(LEADER_LOCK)).map_err(named)?;
        let client_id = client_id(&folder.join(CLIENT_ID)).map_err(named)?;
        let leader_folder = folder.clone();
        let adapter = InMemoryAdapter {
            client_id: client_id.clone(),
            session_id: SESSION.into(),
            leader_builder: Some(Arc::new(move |builder| {
                builder.storage(Storage::Folder(leader_folder.clone()))
            })),
            ..InMemoryAdapter::default()
        }
        .build();
        let store = create_store(StoreOptions::new(schema(), adapter, store_id))
            .await
            .map_err(|error| named(format!("LiveStore could not open it: {error}")))?;
        let (asks, asked) = mpsc::unbounded_channel();
        tasks.spawn(own(store, asked, stop, lock));
        Ok(LiveStoreDrive {
            id: store_id.to_string(),
            folder,
            client_id,
            asks,
        })
    }

    /// The store's folder.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The id of the store's one client, kept in its folder.
    pub fn client_id(&self) -> &str {
        &self.client_id
    }

    /// Closes the store, its events drained to its leader, and lets its
    /// folder's lock go.
    pub async fn close(self) {
        let (closed, done) = oneshot::channel();
        if self.asks.send(Ask::Close(closed)).is_ok() {
            let _ = done.await;
        }
    }

    /// Sends `ask` to the store's task and waits on its answer.
    fn ask<T>(
        &self,
        ask: impl FnOnce(oneshot::Sender<Result<T, String>>) -> Ask,
    ) -> Result<T, String> {
        let (answer, answered) = oneshot::channel();
        self.asks
            .send(ask(answer))
            .map_err(|_| format!("flume's store {} is closed", self.id))?;
        answered
            .blocking_recv()
            .map_err(|_| format!("flume's store {} closed before it answered", self.id))?
    }
}

impl LiveStoreDrive {
    /// The ids of the places each commit changed, whoever made it: one list
    /// for each commit, the places whose tables it changed, in order of
    /// their ids.
    pub fn changes(&self) -> mpsc::UnboundedReceiver<Vec<String>> {
        let (changed, changes) = mpsc::unbounded_channel();
        let _ = self.asks.send(Ask::Subscribe(changed));
        changes
    }
}

impl DriveStore for LiveStoreDrive {
    fn id(&self) -> &str {
        &self.id
    }

    fn place(&self, place: &str) -> Result<Option<HeldState>, String> {
        let place = place.to_string();
        self.ask(|answer| Ask::Place(place, answer))
    }

    fn places(&self) -> Result<Vec<HeldState>, String> {
        self.ask(Ask::Places)
    }

    fn at(&self, location: &str) -> Result<Option<String>, String> {
        let location = location.to_string();
        self.ask(|answer| Ask::At(location, answer))
    }

    fn events(&self, place: &str) -> Result<Vec<Event>, String> {
        let place = place.to_string();
        self.ask(|answer| Ask::Events(place, answer))
    }

    fn asked(&self, request: &str) -> Result<Option<String>, String> {
        let request = request.to_string();
        self.ask(|answer| Ask::Asked(request, answer))
    }

    /// Holds each event to its version's JSON Schema, then commits them:
    /// an event that fails it refuses the commit whole, before the store
    /// is asked
    /// (each-stores-schema-is-closed-json-schema-one-folder-per-version).
    fn commit(&self, events: &[Event]) -> Result<(), String> {
        for event in events {
            flume_events::schema::check(event)?;
        }
        let events = events.to_vec();
        self.ask(|answer| Ask::Commit(events, answer))
    }
}

/// The task that owns `store`: it answers each ask in turn until the
/// store is closed, every handle to it is dropped, or `stop` is
/// cancelled, then shuts the store down and lets `lock` go.
async fn own(
    store: Store,
    mut asked: mpsc::UnboundedReceiver<Ask>,
    stop: CancellationToken,
    lock: File,
) {
    loop {
        let ask = tokio::select! {
            _ = stop.cancelled() => break,
            ask = asked.recv() => ask,
        };
        match ask {
            Some(Ask::Commit(events, answer)) => {
                let _ = answer.send(commit(&store, &events).await);
            }
            Some(Ask::Place(id, answer)) => {
                let _ = answer.send(place(&store, &id));
            }
            Some(Ask::Places(answer)) => {
                let _ = answer.send(places(&store));
            }
            Some(Ask::At(location, answer)) => {
                let _ = answer.send(at(&store, &location));
            }
            Some(Ask::Asked(request, answer)) => {
                let _ = answer.send(place_asked(&store, &request));
            }
            Some(Ask::Events(id, answer)) => {
                let _ = answer.send(events(&store, &id));
            }
            Some(Ask::Subscribe(changed)) => watch(&store, changed),
            Some(Ask::Close(closed)) => {
                store.shutdown(None).await;
                drop(lock);
                let _ = closed.send(());
                return;
            }
            None => break,
        }
    }
    store.shutdown(None).await;
    drop(lock);
}

/// The lock at `path`, taken without waiting; or why not.
fn take_lock(path: &Path) -> Result<File, String> {
    let file = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .map_err(|error| format!("its lock {} could not be opened: {error}", path.display()))?;
    match file.try_lock() {
        Ok(()) => Ok(file),
        Err(TryLockError::WouldBlock) => {
            Err(format!("another leader holds its lock {}", path.display()))
        }
        Err(TryLockError::Error(error)) => Err(format!(
            "its lock {} could not be taken: {error}",
            path.display()
        )),
    }
}

/// The client id kept at `path`, made there where it has none.
fn client_id(path: &Path) -> Result<String, String> {
    match std::fs::read_to_string(path) {
        Ok(kept) if !kept.trim().is_empty() => return Ok(kept.trim().to_string()),
        Ok(_) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("its client id could not be read: {error}")),
    }
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|error| format!("no client id could be made: {error}"))?;
    let made: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    // Written whole beside it and moved over it, so a reader finds the id
    // whole or none.
    let folder = path.parent().unwrap_or_else(|| Path::new("."));
    let kept = tempfile::NamedTempFile::new_in(folder).and_then(|mut file| {
        std::io::Write::write_all(&mut file, format!("{made}\n").as_bytes())?;
        file.persist(path).map_err(|error| error.error)?;
        Ok(())
    });
    kept.map_err(|error| format!("its client id could not be kept: {error}"))?;
    Ok(made)
}

/// Commits `events` in one batch, all or none, and waits on the store's
/// sync states until the leader took them, so a commit answered is kept
/// in the store's folder.
async fn commit(store: &Store, events: &[Event]) -> Result<(), String> {
    let inputs: Vec<_> = events.iter().map(Event::input).collect();
    let processor = store.sync_processor();
    // Every state published from now: one shared queue, read from before
    // the commit so the state that takes it is not missed.
    let mut states = processor.sync_state_changes();
    store
        .commit(inputs)
        .map_err(|error| format!("LiveStore refused the commit: {error}"))?;
    // The leader took the commit once the head it confirmed reaches the
    // session's head after it.
    let head = processor.sync_state().local_head;
    if processor.sync_state().upstream_head.compare(&head).is_ge() {
        return Ok(());
    }
    let waited = tokio::time::timeout(TAKEN_WITHIN, async {
        while let Some(state) = states.next().await {
            if state.upstream_head.compare(&head).is_ge() {
                return true;
            }
        }
        false
    })
    .await;
    match waited {
        Ok(true) => Ok(()),
        Ok(false) => Err("LiveStore's store shut down before its leader took the commit".into()),
        Err(_) => Err(format!(
            "LiveStore's leader did not take the commit within {} seconds",
            TAKEN_WITHIN.as_secs()
        )),
    }
}

// ---- the store's tables, and what each event makes of them ----
//
// A place's whole state is in its tables, each part an event sets whole one
// JSON column of its row: `places` its record and every part of it but its
// stages, its ends, its side effects open and its requests, each in a table
// of its own by the place and its key; `events` each of its events in the
// order committed; `changes` a counter for each place, which a commit of
// any of its events moves. Each materializer is a pure function of its
// event, and gives each part as the fold gives it (`HeldState::apply`): a
// launch's request makes the place once, a request whose id the place
// holds, a side effect begun whose key is open and an outcome whose key is
// not change nothing, a stage that enters a state stands in it since the
// event, and a place's removal deletes its rows from every table but
// `events`.

fn places_table() -> Table {
    let json = |name: &str| Column::text(name);
    let maybe_json = |name: &str| Column::text(name).nullable();
    Table::new("places")
        .column(Column::text("id").primary_key())
        .column(Column::text("location"))
        .column(json("record"))
        .column(json("phase"))
        .column(json("readiness"))
        .column(Column::integer("current").nullable())
        .column(json("submission"))
        .column(json("failures"))
        .column(Column::integer("priority"))
        .column(Column::text("shown").nullable())
        .column(Column::text("role").nullable())
        .column(json("holds"))
        .column(maybe_json("waiting"))
        .column(Column::integer("stall_after"))
        .column(json("unwoken"))
        .column(json("moves"))
        .column(json("unsettled"))
        .column(json("uncarried"))
        .column(json("terminals"))
        .column(maybe_json("forecast"))
        .column(json("fixes"))
        .column(maybe_json("trace"))
        .column(json("waits"))
        .column(maybe_json("chart"))
        .column(json("asked"))
}

fn stages_table() -> Table {
    Table::new("stages")
        .column(Column::text("place"))
        .column(Column::integer("idx"))
        .column(Column::text("stage"))
        .unique_index("stages_of_a_place", &["place", "idx"])
}

fn ends_table() -> Table {
    Table::new("ends")
        .column(Column::text("place"))
        .column(Column::text("end_key"))
        .column(Column::text("named"))
        .column(Column::integer("seq"))
        .column(Column::text("end_held"))
        .unique_index("ends_of_a_place", &["place", "end_key"])
}

fn effects_table() -> Table {
    Table::new("effects")
        .column(Column::text("place"))
        .column(Column::text("effect_key"))
        .column(Column::text("act"))
        .column(Column::integer("begun"))
        .unique_index("effects_of_a_place", &["place", "effect_key"])
}

fn requests_table() -> Table {
    Table::new("requests")
        .column(Column::text("place"))
        .column(Column::text("request"))
        .column(Column::text("event_name"))
        .unique_index("requests_of_a_place", &["place", "request"])
}

fn events_table() -> Table {
    Table::new("events")
        .column(Column::text("place"))
        .column(Column::integer("global"))
        .column(Column::integer("client"))
        .column(Column::text("event_name"))
        .column(Column::text("args"))
        .unique_index("events_in_order", &["place", "global", "client"])
}

fn changes_table() -> Table {
    Table::new("changes")
        .column(Column::text("place").primary_key())
        .column(Column::integer("n"))
}

fn offers_table() -> Table {
    Table::new("offers")
        .column(Column::text("launch").primary_key())
        .column(Column::integer("lease"))
        .column(Column::text("expires_at"))
        .column(Column::text("repository"))
        .column(Column::text("kind"))
        .column(Column::text("name"))
        .column(Column::text("brief"))
        .column(Column::text("base").nullable())
        .column(Column::text("stream").nullable())
        .column(Column::integer("priority"))
        .column(Column::text("intent").nullable())
        .column(Column::boolean("hold_submission"))
}

fn leases_table() -> Table {
    Table::new("leases")
        .column(Column::text("launch"))
        .column(Column::integer("lease"))
        .column(Column::text("place"))
        .column(Column::text("host").nullable())
        .column(Column::text("at"))
        .unique_index("leases_of_a_launch", &["launch", "lease"])
}

fn controls_table() -> Table {
    Table::new("controls")
        .column(Column::text("id").primary_key())
        .column(Column::text("control").nullable())
        .column(Column::text("asked_at").nullable())
        .column(Column::boolean("done").nullable())
        .column(Column::text("words").nullable())
        .column(Column::text("host").nullable())
        .column(Column::text("answered_at").nullable())
}

fn text(value: &str) -> SqlValue {
    SqlValue::Text(value.to_string())
}

fn maybe(value: Option<&str>) -> SqlValue {
    value.map_or(SqlValue::Null, text)
}

fn number(value: i64) -> SqlValue {
    SqlValue::Integer(value)
}

/// A value's JSON as the text a column holds it in.
fn json<T: serde::Serialize>(value: &T) -> Result<SqlValue, MaterializeError> {
    serde_json::to_string(value)
        .map(SqlValue::Text)
        .map_err(|error| MaterializeError::Other(error.to_string()))
}

fn statement(sql: &str, binds: Vec<SqlValue>) -> SqlStatement {
    SqlStatement::new(sql, binds)
}

type Made = Result<Vec<SqlStatement>, MaterializeError>;

/// What a place event holds beside its parts, as its materializer reads
/// it.
#[derive(serde::Deserialize)]
struct Head {
    place: String,
    at: String,
    #[serde(default)]
    request: Option<String>,
    #[serde(default)]
    effect: Option<Value>,
}

/// What a launch's request names of the place.
#[derive(serde::Deserialize)]
struct Launched {
    by: String,
    record: Value,
    priority: i64,
    stall_after: i64,
    #[serde(default)]
    role: Option<String>,
    #[serde(default)]
    trace: Option<Value>,
    #[serde(default)]
    holds: Vec<Value>,
    #[serde(default)]
    before: Option<String>,
    #[serde(default)]
    chart: Option<Value>,
}

fn invalid(error: impl std::fmt::Display) -> MaterializeError {
    MaterializeError::Other(error.to_string())
}

/// An event's position in LiveStore's log: its global and client number.
#[derive(Clone, Copy)]
struct Seq {
    global: i64,
    client: i64,
}

/// The statements the place event `event`, committed as `log`, makes of the
/// tables: a pure function of the event.
fn place_statements(event: &Event, log: Seq) -> Made {
    let name = event.name();
    let args = event.json();
    let head: Head = serde_json::from_value(args.clone()).map_err(invalid)?;
    let place = head.place.clone();
    let at = seconds_at(&head.at).ok_or_else(|| invalid(format!("{} is no time", head.at)))?;
    let at = i64::try_from(at).unwrap_or(i64::MAX);
    let mut made = vec![];
    // The guard each statement of the event's meaning holds to, and its
    // binds, as the fold decides whether the event changes anything.
    let (guard, binds): (String, Vec<SqlValue>) = match (name, &head.effect) {
        ("v1.LaunchAsked", _) => (
            r#"not exists (select 1 from "events" where "place" = ? and "event_name" = 'v1.LaunchAsked')"#.into(),
            vec![text(&place)],
        ),
        ("v1.EffectBegun", Some(effect)) => (
            r#"exists (select 1 from "places" where "id" = ?) and not exists (select 1 from "effects" where "place" = ? and "effect_key" = ?)"#.into(),
            vec![
                text(&place),
                text(&place),
                maybe(effect.get("key").and_then(Value::as_str)),
            ],
        ),
        (name, Some(Value::String(key))) if flume_seams::is_outcome(name) => (
            r#"exists (select 1 from "places" where "id" = ?) and exists (select 1 from "effects" where "place" = ? and "effect_key" = ?)"#.into(),
            vec![text(&place), text(&place), text(key)],
        ),
        _ => match &head.request {
            Some(request) => (
                r#"exists (select 1 from "places" where "id" = ?) and not exists (select 1 from "requests" where "place" = ? and "request" = ?)"#.into(),
                vec![text(&place), text(&place), text(request)],
            ),
            None => (
                r#"exists (select 1 from "places" where "id" = ?)"#.into(),
                vec![text(&place)],
            ),
        },
    };
    let guarded = |sql: &str, mut own: Vec<SqlValue>| {
        own.extend(binds.iter().cloned());
        statement(&format!("{sql} and {guard}"), own)
    };
    match name {
        "v1.PlaceRemoved" => {
            for table in ["places", "stages", "ends", "effects", "requests"] {
                let column = if table == "places" { "id" } else { "place" };
                made.push(statement(
                    &format!(r#"delete from "{table}" where "{column}" = ?"#),
                    vec![text(&place)],
                ));
            }
        }
        "v1.LaunchAsked" => {
            // Its record as flume's types read it, the event's row as
            // version 1 writes it.
            let mut held = args.clone();
            flume_seams::forms::event_to_held(name, &mut held);
            let launched: Launched = serde_json::from_value(held).map_err(invalid)?;
            let location = launched
                .record
                .get("location")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let phase = serde_json::json!({ "making": { "by": launched.by } });
            made.push(guarded(
                r#"insert or ignore into "places" ("id", "location", "record", "phase", "readiness",
                     "current", "submission", "failures", "priority", "shown", "role", "holds",
                     "waiting", "stall_after", "unwoken", "moves", "unsettled", "uncarried",
                     "terminals", "forecast", "fixes", "trace", "waits", "chart", "asked")
                   select ?, ?, ?, ?, '{"steps":[]}', null, ?, '[]', ?, null, ?, ?, null, ?,
                     '{}', '[]', '[]', '[]', '[]', null, '[]', ?, '[]', ?, '[]' where 1"#,
                vec![
                    text(&place),
                    text(&location),
                    json(&launched.record)?,
                    json(&phase)?,
                    json(&SubmissionHeld {
                        before: launched.before.clone(),
                        ..SubmissionHeld::default()
                    })?,
                    number(launched.priority),
                    maybe(launched.role.as_deref()),
                    json(&launched.holds)?,
                    number(launched.stall_after),
                    launched
                        .trace
                        .as_ref()
                        .map(json)
                        .transpose()?
                        .unwrap_or(SqlValue::Null),
                    launched
                        .chart
                        .as_ref()
                        .map(json)
                        .transpose()?
                        .unwrap_or(SqlValue::Null),
                ],
            ));
            let stages = launched
                .record
                .pointer("/kind/stages")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            for (index, stage) in stages.iter().enumerate() {
                let stage = flume_seams::StageHeld::not_reached(stage.as_str().unwrap_or_default());
                made.push(guarded(
                    r#"insert or ignore into "stages" ("place", "idx", "stage") select ?, ?, ? where 1"#,
                    vec![text(&place), number(index as i64), json(&stage)?],
                ));
            }
        }
        _ => {}
    }
    if name != "v1.PlaceRemoved" {
        made.extend(ops_statements(
            &flume_seams::meaning(event, u64::try_from(at).unwrap_or(0)),
            &place,
            at,
            log,
            &guarded,
        )?);
        // What decides whether a later event changes anything goes last,
        // once every part is set.
        match (name, &head.effect) {
            ("v1.EffectBegun", Some(effect)) => {
                let mut act = effect.clone();
                let key = act
                    .as_object_mut()
                    .and_then(|act| act.remove("key"))
                    .and_then(|key| key.as_str().map(str::to_string))
                    .unwrap_or_default();
                made.push(guarded(
                    r#"insert or ignore into "effects" ("place", "effect_key", "act", "begun")
                       select ?, ?, ?, ? where 1"#,
                    vec![text(&place), text(&key), json(&act)?, number(at)],
                ));
            }
            (name, Some(Value::String(key))) if flume_seams::is_outcome(name) => {
                made.push(guarded(
                    r#"delete from "effects" where "place" = ? and "effect_key" = ?"#,
                    vec![text(&place), text(key)],
                ));
            }
            _ => {}
        }
        if let Some(request) = &head.request {
            made.push(guarded(
                r#"insert or ignore into "requests" ("place", "request", "event_name")
                   select ?, ?, ? where 1"#,
                vec![text(&place), text(request), text(name)],
            ));
        }
    }
    made.push(statement(
        r#"insert into "changes" ("place", "n") values (?, 1)
           on conflict ("place") do update set "n" = "n" + 1"#,
        vec![text(&place)],
    ));
    made.push(statement(
        r#"insert into "events" ("place", "global", "client", "event_name", "args")
           values (?, ?, ?, ?, ?) on conflict do nothing"#,
        vec![
            text(&place),
            number(log.global),
            number(log.client),
            text(name),
            json(&args)?,
        ],
    ));
    Ok(made)
}

/// An event's place in the order committed, one number.
fn order(log: Seq) -> i64 {
    log.global
        .saturating_mul(1 << 20)
        .saturating_add(log.client)
}

/// The columns of `places` that hold a whole number or words, not JSON.
const PLAIN: [&str; 5] = ["current", "priority", "stall_after", "shown", "role"];

/// A JSON path to `path` within a column, `$."a"."b"`; `$` for none.
fn json_path(path: &[String]) -> String {
    path.iter()
        .fold("$".to_string(), |at, key| format!(r#"{at}."{key}""#))
}

/// `value` as a column takes it where it is no JSON: its number or its
/// words, and none for null.
fn plain(value: &Value) -> SqlValue {
    match value {
        Value::Null => SqlValue::Null,
        Value::Bool(on) => number(i64::from(*on)),
        Value::Number(n) => n.as_i64().map_or_else(|| text(&n.to_string()), number),
        Value::String(words) => text(words),
        other => text(&other.to_string()),
    }
}

/// The statements that take each step of `ops`, an event's meaning, on
/// the tables of the place `place`, under `guard`, `at` the event's time
/// and `log` where it stands in the order committed: the same steps the
/// fold takes (`flume_seams::Op`).
fn ops_statements(
    ops: &[Op],
    place: &str,
    at: i64,
    log: Seq,
    guarded: &dyn Fn(&str, Vec<SqlValue>) -> SqlStatement,
) -> Made {
    let mut made = vec![];
    for (n, op) in ops.iter().enumerate() {
        match op {
            Op::StageState { index, state } => made.push(guarded(
                r#"update "stages" set "stage" = json_set("stage",
                     '$.since', case when json_extract("stage", '$.state') = ? then json_extract("stage", '$.since') else ? end,
                     '$.state', ?)
                   where "place" = ? and "idx" = ?"#,
                vec![
                    plain(&to_json(state)),
                    number(at),
                    plain(&to_json(state)),
                    text(place),
                    number(i64::try_from(*index).unwrap_or(i64::MAX)),
                ],
            )),
            Op::NewStage { stage } => made.push(guarded(
                r#"insert or ignore into "stages" ("place", "idx", "stage")
                   select ?, (select count(*) from "stages" where "place" = ?), json_set(?, '$.since', ?)
                   where 1"#,
                vec![text(place), text(place), json(stage)?, number(at)],
            )),
            Op::End { end } | Op::EndNew { end } => {
                let key = end.of.key();
                made.push(guarded(
                    r#"insert or ignore into "ends" ("place", "end_key", "named", "seq", "end_held")
                       select ?, ?, ?, ?, ? where 1"#,
                    vec![
                        text(place),
                        text(&key),
                        text(&end.of.end_key().to_string()),
                        number(
                            order(log)
                                .saturating_mul(1 << 10)
                                .saturating_add(i64::try_from(n).unwrap_or(0)),
                        ),
                        json(end)?,
                    ],
                ));
                // A new end keeps one of its key that stands.
                if matches!(op, Op::End { .. }) {
                    made.push(guarded(
                        r#"update "ends" set "end_held" = ? where "place" = ? and "end_key" = ?"#,
                        vec![json(end)?, text(place), text(&key)],
                    ));
                }
            }
            Op::SubmissionWaiting { waiting } => made.push(guarded(
                r#"update "places" set "submission" = json_set("submission",
                     '$.waiting_since', case
                       when ? is null then null
                       when json_extract("submission", '$.waiting') = ? then json_extract("submission", '$.waiting_since')
                       else ? end,
                     '$.waiting', ?)
                   where "id" = ?"#,
                vec![
                    maybe(waiting.as_deref()),
                    maybe(waiting.as_deref()),
                    number(at),
                    maybe(waiting.as_deref()),
                    text(place),
                ],
            )),
            Op::Set { part, path, value }
            | Op::Push {
                part, path, value, ..
            } => {
                let (table, column, at_row, mut row) = row_of(part, place);
                let plain_column = matches!(part, Part::Place(field) if PLAIN.contains(field));
                let (set, mut binds) = match (op, plain_column, path.is_empty()) {
                    (Op::Set { .. }, true, _) => ("?".to_string(), vec![plain(value)]),
                    (Op::Set { .. }, false, true) => ("json(?)".to_string(), vec![json(value)?]),
                    (Op::Set { .. }, false, false) => (
                        format!(r#"json_set("{column}", ?, json(?))"#),
                        vec![text(&json_path(path)), json(value)?],
                    ),
                    (_, _, true) => (
                        format!(r#"json_insert(coalesce("{column}", '[]'), '$[#]', json(?))"#),
                        vec![json(value)?],
                    ),
                    (_, _, false) => (
                        format!(
                            r#"json_set("{column}", ?, json_insert(coalesce(json_extract("{column}", ?), json('[]')), '$[#]', json(?)))"#
                        ),
                        vec![
                            text(&json_path(path)),
                            text(&json_path(path)),
                            json(value)?,
                        ],
                    ),
                };
                binds.append(&mut row);
                made.push(guarded(
                    &format!(r#"update "{table}" set "{column}" = {set} where {at_row}"#),
                    binds,
                ));
            }
            Op::Drop {
                part,
                path,
                matching,
            } => {
                let (table, column, at_row, mut row) = row_of(part, place);
                let mut binds = vec![];
                let set_path = (!path.is_empty()).then(|| json_path(path));
                if let Some(at) = &set_path {
                    binds.push(text(at));
                }
                binds.push(text(&json_path(path)));
                let mut matches = vec![];
                for (field, value) in matching {
                    if field.is_empty() {
                        matches.push(r#""value" is ?"#.to_string());
                    } else {
                        matches.push(r#"json_extract("value", ?) is ?"#.to_string());
                        binds.push(text(&json_path(field)));
                    }
                    binds.push(plain(value));
                }
                let matched = if matches.is_empty() {
                    "1".to_string()
                } else {
                    matches.join(" and ")
                };
                let items = format!(
                    r#"(select json_group_array(case when "type" in ('object', 'array') then json("value") else "value" end)
                        from json_each("{column}", ?) where not ({matched}))"#
                );
                let set = match set_path {
                    Some(_) => format!(r#"json_set("{column}", ?, {items})"#),
                    None => items,
                };
                binds.append(&mut row);
                made.push(guarded(
                    &format!(r#"update "{table}" set "{column}" = {set} where {at_row}"#),
                    binds,
                ));
            }
            Op::SetWhere {
                part,
                path,
                matching,
                field,
                value,
            } => {
                let (table, column, at_row, mut row) = row_of(part, place);
                let mut binds = vec![];
                let set_path = (!path.is_empty()).then(|| json_path(path));
                let mut matches = vec![];
                let mut match_binds = vec![];
                for (on, equals) in matching {
                    if on.is_empty() {
                        matches.push(r#""value" is ?"#.to_string());
                    } else {
                        matches.push(r#"json_extract("value", ?) is ?"#.to_string());
                        match_binds.push(text(&json_path(on)));
                    }
                    match_binds.push(plain(equals));
                }
                let matched = if matches.is_empty() {
                    "1".to_string()
                } else {
                    matches.join(" and ")
                };
                if let Some(at) = &set_path {
                    binds.push(text(at));
                }
                binds.extend(match_binds);
                binds.push(text(&json_path(field)));
                binds.push(json(value)?);
                binds.push(text(&json_path(path)));
                let items = format!(
                    r#"(select json_group_array(case
                          when {matched} then json_set("value", ?, json(?))
                          when "type" in ('object', 'array') then json("value")
                          else "value" end)
                        from json_each("{column}", ?))"#
                );
                let set = match set_path {
                    Some(_) => format!(r#"json_set("{column}", ?, {items})"#),
                    None => items,
                };
                binds.append(&mut row);
                made.push(guarded(
                    &format!(r#"update "{table}" set "{column}" = {set} where {at_row}"#),
                    binds,
                ));
            }
            Op::Add { part, path, by } => {
                let (table, column, at_row, mut row) = row_of(part, place);
                let mut binds = vec![
                    text(&json_path(path)),
                    text(&json_path(path)),
                    number(*by),
                ];
                binds.append(&mut row);
                made.push(guarded(
                    &format!(
                        r#"update "{table}" set "{column}" = json_set("{column}", ?, coalesce(json_extract("{column}", ?), 0) + ?) where {at_row}"#
                    ),
                    binds,
                ));
            }
        }
    }
    Ok(made)
}

/// The table, the column, the condition that finds the row and its binds,
/// of the part `part` of the place `place`.
fn row_of(part: &Part, place: &str) -> (&'static str, String, &'static str, Vec<SqlValue>) {
    match part {
        Part::Place(field) => (
            "places",
            field.to_string(),
            r#""id" = ?"#,
            vec![text(place)],
        ),
        Part::Record => ("places", "record".into(), r#""id" = ?"#, vec![text(place)]),
        Part::Stage(index) => (
            "stages",
            "stage".into(),
            r#""place" = ? and "idx" = ?"#,
            vec![
                text(place),
                number(i64::try_from(*index).unwrap_or(i64::MAX)),
            ],
        ),
        Part::End(key) => (
            "ends",
            "end_held".into(),
            r#""place" = ? and "named" = ?"#,
            vec![text(place), text(key)],
        ),
    }
}

/// Registers the materializer of each event of a place.
macro_rules! place_events {
    ($builder:expr, $($event:ident),+ $(,)?) => {{
        let mut builder = $builder;
        $(
            builder = builder.materialize::<flume_events::v1::$event, _>(|e, ctx| -> Made {
                let log = Seq {
                    global: ctx.event.seq_num.global,
                    client: ctx.event.seq_num.client,
                };
                place_statements(&Event::from(e), log)
            });
        )+
        builder
    }};
}

/// The schema of flume's store as LiveStore keeps it: the generated event
/// of each version, its tables, and the materializer of each event, each
/// giving what the fold gives for it.
pub fn schema() -> Arc<Schema> {
    use flume_events::v1;
    let builder = Schema::builder()
        .table(places_table())
        .table(stages_table())
        .table(ends_table())
        .table(effects_table())
        .table(requests_table())
        .table(events_table())
        .table(changes_table())
        .table(offers_table())
        .table(leases_table())
        .table(controls_table());
    let builder = place_events!(
        builder,
        LaunchAsked,
        RetryAsked,
        StopAsked,
        FinishAsked,
        DropAsked,
        DoneAsked,
        HibernateAsked,
        ResumeAsked,
        TidyAsked,
        AnswerGiven,
        MessageAsked,
        HoldAsked,
        PriorityAsked,
        NeedsSaid,
        EffectBegun,
        PlaceMade,
        ReadinessRan,
        AgentStarted,
        AgentClosed,
        WordsHanded,
        Submitted,
        OutcomeConfirmed,
        FixLaunched,
        CluesShown,
        BranchOpened,
        BranchClosed,
        PlaceTidied,
        TidyEnded,
        PlaceRemoved,
        EffectFailed,
        PromptReceived,
        EndRecorded,
        SubmissionDecided,
        ForecastRead,
        ChartTicked,
        AccountMoved,
        StartUnsettled,
        StartUncarried,
        WaitOpened,
        WaitEnded,
        RoleUnwoken,
        FixEnded,
        PlaceGone,
        TraceEnded,
        ChartWordsRead,
        SessionLeftInPane,
        SessionEnded,
        SessionLetGo,
        AgentHibernated,
        HibernationRefused,
        AgentHibernating,
        HibernationStopped,
        FixRefused,
        SubmissionWaits,
        SubmissionDue,
        SubmissionTaken,
        LandingRetaken,
        LandingRefused,
        SubmissionRead,
        SubmissionUnread,
        PlaceStalled,
        HandingMarked,
        MessageTaken,
        MessageUntaken,
        MessageTakenBack,
        MessageOffered,
        AgentAnswered,
        AnswerClaimLet,
        AnswerClaimed,
        AnswerTaken,
        HoldLifted,
        FailureRead,
        SentBack,
        StagesUnreached,
        StageOnHold,
        StageStopped,
        StageEnded,
        StageEndRead,
        AgentNeverBegun,
        AgentLost,
        AgentAsking,
        HeadMoved,
        AgentQuiet,
        AgentPastLimit,
        StageStuck,
        PromptSent,
        TrustAnswered,
        BatchHanded,
        AgentReady,
        AgentDialog,
        AgentGone,
        AgentNotOpened,
        StageRequeued,
        RoomCarryCleared,
        RoomRead,
        RoomAwaited,
        StartRefused,
        CheckoutsMoved,
        TidiedPending,
        PlaceKept,
        WorkOver,
        WaitMarked,
        WaitingRead,
    );
    builder
        .materialize::<v1::LaunchOffered, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"insert or replace into "offers" ("launch", "lease", "expires_at",
                     "repository", "kind", "name", "brief", "base", "stream", "priority",
                     "intent", "hold_submission")
                   values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#,
                vec![
                    text(&e.launch),
                    number(e.lease),
                    text(&e.expires_at),
                    text(&e.repository),
                    text(&e.kind),
                    text(&e.name),
                    text(&e.brief),
                    maybe(e.base.as_deref()),
                    maybe(e.stream.as_deref()),
                    number(e.priority),
                    maybe(e.intent.as_deref()),
                    number(i64::from(e.hold_submission)),
                ],
            )])
        })
        .materialize::<v1::LeaseTaken, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"insert or replace into "leases" ("launch", "lease", "place", "host", "at")
                   values (?, ?, ?, ?, ?)"#,
                vec![
                    text(&e.launch),
                    number(e.lease),
                    text(&e.place),
                    maybe(e.host.as_deref()),
                    text(&e.at),
                ],
            )])
        })
        .materialize::<v1::LiveControlAsked, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"insert into "controls" ("id", "control", "asked_at") values (?, ?, ?)
                   on conflict ("id") do update set
                     "control" = excluded."control", "asked_at" = excluded."asked_at""#,
                vec![text(&e.id), json(&e.control)?, text(&e.at)],
            )])
        })
        .materialize::<v1::LiveControlAnswered, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"insert into "controls" ("id", "done", "words", "host", "answered_at")
                   values (?, ?, ?, ?, ?)
                   on conflict ("id") do update set
                     "done" = excluded."done", "words" = excluded."words",
                     "host" = excluded."host", "answered_at" = excluded."answered_at""#,
                vec![
                    text(&e.id),
                    number(i64::from(e.done)),
                    maybe(e.words.as_deref()),
                    maybe(e.host.as_deref()),
                    text(&e.at),
                ],
            )])
        })
        .build()
}

// ---- each place, read from the tables ----

fn rows(store: &Store, sql: &str, binds: &[SqlValue]) -> Result<Vec<Map<String, Value>>, String> {
    store
        .query_raw(sql, binds)
        .map_err(|error| format!("flume's store could not be read: {error}"))
}

/// A column holding JSON, read as its value; null where it holds none.
fn column_json(row: &Map<String, Value>, name: &str) -> Result<Value, String> {
    match row.get(name) {
        Some(Value::String(written)) => serde_json::from_str(written)
            .map_err(|error| format!("flume's store holds {name} it cannot read: {error}")),
        Some(Value::Null) | None => Ok(Value::Null),
        Some(other) => Ok(other.clone()),
    }
}

/// The place `id` as its tables hold it, none where they hold none.
fn place(store: &Store, id: &str) -> Result<Option<HeldState>, String> {
    let binds = [text(id)];
    let Some(row) = rows(store, r#"select * from "places" where "id" = ?"#, &binds)?
        .into_iter()
        .next()
    else {
        return Ok(None);
    };
    let mut held = Map::new();
    held.insert("place".into(), column_json(&row, "record")?);
    for name in [
        "phase",
        "readiness",
        "submission",
        "failures",
        "holds",
        "waiting",
        "unwoken",
        "moves",
        "unsettled",
        "uncarried",
        "terminals",
        "forecast",
        "fixes",
        "trace",
        "waits",
        "chart",
        "asked",
    ] {
        held.insert(name.into(), column_json(&row, name)?);
    }
    for name in ["current", "priority", "stall_after", "shown", "role"] {
        held.insert(name.into(), row.get(name).cloned().unwrap_or(Value::Null));
    }
    let stages = rows(
        store,
        r#"select "stage" from "stages" where "place" = ? order by "idx""#,
        &binds,
    )?
    .iter()
    .map(|stage| column_json(stage, "stage"))
    .collect::<Result<Vec<_>, _>>()?;
    held.insert("stages".into(), Value::Array(stages));
    let ends = rows(
        store,
        r#"select "end_held" from "ends" where "place" = ? order by "seq""#,
        &binds,
    )?
    .iter()
    .map(|end| column_json(end, "end_held"))
    .collect::<Result<Vec<_>, _>>()?;
    held.insert("ends".into(), Value::Array(ends));
    let mut effects = Map::new();
    for effect in rows(
        store,
        r#"select * from "effects" where "place" = ? order by "effect_key""#,
        &binds,
    )? {
        let mut act = column_json(&effect, "act")?;
        if let Some(act) = act.as_object_mut() {
            act.insert(
                "begun".into(),
                effect.get("begun").cloned().unwrap_or(Value::Null),
            );
        }
        let key = effect
            .get("effect_key")
            .and_then(Value::as_str)
            .unwrap_or_default();
        effects.insert(key.to_string(), act);
    }
    held.insert("effects".into(), Value::Object(effects));
    let mut requests = Map::new();
    for request in rows(
        store,
        r#"select * from "requests" where "place" = ?"#,
        &binds,
    )? {
        if let (Some(Value::String(id)), Some(name)) =
            (request.get("request"), request.get("event_name"))
        {
            requests.insert(id.clone(), name.clone());
        }
    }
    held.insert("requests".into(), Value::Object(requests));
    serde_json::from_value(Value::Object(held))
        .map(Some)
        .map_err(|error| format!("flume's store holds a place {id} it cannot read: {error}"))
}

/// Each place the tables hold, in order of its id.
fn places(store: &Store) -> Result<Vec<HeldState>, String> {
    let mut places = vec![];
    for row in rows(store, r#"select "id" from "places" order by "id""#, &[])? {
        let id = row.get("id").and_then(Value::as_str).unwrap_or_default();
        if let Some(held) = place(store, id)? {
            places.push(held);
        }
    }
    Ok(places)
}

/// The place at the location whose digest is `location`: one not tidied
/// before one tidied, and the last launched of each.
fn at(store: &Store, location: &str) -> Result<Option<String>, String> {
    let mut at: Vec<(bool, i64, String)> = vec![];
    for row in rows(
        store,
        r#"select "places"."id" as "id", "places"."phase" as "phase",
             (select max("global" * 1048576 + "client") from "events"
               where "events"."place" = "places"."id") as "launched"
           from "places" where "location" = ?"#,
        &[text(location)],
    )? {
        let id = row
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let phase: Phase = serde_json::from_value(column_json(&row, "phase")?)
            .map_err(|error| format!("flume's store holds a phase it cannot read: {error}"))?;
        let launched = row.get("launched").and_then(Value::as_i64).unwrap_or(0);
        at.push((!matches!(phase, Phase::Tidied { .. }), launched, id));
    }
    at.sort();
    Ok(at.pop().map(|(_, _, id)| id))
}

/// Each event of the place `id`, in the order committed.
/// The id of the place whose events hold the request `request`, a removed
/// place's too, where one does.
fn place_asked(store: &Store, request: &str) -> Result<Option<String>, String> {
    Ok(rows(
        store,
        r#"select "place" from "events" where json_extract("args", '$.request') = ?
           order by "global", "client" limit 1"#,
        &[text(request)],
    )?
    .first()
    .and_then(|row| row.get("place"))
    .and_then(Value::as_str)
    .map(str::to_string))
}

fn events(store: &Store, id: &str) -> Result<Vec<Event>, String> {
    rows(
        store,
        r#"select "event_name", "args" from "events" where "place" = ?
           order by "global", "client""#,
        &[text(id)],
    )?
    .iter()
    .map(|row| {
        let name = row
            .get("event_name")
            .and_then(Value::as_str)
            .unwrap_or_default();
        Event::read(name, column_json(row, "args")?)
    })
    .collect()
}

/// Tells `changed` the ids of the places each commit changed, by the
/// store's subscription to each place's change counter.
fn watch(store: &Store, changed: mpsc::UnboundedSender<Vec<String>>) {
    let mut stream = store.subscribe_stream(
        &changes_table(),
        &livestore::SubscribeOptions {
            label: Some("flume's places changed".into()),
            skip_initial_run: false,
        },
    );
    tokio::spawn(async move {
        let mut counted: std::collections::BTreeMap<String, i64> = Default::default();
        let mut first = true;
        while let Some(rows) = stream.next().await {
            let mut moved = vec![];
            for row in rows.as_array().cloned().unwrap_or_default() {
                let place = row
                    .get("place")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_string();
                let n = row.get("n").and_then(Value::as_i64).unwrap_or(0);
                if counted.insert(place.clone(), n) != Some(n) {
                    moved.push(place);
                }
            }
            if first {
                first = false;
                continue;
            }
            if !moved.is_empty() {
                moved.sort();
                if changed.send(moved).is_err() {
                    return;
                }
            }
        }
    });
}
