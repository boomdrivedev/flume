//! Statechart kinds: a launch of one taken or refused for what flume does
//! not bind or run, its stage template's sessions, one tick a settle over
//! evidence read at one head, a stage's end, the run's end and its
//! submission, and a decision answered once
//! (flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition).

use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Act, Answering, Retry, Waits};
use flume_fakes::Plan;
use flume_seams::*;
use std::collections::BTreeMap;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "statechart: a statechart kind launched makes its place, holding its statechart, the text of both templates flume binds and its first state",
            cites: &["2", "21", "175", "176", "223"],
            run: a_statechart_kind_launched,
        },
        Scenario {
            name: "statechart: a kind running one state by the stage template and another by the command template refuses neither template at its launch",
            cites: &["4", "175", "223"],
            run: both_templates_taken,
        },
        Scenario {
            name: "statechart: a place settled twice with nothing changed ticks once to start its stage's session, then fires nothing and performs no effect",
            cites: &["74", "176"],
            run: one_tick_over_one_head,
        },
        Scenario {
            name: "statechart: a region reading a sibling's state moves at the tick after the one the sibling moved in, which the same settle takes",
            cites: &["176"],
            run: a_sibling_sees_a_move_at_the_next_tick,
        },
        Scenario {
            name: "statechart: a kind that lands nothing and whose every region reaches its final state in its launch's own settle is launched, its place over as done and gone, a region that read its sibling's final state having moved first",
            cites: &["114", "176"],
            run: a_launch_that_reaches_its_kinds_end,
        },
        Scenario {
            name: "statechart: a statechart whose transitions fire at every tick is settled again after each tick that fired, and its settle ends within the steps of one settle, the place live and recording no failure",
            cites: &["46", "176"],
            run: a_chart_that_fires_at_every_tick,
        },
        Scenario {
            name: "statechart: a stage of every-file records one session per file its glob matches at the head, in path order, each starting one fresh agent whose identity names its session",
            cites: &["30", "33", "175"],
            run: one_session_per_persona,
        },
        Scenario {
            name: "statechart: a stage entered again records its sessions afresh under entry 2, and those of entry 1 stay as they stood",
            cites: &["175", "176"],
            run: a_stage_entered_again,
        },
        Scenario {
            name: "statechart: a stage's end read passed, sent back or stopped moves its template's region to that final state at that settle's tick, and the kind's transition reading it moves at the next tick, which the same settle takes",
            cites: &["175", "176"],
            run: the_templates_ends,
        },
        Scenario {
            name: "statechart: of three sessions two deliver and the third works on: under all the stage works on, under any it passed at the first delivery and under count:2 at the second, each passed stage's working session ended once quiet",
            cites: &["31", "175"],
            run: a_join_of_all_of_any_and_of_a_count,
        },
        Scenario {
            name: "statechart: a session's found work under its stage's bound sends the stage back, and the stage the kind enters next starts its sessions with the found words, the finding session ended once quiet",
            cites: &["112", "131", "175"],
            run: found_work_sends_the_stage_back_with_its_words,
        },
        Scenario {
            name: "statechart: a session's found work once its stage was sent back as often as its bound ends the stage stopped",
            cites: &["112", "175"],
            run: past_its_bound,
        },
        Scenario {
            name: "statechart: a stage whose rule matches no file at the head ends stopped, and status names the rule and its pattern",
            cites: &["175"],
            run: a_rule_that_matches_no_file,
        },
        Scenario {
            name: "statechart: a stage of three sessions on a host with room for two runs two agents in one place, the third waiting for room and starting once one of the two ends",
            cites: &["30", "70"],
            run: several_agents_in_one_place,
        },
        Scenario {
            name: "statechart: a session that stops short needing an answer leaves the place waiting on it, an answer naming its key reaches the session kept open, and the other session works on",
            cites: &["42", "198"],
            run: a_session_asks_and_is_answered,
        },
        Scenario {
            name: "statechart: a session whose agent goes with nothing delivered and nothing said leaves the place waiting on its caller, whose retry naming the session starts it again with one fresh agent",
            cites: &["45", "49"],
            run: a_lost_session_retried,
        },
        Scenario {
            name: "statechart: a retry naming a session of a stage's entry that is over is refused naming the session of the entry that works, and opens no agent of it",
            cites: &["30", "49", "175"],
            run: a_retry_of_an_entry_that_is_over,
        },
        Scenario {
            name: "statechart: a decision's retry, then a retry with words of the entry the decision ended, runs one agent: the decision's answer starts main.work#2/1, and the older entry's retry, forced or not, is refused naming main.work#2/1 and the retry that runs it",
            cites: &["30", "49", "176"],
            run: a_decisions_retry_then_the_older_entrys,
        },
        Scenario {
            name: "statechart: a retry of the live entry first ends each agent that runs in the place, as a stop does: refused unforced while an earlier entry's agent works on, naming it; forced, that agent and the entry's own kept-open agent end, stopped, before one fresh agent opens",
            cites: &["30", "31", "49", "51", "175"],
            run: a_retry_of_the_live_entry_ends_each_agent_first,
        },
        Scenario {
            name: "statechart: an answer to a decision first ends each agent that runs in the place, as a stop with no force does: refused, recording nothing, while the stopped stage's agent works on, naming it and the forced stop; taken once it is quiet, the agent ended before the answer is recorded",
            cites: &["31", "51", "176"],
            run: an_answer_ends_each_agent_first,
        },
        Scenario {
            name: "statechart: an answer that the decision does not offer is refused naming those that it takes, and ends no agent; one that it offers is taken at the time that the last agent ended",
            cites: &["31", "51", "176"],
            run: an_answer_not_offered_ends_no_agent,
        },
        Scenario {
            name: "statechart: a retry naming a session that waits for room ends its wait, its one fresh run waiting anew with the retry's words alone, and once room frees one agent opens with them",
            cites: &["30", "49", "70", "175"],
            run: a_retry_of_a_waiting_session,
        },
        Scenario {
            name: "statechart: an agent of a passed stage's session working on holds the next stage's session waiting, which starts once that agent is quiet and ended, and counts nothing it committed",
            cites: &["25", "30", "31", "175"],
            run: an_earlier_agent_ended_before_a_later_session_starts,
        },
        Scenario {
            name: "statechart: a session entered while the host has no room counts what the place commits while it waits, delivering on it with no commit of its own, and a commit made before its entry counts not",
            cites: &["25", "70", "175"],
            run: a_session_counts_from_its_entry,
        },
        Scenario {
            name: "statechart: a session's second start, a retry after its first start committed, stopped short and was let go at its time, delivers on the first start's commit",
            cites: &["25", "49", "175"],
            run: a_second_start_delivers_on_the_firsts_commit,
        },
        Scenario {
            name: "statechart: each session reads its own report, `{{file}}` filled with its file, delivered only where its own is committed",
            cites: &["24", "175"],
            run: each_personas_own_report,
        },
        Scenario {
            name: "statechart: a kind whose build delivers and whose test passes, its top region reaching passed, is submitted through the merge queue once, as after a last stage's delivery",
            cites: &["111", "176", "S76"],
            run: persona_passes_and_is_submitted,
        },
        Scenario {
            name: "statechart: a kind that does not land, its last stage manual, each top region final, waits on its caller, whose done makes its work over",
            cites: &["114", "130"],
            run: a_run_that_does_not_land,
        },
        Scenario {
            name: "statechart: a failed submission a final state's transition takes moves the run back to build at the next settle, build's sessions prompted with the merge queue's words, and status gives the submission sent back once",
            cites: &["112", "176"],
            run: a_failure_taken_back_to_a_stage,
        },
        Scenario {
            name: "statechart: a failed submission no transition takes leaves the place waiting on its caller with the merge queue's words, and its retry submits it again",
            cites: &["112", "130"],
            run: a_failure_nothing_takes,
        },
        Scenario {
            name: "statechart: a region at a stopped stage's decision leaves the place waiting on its caller from its standing, and the caller's answer naming the region is applied at the next settle, moving the region to the stage it names",
            cites: &["130", "176"],
            run: a_stopped_stages_decision_answered,
        },
        Scenario {
            name: "statechart: an answer naming a region that carries no decision is refused naming it, and a second answer to a decision standing before a settle is refused naming the answer taken, who gave it and when",
            cites: &["130", "176"],
            run: an_answer_refused,
        },
        Scenario {
            name: "statechart: a place whose readiness failed holds its first stage's sessions waiting on readiness, the place waiting on a retry naming one, which runs readiness again and, once it passes, starts every session",
            cites: &["12", "49", "175"],
            run: sessions_waiting_on_readiness,
        },
        Scenario {
            name: "statechart: a_kind_that_starts_unready: a kind that starts unready starts its first stage's sessions in a place whose readiness failed, each prompt with the failed step and its words, and a retry of that stage runs the readiness again",
            cites: &["12", "49", "175"],
            run: a_kind_that_starts_unready,
        },
        Scenario {
            name: "statechart: a state running a template flume does not bind refuses the launch, nothing made",
            cites: &["4", "175"],
            run: a_template_flume_does_not_bind,
        },
        Scenario {
            name: "statechart: an evidence or an effect flume does not bind refuses the launch naming the atom, nothing made",
            cites: &["4", "178"],
            run: an_atom_flume_does_not_bind,
        },
        Scenario {
            name: "statechart: a rule flume does not bind refuses the launch naming the rule and the state",
            cites: &["4", "175"],
            run: a_rule_flume_does_not_bind,
        },
        Scenario {
            name: "statechart: a stage with no prompt refuses the launch naming the state and its prompt",
            cites: &["4", "175"],
            run: a_stage_with_no_prompt,
        },
        Scenario {
            name: "statechart: a deliverable naming {{file}} on a stage of listed agents refuses the launch naming the state and the part",
            cites: &["4", "27", "175"],
            run: a_file_no_rule_gives,
        },
        Scenario {
            name: "statechart: a stage-template state main.work delivering report:out/notes.md, inside the place, refuses the launch naming the state and the path, nothing made",
            cites: &["4", "24", "175"],
            run: a_statechart_stages_report_inside_the_place,
        },
        Scenario {
            name: "statechart: a join by a count above the agents listed refuses the launch naming the state and its join",
            cites: &["4", "175"],
            run: a_count_above_the_agents_listed,
        },
        Scenario {
            name: "statechart: a statechart kind naming its landing fix is refused naming the field, nothing made",
            cites: &["4", "175"],
            run: a_landing_fix_named,
        },
    ]
}

