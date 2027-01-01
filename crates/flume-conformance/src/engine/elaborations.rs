//! An elaboration, one talk on one subject that goes on after each answer
//! until it is closed (an-elaboration-stays-open-until-it-is-closed): its
//! place keeps it, and each agent of the place gets the one id of its
//! claims. The statement's clause list holds no clause of these decisions'
//! own, so each scenario cites its kin's: 2 for a launch and what it keeps,
//! 30 for what an agent starts with.

use super::account_pools::{account, pool};
use super::messages;
use super::proposing_stages::{
    accepted, cache_of, conclude_of, delivered_draft, draft_of, drafting_in, over_end, paper,
    round_ends, stage_of, study, studying_in, talking_in, untold, withdrawals, ELABORATION,
    LAUNCHED_BY,
};
use super::question_moves::{answer_moves, answered_not_done, make, question, store_id};
use super::selected::PLACE_LAUNCHED;
use super::statecharts;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{close_cause, ClosesDone, ElaborationStands, MemberMessagesDone, Signature};
use flume_fakes::{CallType, FakeAgent, FakeClaimStore, StopAt, CLAIMS_VARIABLE, STOPS};
use flume_seams::*;
use serde_json::json;
use std::collections::BTreeMap;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "elaborations: a place keeps its elaboration: study--cache launched for an elaboration keeps it over a restart, in status and in its PlaceLaunched, one launched for none has none in either, and a launch for what is no id of one is refused",
            cites: &["2"],
            run: a_place_keeps_its_elaboration,
        },
        Scenario {
            name: "elaborations: an agent gets the id of its claims: the talk of a place of an elaboration, whose account gives the claim store's variable another value, starts and resumes with the elaboration's id in it, and an agent of a place whose repository binds no claims profile has the account's alone",
            cites: &["30"],
            run: an_agent_gets_the_id_of_its_claims,
        },
        Scenario {
            name: "elaborations: a request to close is done once: mbr-ada's request at entry 9120 for the launch of study--cache of elb-1, and a second one for it, end in one FinishRequested by mbr-ada whose cause is the first request and whose close holds entry 9120, over a restart too; one that came while flume host was off is done at its start; and one for a launch whose place another host holds records nothing",
            cites: &["2", "9"],
            run: a_request_to_close_is_done_once,
        },
        Scenario {
            name: "elaborations: a closed launch is not launched: a request that comes after the offer of its launch, and one that comes after its take, leave no place launched, and one that comes while the place's worktree is made leaves it with no agent started, over as dropped",
            cites: &["2"],
            run: a_closed_launch_is_not_launched,
        },
        Scenario {
            name: "elaborations: a late request: a request for the first launch of elb-1, whose place is over, leaves the place of its second launch going on",
            cites: &["2"],
            run: a_late_request,
        },
        Scenario {
            name: "elaborations: a finish alone closes nothing: study--cache of elb-1 finished by its caller, forced and not, is refused naming the page and Rollway's command, and the store holds no FinishRequested",
            cites: &["9"],
            run: a_finish_alone_closes_nothing,
        },
        Scenario {
            name: "elaborations: a finish with the facts of the close: paper--cache of elb-1, its stage draft waiting on its round, is refused with one of the two facts, naming the other, and closed by ada with later stages skipped and entry 9120, so draft reads finished, a@1 is withdrawn, the finish holds both facts, the place ends dropped with review never started, and a second close changes nothing; and with both facts a place of no elaboration is refused, and finished with none while a@1 waits it waits on the round",
            cites: &["9"],
            run: a_finish_with_the_facts_of_the_close,
        },
        Scenario {
            name: "elaborations: a close ends the talk: ada's request ends conclude's agent while it works, conclude finished by ada, and a second settle records nothing more; draft asleep on its round is finished with no agent started or closed; and where flume host stops between the finish and the agent's end, its next start ends the agent, the store holding one finish",
            cites: &["9"],
            run: a_close_ends_the_talk,
        },
        Scenario {
            name: "elaborations: a close ends the question: elb-1 closed while conclude waits on its question leaves conclude finished and the question with no answer, and a member's answer after it is answered not done",
            cites: &["9"],
            run: a_close_ends_the_question,
        },
        Scenario {
            name: "elaborations: a close withdraws what waits: a@1, which waits, is withdrawn once as elb-1 is closed and b@1, which was accepted, is not; and with a claim store that cannot be read till the last stage ended, the later stage runs, the place is kept with the words that a withdrawal is owed, and the next settle withdraws a@1 and removes the place",
            cites: &["9"],
            run: a_close_withdraws_what_waits,
        },
        Scenario {
            name: "elaborations: the stages after a close: publish, after the talk conclude of a simple kind and after the stage of claims conclude of a statechart kind, starts once elb-1 is closed and the place ends with its end; and closed while gather runs, gather reads finished, conclude finished with no start, which status names as passed over, and publish runs",
            cites: &["9"],
            run: the_stages_after_a_close,
        },
        Scenario {
            name: "elaborations: a retry of a stage that a close passed over: elb-1 closed in its talk conclude, whose later stage publish works, a retry of conclude with words, forced and not, is refused naming the close, publish's agent stays and the store holds nothing more, and the place ends with publish's end",
            cites: &["49", "4"],
            run: a_retry_of_a_stage_that_a_close_passed_over,
        },
        Scenario {
            name: "elaborations: a close that runs no later stage: a request with runs_later_stages false and nobody's name ends conclude's agent, withdraws a@1, starts no publish and ends the place dropped with words that say so, and it does so where flume host stops after the finish is written and starts again",
            cites: &["9"],
            run: a_close_that_runs_no_later_stage,
        },
        Scenario {
            name: "elaborations: uncommitted work stays: a place of elb-1 whose worktree holds a file that nobody committed ends, closed by a member and closed by a canceled intent, its worktree kept and status naming the file",
            cites: &["9"],
            run: uncommitted_work_stays,
        },
        Scenario {
            name: "elaborations: status of an elaboration: once ada accepted a@1 while conclude sleeps, status gives the place idle since the accept with a@1 accepted and not told, and once she closed elb-1, while publish runs, closed by ada and when",
            cites: &["2"],
            run: status_of_an_elaboration,
        },
        Scenario {
            name: "elaborations: a member's message: ada's new words of one signal and words of their own, sent to a place of elb-1 whose talk hibernates, resume the talk's session with one message that holds both, and read again after a restart they are answered done once; one whose signature does not hold, and one to a place that was closed, are answered not done with why, and no agent gets them",
            cites: &["14"],
            run: a_members_message,
        },
        Scenario {
            name: "elaborations: a member's message that waits: while the account's keys cannot be read, and while the place cannot be, it has no answer, the log says why once, and a later read does it; one for another computer's place, and one whose place does not stand yet, are left",
            cites: &["14"],
            run: a_members_message_waits,
        },
    ]
}

