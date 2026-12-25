//! What a place waits on its caller for, recorded in flume and never in
//! a caller's memory: the move a waiting place waits on and since when, read by the settle
//! from the held state alone; and a place waiting past its bound read stalled, which each recipient is delivered once
//! (a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes).
//! A stage waiting for room waits on the host, never on its caller.

use super::role_waking::answerer_behind;
use super::settling::{deliver_fix, fix_begun};
use super::stage_runs::east_and_west;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Act, Answer, Collected, Retry, Waits};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "caller waits: a stage its kind has wait starts nothing at the delivery before it, waits on a retry of it for kind_waits since that delivery, stalls after five minutes, and the retry starts it",
            cites: &["130", "8", "49", "43"],
            run: a_stage_its_kind_has_wait_waits_on_its_caller,
        },
        Scenario {
            name: "caller waits: a fix of its base's failed checks, launched on the base with the failure's words as its brief, is cut from the base's current revision, and its code delivers, is submitted and lands",
            cites: &["S64", "7", "22", "111", "131"],
            run: s64_a_fix_of_its_bases_failed_checks,
        },
        Scenario {
            name: "caller waits: a lost stage waits on a retry since that reading, and five minutes on it is stalled",
            cites: &["130", "45", "43"],
            run: a_lost_stage_waits_on_its_caller,
        },
        Scenario {
            name: "caller waits: a construct ended short needing an answer under a watch is stalled at five minutes, each recipient handed that once by notice and the stall pending for each until it confirms it",
            cites: &["130", "43", "42", "122"],
            run: stalled_after_five_minutes,
        },
        Scenario {
            name: "caller waits: a launch's bound of thirty minutes leaves its place unstalled at five, and stalled at thirty",
            cites: &["130", "7"],
            run: the_launchs_bound,
        },
        Scenario {
            name: "caller waits: a place launched from the pane ops stalls in east, behind which acme declares east/operator with a run, and its stall is handed once to ops by notice and stands pending for ops and east/operator, whose run the settle wakes and whose inbox gives the stall with the stop-short's words and key",
            cites: &["193", "130", "43", "132", "S94"],
            run: the_stall_reaches_the_answerer,
        },
        Scenario {
            name: "caller waits: a construct in east whose recipient is east/planner, stopped short naming ops and not answered for five minutes, stalls to east/planner, east/ops and east/operator, once each",
            cites: &["130", "41", "43", "193"],
            run: the_role_a_question_named,
        },
        Scenario {
            name: "caller waits: the same construct stopped short naming west/design stalls to east/planner, west/design and east/operator, the answerer behind its own stream, once each, and not to west/operator",
            cites: &["130", "41", "143", "193", "S98"],
            run: another_streams_role_named,
        },
        Scenario {
            name: "caller waits: a place whose one recipient is its stream's answerer stalls to the answerer once, its question carried in the answerer's run's first prompt and its stall at the run's wait",
            cites: &["130", "43", "193"],
            run: the_answerer_is_the_recipient,
        },
        Scenario {
            name: "caller waits: a stall an earlier flume recorded, delivered to nobody, is delivered once to east/operator, now standing behind the place's stream, at the next settle, with the stop-short it waits on, and to no one again after",
            cites: &["130", "43", "193"],
            run: a_stall_from_the_earlier_release,
        },
        Scenario {
            name: "caller waits: a stage waiting for room an hour waits on the host, never on its caller, and is never stalled",
            cites: &["130", "70", "56"],
            run: a_long_queue,
        },
    ]
}

/// The stall ends the place records.
fn stalls(world: &World, id: &PlaceId) -> Vec<EndHeld> {
    world
        .held(id)
        .map(|held| held.ends)
        .unwrap_or_default()
        .into_iter()
        .filter(|end| matches!(end.of, EndOf::Stall { .. }))
        .collect()
}

/// The notices sent to `recipient` that say a place stalled.
fn stall_notices(world: &World, recipient: &str) -> Vec<String> {
    world
        .terminal
        .notices(recipient)
        .into_iter()
        .filter(|text| text.contains(" stalled: "))
        .collect()
}