/// One region `main` running the stage template at `work` with
/// `params`, then final at `done` once it passes; `lands` as given.
pub fn one_stage(lands: bool, machine: &str, transitions: &str) -> String {
    format!(
        r#"[kinds.one]
title = "One stage"
lands = {lands}

[kinds.one.regions.main]
initial = "work"

[kinds.one.regions.main.states.work]
machine = "{machine}"
transitions = [{transitions}]

[kinds.one.regions.main.states.done]
final = true
"#
    )
}

/// The one stage's transitions: on to `done` once it passes.
pub const ON_PASSED: &str = r#"{ when = { final = "passed" }, to = "done" }"#;

/// `one`, its `main.work` a stage of `agents` delivering commits.
pub fn one(text: &str, agents: ChartAgents) -> Kind {
    chart_kind(
        "one",
        text,
        vec![(
            "main.work",
            chart_stage(agents, Deliverable::Commits, "Work on {{brief}}."),
        )],
    )
}

/// A launch of `one` refused, its words, and nothing made: no place, no
/// held state, no agent opened
/// (flume-refuses-a-launch-that-asks-for-more-than-it-runs).
fn refused_whole(world: &World, kind: Kind) -> Result<String, String> {
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    let reason = refused(&world.engine.launch(&launch("one", "a", Some("the work"))))?;
    ensure_eq!(world.place.log.count("make"), 0, "places made");
    ensure_eq!(world.store.events(), 0, "events written");
    ensure!(world.store.places().is_empty(), "held state was left");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    Ok(reason)
}

fn a_statechart_kind_launched(_: &()) -> Outcome {
    let world = World::new();
    let text = one_stage(false, "stage", ON_PASSED);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![one(&text, listed(1))]);
    launched(&world.engine.launch(&launch("one", "a", Some("the work"))))?;
    ensure_eq!(world.place.log.count("make"), 1, "places made");
    let id = World::id("one", "a");
    let held = world.held(&id).ok_or("the place holds no state")?;
    ensure_eq!(held.phase, Phase::Live, "the place's phase");
    ensure_eq!(
        held.place
            .kind
            .statechart
            .as_ref()
            .map(|chart| chart.text.as_str()),
        Some(text.as_str()),
        "the kind's statechart held"
    );
    let chart = held.chart.ok_or("the place holds no statechart")?;
    ensure_eq!(
        chart.template.as_str(),
        flume_core::atoms::TEMPLATES,
        "the text of both templates held"
    );
    ensure!(
        chart.template.contains("[kinds.stage]") && chart.template.contains("[kinds.command]"),
        "the templates held lack one: {}",
        chart.template
    );
    ensure_eq!(
        chart.state.regions.get("main").map(String::as_str),
        Some("work"),
        "the region's state"
    );
    ensure_eq!(
        chart.state.regions.get("main.work.run").map(String::as_str),
        Some("working"),
        "the stage template's region's state"
    );
    ensure!(!chart.over, "the run reads over at its launch");
    ensure_eq!(
        chart.stages.get("main.work").map(|stage| stage.entry),
        Some(1),
        "the stage's entry recorded"
    );
    let session = held
        .stages
        .iter()
        .find(|stage| stage.name == "main.work#1/1")
        .ok_or("the stage's one session was not recorded")?;
    ensure_eq!(held.stages.len(), 1, "sessions recorded");
    let start = session
        .start
        .as_ref()
        .filter(|start| !start.exited())
        .ok_or("the session's start is not live")?;
    ensure_eq!(
        start.identity.stage.as_str(),
        "main.work#1/1",
        "the identity's stage"
    );
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    Ok(())
}

fn both_templates_taken(_: &()) -> Outcome {
    use super::command_stages::{update, update_launch, PARAMS};
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![update()]);
    launched(&world.engine.launch(&update_launch("a", Some(PARAMS))))?;
    let held = world
        .held(&World::id("update", "a"))
        .ok_or("the place holds no state")?;
    ensure!(
        held.failures
            .iter()
            .all(|failure| !failure.contains("template")),
        "a template was refused: {:?}",
        held.failures
    );
    ensure_eq!(
        at(&world, &World::id("update", "a"), "main"),
        Some("move".to_string()),
        "the region's state"
    );
    // A template other than the two is still refused, naming both.
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![one(&one_stage(false, "session", ON_PASSED), listed(1))],
    );
    let reason = refused(&world.engine.launch(&launch("one", "a", Some("the work"))))?;
    ensure!(
        reason.contains("`stage`") && reason.contains("`command`"),
        "the refusal names not both templates: {reason}"
    );
    Ok(())
}

fn one_tick_over_one_head(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![one(&one_stage(false, "stage", ON_PASSED), listed(1))],
    );
    launched(&world.engine.launch(&launch("one", "a", Some("the work"))))?;
    let id = World::id("one", "a");
    let first = world.held(&id).ok_or("the place holds no state")?;
    ensure_eq!(first.stages.len(), 1, "sessions after the launch's tick");
    for settle in 1..=2 {
        world.settle(&id);
        let held = world.held(&id).ok_or("the place holds no state")?;
        ensure_eq!(
            held.chart.as_ref().map(|chart| &chart.state),
            first.chart.as_ref().map(|chart| &chart.state),
            format!("the statechart's state after settle {settle}")
        );
        ensure_eq!(
            held.stages.len(),
            1,
            format!("sessions after settle {settle}")
        );
        ensure_eq!(
            held.stages[0].starts,
            1,
            format!("the session's starts after settle {settle}")
        );
        ensure_eq!(
            world.terminal.log.count("open"),
            1,
            format!("agents opened after settle {settle}")
        );
    }
    Ok(())
}

/// Two regions side by side: `a` moves on at once, and `b` moves once it
/// reads `a` moved, at the next tick.
/// Two regions of which `b` goes on once `a` moved, `b` then standing in `z`
/// as `Z_GOES_ON` or `Z_IS_FINAL` says.
const SIBLINGS: &str = r#"[kinds.pair]
title = "Two regions"

[kinds.pair.regions.a]
initial = "x"

[kinds.pair.regions.a.states.x]
transitions = [{ when = { always = true }, to = "y" }]

[kinds.pair.regions.a.states.y]
final = true

[kinds.pair.regions.b]
initial = "w"

[kinds.pair.regions.b.states.w]
transitions = [{ when = { region = { name = "a", in = ["y"] } }, to = "z" }]

[kinds.pair.regions.b.states.z]
"#;

/// `a` never stands in `x` again, so `b` stays in `z` and its run is not over.
const Z_GOES_ON: &str = r#"transitions = [{ when = { region = { name = "a", in = ["x"] } }, to = "w" }]
"#;

/// `b` is over in `z`, and its run with it.
const Z_IS_FINAL: &str = "final = true\n";

fn a_sibling_sees_a_move_at_the_next_tick(_: &()) -> Outcome {
    let world = World::new();
    let text = format!("{SIBLINGS}{Z_GOES_ON}");
    world
        .kinds
        .set_kinds(REPOSITORY, vec![chart_kind("pair", &text, vec![])]);
    launched(&world.engine.launch(&launch("pair", "a", None)))?;
    let id = World::id("pair", "a");
    let regions = |world: &World| -> Result<(String, String), String> {
        let held = world.held(&id).ok_or("the place holds no state")?;
        let chart = held.chart.ok_or("the place holds no statechart")?;
        let at = |region: &str| chart.state.regions.get(region).cloned().unwrap_or_default();
        Ok((at("a"), at("b")))
    };
    // The launch's settle ticks `a` on, then, settling the place again,
    // ticks `b` on as it reads `a` moved.
    ensure_eq!(
        regions(&world)?,
        ("y".to_string(), "z".to_string()),
        "the regions after the launch's settle"
    );
    world.settle(&id);
    ensure_eq!(
        regions(&world)?,
        ("y".to_string(), "z".to_string()),
        "the regions after the next settle, which fires nothing"
    );
    Ok(())
}

fn a_launch_that_reaches_its_kinds_end(_: &()) -> Outcome {
    let world = World::new();
    let text = format!("{SIBLINGS}{Z_IS_FINAL}");
    world
        .kinds
        .set_kinds(REPOSITORY, vec![chart_kind("pair", &text, vec![])]);
    let status = launched(&world.engine.launch(&launch("pair", "a", None)))?;
    ensure!(
        matches!(
            status.phase,
            Phase::Over {
                over: Over::Done,
                ..
            }
        ),
        "the phase that the launch answered: {:?}",
        status.phase
    );
    ensure!(
        world.held(&World::id("pair", "a")).is_none(),
        "the place stands once its run is over"
    );
    let mut told = vec![];
    for event in world.drive.events() {
        match event {
            Event::TransitionApplied(of) => {
                let at = |of: &v10::RegionState| format!("{} {}", *of.region, *of.state);
                told.push(of.regions.iter().map(at).collect::<Vec<_>>().join(", "));
            }
            Event::V10PlaceEnded(_) => told.push("over".into()),
            _ => {}
        }
    }
    ensure_eq!(
        told,
        ["a x, b w", "a y, b w", "a y, b z", "over"]
            .map(String::from)
            .to_vec(),
        "the regions after each tick, and the place's end"
    );
    Ok(())
}

/// How many steps one settle of a place takes at most, flume-core's
/// bound: every tick of a statechart is one of them.
const SETTLE_STEPS: usize = 64;

/// One region `main` whose states `x` and `y` each move to the other at
/// every tick, so no tick fires nothing.
const EVERY_TICK: &str = r#"[kinds.swing]
title = "A swing"

[kinds.swing.regions.main]
initial = "x"

[kinds.swing.regions.main.states.x]
transitions = [{ when = { always = true }, to = "y" }]

