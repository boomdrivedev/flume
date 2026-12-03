//! flume's store for the host's drive, brought into line with the held
//! state over the world with a fake drive store, and held to agree with
//! status at each step of a place's life
//! (each-tool-keeps-its-own-store-for-each-drive,
//! flume-host-brings-flumes-store-into-line-with-the-held-state,
//! a-place-is-named-in-flumes-store-by-its-trace).

use super::world::{kind, launch, launched, stage, World, CALLER, REPOSITORY};
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::drive::{agreeing, facts_of_status, held_places};
use flume_core::{Answer, Answering, Retry};
use flume_fakes::{FakeDriveStore, Plan};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "drive store: a launch reaches the store under its trace's id, the store_id status gives it",
            cites: &["56", "102", "103"],
            run: a_launch_reaches_the_store,
        },
        Scenario {
            name: "drive store: places of two repositories go to the host's one drive, flume_local",
            cites: &["56", "102"],
            run: two_repositories_one_store,
        },
        Scenario {
            name: "drive store: a place whose document is removed is removed from the store",
            cites: &["102", "103"],
            run: a_removed_place,
        },
        Scenario {
            name: "drive store: one stage's change commits one StageChanged and nothing else",
            cites: &["56", "103"],
            run: one_stages_change,
        },
        Scenario {
            name: "drive store: brought into line twice with no write between, the second commits nothing",
            cites: &["103"],
            run: nothing_differs,
        },
        Scenario {
            name: "drive store: a core built afresh over the same held state and store commits nothing",
            cites: &["77", "102"],
            run: a_restart_commits_nothing,
        },
        Scenario {
            name: "drive store: a refused commit is named, and the next run commits what it did not",
            cites: &["102", "103"],
            run: a_refused_commit_tried_again,
        },
        Scenario {
            name: "drive store: a place whose commit is refused holds back no other, and the place after it is committed",
            cites: &["102", "103"],
            run: a_refused_place_holds_back_no_other,
        },
        Scenario {
            name: "drive store: a stop-short needing an answer is a question, then holds the answer and who gave it",
            cites: &["42", "43"],
            run: a_stop_short_asked_and_answered,
        },
        Scenario {
            name: "drive store: a statechart decision is a question by its id, then holds its answer",
            cites: &["176", "43"],
            run: a_statechart_decision,
        },
        Scenario {
            name: "drive store: a fix's delivered code stage and its landing are each kept once by key",
            cites: &["43", "176"],
            run: a_delivery_and_a_landing,
        },
        Scenario {
            name: "drive store: a place tidied with an end pending stays one place, tidied, under its id",
            cites: &["62", "43"],
            run: tidied_with_an_end_pending,
        },
        Scenario {
            name: "drive store: a location launched again is a new place, the first removed",
            cites: &["62", "56"],
            run: a_location_launched_again,
        },
        Scenario {
            name: "drive store: status and the store agree after each step of a fix from its launch to its landing and tidy",
            cites: &["56", "62", "43"],
            run: a_fix_through_its_life,
        },
    ]
}

/// The core brings the store into line, as a command's engine does: each
/// commit it made, or the words of each refusal.
fn keep(world: &World, drive: &FakeDriveStore) -> Result<Vec<Vec<Event>>, String> {
    let kept = world.engine().keep_drive(drive)?;
    if kept.refused.is_empty() {
        Ok(kept.committed)
    } else {
        Err(kept.refused.join("; "))
    }
}

/// The names of the events committed, in order.
fn names(committed: &[Vec<Event>]) -> Vec<&'static str> {
    committed.iter().flatten().map(Event::name).collect()
}

/// Every place status gives, read for the store: of two documents with
/// one id, the one furthest on, as the store follows it.
fn status_places(world: &World) -> Result<Vec<PlaceFacts>, String> {
    let Answer::Status { places, .. } = world.engine().status(None) else {
        return Err("status answered otherwise".into());
    };
    Ok(held_places(
        places
            .iter()
            .filter_map(|place| Some((&place.phase, facts_of_status(place)?))),
    )
    .into_values()
    .collect())
}