/// The elaboration that each `PlaceLaunched` of the store names.
fn launched_for(world: &World) -> Vec<Option<String>> {
    let events = world.drive.events().into_iter();
    events
        .filter(|event| event.name() == PLACE_LAUNCHED)
        .map(|event| event.args()["elaboration"].as_str().map(str::to_string))
        .collect()
}

fn a_place_keeps_its_elaboration(_: &()) -> Outcome {
    for elaboration in [Some(ELABORATION), None] {
        let world = World::new();
        let id = studying_in(&world, elaboration)?;
        world.restart();
        let named = elaboration.map(str::to_string);
        ensure_eq!(
            world.status(&id)?.elaboration.map(|of| of.id),
            named.clone(),
            "the elaboration that status gives"
        );
        ensure_eq!(
            launched_for(&world),
            vec![named],
            "the elaboration that PlaceLaunched holds"
        );
    }
    let world = World::new();
    studying_in(&world, None)?;
    let other = Launch {
        name: "other".into(),
        ..cache_of("study", Some("elb-1"))
    };
    let why = refused(&world.engine().launch(&other))?;
    ensure!(why.contains("elb-1"), "the refusal: {why}");
    Ok(())
}

/// The claim store's variable of the agent `identity`, as it was opened.
fn claims_variable(world: &World, identity: &Identity) -> Result<Option<String>, String> {
    let (command, _) = world.terminal.opened(identity).ok_or("no agent opened")?;
    Ok(command.env.get(CLAIMS_VARIABLE).cloned())
}

/// The host's pool of one account, which gives the claim store's variable
/// the value `another`.
fn an_account_of_another_value(world: &World) {
    let mut one = account("one", None);
    one.env = BTreeMap::from([(CLAIMS_VARIABLE.to_string(), "another".to_string())]);
    pool(world, "work", Strategy::FillFirst, vec![one]);
    world.host.set_host_pool(Some("work"));
}

fn an_agent_gets_the_id_of_its_claims(_: &()) -> Outcome {
    let world = World::new();
    an_account_of_another_value(&world);
    let id = talking_in(&world, true, Some(ELABORATION))?;
    let named = Some(ELABORATION.to_string());
    ensure_eq!(
        claims_variable(&world, &conclude_of(1))?,
        named.clone(),
        "the variable of the talk's agent"
    );
    if let Some(why) = world.engine().hibernate(&id, false).refusal() {
        return Err(format!("the hibernate was refused: {why}"));
    }
    world.message(&id, "ops", "go on")?;
    let resumed = Identity {
        resume: 1,
        ..conclude_of(1)
    };
    ensure_eq!(
        claims_variable(&world, &resumed)?,
        named,
        "the variable of the talk's resumed agent"
    );

    let world = World::new();
    an_account_of_another_value(&world);
    launched(&world.engine().launch(&launch("fix", "one", Some("fix it"))))?;
    world.settle(&World::id("fix", "one"));
    ensure_eq!(
        claims_variable(&world, &World::identity("fix", "one", "code", 1))?,
        Some("another".to_string()),
        "the variable of an agent of a repository that binds no claims profile"
    );
    Ok(())
}

/// The member who closes, by the id that a request names.
const ADA: &str = "mbr-ada";

/// The entry of the claim store's log at each close here.
const ENTRY: i64 = 9120;

/// `study` with the stage `publish` after its talk, which delivers commits; a
/// place of it is over at publish's end.
fn publishing() -> Kind {
    let mut kind = study();
    kind.stages[1].hibernates = true;
    kind.stages.push(stage(
        "publish",
        Some(Deliverable::Commits),
        "Publish {{name}}.\n\n{{needs}}",
    ));
    ends_by_itself(kind)
}

