//! The one meaning of each event of a place, by its name: the steps
//! ([`Op`]) it takes on the place's state, read from the event's own facts
//! through the types weir's generator writes. The fold takes the steps on
//! a place's state, and the store's materializers take the same steps on
//! its tables (`each-place-is-a-state-machine-built-from-its-events`).

use crate::{to_json, Event, Op, Part, Seconds, StageState};
use serde::Serialize;
use serde_json::{json, Map, Value};

/// The steps that `event`, at `at`, takes on its place's state, beside
/// opening and closing a side effect and keeping a request by its id,
/// which the fold and the materializers take for every event alike. A
/// launch's request makes the place, as [`crate::HeldState::launched`]
/// and the materializers each do, and takes no step here.
pub fn meaning(event: &Event, at: Seconds) -> Vec<Op> {
    use Event as E;
    match event {
        E::PlaceMade(_) => vec![place("phase", "live")],
        E::ReadinessRan(e) => {
            let mut ops = vec![place("readiness", &e.readiness)];
            if let (Some(index), Some(state)) = (e.index, &e.state) {
                ops.extend(stage_state(index, state));
            }
            ops
        }
        E::PlaceGone(e) => {
            let mut gone = Map::new();
            gone.insert("over".into(), over(&e.over, e.commit.as_ref()));
            if let Some(gone_at) = &e.gone_at {
                gone.insert("at".into(), to_json(gone_at));
            }
            vec![place("phase", json!({ "gone": gone }))]
        }
        E::WorkOver(e) => vec![place(
            "phase",
            json!({ "over": { "over": over(&e.over, e.commit.as_ref()), "kept": null } }),
        )],
        E::PlaceKept(e) => vec![Op::set(
            Part::Place("phase"),
            &["over", "kept"],
            held_form("v1.PlaceKept", "kept", &e.kept),
        )],
        // A tidy that kept the place keeps it as `PlaceKept` does; one that
        // removed it leaves its phase to the facts its conclusion commits.
        E::TidyEnded(e) => match &e.kept {
            Some(kept) => vec![Op::set(
                Part::Place("phase"),
                &["over", "kept"],
                held_form("v1.TidyEnded", "kept", kept),
            )],
            None => vec![],
        },
        E::PlaceTidied(e) => {
            let mut ops = vec![place(
                "phase",
                json!({ "tidied": {
                    "over": over(&e.over, e.commit.as_ref()),
                    "at": e.tidied_at,
                    "pending_for": e.pending_for,
                } }),
            )];
            for index in &e.stopped {
                ops.push(start(*index, &["live"], false));
            }
            ops
        }
        E::TidiedPending(e) => vec![Op::set(
            Part::Place("phase"),
            &["tidied", "pending_for"],
            &e.pending_for,
        )],
        E::BranchOpened(e) => vec![
            Op::set(Part::Record, &["base_revision"], &e.revision),
            place("phase", "live"),
        ],
        E::CheckoutsMoved(e) => e.moves.iter().flat_map(checkout_moved).collect(),
        E::EffectBegun(e) => effect_begun(e),
        E::StartRefused(e) => {
            let mut ops = stage_state(e.index, "refused");
            ops.push(on_stage(e.index, &["refused_part"], &e.part));
            ops.push(on_stage(e.index, &["refused_setting"], &e.setting));
            ops.push(on_stage(e.index, &["room"], Value::Null));
            if e.current {
                ops.push(place("current", e.index));
            }
            ops
        }
        E::RoomAwaited(e) => {
            let mut ops = stage_state(e.index, "waiting_for_room");
            ops.push(on_stage(e.index, &["room"], &e.room));
            ops.push(place("current", e.index));
            ops
        }
        E::RoomRead(e) => vec![
            on_stage(e.index, &["room", "live"], &e.live),
            on_stage(e.index, &["room", "live_unread"], &e.live_unread),
        ],
        E::RoomCarryCleared(e) => vec![on_stage(e.index, &["room", "carry"], Value::Null)],
        E::StageRequeued(e) => requeued(e.index, &e.room),
        E::AccountMoved(e) => requeued(e.index, &e.room),
        E::AgentStarted(e) => {
            let mut ops = vec![start(e.index, &["opening"], Value::Null)];
            if let Some(own) = &e.own {
                ops.push(start(e.index, &["own"], own));
            }
            // The digests of the environment the start's run resolved, which
            // the start check compares with the agent's own.
            if !e.env.is_empty() {
                ops.push(start(e.index, &["start_record", "env"], &e.env));
            }
            if e.opened {
                if let Some(carried) = e.carried {
                    ops.push(start(e.index, &["prompt", "carried"], carried));
                }
                ops.push(start(e.index, &["printed"], &e.printed));
            }
            ops
        }
        E::AgentNotOpened(e) => {
            let mut ops = stage_state(e.index, "never_begun");
            ops.push(start(e.index, &["live"], false));
            ops.push(start(e.index, &["opening"], Value::Null));
            ops.push(Op::push(Part::Place("failures"), &[], &e.failure));
            ops
        }
        E::AgentGone(e) => vec![start(e.index, &["live"], false)],
        E::AgentDialog(e) => vec![start(e.index, &["dialog"], &e.dialog)],
        E::AgentReady(e) => {
            let mut ops = vec![start(e.index, &["dialog"], Value::Null)];
            ops.extend(stage_state(e.index, "started"));
            ops.push(on_stage(e.index, &["end"], Value::Null));
            ops
        }
        E::PromptReceived(e) => {
            let mut ops = received(e.index, &e.record, at);
            ops.extend(stage_state(e.index, "begun"));
            ops.push(on_stage(e.index, &["end"], Value::Null));
            ops
        }
        E::PromptSent(e) => vec![Op::push(
            Part::Stage(index_of(e.index)),
            &["start", "prompt", "sendings"],
            at,
        )],
        E::TrustAnswered(e) => vec![start(e.index, &["trusted"], at)],
        E::AgentAsking(e) => vec![start(e.index, &["asking_since"], &e.since)],
        // A new head reads the agent's quiet again from then.
        E::HeadMoved(e) => vec![
            start(e.index, &["last_head"], &e.head),
            start(e.index, &["last_head_move"], &e.moved_at),
            start(e.index, &["first_quiet"], Value::Null),
        ],
        E::AgentQuiet(e) => vec![start(e.index, &["first_quiet"], &e.since)],
        E::AgentPastLimit(e) => vec![start(e.index, &["past_limit"], e.past)],
        E::StageStuck(e) => stage_state(e.index, if e.stuck { "stuck" } else { "begun" }),
        E::AgentLost(e) => {
            let mut ops = vec![start(e.index, &["live"], e.live)];
            ops.extend(stage_state(e.index, "lost"));
            ops.push(on_stage(e.index, &["end"], &e.end));
            ops
        }
        E::AgentNeverBegun(e) => {
            let mut ops = vec![];
            if e.stopped {
                ops.push(start(e.index, &["live"], false));
            }
            ops.push(start(e.index, &["dialog"], Value::Null));
            ops.extend(stage_state(e.index, "never_begun"));
            ops.push(on_stage(e.index, &["end"], &e.end));
            ops
        }
        E::StageEndRead(e) => vec![on_stage(e.index, &["end"], &e.end)],
        E::StageEnded(e) => {
            let mut ops = stopped_start(e.index);
            ops.extend(stage_state(e.index, &e.state));
            if to_json(&e.state) == json!("repeating") {
                ops.push(on_stage(e.index, &["end"], Value::Null));
            } else {
                ops.push(on_stage(e.index, &["end"], &e.end));
            }
            if e.counts_cleared {
                ops.push(on_stage(e.index, &["counts"], Value::Null));
            }
            ops
        }
        // The close is the effect's outcome alone: its conclusion ends its
        // start with the facts of the request it served.
        E::AgentClosed(_) => vec![],
        E::StageStopped(e) => {
            let mut ops = stage_state(e.index, "stopped");
            ops.push(on_stage(e.index, &["room"], Value::Null));
            ops
        }
        E::StageOnHold(e) => stage_state(e.index, "on_hold"),
        E::StagesUnreached(e) => {
            let mut ops = unreached(&e.indices);
            if e.submission {
                ops.push(submission(&["due"], false));
                ops.push(Op::SubmissionWaiting { waiting: None });
                ops.push(submission(&["landing_refused"], false));
            }
            ops
        }
        E::SentBack(e) => {
            let mut ops = vec![
                Op::add(Part::Place("submission"), &["send_backs"], 1),
                Op::SubmissionWaiting { waiting: None },
                submission(&["due"], false),
                submission(
                    &["back"],
                    json!({ "index": e.index, "words": e.words.to_string() }),
                ),
                on_stage(e.index, &["counts"], Value::Null),
            ];
            ops.extend(unreached(&e.indices));
            ops
        }
        E::FailureRead(e) => vec![Op::push(Part::Place("failures"), &[], &e.words)],
        E::CluesShown(e) => vec![place("shown", &e.key)],
        E::HoldAsked(e) => {
            let on = to_json(&e.on);
            let mut hold = Map::new();
            hold.insert("on".into(), on.clone());
            if let Some(stage) = &e.stage {
                hold.insert("stage".into(), to_json(stage));
            }
            if let Some(words) = &e.words {
                hold.insert("words".into(), to_json(words));
            }
            hold.insert("since".into(), json!(at));
            if let Some(bound) = &e.bound {
                hold.insert("bound".into(), to_json(bound));
            }
            let mut ops = vec![];
            if on == json!("waiting") {
                ops.push(Op::drop(
                    Part::Place("holds"),
                    &[],
                    &[(&["on"], json!("waiting"))],
                ));
                if let Some(waiting) = &e.waiting {
                    ops.push(place("waiting", waiting));
                }
            }
            ops.push(Op::push(Part::Place("holds"), &[], Value::Object(hold)));
            for index in &e.held {
                ops.extend(stage_state(*index, "on_hold"));
                ops.push(on_stage(*index, &["room"], Value::Null));
            }
            ops
        }
        E::HoldLifted(e) => {
            let on = to_json(&e.on);
            let stage = e.stage.as_ref().map(to_json);
            let mut matching: Vec<(&[&str], Value)> = vec![(&["on"], on)];
            if let Some(stage) = stage {
                matching.push((&["stage"], stage));
            }
            vec![Op::drop(Part::Place("holds"), &[], &matching)]
        }
        E::PriorityAsked(e) => vec![place("priority", e.given)],
        E::RetryAsked(e) => asked(
            "retry",
            &e.request,
            to_json(&e.stage),
            to_json(&e.words),
            &e.by,
            &e.key,
            at,
        ),
        E::MessageAsked(e) => asked(
            "message",
            &e.request,
            Value::Null,
            to_json(&e.words),
            &e.by,
            &e.key,
            at,
        ),
        E::AnswerTaken(e) => vec![
            Op::set(Part::End(e.key.to_string()), &["answer"], &e.answer),
            Op::set(Part::End(e.key.to_string()), &["claim"], Value::Null),
        ],
        E::AnswerClaimed(e) => vec![Op::set(Part::End(e.key.to_string()), &["claim"], &e.claim)],
        E::AnswerClaimLet(e) => vec![Op::set(
            Part::End(e.key.to_string()),
            &["claim"],
            Value::Null,
        )],
        E::AgentAnswered(e) => {
            let mut ops = vec![Op::add(
                Part::Stage(index_of(e.index)),
                &["start", "answered"],
                1,
            )];
            if e.kept_open {
                ops.push(start(e.index, &["live"], true));
                ops.push(start(e.index, &["first_quiet"], Value::Null));
                ops.push(start(e.index, &["past_limit"], false));
                ops.extend(stage_state(e.index, "begun"));
                ops.push(on_stage(e.index, &["end"], Value::Null));
            }
            ops
        }
        E::AnswerGiven(e) => match &e.id {
            Some(id) => vec![Op::push(
                Part::Place("chart"),
                &["answers"],
                json!({
                    "id": id,
                    "region": e.question,
                    "answer": e.words,
                    "by": e.by,
                    "at": at,
                }),
            )],
            None => vec![],
        },
        E::MessageOffered(e) => vec![Op::push(
            Part::Stage(index_of(e.index)),
            &["start", "messages"],
            &e.message,
        )],
        E::MessageTakenBack(e) => vec![Op::drop(
            Part::Stage(index_of(e.index)),
            &["start", "messages"],
            &[
                (&["words"], to_json(&e.words)),
                (&["at"], to_json(&e.offered_at)),
            ],
        )],
        E::MessageUntaken(e) => vec![message_taken(e.index, &e.words, &e.offered_at, Value::Null)],
        E::MessageTaken(e) => vec![message_taken(
            e.index,
            &e.words,
            &e.offered_at,
            to_json(&e.taken_at),
        )],
        E::HandingMarked(e) => vec![start(e.index, &["handing"], &e.until)],
        E::NeedsSaid(e) => {
            let mut ops = vec![];
            if let Some(record) = &e.record {
                ops.extend(received(e.index, record, at));
            }
            ops.extend(stage_state(e.index, "ended_short"));
            let mut end = Map::new();
            for field in ["head", "report", "last_words", "screen"] {
                end.insert(field.into(), Value::Null);
            }
            end.insert("words".into(), to_json(&e.words));
            end.insert("needs".into(), to_json(&e.needs));
            end.insert("commits".into(), json!([]));
            end.insert("made".into(), to_json(&e.made));
            if let Some(addressee) = &e.addressee {
                end.insert("addressee".into(), to_json(addressee));
            }
            if let Some(group) = &e.group {
                end.insert("group".into(), to_json(group));
            }
            if let Some(open_until) = &e.open_until {
                end.insert("open_until".into(), to_json(open_until));
            }
            ops.push(on_stage(e.index, &["end"], Value::Object(end)));
            ops
        }
        E::PlaceStalled(e) => {
            let mut ops: Vec<Op> = end(held_form("v1.PlaceStalled", "end", &e.end))
                .into_iter()
                .map(|op| match op {
                    Op::End { end } => Op::EndNew { end },
                    other => other,
                })
                .collect();
            ops.push(Op::set(Part::Place("waiting"), &["stalled"], true));
            if e.lapsed {
                ops.push(Op::set_where(
                    Part::Place("holds"),
                    &[],
                    &[(&["on"], json!("waiting"))],
                    &["lapsed"],
                    at,
                ));
            }
            ops
        }
        E::SubmissionUnread(e) => vec![submission(&["unread"], &e.words)],
        E::SubmissionRead(e) => vec![
            submission(&["unread"], Value::Null),
            submission(&["passed_over"], &e.passed_over),
        ],
        E::LandingRefused(e) => vec![
            Op::SubmissionWaiting {
                waiting: Some(words(&e.waiting)),
            },
            submission(&["landing_refused"], true),
            submission(&["decided"], Value::Null),
        ],
        E::LandingRetaken(_) => vec![
            submission(&["landing_refused"], false),
            Op::SubmissionWaiting { waiting: None },
        ],
        E::SubmissionTaken(e) => vec![submission(&["id"], &e.id)],
        E::Submitted(e) => {
            let mut ops = vec![
                submission(&["submitting"], false),
                Op::add(Part::Place("submission"), &["submits"], 1),
            ];
            if let Some(refused) = &e.refused {
                ops.push(submission(&["landing_refused"], false));
                ops.push(submission(
                    &["verdict"],
                    json!({ "refused": { "reason": refused } }),
                ));
                ops.push(Op::SubmissionWaiting {
                    waiting: e.waiting.as_ref().map(words),
                });
            }
            ops.push(submission(&["id"], &e.id));
            ops.push(submission(&["request"], &e.submission_request));
            // The outcome decided at once, which the submit's conclusion,
            // or a settle after a restart, acts on.
            let mut decided = Map::new();
            if let Some(verdict) = &e.decided {
                decided.insert(
                    "verdict".into(),
                    held_form("v1.Submitted", "decided", verdict),
                );
            }
            if let Some(onto) = &e.onto {
                decided.insert("onto".into(), to_json(onto));
            }
            if let Some(held) = &e.held {
                decided.insert("held".into(), to_json(held));
            }
            if !decided.is_empty() {
                if let Some(confirm) = &e.confirm {
                    decided.insert("confirm".into(), to_json(confirm));
                }
            }
            ops.push(submission(
                &["decided"],
                if decided.is_empty() {
                    Value::Null
                } else {
                    Value::Object(decided)
                },
            ));
            if let Some(before) = &e.before {
                ops.push(submission(&["before"], before));
            }
            ops
        }
        E::SubmissionDecided(e) => {
            let mut ops = vec![
                submission(&["landing_refused"], false),
                submission(&["decided"], Value::Null),
                submission(
                    &["verdict"],
                    held_form("v1.SubmissionDecided", "verdict", &e.verdict),
                ),
                Op::SubmissionWaiting {
                    waiting: e.waiting.as_ref().map(words),
                },
            ];
            if matches!(e.verdict.is, flume_events::v1::VerdictIs::Landed) {
                ops.push(submission(&["due"], false));
            }
            ops
        }
        E::SubmissionDue(e) => vec![submission(&["due"], e.due)],
        E::SubmissionWaits(e) => vec![Op::SubmissionWaiting {
            waiting: e.waiting.as_ref().map(words),
        }],
        E::ForecastRead(e) => vec![place(
            "forecast",
            held_form("v1.ForecastRead", "forecast", &e.forecast),
        )],
        E::FixRefused(e) => vec![
            fix(e.number, &["ended"], "refused"),
            fix(e.number, &["reason"], &e.reason),
            Op::SubmissionWaiting {
                waiting: Some(words(&e.waiting)),
            },
        ],
        E::FixEnded(e) => {
            let mut ops = vec![fix(e.number, &["ended"], &e.ended)];
            if let Some(commit) = &e.commit {
                ops.push(fix(e.number, &["commit"], commit));
            }
            if let Some(waiting) = &e.waiting {
                ops.push(Op::SubmissionWaiting {
                    waiting: Some(words(waiting)),
                });
            }
            ops
        }
        E::HibernationStopped(e) => {
            let mut ops = if e.stage_stopped {
                stage_state(e.index, "stopped")
            } else {
                vec![on_stage(e.index, &["end", "closed", "by"], "stopped")]
            };
            ops.push(start(e.index, &["hibernated"], Value::Null));
            ops
        }
        E::AgentHibernating(e) => {
            let mut ops = vec![start(e.index, &["hibernated"], &e.hibernation)];
            if let Some(closed) = &e.closed {
                ops.push(on_stage(e.index, &["end", "closed"], closed));
            }
            ops
        }
        E::HibernationRefused(e) => {
            let mut ops = vec![start(e.index, &["hibernated"], Value::Null)];
            if e.closed_cleared {
                ops.push(on_stage(e.index, &["end", "closed"], Value::Null));
            }
            ops
        }
        E::AgentHibernated(e) => {
            let mut ops = stopped_start(e.index);
            ops.push(start(e.index, &["handing"], Value::Null));
            if e.ended_short {
                if let Some(ended_at) = &e.ended_at {
                    ops.push(on_stage(e.index, &["end", "closed", "ended_at"], ended_at));
                }
            } else {
                ops.extend(stage_state(e.index, "hibernating"));
                ops.push(on_stage(e.index, &["end"], Value::Null));
            }
            ops
        }
        E::SessionLetGo(e) => vec![on_stage(e.index, &["end", "closed"], &e.closed)],
        E::SessionEnded(e) => {
            let mut ops = vec![on_stage(e.index, &["end", "closed", "ended_at"], at)];
            ops.extend(stopped_start(e.index));
            if let Some(hibernation) = &e.hibernation {
                ops.push(start(e.index, &["hibernated"], hibernation));
            }
            ops
        }
        E::SessionLeftInPane(e) => {
            vec![on_stage(e.index, &["end", "closed", "left_in_pane"], true)]
        }
        E::StartUncarried(e) => vec![Op::push(
            Part::Place("uncarried"),
            &[],
            json!({ "stage": e.stage, "start": e.start, "at": at, "words": e.words }),
        )],
        E::StartUnsettled(e) => {
            let mut unsettled = json!({ "stage": e.stage, "start": e.start, "at": at });
            if let (Value::Object(into), Value::Object(from)) =
                (&mut unsettled, to_json(&e.unsettled))
            {
                into.extend(from);
            }
            vec![Op::push(Part::Place("unsettled"), &[], unsettled)]
        }
        E::RoleUnwoken(e) => vec![place("unwoken", &e.unwoken)],
        E::ChartTicked(e) => chart_ticked(e),
        E::ChartWordsRead(e) => vec![Op::set(Part::Place("chart"), &["words"], &e.words)],
        E::EndRecorded(e) => end(held_form("v1.EndRecorded", "end", &e.end)),
        E::TraceEnded(_) => vec![Op::set(Part::Place("trace"), &["ended"], at)],
        E::WaitingRead(e) => {
            let mut ops = vec![place("waiting", &e.waiting)];
            if e.moved {
                ops.push(Op::drop(
                    Part::Place("holds"),
                    &[],
                    &[(&["on"], json!("waiting"))],
                ));
            }
            ops
        }
        E::WaitOpened(e) => {
            let mut wait = json!({
                "span": e.span,
                "on": e.on,
                "move": e.move_,
                "since": e.since,
            });
            if let Value::Object(wait) = &mut wait {
                if let Some(stage) = &e.stage {
                    wait.insert("stage".into(), to_json(stage));
                }
                if e.held {
                    wait.insert("held".into(), json!(true));
                }
                if e.stalled {
                    wait.insert("stalled".into(), json!(true));
                }
            }
            vec![Op::push(Part::Place("waits"), &[], wait)]
        }
        E::WaitEnded(e) => vec![Op::drop(
            Part::Place("waits"),
            &[],
            &[(&["span"], to_json(&e.span))],
        )],
        E::WaitMarked(e) => vec![
            Op::set_where(
                Part::Place("waits"),
                &[],
                &[(&["span"], to_json(&e.span))],
                &["held"],
                e.held,
            ),
            Op::set_where(
                Part::Place("waits"),
                &[],
                &[(&["span"], to_json(&e.span))],
                &["stalled"],
                e.stalled,
            ),
        ],
        _ => vec![],
    }
}