/// The key of the end of construct's first start, ended short.
fn construct_short_key() -> EndKey {
    EndKey::Stage {
        stage: "construct".into(),
        start: 1,
        state: StageState::EndedShort,
        answered: 0,
    }
}

/// The secret of the live start of the place's stage at `index`.
fn secret(world: &World, id: &PlaceId, index: usize) -> Result<Secret, String> {
    Ok(world
        .held(id)
        .and_then(|held| held.stages[index].start.clone())
        .ok_or("no start")?
        .secret)
}

/// A change `name` launched for `recipients`, its construct ended short
/// needing an answer; gives the place and when it was read so.
pub fn construct_asks(
    world: &World,
    name: &str,
    recipients: &[&str],
    stall_after: Option<Seconds>,
) -> Result<(PlaceId, Seconds), String> {
    let mut launch = launch("change", name, Some("plan it"));
    launch.recipients = recipients.iter().map(|name| name.to_string()).collect();
    launch.stall_after = stall_after;
    launched(&world.engine.launch(&launch))?;
    let id = World::id("change", name);
    world.settle(&id);
    let construct = World::identity("change", name, "construct", 1);
    let asked = world.host.now();
    let answer = world.engine.needs(
        &construct.to_string(),
        &secret(world, &id, 0)?.0,
        "Which design does the brief mean?",
        StopKind::NeedsAnswer,
    );
    ensure!(answer.refusal().is_none(), "the stop-short was refused");
    world.settle(&id);
    Ok((id, asked))
}

fn a_stage_its_kind_has_wait_waits_on_its_caller(_: &()) -> Outcome {
    let world = World::new();
    let check = stage("check", Some(Deliverable::Commits), "{{brief}}");
    let mut code = stage("code", Some(Deliverable::Commits), "{{brief}}");
    code.policy = Policy::Manual;
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("mend", true, vec![code, check])]);
    launched(&world.engine.launch(&launch("mend", "one", Some("mend it"))))?;
    let id = World::id("mend", "one");
    world.settle(&id);
    world.commit("mend/one", &["mend.rs"]);
    let delivered_at = world.host.now();
    world.settle(&id);
    let waits = |world: &World| -> Result<_, String> {
        let status = world.status(&id)?;
        let waiting = status.waiting_on.ok_or("the place waits on nobody")?;
        Ok((
            (waiting.act, waiting.stage, waiting.why, waiting.since),
            status.stalled,
        ))
    };
    let on = (
        Act::Retry,
        Some("check".to_string()),
        Waits::KindWaits,
        Some(delivered_at),
    );
    ensure_eq!(
        (world.stage_state(&id, "check"), waits(&world)?),
        (Some(StageState::WaitingOnCaller), (on.clone(), false)),
        "the stage and the move the place waits on"
    );
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    world.host.advance(5 * 60);
    world.settle(&id);
    ensure_eq!(waits(&world)?, (on, true), "the move, five minutes on");
    ensure_eq!(stalls(&world, &id).len(), 1, "stalls recorded");
    let retried = world
        .engine
        .retry(&id, Retry::Stage("check".into()), None, false);
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "check"),
        Some(StageState::Begun),
        "the stage once retried"
    );
    ensure_eq!(world.terminal.log.count("open"), 2, "agents opened");
    Ok(())
}

fn s64_a_fix_of_its_bases_failed_checks(_: &()) -> Outcome {
    let world = World::new();
    let failure = "main's checks failed at the landed revision: the test parser::reads_tabs panicked at src/parser.rs:41";
    let base = world
        .git
        .branch_head(REPOSITORY, "main")
        .ok_or("main has no head")?;
    let fix = launch("fix", "main-checks", Some(failure));
    launched(&world.engine.launch(&fix))?;
    let id = World::id("fix", "main-checks");
    world.settle(&id);
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "fix/main-checks"),
        Some(base),
        "the fix's branch, cut from the base's current revision"
    );
    let code = World::identity("fix", "main-checks", "code", 1);
    let prompt = world.prompt(&id, &code).ok_or("no prompt sent")?;
    ensure!(
        prompt.contains(failure),
        "the prompt lacks the failure's words: {prompt}"
    );
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    world.settle(&id);
    ensure!(world.held(&id).is_none(), "the fix did not land");
    Ok(())
}

