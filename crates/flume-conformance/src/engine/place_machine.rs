//! Each place as a state machine built from its events, over the fakes
//! (each-place-is-a-state-machine-built-from-its-events): the world drives
//! `ask`, `react`, `run_effect` and `conclude` in one thread as flume host
//! drives them in tasks. Each scenario is the `place-machine`,
//! `drive-stores` or `seam-fakes` delta's of its name.

use super::settling::{deliver_fix, fix_begun};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Asked, Request, Retry};
use flume_seams::*;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "place machine: read again from its events, a core built afresh over the same drive store reads the place as it stood, and the store holds no document of it",
            cites: &["73", "74", "77", "102"],
            run: read_again_from_its_events,
        },
        Scenario {
            name: "place machine: the launch's request first, committed before the place seam makes the worktree",
            cites: &["2", "17", "75", "76"],
            run: the_launchs_request_first,
        },
        Scenario {
            name: "place machine: a make that fails is refused naming the location, its events its request, the make begun and the make's failure",
            cites: &["2", "17", "76"],
            run: a_make_that_fails,
        },
        Scenario {
            name: "place machine: a launch's materials, named by digest in its request and held in the place's folder, no event holding the location or the kind's prompts",
            cites: &["21", "62", "123"],
            run: a_launchs_materials,
        },
        Scenario {
            name: "place machine: a refused commit refuses a retry naming the store's words, the terminal opening nothing and the place as before",
            cites: &["49", "75", "103"],
            run: a_refused_commit,
        },
        Scenario {
            name: "place machine: done of a place that lands is refused naming the place, and the drive store takes no event",
            cites: &["114", "61"],
            run: done_of_a_place_that_lands,
        },
        Scenario {
            name: "place machine: each request its guard or its act refuses is refused naming why, and the drive store takes no event: a retry naming no stage, a resume of no hibernating stage, a retry of a stage whose agent has begun, a tidy of a live place, which names it not over, and a message, a hold, a priority, a finish and a resume once the place's work is over",
            cites: &["49", "52", "53", "75"],
            run: requests_refused,
        },
        Scenario {
            name: "place machine: a drop repeated of a place its tidy kept answers as the first did, its status and its tidy among it, and the drive store takes no event for it",
            cites: &["52", "63", "75"],
            run: a_drop_repeated,
        },
        Scenario {
            name: "place machine: one retry asked twice under one id commits one request, opens one agent, and answers alike",
            cites: &["49", "75"],
            run: one_retry_asked_twice,
        },
        Scenario {
            name: "place machine: one launch asked twice under one id commits one request, makes one place, and answers alike; one whose make failed is refused alike, committing nothing",
            cites: &["2", "49", "75"],
            run: one_launch_asked_twice,
        },
        Scenario {
            name: "place machine: a drop and the place's launch, each asked again under its id once the drop removed the place, commit nothing and make nothing, the drop answered as the first was and the launch launched",
            cites: &[],
            run: requests_asked_again_once_their_place_is_removed,
        },
        Scenario {
            name: "place machine: one stop-short asked twice under one id commits one stop-short and answers alike",
            cites: &["41", "49", "75"],
            run: one_stop_short_asked_twice,
        },
        Scenario {
            name: "place machine: an agent started, its start begun with its identity before its agent started, one agent opened",
            cites: &["33", "35", "48"],
            run: an_agent_started,
        },
        Scenario {
            name: "place machine: a restart while an agent starts commits the agent started under the start's identity, and opens no second agent",
            cites: &["74", "77"],
            run: a_restart_while_an_agent_starts,
        },
        Scenario {
            name: "place machine: a submit open after a restart runs again beside the place's task, committing nothing there, and its submission is taken once",
            cites: &["74", "77"],
            run: a_restart_while_a_submit_runs,
        },
        Scenario {
            name: "place machine: a make open at a restart runs again in the place's reaction, takes the worktree its first run made, commits the place made once, and the launch goes on to its first stage",
            cites: &["74", "76", "77"],
            run: a_restart_while_a_make_runs,
        },
        Scenario {
            name: "place machine: a readiness open at a restart runs again, commits the readiness run once, and its conclusion starts the first stage",
            cites: &["12", "74", "77"],
            run: a_restart_while_a_readiness_runs,
        },
        Scenario {
            name: "place machine: an agent's close open at a restart runs again, the terminal taking the agent gone as closed, and commits the agent closed once",
            cites: &["74", "77"],
            run: a_restart_while_an_agent_closes,
        },
        Scenario {
            name: "place machine: a hand open at a restart runs again, reads the words received, types nothing more, and commits the words handed once",
            cites: &["74", "77"],
            run: a_restart_while_words_are_handed,
        },
        Scenario {
            name: "place machine: a start's prompt's send open at a restart runs again, reads the prompt its agent holds, types nothing more, and commits the prompt sent once",
            cites: &["35", "74", "77"],
            run: a_restart_while_a_prompt_is_sent,
        },
        Scenario {
            name: "place machine: an undo's removal open at a restart runs again, finds the worktree gone, and commits the place removed once",
            cites: &["2", "74", "76", "77"],
            run: a_restart_while_a_launch_is_undone,
        },
        Scenario {
            name: "place machine: an undo whose removal is refused keeps the place, the reaction to that failure begins it no more, and a round of settles begins it again",
            cites: &["2", "74", "76"],
            run: a_refused_undo_waits_for_a_round,
        },
        Scenario {
            name: "place machine: a trust answer open at a restart runs again, types nothing where the question shows no more, and commits the answer once",
            cites: &["34", "35", "74", "77"],
            run: a_restart_while_trust_is_answered,
        },
        Scenario {
            name: "place machine: a confirm open at a restart runs again and commits the outcome confirmed once",
            cites: &["74", "77", "117"],
            run: a_restart_while_an_outcome_is_confirmed,
        },
        Scenario {
            name: "place machine: the clues' show open at a restart shows them again and commits the clues shown once",
            cites: &["74", "77", "139"],
            run: a_restart_while_clues_show,
        },
        Scenario {
            name: "place machine: a base place's branch's open at a restart runs again, takes the branch its first run made, and commits the branch opened once, the place live",
            cites: &["74", "77", "205"],
            run: a_restart_while_a_branch_opens,
        },
        Scenario {
            name: "place machine: an undo's close of a base place's branch open at a restart runs again, commits the branch closed once, and the place is removed once no effect of it is open",
            cites: &["74", "77", "206"],
            run: a_restart_while_a_branch_closes,
        },
        Scenario {
            name: "place machine: a tidy open at a restart runs again beside the place's task, each step finding what is gone, and commits its end once",
            cites: &["62", "74", "77"],
            run: a_restart_while_a_tidy_runs,
        },
        Scenario {
            name: "place machine: under flume host a settle of one place commits nothing of another: the room it frees is claimed by the waiting place in that place's own task",
            cites: &["70", "75"],
            run: a_start_claimed_in_its_own_task,
        },
        Scenario {
            name: "place machine: under flume host, the host's watch lapsed, an act of one place sends each pending place a settle in its own task, and commits nothing of it",
            cites: &["119", "75"],
            run: a_lapsed_watch_settles_each_place_in_its_own_task,
        },
        Scenario {
            name: "place machine: under flume host a launch's readiness runs beside the place's task: the launch awaits it, a hold asked meanwhile is taken and holds the first stage, and the launch is answered once the readiness is concluded",
            cites: &["12", "75"],
            run: a_hold_while_a_launchs_readiness_runs,
        },
        Scenario {
            name: "place machine: under flume host a retry's readiness runs beside the place's task, its conclusion begins the stage's start, which runs beside it too, and the start's conclusion its prompt's send, and the retry is answered once each has ended",
            cites: &["12", "49"],
            run: a_retrys_readiness_beside_the_task,
        },
        Scenario {
            name: "place machine: an outcome leads on, a fix's code delivered and the reaction beginning its submission with no other ask",
            cites: &["111", "117"],
            run: an_outcome_leads_on,
        },
        Scenario {
            name: "place machine: tidied with an end pending, the place given tidied until the end is delivered, then removed, its events kept",
            cites: &["43", "62"],
            run: tidied_with_an_end_pending,
        },
        Scenario {
            name: "drive stores: every place in one store, flume_local",
            cites: &["102", "104"],
            run: every_place_in_one_store,
        },
        Scenario {
            name: "drive stores: a stop-short asked and answered, the store giving the question with its words and then its answer and who gave it",
            cites: &["41", "42"],
            run: a_stop_short_asked_and_answered,
        },
        Scenario {
            name: "drive stores: a statechart decision, the store giving the decision by its id and then the answer taken for it",
            cites: &["130", "176"],
            run: a_statechart_decision,
        },
        Scenario {
            name: "drive stores: a delivered stage and a landing, each end kept once by the key status gives it",
            cites: &["43", "74"],
            run: ends_kept_once,
        },
        Scenario {
            name: "drive stores: a refused place before a good one, the first's act refused naming it and the second's retry committed",
            cites: &["75", "103"],
            run: a_refused_place_before_a_good_one,
        },
        Scenario {
            name: "seam fakes: a place set up by its events, its launch's request, its make begun and its place made, read live",
            cites: &["102", "106"],
            run: a_place_set_up_by_its_events,
        },
        Scenario {
            name: "seam fakes: a place's commits refused, nothing of it committed and nothing acting on its failed submission until its commits are taken again",
            cites: &["75", "103", "112"],
            run: a_places_commits_refused,
        },
        Scenario {
            name: "place machine: under flume host a stop's close runs beside the place's task, its beginning naming the stage, the start and the stop it serves, and its conclusion takes the stop's step before the stop is answered",
            cites: &["31", "51", "74", "77"],
            run: a_stops_close_beside_the_task,
        },
        Scenario {
            name: "place machine: a start's beginning names its choices, its account by its name, and its run resolves the command and the environment again, no event holding an environment value",
            cites: &["29", "144", "74", "77"],
            run: a_starts_choices,
        },
        Scenario {
            name: "place machine: under flume host a drop is answered once its tidy's end is committed, from its report, and a tidy asked while it runs awaits the same tidy and begins none",
            cites: &["52", "62", "63", "74"],
            run: a_drops_tidy_beside_the_task,
        },
        Scenario {
            name: "place machine: under flume host a stop while its agent is being opened closes it once the open has ended, never before, unforced, leaving no agent",
            cites: &["30", "35", "51", "75"],
            run: a_stop_while_its_agent_opens,
        },
    ]
}