/// The store brought into line, then held to give exactly the places
/// status gives, each with the same facts.
fn kept_and_agreeing(world: &World, drive: &FakeDriveStore, step: &str) -> Outcome {
    keep(world, drive).map_err(|why| format!("{step}: {why}"))?;
    let status: Vec<PlaceFacts> = status_places(world)?.iter().map(agreeing).collect();
    let store: Vec<PlaceFacts> = drive.places()?.iter().map(agreeing).collect();
    ensure_eq!(
        store,
        status,
        format!("the store's places and status's {step}")
    );
    Ok(())
}

/// The one place of the store, where it holds exactly one.
fn one_place(drive: &FakeDriveStore) -> Result<PlaceFacts, String> {
    let mut places = drive.places()?;
    ensure_eq!(places.len(), 1, "the store's places");
    Ok(places.remove(0))
}

/// A one-stage kind that does not land, `work`.
fn work() -> Kind {
    kind(
        "work",
        false,
        vec![stage("work", Some(Deliverable::Commits), "{{brief}}")],
    )
}

fn a_launch_reaches_the_store(_: &()) -> Outcome {
    let world = World::new();
    world
        .git
        .set_origin_url(REPOSITORY, "git@github.com:madswan/atlas.git");
    let drive = FakeDriveStore::default();
    let status = launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    kept_and_agreeing(&world, &drive, "after the launch")?;
    let held = world.held(&id).ok_or("the place holds no state")?;
    let trace = held.trace.as_ref().ok_or("the launch named no trace")?;
    let place = one_place(&drive)?;
    ensure_eq!(place.id, trace.trace, "the place's id in the store");
    ensure_eq!(
        status.store_id.as_ref(),
        Some(&trace.trace),
        "the store_id status gave"
    );
    ensure_eq!(
        (
            place.launch.kind.as_str(),
            place.launch.branch.as_str(),
            place.launch.base.as_str(),
            place.ended.is_none()
        ),
        ("fix", "fix/one", "main", true),
        "the place's kind, branch, base and whether it ended"
    );
    ensure_eq!(
        place.launch.repository.as_deref(),
        Some("madswan/atlas"),
        "the repository by its owner and name"
    );
    let states: Vec<(&str, &str)> = held
        .stages
        .iter()
        .map(|stage| (stage.name.as_str(), stage.state.word()))
        .collect();
    let stored: Vec<(&str, &str)> = place
        .stages
        .iter()
        .map(|stage| (stage.name.as_str(), stage.state.as_str()))
        .collect();
    ensure_eq!(stored, states, "each stage as the held state gives it");
    Ok(())
}

fn two_repositories_one_store(_: &()) -> Outcome {
    const SECOND: &str = "/second";
    let world = World::new();
    world.git.init(SECOND, "main");
    world.kinds.set_kinds(REPOSITORY, vec![work()]);
    world.kinds.set_kinds(SECOND, vec![work()]);
    launched(&world.engine.launch(&launch("work", "one", Some("x"))))?;
    let mut second = launch("work", "two", Some("x"));
    second.repository = SECOND.into();
    launched(&world.engine.launch(&second))?;
    let drive = FakeDriveStore::default();
    kept_and_agreeing(&world, &drive, "after two launches")?;
    ensure_eq!(drive.id(), "flume_local", "the store's id");
    let mut names: Vec<String> = drive
        .places()?
        .into_iter()
        .map(|place| place.launch.name)
        .collect();
    names.sort();
    ensure_eq!(names, vec!["one", "two"], "the places in flume_local");
    Ok(())
}

fn a_removed_place(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![work()]);
    launched(&world.engine.launch(&launch("work", "one", Some("x"))))?;
    launched(&world.engine.launch(&launch("work", "two", Some("x"))))?;
    let drive = FakeDriveStore::default();
    keep(&world, &drive)?;
    let id = World::id("work", "one");
    let read = world.store.read(&id).ok_or("the place holds no state")?;
    let gone = facts_of_status(&world.status(&id)?)
        .ok_or("status gives the place no store_id")?
        .id;
    ensure!(
        matches!(
            world.store.write(&id, Some(read.version), None),
            Written::Written { .. }
        ),
        "the document was not removed"
    );
    let committed = keep(&world, &drive)?;
    ensure_eq!(
        names(&committed),
        vec!["v1.PlaceRemoved"],
        "the events committed"
    );
    ensure!(
        drive.places()?.iter().all(|place| place.id != gone),
        "the store still gives the removed place"
    );
    kept_and_agreeing(&world, &drive, "once the document is removed")
}