[kinds.swing.regions.main.states.y]
transitions = [{ when = { always = true }, to = "x" }]
"#;

fn a_chart_that_fires_at_every_tick(_: &()) -> Outcome {
    let world = World::new();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![chart_kind("swing", EVERY_TICK, vec![])]);
    launched(&world.engine.launch(&launch("swing", "a", None)))?;
    let id = World::id("swing", "a");
    let ticked = || {
        let events = world.drive.events().into_iter();
        events
            .filter(|event| event.name() == "v10.TransitionApplied")
            .count()
    };
    let before = ticked();
    world.settle(&id);
    let ticks = ticked() - before;
    ensure!(
        ticks > 1 && ticks <= SETTLE_STEPS,
        "one settle ticked {ticks} times, where a tick that fired settles the place again within the {SETTLE_STEPS} steps of a settle"
    );
    let held = world.held(&id).ok_or("the place holds no state")?;
    ensure_eq!(held.phase, Phase::Live, "the place's phase");
    ensure!(
        held.failures.is_empty(),
        "the place recorded failures: {:?}",
        held.failures
    );
    Ok(())
}

fn a_template_flume_does_not_bind(_: &()) -> Outcome {
    let world = World::new();
    let reason = refused_whole(
        &world,
        one(&one_stage(false, "session", ON_PASSED), listed(1)),
    )?;
    ensure!(
        reason.contains("`session`") && reason.contains("one@1"),
        "the refusal names not the kind and the template: {reason}"
    );
    Ok(())
}

fn an_atom_flume_does_not_bind(_: &()) -> Outcome {
    let world = World::new();
    let lamp = r#"{ when = { ev = "lamp.switch", is = "on" }, to = "done" }"#;
    let reason = refused_whole(&world, one(&one_stage(false, "stage", lamp), listed(1)))?;
    ensure!(
        reason.contains("`lamp.switch`"),
        "the refusal names not the evidence: {reason}"
    );
    let world = World::new();
    let effect =
        r#"{ when = { final = "passed" }, to = "done", effects = [{ do = "start_sessions" }] }"#;
    let reason = refused_whole(&world, one(&one_stage(false, "stage", effect), listed(1)))?;
    ensure!(
        reason.contains("`start_sessions`"),
        "the refusal names not the effect: {reason}"
    );
    Ok(())
}

fn a_rule_flume_does_not_bind(_: &()) -> Outcome {
    let world = World::new();
    let rule = ChartAgents::Rule {
        rule: "every-persona-definition".into(),
        pattern: Some("personas/*.md".into()),
        names: Box::default(),
    };
    let reason = refused_whole(&world, one(&one_stage(false, "stage", ON_PASSED), rule))?;
    ensure!(
        reason.contains("`every-persona-definition`") && reason.contains("main.work"),
        "the refusal names not the rule and the state: {reason}"
    );
    Ok(())
}

fn a_stage_with_no_prompt(_: &()) -> Outcome {
    let world = World::new();
    let mut kind = one(&one_stage(false, "stage", ON_PASSED), listed(1));
    if let Some(chart) = kind.statechart.as_mut() {
        chart
            .stages
            .values_mut()
            .for_each(|stage| stage.prompt = None);
    }
    let reason = refused_whole(&world, kind)?;
    ensure!(
        reason.contains("main.work") && reason.contains("prompt"),
        "the refusal names not the state and its prompt: {reason}"
    );
    Ok(())
}

fn a_file_no_rule_gives(_: &()) -> Outcome {
    let world = World::new();
    let mut kind = one(&one_stage(false, "stage", ON_PASSED), listed(2));
    if let Some(chart) = kind.statechart.as_mut() {
        chart.stages.values_mut().for_each(|stage| {
            stage.deliverables = vec![Deliverable::CommittedReport {
                path: "out/{{file}}".into(),
            }]
        });
    }
    let reason = refused_whole(&world, kind)?;
    ensure!(
        reason.contains("main.work") && reason.contains("{{file}}"),
        "the refusal names not the state and the part: {reason}"
    );
    Ok(())
}

/// launching's "A statechart stage's report inside the place": a report
/// lies in the place's own folder, for a statechart stage as for a simple
/// one (a-steps-report-is-written-where-no-gate-reads).
fn a_statechart_stages_report_inside_the_place(_: &()) -> Outcome {
    let world = World::new();
    let mut kind = one(&one_stage(false, "stage", ON_PASSED), listed(1));
    if let Some(chart) = kind.statechart.as_mut() {
        chart.stages.values_mut().for_each(|stage| {
            stage.deliverables = vec![Deliverable::Report {
                path: "out/notes.md".into(),
            }]
        });
    }
    let reason = refused_whole(&world, kind)?;
    ensure!(
        reason.contains("main.work") && reason.contains("report out/notes.md,"),
        "the refusal names not the state and the path: {reason}"
    );
    Ok(())
}

fn a_count_above_the_agents_listed(_: &()) -> Outcome {
    let world = World::new();
    let mut kind = one(&one_stage(false, "stage", ON_PASSED), listed(2));
    if let Some(chart) = kind.statechart.as_mut() {
        chart
            .stages
            .values_mut()
            .for_each(|stage| stage.join = Join::Count(3));
    }
    let reason = refused_whole(&world, kind)?;
    ensure!(
        reason.contains("main.work") && reason.contains("count:3"),
        "the refusal names not the state and its join: {reason}"
    );
    Ok(())
}

fn a_landing_fix_named(_: &()) -> Outcome {
    let world = World::new();
    let mut kind = one(&one_stage(true, "stage", ON_PASSED), listed(1));
    kind.fix = Some("flume/fix@1".into());
    let reason = refused_whole(&world, kind)?;
    ensure!(
        reason.contains("landing_fix") && reason.contains("flume/fix@1"),
        "the refusal names not the field: {reason}"
    );
    Ok(())
}

/// One region `stages` whose `test` runs a session per persona, each
/// delivering its own result, then final at `passed`, or, stopped, at a
/// decision answered `retry` or `drop`.
const PERSONAS: &str = r#"[kinds.persona]
title = "Persona test"

[kinds.persona.regions.stages]
initial = "test"

[kinds.persona.regions.stages.states.test]
machine = "stage"
transitions = [
  { when = { final = "passed" }, to = "passed" },
  { when = { final = "stopped" }, to = "stopped" },
]

[kinds.persona.regions.stages.states.passed]
final = true

[kinds.persona.regions.stages.states.stopped]
decision = { kind = "stalled", answers = ["retry", "drop"] }
transitions = [
  { when = { response = "retry" }, to = "test" },
  { when = { response = "drop" }, to = "dropped" },
]

[kinds.persona.regions.stages.states.dropped]
final = true
"#;

/// `persona`, its `stages.test` a stage of `every-file` over
/// `personas/*.md`, each session committing `results/{{file}}`.
pub fn persona() -> Kind {
    chart_kind(
        "persona",
        PERSONAS,
        vec![(
            "stages.test",
            chart_stage(
                ChartAgents::Rule {
                    rule: "every-file".into(),
                    pattern: Some("personas/*.md".into()),
                    names: Box::default(),
                },
                Deliverable::CommittedReport {
                    path: "results/{{file}}".into(),
                },
                "Test {{file}} as session {{session}}.",
            ),
        )],
    )
}

fn one_session_per_persona(_: &()) -> Outcome {
    let world = World::new();
    world.commit("main", &["personas/a.md", "personas/b.md", "notes/c.md"]);
    world.kinds.set_kinds(REPOSITORY, vec![persona()]);
    launched(&world.engine.launch(&launch("persona", "a", None)))?;
    let id = World::id("persona", "a");
    let held = world.held(&id).ok_or("the place holds no state")?;
    let sessions: Vec<(String, Option<String>, Option<String>)> = held
        .stages
        .iter()
        .map(|stage| {
            (
                stage.name.clone(),
                stage
                    .session
                    .as_ref()
                    .and_then(|session| session.file.clone()),
                stage
                    .start
                    .as_ref()
                    .filter(|start| !start.exited())
                    .map(|start| start.identity.stage.clone()),
            )
        })
        .collect();
    ensure_eq!(
        sessions,
        vec![
            (
                "stages.test#1/1".to_string(),
                Some("personas/a.md".to_string()),
                Some("stages.test#1/1".to_string())
            ),
            (
                "stages.test#1/2".to_string(),
                Some("personas/b.md".to_string()),
                Some("stages.test#1/2".to_string())
            ),
        ],
        "the sessions, their files and their starts' identities"
    );
    ensure_eq!(world.terminal.log.count("open"), 2, "agents opened");
    ensure_eq!(
        held.declared(1).deliverables.clone(),
        vec![Deliverable::CommittedReport {
            path: "results/personas/b.md".into()
        }],
        "the second session's deliverable"
    );
    let identity = World::identity("persona", "a", "stages.test#1/2", 1);
    let prompt = world
        .prompt(&id, &identity)
        .ok_or("the second session was given no prompt")?;
    ensure!(
        prompt.contains("Test personas/b.md as session 2."),
        "the second session's prompt fills not its file and number: {prompt}"
    );
    Ok(())
}

fn a_stage_entered_again(_: &()) -> Outcome {
    let world = World::new();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![build_test(BUILD_TEST, 2, false)]);
    let id = to_test(&world, 1)?;
    stops_short(
        &world,
        ("bt", "a"),
        "main.test#1/1",
        "Again.",
        StopKind::FoundWork,
    )?;
    // Sent back, build entered again and its second entry started.
    settles(&world, &id, 3);
    to_test(&world, 2)?;
    let held = world.held(&id).ok_or("the place holds no state")?;
    ensure_eq!(
        held.stages
            .iter()
            .map(|stage| stage.name.as_str())
            .collect::<Vec<_>>(),
        vec![
            "main.build#1/1",
            "main.test#1/1",
            "main.build#2/1",
            "main.test#2/1"
        ],
        "the sessions of both entries"
    );
    ensure_eq!(
        held.chart
            .as_ref()
            .and_then(|chart| chart.stages.get("main.test"))
            .map(|stage| stage.entry),
        Some(2),
        "the test stage's entry recorded"
    );
    ensure_eq!(
        session(&world, &id, "main.test#1/1"),
        Some((StageState::EndedShort, false)),
        "entry 1's session, as it ended"
    );
    ensure_eq!(
        session(&world, &id, "main.build#1/1"),
        Some((StageState::Delivered, false)),
        "build's entry 1's session, as it ended"
    );
    Ok(())
}

