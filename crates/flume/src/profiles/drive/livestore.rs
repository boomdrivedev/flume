//! The drive store seam through LiveStore's Rust client
//! (the-shared-framework-is-livestore-and-effect): flume's store as
//! weir-resident opens a tool's store for a drive, the store `flume` of the
//! drive `local` in `stores/flume_local/` of flume's state folder, with no
//! sync backend, its tables made from the events by flume's materializers.
//! weir-resident keeps its folder, its one leader's lock, its client id and
//! its end (a-tool-opens-its-store-for-a-drive-through-weir-resident). This
//! is the one module of flume that names LiveStore's store.
//!
//! The seam's calls are synchronous, and each runs on a thread of the
//! runtime's blocking pool, as the core runs: a read runs on the open
//! store's LiveStore store, and a commit waits on weir-resident's commit
//! through the runtime's handle
//! (a-residents-core-stays-synchronous-behind-a-tokio-edge). A commit holds
//! the profile's own lock while it reads the places its batch names, holds
//! the batch against them by the guard of a repeated commit, and commits
//! what the guard takes, so two commits at once never take one fact twice
//! (every-act-of-flume-is-safe-to-repeat).

use flume_seams::{
    AnswerFacts, DriveStore, EndFacts, EndedFacts, Event, LaunchFacts, LeaseFacts, PlaceFacts,
    Places, QuestionFacts, StageFacts,
};
use livestore::Store;
use livestore_schema::{Column, MaterializeError, Schema, SqlStatement, SqlValue, Table};
use serde_json::{Map, Value};
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use tokio::runtime::Handle;
use weir_resident::store::OpenStore;

/// flume's store, open: weir-resident's open store, the handle of the
/// runtime it runs on, which a commit waits on, and the lock that one
/// commit holds at a time.
pub struct LiveStoreDrive {
    open: OpenStore,
    runtime: Handle,
    committing: Mutex<()>,
}

impl LiveStoreDrive {
    /// The profile over `open`, a store of flume's schema that
    /// weir-resident opened on the runtime of `runtime`.
    pub fn new(open: OpenStore, runtime: Handle) -> LiveStoreDrive {
        LiveStoreDrive {
            open,
            runtime,
            committing: Mutex::new(()),
        }
    }

    /// LiveStore's store, or the words that it is shut.
    fn store(&self) -> Result<Store, String> {
        self.open
            .store()
            .ok_or_else(|| format!("flume's store {} is shut", self.open.id()))
    }
}

impl DriveStore for LiveStoreDrive {
    fn id(&self) -> &str {
        self.open.id()
    }

    fn places(&self) -> Result<Vec<PlaceFacts>, String> {
        places(&self.store()?, None)
    }

    fn place(&self, id: &str) -> Result<Option<PlaceFacts>, String> {
        Ok(places(&self.store()?, Some(id))?.pop())
    }

    /// Holds each event to its version's JSON Schema, then, under the
    /// profile's lock, holds the batch against the places it names by the
    /// guard of a repeated commit, and commits what the guard takes: an
    /// event that fails its schema, or a launch or an end that the guard
    /// refuses, refuses the commit whole, before the store is asked
    /// (each-stores-schema-is-closed-json-schema-one-folder-per-version,
    /// every-act-of-flume-is-safe-to-repeat). The commit is answered, with
    /// how many events the store took, once the store's leader holds them
    /// in the store's folder.
    fn commit(&self, events: &[Event]) -> Result<u64, String> {
        for event in events {
            flume_events::schema::check(event)?;
        }
        let _one = self
            .committing
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let store = self.store()?;
        let named: BTreeSet<&str> = events.iter().filter_map(Event::place).collect();
        let mut held = vec![];
        for id in named {
            held.extend(places(&store, Some(id))?);
        }
        let taken = Places::admit(events, &held)?;
        if taken.is_empty() {
            return Ok(0);
        }
        let inputs = taken.iter().map(Event::input).collect();
        self.runtime
            .block_on(self.open.commit(inputs))
            .map_err(|error| error.to_string())?;
        Ok(taken.len() as u64)
    }
}

// ---- the store's tables, and what each event makes of them ----

/// A place's launch and its end, once it ended.
fn places_table() -> Table {
    Table::new("places")
        .column(Column::text("id").primary_key())
        .column(Column::text("lease_launch").nullable())
        .column(Column::integer("lease_number").nullable())
        .column(Column::text("name"))
        .column(Column::text("kind"))
        .column(Column::text("repository").nullable())
        .column(Column::text("branch"))
        .column(Column::text("base"))
        .column(Column::text("launched_at"))
        .column(Column::text("ended_word").nullable())
        .column(Column::text("ended_commit").nullable())
        .column(Column::text("ended_at").nullable())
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
        // A place's first launch makes its row, which the store keeps; a
        // launch again changes nothing.
        .materialize::<v1::PlaceLaunched, _>(|e, _| -> Made {
            let (launch, number_) = lease_of(&e.lease);
            Ok(vec![statement(
                r#"insert into "places" ("id", "lease_launch", "lease_number", "name", "kind",
                     "repository", "branch", "base", "launched_at")
                   values (?, ?, ?, ?, ?, ?, ?, ?, ?)
                   on conflict ("id") do nothing"#,
                vec![
                    text(&e.place),
                    launch,
                    number_,
                    text(&e.name),
                    text(&e.kind),
                    maybe(e.repository.as_deref()),
                    text(&e.branch),
                    text(&e.base),
                    text(&e.at),
                ],
            )])
        })
        // A place's first end sets its row's end; an end again changes
        // nothing.
        .materialize::<v1::PlaceEnded, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"update "places" set "ended_word" = ?, "ended_commit" = ?, "ended_at" = ?
                   where "id" = ? and "ended_word" is null"#,
                vec![
                    word(&e.word),
                    maybe(e.commit.as_deref()),
                    text(&e.at),
                    text(&e.place),
                ],
            )])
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

/// Each place the store's tables hold, or the place of the id `id` alone,
/// in order of its id, with its launch and its end, its stages by index,
/// and its questions and ends in order of their keys.
fn places(store: &Store, id: Option<&str>) -> Result<Vec<PlaceFacts>, String> {
    let (sql, binds) = match id {
        Some(id) => (r#"select * from "places" where "id" = ?"#, vec![text(id)]),
        None => (r#"select * from "places" order by "id""#, vec![]),
    };
    let mut places = vec![];
    for row in rows(store, sql, &binds)? {
        let id = needed(&row, "id")?;
        let place = [text(&id)];
        let launch = LaunchFacts {
            name: needed(&row, "name")?,
            kind: needed(&row, "kind")?,
            repository: field(&row, "repository"),
            branch: needed(&row, "branch")?,
            base: needed(&row, "base")?,
            at: needed(&row, "launched_at")?,
        };
        let lease = match (field(&row, "lease_launch"), whole(&row, "lease_number")) {
            (Some(launch), Some(number)) => Some(LeaseFacts { launch, number }),
            _ => None,
        };
        let ended = match field(&row, "ended_word") {
            Some(word) => Some(EndedFacts {
                word,
                commit: field(&row, "ended_commit"),
                at: needed(&row, "ended_at")?,
            }),
            None => None,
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
            ended,
            stages,
            questions,
            ends,
        });
    }
    Ok(places)
}