/// Words as an event's field writes them.
fn words(words: &impl Serialize) -> String {
    match to_json(words) {
        Value::String(words) => words,
        other => other.to_string(),
    }
}

/// A stage's index as the place's state counts it.
fn index_of(index: i64) -> usize {
    usize::try_from(index).unwrap_or(usize::MAX)
}

/// The step setting the place's field `field` whole.
fn place(field: &'static str, value: impl Serialize) -> Op {
    Op::set(Part::Place(field), &[], value)
}

/// The step setting `path` of the stage at `index`.
fn on_stage(index: i64, path: &[&str], value: impl Serialize) -> Op {
    Op::set(Part::Stage(index_of(index)), path, value)
}

/// The step setting `path` of the start of the stage at `index`.
fn start(index: i64, path: &[&str], value: impl Serialize) -> Op {
    let path: Vec<&str> = std::iter::once("start")
        .chain(path.iter().copied())
        .collect();
    Op::set(Part::Stage(index_of(index)), &path, value)
}

/// The step setting `path` of the place's submission.
fn submission(path: &[&str], value: impl Serialize) -> Op {
    Op::set(Part::Place("submission"), path, value)
}

/// The steps of one checkout's move, by its folder: moved, its revision,
/// where its base was read and when, its last move not made cleared; or
/// kept where it stands, with why.
fn checkout_moved(moved: &flume_events::v1::CheckoutMove) -> Vec<Op> {
    let at = |field: &[&str], value: Value| {
        Op::set_where(
            Part::Record,
            &["checkouts"],
            &[(&["folder"], json!(moved.folder))],
            field,
            value,
        )
    };
    match &moved.unmoved {
        Some(unmoved) => vec![at(&["unmoved"], json!(unmoved))],
        None => vec![
            at(&["revision"], json!(moved.revision)),
            at(&["base_from"], json!(moved.base_from)),
            at(&["moved_at"], json!(moved.moved_at)),
            at(&["unmoved"], Value::Null),
        ],
    }
}