fn a_lost_stage_waits_on_its_caller(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.host.set_recipient(Some("ops"));
    let id = world.begun("build", Some(Deliverable::Commits), "one")?;
    world.host.advance(20);
    world
        .terminal
        .kill(&World::identity("build", "one", "work", 1));
    let lost_at = world.host.now();
    world.settle(&id);
    let status = world.status(&id)?;
    let waiting = status.waiting_on.ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.stage.as_deref(), waiting.why, waiting.since),
        (Some("work"), Waits::Lost, Some(lost_at)),
        "the move and since when"
    );
    ensure!(!status.stalled, "stalled at once");
    world.reads("ops");
    world.host.advance(STALL_AFTER - 1);
    world.settle(&id);
    ensure!(!world.status(&id)?.stalled, "stalled before five minutes");
    world.host.advance(1);
    world.settle(&id);
    ensure!(world.status(&id)?.stalled, "not stalled at five minutes");
    ensure_eq!(
        stall_notices(&world, "ops"),
        vec![world.told_of(&format!(
            "flume: build--one (do the work) stalled: a retry of work [stall/{lost_at}]; read: flume inbox"
        ), "ops")],
        "the stall delivered"
    );
    Ok(())
}

fn stalled_after_five_minutes(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.terminal.add_session("lead", AgentState::Waiting);
    world.engine.settle_every(30);
    let (id, asked) = construct_asks(&world, "plan", &["ops", "lead"], None)?;
    world.reads("ops");
    world.reads("lead");
    for _ in 0..9 {
        world.host.advance(30);
        world.settle(&id);
    }
    ensure!(
        !world.status(&id)?.stalled,
        "stalled at four and a half minutes"
    );
    world.host.advance(30);
    world.settle(&id);
    let status = world.status(&id)?;
    ensure!(status.stalled, "not stalled at five minutes");
    let waiting = status.waiting_on.ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.stage.as_deref(), waiting.why, waiting.since),
        (Some("construct"), Waits::Answer, Some(asked)),
        "the move stalled on"
    );
    let notice = format!(
        "flume: change--plan (plan it) stalled: a retry of construct [stall/{asked}]; read: flume inbox"
    );
    for _ in 0..3 {
        world.host.advance(30);
        world.settle(&id);
    }
    for recipient in ["ops", "lead"] {
        ensure_eq!(
            stall_notices(&world, recipient),
            vec![world.told_of(&notice, recipient)],
            "the stall notices to {recipient}"
        );
    }
    let stalls = stalls(&world, &id);
    ensure_eq!(stalls.len(), 1, "stalls recorded");
    ensure_eq!(
        stalls[0].of,
        EndOf::Stall {
            since: asked,
            waiting: "a retry of construct".into(),
            answerer: None,
            stop_short: Some(Box::new(StopShortWaited {
                words: Some("Which design does the brief mean?".into()),
                needs: Some(StopKind::NeedsAnswer),
                key: construct_short_key(),
                addressee: None,
            })),
            answerer_read: true,
        },
        "the stall"
    );
    ensure_eq!(
        stalls[0].pending(&world.held(&id).ok_or("no place")?.place, &world.owing()),
        vec!["ops".to_string(), "lead".to_string()],
        "the stall pending for, handed and not confirmed"
    );
    Ok(())
}

fn the_launchs_bound(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = construct_asks(&world, "plan", &[], Some(30 * 60))?;
    world.host.advance(STALL_AFTER);
    world.settle(&id);
    ensure!(!world.status(&id)?.stalled, "stalled at five minutes");
    world.host.advance(30 * 60 - STALL_AFTER - 1);
    world.settle(&id);
    ensure!(!world.status(&id)?.stalled, "stalled before thirty minutes");
    world.host.advance(1);
    world.settle(&id);
    ensure!(world.status(&id)?.stalled, "not stalled at thirty minutes");
    ensure_eq!(stalls(&world, &id).len(), 1, "stalls recorded");
    Ok(())
}

