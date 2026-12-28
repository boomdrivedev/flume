//! A place whose kind lands nothing: over at its kind's end with no caller's
//! word, in both kind formats, and kept for that word where its last stage is
//! manual
//! (a-places-work-is-over-only-when-its-own-branch-landed-or-its-caller-dropped-it-or-declared-it-done,
//! a-stages-end-takes-the-policy-auto-or-manual). An end that asks something of
//! its caller is not the kind's end, so the place waits there; a kind that
//! lands is submitted; and a place that waited at its end under an earlier
//! version of flume is over at the next one's first settle.

use super::command_stages::{
    command_stage, exits, launcher_says, update_launch, update_of, MOVE, PARAMS, UPDATE,
};
use super::end_delivery::{collected, end_keyed};
use super::statecharts::{decide, one, one_stage, settles, stops_short, ON_PASSED};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::Answer;
use flume_fakes::Plan;
use flume_seams::*;

/// Every scenario of a place whose kind lands nothing.
pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "lands nothing: a place of either format whose kind lands nothing is over as done once it reached its kind's end, with no caller's word: it is submitted nowhere and removed, its branch is kept and its stage's end stays pending for its recipient",
            cites: &["114", "130"],
            run: a_good_end,
        },
        Scenario {
            name: "lands nothing: a place of either format whose stage's agent is lost waits on its caller for a retry and stands",
            cites: &["114", "130"],
            run: a_bad_end,
        },
        Scenario {
            name: "lands nothing: a place of either format whose agent asks a question waits on its caller for the answer and stands",
            cites: &["114", "130"],
            run: a_question,
        },
        Scenario {
            name: "lands nothing: a command stage's failure that no transition takes leaves its place waiting on its caller",
            cites: &["114", "130", "224"],
            run: a_failure_that_nothing_takes,
        },
        Scenario {
            name: "lands nothing: a place at a decision waits on its answer, and is over as done once the answer takes it to a final state",
            cites: &["114", "130", "176"],
            run: a_decision,
        },
        Scenario {
            name: "lands nothing: a place of either format whose last stage is manual waits at its kind's end on its caller, whose done makes its work over",
            cites: &["114", "130"],
            run: a_manual_end,
        },
        Scenario {
            name: "lands nothing: a place of either format whose last stage is manual waits on its caller for the answer of a question, never for its done",
            cites: &["114", "130"],
            run: a_question_of_a_manual_stage,
        },
        Scenario {
            name: "lands nothing: a place of either format whose kind lands is submitted at its kind's end and is over at no settle before its landing",
            cites: &["66", "114"],
            run: a_kind_that_lands,
        },
        Scenario {
            name: "lands nothing: a place of either format that waited at its kind's end under an earlier version of flume is over as done at the first settle over the host",
            cites: &["114", "130"],
            run: a_place_that_waited_before,
        },
        Scenario {
            name: "lands nothing: a command stage that exits 0 with nothing committed, whose kind takes the exit 0 to its final state, delivers, and its place is over as done",
            cites: &["114", "224"],
            run: a_command_that_makes_no_commit,
        },
        Scenario {
            name: "lands nothing: a place of either format dropped once its stage delivered, before a settle read it, ends dropped and never done",
            cites: &["52", "114"],
            run: a_drop_at_its_end,
        },
    ]
}