/// The place `study--cache` of `elb-1`, its kind [`publishing`], `gather`
/// begun.
fn gathering(world: &World) -> Result<PlaceId, String> {
    world.bind_claims();
    world.kinds.set_kinds(REPOSITORY, vec![publishing()]);
    world.agent.set_session(&conclude_of(1), "s-1");
    let carried = Carry::Yes {
        session: "s-1".into(),
    };
    world.agent.carry_to(FakeAgent::LOGIN, carried);
    launched(&world.engine.launch(&cache_of("study", Some(ELABORATION))))?;
    let id = World::id("study", "cache");
    world.settle(&id);
    reads(world, &id, "gather", StageState::Begun)?;
    Ok(id)
}

/// [`gathering`], its talk `conclude` begun.
pub(super) fn concluding(world: &World) -> Result<PlaceId, String> {
    let id = gathering(world)?;
    world.commit("study/cache", &["gather.md"]);
    world.settle(&id);
    reads(world, &id, "conclude", StageState::Begun)?;
    Ok(id)
}

/// The stage `stage` of the place, one whose work is over and that was removed
/// among them.
fn stage_read(world: &World, id: &PlaceId, stage: &str) -> Result<StageHeld, String> {
    let places = world.store.places().into_iter();
    places
        .filter_map(|place| world.held(&place))
        .filter(|held| held.place.location == id.0)
        .flat_map(|held| held.stages)
        .find(|of| of.name == stage)
        .ok_or_else(|| format!("no stage {stage}"))
}

/// The stage `stage` of the place reads `state`.
fn reads(world: &World, id: &PlaceId, stage: &str, state: StageState) -> Outcome {
    ensure_eq!(stage_read(world, id, stage)?.state, state, stage);
    Ok(())
}

/// The id that launched the place.
pub(super) fn launch_of(world: &World, id: &PlaceId) -> Result<String, String> {
    let held = world.held(id).ok_or("no held state")?;
    held.place
        .launch_id
        .ok_or_else(|| "the place names no launch".into())
}

/// The request to close the elaboration of `launch`, as the cloud writes it.
fn request(launch: &str, runs: bool, entry: i64, by: Option<&str>) -> Result<Event, String> {
    Event::read(
        "v10.ElaborationCloseRequested",
        json!({ "launch_id": launch, "runs_later_stages": runs, "boom_entry": entry,
                "requested_by": by, "at": "2026-12-28T12:00:01Z" }),
    )
    .map_err(|why| why.to_string())
}

/// flume host doing the requests to close as its lead does, none refused.
fn answers_closes(world: &World) -> Result<ClosesDone, String> {
    let done = world.engine().answer_closes(LOCAL_DRIVE)?;
    ensure_eq!(done.refused, Vec::<String>::new(), "the requests refused");
    Ok(done)
}

/// The request to close the place's elaboration, by `by`, which flume host
/// does.
fn closes(world: &World, id: &PlaceId, runs: bool, by: Option<&str>) -> Outcome {
    let launch = launch_of(world, id)?;
    world.drive.commit(&[request(&launch, runs, ENTRY, by)?])?;
    let done = answers_closes(world)?;
    ensure_eq!(done.closed, vec![launch], "the launches closed");
    Ok(())
}

/// Each `FinishRequested` of the store.
fn finishes(world: &World) -> Vec<Event> {
    let mut events = world.drive.events();
    events.retain(|event| event.name() == "v10.FinishRequested");
    events
}

/// The agents that the terminal was asked to close.
fn agents_closed(world: &World) -> Vec<String> {
    world.terminal.log.of("close")
}

/// The withdrawal of `version` for a close, as the fake claim store logs it.
fn withdrawn(version: &str) -> String {
    format!("withdraw {version} {LOCAL_DRIVE} its elaboration was closed")
}

/// The place's end and its words name an elaboration that was closed.
fn ends_closed(world: &World, id: &PlaceId) -> Outcome {
    let (outcome, words) = over_end(world, id)?;
    ensure_eq!(outcome.as_str(), "dropped", "the place's end");
    let words = words.unwrap_or_default();
    ensure!(
        words.contains("its elaboration was closed"),
        "the end's words: {words}"
    );
    Ok(())
}

/// Whether the store holds a start of the stage `stage`.
fn started(world: &World, stage: &str) -> bool {
    world
        .drive
        .events()
        .iter()
        .any(|event| event.name() == "v10.StageStarted" && event.args().to_string().contains(stage))
}

fn a_request_to_close_is_done_once(_: &()) -> Outcome {
    let world = World::new();
    let id = concluding(&world)?;
    let launch = launch_of(&world, &id)?;
    world.drive.commit(&[
        request(&launch, true, ENTRY, Some(ADA))?,
        request(&launch, false, 9200, None)?,
    ])?;
    ensure_eq!(
        answers_closes(&world)?.closed,
        vec![launch.clone()],
        "the launches closed"
    );
    world.restart();
    ensure_eq!(
        answers_closes(&world)?,
        ClosesDone::default(),
        "the same requests after a restart"
    );
    let finishes = finishes(&world);
    ensure_eq!(finishes.len(), 1, "the finishes");
    let args = finishes[0].args();
    ensure_eq!(
        (
            &args["requested_by"],
            &args["close"],
            &args["cause"],
            &args["forced"]
        ),
        (
            &json!(ADA),
            &json!({ "runs_later_stages": true, "boom_entry": ENTRY }),
            &json!(close_cause(&launch)),
            &json!(true)
        ),
        "the finish"
    );

    // A computer that was off.
    let world = World::new();
    let id = concluding(&world)?;
    let launch = launch_of(&world, &id)?;
    world
        .drive
        .commit(&[request(&launch, true, ENTRY, Some(ADA))?])?;
    world.restart();
    ensure_eq!(
        answers_closes(&world)?.closed,
        vec![launch.clone()],
        "the launches closed at the start"
    );
    reads(&world, &id, "conclude", StageState::Finished)?;

    // A place of another host.
    let other = World::new();
    let id = concluding(&other)?;
    let launch = launch_of(&other, &id)?;
    let world = World::new();
    world.drive.commit_as_another_host(&other.drive.events());
    world
        .drive
        .commit(&[request(&launch, true, ENTRY, Some(ADA))?])?;
    ensure_eq!(
        answers_closes(&world)?,
        ClosesDone::default(),
        "a request for another host's place"
    );
    ensure_eq!(self::finishes(&world).len(), 0, "the finishes recorded");
    Ok(())
}