/// Writes the place's held state with its stage at `index` in `state`.
fn stage_in(world: &World, id: &PlaceId, index: usize, state: StageState) -> Outcome {
    let read = world.store.read(id).ok_or("the place holds no state")?;
    let mut held = read.state;
    held.stages[index].state = state;
    match world.store.write(id, Some(read.version), Some(&held)) {
        Written::Written { .. } => Ok(()),
        Written::Moved => Err("the write was refused".into()),
    }
}

fn one_stages_change(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let id = World::id("fix", "one");
    let drive = FakeDriveStore::default();
    stage_in(&world, &id, 0, StageState::Starting)?;
    keep(&world, &drive)?;
    stage_in(&world, &id, 0, StageState::Begun)?;
    let committed = keep(&world, &drive)?;
    ensure_eq!(
        names(&committed),
        vec!["v1.StageChanged"],
        "the events committed"
    );
    let place = one_place(&drive)?;
    ensure_eq!(
        (
            place.stages[0].name.as_str(),
            place.stages[0].state.as_str()
        ),
        ("code", "begun"),
        "the code stage in the store"
    );
    kept_and_agreeing(&world, &drive, "after the code stage begun")
}

fn nothing_differs(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&World::id("fix", "one"));
    let drive = FakeDriveStore::default();
    ensure!(
        !keep(&world, &drive)?.is_empty(),
        "the first run committed nothing"
    );
    ensure_eq!(
        keep(&world, &drive)?,
        Vec::<Vec<Event>>::new(),
        "the second run's commits"
    );
    ensure_eq!(drive.log.count("commit"), 1, "commits asked of the store");
    Ok(())
}

fn a_restart_commits_nothing(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    world.settle(&World::id("fix", "one"));
    let drive = FakeDriveStore::default();
    keep(&world, &drive)?;
    // The store opened again over what it holds, and a core built afresh.
    let again = FakeDriveStore::default();
    again.commit(&drive.events())?;
    ensure_eq!(
        keep(&world, &again)?,
        Vec::<Vec<Event>>::new(),
        "the commits after a restart"
    );
    Ok(())
}

fn a_refused_commit_tried_again(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let drive = FakeDriveStore::default();
    drive.refuse_next("the store's disk is full");
    let refused = keep(&world, &drive)
        .err()
        .ok_or("a refused commit answered committed")?;
    ensure!(
        refused.contains("the store's disk is full"),
        "the answer names not the refusal: {refused}"
    );
    ensure_eq!(
        drive.places()?,
        vec![],
        "the store's places after the refusal"
    );
    ensure!(
        !keep(&world, &drive)?.is_empty(),
        "the next run committed nothing"
    );
    kept_and_agreeing(&world, &drive, "once the store takes commits again")
}

fn a_refused_place_holds_back_no_other(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    let drive = FakeDriveStore::default();
    // The store refuses the first place's commit, in order of the ids.
    drive.refuse_next("the store's disk is full");
    let kept = world.engine().keep_drive(&drive)?;
    let (refused, committed) = match drive.commits().as_slice() {
        [(refused, false), (committed, true)] => (refused.clone(), committed.clone()),
        commits => {
            return Err(format!(
                "the commits asked, each with whether it was taken: {commits:?}"
            ))
        }
    };
    let place = |events: &[Event]| {
        events
            .first()
            .and_then(Event::place)
            .unwrap_or_default()
            .to_string()
    };
    ensure_eq!(kept.committed, vec![committed.clone()], "the commits made");
    ensure_eq!(
        kept.refused.len(),
        1,
        format!("the refusals {:?}", kept.refused)
    );
    ensure!(
        kept.refused[0].contains(&place(&refused))
            && kept.refused[0].contains("the store's disk is full"),
        "the refusal names not the place and its words: {}",
        kept.refused[0]
    );
    ensure_eq!(
        drive
            .places()?
            .iter()
            .map(|held| held.id.clone())
            .collect::<Vec<_>>(),
        vec![place(&committed)],
        "the store's places after the run"
    );
    kept_and_agreeing(&world, &drive, "at the next run")
}