/// The effect `key` of the place, run beside its task and concluded, as
/// flume host runs it.
fn run_beside(engine: &flume_core::Engine, id: &PlaceId, key: &str) -> Outcome {
    let outcome = engine
        .run_effect(id, key)
        .ok_or_else(|| format!("{key} gave no outcome"))?;
    engine.conclude(id, outcome);
    Ok(())
}

/// The place's reactions over `engine`, each effect they leave open run
/// beside its task and concluded there, until none is open; what they send
/// other places' tasks kept where `engine` keeps it.
fn run_open(engine: &flume_core::Engine, place: &PlaceId) {
    for _ in 0..20 {
        let keys = engine.react(place);
        if keys.is_empty() {
            return;
        }
        for key in keys {
            if let Some(outcome) = engine.run_effect(place, &key) {
                engine.conclude(place, outcome);
            }
        }
    }
}

/// The beginning of the effect `key` among the place's events.
fn begun_of(world: &World, id: &PlaceId, key: &str) -> Result<Value, String> {
    events(world, id)?
        .iter()
        .find(|event| event.name() == "v1.EffectBegun" && event.json()["effect"]["key"] == key)
        .map(|event| event.json()["effect"].clone())
        .ok_or_else(|| format!("{key} was never begun: {:?}", names(world, id)))
}

fn a_stops_close_beside_the_task(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let engine = world.host_engine();
    let answer = engine.stop(&id, true);
    let flume_core::Answer::Awaiting { effect, act, .. } = answer else {
        return Err(format!("the stop did not await its close: {answer:?}"));
    };
    let close = begun_of(&world, &id, &effect)?;
    ensure_eq!(close["act"], json!("close"), "the effect the stop began");
    ensure_eq!(close["stage"], json!("code"), "the stage it closes");
    ensure_eq!(
        close["for"],
        json!({ "is": "stop" }),
        "the request it serves"
    );
    ensure_eq!(close["start"], json!(1), "the start it closes");
    let agent = World::identity("fix", "one", "code", 1);
    ensure!(
        world.terminal.state(&agent) != AgentState::Stopped,
        "the agent was closed before its close ran"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code while its close runs"
    );
    ensure!(
        engine.awaited(&id, &effect, act).is_none(),
        "the stop was answered while its close ran"
    );
    run_beside(&engine, &id, &effect)?;
    ensure!(
        world.terminal.state(&agent) == AgentState::Stopped,
        "the agent stands once its close was concluded"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Stopped),
        "code once the close was concluded"
    );
    let closed: Vec<Value> = events(&world, &id)?
        .iter()
        .filter(|event| event.name() == "v1.AgentClosed")
        .map(Event::json)
        .collect();
    let fields: Vec<Vec<String>> = closed
        .iter()
        .map(|event| {
            event
                .as_object()
                .map(|fields| fields.keys().cloned().collect())
                .unwrap_or_default()
        })
        .collect();
    ensure_eq!(
        fields,
        vec![vec![
            "at".to_string(),
            "effect".into(),
            "lease".into(),
            "place".into()
        ]],
        "the close's outcome, its effect alone"
    );
    ensure!(
        engine
            .awaited(&id, &effect, act)
            .is_some_and(|answer| answer.refusal().is_none()),
        "the stop's answer once its close was concluded"
    );
    Ok(())
}

fn a_starts_choices(_: &()) -> Outcome {
    const TOKEN: &str = "a-token-of-work-1";
    let world = World::new();
    world.host.set_pool(
        "work",
        Some(Pool {
            strategy: Strategy::FillFirst,
            threshold: None,
            accounts: vec![Account {
                name: "work-1".into(),
                program: "agent".into(),
                env: std::collections::BTreeMap::from([("TOKEN".to_string(), TOKEN.to_string())]),
                agents: None,
            }],
        }),
    );
    world.host.set_stream(
        "work",
        Some(Stream {
            pool: Some("work".into()),
            ..Stream::default()
        }),
    );
    let engine = world.host_engine();
    let mut given = launch("fix", "one", Some("x"));
    given.stream = Some("work".into());
    engine.launch(&given);
    let id = World::id("fix", "one");
    // The make and the readiness run beside the task, then the start.
    for _ in 0..4 {
        for key in engine.react(&id) {
            run_beside(&engine, &id, &key)?;
        }
    }
    let start = events(&world, &id)?
        .iter()
        .find(|event| event.name() == "v1.EffectBegun" && event.json()["effect"]["act"] == "start")
        .map(|event| event.json()["effect"].clone())
        .ok_or("no start began")?;
    ensure_eq!(start["account"], json!("work-1"), "the start's account");
    ensure_eq!(start["stage"], json!("code"), "the start's stage");
    let leaked: Vec<&str> = events(&world, &id)?
        .iter()
        .filter(|event| event.json().to_string().contains(TOKEN))
        .map(Event::name)
        .collect();
    ensure!(
        leaked.is_empty(),
        "events holding the account's value: {leaked:?}"
    );
    let identity = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .map(|start| start.identity)
        .ok_or("code has no start")?;
    let (command, _) = world
        .terminal
        .opened(&identity)
        .ok_or("the start's agent was not opened")?;
    ensure_eq!(
        command.env.get("TOKEN").map(String::as_str),
        Some(TOKEN),
        "the opened command's environment, resolved again"
    );
    Ok(())
}

fn a_drops_tidy_beside_the_task(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let engine = world.host_engine();
    let dropped = engine.drop_place(&id, true);
    let flume_core::Answer::Awaiting {
        effect, act, trace, ..
    } = dropped
    else {
        return Err(format!("the drop did not await its close: {dropped:?}"));
    };
    run_beside(&engine, &id, &effect)?;
    let tidy = open_effect(&world, &id, |act| *act == EffectAct::Tidy)?;
    ensure!(
        engine
            .awaited_in(&id, &effect, act, trace.as_deref())
            .is_none(),
        "the drop was answered while its tidy ran"
    );
    // A tidy asked while the drop's runs awaits it, and begins none.
    let asked = engine.tidy(Some(&id));
    let flume_core::Answer::Awaiting { effect: awaits, .. } = &asked else {
        return Err(format!(
            "the tidy did not await the running tidy: {asked:?}"
        ));
    };
    ensure_eq!(awaits, &tidy, "the tidy the second awaits");
    run_beside(&engine, &id, &tidy)?;
    let store = trace.clone().ok_or("the drop named no trace")?;
    let tidies = world
        .drive
        .events(&store)?
        .iter()
        .filter(|event| event.name() == "v1.EffectBegun" && event.json()["effect"]["act"] == "tidy")
        .count();
    ensure_eq!(
        tidies,
        1,
        format!("tidies begun: {:?}", world.drive.names(&store))
    );
    match engine.awaited_in(&id, &effect, act, trace.as_deref()) {
        Some(flume_core::Answer::Acted {
            tidy: Some(report), ..
        }) => ensure_eq!(report.removed, vec![id.clone()], "the drop's report"),
        other => return Err(format!("the drop's answer: {other:?}")),
    }
    match engine.awaited_in(&id, &tidy, Act::Tidy, trace.as_deref()) {
        Some(flume_core::Answer::Tidied { tidy: report }) => {
            ensure_eq!(report.removed, vec![id.clone()], "the tidy's report")
        }
        other => return Err(format!("the tidy's answer: {other:?}")),
    }
    Ok(())
}