/// The step setting `field` of the base place's fix `number`.
fn fix(number: i64, field: &[&str], value: impl Serialize) -> Op {
    Op::set_where(
        Part::Place("fixes"),
        &[],
        &[(&["number"], json!(number))],
        field,
        value,
    )
}

/// The step recording the end `end` by its key, where it reads as one.
/// The field `key` of the event `event`, as version 1 writes it, in the
/// form flume's types read ([`crate::forms`]).
fn held_form(event: &str, key: &str, value: impl Serialize) -> Value {
    crate::forms::to_held(event, key, value)
}

fn end(end: impl Serialize) -> Vec<Op> {
    serde_json::from_value(to_json(end))
        .map(|end| vec![Op::End { end: Box::new(end) }])
        .unwrap_or_default()
}

/// The steps standing the stage at `index` in `state`, where it reads as
/// a stage's state.
fn stage_state(index: i64, state: impl Serialize) -> Vec<Op> {
    serde_json::from_value::<StageState>(to_json(state))
        .map(|state| {
            vec![Op::StageState {
                index: index_of(index),
                state,
            }]
        })
        .unwrap_or_default()
}

/// The steps of a start whose agent no longer runs: not live, no longer
/// quiet, and past no limit.
fn stopped_start(index: i64) -> Vec<Op> {
    vec![
        start(index, &["live"], false),
        start(index, &["first_quiet"], Value::Null),
        start(index, &["past_limit"], false),
    ]
}

