//! A stage that proposes claims to the store its repository's claims
//! profile reaches. Its launch is refused whole where it cannot propose,
//! and the place keeps its origin
//! (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
//! flume-refuses-a-launch-that-asks-for-more-than-it-runs). Its prompt
//! gives its origin and its wait on the person's round. The statement's
//! clause list holds no clause of this decision's own, so each scenario
//! cites its kin's: 4 for a refusal, 28 for a prompt.

use super::world::*;
use crate::{ensure, Outcome, Scenario};
use flume_seams::*;

/// The study place `cache`, its kind's conclude proposing `proposes`,
/// launched with the repository binding the fake claims and gather begun.
pub fn studying(world: &World, proposes: &[&str]) -> Result<PlaceId, String> {
    world.bind_claims();
    declaring(world, vec![study(proposes)]);
    let id = World::id("study", "cache");
    launched(
        &world
            .engine
            .launch(&launch("study", "cache", Some("weigh it"))),
    )?;
    world.settle(&id);
    match world.stage_state(&id, "gather") {
        Some(StageState::Begun) => Ok(id),
        other => Err(format!("gather did not begin: {other:?}")),
    }
}

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "proposing stages: No claims profile: a repository whose profiles table names no claims profile launching a kind whose stage conclude proposes decision is refused naming the kind, conclude and that it binds no claims profile, and nothing is made or held",
            cites: &["4"],
            run: no_claims_profile,
        },
        Scenario {
            name: "proposing stages: An origin the claims profile refuses: the fake claims refusing the place's origin, the launch is refused naming the kind, conclude and the profile's words, and nothing is made",
            cites: &["4"],
            run: an_origin_the_claims_profile_refuses,
        },
        Scenario {
            name: "proposing stages: A kind of claim the store does not keep: conclude proposing ruling, which the fake claims do not keep, the launch is refused naming the kind, conclude and ruling, and nothing is made",
            cites: &["4"],
            run: a_kind_of_claim_the_store_does_not_keep,
        },
        Scenario {
            name: "proposing stages: A repeating stage that proposes: a kind whose stage build repeats per task group and proposes term is refused naming the kind, build and that flume runs no repeating stage that proposes, and nothing is made",
            cites: &["4"],
            run: a_repeating_stage_that_proposes,
        },
        Scenario {
            name: "proposing stages: The words of a stage that proposes: conclude, proposing narrative and decision, is given its own text, then its place's origin, the kinds, and that flume waits on the person's round, then the way to stop short; gather, which proposes nothing, none of them",
            cites: &["28"],
            run: the_words_of_a_stage_that_proposes,
        },
    ]
}

/// The origin the fake claims name for the place `study--cache`.
pub const ORIGIN: &str = "elaboration:acme/study--cache";

/// The repository's kind `study`, landing nothing: `gather`, delivering
/// commits and proposing nothing, then `conclude`, a conversation that
/// proposes `proposes`.
pub fn study(proposes: &[&str]) -> Kind {
    let gather = stage(
        "gather",
        Some(Deliverable::Commits),
        "Gather {{name}}.\n\n{{brief}}\n\n{{needs}}",
    );
    let mut conclude = stage(
        "conclude",
        None,
        "Conclude {{name}}.\n\n{{#words}}{{words}}\n\n{{/words}}{{needs}}",
    );
    conclude.proposes = proposes.iter().map(|kind| kind.to_string()).collect();
    kind("study", false, vec![gather, conclude])
}

/// The world's repository declaring `kinds`.
fn declaring(world: &World, kinds: Vec<Kind>) {
    world.kinds.set_kinds(REPOSITORY, kinds);
}

/// The refusal of a launch of `kind` named `name`, with nothing made or
/// held, and no place's origin named.
fn refused_whole(world: &World, kind: &str, name: &str) -> Result<String, String> {
    let reason = refused(&world.engine.launch(&launch(kind, name, Some("weigh it"))))?;
    ensure!(
        world.place.log.count("make") == 0,
        "a place was made: {:?}",
        world.place.log.calls()
    );
    ensure!(world.store.places().is_empty(), "held state was left");
    Ok(reason)
}