fn a_stop_while_its_agent_opens(_: &()) -> Outcome {
    let world = World::new();
    let engine = world.host_engine();
    engine.launch(&launch("fix", "one", Some("x")));
    let id = World::id("fix", "one");
    let starting =
        |world: &World| open_effect(world, &id, |act| matches!(act, EffectAct::Start { .. })).ok();
    for _ in 0..4 {
        if starting(&world).is_some() {
            break;
        }
        for key in engine.react(&id) {
            run_beside(&engine, &id, &key)?;
        }
    }
    let start = starting(&world).ok_or("no start opening")?;
    // A stop unforced while the agent is opened: its close waits on the
    // open.
    let answer = engine.stop(&id, false);
    let flume_core::Answer::Awaiting { effect: close, .. } = &answer else {
        return Err(format!("the stop did not await its close: {answer:?}"));
    };
    let running = engine.react(&id);
    ensure!(
        running.contains(&start) && !running.contains(close),
        "the effects run beside the task while the agent opens: {running:?}"
    );
    for key in running {
        run_beside(&engine, &id, &key)?;
    }
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    let running = engine.react(&id);
    ensure!(
        running.contains(close),
        "the effects run once it opened: {running:?}"
    );
    run_beside(&engine, &id, close)?;
    let identity = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .map(|start| start.identity)
        .ok_or("code has no start")?;
    ensure_eq!(
        Terminal::state(world.terminal.as_ref(), &identity),
        AgentState::Stopped,
        "the agent the start opened"
    );
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Stopped),
        "code once the close was concluded"
    );
    Ok(())
}

/// The names of the place's events, in order.
fn names(world: &World, id: &PlaceId) -> Vec<&'static str> {
    world.drive.names(&world.store_id(id))
}

/// The place's events.
fn events(world: &World, id: &PlaceId) -> Result<Vec<Event>, String> {
    world.drive.events(&world.store_id(id))
}

/// A request with the id `n`, 32 hexadecimal digits.
fn asked(n: u32, request: Request) -> Asked {
    Asked {
        id: format!("{n:032x}"),
        request,
    }
}

fn read_again_from_its_events(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code once begun"
    );
    let before = world.held(&id).ok_or("no place")?;
    let read = world
        .engine()
        .held(&id)
        .ok_or("a core built afresh reads no place")?;
    ensure_eq!(read, before, "the place a core built afresh reads");
    ensure!(
        world
            .store
            .every_text()
            .iter()
            .all(|text| serde_json::from_str::<HeldState>(text).is_err()),
        "the store holds a document of the place"
    );
    Ok(())
}

fn the_launchs_request_first(_: &()) -> Outcome {
    let world = World::new();
    let made = Arc::new(AtomicUsize::new(usize::MAX));
    {
        let (place, made) = (world.place.clone(), made.clone());
        world.drive.before_next_commit(move || {
            made.store(place.log.count("make"), Ordering::SeqCst);
        });
    }
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let id = World::id("fix", "one");
    ensure_eq!(
        made.load(Ordering::SeqCst),
        0,
        "the makes before the first commit"
    );
    ensure_eq!(
        names(&world, &id).first().copied(),
        Some("v1.LaunchAsked"),
        "the place's first event"
    );
    ensure_eq!(world.place.log.count("make"), 1, "the makes");
    Ok(())
}

fn a_make_that_fails(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    world.place.occupy(&id.0);
    let reason = refused(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure!(
        reason.contains(&id.0),
        "the refusal names not the location: {reason}"
    );
    let gone = world.launched_at(&id).ok_or("the store gives no place")?;
    let names = world.drive.names(&gone);
    ensure_eq!(
        names.clone(),
        vec![
            "v1.LaunchAsked",
            "v1.EffectBegun",
            "v1.EffectFailed",
            "v1.PlaceGone",
            "v1.TraceEnded"
        ],
        "the place's events: {names:?}"
    );
    // No event holds the place's location, the make's failure among them.
    for event in world.drive.events(&gone)? {
        let mut held = vec![];
        texts(&event.json(), &mut held);
        ensure!(
            !held.iter().any(|text| text.contains(&id.0)),
            "{} holds the location: {held:?}",
            event.name()
        );
    }
    Ok(())
}

/// Every text the event's JSON holds, at any depth.
fn texts(value: &Value, into: &mut Vec<String>) {
    match value {
        Value::String(text) => into.push(text.clone()),
        Value::Array(items) => items.iter().for_each(|item| texts(item, into)),
        Value::Object(fields) => fields.values().for_each(|field| texts(field, into)),
        _ => {}
    }
}

fn a_launchs_materials(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let events = events(&world, &id)?;
    let request = events.first().ok_or("no event")?.json();
    let digest = request["record"]["materials"]
        .as_str()
        .ok_or("the request names no material")?
        .to_string();
    ensure!(
        is_digest(&digest),
        "the material's name is no digest: {digest}"
    );
    ensure!(
        world
            .store
            .materials(&world.store_id(&id))
            .contains(&digest),
        "the place's folder holds no material {digest}"
    );
    let held = world.held(&id).ok_or("no place")?;
    let prompts: Vec<(String, String)> = held
        .place
        .materials
        .kind
        .stages
        .iter()
        .map(|stage| (stage.name.clone(), stage.prompt.clone()))
        .collect();
    ensure!(
        !prompts.is_empty() && prompts.iter().all(|(_, prompt)| !prompt.is_empty()),
        "the kind's prompts: {prompts:?}"
    );
    let mut every = vec![];
    for event in &events {
        texts(&event.json(), &mut every);
    }
    ensure!(
        every.iter().all(|text| !text.contains(&id.0)),
        "an event holds the location {id}"
    );
    for (stage, prompt) in &prompts {
        ensure!(
            every.iter().all(|text| !text.contains(prompt.as_str())),
            "an event holds the prompt of the stage {stage}"
        );
    }
    Ok(())
}

fn a_refused_commit(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    world
        .terminal
        .kill(&World::identity("fix", "one", "code", 1));
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Lost),
        "code once its agent was lost"
    );
    let before = world.held(&id).ok_or("no place")?;
    let opens = world.terminal.log.count("open");
    world.drive.refuse_next("the disk is full");
    let answer = world.engine.ask(&asked(
        7,
        Request::Retry {
            place: id.clone(),
            target: Retry::Current,
            words: None,
            force: false,
            answering: Default::default(),
        },
    ));
    let reason = refused(&answer)?;
    ensure!(
        reason.contains("the disk is full"),
        "the refusal names not the store's words: {reason}"
    );
    ensure_eq!(world.terminal.log.count("open"), opens, "agents opened");
    ensure_eq!(world.held(&id), Some(before), "the place");
    Ok(())
}

fn done_of_a_place_that_lands(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let commits = world.drive.commits().len();
    let answer = world.engine.ask(&asked(
        8,
        Request::Done {
            place: id.clone(),
            force: false,
        },
    ));
    let reason = refused(&answer)?;
    ensure!(
        reason.contains(&id.0),
        "the refusal names not the place: {reason}"
    );
    ensure_eq!(world.drive.commits().len(), commits, "the commits asked");
    Ok(())
}

fn requests_refused(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    // The place's events by its id in the store, which stay once its work
    // is over and it is tidied.
    let store = world.store_id(&id);
    let n = std::cell::Cell::new(20);
    let refused_for = |request: Request, why: &str| -> Result<String, String> {
        let before = world.drive.names(&store).len();
        n.set(n.get() + 1);
        let answer = world.answered(world.engine.ask(&asked(n.get(), request)));
        let reason = answer
            .refusal()
            .ok_or_else(|| format!("{why}: taken: {answer:?}"))?
            .to_string();
        ensure!(reason.contains(why), "the refusal's words: {reason}");
        let names = world.drive.names(&store);
        ensure_eq!(
            names.len(),
            before,
            format!(
                "the events after a request refused for {why}: {:?}",
                &names[before.min(names.len())..]
            )
        );
        Ok(reason)
    };
    let refuses =
        |request: Request, why: &str| -> Outcome { refused_for(request, why).map(|_| ()) };
    refuses(
        Request::Retry {
            place: id.clone(),
            target: Retry::Stage("nonesuch".into()),
            words: None,
            force: false,
            answering: Default::default(),
        },
        "has no stage nonesuch",
    )?;
    refuses(Request::Resume { place: id.clone() }, "")?;
    // A retry of the stage whose agent has begun is refused by its act's
    // guard, naming the agent and its stop, and commits nothing it read.
    let working = refused_for(
        Request::Retry {
            place: id.clone(),
            target: Retry::Current,
            words: None,
            force: false,
            answering: Default::default(),
        },
        "has begun",
    )?;
    let agent = World::identity("fix", "one", "code", 1).to_string();
    ensure!(
        working.contains(&agent),
        "the refusal names not the agent {agent}: {working}"
    );
    ensure!(
        working.contains(&format!("flume stop {id}")),
        "the refusal names not the agent's stop: {working}"
    );
    // A tidy of a place whose work is not over takes no transition: it
    // names the place not over, and commits nothing.
    let before = world.drive.names(&store).len();
    let tidy = world.engine.ask(&asked(
        30,
        Request::Tidy {
            place: Some(id.clone()),
        },
    ));
    match &tidy {
        flume_core::Answer::Tidied { tidy } => {
            ensure_eq!(tidy.not_over, vec![id.clone()], "the places named not over")
        }
        other => return Err(format!("the tidy of a live place: {other:?}")),
    }
    ensure_eq!(
        world.drive.names(&store).len(),
        before,
        "the events after a tidy of a live place"
    );
    let dropped = world.engine.ask(&asked(
        40,
        Request::Drop {
            place: id.clone(),
            force: true,
        },
    ));
    ensure!(
        dropped.refusal().is_none(),
        "the drop was refused: {dropped:?}"
    );
    ensure!(
        world.held(&id).is_none_or(|held| held.phase != Phase::Live),
        "the place once dropped: {:?}",
        world.held(&id).map(|held| held.phase)
    );
    refuses(
        Request::Message {
            place: id.clone(),
            words: "go on".into(),
            bound: None,
            answering: Default::default(),
        },
        "",
    )?;
    refuses(
        Request::Hold {
            place: id.clone(),
            on: HoldOn::Stage {
                stage: "code".into(),
            },
            words: "later".into(),
            bound: None,
        },
        "is over",
    )?;
    refuses(
        Request::Priority {
            place: id.clone(),
            priority: 2,
        },
        "",
    )?;
    refuses(
        Request::Finish {
            place: id.clone(),
            force: false,
        },
        "",
    )?;
    refuses(Request::Resume { place: id.clone() }, "")?;
    Ok(())
}