/// The steps of a start's agent that took its prompt at `at`, its record
/// `record`.
fn received(index: i64, record: &impl Serialize, at: Seconds) -> Vec<Op> {
    vec![
        start(index, &["prompt", "received_at"], at),
        start(index, &["record"], record),
        start(index, &["begun_at"], at),
        start(index, &["dialog"], Value::Null),
    ]
}

/// The steps of a stage whose start's agent no longer runs and that waits
/// for room to start again as `room` says.
fn requeued(index: i64, room: &impl Serialize) -> Vec<Op> {
    let mut ops = stopped_start(index);
    ops.extend(stage_state(index, "waiting_for_room"));
    ops.push(on_stage(index, &["end"], Value::Null));
    ops.push(on_stage(index, &["room"], room));
    ops
}

/// The steps of the stages at `indices` not reached again.
fn unreached(indices: &[i64]) -> Vec<Op> {
    let mut ops = vec![];
    for index in indices {
        ops.extend(stage_state(*index, "not_reached"));
    }
    ops
}

/// The step setting when a start's message, by its words and when it
/// was offered, was taken.
fn message_taken(
    index: i64,
    words: &impl Serialize,
    offered_at: &impl Serialize,
    taken_at: Value,
) -> Op {
    Op::set_where(
        Part::Stage(index_of(index)),
        &["start", "messages"],
        &[(&["words"], to_json(words)), (&["at"], to_json(offered_at))],
        &["taken_at"],
        taken_at,
    )
}