fn a_long_queue(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.host.set_recipient(Some("ops"));
    world.host.set_bound(Some(1));
    fix_begun(&world, "one")?;
    // One's agent works the hour through, holding the host's room, so its
    // stage is never ended short for a quiet agent.
    world.terminal.set_state(
        &World::identity("fix", "one", "code", 1),
        AgentState::Working,
    );
    let two = fix_begun(&world, "two")?;
    for _ in 0..12 {
        world.host.advance(5 * 60);
        world.engine().settle(None);
    }
    ensure_eq!(
        world.stage_state(&two, "code"),
        Some(StageState::WaitingForRoom),
        "two's code"
    );
    let status = match world.engine().status(None) {
        Answer::Status { places, host, .. } => {
            ensure!(
                host.queue.iter().any(|queued| queued.place == two),
                "two is not in the host's queue"
            );
            places
                .into_iter()
                .find(|place| place.place == two)
                .ok_or("no status of two")?
        }
        other => return Err(format!("status answered {other:?}")),
    };
    ensure_eq!(
        status.waiting_on,
        None,
        "the move two waits on its caller for"
    );
    ensure!(!status.stalled, "a place waiting for room stalled");
    ensure!(stalls(&world, &two).is_empty(), "a stall recorded");
    ensure!(stall_notices(&world, "ops").is_empty(), "a stall delivered");
    Ok(())
}

/// A change `plan` launched in `east` for `recipients`, its construct
/// ended short needing an answer, naming the role `to` where given;
/// gives the place and when it asked. The streams `east` and `west` and
/// acme's runs are as [`east_and_west`] declares them.
pub fn asks_in_east(
    world: &World,
    recipients: &[&str],
    to: Option<&str>,
) -> Result<(PlaceId, Seconds), String> {
    let mut change = launch("change", "plan", Some("one of two designs"));
    change.stream = Some("east".into());
    change.recipients = recipients.iter().map(|name| name.to_string()).collect();
    launched(&world.engine.launch(&change))?;
    let id = World::id("change", "plan");
    world.settle(&id);
    let construct = World::identity("change", "plan", "construct", 1);
    let asked = world.host.now();
    let answer = world.engine.needs_to(
        &construct.to_string(),
        &secret(world, &id, 0)?.0,
        "Which design does the brief mean?",
        StopKind::NeedsAnswer,
        to,
    );
    ensure!(
        answer.refusal().is_none(),
        "the stop-short was refused: {answer:?}"
    );
    world.settle(&id);
    Ok((id, asked))
}

/// The place's stall bound passed, the place settled, then every place of
/// the host settled twice, so a run the stall woke is up and its notice
/// lands.
pub fn stall_and_settle(world: &World, id: &PlaceId) {
    world.host.advance(STALL_AFTER);
    world.settle(id);
    world.engine().settle(None);
    world.engine().settle(None);
}

/// The recipients the place's newest stall was delivered to, in order,
/// each as often as it was.
fn stall_reached(world: &World, id: &PlaceId) -> Result<Vec<String>, String> {
    let stall = stalls(world, id).pop().ok_or("no stall")?;
    let held = world.held(id).ok_or("no place")?;
    let mut reached: Vec<String> = world
        .end_status(&held, &stall)
        .deliveries
        .into_iter()
        .map(|delivery| delivery.recipient)
        .collect();
    reached.sort();
    Ok(reached)
}

/// The stop-short the place's newest stall carries.
fn stall_asks(world: &World, id: &PlaceId) -> Result<StopShortWaited, String> {
    match stalls(world, id).pop().map(|end| end.of) {
        Some(EndOf::Stall {
            stop_short: Some(stop_short),
            ..
        }) => Ok(*stop_short),
        other => Err(format!("the stall carries no stop-short: {other:?}")),
    }
}