fn a_closed_launch_is_not_launched(_: &()) -> Outcome {
    for taken in [false, true] {
        let world = World::new();
        world.keep_clone();
        world.bind_claims();
        let expires = world.host.now() + 30 * 60;
        let mut offer = Offer::new("launch-a", 1, expires);
        offer.elaboration = Some(Some(ELABORATION.into()));
        world.bring_offer(&offer);
        if taken {
            ensure_eq!(world.decide_offers()?.taken.len(), 1, "the takes");
        }
        let asked = request("launch-a", true, ENTRY, Some(ADA))?;
        world.offers_drive().commit_as_another_host(&[asked]);
        for _ in 0..2 {
            world.decide_offers()?;
        }
        ensure_eq!(world.takes().len(), usize::from(taken), "the takes");
        ensure_eq!(
            world.offers_drive().places()?.len(),
            0,
            format!("the places launched, its lease taken: {taken}")
        );
    }

    let world = World::new();
    world.bind_claims();
    world.kinds.set_kinds(REPOSITORY, vec![publishing()]);
    let gate = world.place.hold_makes();
    let made = std::thread::scope(|scope| {
        let engine = world.engine();
        let made = scope.spawn(move || engine.launch(&cache_of("study", Some(ELABORATION))));
        while gate.waiting() == 0 && !made.is_finished() {
            std::thread::yield_now();
        }
        let asked = request(LAUNCHED_BY, true, ENTRY, Some(ADA));
        let left = asked.and_then(|asked| {
            world.drive.commit(&[asked])?;
            answers_closes(&world)
        });
        gate.open();
        made.join().map(|_| left)
    });
    ensure_eq!(
        made.map_err(|_| "the launch panicked")??.left,
        vec![LAUNCHED_BY.to_string()],
        "the requests left while the place is made"
    );
    let id = World::id("study", "cache");
    ensure!(world.held(&id).is_some(), "the place was not made");
    world.settle(&id);
    ensure_eq!(world.terminal.log.count("open"), 0, "the agents opened");
    ensure_eq!(
        answers_closes(&world)?.closed,
        vec![LAUNCHED_BY.to_string()],
        "the launches closed"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "the agents opened");
    ends_closed(&world, &id)
}

fn a_late_request(_: &()) -> Outcome {
    let world = World::new();
    let first = gathering(&world)?;
    let launch = launch_of(&world, &first)?;
    if let Some(why) = world.engine().drop_place(&first, true).refusal() {
        return Err(format!("the drop was refused: {why}"));
    }
    launched(&world.engine().launch(&Launch {
        id: Some("fedcba9876543210fedcba9876543210".into()),
        name: "again".into(),
        ..cache_of("study", Some(ELABORATION))
    }))?;
    let again = World::id("study", "again");
    world.settle(&again);
    world
        .drive
        .commit(&[request(&launch, true, ENTRY, Some(ADA))?])?;
    ensure_eq!(
        answers_closes(&world)?,
        ClosesDone::default(),
        "a request for the first launch"
    );
    reads(&world, &again, "gather", StageState::Begun)?;
    ensure_eq!(finishes(&world).len(), 0, "the finishes");
    Ok(())
}

fn a_finish_alone_closes_nothing(_: &()) -> Outcome {
    let world = World::new();
    let id = concluding(&world)?;
    for force in [false, true] {
        let why = refused(&world.engine().finish(&id, force))?;
        ensure!(
            why.contains("its page") && why.contains("Rollway's command"),
            "the refusal: {why}"
        );
    }
    ensure_eq!(finishes(&world).len(), 0, "the finishes");
    reads(&world, &id, "conclude", StageState::Begun)
}

