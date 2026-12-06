//! The drive store seam through LiveStore's Rust client
//! (the-shared-framework-is-livestore-and-effect): flume's store as
//! weir-resident opens a tool's store for a drive, the store `flume` of a
//! drive in `stores/flume_<drive>/` of flume's state folder, synced with
//! the cloud where the `host.toml` it was opened with names the drive and
//! with no backend otherwise, its tables made from the events by flume's
//! materializers.
//! weir-resident keeps its folder, its one leader's lock, its client id and
//! its end (a-tool-opens-its-store-for-a-drive-through-weir-resident). This
//! is the one module of flume that names LiveStore's store.
//!
//! The seam's calls are synchronous, and each runs on a thread of the
//! runtime's blocking pool, as the core runs: a read runs on the open
//! store's LiveStore store, and a commit waits on weir-resident's commit
//! through the runtime's handle
//! (a-residents-core-stays-synchronous-behind-a-tokio-edge). A commit holds
//! the profile's own lock while it reads the places its batch names and the
//! place of each run its ends of runs name, holds the batch against them by
//! the guard of a repeated commit, and commits what the guard takes, so two
//! commits at once never take one fact twice
//! (every-act-of-flume-is-safe-to-repeat).

use flume_seams::{
    AnswerFacts, DriveStore, EndedFacts, Event, HoldFacts, LaunchFacts, LeaseFacts,
    MoveAnswerFacts, MoveFacts, PlaceFacts, Places, QuestionFacts, RunEndFacts, RunFacts,
    StageFacts,
};
use livestore::live_queries::Decoder;
use livestore::{query_db, DbQueryDef, QueryInput, Store};
use livestore_schema::{Column, MaterializeError, Schema, SqlStatement, SqlValue, Table};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use tokio::runtime::Handle;
use tokio_util::sync::CancellationToken;
use weir_resident::store::OpenStore;
use weir_resident::wait::Watch;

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

    /// A wait on the moves with no answer, which a commit that changes them
    /// wakes, whether flume committed it or the store's sync brought it, and
    /// the minute wakes where none does; or the words that the store is
    /// shut (a-wait-follows-one-things-rows-and-wakes-on-its-commits-and-each-minute).
    pub fn follow_moves(&self) -> Result<MovesWait, String> {
        let decode: Decoder<Vec<String>> = Arc::new(|rows| {
            Ok(rows
                .iter()
                .filter_map(|row| row.get("id").and_then(Value::as_str).map(str::to_string))
                .collect())
        });
        let moves = query_db(QueryInput::new(UNANSWERED, vec![], decode));
        self.open
            .watch(moves)
            .map(|watch| MovesWait { watch })
            .map_err(|ended| format!("flume's store {}: {ended}", self.open.id()))
    }

    /// The store's backend, as weir-resident gave it at the opening, fixed
    /// for as long as the store is open
    /// (a-store-syncs-with-its-object-while-host-toml-names-its-drive).
    pub fn backend(&self) -> &weir_resident::sync::Backend {
        self.open.backend()
    }

    /// Shuts the store, its sync among it, and returns once its locks are
    /// free, so that it opens again at once with another backend; or the
    /// words naming the folder whose lock was still held. Each read and
    /// commit of it after is refused as shut.
    pub async fn shut(&self) -> Result<(), String> {
        self.open.shut().await.map_err(|error| error.to_string())
    }

    /// LiveStore's store, or the words that it is shut.
    fn store(&self) -> Result<Store, String> {
        self.open
            .store()
            .ok_or_else(|| format!("flume's store {} is shut", self.open.id()))
    }
}

/// weir-resident's wait on the moves with no answer in flume's store: the
/// ids of those moves, as the query that `unanswered` reads gives them.
pub struct MovesWait {
    watch: Watch<DbQueryDef<Vec<String>>>,
}

impl MovesWait {
    /// Marks the moves with no answer as they stand seen, and gives their
    /// ids, so that a commit during the read that follows still wakes the
    /// next [`MovesWait::changed`].
    pub fn seen(&mut self) -> Vec<String> {
        self.watch.seen()
    }

    /// Returns at the first of a commit that changed the moves with no
    /// answer since they were last seen, the minute, and `stop`; or the
    /// words why the wait ended, at the stop or where the store shut.
    pub async fn changed(&mut self, stop: &CancellationToken) -> Result<(), String> {
        self.watch
            .changed(stop)
            .await
            .map_err(|ended| ended.to_string())
    }