/// The statechart's state of each region of the place, by its path.
pub fn regions(world: &World, id: &PlaceId) -> BTreeMap<String, String> {
    world
        .held(id)
        .and_then(|held| held.chart)
        .map(|chart| chart.state.regions)
        .unwrap_or_default()
}

/// The state the region at `path` holds, or none.
pub fn at(world: &World, id: &PlaceId, path: &str) -> Option<String> {
    regions(world, id).get(path).cloned()
}

/// Settles the place `n` times.
pub fn settles(world: &World, id: &PlaceId, n: usize) {
    for _ in 0..n {
        world.settle(id);
    }
}

/// The session `session` of the place `<kind>--<name>` stops short with
/// `words`, as `kind` says.
pub fn stops_short(
    world: &World,
    (kind_name, name): (&str, &str),
    session: &str,
    words: &str,
    kind: StopKind,
) -> Result<(), String> {
    let id = World::id(kind_name, name);
    let held = world.held(&id).ok_or("the place holds no state")?;
    let start = held
        .stages
        .iter()
        .find(|stage| stage.name == session)
        .and_then(|stage| stage.start.clone())
        .ok_or(format!("the session {session} has no start"))?;
    let answer = world
        .engine
        .needs(&start.identity.to_string(), &start.secret.0, words, kind);
    match answer.refusal() {
        Some(refusal) => Err(format!(
            "the stop-short of {session} was refused: {refusal}"
        )),
        None => Ok(()),
    }
}

/// The session `name`'s state and whether its start is live.
pub fn session(world: &World, id: &PlaceId, name: &str) -> Option<(StageState, bool)> {
    world.held(id)?.stages.into_iter().find_map(|stage| {
        (stage.name == name).then(|| {
            let live = stage.start.as_ref().is_some_and(|start| !start.exited());
            (stage.state, live)
        })
    })
}

/// One region `main` whose stage `work` ends passed, sent back or stopped,
/// each taken to a final state of its own.
const ENDS: &str = r#"[kinds.ends]
title = "A stage's ends"

[kinds.ends.regions.main]
initial = "work"

[kinds.ends.regions.main.states.work]
machine = "stage"
transitions = [
  { when = { final = "passed" }, to = "done" },
  { when = { final = "sent-back" }, to = "back" },
  { when = { final = "stopped" }, to = "halt" },
]

[kinds.ends.regions.main.states.done]
final = true

[kinds.ends.regions.main.states.back]
final = true

[kinds.ends.regions.main.states.halt]
final = true
"#;

fn the_templates_ends(_: &()) -> Outcome {
    for (name, end, after) in [
        ("p", "passed", "done"),
        ("s", "sent-back", "back"),
        ("t", "stopped", "halt"),
    ] {
        let world = World::new();
        let mut stage = chart_stage(listed(1), Deliverable::Commits, "Work.");
        if end == "stopped" {
            stage.send_back_limit = Some(0);
        }
        world.kinds.set_kinds(
            REPOSITORY,
            vec![chart_kind("ends", ENDS, vec![("main.work", stage)])],
        );
        launched(&world.engine.launch(&launch("ends", name, None)))?;
        let id = World::id("ends", name);
        world.settle(&id);
        ensure_eq!(
            session(&world, &id, "main.work#1/1").map(|(state, _)| state),
            Some(StageState::Begun),
            format!("{name}'s session")
        );
        if end == "passed" {
            world.commit(&format!("ends/{name}"), &["work.rs"]);
        } else {
            stops_short(
                &world,
                ("ends", name),
                "main.work#1/1",
                "The parser drops a comment.",
                StopKind::FoundWork,
            )?;
        }
        world.settle(&id);
        ensure_eq!(
            (at(&world, &id, "main.work.run"), at(&world, &id, "main")),
            (Some(end.to_string()), Some(after.to_string())),
            format!("{name}'s regions at the settle its stage ended, the kind's transition taken at its next tick")
        );
    }
    Ok(())
}

/// One region `main` whose stage `work` runs three sessions, each
/// committing its own file, joined as `join`.
fn three_sessions(join: Join) -> Kind {
    let mut stage = chart_stage(
        listed(3),
        Deliverable::CommittedReport {
            path: "out/{{session}}.md".into(),
        },
        "Work.",
    );
    stage.join = join;
    chart_kind(
        "one",
        &one_stage(false, "stage", ON_PASSED),
        vec![("main.work", stage)],
    )
}

fn a_join_of_all_of_any_and_of_a_count(_: &()) -> Outcome {
    for (join, passes_at) in [
        (Join::All, None),
        (Join::Any, Some(1)),
        (Join::Count(2), Some(2)),
    ] {
        let world = World::new();
        world
            .kinds
            .set_kinds(REPOSITORY, vec![three_sessions(join)]);
        launched(&world.engine.launch(&launch("one", "a", None)))?;
        let id = World::id("one", "a");
        world.settle(&id);
        for n in 1..=2 {
            world.commit("one/a", &[&format!("out/{n}.md")]);
            world.settle(&id);
            let passed = passes_at.is_some_and(|at| n >= at);
            ensure_eq!(
                at(&world, &id, "main.work.run"),
                Some(if passed { "passed" } else { "working" }.to_string()),
                format!("the stage under {join} after {n} deliveries")
            );
            if passes_at == Some(n) {
                ensure_eq!(
                    session(&world, &id, "main.work#1/3"),
                    Some((StageState::Stopped, false)),
                    format!("the working session under {join}")
                );
            }
        }
        if passes_at.is_none() {
            ensure_eq!(
                session(&world, &id, "main.work#1/3"),
                Some((StageState::Begun, true)),
                format!("the working session under {join}")
            );
        }
    }
    Ok(())
}

/// One region `main`: `build`, then `test`, which a session's found work
/// sends back to `build` up to its bound, stopping past it.
pub const BUILD_TEST: &str = r#"[kinds.bt]
title = "Build and test"

[kinds.bt.regions.main]
initial = "build"

[kinds.bt.regions.main.states.build]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "test" }]

[kinds.bt.regions.main.states.test]
machine = "stage"
transitions = [
  { when = { final = "passed" }, to = "passed" },
  { when = { final = "sent-back" }, to = "build" },
  { when = { final = "stopped" }, to = "stopped" },
]

[kinds.bt.regions.main.states.passed]
final = true

[kinds.bt.regions.main.states.stopped]
final = true
"#;

/// `bt`, its test stage sent back up to `bound` times.
pub fn build_test(text: &str, bound: u32, lands: bool) -> Kind {
    let build = chart_stage(
        listed(1),
        Deliverable::Commits,
        "Build.{{#words}} {{words}}{{/words}}",
    );
    let mut test = chart_stage(
        listed(1),
        Deliverable::CommittedReport {
            path: "report.md".into(),
        },
        "Test.",
    );
    test.on_fail = Some("build".into());
    test.send_back_limit = Some(bound);
    let mut kind = chart_kind("bt", text, vec![("main.build", build), ("main.test", test)]);
    kind.lands = lands;
    kind
}

/// `bt`'s place `a` run from its launch to its test stage's sessions
/// started at `entry`, build delivering at each entry before it.
pub fn to_test(world: &World, entry: u32) -> Result<PlaceId, String> {
    let id = World::id("bt", "a");
    if world.held(&id).is_none() {
        launched(&world.engine.launch(&launch("bt", "a", None)))?;
    }
    world.settle(&id);
    world.commit("bt/a", &[&format!("build-{entry}.rs")]);
    // The build stage's end, the move to test, and test's sessions started
    // and begun: a stage boundary takes three settles.
    settles(world, &id, 4);
    let test = format!("main.test#{entry}/1");
    ensure_eq!(
        session(world, &id, &test),
        Some((StageState::Begun, true)),
        format!("the session {test}")
    );
    Ok(id)
}

fn found_work_sends_the_stage_back_with_its_words(_: &()) -> Outcome {
    let world = World::new();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![build_test(BUILD_TEST, 2, false)]);
    let id = to_test(&world, 1)?;
    let findings = "The parser drops a trailing comment.";
    stops_short(
        &world,
        ("bt", "a"),
        "main.test#1/1",
        findings,
        StopKind::FoundWork,
    )?;
    world.settle(&id);
    ensure_eq!(
        at(&world, &id, "main.test.run"),
        Some("sent-back".to_string()),
        "the test stage's end"
    );
    let held = world.held(&id).ok_or("the place holds no state")?;
    let chart = held.chart.ok_or("the place holds no statechart")?;
    ensure_eq!(
        chart.stages.get("main.test").map(|stage| stage.send_backs),
        Some(1),
        "the test stage's send-backs"
    );
    ensure_eq!(
        world.sent_backs(),
        vec![(Some("main.build".into()), "later_stage".into(), 1)],
        "the work sent back, as the events say it"
    );
    // The transition alone says which stage found it.
    world.store.restart();
    let chart = world.held(&id).and_then(|held| held.chart);
    ensure_eq!(
        chart.and_then(|chart| chart.stages.get("main.test").map(|stage| stage.send_backs)),
        Some(1),
        "the test stage's send-backs, read from the events"
    );
    ensure_eq!(
        session(&world, &id, "main.test#1/1"),
        Some((StageState::EndedShort, false)),
        "the finding session"
    );
    settles(&world, &id, 2);
    let identity = World::identity("bt", "a", "main.build#2/1", 1);
    let prompt = world
        .prompt(&id, &identity)
        .ok_or("build's second entry was given no prompt")?;
    ensure!(
        prompt.contains(findings),
        "build's second entry's prompt holds not the found words: {prompt}"
    );
    ensure_eq!(
        world
            .held(&id)
            .and_then(|held| held.chart)
            .and_then(|chart| chart.words),
        None,
        "the words held once given"
    );
    Ok(())
}