/// Why a place's work is over as its phase writes it: landed with its
/// commit, dropped or done.
fn over(over: &impl Serialize, commit: Option<&impl Serialize>) -> Value {
    match (to_json(over).as_str(), commit) {
        (Some("landed"), Some(commit)) => json!({ "landed": { "commit": to_json(commit) } }),
        (Some(word), _) => json!(word),
        (None, _) => Value::Null,
    }
}

/// The steps of a side effect begun: a start's stage starting with its
/// start whole, a submit's submission sent, and a fix's launch its fix
/// planned.
fn effect_begun(e: &flume_events::v1::EffectBegun) -> Vec<Op> {
    let effect = to_json(&e.effect);
    match effect.get("act").and_then(Value::as_str) {
        Some("start") => {
            let index = effect.get("index").and_then(Value::as_i64).unwrap_or(0);
            let mut ops = stage_state(index, "starting");
            if let Some(starts) = e.starts {
                ops.push(on_stage(index, &["starts"], starts));
            }
            for field in ["refused_part", "refused_setting", "room", "end"] {
                ops.push(on_stage(index, &[field], Value::Null));
            }
            ops.push(on_stage(index, &["start"], &e.start));
            for moved in &e.moves {
                ops.push(Op::push(Part::Place("moves"), &[], moved));
            }
            if let Some(terminal) = &e.terminal {
                ops.push(Op::push(Part::Place("terminals"), &[], terminal));
            }
            if let Some(counts) = &e.counts {
                ops.push(on_stage(index, &["counts"], counts));
            }
            ops.push(place("current", index));
            // A start begun serves the send-back that waited on it.
            ops.push(submission(&["back"], Value::Null));
            ops
        }
        Some("submit") => {
            let mut ops = vec![
                submission(&["due"], false),
                submission(&["submitting"], true),
            ];
            if let Some(before) = &e.before {
                ops.push(submission(&["before"], before));
                ops.push(submission(&["id"], Value::Null));
            }
            ops.push(submission(&["request"], Value::Null));
            ops.push(submission(&["verdict"], Value::Null));
            ops.push(submission(&["decided"], Value::Null));
            ops.push(Op::SubmissionWaiting { waiting: None });
            ops.push(submission(&["landing_refused"], false));
            ops
        }
        Some("launch-fix") => match &e.fix {
            Some(fix) => vec![
                Op::push(
                    Part::Place("fixes"),
                    &[],
                    held_form("v1.EffectBegun", "fix", fix),
                ),
                Op::SubmissionWaiting { waiting: None },
            ],
            None => vec![],
        },
        _ => vec![],
    }
}