fn a_drop_repeated(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    let id = fix_begun(&world, "one")?;
    // The place's worktree holds work, so its tidy keeps it over and the
    // second drop reads it as the first left it.
    world.place.set_holds(
        &id.0,
        Holds {
            untracked: vec!["scratch.txt".into()],
            ..Holds::default()
        },
    );
    let drop = |n| {
        world.engine.ask(&asked(
            n,
            Request::Drop {
                place: id.clone(),
                force: true,
            },
        ))
    };
    let first = drop(9);
    ensure!(first.refusal().is_none(), "the drop was refused: {first:?}");
    ensure!(
        matches!(
            &first,
            flume_core::Answer::Acted {
                tidy: Some(tidy),
                ..
            } if tidy.kept.len() == 1
        ),
        "the first drop's tidy kept no place: {first:?}"
    );
    let events = world.version(&id);
    let commits = world.drive.taken().len();
    let second = drop(10);
    // The second answers as the first did, its status and its tidy among
    // it, and commits nothing.
    ensure_eq!(second, first, "the second answer");
    ensure_eq!(world.version(&id), events, "the place's events");
    ensure_eq!(
        world.drive.taken().len(),
        commits,
        "the commits taken for the second drop"
    );
    Ok(())
}

fn one_retry_asked_twice(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    world
        .terminal
        .kill(&World::identity("fix", "one", "code", 1));
    world.settle(&id);
    let opens = world.terminal.log.count("open");
    let retry = asked(
        11,
        Request::Retry {
            place: id.clone(),
            target: Retry::Current,
            words: None,
            force: false,
            answering: Default::default(),
        },
    );
    let first = world.engine.ask(&retry);
    ensure!(
        first.refusal().is_none(),
        "the retry was refused: {first:?}"
    );
    let second = world.engine().ask(&retry);
    ensure_eq!(second, first, "the two answers");
    ensure_eq!(
        names(&world, &id)
            .iter()
            .filter(|name| **name == "v1.RetryAsked")
            .count(),
        1,
        "the retry's requests committed"
    );
    ensure_eq!(world.terminal.log.count("open"), opens + 1, "agents opened");
    Ok(())
}

fn one_launch_asked_twice(_: &()) -> Outcome {
    let world = World::new();
    let ask = asked(
        12,
        Request::Launch(Box::new(launch("fix", "one", Some("x")))),
    );
    let first = world.engine.ask(&ask);
    launched(&first)?;
    let id = World::id("fix", "one");
    let before = names(&world, &id);
    let (makes, opens) = (
        world.place.log.count("make"),
        world.terminal.log.count("open"),
    );
    let second = world.engine().ask(&ask);
    ensure_eq!(second, first, "the two answers");
    ensure_eq!(names(&world, &id), before, "the place's events");
    ensure_eq!(
        before
            .iter()
            .filter(|name| **name == "v1.LaunchAsked")
            .count(),
        1,
        "the launch's requests committed"
    );
    ensure_eq!(world.place.log.count("make"), makes, "the makes");
    ensure_eq!(world.terminal.log.count("open"), opens, "agents opened");
    // A launch whose make failed, asked again, is refused in the same
    // words, committing nothing.
    let other = World::id("fix", "two");
    world.place.occupy(&other.0);
    let ask = asked(
        13,
        Request::Launch(Box::new(launch("fix", "two", Some("x")))),
    );
    let first = refused(&world.engine.ask(&ask))?;
    let store = world
        .launched_at(&other)
        .ok_or("the store gives no place")?;
    let before = world.drive.names(&store);
    let second = refused(&world.engine().ask(&ask))?;
    ensure_eq!(second, first, "the two refusals");
    ensure_eq!(world.drive.names(&store), before, "the gone place's events");
    Ok(())
}

fn requests_asked_again_once_their_place_is_removed(_: &()) -> Outcome {
    let world = World::new();
    let launching = asked(
        16,
        Request::Launch(Box::new(launch("fix", "one", Some("x")))),
    );
    launched(&world.engine.ask(&launching))?;
    let id = World::id("fix", "one");
    let store = world.store_id(&id);
    let dropping = asked(
        17,
        Request::Drop {
            place: id.clone(),
            force: true,
        },
    );
    let first = world.engine.ask(&dropping);
    ensure!(first.refusal().is_none(), "the drop: {first:?}");
    ensure!(world.held(&id).is_none(), "the place stands once dropped");
    let before = world.drive.names(&store);
    let makes = world.place.log.count("make");
    let second = world.engine().ask(&dropping);
    ensure_eq!(second, first, "the drop's two answers");
    let again = world.engine().ask(&launching);
    // Launched, its place named as it stands now, tidied.
    ensure!(
        matches!(&again, flume_core::Answer::Launched { place } if place.place.0.starts_with(&id.0)),
        "the launch asked again once its place was removed: {again:?}"
    );
    ensure_eq!(
        world.drive.names(&store),
        before,
        "the removed place's events"
    );
    ensure_eq!(world.place.log.count("make"), makes, "the makes");
    ensure!(world.held(&id).is_none(), "a place launched again");
    Ok(())
}

fn one_stop_short_asked_twice(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let who = World::identity("fix", "one", "code", 1);
    let secret = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?
        .secret
        .value()
        .0
        .clone();
    let ask = asked(
        14,
        Request::Needs {
            identity: who.to_string(),
            secret,
            words: "Which store keeps the rules?".into(),
            kind: StopKind::NeedsAnswer,
            to: None,
        },
    );
    let first = world.engine.ask(&ask);
    ensure!(first.refusal().is_none(), "the stop-short: {first:?}");
    let before = names(&world, &id);
    let second = world.engine().ask(&ask);
    ensure!(
        matches!(&second, flume_core::Answer::Acted { act: flume_core::Act::Needs, place, .. } if *place == id),
        "the second answer: {second:?}"
    );
    ensure_eq!(second, first, "the two answers");
    ensure_eq!(names(&world, &id), before, "the place's events");
    ensure_eq!(
        before
            .iter()
            .filter(|name| **name == "v1.NeedsSaid")
            .count(),
        1,
        "the stop-shorts committed"
    );
    Ok(())
}

fn an_agent_started(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let events = events(&world, &id)?;
    let identity = World::identity("fix", "one", "code", 1);
    let begun = events
        .iter()
        .position(|event| {
            event.name() == "v1.EffectBegun"
                && event.json()["effect"]["act"] == "start"
                && event.json()["effect"]["identity"]
                    == serde_json::to_value(&identity).unwrap_or_default()
        })
        .ok_or("no start begun with its identity")?;
    let started = events
        .iter()
        .position(|event| event.name() == "v1.AgentStarted")
        .ok_or("no agent started")?;
    ensure!(begun < started, "the agent started before its start began");
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    Ok(())
}

fn a_restart_while_a_submit_runs(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    deliver_fix(&world, &id);
    // A round, as flume host's task takes it, begins the submit; flume
    // stops after the merge queue took the submission and before its
    // outcome was committed.
    world
        .queue
        .plan_submits(vec![flume_fakes::Plan::Hold, flume_fakes::Plan::Hold]);
    let engine = world.host_engine();
    engine.settle(Some(&id));
    let key = driven_to(&engine, &id, |act| matches!(act, EffectAct::Submit { .. }))?;
    let _ = engine
        .run_effect(&id, &key)
        .ok_or("the submit gave no outcome")?;
    let store_id = world.store_id(&id);
    world.host.restart();
    // Run beside the place's task, the submit commits nothing: its outcome
    // is concluded in the task.
    let engine = world.host_engine();
    let events = world.version(&id);
    ensure!(
        engine.run_effect(&id, &key).is_some(),
        "the submit run beside the task gave no outcome"
    );
    ensure_eq!(world.version(&id), events, "the events after its run");
    world.drive_place(&id);
    let taken: Vec<Value> = world
        .drive
        .events(&store_id)?
        .iter()
        .filter(|event| event.name() == "v1.Submitted")
        .map(Event::json)
        .collect();
    ensure_eq!(taken.len(), 1, "the submission taken, committed once");
    ensure_eq!(
        taken[0]["effect"],
        json!(key),
        "the submission taken ends the submit begun before the restart"
    );
    Ok(())
}