/// The words the code stage stops short with.
const ASKED: &str = "Which base does this fix land on?";

/// The fix `name` launched, its code stage begun and stopped short
/// needing an answer, settled.
fn fix_asking(world: &World, name: &str) -> Result<PlaceId, String> {
    launched(&world.engine.launch(&launch("fix", name, Some("x"))))?;
    let id = World::id("fix", name);
    world.settle(&id);
    let start = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .ok_or("the code stage has no start")?;
    let asked = world.engine.needs(
        &start.identity.to_string(),
        &start.secret.0,
        ASKED,
        StopKind::NeedsAnswer,
    );
    if let Some(refusal) = asked.refusal() {
        return Err(format!("the stop-short was refused: {refusal}"));
    }
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::EndedShort),
        "code once it stopped short"
    );
    Ok(id)
}

/// The key of the code stage's first stop-short.
fn asking_key() -> EndKey {
    EndKey::Stage {
        stage: "code".into(),
        start: 1,
        state: StageState::EndedShort,
        answered: 0,
    }
}

/// The fix's stop-short answered `local` by `design`.
fn answer(world: &World, id: &PlaceId) -> Outcome {
    let answered = world.engine.retry_answering(
        id,
        Retry::Stage("code".into()),
        Some("local, as the merge queue names it".into()),
        false,
        &Answering {
            key: Some(asking_key()),
            by: Some("design".into()),
        },
    );
    match answered.refusal() {
        Some(refusal) => Err(format!("the answer was refused: {refusal}")),
        None => Ok(()),
    }
}

fn a_stop_short_asked_and_answered(_: &()) -> Outcome {
    let world = World::new();
    let drive = FakeDriveStore::default();
    let id = fix_asking(&world, "one")?;
    kept_and_agreeing(&world, &drive, "once code stopped short")?;
    let key = asking_key().to_string();
    let place = one_place(&drive)?;
    let question = place
        .questions
        .iter()
        .find(|question| question.key == key)
        .ok_or(format!("the store holds no question {key}"))?;
    ensure_eq!(
        (question.words.as_deref(), question.answer.is_none()),
        (Some(ASKED), true),
        "the question's words and its answer"
    );
    answer(&world, &id)?;
    kept_and_agreeing(&world, &drive, "once it is answered")?;
    let place = one_place(&drive)?;
    let answered = place
        .questions
        .iter()
        .find(|question| question.key == key)
        .and_then(|question| question.answer.clone())
        .ok_or("the store holds no answer to the question")?;
    ensure_eq!(
        (answered.words.as_str(), answered.by.as_deref()),
        ("local, as the merge queue names it", Some("design")),
        "the answer's words and who gave it"
    );
    Ok(())
}

fn a_statechart_decision(_: &()) -> Outcome {
    let world = World::new();
    let drive = FakeDriveStore::default();
    let id = super::statecharts::to_decision(&world)?;
    kept_and_agreeing(&world, &drive, "once the decision stands")?;
    let question = |drive: &FakeDriveStore| -> Result<QuestionFacts, String> {
        one_place(drive)?
            .questions
            .into_iter()
            .find(|question| question.key == "main#1")
            .ok_or_else(|| "the store holds no question main#1".to_string())
    };
    let asked = question(&drive)?;
    ensure!(
        asked.answer.is_none() && asked.words.is_some(),
        "the decision's question: {asked:?}"
    );
    let answered = world.engine.answer_decision(&id, "main", "retry", "ops");
    if let Some(refusal) = answered.refusal() {
        return Err(format!("the answer was refused: {refusal}"));
    }
    kept_and_agreeing(&world, &drive, "once the decision is answered")?;
    let answer = question(&drive)?
        .answer
        .ok_or("the question holds no answer")?;
    ensure_eq!(
        (answer.words.as_str(), answer.by.as_deref()),
        ("retry", Some("ops")),
        "the decision's answer"
    );
    world.settle(&id);
    kept_and_agreeing(&world, &drive, "once the answer is applied")?;
    ensure!(
        question(&drive)?.answer.is_some(),
        "the applied answer left the store"
    );
    Ok(())
}