/// The steps of a statechart's tick.
fn chart_ticked(e: &flume_events::v1::ChartTicked) -> Vec<Op> {
    let chart = |path: &[&str], value: Value| Op::set(Part::Place("chart"), path, value);
    let mut ops = vec![
        chart(&["state"], to_json(&e.state)),
        chart(&["decisions"], to_json(&e.decisions)),
        chart(&["over"], json!(e.over)),
    ];
    if e.due {
        ops.push(submission(&["due"], true));
        ops.push(Op::SubmissionWaiting { waiting: None });
    }
    if e.done {
        ops.push(place(
            "phase",
            json!({ "over": { "over": "done", "kept": null } }),
        ));
    }
    if let Some(waiting) = &e.waiting {
        ops.push(Op::SubmissionWaiting {
            waiting: Some(words(waiting)),
        });
    }
    for sent in &e.sent_back {
        let path = sent.path.to_string();
        ops.push(Op::add(
            Part::Place("chart"),
            &["stages", &path, "send_backs"],
            1,
        ));
        if let Some(words) = &sent.words {
            ops.push(chart(&["words"], to_json(words)));
        }
    }
    for entered in &e.entered {
        let path = entered.path.to_string();
        ops.push(chart(&["stages", &path, "entry"], json!(entered.entry)));
        if entered.words_taken {
            ops.push(chart(&["words"], Value::Null));
        }
    }
    for failure in &e.failures {
        ops.push(Op::push(Part::Place("failures"), &[], failure));
    }
    for stage in &e.stages {
        if let Ok(stage) = serde_json::from_value(to_json(stage)) {
            ops.push(Op::NewStage {
                stage: Box::new(stage),
            });
        }
    }
    ops
}

/// A retry or a message asked, as the place's state holds it: the last
/// asked of its act and stage, in the place of any asked before.
fn asked(
    act: &str,
    request: impl Serialize,
    stage: Value,
    words: Value,
    by: &Option<String>,
    key: &Option<String>,
    at: Seconds,
) -> Vec<Op> {
    let mut held = Map::new();
    held.insert("request".into(), to_json(request));
    held.insert("act".into(), json!(act));
    held.insert("stage".into(), stage.clone());
    if !words.is_null() {
        held.insert("words".into(), words);
    }
    if let Some(by) = by {
        held.insert("by".into(), json!(by));
    }
    if let Some(key) = key {
        held.insert("key".into(), json!(key));
    }
    held.insert("at".into(), json!(at));
    vec![
        Op::drop(
            Part::Place("asked"),
            &[],
            &[(&["act"], json!(act)), (&["stage"], stage)],
        ),
        Op::push(Part::Place("asked"), &[], Value::Object(held)),
    ]
}