fn a_hold_while_a_launchs_readiness_runs(_: &()) -> Outcome {
    let world = World::new();
    let engine = world.host_engine();
    let (place, effect) = launched_to_its_readiness(&engine)?;
    let act = flume_core::Act::Launch;
    ensure!(
        engine.awaited(&place, &effect, act).is_none(),
        "the launch answered before its readiness was concluded"
    );
    // The place's task takes a hold while the readiness runs beside it.
    let held = engine.hold(
        &place,
        HoldOn::Stage {
            stage: "code".into(),
        },
        "wait",
        None,
    );
    ensure!(held.refusal().is_none(), "the hold was refused: {held:?}");
    let outcome = engine
        .run_effect(&place, &effect)
        .ok_or("the readiness gave no outcome")?;
    engine.conclude(&place, outcome);
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    ensure_eq!(
        world.stage_state(&place, "code"),
        Some(StageState::OnHold),
        "code once the readiness was concluded"
    );
    match engine.awaited(&place, &effect, act) {
        Some(flume_core::Answer::Launched { .. }) => Ok(()),
        other => Err(format!("the launch's answer: {other:?}")),
    }
}

fn a_retrys_readiness_beside_the_task(_: &()) -> Outcome {
    let world = World::new();
    // The first readiness fails, so a change's first stage waits on it.
    world.place.set_readiness(
        REPOSITORY,
        &[("toolchain", false, "the toolchain is missing")],
    );
    launched(&world.engine.launch(&launch("change", "plan", Some("x"))))?;
    let id = World::id("change", "plan");
    ensure_eq!(
        world.stage_state(&id, "construct"),
        Some(StageState::WaitingOnReadiness),
        "construct once the readiness failed"
    );
    world
        .place
        .set_readiness(REPOSITORY, &[("toolchain", true, "installed")]);
    let engine = world.host_engine();
    let answer = engine.retry(&id, Retry::Current, None, false);
    let flume_core::Answer::Awaiting {
        place, effect, act, ..
    } = answer
    else {
        return Err(format!("the retry did not await its readiness: {answer:?}"));
    };
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened before");
    let outcome = engine
        .run_effect(&place, &effect)
        .ok_or("the readiness gave no outcome")?;
    engine.conclude(&place, outcome);
    // The readiness's conclusion begins the stage's start, which runs
    // beside the task too; the retry is answered once it has ended.
    ensure_eq!(
        world.terminal.log.count("open"),
        0,
        "agents opened once the readiness concluded"
    );
    ensure!(
        engine.awaited(&place, &effect, act).is_none(),
        "the retry was answered while its start ran"
    );
    let start = open_effect(&world, &place, |act| matches!(act, EffectAct::Start { .. }))?;
    let outcome = engine
        .run_effect(&place, &start)
        .ok_or("the start gave no outcome")?;
    engine.conclude(&place, outcome);
    ensure_eq!(
        world.terminal.log.count("open"),
        1,
        "agents opened once the start concluded"
    );
    // The start's conclusion begins its prompt's send, beside the task;
    // the retry is answered once that has ended too.
    ensure!(
        engine.awaited(&place, &effect, act).is_none(),
        "the retry was answered while its prompt's send ran"
    );
    let prompt = open_effect(&world, &place, |act| {
        matches!(act, EffectAct::Prompt { .. })
    })?;
    let outcome = engine
        .run_effect(&place, &prompt)
        .ok_or("the prompt's send gave no outcome")?;
    engine.conclude(&place, outcome);
    ensure!(
        engine
            .awaited(&place, &effect, act)
            .is_some_and(|answer| answer.refusal().is_none()),
        "the retry's answer once its prompt was sent"
    );
    Ok(())
}

fn a_restart_while_an_agent_starts(_: &()) -> Outcome {
    let world = World::new();
    // The launch, as flume host's task takes it, run on to its start; flume
    // stops after the terminal opened the agent and before its outcome was
    // committed.
    let engine = world.host_engine();
    let id = launched_to(&engine, |act| matches!(act, EffectAct::Start { .. }))?;
    let key = open_effect(&world, &id, |act| matches!(act, EffectAct::Start { .. }))?;
    let _ = engine
        .run_effect(&id, &key)
        .ok_or("the start gave no outcome")?;
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened before");
    // flume host restarts, the process that opened the agent gone, and a
    // core built afresh over the same drive store reacts to the place.
    world.host.restart();
    world.drive_place(&id);
    let started: Vec<Value> = world
        .drive
        .events(&world.store_id(&id))?
        .iter()
        .filter(|event| event.name() == "v1.AgentStarted")
        .map(Event::json)
        .collect();
    ensure_eq!(started.len(), 1, "the agent started, committed once");
    // Under the start's identity: its stage and its start's number.
    let start = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("code holds no start")?;
    ensure_eq!(
        (&started[0]["stage"], &started[0]["start"]),
        (&json!(start.identity.stage), &json!(start.identity.start)),
        "the agent started under the start's identity"
    );
    ensure!(
        world.held(&id).ok_or("no place")?.effects.is_empty(),
        "an effect left open"
    );
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    Ok(())
}

/// A launch as flume host takes it, run on to its readiness: its make,
/// which it awaits first, run beside the place's task and concluded, which
/// begins its readiness; the place and its readiness's key.
fn launched_to_its_readiness(engine: &flume_core::Engine) -> Result<(PlaceId, String), String> {
    let answer = engine.launch(&launch("fix", "one", Some("x")));
    let flume_core::Answer::Awaiting { place, effect, .. } = answer else {
        return Err(format!("the launch did not await its make: {answer:?}"));
    };
    let made = engine
        .run_effect(&place, &effect)
        .ok_or("the make gave no outcome")?;
    engine.conclude(&place, made);
    let held = engine.held(&place).ok_or("no place")?;
    let ready = held
        .effects
        .iter()
        .find(|(_, open)| matches!(open.act, EffectAct::Ready { .. }))
        .map(|(key, _)| key.clone())
        .ok_or("the make's conclusion began no readiness")?;
    Ok((place, ready))
}

/// A launch as flume host takes it over `engine`, each effect it leaves
/// open run beside the place's task and concluded, until an effect that
/// `until` picks is open, which is left to run; the place.
fn launched_to(
    engine: &flume_core::Engine,
    until: impl Fn(&EffectAct) -> bool,
) -> Result<PlaceId, String> {
    let answer = engine.launch(&launch("fix", "one", Some("x")));
    let flume_core::Answer::Awaiting { place, .. } = answer else {
        return Err(format!("the launch did not await its make: {answer:?}"));
    };
    for _ in 0..12 {
        let held = engine.held(&place).ok_or("no place")?;
        if held.effects.values().any(|open| until(&open.act)) {
            return Ok(place);
        }
        let Some(key) = held.effects.keys().next().cloned() else {
            engine.react(&place);
            continue;
        };
        let outcome = engine
            .run_effect(&place, &key)
            .ok_or("an effect gave no outcome")?;
        engine.conclude(&place, outcome);
    }
    Err("the launch never began the effect awaited".into())
}

/// The place driven over `engine` as flume host's task drives it, each
/// effect it leaves open run beside its task and concluded, until an effect
/// that `until` picks is open, which is left to run; its key.
fn driven_to(
    engine: &flume_core::Engine,
    place: &PlaceId,
    until: impl Fn(&EffectAct) -> bool,
) -> Result<String, String> {
    for _ in 0..12 {
        let held = engine.held(place).ok_or("no place")?;
        if let Some((key, _)) = held.effects.iter().find(|(_, open)| until(&open.act)) {
            return Ok(key.clone());
        }
        let Some(key) = held.effects.keys().next().cloned() else {
            engine.react(place);
            continue;
        };
        let outcome = engine
            .run_effect(place, &key)
            .ok_or("an effect gave no outcome")?;
        engine.conclude(place, outcome);
    }
    Err("the place never began the effect awaited".into())
}

/// The key of the place's open effect that `of` picks.
fn open_effect(
    world: &World,
    id: &PlaceId,
    of: impl Fn(&EffectAct) -> bool,
) -> Result<String, String> {
    let held = world.held(id).ok_or("no place")?;
    held.effects
        .iter()
        .find(|(_, effect)| of(&effect.act))
        .map(|(key, _)| key.clone())
        .ok_or_else(|| format!("no such effect open: {:?}", held.effects))
}

/// flume host restarts and reacts to the place, whose events are kept by
/// its id in the store `store`: the outcome `name` of the effect `key` is
/// committed once, naming it, and no effect of the place is left open.
fn run_again_once(world: &World, id: &PlaceId, store: &str, key: &str, name: &str) -> Outcome {
    world.host.restart();
    world.drive_place(id);
    let ended: Vec<&str> = world
        .drive
        .events(store)?
        .iter()
        .filter(|event| event.json()["effect"] == json!(key))
        .map(Event::name)
        .filter(|ended| *ended != "v1.EffectBegun")
        .collect();
    ensure_eq!(
        ended,
        vec![name],
        format!("the outcome of {key}: {:?}", world.drive.names(store))
    );
    ensure!(
        world.held(id).is_none_or(|held| held.effects.is_empty()),
        "an effect left open: {:?}",
        world.held(id).map(|held| held.effects)
    );
    Ok(())
}