/// The fix `one` launched, its code stage begun, delivered and its
/// submission landed, its document kept for the caller's pending ends,
/// the store brought into line and held to agree after each step; and the
/// events committed at its landing.
fn landed_fix(world: &World, drive: &FakeDriveStore) -> Result<Vec<Vec<Event>>, String> {
    world.queue.plan_submits(vec![Plan::Land]);
    launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    let id = World::id("fix", "one");
    kept_and_agreeing(world, drive, "after the launch")?;
    world.settle(&id);
    kept_and_agreeing(world, drive, "once code began")?;
    world.commit("fix/one", &["fix.rs"]);
    world.settle(&id);
    ensure!(
        world.held(&id).is_none(),
        "the landed place's own document stands"
    );
    let committed = keep(world, drive)?;
    kept_and_agreeing(world, drive, "once it landed and was tidied")?;
    Ok(committed)
}

fn a_delivery_and_a_landing(_: &()) -> Outcome {
    let world = World::new();
    let drive = FakeDriveStore::default();
    landed_fix(&world, &drive)?;
    let place = one_place(&drive)?;
    for key in ["stage/code/1/delivered", "submission/1/landed"] {
        ensure_eq!(
            place.ends.iter().filter(|end| end.key == key).count(),
            1,
            format!("the ends keyed {key}")
        );
    }
    let events = drive.events();
    let recorded: Vec<&str> = events
        .iter()
        .filter_map(|event| match event {
            Event::EndRecorded(end) => Some(end.key.as_str()),
            _ => None,
        })
        .filter(|key| ["stage/code/1/delivered", "submission/1/landed"].contains(key))
        .collect();
    ensure_eq!(recorded.len(), 2, "the ends recorded, each once");
    Ok(())
}

fn tidied_with_an_end_pending(_: &()) -> Outcome {
    let world = World::new();
    let drive = FakeDriveStore::default();
    let committed = landed_fix(&world, &drive)?;
    ensure!(
        !names(&committed).contains(&"v1.PlaceRemoved"),
        "the store read the tidied place removed: {:?}",
        names(&committed)
    );
    let place = one_place(&drive)?;
    ensure_eq!(
        place.ended.as_ref().map(|ended| ended.word.as_str()),
        Some("landed"),
        "the tidied place's end"
    );
    ensure!(
        drive
            .events()
            .iter()
            .all(|event| event.name() != "v1.PlaceRemoved"),
        "the store removed the place"
    );
    Ok(())
}

fn a_location_launched_again(_: &()) -> Outcome {
    let world = World::new();
    let drive = FakeDriveStore::default();
    landed_fix(&world, &drive)?;
    let first = one_place(&drive)?.id;
    world.confirm_every(CALLER);
    world.engine.settle_every(60);
    kept_and_agreeing(&world, &drive, "once the kept document is removed")?;
    ensure_eq!(drive.places()?, vec![], "the store's places");
    world.queue.plan_submits(vec![Plan::Hold]);
    launched(&world.engine.launch(&launch("fix", "one", Some("again"))))?;
    kept_and_agreeing(&world, &drive, "after the location is launched again")?;
    let second = one_place(&drive)?;
    ensure!(
        second.id != first,
        "the second place took the first's id {first}"
    );
    Ok(())
}

fn a_fix_through_its_life(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![Plan::Land]);
    let drive = FakeDriveStore::default();
    let id = fix_asking(&world, "one")?;
    kept_and_agreeing(&world, &drive, "once code stopped short")?;
    answer(&world, &id)?;
    kept_and_agreeing(&world, &drive, "once it is answered")?;
    world.settle(&id);
    kept_and_agreeing(&world, &drive, "once code started again")?;
    world.commit("fix/one", &["fix.rs"]);
    world.settle(&id);
    kept_and_agreeing(&world, &drive, "once it landed and was tidied")?;
    let place = one_place(&drive)?;
    ensure_eq!(
        place.ended.as_ref().map(|ended| ended.word.as_str()),
        Some("landed"),
        "the place's end"
    );
    ensure!(
        place
            .ends
            .iter()
            .any(|end| end.key == "submission/1/landed"),
        "the store holds no landing"
    );
    Ok(())
}