    /// Runs `fact` on the ids of the moves with no answer at the start and
    /// at each wake, and returns its first answer; or the words why the
    /// wait ended, at the stop or where the store shut.
    pub async fn until<A>(
        &mut self,
        stop: &CancellationToken,
        fact: impl FnMut(&Vec<String>) -> Option<A>,
    ) -> Result<A, String> {
        self.watch
            .until(stop, fact)
            .await
            .map_err(|ended| ended.to_string())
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

    /// Each move with no answer, in one query of the moves.
    fn unanswered(&self) -> Result<Vec<MoveFacts>, String> {
        rows(&self.store()?, UNANSWERED, &[])?
            .iter()
            .map(move_of)
            .collect()
    }

    /// Holds each event to its version's JSON Schema, then, under the
    /// profile's lock, holds the batch against the places it names, the
    /// place of each run its ends of runs name, and the place that holds
    /// each id its questions and moves are made under, by the guard of a repeated
    /// commit, and commits what the guard takes: an event that fails its
    /// schema, or a launch, an end, a run, an end of a run, a question or an
    /// answer of a move that the guard refuses, refuses the commit whole,
    /// before the store is asked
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
        let mut named: BTreeSet<String> = events
            .iter()
            .filter_map(Event::place)
            .map(str::to_string)
            .collect();
        // The place each id of the batch names in the whole store, so the
        // guard sees a run, a question or a move of another place.
        for event in events {
            match event {
                Event::StageEnded(ended) => named.extend(place_of_run(&store, &ended.run_id)?),
                Event::V2StageEnded(ended) => {
                    named.extend(place_of_run(&store, &ended.run_id)?);
                }
                Event::QuestionAsked(asked) => {
                    named.extend(place_of(&store, "questions", &asked.id)?);
                }
                Event::MoveMade(made) => named.extend(place_of(&store, "moves", &made.id)?),
                _ => {}
            }
        }
        let mut held = vec![];
        for id in &named {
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
        .column(Column::text("ended_outcome").nullable())
        .column(Column::text("ended_commit").nullable())
        .column(Column::text("ended_at").nullable())
}

/// Each run of a place's stage, by its id, and by its place, stage and
/// number (a-stages-runs-and-their-ends-are-facts-of-flumes-store-alone).
fn stage_starts_table() -> Table {
    Table::new("stage_starts")
        .column(Column::text("run_id"))
        .column(Column::text("place"))
        .column(Column::text("stage"))
        .column(Column::integer("run"))
        .column(Column::text("started_at"))
        .unique_index("runs_by_id", &["run_id"])
        .unique_index("runs_of_a_stage", &["place", "stage", "run"])
}

/// Each end of a run, by its run and its number.
fn stage_ends_table() -> Table {
    Table::new("stage_ends")
        .column(Column::text("run_id"))
        .column(Column::integer("end"))
        .column(Column::text("outcome"))
        .column(Column::text("ended_at"))
        .unique_index("ends_of_a_run", &["run_id", "end"])
}

/// Each question of a place, by its key, with its id, unique, its stage,
/// words and addressee, as it was asked or as its words changed since, its
/// time, its moves now as JSON text, the last hold put on it and when that
/// hold ended, and the answer flume took
/// (a-rail-item-is-ordered-by-its-questions-time-ordered-id).
fn questions_table() -> Table {
    Table::new("questions")
        .column(Column::text("place"))
        .column(Column::text("question"))
        .column(Column::text("id"))
        .column(Column::text("stage").nullable())
        .column(Column::text("words").nullable())
        .column(Column::text("addressee").nullable())
        .column(Column::text("asked_at"))
        .column(Column::text("moves"))
        .column(Column::text("hold_words").nullable())
        .column(Column::text("hold_by").nullable())
        .column(Column::text("hold_at").nullable())
        .column(Column::text("hold_ended_at").nullable())
        .column(Column::text("answer_words").nullable())
        .column(Column::text("answer_by").nullable())
        .column(Column::text("answer_at").nullable())
        .unique_index("questions_of_a_place", &["place", "question"])
        .unique_index("questions_by_id", &["id"])
}

/// Each member's move by its id, with its place, its question's id, the
/// move, its words, who made it and when, and flume's answer to it
/// (a-members-move-on-a-places-question-is-an-event-in-flumes-store).
fn moves_table() -> Table {
    Table::new("moves")
        .column(Column::text("id").primary_key())
        .column(Column::text("place"))
        .column(Column::text("question"))
        .column(Column::text("move"))
        .column(Column::text("words").nullable())
        .column(Column::text("by"))
        .column(Column::text("made_at"))
        .column(Column::boolean("answer_done").nullable())
        .column(Column::text("answer_words").nullable())
        .column(Column::text("answer_host").nullable())
        .column(Column::text("answer_at").nullable())
}

/// The query of the moves with no answer, in order of their ids, which
/// `unanswered` reads and the wait on the moves follows.
pub const UNANSWERED: &str = r#"select * from "moves" where "answer_at" is null order by "id""#;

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

/// The row an end of a run takes, of either version's `StageEnded`, where
/// it is one past the run's last and its run stands; any other changes
/// nothing.
fn stage_ended(run_id: &str, end: i64, outcome: SqlValue, ended_at: &str) -> SqlStatement {
    statement(
        r#"insert into "stage_ends" ("run_id", "end", "outcome", "ended_at")
           select ?, ?, ?, ? where exists (select 1 from "stage_starts" where "run_id" = ?)
             and ? = 1 + (select count(*) from "stage_ends" where "run_id" = ?)
           on conflict do nothing"#,
        vec![
            text(run_id),
            number(end),
            outcome,
            text(ended_at),
            text(run_id),
            number(end),
            text(run_id),
        ],
    )
}

/// The schema of flume's store as LiveStore keeps it: the generated event
/// of each version, version 2's `StageEnded` beside version 1's events,
/// its tables, and the materializer of each event, each writing what
/// `Places::apply` gives for it.
pub fn schema() -> Arc<Schema> {
    use flume_events::{v1, v2};
    Schema::builder()
        .table(places_table())
        .table(stage_starts_table())
        .table(stage_ends_table())
        .table(questions_table())
        .table(moves_table())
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
                    text(&e.launched_at),
                ],
            )])
        })
        // A place's first end sets its row's end; an end again changes
        // nothing.
        .materialize::<v1::PlaceEnded, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"update "places" set "ended_outcome" = ?, "ended_commit" = ?, "ended_at" = ?
                   where "id" = ? and "ended_outcome" is null"#,
                vec![
                    word(&e.outcome),
                    maybe(e.commit.as_deref()),
                    text(&e.ended_at),
                    text(&e.place),
                ],
            )])
        })
        // A run of a place that stands takes its row where it is one past
        // the stage's last and its id names no run held; any other changes
        // nothing.
        .materialize::<v1::StageStarted, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"insert into "stage_starts" ("run_id", "place", "stage", "run", "started_at")
                   select ?, ?, ?, ?, ? where exists (select 1 from "places" where "id" = ?)
                     and ? = 1 + (select count(*) from "stage_starts"
                                  where "place" = ? and "stage" = ?)
                   on conflict do nothing"#,
                vec![
                    text(&e.run_id),
                    text(&e.place),
                    text(&e.stage),
                    number(e.run),
                    text(&e.started_at),
                    text(&e.place),
                    number(e.run),
                    text(&e.place),
                    text(&e.stage),
                ],
            )])
        })
        // An end of a run that stands takes its row where it is one past the
        // run's last; any other changes nothing.
        .materialize::<v1::StageEnded, _>(|e, _| -> Made {
            Ok(vec![stage_ended(
                &e.run_id,
                e.end,
                word(&e.outcome),
                &e.ended_at,
            )])
        })
        // So does a command stage's failed run's end, which version 2 alone
        // holds (224).
        .materialize::<v2::StageEnded, _>(|e, _| -> Made {
            Ok(vec![stage_ended(
                &e.run_id,
                e.end,
                word(&e.outcome),
                &e.ended_at,
            )])
        })
        // A question of a place that stands takes its row once by its key;
        // an asking again changes nothing.
        .materialize::<v1::QuestionAsked, _>(|e, _| -> Made {
            let moves = serde_json::to_string(&e.moves)
                .map_err(|error| MaterializeError::Other(error.to_string()))?;
            Ok(vec![statement(
                r#"insert into "questions" ("place", "question", "id", "stage", "words",
                     "addressee", "asked_at", "moves")
                   select ?, ?, ?, ?, ?, ?, ?, ? where exists (select 1 from "places" where "id" = ?)
                   on conflict do nothing"#,
                vec![
                    text(&e.place),
                    text(&e.question),
                    text(&e.id),
                    maybe(e.stage.as_deref()),
                    maybe(e.words.as_deref()),
                    maybe(e.addressee.as_deref()),
                    text(&e.asked_at),
                    text(&moves),
                    text(&e.place),
                ],
            )])
        })
        // A question's first answer sets its row's answer, by the
        // question's id; an answer again changes nothing.
        .materialize::<v1::QuestionAnswered, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"update "questions" set "answer_words" = ?, "answer_by" = ?, "answer_at" = ?
                   where "id" = ? and "place" = ? and "answer_at" is null"#,
                vec![
                    text(&e.words),
                    maybe(e.by.as_deref()),
                    text(&e.at),
                    text(&e.question),
                    text(&e.place),
                ],
            )])
        })
        // A hold on a question sets its row's hold, by the question's id,
        // in place of any before, standing.
        .materialize::<v1::QuestionHeld, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"update "questions" set "hold_words" = ?, "hold_by" = ?, "hold_at" = ?,
                     "hold_ended_at" = null
                   where "id" = ? and "place" = ?"#,
                vec![
                    text(&e.words),
                    maybe(e.by.as_deref()),
                    text(&e.at),
                    text(&e.question),
                    text(&e.place),
                ],
            )])
        })
        // The end of a question's hold sets when it ended, by the
        // question's id, where a hold stands.
        .materialize::<v1::QuestionHoldEnded, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"update "questions" set "hold_ended_at" = ?
                   where "id" = ? and "place" = ? and "hold_at" is not null
                     and "hold_ended_at" is null"#,
                vec![text(&e.at), text(&e.question), text(&e.place)],
            )])
        })
        // A change of a question's words sets its row's words, by its id.
        .materialize::<v1::QuestionWordsChanged, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"update "questions" set "words" = ? where "id" = ? and "place" = ?"#,
                vec![text(&e.words), text(&e.question), text(&e.place)],
            )])
        })
        // A change of a question's moves sets its row's moves, by its id.
        .materialize::<v1::QuestionMovesChanged, _>(|e, _| -> Made {
            let moves = serde_json::to_string(&e.moves)
                .map_err(|error| MaterializeError::Other(error.to_string()))?;
            Ok(vec![statement(
                r#"update "questions" set "moves" = ? where "id" = ? and "place" = ?"#,
                vec![text(&moves), text(&e.question), text(&e.place)],
            )])
        })
        // A move of a place that stands takes its row once by its id.
        .materialize::<v1::MoveMade, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"insert into "moves" ("id", "place", "question", "move", "words", "by",
                     "made_at")
                   select ?, ?, ?, ?, ?, ?, ? where exists (select 1 from "places" where "id" = ?)
                   on conflict ("id") do nothing"#,
                vec![
                    text(&e.id),
                    text(&e.place),
                    text(&e.question),
                    word(&e.move_),
                    maybe(e.words.as_deref()),
                    text(&e.by),
                    text(&e.made_at),
                    text(&e.place),
                ],
            )])
        })
        // A move's first answer sets its row's answer; an answer again
        // changes nothing.
        .materialize::<v1::MoveAnswered, _>(|e, _| -> Made {
            Ok(vec![statement(
                r#"update "moves" set "answer_done" = ?, "answer_words" = ?, "answer_host" = ?,
                     "answer_at" = ?
                   where "id" = ? and "place" = ? and "answer_at" is null"#,
                vec![
                    number(i64::from(e.done)),
                    maybe(e.words.as_deref()),
                    maybe(e.host.as_deref()),
                    text(&e.at),
                    text(&e.id),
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

/// The id of the place of the run `run_id`, where the store holds it.
fn place_of_run(store: &Store, run_id: &str) -> Result<Option<String>, String> {
    let rows = rows(
        store,
        r#"select "place" from "stage_starts" where "run_id" = ?"#,
        &[text(run_id)],
    )?;
    Ok(rows.first().and_then(|row| field(row, "place")))
}

/// The place of the row of the id `id` in the table `table`, `questions` or
/// `moves`, where the store holds one.
fn place_of(store: &Store, table: &str, id: &str) -> Result<Option<String>, String> {
    let rows = rows(
        store,
        &format!(r#"select "place" from "{table}" where "id" = ?"#),
        &[text(id)],
    )?;
    Ok(rows.first().and_then(|row| field(row, "place")))
}

/// A move as its row in `moves` holds it, with its answer once it has one.
fn move_of(row: &Map<String, Value>) -> Result<MoveFacts, String> {
    let done = row.get("answer_done").and_then(|done| {
        done.as_bool()
            .or_else(|| done.as_i64().map(|done| done != 0))
    });
    let answer = match (done, field(row, "answer_at")) {
        (Some(done), Some(at)) => Some(MoveAnswerFacts {
            done,
            words: field(row, "answer_words"),
            host: field(row, "answer_host"),
            at,
        }),
        _ => None,
    };
    Ok(MoveFacts {
        id: needed(row, "id")?,
        place: needed(row, "place")?,
        question: needed(row, "question")?,
        r#move: needed(row, "move")?,
        words: field(row, "words"),
        by: needed(row, "by")?,
        made_at: needed(row, "made_at")?,
        answer,
    })
}

/// The stages of the place `place` with their runs, in order of their
/// names, each run with its ends, in order of their numbers.
fn stages_of(store: &Store, place: &[SqlValue]) -> Result<Vec<StageFacts>, String> {
    // Every end of the place's runs in one query, by its run's id.
    let mut ends: BTreeMap<String, Vec<RunEndFacts>> = BTreeMap::new();
    for end in rows(
        store,
        r#"select "stage_ends".* from "stage_ends" join "stage_starts" on "stage_starts"."run_id" = "stage_ends"."run_id" where "stage_starts"."place" = ? order by "stage_ends"."run_id", "stage_ends"."end""#,
        place,
    )? {
        ends.entry(needed(&end, "run_id")?)
            .or_default()
            .push(RunEndFacts {
                end: whole(&end, "end").unwrap_or_default(),
                outcome: needed(&end, "outcome")?,
                ended_at: needed(&end, "ended_at")?,
            });
    }
    let mut stages: Vec<StageFacts> = vec![];
    for row in rows(
        store,
        r#"select * from "stage_starts" where "place" = ? order by "stage", "run""#,
        place,
    )? {
        let run_id = needed(&row, "run_id")?;
        let ends = ends.remove(&run_id).unwrap_or_default();
        let run = RunFacts {
            run_id,
            run: whole(&row, "run").unwrap_or_default(),
            started_at: needed(&row, "started_at")?,
            ends,
        };
        let name = needed(&row, "stage")?;
        match stages.last_mut() {
            Some(stage) if stage.name == name => stage.runs.push(run),
            _ => stages.push(StageFacts {
                name,
                runs: vec![run],
            }),
        }
    }
    Ok(stages)
}

/// Each place the store's tables hold, or the place of the id `id` alone,
/// in order of its id, with its launch and its end, its stages' runs and
/// their ends, its questions in order of their keys, and its moves in
/// order of their ids.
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
            launched_at: needed(&row, "launched_at")?,
        };
        let lease = match (field(&row, "lease_launch"), whole(&row, "lease_number")) {
            (Some(launch), Some(number)) => Some(LeaseFacts { launch, number }),
            _ => None,
        };
        let ended = match field(&row, "ended_outcome") {
            Some(outcome) => Some(EndedFacts {
                outcome,
                commit: field(&row, "ended_commit"),
                ended_at: needed(&row, "ended_at")?,
            }),
            None => None,
        };
        let stages = stages_of(store, &place)?;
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
            let hold = match (field(question, "hold_words"), field(question, "hold_at")) {
                (Some(words), Some(at)) => Some(HoldFacts {
                    words,
                    by: field(question, "hold_by"),
                    at,
                    ended: field(question, "hold_ended_at"),
                }),
                _ => None,
            };
            let moves = needed(question, "moves")?;
            let moves = serde_json::from_str(&moves).map_err(|error| {
                format!("flume's store holds a question whose moves, {moves}, are no list: {error}")
            })?;
            Ok(QuestionFacts {
                key: needed(question, "question")?,
                id: needed(question, "id")?,
                stage: field(question, "stage"),
                words: field(question, "words"),
                addressee: field(question, "addressee"),
                asked_at: needed(question, "asked_at")?,
                moves,
                hold,
                answer,
            })
        })
        .collect::<Result<_, String>>()?;
        let moves = rows(
            store,
            r#"select * from "moves" where "place" = ? order by "id""#,
            &place,
        )?
        .iter()
        .map(move_of)
        .collect::<Result<_, String>>()?;
        places.push(PlaceFacts {
            id,
            lease,
            launch,
            ended,
            stages,
            questions,
            moves,
        });
    }
    Ok(places)
}