fn past_its_bound(_: &()) -> Outcome {
    let world = World::new();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![build_test(BUILD_TEST, 1, false)]);
    let id = to_test(&world, 1)?;
    stops_short(
        &world,
        ("bt", "a"),
        "main.test#1/1",
        "Once.",
        StopKind::FoundWork,
    )?;
    // Sent back, build entered again and its second entry started.
    settles(&world, &id, 3);
    to_test(&world, 2)?;
    stops_short(
        &world,
        ("bt", "a"),
        "main.test#2/1",
        "Twice.",
        StopKind::FoundWork,
    )?;
    world.settle(&id);
    ensure_eq!(
        at(&world, &id, "main.test.run"),
        Some("stopped".to_string()),
        "the test stage's end past its bound"
    );
    world.settle(&id);
    ensure_eq!(
        at(&world, &id, "main"),
        Some("stopped".to_string()),
        "the region"
    );
    Ok(())
}

fn a_rule_that_matches_no_file(_: &()) -> Outcome {
    let world = World::new();
    world.commit("main", &["notes/c.md"]);
    world.kinds.set_kinds(REPOSITORY, vec![persona()]);
    launched(&world.engine.launch(&launch("persona", "a", None)))?;
    let id = World::id("persona", "a");
    ensure!(
        world.held(&id).is_some_and(|held| held.stages.is_empty()),
        "a session was recorded"
    );
    world.settle(&id);
    ensure_eq!(
        at(&world, &id, "stages.test.run"),
        Some("stopped".to_string()),
        "the stage's end"
    );
    let status = world.status(&id)?;
    ensure!(
        status
            .failures
            .iter()
            .any(|failure| failure.contains("every-file") && failure.contains("personas/*.md")),
        "status names not the rule and its pattern: {:?}",
        status.failures
    );
    Ok(())
}

/// `one`, its `main.work` a stage of `n` listed sessions, each committing
/// `out/<n>.md`.
pub fn listed_sessions(n: usize) -> Kind {
    let stage = chart_stage(
        listed(n),
        Deliverable::CommittedReport {
            path: "out/{{session}}.md".into(),
        },
        "Work.",
    );
    chart_kind(
        "one",
        &one_stage(false, "stage", ON_PASSED),
        vec![("main.work", stage)],
    )
}

fn several_agents_in_one_place(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(2));
    world.kinds.set_kinds(REPOSITORY, vec![listed_sessions(3)]);
    launched(&world.engine.launch(&launch("one", "a", None)))?;
    let id = World::id("one", "a");
    world.settle(&id);
    ensure_eq!(world.terminal.log.count("open"), 2, "agents opened");
    ensure_eq!(
        session(&world, &id, "main.work#1/3"),
        Some((StageState::WaitingForRoom, false)),
        "the third session"
    );
    world.commit("one/a", &["out/1.md"]);
    world.settle(&id);
    ensure_eq!(
        session(&world, &id, "main.work#1/1"),
        Some((StageState::Delivered, false)),
        "the first session"
    );
    ensure_eq!(world.terminal.log.count("open"), 3, "agents opened");
    ensure!(
        session(&world, &id, "main.work#1/3").is_some_and(|(_, live)| live),
        "the third session did not start once room was made"
    );
    Ok(())
}

fn a_session_asks_and_is_answered(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![listed_sessions(2)]);
    launched(&world.engine.launch(&launch("one", "a", None)))?;
    let id = World::id("one", "a");
    world.settle(&id);
    let question = "Which parser do I mend?";
    stops_short(
        &world,
        ("one", "a"),
        "main.work#1/1",
        question,
        StopKind::NeedsAnswer,
    )?;
    world.settle(&id);
    let waiting = world
        .status(&id)?
        .waiting_on
        .ok_or("the place waits on nobody")?;
    ensure_eq!(
        (
            waiting.act,
            waiting.stage.as_deref(),
            waiting.why,
            waiting.words.as_deref()
        ),
        (
            Act::Retry,
            Some("main.work#1/1"),
            Waits::Answer,
            Some(question)
        ),
        "the move the place waits on"
    );
    ensure!(waiting.open_until.is_some(), "the session is not kept open");
    let key = EndKey::Stage {
        stage: "main.work#1/1".into(),
        start: 1,
        state: StageState::EndedShort,
        answered: 0,
    };
    let answer = world.engine.message_answering(
        &id,
        "The fast one.",
        &Answering {
            key: Some(key),
            by: Some("ops".into()),
            made: None,
            answers: None,
            asks_back: false,
            question: None,
        },
    );
    ensure!(
        answer.refusal().is_none(),
        "the answer was refused: {answer:?}"
    );
    let first = World::identity("one", "a", "main.work#1/1", 1);
    ensure!(
        world
            .terminal
            .sent_to(&first)
            .iter()
            .any(|sent| sent.contains("The fast one.")),
        "the answer did not reach the session"
    );
    ensure_eq!(
        session(&world, &id, "main.work#1/1"),
        Some((StageState::Begun, true)),
        "the session answered"
    );
    ensure_eq!(
        session(&world, &id, "main.work#1/2"),
        Some((StageState::Begun, true)),
        "the other session"
    );
    ensure_eq!(world.terminal.log.count("open"), 2, "agents opened");
    Ok(())
}

fn a_lost_session_retried(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![listed_sessions(2)]);
    launched(&world.engine.launch(&launch("one", "a", None)))?;
    let id = World::id("one", "a");
    world.settle(&id);
    world
        .terminal
        .kill(&World::identity("one", "a", "main.work#1/1", 1));
    world.settle(&id);
    ensure_eq!(
        session(&world, &id, "main.work#1/1"),
        Some((StageState::Lost, false)),
        "the lost session"
    );
    let waiting = world
        .status(&id)?
        .waiting_on
        .ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage.as_deref(), waiting.why),
        (Act::Retry, Some("main.work#1/1"), Waits::Lost),
        "the move the place waits on"
    );
    ensure_eq!(
        at(&world, &id, "main.work.run"),
        Some("working".to_string()),
        "the stage"
    );
    let answer = world
        .engine
        .retry(&id, Retry::Stage("main.work#1/1".into()), None, false);
    ensure!(
        answer.refusal().is_none(),
        "the retry was refused: {answer:?}"
    );
    let held = world.held(&id).ok_or("the place holds no state")?;
    let retried = held
        .stages
        .iter()
        .find(|stage| stage.name == "main.work#1/1")
        .ok_or("the session is gone")?;
    ensure_eq!(retried.starts, 2, "the session's starts");
    ensure!(
        retried
            .start
            .as_ref()
            .is_some_and(|start| !start.exited() && start.n == 2),
        "the session's second start is not live"
    );
    ensure_eq!(
        session(&world, &id, "main.work#1/2"),
        Some((StageState::Begun, true)),
        "the other session"
    );
    ensure_eq!(world.terminal.log.count("open"), 3, "agents opened");
    Ok(())
}

/// `bt`'s place `a` with test's first entry having found work, build
/// entered again: `room` says whether the host has room for its session
/// as it is entered.
fn build_entered_again(world: &World, room: bool) -> Result<PlaceId, String> {
    world
        .kinds
        .set_kinds(REPOSITORY, vec![build_test(BUILD_TEST, 2, false)]);
    let id = to_test(world, 1)?;
    if !room {
        world.host.set_bound(Some(0));
    }
    stops_short(
        world,
        ("bt", "a"),
        "main.test#1/1",
        "The parser drops a trailing comment.",
        StopKind::FoundWork,
    )?;
    settles(world, &id, 3);
    let entered = session(world, &id, "main.build#2/1").map(|(state, _)| state);
    ensure!(
        entered.is_some_and(|state| (state == StageState::WaitingForRoom) != room),
        "build's second entry is {entered:?}"
    );
    Ok(id)
}

fn a_retry_of_an_entry_that_is_over(_: &()) -> Outcome {
    let world = World::new();
    let id = build_entered_again(&world, true)?;
    let opened = world.terminal.log.count("open");
    let answer = world.engine.retry(
        &id,
        Retry::Stage("main.build#1/1".into()),
        Some("Mend the parser.".into()),
        false,
    );
    let refusal = answer
        .refusal()
        .ok_or("the retry of build's first entry was taken")?;
    ensure!(
        refusal.contains("main.build#2/1"),
        "the refusal names not the session of the entry that works: {refusal}"
    );
    ensure_eq!(world.terminal.log.count("open"), opened, "agents opened");
    ensure_eq!(
        session(&world, &id, "main.build#1/1"),
        Some((StageState::Delivered, false)),
        "build's first entry"
    );
    Ok(())
}

/// The names of the sessions of the place whose agent runs, in order.
fn live_sessions(world: &World, id: &PlaceId) -> Vec<String> {
    world
        .held(id)
        .map(|held| {
            held.stages
                .into_iter()
                .filter(|stage| stage.start.as_ref().is_some_and(|start| !start.exited()))
                .map(|stage| stage.name)
                .collect()
        })
        .unwrap_or_default()
}

/// The order of 2026-12-18: `main.work#1/1` stopped and its region at the
/// decision, the caller answers `retry`, and `main.work#2/1` starts; then
/// the caller retries `main.work#1/1` with words. A place runs the agents
/// of one stage entry at a time, so the retry is refused, forced or not,
/// naming the entry that works and the retry that runs it, and opens no
/// agent (a-retry-runs-the-stage-it-names-afresh-with-its-words,
/// a-stop-ends-the-agent-and-nothing-else).
fn a_decisions_retry_then_the_older_entrys(_: &()) -> Outcome {
    let world = World::new();
    let id = to_decision(&world)?;
    let answer = world
        .engine
        .answer_decision(&id, "main", "retry", "planner");
    ensure!(
        answer.refusal().is_none(),
        "the answer was refused: {answer:?}"
    );
    settles(&world, &id, 2);
    ensure_eq!(
        live_sessions(&world, &id),
        vec!["main.work#2/1".to_string()],
        "the agents that run once the decision is answered"
    );
    let opened = world.terminal.log.count("open");
    for force in [false, true] {
        let reason = refused(&world.engine.retry(
            &id,
            Retry::Stage("main.work#1/1".into()),
            Some("Mend the parser.".into()),
            force,
        ))?;
        ensure!(
            reason.contains("main.work#2/1")
                && reason.contains(&format!("flume retry {id} --stage main.work#2/1")),
            "the refusal names not the entry that works and its retry: {reason}"
        );
    }
    settles(&world, &id, 2);
    ensure_eq!(world.terminal.log.count("open"), opened, "agents opened");
    ensure_eq!(
        live_sessions(&world, &id),
        vec!["main.work#2/1".to_string()],
        "the agents that run after the older entry's retries"
    );
    Ok(())
}