/// `reason` names each of `named`.
fn names_each(reason: &str, named: &[&str]) -> Outcome {
    for word in named {
        ensure!(
            reason.contains(word),
            "the refusal names not {word}: {reason}"
        );
    }
    Ok(())
}

fn no_claims_profile(_: &()) -> Outcome {
    let world = World::new();
    declaring(&world, vec![study(&["decision"])]);
    let reason = refused_whole(&world, "study", "cache")?;
    names_each(
        &reason,
        &[
            "study",
            "conclude",
            "binds no claims profile for it to propose through",
        ],
    )?;
    ensure!(
        world.claims.log.calls().is_empty(),
        "the fake claims were asked: {:?}",
        world.claims.log.calls()
    );
    Ok(())
}

fn an_origin_the_claims_profile_refuses(_: &()) -> Outcome {
    let world = World::new();
    world.bind_claims();
    declaring(&world, vec![study(&["decision"])]);
    world
        .claims
        .refuse_origin("study--cache", "boom finds no repository for this folder");
    let reason = refused_whole(&world, "study", "cache")?;
    names_each(
        &reason,
        &[
            "study",
            "conclude",
            "boom finds no repository for this folder",
        ],
    )
}

fn a_kind_of_claim_the_store_does_not_keep(_: &()) -> Outcome {
    let world = World::new();
    world.bind_claims();
    world.claims.keep_kinds(&["decision", "narrative"]);
    declaring(&world, vec![study(&["ruling"])]);
    let reason = refused_whole(&world, "study", "cache")?;
    names_each(&reason, &["study", "conclude", "ruling"])?;
    ensure!(
        world.claims.log.count("origin") == 0,
        "an origin was named for a kind the store does not keep"
    );
    Ok(())
}

fn a_repeating_stage_that_proposes(_: &()) -> Outcome {
    let world = World::new();
    world.bind_claims();
    let mut build = stage(
        "build",
        Some(Deliverable::TasksTicked),
        "Build {{change}}.\n\n{{group}}\n\n{{needs}}",
    );
    build.repeats = true;
    build.proposes = vec!["term".into()];
    declaring(&world, vec![kind("make", false, vec![build])]);
    let reason = refused_whole(&world, "make", "cache")?;
    names_each(
        &reason,
        &[
            "make",
            "build",
            "flume runs no repeating stage that proposes",
        ],
    )
}

fn the_words_of_a_stage_that_proposes(_: &()) -> Outcome {
    let world = World::new();
    world.claims.name_origin("study--cache", ORIGIN);
    let id = studying(&world, &["narrative", "decision"])?;
    let gather = World::identity("study", "cache", "gather", 1);
    let gathered = world.prompt(&id, &gather).ok_or("gather's prompt")?;
    world.commit("study/cache", &["gather.md"]);
    world.settle(&id);
    let conclude = World::identity("study", "cache", "conclude", 1);
    let concluded = world.prompt(&id, &conclude).ok_or("conclude's prompt")?;
    let way = flume_core::way_to_stop_short(world.agent.as_ref(), &conclude);
    let at = |words: &str| {
        concluded
            .find(words)
            .ok_or_else(|| format!("conclude's prompt holds not {words:?}: {concluded}"))
    };
    let order = [
        at("Conclude cache.")?,
        at(ORIGIN)?,
        at("narrative and decision")?,
        at("flume waits on the person's round")?,
        at(&way)?,
    ];
    ensure!(
        order.windows(2).all(|pair| pair[0] < pair[1]),
        "conclude's prompt holds its own text, the origin, the kinds, the wait and the way to stop short out of order: {concluded}"
    );
    for words in [ORIGIN, "proposes claims", "person's round"] {
        ensure!(
            !gathered.contains(words),
            "gather's prompt holds {words:?}: {gathered}"
        );
    }
    Ok(())
}
