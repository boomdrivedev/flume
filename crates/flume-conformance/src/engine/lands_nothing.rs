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
use super::question_moves::question;
use super::statecharts::{decide, one, one_stage, settles, stops_short, ON_PASSED};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::machine::materials;
use flume_core::{Answer, Retry};
use flume_fakes::{FakeDriveStore, Plan};
use flume_seams::host_store::Event as HostEvent;
use flume_seams::*;
use serde_json::Value;
use std::collections::BTreeMap;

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
            name: "lands nothing: a place of either format, and one whose last stage is a command, that stalled at its kind's end under an earlier version of flume is over as done once flume host's clock rings for it at the first look, also where no store holds the exit of its agent",
            cites: &["114", "130"],
            run: a_stalled_place_that_the_clock_rings_for,
        },
        Scenario {
            name: "lands nothing: a place of either format whose stage's end an earlier version of flume wrote, and no wait after it, is over as done at the first settle over the host",
            cites: &["114", "130"],
            run: a_place_with_no_wait_before,
        },
        Scenario {
            name: "lands nothing: a command stage that exits 0 with nothing committed, whose kind takes the exit 0 to its final state, delivers, and its place is over as done",
            cites: &["114", "224"],
            run: a_command_that_makes_no_commit,
        },
        Scenario {
            name: "lands nothing: a command stage that fails, whose kind takes the failure to its final state, ends its place, and the last line that its recipient, its status and its line give names the failure and never says done",
            cites: &["114", "224"],
            run: a_failure_that_ends_the_kind,
        },
        Scenario {
            name: "lands nothing: a place of either format dropped once its stage delivered, before a settle read it, ends dropped and never done",
            cites: &["52", "114"],
            run: a_drop_at_its_end,
        },
        Scenario {
            name: "lands nothing: the last words of a place's last stage are in its drive's store before the place is over: a drive out of reach at that moment gets them later, before the place's end, and a store that refused them has them before the place goes",
            cites: &["114", "130"],
            run: last_words_before_the_place_goes,
        },
        Scenario {
            name: "lands nothing: a stage that asked and that its caller finished, wanting nothing more, is a good end: a place of either format whose kind lands nothing is over as done, its last stage auto or manual, and one that lands or has another stage goes on",
            cites: &["109", "114"],
            run: finished_on_its_question,
        },
        Scenario {
            name: "lands nothing: a place of either format whose agent does not end at the finish of its question is over once a settle ended that agent",
            cites: &["109", "114"],
            run: a_finished_agent_that_lives,
        },
        Scenario {
            name: "lands nothing: a place of either format whose stage flume ended for its quiet agent asks, its question taking retry and drop, and is over at no settle: a retry that delivers makes it done, and a drop dropped",
            cites: &["44", "114", "130"],
            run: ended_by_flume_itself,
        },
        Scenario {
            name: "lands nothing: a place of either format dropped while its drive is out of reach goes, and the drive gets its last stage's last words later, and then the drop",
            cites: &["52", "114"],
            run: a_drop_while_last_words_wait,
        },
    ]
}

