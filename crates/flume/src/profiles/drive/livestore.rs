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
    AnswerFacts, DriveStore, EndFacts, Event, LaunchFacts, LeaseFacts, PlaceFacts, QuestionFacts,
    StageFacts,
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

/// The lock LiveStore's leader holds on the event log in a store's
/// folder while it leads it: the event log's name with `.lock` added.
pub const EVENT_LOG_LOCK: &str = "eventlog.db.lock";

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
    Places(oneshot::Sender<Result<Vec<PlaceFacts>, String>>),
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
        tasks.spawn(own(store, folder.clone(), asked, stop, lock));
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

    /// Closes the store, its events drained to its leader, and returns
    /// once its folder's locks are let go, so the store opens again at
    /// once.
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

impl DriveStore for LiveStoreDrive {
    fn id(&self) -> &str {
        &self.id
    }

    fn places(&self) -> Result<Vec<PlaceFacts>, String> {
        self.ask(Ask::Places)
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

/// The task that owns `store`, led in `folder`: it answers each ask in
/// turn until the store is closed, every handle to it is dropped, or
/// `stop` is cancelled, then shuts the store and lets `lock` go.
async fn own(
    store: Store,
    folder: PathBuf,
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
            Some(Ask::Places(answer)) => {
                let _ = answer.send(places(&store));
            }
            Some(Ask::Close(closed)) => {
                shut(store, &folder, lock).await;
                let _ = closed.send(());
                return;
            }
            None => break,
        }
    }
    shut(store, &folder, lock).await;
}

/// Shuts `store` down, led in `folder`, and returns once its leader let
/// go of the folder's locks: LiveStore's on the event log, then `lock`.
///
/// LiveStore's leader lets its lock go once the last of its tasks ends,
/// which can be after its shutdown returns. And a child that this
/// process forks holds a copy of each of its descriptors until the child
/// execs, while a lock taken with `flock` is held as long as any copy of
/// its descriptor is open. So the shut waits until LiveStore's lock is
/// free, while `lock` keeps a second leader out, and then unlocks `lock`
/// for each of its copies before it closes it.
async fn shut(store: Store, folder: &Path, lock: File) {
    store.shutdown(None).await;
    drop(store);
    let event_log = folder.join(EVENT_LOG_LOCK);
    let (free, freed) = oneshot::channel();
    // The wait has a thread of its own, not one of the runtime's
    // blocking pool, so a paused clock runs on while it waits. Where the
    // thread cannot start, `free` is dropped and the shut waits no more.
    let _ = std::thread::Builder::new()
        .name("flume-store-shut".into())
        .spawn(move || {
            wait_until_free(&event_log);
            let _ = free.send(());
        });
    let _ = freed.await;
    let _ = lock.unlock();
}