fn a_restart_while_a_make_runs(_: &()) -> Outcome {
    let world = World::new();
    // flume stops after the place seam made the worktree and before the
    // place made was committed.
    world
        .drive
        .refuse_next_named("v1.PlaceMade", "flume host stopped");
    // The launch awaits its make, left open.
    let answer = world.engine.launch(&launch("fix", "one", Some("x")));
    ensure!(
        matches!(answer, flume_core::Answer::Awaiting { .. }),
        "the launch: {answer:?}"
    );
    let id = World::id("fix", "one");
    let key = open_effect(&world, &id, |act| *act == EffectAct::Make)?;
    let store = world.store_id(&id);
    let makes = world.place.log.count("make");
    run_again_once(&world, &id, &store, &key, "v1.PlaceMade")?;
    ensure_eq!(
        world.place.log.count("make"),
        makes + 1,
        "the place seam's makes once the make ran again"
    );
    ensure_eq!(
        world.held(&id).map(|held| held.phase),
        Some(Phase::Live),
        "the place once its make ran again"
    );
    ensure!(world.place.exists(&id.0), "no worktree stands");
    ensure!(
        !world.drive.names(&store).contains(&"v1.PlaceRemoved"),
        "the place was undone"
    );
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    Ok(())
}

fn a_restart_while_a_readiness_runs(_: &()) -> Outcome {
    let world = World::new();
    let engine = world.host_engine();
    let (place, effect) = launched_to_its_readiness(&engine)?;
    let store = world.store_id(&place);
    // flume stops after the place seam ran the readiness and before it
    // was committed run.
    world
        .drive
        .refuse_next_named("v1.ReadinessRan", "flume host stopped");
    let ran = engine
        .run_effect(&place, &effect)
        .ok_or("the readiness gave no outcome")?;
    ensure!(!engine.conclude(&place, ran), "the readiness was concluded");
    ensure_eq!(world.place.log.count("ready"), 1, "readiness runs before");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened before");
    run_again_once(&world, &place, &store, &effect, "v1.ReadinessRan")?;
    ensure_eq!(
        world.place.log.count("ready"),
        2,
        "readiness runs, run again once"
    );
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    ensure!(
        world
            .stage_state(&place, "code")
            .is_some_and(|state| state != StageState::NotReached),
        "code once the readiness ran again: {:?}",
        world.stage_state(&place, "code")
    );
    Ok(())
}

fn a_restart_while_an_agent_closes(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let store = world.store_id(&id);
    // flume stops after the terminal closed the agent and before the
    // agent closed was committed.
    world
        .drive
        .refuse_next_named("v1.AgentClosed", "flume host stopped");
    world.engine.stop(&id, true);
    let key = open_effect(&world, &id, |act| matches!(act, EffectAct::Close { .. }))?;
    let agent = World::identity("fix", "one", "code", 1);
    ensure_eq!(world.terminal.log.count("close"), 1, "closes before");
    ensure_eq!(
        world.terminal.state(&agent),
        AgentState::Stopped,
        "the agent its first run closed"
    );
    run_again_once(&world, &id, &store, &key, "v1.AgentClosed")?;
    // Run again, the terminal took the agent its first run closed as
    // closed.
    ensure_eq!(
        world.terminal.log.count("close"),
        2,
        "closes, run again once"
    );
    Ok(())
}

fn a_restart_while_words_are_handed(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let store = world.store_id(&id);
    // The message as flume host's task takes it, its hand left to run
    // beside the task.
    let answer = world.host_engine().message(&id, "go on", None);
    let flume_core::Answer::Awaiting { effect, .. } = answer else {
        return Err(format!("the message did not await its hand: {answer:?}"));
    };
    // flume stops after the words were typed and before their hand was
    // committed.
    let sends = world.terminal.log.count("send");
    world
        .drive
        .refuse_next_named("v1.WordsHanded", "flume host stopped");
    let engine = world.host_engine();
    let outcome = engine
        .run_effect(&id, &effect)
        .ok_or("the hand gave no outcome")?;
    ensure!(!engine.conclude(&id, outcome), "the hand was concluded");
    let typed = world.terminal.log.count("send");
    ensure!(typed > sends, "the words were not typed");
    run_again_once(&world, &id, &store, &effect, "v1.WordsHanded")?;
    ensure_eq!(
        world.terminal.log.count("send"),
        typed,
        "the words typed once run again"
    );
    Ok(())
}

fn a_restart_while_a_prompt_is_sent(_: &()) -> Outcome {
    let world = World::new();
    // flume host's engine launches the place, each effect run beside its
    // task and concluded, until its start's prompt's send is open.
    let engine = world.host_engine();
    let id = launched_to(&engine, |act| matches!(act, EffectAct::Prompt { .. }))?;
    let store = world.store_id(&id);
    let key = open_effect(&world, &id, |act| matches!(act, EffectAct::Prompt { .. }))?;
    // flume stops after the terminal typed the prompt and before its send
    // was committed.
    world
        .drive
        .refuse_next_named("v1.PromptSent", "flume host stopped");
    let outcome = engine
        .run_effect(&id, &key)
        .ok_or("the send gave no outcome")?;
    ensure!(!engine.conclude(&id, outcome), "the send was concluded");
    let typed = world.terminal.log.count("send");
    ensure_eq!(typed, 1, "the prompt's sends before");
    run_again_once(&world, &id, &store, &key, "v1.PromptSent")?;
    ensure_eq!(
        world.terminal.log.count("send"),
        typed,
        "the prompt typed once, run again"
    );
    Ok(())
}

/// The place `id`'s launching command, read as making it, gone.
fn launch_died(world: &World, id: &PlaceId) {
    world.set_phase(
        id,
        Phase::Making {
            by: world.host.another_command(),
        },
    );
    if let Some(Phase::Making { by }) = world.held(id).map(|held| held.phase) {
        world.host.end_command(&by);
    }
}

fn a_restart_while_a_launch_is_undone(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    launch_died(&world, &id);
    let store = world.store_id(&id);
    // flume stops after the worktree and the branch were removed and
    // before the removal was committed; the place's own folder stays.
    world
        .drive
        .refuse_next_named("v1.PlaceRemoved", "flume host stopped");
    world.engine().settle(None);
    let key = open_effect(&world, &id, |act| {
        matches!(act, EffectAct::Remove { undo: true })
    })?;
    ensure!(
        !world.place.exists(&id.0),
        "the worktree after the first run"
    );
    ensure_eq!(world.store.log.count("remove"), 0, "the folder's removals");
    // flume host, as it starts, finds each place with an effect open by
    // what its tables and its folder hold.
    world.host.restart();
    let opened: Vec<PlaceId> = world
        .engine()
        .every_place()
        .into_iter()
        .filter(|held| !held.effects.is_empty())
        .map(|held| held.place.id)
        .collect();
    ensure_eq!(opened, vec![id.clone()], "the places a restart finds open");
    run_again_once(&world, &id, &store, &key, "v1.PlaceRemoved")?;
    ensure!(world.held(&id).is_none(), "the undone place stands");
    ensure_eq!(world.store.log.count("remove"), 1, "the folder's removals");
    Ok(())
}

fn a_refused_undo_waits_for_a_round(_: &()) -> Outcome {
    let world = World::new();
    let id = World::id("fix", "one");
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world
        .place
        .fail_teardown(&id.0, "remove", "the worktree is busy");
    launch_died(&world, &id);
    world.engine().settle(None);
    ensure!(world.held(&id).is_some(), "the place its refused undo left");
    ensure_eq!(
        world.place.log.count("remove"),
        1,
        "the worktree's removals"
    );
    world.place.mend_teardown(&id.0);
    world.engine().settle(None);
    ensure!(
        world.held(&id).is_none(),
        "the place once its undo ran again"
    );
    ensure!(
        !world.place.exists(&id.0),
        "the worktree once its undo ran again"
    );
    Ok(())
}

fn a_restart_while_trust_is_answered(_: &()) -> Outcome {
    let world = World::new();
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_started(&code, Reading::No);
    world.terminal.asks_trust(&code);
    let engine = world.host_engine();
    let id = launched_to(&engine, |act| matches!(act, EffectAct::Trust { .. }))?;
    let store = world.store_id(&id);
    let key = open_effect(&world, &id, |act| matches!(act, EffectAct::Trust { .. }))?;
    // flume stops after the terminal answered and before the answer was
    // committed.
    world
        .drive
        .refuse_next_named("v1.TrustAnswered", "flume host stopped");
    let outcome = engine
        .run_effect(&id, &key)
        .ok_or("the answer gave no outcome")?;
    ensure!(!engine.conclude(&id, outcome), "the answer was concluded");
    ensure_eq!(
        world.terminal.log.count("answer_trust"),
        1,
        "answers before"
    );
    run_again_once(&world, &id, &store, &key, "v1.TrustAnswered")?;
    ensure_eq!(
        world.terminal.log.count("answer_trust"),
        1,
        "the question answered once, run again"
    );
    Ok(())
}

fn a_restart_while_an_outcome_is_confirmed(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    let mut fix = launch("fix", "one", Some("x"));
    fix.recipients = vec!["ops".into()];
    launched(&world.engine.launch(&fix))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    deliver_fix(&world, &id);
    world.settle(&id);
    let store = world.store_id(&id);
    // flume stops after the merge queue took the confirm and before it
    // was committed.
    world
        .drive
        .refuse_next_named("v1.OutcomeConfirmed", "flume host stopped");
    world
        .queue
        .decide(REPOSITORY, "fix/one", flume_fakes::Plan::Land);
    world.settle(&id);
    let key = open_effect(&world, &id, |act| matches!(act, EffectAct::Confirm { .. }))?;
    ensure_eq!(world.queue.log.count("confirm"), 1, "confirms before");
    run_again_once(&world, &id, &store, &key, "v1.OutcomeConfirmed")?;
    // Run again, the merge queue's own record took the confirm its first
    // run made.
    ensure_eq!(
        world.queue.log.count("confirm"),
        2,
        "confirms, run again once"
    );
    Ok(())
}