/// The two kinds that the scenarios run, of one stage that delivers commits
/// and landing where `lands`: `notes` of the simple format, and `one` of the
/// statechart format; each with its stage's name in the held state. Their last
/// stage is auto unless `manual`.
fn kinds(lands: bool, manual: bool) -> [(Kind, &'static str); 2] {
    let work = stage("work", Some(Deliverable::Commits), "{{brief}} {{needs}}");
    let simple = kind("notes", lands, vec![work]);
    let chart = one(&one_stage(lands, "stage", ON_PASSED), listed(1));
    [(simple, "work"), (chart, "main.work#1/1")].map(|(kind, stage)| match manual {
        true => (kind, stage),
        false => (ends_by_itself(kind), stage),
    })
}

/// The place `a` of `kind` launched for `ops` and its stage begun.
fn begun(world: &World, kind: &Kind) -> Result<PlaceId, String> {
    world.kinds.set_kinds(REPOSITORY, vec![kind.clone()]);
    let mut of = launch(&kind.name, "a", Some("the work"));
    of.recipients = vec!["ops".into()];
    launched(&world.engine.launch(&of))?;
    let id = World::id(&kind.name, "a");
    world.settle(&id);
    Ok(id)
}

/// The stage of the place `a` of `kind` delivers its commit, and the place is
/// settled.
fn delivers(world: &World, id: &PlaceId, kind: &Kind) {
    world.commit(&format!("{}/a", kind.name), &["work.md"]);
    settles(world, id, 3);
}

/// The place `id` is over as done, by no act of a caller's, submitted nowhere
/// and removed.
fn over_by_itself(world: &World, id: &PlaceId) -> Outcome {
    let end = end_keyed(world, id, "over/done")?;
    let words = flume_core::what_ended(&end.end.of);
    ensure!(
        words.contains("its run reached its kind's end") && !words.contains("caller"),
        "the words of {id}'s end: {words}"
    );
    ensure!(world.held(id).is_none(), "{id} stands");
    ensure_eq!(
        world.place.log.of("remove"),
        vec![format!("remove {}", id.0)],
        "the removes"
    );
    ensure_eq!(world.queue.log.count("submit"), 0, "submissions");
    Ok(())
}

/// The place `id` stands and waits on its caller for `why`.
fn waits(world: &World, id: &PlaceId, why: Waits) -> Outcome {
    ensure_eq!(
        world.held(id).map(|held| held.phase),
        Some(Phase::Live),
        format!("{id}'s phase")
    );
    let on = world
        .status(id)?
        .waiting_on
        .ok_or(format!("{id} waits on nobody"))?;
    ensure_eq!(on.why, why, format!("what {id} waits for"));
    ensure_eq!(world.place.log.count("remove"), 0, "removes");
    Ok(())
}

fn a_good_end(_: &()) -> Outcome {
    for (kind, stage) in kinds(false, false) {
        let world = World::new();
        let id = begun(&world, &kind)?;
        delivers(&world, &id, &kind);
        over_by_itself(&world, &id)?;
        let branch = format!("{}/a", kind.name);
        ensure!(
            world.git.branch_head(REPOSITORY, &branch).is_some(),
            "the branch {branch}, which holds a commit, is gone"
        );
        let inbox = collected(&world.engine().inbox("ops", None, true))?;
        ensure!(
            inbox.contains(&format!("{}--a {stage} delivered", kind.name)),
            "what ops collected once the place went: {inbox:?}"
        );
    }
    Ok(())
}

fn a_bad_end(_: &()) -> Outcome {
    for (kind, stage) in kinds(false, false) {
        let world = World::new();
        let id = begun(&world, &kind)?;
        world
            .terminal
            .kill(&World::identity(&kind.name, "a", stage, 1));
        settles(&world, &id, 3);
        waits(&world, &id, Waits::Lost)?;
    }
    Ok(())
}

fn a_question(_: &()) -> Outcome {
    asks(false)
}

fn a_question_of_a_manual_stage(_: &()) -> Outcome {
    asks(true)
}

/// The stage of a place of each format asks its caller a question.
fn asks(manual: bool) -> Outcome {
    for (kind, stage) in kinds(false, manual) {
        let world = World::new();
        let id = begun(&world, &kind)?;
        let of = (kind.name.as_str(), "a");
        stops_short(&world, of, stage, "Which notes?", StopKind::NeedsAnswer)?;
        settles(&world, &id, 3);
        waits(&world, &id, Waits::Answer)?;
    }
    Ok(())
}

/// update@1 landing nothing, its move taking `transitions` alone.
fn moving(transitions: &str) -> Kind {
    let text = UPDATE.replace("lands = true", "lands = false").replacen(
        r#"  { when = { final = "passed" }, to = "passed" },
  { when = { final = "failed" }, to = "fix" },
"#,
        transitions,
        1,
    );
    let program = CommandProgram::Repository(MOVE.into());
    ends_by_itself(update_of(&text, command_stage(program, &[], None)))
}

/// The place `a` of `kind`, an update, launched for `ops`, its move exiting
/// `code` with nothing committed.
fn moved(world: &World, kind: Kind, code: i32) -> Result<PlaceId, String> {
    world.kinds.set_kinds(REPOSITORY, vec![kind]);
    let mut of = update_launch("a", Some(PARAMS));
    of.recipients = vec!["ops".into()];
    launched(&world.engine.launch(&of))?;
    let id = World::id("update", "a");
    launcher_says(world, "a", 1, 1, true);
    exits(world, "a", 1, 1, code);
    settles(world, &id, 3);
    Ok(id)
}

fn a_failure_that_nothing_takes(_: &()) -> Outcome {
    let world = World::new();
    let passed = r#"  { when = { final = "passed" }, to = "passed" },
"#;
    let id = moved(&world, moving(passed), 3)?;
    waits(&world, &id, Waits::Failed)
}

fn a_command_that_makes_no_commit(_: &()) -> Outcome {
    let world = World::new();
    let exit_0 = r#"  { when = { final = "passed" }, to = "passed" },
  { when = { ev = "stage.exit", is = 0 }, to = "passed" },
"#;
    let id = moved(&world, moving(exit_0), 0)?;
    over_by_itself(&world, &id)?;
    let ended = end_keyed(&world, &id, "stage/main.move#1/1/1/delivered")?;
    ensure_eq!(
        flume_core::what_ended(&ended.end.of),
        "main.move#1/1 exited with 0, went to passed".to_string(),
        "the move's end"
    );
    Ok(())
}

fn a_decision(_: &()) -> Outcome {
    let world = World::new();
    let id = begun(&world, &ends_by_itself(decide()))?;
    let of = ("decide", "a");
    let found = StopKind::FoundWork;
    stops_short(&world, of, "main.work#1/1", "Stuck.", found)?;
    settles(&world, &id, 3);
    waits(&world, &id, Waits::Decision)?;
    let answer = world.engine.answer_decision(&id, "main", "drop", "ops");
    ensure!(
        answer.refusal().is_none(),
        "the answer was refused: {answer:?}"
    );
    settles(&world, &id, 3);
    over_by_itself(&world, &id)
}

fn a_manual_end(_: &()) -> Outcome {
    for (kind, _) in kinds(false, true) {
        let world = World::new();
        let id = begun(&world, &kind)?;
        delivers(&world, &id, &kind);
        waits(&world, &id, Waits::Delivered)?;
        let answer = world.engine.done(&id, false);
        ensure!(
            matches!(answer, Answer::Acted { .. }),
            "the done of {id} answered {answer:?}"
        );
        end_keyed(&world, &id, "over/done")?;
        ensure!(world.held(&id).is_none(), "{id} stands once it is done");
    }
    Ok(())
}

fn a_kind_that_lands(_: &()) -> Outcome {
    for (kind, _) in kinds(true, false) {
        let world = World::new();
        world.queue.plan_submits(vec![Plan::Hold]);
        let id = begun(&world, &kind)?;
        delivers(&world, &id, &kind);
        ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
        ensure_eq!(
            world.held(&id).map(|held| held.phase),
            Some(Phase::Live),
            format!("{id}'s phase while its submission is open")
        );
        ensure!(
            end_keyed(&world, &id, "over/done").is_err(),
            "{id} is over before its landing"
        );
    }
    Ok(())
}

/// An earlier version of flume had each place of a kind that lands nothing
/// wait for its caller's done, and kept no policy of a statechart's stage. So
/// the place is brought to its end as a manual one, and its stages are then
/// read as that version kept them.
fn a_place_that_waited_before(_: &()) -> Outcome {
    for (kind, _) in kinds(false, true) {
        let world = World::new();
        let id = begun(&world, &kind)?;
        delivers(&world, &id, &kind);
        waits(&world, &id, Waits::Delivered)?;
        world.store.again(&id, |held| {
            held.place.kind = ends_by_itself(held.place.kind.clone());
            for stage in &mut held.stages {
                if let Some(session) = &mut stage.session {
                    session.declared.policy = Policy::Auto;
                }
            }
        });
        let answer = world.engine().settle_every(60);
        ensure!(
            matches!(&answer, Answer::Settled { places, .. } if places.contains(&id)),
            "the first settle over the host left {id} alone: {answer:?}"
        );
        world.engine().settle(None);
        over_by_itself(&world, &id)?;
    }
    Ok(())
}

fn a_drop_at_its_end(_: &()) -> Outcome {
    for (kind, _) in kinds(false, false) {
        let world = World::new();
        let id = begun(&world, &kind)?;
        world.commit(&format!("{}/a", kind.name), &["work.md"]);
        let answer = world.engine.drop_place(&id, false);
        ensure!(
            matches!(answer, Answer::Acted { .. }),
            "the drop of {id} answered {answer:?}"
        );
        end_keyed(&world, &id, "over/dropped")?;
        ensure!(
            end_keyed(&world, &id, "over/done").is_err(),
            "{id} ended done as its caller dropped it"
        );
    }
    Ok(())
}