fn the_stall_reaches_the_answerer(_: &()) -> Outcome {
    let world = World::new();
    east_and_west(&world);
    answerer_behind(&world, "east");
    world.terminal.add_session("ops", AgentState::Waiting);
    world.keep_watch();
    world.host.set_recipient(None);
    world.terminal.set_session(Some("ops"));
    let (id, _) = asks_in_east(&world, &[], None)?;
    world.reads("ops");
    world.host.advance(STALL_AFTER);
    world.settle(&id);
    let held = world.held(&id).ok_or("no place")?;
    ensure_eq!(held.place.recipients, vec!["ops".to_string()], "recipients");
    let stall = stalls(&world, &id).pop().ok_or("no stall")?;
    ensure_eq!(
        world
            .end_status(&held, &stall)
            .deliveries
            .iter()
            .map(|delivery| delivery.recipient.clone())
            .collect::<Vec<_>>(),
        vec!["ops".to_string()],
        "the stall's deliveries"
    );
    ensure_eq!(
        stall.pending(&held.place, &world.owing()),
        vec!["ops".to_string(), "east/operator".to_string()],
        "the stall pending for"
    );
    ensure!(
        world.held(&World::id("turn", "east-operator")).is_some(),
        "no run of east/operator woken"
    );
    let ends = match world.engine.inbox("east/operator", None, true) {
        Answer::Inbox { ends, .. } => ends,
        other => return Err(format!("the inbox answered {other:?}")),
    };
    let collected = ends
        .iter()
        .find(|Collected { place, .. }| place == &id)
        .ok_or("the inbox gives nothing of the place")?;
    ensure_eq!(
        collected.end.end.of.key(),
        stall.of.key(),
        "the end the inbox gives"
    );
    let EndOf::Stall {
        stop_short: Some(stop_short),
        ..
    } = &collected.end.end.of
    else {
        return Err(format!("the stall collected: {:?}", collected.end.end.of));
    };
    ensure_eq!(
        (stop_short.words.as_deref(), stop_short.key.clone()),
        (
            Some("Which design does the brief mean?"),
            construct_short_key()
        ),
        "the stop-short's words and key"
    );
    ensure_eq!(
        stall_notices(&world, "ops").len(),
        1,
        "the stall's notices to ops"
    );
    Ok(())
}

fn the_role_a_question_named(_: &()) -> Outcome {
    let world = World::new();
    world.agent.give_channel();
    east_and_west(&world);
    answerer_behind(&world, "east");
    let (id, _) = asks_in_east(&world, &["east/planner"], Some("ops"))?;
    stall_and_settle(&world, &id);
    world.engine().settle(None);
    ensure_eq!(
        stall_reached(&world, &id)?,
        vec![
            "east/operator".to_string(),
            "east/ops".to_string(),
            "east/planner".to_string()
        ],
        "the stall's deliveries"
    );
    ensure_eq!(
        stall_asks(&world, &id)?.addressee,
        Some("east/ops".to_string()),
        "the role the stall says was asked"
    );
    Ok(())
}

/// Another stream's role named in a stop-short: the stall reaches the
/// place's recipient, the role its stop-short named in another stream and
/// the answerer behind the place's own stream, once each, and not the
/// answerer behind the named role's stream
/// (the-answerer-behind-a-stream-gets-each-stall-of-its-places).
fn another_streams_role_named(_: &()) -> Outcome {
    let world = World::new();
    world.agent.give_channel();
    east_and_west(&world);
    answerer_behind(&world, "east");
    answerer_behind(&world, "west");
    world.host.set_role(
        "west/design",
        Some(RoleRun {
            answers: Some("a decision west's design has not made".into()),
            ..super::role_waking::planner_run(None, None)
        }),
    );
    let (id, _) = asks_in_east(&world, &["east/planner"], Some("west/design"))?;
    stall_and_settle(&world, &id);
    world.engine().settle(None);
    ensure_eq!(
        stall_reached(&world, &id)?,
        vec![
            "east/operator".to_string(),
            "east/planner".to_string(),
            "west/design".to_string()
        ],
        "the stall's deliveries"
    );
    ensure!(
        world.held(&World::id("turn", "west-operator")).is_none(),
        "a run of west/operator was woken"
    );
    Ok(())
}