fn a_restart_while_clues_show(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let id = World::id("fix", "one");
    let store = world.store_id(&id);
    // The agent's asking mark changes the place's clues, a settle begins
    // their show, and flume stops after the terminal showed them and before
    // they were committed shown.
    world.agent.set_asking(
        &World::identity("fix", "one", "code", 1),
        flume_seams::Reading::Yes,
    );
    let engine = world.host_engine();
    engine.settle(Some(&id));
    let key = open_effect(&world, &id, |act| *act == EffectAct::Show)?;
    world
        .drive
        .refuse_next_named("v1.CluesShown", "flume host stopped");
    let shown = engine
        .run_effect(&id, &key)
        .ok_or("the show gave no outcome")?;
    ensure!(!engine.conclude(&id, shown), "the show was concluded");
    let shows = world.terminal.log.count("show");
    run_again_once(&world, &id, &store, &key, "v1.CluesShown")?;
    ensure!(
        world.terminal.log.count("show") > shows,
        "the clues were not shown again"
    );
    Ok(())
}

fn a_restart_while_a_branch_opens(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("train", true, vec![])]);
    // flume stops after the merge queue opened the branch and before the
    // branch opened was committed.
    world
        .drive
        .refuse_next_named("v1.BranchOpened", "flume host stopped");
    let mut spring = launch("train", "spring", None);
    spring.recipients = vec!["ops".into()];
    let _ = world.engine.launch(&spring);
    let id = World::id("train", "spring");
    let key = open_effect(&world, &id, |act| {
        matches!(act, EffectAct::OpenBranch { .. })
    })?;
    let store = world.store_id(&id);
    ensure_eq!(world.queue.log.count("open"), 1, "opens before");
    ensure!(
        world.git.branch_exists(REPOSITORY, "train/spring"),
        "the branch its first run opened"
    );
    run_again_once(&world, &id, &store, &key, "v1.BranchOpened")?;
    // Run again, the merge queue refused the open since the branch
    // stands, and the branch was taken as made.
    ensure_eq!(world.queue.log.count("open"), 2, "opens, run again once");
    ensure_eq!(
        world.held(&id).map(|held| held.phase),
        Some(Phase::Live),
        "the base place once its open ran again"
    );
    Ok(())
}

fn a_restart_while_a_branch_closes(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("train", true, vec![])]);
    // The launch's command stops after its request and before its open
    // began, and flume stops again after the undo's close and before the
    // branch closed was committed.
    world
        .drive
        .refuse_next_named("v1.EffectBegun", "flume host stopped");
    let mut spring = launch("train", "spring", None);
    spring.recipients = vec!["ops".into()];
    refused(&world.engine.launch(&spring))?;
    let id = World::id("train", "spring");
    let store = world.store_id(&id);
    ensure!(
        world.held(&id).is_some_and(|held| held.effects.is_empty()),
        "the launch began an effect"
    );
    // The reaction, as flume host's task takes it, begins the undo's
    // close, the merge queue closes the branch, and flume stops before the
    // branch closed was committed.
    world.host.restart();
    let engine = world.host_engine();
    engine.react(&id);
    let key = open_effect(&world, &id, |act| {
        matches!(act, EffectAct::CloseBranch { .. })
    })?;
    let _ = engine
        .run_effect(&id, &key)
        .ok_or("the close gave no outcome")?;
    ensure_eq!(world.queue.log.count("close"), 1, "closes before");
    // flume host restarts while the close is open, and its reaction runs
    // it again.
    run_again_once(&world, &id, &store, &key, "v1.BranchClosed")?;
    ensure_eq!(
        world.queue.log.count("close"),
        2,
        format!(
            "closes, run again once: {:?} {:?}",
            world.queue.log.calls(),
            world.drive.names(&store)
        )
    );
    ensure!(world.held(&id).is_none(), "the place once undone");
    let names = world.drive.names(&store);
    let begun = names.iter().filter(|n| **n == "v1.EffectBegun").count();
    let ended = names
        .iter()
        .filter(|n| {
            matches!(
                **n,
                "v1.BranchClosed" | "v1.PlaceRemoved" | "v1.EffectFailed"
            )
        })
        .count();
    ensure_eq!(ended, begun, format!("each effect begun ended: {names:?}"));
    Ok(())
}

fn a_restart_while_a_tidy_runs(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let store = world.store_id(&id);
    // flume stops after the tidy's steps and before its end was
    // committed.
    world
        .drive
        .refuse_next_named("v1.TidyEnded", "flume host stopped");
    world.engine.drop_place(&id, true);
    let key = open_effect(&world, &id, |act| *act == EffectAct::Tidy)?;
    let removes = world.place.log.count("remove");
    run_again_once(&world, &id, &store, &key, "v1.TidyEnded")?;
    ensure_eq!(
        world.place.log.count("remove"),
        removes + 1,
        "the place seam's removals once the tidy ran again"
    );
    ensure!(!world.place.exists(&id.0), "the worktree stands");
    Ok(())
}

fn a_start_claimed_in_its_own_task(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(1));
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let one = World::id("fix", "one");
    world.settle(&one);
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    let two = World::id("fix", "two");
    ensure_eq!(
        world.stage_state(&two, "code"),
        Some(StageState::WaitingForRoom),
        "two's code before one lands"
    );
    deliver_fix(&world, &one);
    let tasks = Arc::new(OtherTasks::default());
    let engine = world.host_engine().with_elsewhere(tasks.clone());
    let events = world.version(&two);
    // A round submits one, and the round after reads its landing; each
    // effect of one runs beside its task, its tidy among them.
    for _ in 0..2 {
        engine.settle(Some(&one));
        run_open(&engine, &one);
    }
    ensure!(world.held(&one).is_none(), "the landed place is kept");
    ensure_eq!(
        world.version(&two),
        events,
        "two's events after one's settle"
    );
    ensure!(
        tasks.locations().contains(&two.0),
        "two's task was sent nothing: {:?}",
        tasks.locations()
    );
    // two's own task claims the room, and its start opens there.
    let theirs = Arc::new(OtherTasks::default());
    tasks.run(&world.host_engine().with_elsewhere(theirs.clone()));
    theirs.run(&world.engine());
    ensure!(
        world
            .stage_state(&two, "code")
            .is_some_and(StageState::running),
        "two's code once its task claimed the room: {:?}",
        world.stage_state(&two, "code")
    );
    Ok(())
}

fn a_lapsed_watch_settles_each_place_in_its_own_task(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    let one = fix_begun(&world, "one")?;
    let two = fix_begun(&world, "two")?;
    // two's code delivers, so two is pending, and no caller keeps watch.
    deliver_fix(&world, &two);
    ensure!(world.engine.attended(), "a caller keeps watch");
    let tasks = Arc::new(OtherTasks::default());
    let engine = world.host_engine().with_elsewhere(tasks.clone());
    let events = world.version(&two);
    let raised = engine.priority(&one, 2);
    ensure!(
        raised.refusal().is_none(),
        "the priority was refused: {raised:?}"
    );
    ensure_eq!(world.version(&two), events, "two's events after one's act");
    ensure!(
        tasks.locations().contains(&two.0),
        "two's task was sent no settle: {:?}",
        tasks.locations()
    );
    // two's own task settles it, and its submission begins.
    tasks.run(&world.engine());
    ensure!(
        world.version(&two) > events,
        "two's settle in its own task committed nothing"
    );
    Ok(())
}

fn an_outcome_leads_on(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    let id = fix_begun(&world, "one")?;
    deliver_fix(&world, &id);
    let before = names(&world, &id).len();
    world.drive_place(&id);
    let events = events(&world, &id)?;
    ensure!(
        events[before..].iter().any(|event| {
            event.name() == "v1.EffectBegun" && event.json()["effect"]["act"] == "submit"
        }),
        "the reaction began no submission: {:?}",
        names(&world, &id)
    );
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    Ok(())
}

fn tidied_with_an_end_pending(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let store_id = world.store_id(&id);
    let dropped = world.engine.drop_place(&id, true);
    ensure!(
        dropped.refusal().is_none(),
        "the drop was refused: {dropped:?}"
    );
    world.settle(&id);
    let tidied = world
        .engine
        .every_place()
        .into_iter()
        .find(|held| held.store_id() == Some(store_id.as_str()))
        .ok_or("the store gives the place no more while its end is pending")?;
    ensure!(
        matches!(tidied.phase, Phase::Tidied { .. }),
        "the place is not tidied: {:?}",
        tidied.phase
    );
    world.confirm_all();
    world.engine().settle(None);
    ensure!(
        world
            .engine
            .every_place()
            .iter()
            .all(|held| held.store_id() != Some(store_id.as_str())),
        "the store gives the place once its end was delivered"
    );
    ensure_eq!(
        world.drive.names(&store_id).last().copied(),
        Some("v1.PlaceRemoved"),
        "the place's last event"
    );
    ensure_eq!(
        world.drive.names(&store_id).first().copied(),
        Some("v1.LaunchAsked"),
        "the place's first event, kept"
    );
    Ok(())
}