/// `bt` under a join of `any`: build passes at its first delivery while
/// `main.build#1/2`'s agent works on, so test's session waits for it. A
/// retry of test's session ends that agent first, as a stop does, only
/// forced; the fresh agent of test's session then opens, and a retry of
/// it while it is kept open for its answer ends it before the next opens.
fn a_retry_of_the_live_entry_ends_each_agent_first(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![any_build_test()]);
    launched(&world.engine.launch(&launch("bt", "a", None)))?;
    let id = World::id("bt", "a");
    world.settle(&id);
    let other = World::identity("bt", "a", "main.build#1/2", 1);
    world.terminal.set_state(&other, AgentState::Working);
    world.commit("bt/a", &["build.rs"]);
    settles(&world, &id, 4);
    ensure_eq!(
        session(&world, &id, "main.test#1/1"),
        Some((StageState::WaitingForRoom, false)),
        "test's session, while build's agent works on"
    );
    let reason = refused(&world.engine.retry(
        &id,
        Retry::Stage("main.test#1/1".into()),
        None,
        false,
    ))?;
    ensure!(
        reason.contains(&other.to_string()) && reason.contains("forced"),
        "the refusal names not build's working agent and the force that ends it: {reason}"
    );
    ensure_eq!(
        live_sessions(&world, &id),
        vec!["main.build#1/2".to_string()],
        "the agents that run after the unforced retry"
    );
    let answer = world
        .engine
        .retry(&id, Retry::Stage("main.test#1/1".into()), None, true);
    ensure!(
        answer.refusal().is_none(),
        "the forced retry was refused: {answer:?}"
    );
    ensure_eq!(
        session(&world, &id, "main.build#1/2"),
        Some((StageState::Stopped, false)),
        "build's working session, ended as a stop ends it"
    );
    ensure_eq!(
        live_sessions(&world, &id),
        vec!["main.test#1/1".to_string()],
        "the agents that run after the forced retry"
    );
    // The live entry's own agent, kept open for its answer, is ended
    // before its fresh agent opens.
    let first = World::identity("bt", "a", "main.test#1/1", 1);
    stops_short(
        &world,
        ("bt", "a"),
        "main.test#1/1",
        "Which parser?",
        StopKind::NeedsAnswer,
    )?;
    world.terminal.set_state(&first, AgentState::Waiting);
    world.settle(&id);
    ensure_eq!(
        session(&world, &id, "main.test#1/1"),
        Some((StageState::EndedShort, true)),
        "test's session, kept open for its answer"
    );
    let answer = world
        .engine
        .retry(&id, Retry::Stage("main.test#1/1".into()), None, false);
    ensure!(
        answer.refusal().is_none(),
        "the retry of the live entry was refused: {answer:?}"
    );
    let second = World::identity("bt", "a", "main.test#1/1", 2);
    let calls = world.terminal.log.calls();
    let closed = calls
        .iter()
        .position(|call| *call == format!("close {first}"))
        .ok_or("the kept agent was not closed")?;
    let opened = calls
        .iter()
        .position(|call| call.starts_with(&format!("open {second} ")))
        .ok_or("no fresh agent opened")?;
    ensure!(
        closed < opened,
        "the fresh agent opened before the kept one closed: {calls:?}"
    );
    ensure_eq!(
        live_sessions(&world, &id),
        vec!["main.test#1/1".to_string()],
        "the agents that run after the live entry's retry"
    );
    Ok(())
}

/// `decide`'s stage stopped while its agent works on: the answer to the
/// decision, which starts the stage's next entry, first ends that agent as
/// a stop with no force does, so it is refused, naming the agent and the
/// forced stop, until the agent is quiet.
fn an_answer_ends_each_agent_first(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![decide()]);
    launched(&world.engine.launch(&launch("decide", "a", None)))?;
    let id = World::id("decide", "a");
    world.settle(&id);
    let first = World::identity("decide", "a", "main.work#1/1", 1);
    stops_short(
        &world,
        ("decide", "a"),
        "main.work#1/1",
        "Stuck.",
        StopKind::FoundWork,
    )?;
    world.terminal.set_state(&first, AgentState::Working);
    settles(&world, &id, 2);
    ensure_eq!(
        at(&world, &id, "main"),
        Some("stopped".to_string()),
        "the region"
    );
    ensure_eq!(
        live_sessions(&world, &id),
        vec!["main.work#1/1".to_string()],
        "the agents that run at the decision"
    );
    let reason = refused(
        &world
            .engine
            .answer_decision(&id, "main", "retry", "planner"),
    )?;
    ensure!(
        reason.contains(&first.to_string()) && reason.contains(&format!("flume stop {id} --force")),
        "the refusal names not the working agent and the forced stop: {reason}"
    );
    ensure_eq!(
        world
            .held(&id)
            .and_then(|held| held.chart)
            .map(|chart| chart.answers.len()),
        Some(0),
        "the answers recorded"
    );
    world.terminal.set_state(&first, AgentState::Waiting);
    let closes = world.terminal.log.count("close");
    let answer = world
        .engine
        .answer_decision(&id, "main", "retry", "planner");
    ensure!(
        answer.refusal().is_none(),
        "the answer was refused: {answer:?}"
    );
    ensure_eq!(
        world.terminal.log.count("close"),
        closes + 1,
        "agents closed by the answer"
    );
    ensure!(
        live_sessions(&world, &id).is_empty(),
        "an agent runs once the answer is taken"
    );
    settles(&world, &id, 2);
    ensure_eq!(
        live_sessions(&world, &id),
        vec!["main.work#2/1".to_string()],
        "the agents that run once the answer is applied"
    );
    Ok(())
}

/// `decide`'s stage stopped, its agent quiet: an answer of two lines, which
/// the decision does not offer, ends no agent and records nothing. The one
/// that it offers ends the agent, which takes a while, and is recorded after
/// that.
fn an_answer_not_offered_ends_no_agent(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![decide()]);
    launched(&world.engine.launch(&launch("decide", "a", None)))?;
    let id = World::id("decide", "a");
    world.settle(&id);
    let first = World::identity("decide", "a", "main.work#1/1", 1);
    stops_short(
        &world,
        ("decide", "a"),
        "main.work#1/1",
        "Stuck.",
        StopKind::FoundWork,
    )?;
    world.terminal.set_state(&first, AgentState::Working);
    settles(&world, &id, 2);
    world.terminal.set_state(&first, AgentState::Waiting);
    // So an answer settles nothing first, and it alone ends the agent.
    world.keep_watch();
    let given = |answer: &str| world.engine.answer_decision(&id, "main", answer, UNNAMED);
    let reason = refused(&given("retry\nand read the parser first"))?;
    ensure!(
        reason.contains("takes retry"),
        "the refusal names not the answer that the decision takes: {reason}"
    );
    ensure_eq!(
        live_sessions(&world, &id),
        vec!["main.work#1/1".to_string()],
        "the agents that run after an answer that is not offered"
    );
    let host = world.host.clone();
    world.store.before_next_write(move || host.advance(7));
    let answer = given("retry");
    ensure!(
        answer.refusal().is_none(),
        "the answer was refused: {answer:?}"
    );
    ensure!(
        live_sessions(&world, &id).is_empty(),
        "an agent runs once the answer is taken"
    );
    let chart = world.held(&id).and_then(|held| held.chart);
    let answers = chart.ok_or("the place holds no statechart")?.answers;
    ensure_eq!(
        answers.iter().map(|given| given.at).collect::<Vec<_>>(),
        vec![world.host.now()],
        "when the answer was given"
    );
    // The decision is asked by its region, of nobody by name, and a caller
    // that named nobody is named by no event.
    let mut said = vec![];
    for event in world.drive.events() {
        let args = event.args();
        match event {
            Event::V10QuestionAsked(of) if of.region_state.is_some() => said.push(vec![
                args["region_state"]["region"].clone(),
                args["stage"].clone(),
                args["addressee"].clone(),
            ]),
            Event::DecisionAnswered(_) | Event::V10QuestionAnswered(_) => {
                said.push(vec![args["answered_by"].clone()]);
            }
            _ => {}
        }
    }
    let none = serde_json::Value::Null;
    ensure_eq!(
        said,
        vec![
            vec!["main".into(), none.clone(), none.clone()],
            vec![none.clone()],
            vec![none],
        ],
        "who was asked and who answered"
    );
    Ok(())
}

