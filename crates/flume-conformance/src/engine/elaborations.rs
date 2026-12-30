//! An elaboration, one talk on one subject that goes on after each answer
//! until it is closed (an-elaboration-stays-open-until-it-is-closed): its
//! place keeps it, and each agent of the place gets the one id of its
//! claims. The statement's clause list holds no clause of these decisions'
//! own, so each scenario cites its kin's: 2 for a launch and what it keeps,
//! 30 for what an agent starts with.

use super::account_pools::{account, pool};
use super::proposing_stages::{cache_of, conclude_of, studying_in, talking_in, ELABORATION};
use super::selected::PLACE_LAUNCHED;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_fakes::CLAIMS_VARIABLE;
use flume_seams::*;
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