fn every_place_in_one_store(_: &()) -> Outcome {
    let world = World::new();
    world.git.init("/second", "main");
    world.kinds.set_binding(
        "/second",
        Binding {
            place: Some("trees".into()),
            change: None,
            merge_queue: Some("queue".into()),
        },
    );
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let mut other = launch("fix", "two", Some("x"));
    other.repository = "/second".into();
    launched(&world.engine.launch(&other))?;
    ensure_eq!(world.drive.id(), "flume_local", "the store's id");
    ensure_eq!(world.engine.every_place().len(), 2, "the places it holds");
    Ok(())
}

fn a_stop_short_asked_and_answered(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let who = World::identity("fix", "one", "code", 1);
    let secret = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("no start")?
        .secret
        .value()
        .0
        .clone();
    let said = world.engine().needs(
        &who.to_string(),
        &secret,
        "Which store keeps the rules?",
        StopKind::NeedsAnswer,
    );
    ensure!(said.refusal().is_none(), "the stop-short: {said:?}");
    world.settle(&id);
    let question = |world: &World| -> Result<EndHeld, String> {
        world
            .drive
            .place(&world.store_id(&id))?
            .ok_or("no place")?
            .ends
            .into_iter()
            .find(|end| {
                matches!(&end.of, EndOf::Stage { end, .. } if end.words.as_deref() == Some("Which store keeps the rules?"))
            })
            .ok_or_else(|| "the store gives no question".to_string())
    };
    ensure_eq!(
        question(&world)?.answer,
        None,
        "the question's answer at first"
    );
    let retried = world.answered(world.engine.retry_answering(
        &id,
        Retry::Current,
        Some("Both".into()),
        false,
        &flume_core::Answering {
            key: None,
            by: Some("ops".into()),
        },
    ));
    ensure!(
        retried.refusal().is_none(),
        "the answer was refused: {retried:?}"
    );
    let answer = question(&world)?
        .answer
        .ok_or("the store gives no answer")?;
    ensure_eq!(
        (answer.words.as_str(), answer.by.as_deref()),
        ("Both", Some("ops")),
        "the answer and who gave it"
    );
    Ok(())
}

fn a_statechart_decision(_: &()) -> Outcome {
    let world = World::new();
    let id = super::statecharts::to_decision(&world)?;
    let store_id = world.store_id(&id);
    let chart = |world: &World| -> Result<ChartHeld, String> {
        world
            .drive
            .place(&store_id)?
            .ok_or("no place")?
            .chart
            .ok_or_else(|| "the store gives no statechart".to_string())
    };
    let standing = chart(&world)?;
    ensure!(
        standing
            .decisions
            .iter()
            .any(|decision| decision.region == "main"),
        "the store gives no decision at main: {:?}",
        standing.decisions
    );
    ensure!(
        standing.answers.is_empty(),
        "an answer before any was given"
    );
    let answer = world.engine.answer_decision(&id, "main", "retry", "ops");
    ensure!(
        answer.refusal().is_none(),
        "the answer was refused: {answer:?}"
    );
    let answered = chart(&world)?;
    let given = answered
        .answers
        .iter()
        .find(|given| given.region == "main")
        .ok_or("the store gives no answer at main")?;
    ensure_eq!(
        (given.answer.as_str(), given.by.as_str()),
        ("retry", "ops"),
        "the answer and who gave it"
    );
    ensure!(
        world.drive.names(&store_id).contains(&"v1.AnswerGiven"),
        "no answer's request committed"
    );
    Ok(())
}

fn ends_kept_once(_: &()) -> Outcome {
    let world = World::new();
    let id = fix_begun(&world, "one")?;
    let store_id = world.store_id(&id);
    deliver_fix(&world, &id);
    world.settle(&id);
    world.engine().settle(None);
    world.engine().settle(None);
    let recorded: Vec<String> = world
        .drive
        .events(&store_id)?
        .iter()
        .filter(|event| event.name() == "v1.EndRecorded")
        .filter_map(|event| event.json()["key"].as_str().map(str::to_string))
        .collect();
    // Each key as status gives it: the delivered stage's and the landing's.
    let keys: Vec<String> = world
        .status(&id)?
        .ends
        .iter()
        .filter(|end| {
            matches!(
                &end.end.of,
                EndOf::Stage {
                    state: StageState::Delivered,
                    ..
                } | EndOf::Submission {
                    verdict: Verdict::Landed { .. },
                    ..
                }
            )
        })
        .map(|end| end.key.to_string())
        .collect();
    ensure_eq!(keys.len(), 2, format!("the ends status gives: {keys:?}"));
    for key in &keys {
        ensure_eq!(
            recorded.iter().filter(|recorded| *recorded == key).count(),
            1,
            format!("the end {key} recorded: {recorded:?}")
        );
    }
    Ok(())
}

fn a_refused_place_before_a_good_one(_: &()) -> Outcome {
    let world = World::new();
    let first = fix_begun(&world, "one")?;
    let second = fix_begun(&world, "two")?;
    for (id, name) in [(&first, "one"), (&second, "two")] {
        world
            .terminal
            .kill(&World::identity("fix", name, "code", 1));
        world.settle(id);
    }
    world.drive.refuse_place(
        &world.store_id(&first),
        Some("its folder cannot be written"),
    );
    let refused_answer = world.answered(world.engine.retry(&first, Retry::Current, None, false));
    let reason = refused(&refused_answer)?;
    ensure!(
        reason.contains(&first.0),
        "the refusal names not the first place: {reason}"
    );
    ensure!(
        reason.contains("its folder cannot be written"),
        "the refusal gives not the store's words: {reason}"
    );
    let opens = world.terminal.log.count("open");
    let retried = world.answered(world.engine.retry(&second, Retry::Current, None, false));
    ensure!(
        retried.refusal().is_none(),
        "the second's retry: {retried:?}"
    );
    ensure_eq!(world.terminal.log.count("open"), opens + 1, "agents opened");
    ensure!(
        names(&world, &second).contains(&"v1.RetryAsked"),
        "the second's retry committed nothing"
    );
    Ok(())
}

fn a_place_set_up_by_its_events(_: &()) -> Outcome {
    // A launch over the fakes, its place read by the core once made and
    // before anything that follows its make is committed.
    let launched = World::new();
    let engine = launched.host_engine();
    let answer = engine.launch(&launch("fix", "set", Some("mend it")));
    let flume_core::Answer::Awaiting {
        place: id, effect, ..
    } = answer
    else {
        return Err(format!("the launch did not await its make: {answer:?}"));
    };
    let left: Arc<std::sync::Mutex<Option<HeldState>>> = Arc::default();
    {
        let (drive, left, core, id) = (
            launched.drive.clone(),
            left.clone(),
            Arc::new(launched.engine()),
            id.clone(),
        );
        let after_made = move || {
            *left.lock().expect("the place read") = core.held(&id);
        };
        launched
            .drive
            .before_next_commit(move || drive.before_next_commit(after_made));
    }
    run_beside(&engine, &id, &effect)?;
    let left = left
        .lock()
        .map_err(|why| why.to_string())?
        .take()
        .ok_or("the launch's place was never read once made")?;
    let store = launched.store_id(&id);
    let events = launched.drive.events(&store)?;
    let made = events
        .iter()
        .position(|event| event.name() == "v1.PlaceMade")
        .ok_or("the launch made no place")?;
    let set_up = &events[..=made];
    ensure_eq!(
        set_up.iter().map(Event::name).collect::<Vec<_>>(),
        vec!["v1.LaunchAsked", "v1.EffectBegun", "v1.PlaceMade"],
        "the launch's events once its place was made"
    );
    // A test sets the place up by those events alone, in a world of its
    // own, its materials written first.
    let world = World::new();
    for digest in launched.store.materials(&store) {
        let bytes = launched
            .store
            .material(&store, &digest)
            .ok_or_else(|| format!("no material {digest}"))?;
        world.store.write_material(&store, &bytes)?;
    }
    world.drive.commit(set_up)?;
    let read = world.engine().held(&id).ok_or("the core reads no place")?;
    ensure_eq!(read.phase, Phase::Live, "the place's phase");
    ensure_eq!(read, left, "the place set up by its events");
    Ok(())
}

fn a_places_commits_refused(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    let id = fix_begun(&world, "one")?;
    deliver_fix(&world, &id);
    world.settle(&id);
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    let store_id = world.store_id(&id);
    world.queue.decide(
        REPOSITORY,
        "fix/one",
        flume_fakes::Plan::Fail("check x failed".into()),
    );
    let events = world.drive.names(&store_id).len();
    world
        .drive
        .refuse_place(&store_id, Some("its folder cannot be written"));
    let opens = world.terminal.log.count("open");
    world.settle(&id);
    ensure_eq!(
        world.drive.names(&store_id).len(),
        events,
        "the place's events while its commits are refused"
    );
    ensure_eq!(
        world.terminal.log.count("open"),
        opens,
        "agents opened while its commits are refused"
    );
    world.drive.refuse_place(&store_id, None);
    world.settle(&id);
    ensure!(
        world.drive.names(&store_id).len() > events,
        "the next settle acted on nothing"
    );
    ensure_eq!(
        world.terminal.log.count("open"),
        opens + 1,
        "the fix round's agent, once its commits are taken"
    );
    Ok(())
}