/// The brief's forced order: the host's room held so `main.build#1/1`
/// waits, then two retries of it with words. Each ends the wait and makes
/// one fresh run, which waits anew, since the retry's time, with that
/// retry's words; once room frees one agent opens, given the last words
/// and none of the first (each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one).
fn a_retry_of_a_waiting_session(_: &()) -> Outcome {
    let world = World::new();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![build_test(BUILD_TEST, 2, false)]);
    world.host.set_bound(Some(0));
    launched(&world.engine.launch(&launch("bt", "a", None)))?;
    let id = World::id("bt", "a");
    settles(&world, &id, 2);
    ensure_eq!(
        session(&world, &id, "main.build#1/1"),
        Some((StageState::WaitingForRoom, false)),
        "build's session on a full host"
    );
    for words in ["Read the parser first.", "Mend the parser."] {
        world.host.advance(60);
        let answer = world.engine.retry(
            &id,
            Retry::Stage("main.build#1/1".into()),
            Some(words.into()),
            false,
        );
        ensure!(
            answer.refusal().is_none(),
            "the retry was refused: {answer:?}"
        );
        let held = world.held(&id).ok_or("the place holds no state")?;
        let waiting: Vec<(&str, Option<&str>, Option<Seconds>)> = held
            .stages
            .iter()
            .filter(|stage| stage.state == StageState::WaitingForRoom)
            .map(|stage| {
                (
                    stage.name.as_str(),
                    stage.room.as_ref().and_then(|room| room.words.as_deref()),
                    stage.since,
                )
            })
            .collect();
        ensure_eq!(
            waiting,
            vec![("main.build#1/1", Some(words), Some(world.host.now()))],
            "the sessions that wait once retried"
        );
    }
    let status = world.status(&id)?;
    ensure_eq!(
        status.current.as_deref(),
        Some("main.build#1/1"),
        "status's current run"
    );
    world.host.set_bound(None);
    settles(&world, &id, 2);
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    let prompt = world
        .prompt(&id, &World::identity("bt", "a", "main.build#1/1", 1))
        .ok_or("build's session was given no prompt")?;
    ensure!(
        prompt.contains("Mend the parser.") && !prompt.contains("Read the parser first."),
        "build's prompt holds not the last retry's words alone: {prompt}"
    );
    Ok(())
}

/// `bt` whose build runs two sessions joined by any, so it passes at the
/// first delivery while the other works on.
pub fn any_build_test() -> Kind {
    let mut kind = build_test(BUILD_TEST, 2, false);
    if let Some(build) = kind
        .statechart
        .as_mut()
        .and_then(|statechart| statechart.stages.get_mut("main.build"))
    {
        build.agents = listed(2);
        build.join = Join::Any;
    }
    kind
}

fn an_earlier_agent_ended_before_a_later_session_starts(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![any_build_test()]);
    launched(&world.engine.launch(&launch("bt", "a", None)))?;
    let id = World::id("bt", "a");
    world.settle(&id);
    let other = World::identity("bt", "a", "main.build#1/2", 1);
    world.terminal.set_state(&other, AgentState::Working);
    world.commit("bt/a", &["build.rs"]);
    settles(&world, &id, 4);
    ensure_eq!(
        at(&world, &id, "main"),
        Some("test".to_string()),
        "the region, build passed at its first delivery"
    );
    ensure_eq!(
        session(&world, &id, "main.build#1/2"),
        Some((StageState::Begun, true)),
        "build's working session"
    );
    ensure_eq!(
        session(&world, &id, "main.test#1/1"),
        Some((StageState::WaitingForRoom, false)),
        "test's session, while build's agent works on"
    );
    // The working agent commits test's report before it is quiet: test's
    // count has not begun, so the report is not test's.
    world.commit("bt/a", &["report.md"]);
    world.terminal.set_state(&other, AgentState::Waiting);
    settles(&world, &id, 4);
    ensure_eq!(
        session(&world, &id, "main.build#1/2"),
        Some((StageState::Stopped, false)),
        "build's session once its agent was quiet"
    );
    ensure!(
        world.terminal.log.count("close") >= 2,
        "build's working agent was not closed"
    );
    let test = session(&world, &id, "main.test#1/1");
    ensure!(
        test.is_some_and(|(state, live)| live && state != StageState::Delivered),
        "test's session once build's agent ended, its agent making no commit: {test:?}"
    );
    Ok(())
}

fn a_session_counts_from_its_entry(_: &()) -> Outcome {
    for committed in [true, false] {
        let world = World::new();
        let id = build_entered_again(&world, false)?;
        if committed {
            world.commit("bt/a", &["mend.rs"]);
        }
        world.host.set_bound(None);
        settles(&world, &id, 4);
        let build = session(&world, &id, "main.build#2/1");
        if committed {
            ensure_eq!(
                build,
                Some((StageState::Delivered, false)),
                "build's second entry, its agent making no commit after one made while it waited"
            );
        } else {
            ensure!(
                build.is_some_and(|(state, live)| live && state != StageState::Delivered),
                "build's second entry, with no commit since its entry: {build:?}"
            );
        }
    }
    Ok(())
}

fn a_second_start_delivers_on_the_firsts_commit(_: &()) -> Outcome {
    let world = World::new();
    let id = build_entered_again(&world, true)?;
    settles(&world, &id, 2);
    ensure_eq!(
        session(&world, &id, "main.build#2/1"),
        Some((StageState::Begun, true)),
        "build's second entry"
    );
    // The agent commits as it works, then stops short.
    let first = World::identity("bt", "a", "main.build#2/1", 1);
    world.terminal.set_state(&first, AgentState::Working);
    let head = world.commit("bt/a", &["mend.rs"]);
    stops_short(
        &world,
        ("bt", "a"),
        "main.build#2/1",
        "Which comment style do I keep?",
        StopKind::NeedsAnswer,
    )?;
    world.terminal.set_state(&first, AgentState::Waiting);
    world.settle(&id);
    // Its time passes, and the agent kept open for its answer is let go.
    world.host.advance(2 * 60 * 60);
    settles(&world, &id, 2);
    ensure_eq!(
        session(&world, &id, "main.build#2/1"),
        Some((StageState::EndedShort, false)),
        "build's second entry, its agent let go"
    );
    let answer = world.engine.retry(
        &id,
        Retry::Stage("main.build#2/1".into()),
        Some("Keep the line comments.".into()),
        false,
    );
    ensure!(
        answer.refusal().is_none(),
        "the retry was refused: {answer:?}"
    );
    settles(&world, &id, 4);
    let held = world.held(&id).ok_or("the place holds no state")?;
    let build = held
        .stages
        .iter()
        .find(|stage| stage.name == "main.build#2/1")
        .ok_or("the session is gone")?;
    ensure_eq!(build.starts, 2, "the session's starts");
    ensure_eq!(
        build.state,
        StageState::Delivered,
        "the session, its second start making no commit"
    );
    ensure_eq!(
        build.end.as_ref().and_then(|end| end.head.clone()),
        Some(head),
        "the head it delivered at, the first start's commit"
    );
    Ok(())
}

fn each_personas_own_report(_: &()) -> Outcome {
    let world = World::new();
    world.commit("main", &["personas/a.md", "personas/b.md"]);
    world.kinds.set_kinds(REPOSITORY, vec![persona()]);
    launched(&world.engine.launch(&launch("persona", "a", None)))?;
    let id = World::id("persona", "a");
    world.settle(&id);
    world.commit("persona/a", &["results/personas/a.md"]);
    world.settle(&id);
    ensure_eq!(
        session(&world, &id, "stages.test#1/1").map(|(state, _)| state),
        Some(StageState::Delivered),
        "the session for personas/a.md"
    );
    ensure_eq!(
        session(&world, &id, "stages.test#1/2"),
        Some((StageState::Begun, true)),
        "the session for personas/b.md"
    );
    Ok(())
}

/// `bt` landing, its final state `passed` taking a failed submission back
/// to `build` where `back`.
pub fn landing(back: bool) -> Kind {
    let mut text = BUILD_TEST.replace(
        "title = \"Build and test\"\n",
        "title = \"Build and test\"\nlands = true\n",
    );
    if back {
        text = text.replace(
            "[kinds.bt.regions.main.states.passed]\nfinal = true\n",
            "[kinds.bt.regions.main.states.passed]\nfinal = true\ntransitions = [{ when = { ev = \"place.submission\", is = \"failed\" }, to = \"build\" }]\n",
        );
    }
    build_test(&text, 2, true)
}

/// `bt`'s place `a` run to its test stage's delivery and the run's end at
/// `passed`, its submission made in that settle.
pub fn to_passed(world: &World) -> Result<PlaceId, String> {
    let id = to_test(world, 1)?;
    world.commit("bt/a", &["report.md"]);
    world.settle(&id);
    ensure_eq!(
        at(world, &id, "main.test.run"),
        Some("passed".to_string()),
        "the test stage's end"
    );
    world.settle(&id);
    Ok(id)
}

fn persona_passes_and_is_submitted(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Hold]);
    world.kinds.set_kinds(REPOSITORY, vec![landing(false)]);
    let id = to_passed(&world)?;
    ensure_eq!(
        at(&world, &id, "main"),
        Some("passed".to_string()),
        "the top region"
    );
    ensure!(
        world
            .held(&id)
            .and_then(|held| held.chart)
            .is_some_and(|chart| chart.over),
        "the run is not over"
    );
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    settles(&world, &id, 2);
    ensure_eq!(
        world.queue.log.count("submit"),
        1,
        "submissions after two more settles"
    );
    Ok(())
}

fn a_run_that_does_not_land(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![one(&one_stage(false, "stage", ON_PASSED), listed(1))],
    );
    launched(&world.engine.launch(&launch("one", "a", Some("the work"))))?;
    let id = World::id("one", "a");
    world.settle(&id);
    world.commit("one/a", &["work.rs"]);
    settles(&world, &id, 2);
    ensure_eq!(
        at(&world, &id, "main"),
        Some("done".to_string()),
        "the region"
    );
    let waiting = world
        .status(&id)?
        .waiting_on
        .ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage, waiting.why),
        (Act::Done, None, Waits::Delivered),
        "the move the place waits on"
    );
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions");
    let answer = world.engine.done(&id, false);
    ensure!(
        answer.refusal().is_none(),
        "the done was refused: {answer:?}"
    );
    ensure!(
        world.held(&id).is_none_or(|held| matches!(
            held.phase,
            Phase::Over {
                over: Over::Done,
                ..
            } | Phase::Gone { .. }
                | Phase::Tidied { .. }
        )),
        "the place's work is not over"
    );
    Ok(())
}