fn the_answerer_is_the_recipient(_: &()) -> Outcome {
    let world = World::new();
    world.agent.give_channel();
    east_and_west(&world);
    answerer_behind(&world, "east");
    let (id, _) = asks_in_east(&world, &["east/operator"], None)?;
    stall_and_settle(&world, &id);
    ensure_eq!(
        stall_reached(&world, &id)?,
        vec!["east/operator".to_string()],
        "the stall's deliveries"
    );
    // The question woke the answerer's run and went in its first prompt;
    // the stall came after it, at the run's wait.
    ensure_eq!(
        world.agent.posted(&World::identity("turn", "east-operator", "plan", 1)),
        vec![world.told_of(
            "flume: change--plan (one of two designs) stalled: a retry of construct [stall/1000000]; read: flume inbox", "east/operator"
        )],
        "the notices to the answerer's run"
    );
    let prompt = world
        .held(&World::id("turn", "east-operator"))
        .and_then(|held| held.stages[0].start.clone())
        .map(|start| start.prompt.text)
        .unwrap_or_default();
    let question = "flume: change--plan (one of two designs) construct needs an answer, its agent kept open for the answer until 1003600 [stage/construct/1/ended-short]; read: flume inbox";
    ensure!(
        prompt.contains(question),
        "the answerer's run's first prompt: {prompt}"
    );
    Ok(())
}

fn a_stall_from_the_earlier_release(_: &()) -> Outcome {
    let world = World::new();
    east_and_west(&world);
    world.terminal.add_session("ops", AgentState::Waiting);
    let (id, asked) = asks_in_east(&world, &["ops"], None)?;
    world.host.advance(STALL_AFTER);
    world.settle(&id);
    // The held state as an earlier flume wrote it: a place with no
    // recipient, its stall delivered to nobody, naming no answerer and no
    // stop-short, its ends keyed by a token of its own, so no store holds
    // a delivery of them.
    let read = world.store.versioned(&id).ok_or("no place")?;
    let mut json = serde_json::to_value(&read.state).map_err(|error| error.to_string())?;
    json["place"]["recipients"] = serde_json::json!([]);
    json["place"]["token"] = serde_json::json!("0e0e0e0e");
    for end in json["ends"].as_array_mut().ok_or("no ends")? {
        if end["of"] == "stall" {
            let end = end.as_object_mut().ok_or("an end")?;
            for field in [
                "answerer",
                "stop_short",
                "answerer_read",
                "delivery_recorded",
            ] {
                end.remove(field);
            }
        }
    }
    let earlier: HeldState = serde_json::from_value(json).map_err(|error| error.to_string())?;
    ensure!(
        matches!(
            world.store.write(&id, Some(read.version), Some(&earlier)),
            Written::Written { .. }
        ),
        "the earlier held state was not written"
    );
    answerer_behind(&world, "east");
    world.settle(&id);
    ensure!(
        world.held(&World::id("turn", "east-operator")).is_some(),
        "no run of east/operator woken at the next settle"
    );
    for _ in 0..3 {
        world.host.advance(30);
        world.engine().settle(None);
    }
    let stall = stalls(&world, &id).pop().ok_or("no stall")?;
    let held = world.held(&id).ok_or("no place")?;
    ensure_eq!(
        world
            .end_status(&held, &stall)
            .deliveries
            .iter()
            .map(|delivery| delivery.recipient.clone())
            .collect::<Vec<_>>(),
        vec!["east/operator".to_string()],
        "the stall's deliveries"
    );
    ensure_eq!(
        stall.of,
        EndOf::Stall {
            since: asked,
            waiting: "a retry of construct".into(),
            answerer: Some("east/operator".into()),
            stop_short: Some(Box::new(StopShortWaited {
                words: Some("Which design does the brief mean?".into()),
                needs: Some(StopKind::NeedsAnswer),
                key: construct_short_key(),
                addressee: None,
            })),
            answerer_read: true,
        },
        "the stall read for its answerer"
    );
    ensure_eq!(stalls(&world, &id).len(), 1, "stalls recorded");
    Ok(())
}