/// The two kinds that the scenarios run, of one stage that delivers commits
/// and landing where `lands`: `notes` of the simple format, and `one` of the
/// statechart format; each with its stage's name in the held state. Their last
/// stage is auto unless `manual`.
pub(super) fn kinds(lands: bool, manual: bool) -> [(Kind, &'static str); 2] {
    let work = stage("work", Some(Deliverable::Commits), "{{brief}} {{needs}}");
    let simple = kind("notes", lands, vec![work]);
    let chart = one(&one_stage(lands, "stage", ON_PASSED), listed(1));
    [(simple, "work"), (chart, "main.work#1/1")].map(|(kind, stage)| match manual {
        true => (kind, stage),
        false => (ends_by_itself(kind), stage),
    })
}

/// The place `a` of `kind` launched for `ops` and its stage begun.
pub(super) fn begun(world: &World, kind: &Kind) -> Result<PlaceId, String> {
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
pub(super) fn delivers(world: &World, id: &PlaceId, kind: &Kind) {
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
pub(super) fn waits(world: &World, id: &PlaceId, why: Waits) -> Outcome {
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
    ends_by_itself(moving_for_a_word(transitions))
}

/// [`moving`], each stage of it manual.
fn moving_for_a_word(transitions: &str) -> Kind {
    let text = UPDATE.replace("lands = true", "lands = false").replacen(
        r#"  { when = { final = "passed" }, to = "passed" },
  { when = { final = "failed" }, to = "fix" },
"#,
        transitions,
        1,
    );
    let program = CommandProgram::Repository(MOVE.into());
    update_of(&text, command_stage(program, &[], None))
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

/// The transitions that take a move's exit 0 to the final state.
const EXIT_0: &str = r#"  { when = { final = "passed" }, to = "passed" },
  { when = { ev = "stage.exit", is = 0 }, to = "passed" },
"#;

fn a_command_that_makes_no_commit(_: &()) -> Outcome {
    let world = World::new();
    let id = moved(&world, moving(EXIT_0), 0)?;
    over_by_itself(&world, &id)?;
    let ended = end_keyed(&world, &id, "stage/main.move#1/1/1/delivered")?;
    ensure_eq!(
        flume_core::what_ended(&ended.end.of),
        "main.move#1/1 exited with 0, went to passed".to_string(),
        "the move's end"
    );
    Ok(())
}

/// The transitions that take a move's failure to the final state.
const FAILED: &str = r#"  { when = { final = "passed" }, to = "passed" },
  { when = { final = "failed" }, to = "passed" },
"#;

fn a_failure_that_ends_the_kind(_: &()) -> Outcome {
    let world = World::new();
    let id = moved(&world, moving(FAILED), 2)?;
    ensure!(world.held(&id).is_none(), "{id} stands");
    end_keyed(&world, &id, "stage/main.move#1/1/1/failed")?;
    let over = end_keyed(&world, &id, "over/done")?;
    let last = flume_core::what_ended(&over.end.of);
    ensure!(
        last.starts_with("its run failed: `main.move#1/1` exited with 2; its output is at "),
        "the words of {id}'s end: {last}"
    );
    let status = world.status(&id)?;
    ensure_eq!(
        status.ends.last().map(|end| end.key.to_string()),
        Some("over/done".to_string()),
        "the last end that status gives"
    );
    ensure_eq!(status.line.state.as_str(), "failed", "the line's state");
    ensure_eq!(
        collected(&world.engine().inbox("ops", None, true))?,
        vec![
            "update--a main.move#1/1 failed".to_string(),
            format!("update--a {last}"),
        ],
        "what ops collected"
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

/// The names of the events that say what the place `a` waited for and how it
/// ended, in the store's order.
fn waited_and_ended(world: &World) -> Vec<&'static str> {
    const NAMES: [&str; 5] = [
        "v10.StageEnded",
        "v10.WaitStarted",
        "v10.WaitOverdue",
        "v10.WaitEnded",
        "v10.PlaceEnded",
    ];
    let events = world.drive.events().into_iter();
    let named = events.filter_map(|event| NAMES.into_iter().find(|name| *name == event.name()));
    named.collect()
}

/// Puts the events of the drive in the form that an earlier version of flume
/// wrote them in, and starts flume again over them. That version had each
/// place of a kind that lands nothing wait at its kind's end for its caller's
/// done, whatever the policy of its last stage, by the events that a manual
/// one has now. Its kind and its sessions said auto, a statechart's stage said
/// no policy, and a good end closed with no words.
fn kept_by_an_earlier_flume(world: &World) -> Outcome {
    let mut older: BTreeMap<String, String> = BTreeMap::new();
    for event in world.drive.events() {
        let args = event.args();
        for field in ["kind_file", "declaration_file"] {
            let (Some(file), Some(of)) = (args[field].as_str(), args["place_id"].as_str()) else {
                continue;
            };
            let of = PlaceId::new(of);
            let text = materials::read(&*world.store, &of, file)?.ok_or("no file stands")?;
            let mut said: Value = serde_json::from_str(&text).map_err(|why| why.to_string())?;
            if field == "kind_file" {
                let kind = serde_json::from_value(said["kind"].take());
                let kind = ends_by_itself(kind.map_err(|why| why.to_string())?);
                said["kind"] = serde_json::to_value(kind).map_err(|why| why.to_string())?;
            } else {
                said["declared"]["policy"] = "auto".into();
            }
            let written = materials::write(&*world.store, &of, &said.to_string())?;
            older.insert(file.to_string(), written);
        }
    }
    world.drive.write_as_earlier(|event| {
        let mut args = event.args();
        for field in ["kind_file", "declaration_file"] {
            let written = args[field].as_str().and_then(|file| older.get(file));
            if let Some(written) = written {
                args[field] = written.as_str().into();
            }
        }
        if event.name() == "v10.StageEnded" {
            args["closing_message"] = Value::Null;
        }
        Event::read(event.name(), args).expect("the event as the earlier flume wrote it")
    });
    world.restart();
    Ok(())
}

/// The first settle over the host makes the place `id` over, and those after
/// it nothing more: its drive then has the events `told` of its wait and its
/// end, each once.
fn over_at_the_first_settle(world: &World, id: &PlaceId, told: &[&str]) -> Outcome {
    let answer = world.engine().settle_every(60);
    ensure!(
        matches!(&answer, Answer::Settled { places, .. } if places.contains(id)),
        "the first settle over the host left {id} alone: {answer:?}"
    );
    ensure_eq!(
        waited_and_ended(world),
        told.to_vec(),
        "what the drive was told once the host settled first"
    );
    world.engine().settle(None);
    world.engine().settle(None);
    over_by_itself(world, id)?;
    ensure_eq!(
        waited_and_ended(world),
        told.to_vec(),
        "what the drive was told after two settles more"
    );
    Ok(())
}

fn a_place_that_waited_before(_: &()) -> Outcome {
    for stalled in [false, true] {
        for (kind, _) in kinds(false, true) {
            let world = World::new();
            let id = begun(&world, &kind)?;
            delivers(&world, &id, &kind);
            waits(&world, &id, Waits::Delivered)?;
            let mut told = vec!["v10.StageEnded", "v10.WaitStarted"];
            if stalled {
                world.host.advance(STALL_AFTER);
                world.settle(&id);
                told.push("v10.WaitOverdue");
            }
            kept_by_an_earlier_flume(&world)?;
            ensure_eq!(
                waited_and_ended(&world),
                told,
                "what the earlier flume wrote"
            );

            // Until it settles, it reads as that version left it.
            let status = world.status(&id)?;
            ensure_eq!(
                status.waiting_on.map(|on| on.why),
                Some(Waits::Delivered),
                "what the place waits for before its first settle"
            );
            let stalls = status.ends.iter();
            let stalls = stalls.filter(|end| matches!(end.end.of, EndOf::Stall { .. }));
            ensure_eq!(stalls.count(), usize::from(stalled), "the stalls it holds");

            told.extend(["v10.WaitEnded", "v10.PlaceEnded"]);
            over_at_the_first_settle(&world, &id, &told)?;
        }
    }
    Ok(())
}

/// flume host settles no place that its clock does not ring for, where a
/// caller's settle over the host reads every place.
fn a_stalled_place_that_the_clock_rings_for(_: &()) -> Outcome {
    let [(simple, _), (chart, _)] = kinds(false, true);
    for exit_known in [true, false] {
        for kind in [Some(&simple), Some(&chart), None] {
            let world = World::new();
            let id = match kind {
                Some(kind) => {
                    let id = begun(&world, kind)?;
                    delivers(&world, &id, kind);
                    id
                }
                None => moved(&world, moving_for_a_word(EXIT_0), 0)?,
            };
            waits(&world, &id, Waits::Delivered)?;
            world.host.advance(STALL_AFTER);
            world.settle(&id);
            if !exit_known {
                let host = world.drives.host();
                let before = host.records().len();
                host.lose_records(|event| matches!(event, HostEvent::AgentRead(_)));
                ensure!(host.records().len() < before, "no store held an exit");
            }
            kept_by_an_earlier_flume(&world)?;
            // The engine reads that a statechart's run is over. The store of
            // the tests reads no statechart, and what it read would be kept.
            let stalled = world.engine().held(&id).and_then(|held| held.state.waiting);
            ensure_eq!(
                stalled.map(|waiting| (waiting.on.why, waiting.stalled)),
                Some((Waits::Delivered, true)),
                format!("what {id} waits for as the earlier flume left it")
            );
            world.host.advance(3 * 60 * 60);
            let engine = world.engine();
            let look = engine.look(60)?;
            let rung = engine.ring();
            engine.end_look(&look);
            ensure!(
                rung.contains(&id),
                "the clock rang for {rung:?}, and not for {id}, its exit known {exit_known}"
            );
            engine.settle_beside(&id);
            over_by_itself(&world, &id)?;
        }
    }
    Ok(())
}

/// An earlier version of flume wrote a simple kind's wait in one commit with
/// its stage's end, and a statechart's with the transition after that end. So
/// one that stopped at the stage's end left no wait.
fn a_place_with_no_wait_before(_: &()) -> Outcome {
    for (kind, _) in kinds(false, true) {
        let world = World::new();
        let id = begun(&world, &kind)?;
        delivers(&world, &id, &kind);
        waits(&world, &id, Waits::Delivered)?;
        let mut ended = false;
        world.drive.lose(|event| {
            ended |= event.name() == "v10.StageEnded";
            let after = [
                "v10.TransitionApplied",
                "v10.WaitStarted",
                "v10.QuestionAsked",
            ];
            ended && after.contains(&event.name())
        });
        kept_by_an_earlier_flume(&world)?;
        ensure_eq!(
            waited_and_ended(&world),
            vec!["v10.StageEnded"],
            "what the earlier flume wrote"
        );
        over_at_the_first_settle(&world, &id, &["v10.StageEnded", "v10.PlaceEnded"])?;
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

/// The last words of the agents of the scenarios below.
const SAID: &str = "The notes hold three findings.";

/// The good end of a stage and the end of its place among `events`, in order:
/// the stage's as its closing message, and the place's as `over`.
fn told(events: &[Event]) -> Vec<String> {
    let mut told = vec![];
    for event in events {
        match event {
            Event::V10StageEnded(of) => {
                let closing = of.closing_message.as_ref();
                told.push(closing.map_or(String::new(), |of| of.text.to_string()));
            }
            Event::V10PlaceEnded(_) => told.push("over".into()),
            _ => {}
        }
    }
    told
}

/// The events that the drive of `store` has.
fn at_the_drive(store: &FakeDriveStore) -> Vec<Event> {
    let numbered = store.numbered().into_iter();
    numbered.map(|(_, event)| event).collect()
}

fn last_words_before_the_place_goes(_: &()) -> Outcome {
    let whole = vec![SAID.to_string(), "over".into()];
    for (kind, stage) in kinds(false, false) {
        // The drive is out of reach: this computer's copy holds the events.
        let world = World::new();
        let id = begun(&world, &kind)?;
        let who = World::identity(&kind.name, "a", stage, 1);
        world.agent.set_last_words(&who, SAID);
        world.drive.hold_settling();
        delivers(&world, &id, &kind);
        ensure!(world.held(&id).is_none(), "{id} stands");
        ensure_eq!(
            told(&at_the_drive(&world.drive)),
            Vec::<String>::new(),
            "what a drive out of reach was told"
        );
        ensure_eq!(told(&world.drive.unsettled()), whole, "what waits for it");
        world.drive.settle();
        ensure_eq!(
            told(&at_the_drive(&world.drive)),
            whole,
            "what the drive was told once in reach"
        );
        over_by_itself(&world, &id)?;

        // The store refuses the stage's end: the place is over only once it
        // took it.
        let world = World::new();
        let id = begun(&world, &kind)?;
        world.agent.set_last_words(&who, SAID);
        world
            .drive
            .refuse_holding("v10.StageEnded", Some("refused by the test"));
        delivers(&world, &id, &kind);
        ensure_eq!(
            world.held(&id).map(|held| held.phase),
            Some(Phase::Live),
            format!("{id}'s phase while the store refuses its stage's end")
        );
        world.drive.refuse_holding("v10.StageEnded", None);
        settles(&world, &id, 3);
        ensure_eq!(
            told(&at_the_drive(&world.drive)),
            whole,
            "what the drive was told once its store took it"
        );
        over_by_itself(&world, &id)?;
    }
    Ok(())
}

/// The place `a` of `kind`, its stage `stage` having committed and then asked
/// its caller a question, [`SAID`] the last words of its agent. The agent works
/// until it asked, as one that runs `flume needs` does: one quiet once its
/// commit stands has delivered.
fn committed_and_asking(world: &World, kind: &Kind, stage: &str) -> Result<PlaceId, String> {
    let id = begun(world, kind)?;
    let who = World::identity(&kind.name, "a", stage, 1);
    world.terminal.set_state(&who, AgentState::Working);
    world.commit(&format!("{}/a", kind.name), &["work.md"]);
    world.agent.set_last_words(&who, SAID);
    let of = (kind.name.as_str(), "a");
    stops_short(world, of, stage, "Anything more?", StopKind::NeedsAnswer)?;
    world.terminal.set_state(&who, AgentState::Waiting);
    settles(world, &id, 3);
    waits(world, &id, Waits::Answer)?;
    Ok(id)
}

/// The caller of `id` wants nothing more of it.
fn nothing_more(world: &World, id: &PlaceId) -> Outcome {
    let answer = world.engine.finish(id, false);
    ensure!(
        matches!(answer, Answer::Acted { .. }),
        "the finish of {id} answered {answer:?}"
    );
    settles(world, id, 3);
    Ok(())
}

fn finished_on_its_question(_: &()) -> Outcome {
    for manual in [false, true] {
        for (kind, stage) in kinds(false, manual) {
            let world = World::new();
            let id = committed_and_asking(&world, &kind, stage)?;
            nothing_more(&world, &id)?;
            over_by_itself(&world, &id)?;
            let told = told(&at_the_drive(&world.drive));
            ensure!(
                told.ends_with(&[SAID.to_string(), "over".into()]),
                "what the drive was told of {id}: {told:?}"
            );
        }
    }
    for (kind, stage) in kinds(true, false) {
        let world = World::new();
        world.queue.plan_submits(vec![Plan::Hold]);
        let id = committed_and_asking(&world, &kind, stage)?;
        nothing_more(&world, &id)?;
        ensure_eq!(world.queue.log.count("submit"), 1, "submissions");
        ensure_eq!(
            world.held(&id).map(|held| held.phase),
            Some(Phase::Live),
            format!("{id}'s phase while its submission is open")
        );
    }
    // A manual stage before the last has its word by the finish too.
    let build = Stage {
        policy: Policy::Manual,
        ..stage("build", Some(Deliverable::Commits), "{{brief}} {{needs}}")
    };
    let check = stage("check", Some(Deliverable::Commits), "{{brief}} {{needs}}");
    let world = World::new();
    let round = kind("round", false, vec![build, check]);
    let id = committed_and_asking(&world, &round, "build")?;
    nothing_more(&world, &id)?;
    ensure_eq!(
        (
            world.held(&id).map(|held| held.phase),
            world.stage_state(&id, "build"),
            world
                .stage_state(&id, "check")
                .is_some_and(StageState::running),
        ),
        (Some(Phase::Live), Some(StageState::Finished), true),
        "the place, build, and whether check runs"
    );
    Ok(())
}

fn a_finished_agent_that_lives(_: &()) -> Outcome {
    for manual in [false, true] {
        for (kind, stage) in kinds(false, manual) {
            let world = World::new();
            let id = committed_and_asking(&world, &kind, stage)?;
            let who = World::identity(&kind.name, "a", stage, 1);
            world.terminal.refuse_close(&who);
            let reason = refused(&world.engine.finish(&id, false))?;
            ensure!(
                reason.contains("is finished") && reason.contains("did not end"),
                "the refusal says not what stands: {reason}"
            );
            settles(&world, &id, 3);
            ensure_eq!(
                world.held(&id).map(|held| held.phase),
                Some(Phase::Live),
                format!("{id}'s phase while its agent lives")
            );
            world.terminal.allow_close(&who);
            settles(&world, &id, 3);
            over_by_itself(&world, &id)?;
        }
    }
    Ok(())
}

/// The place `a` of `kind`, its stage `stage` ended short by flume for its
/// agent, quiet past its limit with nothing delivered and nothing said.
fn idled(world: &World, kind: &Kind, stage: &str) -> Result<PlaceId, String> {
    world.agent.no_send_back();
    let id = begun(world, kind)?;
    world.settle(&id);
    world.host.advance(31 * 60);
    settles(world, &id, 3);
    waits(world, &id, Waits::Answer)?;
    ensure!(
        end_keyed(world, &id, "over/done").is_err(),
        "{id} is over once flume ended its stage"
    );
    ensure_eq!(
        question(world, &id, &format!("stage/{stage}/1/ended-short"))?.moves,
        vec!["retry".to_string(), "drop".into()],
        "the moves of the question of flume's own end"
    );
    Ok(id)
}

fn ended_by_flume_itself(_: &()) -> Outcome {
    for (kind, stage) in kinds(false, false) {
        let world = World::new();
        let id = idled(&world, &kind, stage)?;
        let answer = world
            .engine
            .retry(&id, Retry::Stage(stage.into()), None, false);
        ensure!(
            answer.refusal().is_none(),
            "the retry was refused: {answer:?}"
        );
        settles(&world, &id, 3);
        delivers(&world, &id, &kind);
        over_by_itself(&world, &id)?;

        let world = World::new();
        let id = idled(&world, &kind, stage)?;
        let answer = world.engine.drop_place(&id, false);
        ensure!(
            matches!(answer, Answer::Acted { .. }),
            "the drop of {id} answered {answer:?}"
        );
        end_keyed(&world, &id, "over/dropped")?;
        ensure!(world.held(&id).is_none(), "{id} stands once dropped");
    }
    Ok(())
}

fn a_drop_while_last_words_wait(_: &()) -> Outcome {
    for (kind, stage) in kinds(false, true) {
        let world = World::new();
        let id = begun(&world, &kind)?;
        let who = World::identity(&kind.name, "a", stage, 1);
        world.agent.set_last_words(&who, SAID);
        world.drive.hold_settling();
        delivers(&world, &id, &kind);
        waits(&world, &id, Waits::Delivered)?;
        let answer = world.engine.drop_place(&id, false);
        ensure!(
            matches!(answer, Answer::Acted { .. }),
            "the drop of {id} answered {answer:?}"
        );
        end_keyed(&world, &id, "over/dropped")?;
        ensure!(world.held(&id).is_none(), "{id} stands once dropped");
        ensure_eq!(
            told(&at_the_drive(&world.drive)),
            Vec::<String>::new(),
            "what a drive out of reach was told"
        );
        world.drive.settle();
        ensure_eq!(
            told(&at_the_drive(&world.drive)),
            vec![SAID.to_string(), "over".into()],
            "what the drive was told once in reach"
        );
    }
    Ok(())
}