fn a_failure_taken_back_to_a_stage(_: &()) -> Outcome {
    let world = World::new();
    let words = "check test-x failed";
    world
        .queue
        .plan_submits(vec![Plan::Fail(words.into()), Plan::Hold]);
    world.kinds.set_kinds(REPOSITORY, vec![landing(true)]);
    let id = to_passed(&world)?;
    ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
    world.settle(&id);
    ensure_eq!(
        at(&world, &id, "main"),
        Some("build".to_string()),
        "the region the failure took"
    );
    world.settle(&id);
    let identity = World::identity("bt", "a", "main.build#2/1", 1);
    let prompt = world
        .prompt(&id, &identity)
        .ok_or("build's second entry was given no prompt")?;
    ensure!(
        prompt.contains(words),
        "build's second entry's prompt holds not the merge queue's words: {prompt}"
    );
    let status = world.status(&id)?;
    ensure_eq!(
        status.submission.map(|submission| submission.send_backs),
        Some(1),
        "the submission's goings-back"
    );
    ensure_eq!(
        world.sent_backs(),
        vec![(Some("main.build".into()), "submission".into(), 1)],
        "the work sent back, as the events say it"
    );
    ensure!(status.waiting_on.is_none(), "the place waits on its caller");
    Ok(())
}

fn a_failure_nothing_takes(_: &()) -> Outcome {
    let world = World::new();
    let words = "check test-x failed";
    world
        .queue
        .plan_submits(vec![Plan::Fail(words.into()), Plan::Hold]);
    world.kinds.set_kinds(REPOSITORY, vec![landing(false)]);
    let id = to_passed(&world)?;
    world.settle(&id);
    ensure_eq!(
        at(&world, &id, "main"),
        Some("passed".to_string()),
        "the region"
    );
    let waiting = world
        .status(&id)?
        .waiting_on
        .ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage, waiting.why),
        (Act::Retry, None, Waits::Submission),
        "the move the place waits on"
    );
    ensure!(
        waiting
            .words
            .as_deref()
            .is_some_and(|said| said.contains(words)),
        "the wait gives not the merge queue's words: {:?}",
        waiting.words
    );
    ensure_eq!(world.sent_backs(), vec![], "the work sent back");
    let answer = world.engine.retry(&id, Retry::Submission, None, false);
    ensure!(
        answer.refusal().is_none(),
        "the retry was refused: {answer:?}"
    );
    ensure_eq!(world.queue.log.count("submit"), 2, "submissions");
    Ok(())
}

/// One region `main` whose stage `work`, stopped, stands at a decision
/// answered `retry`, back to `work`, or `drop`.
const DECIDE: &str = r#"[kinds.decide]
title = "A stopped stage's decision"

[kinds.decide.regions.main]
initial = "work"

[kinds.decide.regions.main.states.work]
machine = "stage"
transitions = [
  { when = { final = "passed" }, to = "done" },
  { when = { final = "stopped" }, to = "stopped" },
]

[kinds.decide.regions.main.states.stopped]
decision = { kind = "stalled", answers = ["retry", "drop"] }
transitions = [
  { when = { response = "retry" }, to = "work" },
  { when = { response = "drop" }, to = "dropped" },
]

[kinds.decide.regions.main.states.done]
final = true

[kinds.decide.regions.main.states.dropped]
final = true
"#;

/// `decide`, its one stage stopped by the first work it finds.
pub fn decide() -> Kind {
    let mut stage = chart_stage(listed(1), Deliverable::Commits, "Work.");
    stage.send_back_limit = Some(0);
    chart_kind("decide", DECIDE, vec![("main.work", stage)])
}

/// `decide`'s place `a` launched and its stage stopped, its region at the
/// decision.
pub fn to_decision(world: &World) -> Result<PlaceId, String> {
    world.kinds.set_kinds(REPOSITORY, vec![decide()]);
    let id = World::id("decide", "a");
    if world.held(&id).is_none() {
        launched(&world.engine.launch(&launch("decide", "a", None)))?;
    }
    world.settle(&id);
    stops_short(
        world,
        ("decide", "a"),
        "main.work#1/1",
        "Stuck.",
        StopKind::FoundWork,
    )?;
    settles(world, &id, 2);
    ensure_eq!(
        at(world, &id, "main"),
        Some("stopped".to_string()),
        "the region"
    );
    Ok(id)
}

fn a_stopped_stages_decision_answered(_: &()) -> Outcome {
    let world = World::new();
    let id = to_decision(&world)?;
    let held = world.held(&id).ok_or("the place holds no state")?;
    let standing = held
        .chart
        .as_ref()
        .and_then(|chart| chart.state.entered_at.get("main").copied());
    let waiting = world
        .status(&id)?
        .waiting_on
        .ok_or("the place waits on nobody")?;
    ensure_eq!(
        (
            waiting.act,
            waiting.stage.as_deref(),
            waiting.why,
            waiting.since
        ),
        (Act::Decide, Some("main"), Waits::Decision, standing),
        "the move the place waits on, and since when"
    );
    ensure!(
        waiting
            .words
            .as_deref()
            .is_some_and(|words| words.contains("stalled") && words.contains("retry")),
        "the wait names not the decision and its answers: {:?}",
        waiting.words
    );
    let answer = world.engine.answer_decision(&id, "main", "retry", "ops");
    ensure!(
        answer.refusal().is_none(),
        "the answer was refused: {answer:?}"
    );
    world.settle(&id);
    ensure_eq!(
        at(&world, &id, "main"),
        Some("work".to_string()),
        "the region"
    );
    let chart = world
        .held(&id)
        .and_then(|held| held.chart)
        .ok_or("the place holds no statechart")?;
    ensure_eq!(
        chart
            .answers
            .iter()
            .map(|answer| answer.id.as_str())
            .collect::<Vec<_>>(),
        vec!["main#1"],
        "the answers given"
    );
    ensure!(
        chart.state.applied.contains(&"main#1".to_string()),
        "the answer was not applied"
    );
    ensure!(chart.decisions.is_empty(), "a decision still stands");
    world.settle(&id);
    ensure!(
        session(&world, &id, "main.work#2/1").is_some_and(|(_, live)| live),
        "the stage the answer named did not start again"
    );
    Ok(())
}

fn an_answer_refused(_: &()) -> Outcome {
    let world = World::new();
    world.keep_watch();
    world.kinds.set_kinds(REPOSITORY, vec![decide()]);
    launched(&world.engine.launch(&launch("decide", "a", None)))?;
    let id = World::id("decide", "a");
    let reason = refused(&world.engine.answer_decision(&id, "main", "retry", "ops"))?;
    ensure!(
        reason.contains("main") && reason.contains("no decision"),
        "the refusal names not the region: {reason}"
    );
    to_decision(&world)?;
    let at = world.host.now();
    let answer = world.engine.answer_decision(&id, "main", "retry", "ops");
    ensure!(
        answer.refusal().is_none(),
        "the answer was refused: {answer:?}"
    );
    let reason = refused(
        &world
            .engine
            .answer_decision(&id, "main", "drop", "east/ops"),
    )?;
    ensure!(
        reason.contains("retry") && reason.contains("ops") && reason.contains(&at.to_string()),
        "the refusal names not the answer taken, who gave it and when: {reason}"
    );
    ensure_eq!(
        world
            .held(&id)
            .and_then(|held| held.chart)
            .map(|chart| chart.answers.len()),
        Some(1),
        "the answers given"
    );
    Ok(())
}

fn a_kind_that_starts_unready(_: &()) -> Outcome {
    let world = World::new();
    world
        .place
        .set_readiness(REPOSITORY, &[("toolchain", false, "offline")]);
    let kind = Kind {
        starts_unready: true,
        ..listed_sessions(2)
    };
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    launched(&world.engine.launch(&launch("one", "a", None)))?;
    let id = World::id("one", "a");
    let prompt = |index: usize| {
        let held = world.held(&id)?;
        Some(held.stages.get(index)?.start.as_ref()?.prompt.text.clone())
    };
    let failed = "The place's readiness failed at toolchain: offline";
    for index in 0..2 {
        let prompt = prompt(index).ok_or("a session did not start")?;
        ensure!(
            prompt.contains(failed),
            "session {index}'s prompt: {prompt}"
        );
    }
    ensure_eq!(world.place.log.count("ready"), 1, "readiness runs");
    world
        .place
        .set_readiness(REPOSITORY, &[("toolchain", true, "installed")]);
    let held = world.held(&id).ok_or("no place")?;
    let start = held.stages[0].start.as_ref().ok_or("no start")?;
    world.terminal.kill(&start.identity);
    world.settle(&id);
    let first = Retry::Stage("main.work#1/1".into());
    let answer = world.engine.retry(&id, first, None, false);
    ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
    ensure_eq!(world.place.log.count("ready"), 2, "readiness runs");
    let prompt = prompt(0).ok_or("the retried session did not start")?;
    ensure!(!prompt.contains(failed), "the retry's prompt: {prompt}");
    Ok(())
}

fn sessions_waiting_on_readiness(_: &()) -> Outcome {
    let world = World::new();
    world
        .place
        .set_readiness(REPOSITORY, &[("toolchain", false, "offline")]);
    world.kinds.set_kinds(REPOSITORY, vec![listed_sessions(2)]);
    launched(&world.engine.launch(&launch("one", "a", None)))?;
    let id = World::id("one", "a");
    for n in 1..=2 {
        ensure_eq!(
            session(&world, &id, &format!("main.work#1/{n}")),
            Some((StageState::WaitingOnReadiness, false)),
            format!("session {n}")
        );
    }
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    let waiting = world
        .status(&id)?
        .waiting_on
        .ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage.as_deref(), waiting.why),
        (Act::Retry, Some("main.work#1/1"), Waits::Unready),
        "the move the place waits on"
    );
    world
        .place
        .set_readiness(REPOSITORY, &[("toolchain", true, "installed")]);
    let answer = world
        .engine
        .retry(&id, Retry::Stage("main.work#1/1".into()), None, false);
    ensure!(
        answer.refusal().is_none(),
        "the retry was refused: {answer:?}"
    );
    world.settle(&id);
    ensure_eq!(world.terminal.log.count("open"), 2, "agents opened");
    for n in 1..=2 {
        ensure!(
            session(&world, &id, &format!("main.work#1/{n}")).is_some_and(|(_, live)| live),
            "session {n} did not start once readiness passed"
        );
    }
    Ok(())
}