/// Returns once no one holds the lock at `path`, which it takes and then
/// unlocks for each copy of its descriptor; or at once where the lock
/// cannot be opened or taken.
fn wait_until_free(path: &Path) {
    if let Ok(file) = File::open(path) {
        if file.lock().is_ok() {
            let _ = file.unlock();
        }
    }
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
    let beside = path.with_extension("new");
    std::fs::write(&beside, format!("{made}\n"))
        .and_then(|()| std::fs::rename(&beside, path))
        .map_err(|error| format!("its client id could not be kept: {error}"))?;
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

fn places_table() -> Table {
    Table::new("places")
        .column(Column::text("id").primary_key())
        .column(Column::text("lease_launch").nullable())
        .column(Column::integer("lease_number").nullable())
        .column(Column::text("name"))
        .column(Column::text("kind"))
        .column(Column::integer("version"))
        .column(Column::text("identity").nullable())
        .column(Column::text("repository").nullable())
        .column(Column::text("branch"))
        .column(Column::text("base"))
        .column(Column::boolean("lands"))
        .column(Column::text("stream"))
        .column(Column::text("mark").nullable())
        .column(Column::text("stages"))
        .column(Column::text("launched_at").nullable())
        .column(Column::text("phase"))
        .column(Column::text("over_word").nullable())
        .column(Column::text("landed_commit").nullable())
        .column(Column::text("phase_at").nullable())
}

fn stages_table() -> Table {
    Table::new("stages")
        .column(Column::text("place"))
        .column(Column::integer("idx"))
        .column(Column::text("name"))
        .column(Column::text("state"))
        .column(Column::integer("starts"))
        .column(Column::text("since").nullable())
        .unique_index("stages_of_a_place", &["place", "idx"])
}

fn questions_table() -> Table {
    Table::new("questions")
        .column(Column::text("place"))
        .column(Column::text("question"))
        .column(Column::text("stage").nullable())
        .column(Column::text("words").nullable())
        .column(Column::text("addressee").nullable())
        .column(Column::text("answer_words").nullable())
        .column(Column::text("answer_by").nullable())
        .column(Column::text("answer_at").nullable())
        .unique_index("questions_of_a_place", &["place", "question"])
}

fn ends_table() -> Table {
    Table::new("ends")
        .column(Column::text("place"))
        .column(Column::text("end_key"))
        .column(Column::text("end_of"))
        .column(Column::text("stage").nullable())
        .column(Column::integer("start").nullable())
        .column(Column::text("word"))
        .column(Column::text("read_at"))
        .unique_index("ends_of_a_place", &["place", "end_key"])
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

/// A value of the schema's words as the text it is written as.
fn word<T: serde::Serialize>(value: &T) -> SqlValue {
    match serde_json::to_value(value) {
        Ok(Value::String(word)) => SqlValue::Text(word),
        _ => SqlValue::Null,
    }
}

fn statement(sql: &str, binds: Vec<SqlValue>) -> SqlStatement {
    SqlStatement::new(sql, binds)
}

type Made = Result<Vec<SqlStatement>, MaterializeError>;

fn lease_of(lease: &flume_events::v1::Lease) -> (SqlValue, SqlValue) {
    match &lease.0 {
        Some(lease) => (text(&lease.launch), number(lease.number)),
        None => (SqlValue::Null, SqlValue::Null),
    }
}

/// The schema of flume's store as LiveStore keeps it: the generated event
/// of each version, its tables, and the materializer of each event, each
/// writing what `Places::apply` gives for it.
pub fn schema() -> Arc<Schema> {
    use flume_events::v1;
    Schema::builder()
        .table(places_table())
        .table(stages_table())
        .table(questions_table())
        .table(ends_table())
        .table(offers_table())
        .table(leases_table())
        .table(controls_table())
        .materialize::<v1::PlaceLaunched, _>(|e, _| -> Made {
            let (launch, number_) = lease_of(&e.lease);
            let stages = serde_json::to_string(&e.stages)
                .map_err(|error| MaterializeError::Other(error.to_string()))?;
            // A new place's stages, not reached, before the place is
            // written; a place launched again keeps its own.
            let mut made: Vec<SqlStatement> = e
                .stages
                .iter()
                .enumerate()
                .map(|(index, name)| {
                    statement(
                        r#"insert into "stages" ("place", "idx", "name", "state", "starts", "since")
                           select ?, ?, ?, 'not-reached', 0, null
                           where not exists (select 1 from "places" where "id" = ?)"#,
                        vec![
                            text(&e.place),
                            number(index as i64),
                            text(name),
                            text(&e.place),
                        ],
                    )
                })
                .collect();
            made.push(statement(
                r#"insert into "places" ("id", "lease_launch", "lease_number", "name", "kind",
                     "version", "identity", "repository", "branch", "base", "lands", "stream",
                     "mark", "stages", "launched_at", "phase")
                   values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'making')
                   on conflict ("id") do update set
                     "lease_launch" = excluded."lease_launch",
                     "lease_number" = excluded."lease_number",
                     "name" = excluded."name", "kind" = excluded."kind",
                     "version" = excluded."version", "identity" = excluded."identity",
                     "repository" = excluded."repository", "branch" = excluded."branch",
                     "base" = excluded."base", "lands" = excluded."lands",
                     "stream" = excluded."stream", "mark" = excluded."mark",
                     "stages" = excluded."stages", "launched_at" = excluded."launched_at""#,
                vec![
                    text(&e.place),
                    launch,
                    number_,
                    text(&e.name),
                    text(&e.kind),
                    number(e.version),
                    maybe(e.identity.as_deref()),
                    maybe(e.repository.as_deref()),
                    text(&e.branch),
                    text(&e.base),
                    number(i64::from(e.lands)),
                    text(&e.stream),
                    maybe(e.mark.as_deref()),
                    text(&stages),
                    maybe(e.launched_at.as_deref()),
                ],
            ));
            Ok(made)
        })
        .materialize::<v1::PlacePhaseChanged, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"update "places" set "phase" = ?, "over_word" = ?, "landed_commit" = ?,
                     "phase_at" = ? where "id" = ?"#,
                vec![
                    word(&e.phase),
                    e.over.as_ref().map_or(SqlValue::Null, word),
                    maybe(e.commit.as_deref()),
                    maybe(e.at.as_deref()),
                    text(&e.place),
                ],
            )])
        })
        .materialize::<v1::PlaceRemoved, _>(|e, _| -> Made {
            Ok(["places", "stages", "questions", "ends"]
                .into_iter()
                .map(|table| {
                    let column = if table == "places" { "id" } else { "place" };
                    statement(
                        &format!(r#"delete from "{table}" where "{column}" = ?"#),
                        vec![text(&e.place)],
                    )
                })
                .collect())
        })
        .materialize::<v1::StageChanged, _>(|e, _| -> Made {
            let binds = || {
                vec![
                    text(&e.name),
                    word(&e.state),
                    number(e.starts),
                    maybe(e.since.as_deref()),
                ]
            };
            let mut update = binds();
            update.extend([text(&e.place), number(e.index)]);
            let mut insert = vec![text(&e.place), number(e.index)];
            insert.extend(binds());
            insert.extend([text(&e.place), number(e.index), text(&e.place)]);
            Ok(vec![
                statement(
                    r#"update "stages" set "name" = ?, "state" = ?, "starts" = ?, "since" = ?
                       where "place" = ? and "idx" = ?"#,
                    update,
                ),
                // A stage past the last one held follows it at once.
                statement(
                    r#"insert into "stages" ("place", "idx", "name", "state", "starts", "since")
                       select ?, ?, ?, ?, ?, ?
                       where exists (select 1 from "places" where "id" = ?)
                         and ? = (select count(*) from "stages" where "place" = ?)"#,
                    insert,
                ),
            ])
        })
        .materialize::<v1::QuestionAsked, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"insert into "questions" ("place", "question", "stage", "words", "addressee")
                   select ?, ?, ?, ?, ? where exists (select 1 from "places" where "id" = ?)
                   on conflict ("place", "question") do update set
                     "stage" = excluded."stage", "words" = excluded."words",
                     "addressee" = excluded."addressee""#,
                vec![
                    text(&e.place),
                    text(&e.question),
                    maybe(e.stage.as_deref()),
                    maybe(e.words.as_deref()),
                    maybe(e.addressee.as_deref()),
                    text(&e.place),
                ],
            )])
        })
        .materialize::<v1::QuestionAnswered, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"insert into "questions" ("place", "question", "answer_words", "answer_by",
                     "answer_at")
                   select ?, ?, ?, ?, ? where exists (select 1 from "places" where "id" = ?)
                   on conflict ("place", "question") do update set
                     "answer_words" = excluded."answer_words",
                     "answer_by" = excluded."answer_by", "answer_at" = excluded."answer_at""#,
                vec![
                    text(&e.place),
                    text(&e.question),
                    text(&e.words),
                    maybe(e.by.as_deref()),
                    text(&e.at),
                    text(&e.place),
                ],
            )])
        })
        .materialize::<v1::EndRecorded, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"insert into "ends" ("place", "end_key", "end_of", "stage", "start", "word",
                     "read_at")
                   select ?, ?, ?, ?, ?, ?, ? where exists (select 1 from "places" where "id" = ?)
                   on conflict ("place", "end_key") do update set
                     "end_of" = excluded."end_of", "stage" = excluded."stage",
                     "start" = excluded."start", "word" = excluded."word",
                     "read_at" = excluded."read_at""#,
                vec![
                    text(&e.place),
                    text(&e.key),
                    word(&e.of),
                    maybe(e.stage.as_deref()),
                    e.start.map_or(SqlValue::Null, number),
                    text(&e.word),
                    text(&e.read_at),
                    text(&e.place),
                ],
            )])
        })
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
            let control = serde_json::to_string(&e.control)
                .map_err(|error| MaterializeError::Other(error.to_string()))?;
            Ok(vec![statement(
                r#"insert into "controls" ("id", "control", "asked_at") values (?, ?, ?)
                   on conflict ("id") do update set
                     "control" = excluded."control", "asked_at" = excluded."asked_at""#,
                vec![text(&e.id), text(&control), text(&e.at)],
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

// ---- the places, read from the tables ----

fn rows(store: &Store, sql: &str, binds: &[SqlValue]) -> Result<Vec<Map<String, Value>>, String> {
    store
        .query_raw(sql, binds)
        .map_err(|error| format!("flume's store could not be read: {error}"))
}

fn field(row: &Map<String, Value>, name: &str) -> Option<String> {
    row.get(name).and_then(Value::as_str).map(str::to_string)
}

fn whole(row: &Map<String, Value>, name: &str) -> Option<i64> {
    row.get(name).and_then(Value::as_i64)
}

fn needed(row: &Map<String, Value>, name: &str) -> Result<String, String> {
    field(row, name).ok_or_else(|| format!("flume's store holds a row with no {name}: {row:?}"))
}

/// Each place the store's tables hold, in order of its id, with its
/// stages by index, and its questions and ends in order of their keys.
fn places(store: &Store) -> Result<Vec<PlaceFacts>, String> {
    let mut places = vec![];
    for row in rows(store, r#"select * from "places" order by "id""#, &[])? {
        let id = needed(&row, "id")?;
        let place = [text(&id)];
        let launch = LaunchFacts {
            name: needed(&row, "name")?,
            kind: needed(&row, "kind")?,
            version: whole(&row, "version").unwrap_or_default(),
            identity: field(&row, "identity"),
            repository: field(&row, "repository"),
            branch: needed(&row, "branch")?,
            base: needed(&row, "base")?,
            lands: whole(&row, "lands").is_some_and(|lands| lands != 0),
            stream: needed(&row, "stream")?,
            mark: field(&row, "mark"),
            stages: serde_json::from_str(&needed(&row, "stages")?)
                .map_err(|error| format!("flume's store holds stages it cannot read: {error}"))?,
            launched_at: field(&row, "launched_at"),
        };
        let lease = match (field(&row, "lease_launch"), whole(&row, "lease_number")) {
            (Some(launch), Some(number)) => Some(LeaseFacts { launch, number }),
            _ => None,
        };
        let stages = rows(
            store,
            r#"select * from "stages" where "place" = ? order by "idx""#,
            &place,
        )?
        .iter()
        .map(|stage| {
            Ok(StageFacts {
                name: needed(stage, "name")?,
                state: needed(stage, "state")?,
                starts: whole(stage, "starts").unwrap_or_default(),
                since: field(stage, "since"),
            })
        })
        .collect::<Result<_, String>>()?;
        let questions = rows(
            store,
            r#"select * from "questions" where "place" = ? order by "question""#,
            &place,
        )?
        .iter()
        .map(|question| {
            let answer = match (
                field(question, "answer_words"),
                field(question, "answer_at"),
            ) {
                (Some(words), Some(at)) => Some(AnswerFacts {
                    words,
                    by: field(question, "answer_by"),
                    at,
                }),
                _ => None,
            };
            Ok(QuestionFacts {
                key: needed(question, "question")?,
                stage: field(question, "stage"),
                words: field(question, "words"),
                addressee: field(question, "addressee"),
                answer,
            })
        })
        .collect::<Result<_, String>>()?;
        let ends = rows(
            store,
            r#"select * from "ends" where "place" = ? order by "end_key""#,
            &place,
        )?
        .iter()
        .map(|end| {
            Ok(EndFacts {
                key: needed(end, "end_key")?,
                of: needed(end, "end_of")?,
                stage: field(end, "stage"),
                start: whole(end, "start"),
                word: needed(end, "word")?,
                read_at: needed(end, "read_at")?,
            })
        })
        .collect::<Result<_, String>>()?;
        places.push(PlaceFacts {
            id,
            lease,
            launch,
            phase: needed(&row, "phase")?,
            over: field(&row, "over_word"),
            commit: field(&row, "landed_commit"),
            phase_at: field(&row, "phase_at"),
            stages,
            questions,
            ends,
        });
    }
    Ok(places)
}