fn a_finish_with_the_facts_of_the_close(_: &()) -> Outcome {
    let world = World::new();
    let id = drafting_in(&world, paper(false), Some(ELABORATION))?;
    delivered_draft(&world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    reads(&world, &id, "draft", StageState::Hibernating)?;
    let by = || Some("ada".to_string());
    for (runs, entry, lacks) in [
        (Some(false), None, "--boom-entry"),
        (None, Some(ENTRY), "--later-stages"),
    ] {
        let answer = world.engine().finish_closing(&id, false, runs, entry, by());
        let why = refused(&answer)?;
        ensure!(
            why.contains(&format!("together with {lacks}")),
            "the refusal of one fact: {why}"
        );
    }
    ensure_eq!(finishes(&world).len(), 0, "the finishes");
    let answer = world
        .engine()
        .finish_closing(&id, false, Some(false), Some(ENTRY), by());
    ensure!(answer.refusal().is_none(), "the close: {answer:?}");
    reads(&world, &id, "draft", StageState::Finished)?;
    ensure_eq!(withdrawals(&world), vec![withdrawn("a@1")], "withdrawn");
    let held = finishes(&world);
    ensure_eq!(held.len(), 1, "the finishes");
    ensure_eq!(
        (
            &held[0].args()["requested_by"],
            &held[0].args()["close"],
            &held[0].args()["forced"]
        ),
        (
            &json!("ada"),
            &json!({ "runs_later_stages": false, "boom_entry": ENTRY }),
            &json!(false)
        ),
        "the finish"
    );
    ensure!(!started(&world, "review"), "review started");
    ends_closed(&world, &id)?;
    world
        .engine()
        .finish_closing(&id, true, Some(true), Some(ENTRY), None);
    ensure_eq!(finishes(&world).len(), 1, "the finishes after a second");

    let world = World::new();
    let id = talking_in(&world, true, None)?;
    let why = refused(
        &world
            .engine()
            .finish_closing(&id, true, Some(true), Some(ENTRY), by()),
    )?;
    ensure!(why.contains("runs no elaboration"), "the refusal: {why}");
    ensure_eq!(finishes(&world).len(), 0, "the finishes");
    world.answers(&id, FakeClaimStore::waiting(&["a@1"]));
    let answer = world.engine().finish(&id, false);
    ensure!(answer.refusal().is_none(), "the finish: {answer:?}");
    reads(&world, &id, "conclude", StageState::Hibernating)
}

fn a_close_ends_the_talk(_: &()) -> Outcome {
    let world = World::new();
    let id = concluding(&world)?;
    let working = |world: &World| {
        let talk = conclude_of(1);
        world.terminal.set_state(&talk, AgentState::Working);
    };
    working(&world);
    closes(&world, &id, true, Some(ADA))?;
    let ended = format!("close {}", conclude_of(1));
    ensure!(
        agents_closed(&world).contains(&ended),
        "the talk's agent was not ended"
    );
    reads(&world, &id, "conclude", StageState::Finished)?;
    ensure_eq!(
        finishes(&world)[0].args()["requested_by"],
        json!(ADA),
        "who finished it"
    );
    world.settle(&id);
    let written = world.drive.events().len();
    world.settle(&id);
    ensure_eq!(world.drive.events().len(), written, "the events");
    world.restarts_as_it_stood(&id)?;

    // A stage of claims that sleeps.
    let world = World::new();
    let id = drafting_in(&world, paper(false), Some(ELABORATION))?;
    delivered_draft(&world, &id, FakeClaimStore::waiting(&["a@1"]))?;
    let closed = agents_closed(&world);
    closes(&world, &id, true, Some(ADA))?;
    reads(&world, &id, "draft", StageState::Finished)?;
    ensure_eq!(agents_closed(&world), closed, "the agents closed");
    ensure_eq!(
        stage_of(&world, &id, "draft")?.start.map(|of| of.identity),
        Some(draft_of(1)),
        "draft's start"
    );

    // A stop between the finish and the agent's end.
    let world = World::new();
    let id = concluding(&world)?;
    working(&world);
    let launch = launch_of(&world, &id)?;
    let asked = request(&launch, true, ENTRY, Some(ADA))?;
    world.drive.commit(&[asked])?;
    world
        .drive
        .stop_beside(CallType::CloseAgent, StopAt::BeforeItsEvent);
    ensure_eq!(
        halted(|| world.engine().answer_closes(LOCAL_DRIVE))?,
        STOPS,
        "why it ended"
    );
    ensure!(
        !agents_closed(&world).contains(&ended),
        "the talk's agent ended before the stop"
    );
    world.restart_after_a_halt();
    answers_closes(&world)?;
    world.settle(&id);
    ensure!(
        agents_closed(&world).contains(&ended),
        "the talk's agent was not ended after the restart"
    );
    ensure_eq!(finishes(&world).len(), 1, "the finishes");
    reads(&world, &id, "publish", StageState::Begun)
}

fn a_close_ends_the_question(_: &()) -> Outcome {
    let world = World::new();
    let id = concluding(&world)?;
    let start = stage_of(&world, &id, "conclude")?;
    let start = start.start.ok_or("conclude has no start")?;
    let asked = world.engine.needs(
        &start.identity.to_string(),
        &start.secret.0,
        "Which of the two?",
        StopKind::NeedsAnswer,
    );
    ensure!(asked.refusal().is_none(), "the stop-short: {asked:?}");
    world.settle(&id);
    let asked = question(&world, &id, "stage/conclude/1")?;
    let place = store_id(&world, &id)?;
    closes(&world, &id, true, Some(ADA))?;
    reads(&world, &id, "conclude", StageState::Finished)?;
    let of_conclude = |event: &Event| event.name() == "v10.QuestionAnswered";
    ensure!(
        !world.drive.events().iter().any(of_conclude),
        "an answer was recorded"
    );
    let made = make(&world, &place, &asked.id, "answer", Some("the first"), 1)?;
    answer_moves(&world)?;
    answered_not_done(&world, &made, &[])
}

fn a_close_withdraws_what_waits(_: &()) -> Outcome {
    let world = World::new();
    let id = concluding(&world)?;
    round_ends(&world, &id, |at| {
        FakeClaimStore::accepted("ada", 14, at, &["b@1"])
    });
    round_ends(&world, &id, |_| FakeClaimStore::waiting(&["a@1"]));
    closes(&world, &id, true, Some(ADA))?;
    world.settle(&id);
    ensure_eq!(withdrawals(&world), vec![withdrawn("a@1")], "withdrawn");

    let world = World::new();
    let id = concluding(&world)?;
    world.answers(&id, FakeClaimStore::waiting(&["a@1"]));
    let unread = "the store cannot be opened";
    world.claim_store.cannot_read(Some(unread));
    closes(&world, &id, true, Some(ADA))?;
    reads(&world, &id, "publish", StageState::Begun)?;
    let owed = world.status(&id)?.elaboration.and_then(|of| of.owed);
    ensure!(
        owed.as_deref().is_some_and(|owed| owed.contains(unread)),
        "what status says is owed: {owed:?}"
    );
    published(&world, &id);
    let phase = format!("{:?}", world.status(&id)?.phase);
    ensure!(
        phase.contains("still owed") && phase.contains(unread),
        "the place is kept with no words of what is owed: {phase}"
    );
    ensure_eq!(world.place.log.count("remove"), 0, "the removals");
    world.claim_store.cannot_read(None);
    for _ in 0..2 {
        world.engine().settle(None);
    }
    ensure_eq!(withdrawals(&world), vec![withdrawn("a@1")], "withdrawn");
    ensure_eq!(world.place.log.count("remove"), 1, "the removals");
    Ok(())
}

/// publish commits its page and the place settles.
fn published(world: &World, id: &PlaceId) {
    world.commit("study/cache", &["page.md"]);
    world.settle(id);
}

/// A statechart kind of elb-1's: `main.conclude` delivers claims, then
/// `main.publish` commits.
fn charted() -> Kind {
    let text = statecharts::BUILD_TEST
        .replace("states.build", "states.conclude")
        .replace("\"build\"", "\"conclude\"")
        .replace("states.test", "states.publish")
        .replace("\"test\"", "\"publish\"");
    let of = |deliverable, prompt| chart_stage(listed(1), deliverable, prompt);
    let stages = vec![
        ("main.conclude", of(Deliverable::Claims, "Conclude.")),
        ("main.publish", of(Deliverable::Commits, "Publish.")),
    ];
    ends_by_itself(chart_kind("bt", &text, stages))
}

fn the_stages_after_a_close(_: &()) -> Outcome {
    let world = World::new();
    let id = concluding(&world)?;
    closes(&world, &id, true, Some(ADA))?;
    reads(&world, &id, "publish", StageState::Begun)?;
    published(&world, &id);
    ensure_eq!(over_end(&world, &id)?.0, "done", "the place's end");

    let world = World::new();
    world.bind_claims();
    world.kinds.set_kinds(REPOSITORY, vec![charted()]);
    launched(&world.engine.launch(&cache_of("bt", Some(ELABORATION))))?;
    let id = World::id("bt", "cache");
    statecharts::settles(&world, &id, 2);
    reads(&world, &id, "main.conclude#1/1", StageState::Begun)?;
    closes(&world, &id, true, Some(ADA))?;
    statecharts::settles(&world, &id, 2);
    reads(&world, &id, "main.conclude#1/1", StageState::Finished)?;
    reads(&world, &id, "main.publish#1/1", StageState::Begun)?;
    world.restarts_as_it_stood(&id)?;
    world.commit("bt/cache", &["page.md"]);
    statecharts::settles(&world, &id, 3);
    ensure_eq!(over_end(&world, &id)?.0, "done", "the place's end");

    // Closed before its talk.
    let world = World::new();
    let id = gathering(&world)?;
    closes(&world, &id, true, Some(ADA))?;
    reads(&world, &id, "gather", StageState::Finished)?;
    let conclude = stage_of(&world, &id, "conclude")?;
    ensure_eq!(
        (conclude.state, conclude.starts),
        (StageState::Finished, 0),
        "conclude, and its starts"
    );
    let status = world.status(&id)?.elaboration.ok_or("no elaboration")?;
    ensure_eq!(
        status.passed_over,
        vec!["conclude".to_string()],
        "the stages passed over"
    );
    reads(&world, &id, "publish", StageState::Begun)?;
    world.restarts_as_it_stood(&id)
}

fn a_retry_of_a_stage_that_a_close_passed_over(_: &()) -> Outcome {
    let world = World::new();
    let id = concluding(&world)?;
    closes(&world, &id, true, Some(ADA))?;
    reads(&world, &id, "publish", StageState::Begun)?;
    let closed = agents_closed(&world);
    let events = world.drive.events().len();
    for force in [false, true] {
        let talk = flume_core::Retry::Stage("conclude".into());
        let words = Some("say more".to_string());
        let retried = world.engine().retry(&id, talk, words, force);
        let why = retried.refusal().ok_or("the retry was taken")?;
        ensure!(why.contains("starts no more"), "the refusal: {why}");
    }
    ensure_eq!(agents_closed(&world), closed, "the agents closed");
    ensure_eq!(world.drive.events().len(), events, "the store's events");
    reads(&world, &id, "publish", StageState::Begun)?;
    published(&world, &id);
    ensure_eq!(over_end(&world, &id)?.0, "done", "the place's end");
    Ok(())
}

fn a_close_that_runs_no_later_stage(_: &()) -> Outcome {
    let ended = format!("close {}", conclude_of(1));
    for stops in [false, true] {
        let world = World::new();
        let id = concluding(&world)?;
        world.answers(&id, FakeClaimStore::waiting(&["a@1"]));
        if stops {
            let launch = launch_of(&world, &id)?;
            world
                .drive
                .commit(&[request(&launch, false, ENTRY, None)?])?;
            world
                .drive
                .stop_beside(CallType::CloseAgent, StopAt::BeforeItsEvent);
            halted(|| world.engine().answer_closes(LOCAL_DRIVE))?;
            world.restart_after_a_halt();
            world.settle(&id);
        } else {
            closes(&world, &id, false, None)?;
        }
        ensure!(
            agents_closed(&world).contains(&ended),
            "the talk's agent was not ended, with a stop: {stops}"
        );
        ensure_eq!(withdrawals(&world), vec![withdrawn("a@1")], "withdrawn");
        ensure!(!started(&world, "publish"), "publish started");
        ensure_eq!(finishes(&world).len(), 1, "the finishes");
        ends_closed(&world, &id)?;
    }
    Ok(())
}

fn uncommitted_work_stays(_: &()) -> Outcome {
    for runs in [true, false] {
        let world = World::new();
        let id = concluding(&world)?;
        world.place.set_holds(
            &id.0,
            Holds {
                untracked: vec!["scratch.txt".into()],
                ..Holds::default()
            },
        );
        closes(&world, &id, runs, runs.then_some(ADA))?;
        if runs {
            published(&world, &id);
        }
        let outcome = over_end(&world, &id)?.0;
        ensure_eq!(outcome == "done", runs, "whether the place ended done");
        let phase = world.status(&id)?.phase;
        ensure!(
            matches!(&phase, Phase::Over { kept: Some(Kept::Holds { holds }), .. } if holds.untracked == ["scratch.txt"]),
            "status names not the file: {phase:?}"
        );
        ensure_eq!(world.place.log.count("remove"), 0, "the removals");
    }
    Ok(())
}

fn status_of_an_elaboration(_: &()) -> Outcome {
    let world = World::new();
    let id = concluding(&world)?;
    round_ends(&world, &id, |_| FakeClaimStore::waiting(&["a@1"]));
    if let Some(why) = world.engine().hibernate(&id, false).refusal() {
        return Err(format!("the hibernate was refused: {why}"));
    }
    round_ends(&world, &id, accepted);
    let at = world.host.now();
    let of = world.status(&id)?.elaboration.ok_or("no elaboration")?;
    ensure_eq!(
        (of.stands, of.since),
        (ElaborationStands::Idle, Some(at)),
        "how it stands, and since when"
    );
    ensure_eq!(
        untold(&world, &id)?,
        vec![("accepted".to_string(), vec!["a@1".to_string()])],
        "the answers not told"
    );
    world.host.advance(60);
    let at = world.host.now();
    closes(&world, &id, true, Some("ada"))?;
    reads(&world, &id, "publish", StageState::Begun)?;
    let of = world.status(&id)?.elaboration.ok_or("no elaboration")?;
    ensure_eq!(
        (of.stands, of.since, of.closed_by),
        (ElaborationStands::Closed, Some(at), Some("ada".to_string())),
        "how it stands, since when, and who closed it"
    );
    Ok(())
}

pub(super) const GO_ON: &str = "019b6a10-0010-7c44-a155-6e7f8091a2b3";
const AGAIN: &str = "019b6a14-9400-7d55-b266-7f8091a2b3c4";

/// The message `id` of ada to the launch `launch`, as the cloud writes it, whose
/// signature a test's ledger judges.
pub(super) fn sent(id: &str, launch: &str) -> Result<Event, String> {
    Event::read(
        "v10.MemberMessageSent",
        json!({ "message_id": id, "launch_id": launch,
                "said": [{ "signal": "palette/dlv-1#1", "words": "The shop closes at noon." }],
                "words": "Go on with what a page shows.", "by": ADA,
                "envelope": { "payloadType": "application/vnd.in-toto+json", "payload": "e30=",
                              "signatures": [{ "keyid": format!("SHA256:{}", "a".repeat(43)),
                                               "sig": "e30=" }] },
                "at": "2026-12-29T14:00:00Z" }),
    )
    .map_err(|why| why.to_string())
}

/// flume host doing the members' messages as its lead does, each signature
/// found as `found`, none refused.
pub(super) fn does_messages(
    world: &World,
    found: &Signature,
) -> Result<MemberMessagesDone, String> {
    let open = world.engine().member_messages_open(LOCAL_DRIVE)?;
    let found = open.into_iter().map(|sent| (sent.id, found.clone()));
    let done = world
        .engine()
        .answer_member_messages(LOCAL_DRIVE, None, &found.collect())?;
    ensure_eq!(done.refused, Vec::<String>::new(), "the answers refused");
    Ok(done)
}

/// The keys of the messages to agents that hold ada's words.
fn told(world: &World) -> Result<Vec<String>, String> {
    let messages = messages::messages(world)?.into_iter();
    Ok(messages
        .filter(|of| of.message.contains("Go on with what a page shows."))
        .map(|of| of.key)
        .collect())
}

/// Each answer to the message `id` that the store holds.
fn answers_of(world: &World, id: &str) -> Vec<Event> {
    let mut events = world.drive.events();
    events.retain(|event| {
        event.name() == "v10.MemberMessageAnswered" && event.args()["message_id"] == id
    });
    events
}

/// The message `id` has one answer, not done, which says `why`.
fn not_done(world: &World, id: &str, why: &str) -> Outcome {
    let answers = answers_of(world, id);
    ensure_eq!(answers.len(), 1, "the answers");
    let args = answers[0].args();
    ensure_eq!(args["done"], json!(false), "whether it was done");
    let words = args["words"].as_str().unwrap_or_default();
    ensure!(words.contains(why), "the answer says not {why}: {words}");
    Ok(())
}

fn a_members_message(_: &()) -> Outcome {
    let world = World::new();
    let id = concluding(&world)?;
    let launch = launch_of(&world, &id)?;
    if let Some(why) = world.engine().hibernate(&id, false).refusal() {
        return Err(format!("the hibernate was refused: {why}"));
    }
    reads(&world, &id, "conclude", StageState::Hibernating)?;
    world.drive.commit(&[sent(GO_ON, &launch)?])?;
    let done = does_messages(&world, &Signature::Holds)?;
    ensure_eq!(done.answered.len(), 1, "the messages answered");
    world.settle(&id);
    let talk = stage_read(&world, &id, "conclude")?;
    ensure!(
        talk.state != StageState::Hibernating,
        "the talk still hibernates"
    );
    let carried = talk.start.and_then(|start| start.conversation);
    ensure!(
        carried.is_some_and(|of| of.carried),
        "the talk's session was not resumed"
    );
    let of = messages::messages(&world)?;
    let of: Vec<_> = of.iter().filter(|of| of.key.contains(GO_ON)).collect();
    ensure_eq!(of.len(), 1, "the messages recorded");
    for part in [
        "palette/dlv-1#1",
        "The shop closes at noon.",
        "Go on with what a page shows.",
    ] {
        ensure!(of[0].message.contains(part), "it lacks {part}");
    }
    world.restart();
    ensure_eq!(
        does_messages(&world, &Signature::Holds)?,
        MemberMessagesDone::default(),
        "the same message read again"
    );
    let answers = answers_of(&world, GO_ON);
    ensure_eq!(answers.len(), 1, "the answers");
    ensure_eq!(
        answers[0].args()["done"],
        json!(true),
        "whether it was done"
    );

    // One whose signature does not hold.
    let recorded = told(&world)?;
    world.drive.commit(&[sent(AGAIN, &launch)?])?;
    does_messages(&world, &Signature::Fails("no key signed it".into()))?;
    not_done(&world, AGAIN, "no key signed it")?;
    ensure_eq!(
        told(&world)?,
        recorded,
        "the messages after a bad signature"
    );

    // A place that was closed.
    let world = World::new();
    let id = concluding(&world)?;
    let launch = launch_of(&world, &id)?;
    closes(&world, &id, true, Some(ADA))?;
    world.drive.commit(&[sent(GO_ON, &launch)?])?;
    does_messages(&world, &Signature::Holds)?;
    not_done(&world, GO_ON, "was closed")?;
    published(&world, &id);
    over_end(&world, &id)?;
    world.drive.commit(&[sent(AGAIN, &launch)?])?;
    does_messages(&world, &Signature::Holds)?;
    not_done(&world, AGAIN, &launch)?;
    ensure_eq!(told(&world)?, Vec::<String>::new(), "the messages recorded");
    Ok(())
}

fn a_members_message_waits(_: &()) -> Outcome {
    let world = World::new();
    let id = concluding(&world)?;
    let launch = launch_of(&world, &id)?;
    world.drive.commit(&[sent(GO_ON, &launch)?])?;
    let unread = Signature::Unread("the ledger is behind its head".into());
    for _ in 0..2 {
        let done = does_messages(&world, &unread)?;
        ensure_eq!(done.left, vec![GO_ON.to_string()], "the messages left");
    }
    ensure_eq!(answers_of(&world, GO_ON).len(), 0, "the answers");
    ensure_eq!(told(&world)?, Vec::<String>::new(), "the messages recorded");
    let said = |world: &World, why: &str| {
        let lines = world.host.logged.calls().into_iter();
        lines.filter(|line| line.contains(why)).count()
    };
    ensure_eq!(
        said(&world, "the ledger is behind its head"),
        1,
        "the log's lines of why"
    );
    let done = does_messages(&world, &Signature::Holds)?;
    ensure_eq!(done.answered.len(), 1, "the messages answered later");
    ensure_eq!(told(&world)?.len(), 1, "the messages recorded later");

    // A place whose records do not read.
    let place = world.engine().places_of_drive(LOCAL_DRIVE)?.remove(0);
    let why = "an event of a later flume";
    world.drives.host().unreadable_place(&place, Some(why));
    world.restart();
    world.drive.commit(&[sent(AGAIN, &launch)?])?;
    for _ in 0..2 {
        let done = does_messages(&world, &Signature::Holds)?;
        ensure_eq!(done.left, vec![AGAIN.to_string()], "the messages left");
    }
    ensure_eq!(answers_of(&world, AGAIN).len(), 0, "the answers");
    let what = format!("the message {AGAIN}");
    ensure_eq!(said(&world, &what), 1, "the log's lines of the place");
    world.drives.host().unreadable_place(&place, None);
    let done = does_messages(&world, &Signature::Holds)?;
    ensure_eq!(
        done.answered.len(),
        1,
        "the messages answered once it reads"
    );

    // A place of another host, and a launch with no place yet.
    let other = World::new();
    let id = concluding(&other)?;
    let launch = launch_of(&other, &id)?;
    let world = World::new();
    world.drive.commit_as_another_host(&other.drive.events());
    world
        .drive
        .commit(&[sent(GO_ON, &launch)?, sent(AGAIN, "lch-to-come")?])?;
    ensure_eq!(
        does_messages(&world, &Signature::Holds)?,
        MemberMessagesDone::default(),
        "messages of no place here"
    );
    Ok(())
}
