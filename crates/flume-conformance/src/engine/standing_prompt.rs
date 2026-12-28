//! The texts of a launch in what an agent starts with ahead of its prompt,
//! where its stage lists them: the goals and its intent's words, with its
//! stage's standing instructions and its settings' instructions, as written
//! and the same for each agent of one repository, intent and stage
//! (an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order,
//! a-sessions-context-comes-in-layers-from-the-drive-to-the-piece-of-work).
//! The goals are the launch's, else the repository's
//! (the-goals-and-briefs-are-the-callers-or-the-repositorys-and-never-a-kinds),
//! and the intent's words the launch's, else the claims store's, which an
//! agent reads again with the claims accepted under it
//! (an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
//! The statement's clause list holds no clause of these claims' own, so each
//! scenario cites its kin's: 4 for a refusal, 28 for a prompt, 56 for
//! status.

use super::agent_settings::opened;
use super::base_places::{forecast_conflict, mend, mend_fix, train_naming};
use super::launch_offers::launched_from;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::machine::materials;
use flume_core::{Answer, Retry, TextStatus, INTENT_AGAIN, LAYERS_APART};
use flume_fakes::FakeAgent;
use flume_seams::*;
use std::sync::Arc;

const GOALS: &str = "# Goals\n\nEach page is quick.\n";
const WORDS: &str = "Checkout takes under a minute.\n\nA signal: the time that checkout takes.";
const STORED: &str = "Checkout is quick, as the store has it.";
const VERSION: &str = "93d0eae827c6";

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "standing prompt: two places of one intent start alike",
            cites: &["28"],
            run: two_places_of_one_intent_start_alike,
        },
        Scenario {
            name: "standing prompt: the goals are the launch's, else the repository's",
            cites: &["28"],
            run: the_goals_are_the_launchs_else_the_repositorys,
        },
        Scenario {
            name: "standing prompt: an intent's words are the launch's, else the store's",
            cites: &["28"],
            run: an_intents_words_are_the_launchs_else_the_stores,
        },
        Scenario {
            name: "standing prompt: an offered launch reads its intent's words when it is taken",
            cites: &["28"],
            run: an_offered_launch_reads_its_intents_words_when_taken,
        },
        Scenario {
            name: "standing prompt: a launch whose words cannot stand is refused",
            cites: &["4"],
            run: a_launch_whose_words_cannot_stand_is_refused,
        },
        Scenario {
            name: "standing prompt: standing instructions that ask for a part refuse the launch",
            cites: &["4"],
            run: standing_instructions_that_ask_for_a_part_refuse_the_launch,
        },
        Scenario {
            name: "standing prompt: a program with no way to take it gets it first in its prompt",
            cites: &["28"],
            run: a_program_with_no_way_gets_it_first_in_its_prompt,
        },
        Scenario {
            name: "standing prompt: an agent asks for its intent again",
            cites: &["28"],
            run: an_agent_asks_for_its_intent_again,
        },
        Scenario {
            name: "standing prompt: the prompt names flume intent",
            cites: &["28"],
            run: the_prompt_names_flume_intent,
        },
        Scenario {
            name: "standing prompt: a stage may leave out the goals and the intent",
            cites: &["28"],
            run: a_stage_may_leave_out_the_goals_and_the_intent,
        },
        Scenario {
            name: "standing prompt: flume prompt gives both",
            cites: &["28"],
            run: flume_prompt_gives_both,
        },
        Scenario {
            name: "standing prompt: status names each source",
            cites: &["56"],
            run: status_names_each_source,
        },
        Scenario {
            name: "standing prompt: a fix carries its base place's goals and intent",
            cites: &["28"],
            run: a_fix_carries_its_base_places_goals_and_intent,
        },
    ]
}

/// The standing prompt that the start under `identity` opened with, as the
/// fake agent's command carries it; none where it carries none.
fn standing(world: &World, identity: &Identity) -> Result<Option<String>, String> {
    let args = opened(world, identity)?.args;
    let at = args.iter().position(|arg| arg == "--instructions");
    Ok(at.and_then(|at| args.get(at + 1)).cloned())
}

/// The standing prompt of the first start of `code` of the fix `name`,
/// launched as `given` over the launch of a fix of that name.
fn started_with(
    world: &World,
    name: &str,
    given: impl FnOnce(&mut Launch),
) -> Result<Option<String>, String> {
    let mut asked = launch("fix", name, Some("mend it"));
    given(&mut asked);
    launched(&world.engine().launch(&asked))?;
    world.settle(&World::id("fix", name));
    standing(world, &World::identity("fix", name, "code", 1))
}

/// The goals and the intent, as a stage lists them.
fn goals_and_intent() -> Option<Vec<ContextEntry>> {
    Some(vec![
        ContextEntry::Name("goals".into()),
        ContextEntry::Name("intent".into()),
    ])
}

/// A world whose repository's `fix` has one stage, which lists the goals and
/// the intent.
fn listing() -> World {
    let world = World::new();
    lists(&world);
    world
}

fn lists(world: &World) {
    let mut code = stage(
        "code",
        Some(Deliverable::Commits),
        "Mend {{name}}.\n\n{{#words}}{{words}}\n\n{{/words}}{{needs}}",
    );
    code.context = goals_and_intent();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("fix", true, vec![code])]);
}

/// `layers` joined as a standing prompt joins them.
fn joined(layers: &[&str]) -> Option<String> {
    Some(layers.join(LAYERS_APART))
}

/// The repository's kind `pair`, whose stage `first` has the standing
/// instructions `standing` and whose stage `second` has none.
fn pair(standing: &str) -> Kind {
    let mut first = stage(
        "first",
        Some(Deliverable::Commits),
        "begin{{#words}}\n\n{{words}}{{/words}}",
    );
    first.standing = Some(standing.into());
    first.context = goals_and_intent();
    let mut second = stage("second", Some(Deliverable::Commits), "go on");
    second.context = goals_and_intent();
    kind("pair", false, vec![first, second])
}

fn two_places_of_one_intent_start_alike(_: &()) -> Outcome {
    let world = World::new();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![pair("Keep each commit small.")]);
    for (name, brief) in [("one", "the first part"), ("two", "the second part")] {
        let mut asked = launch("pair", name, Some(brief));
        asked.goals = Some(GOALS.into());
        asked.intent = Some("ship".into());
        asked.intent_brief = Some(WORDS.into());
        asked.every_stage.instructions = Some("Be brief.".into());
        launched(&world.engine().launch(&asked))?;
        world.settle(&World::id("pair", name));
    }
    let first = World::identity("pair", "one", "first", 1);
    let one = standing(&world, &first)?;
    ensure_eq!(
        one,
        joined(&[GOALS, WORDS, "Keep each commit small.", "Be brief."]),
        "the layers of the first place's agent"
    );
    let id = World::id("pair", "one");
    let stopped = world.engine().stop(&id, true);
    ensure!(stopped.refusal().is_none(), "the stop: {stopped:?}");
    world.settle(&id);
    let retried = world.engine().retry(
        &id,
        Retry::Stage("first".into()),
        Some("again".into()),
        true,
    );
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    world.settle(&id);
    for identity in [
        World::identity("pair", "two", "first", 1),
        World::identity("pair", "one", "first", 2),
    ] {
        ensure_eq!(standing(&world, &identity)?, one, format!("{identity}'s"));
    }
    let secret = world
        .held(&id)
        .and_then(|held| held.stages[0].start.clone())
        .map(|start| start.secret.0)
        .ok_or("no start")?;
    let one = one.unwrap_or_default();
    for its_own in [
        "pair--one",
        "pair/one",
        "first part",
        id.0.as_str(),
        &secret,
    ] {
        ensure!(!one.contains(its_own), "{its_own} is in it: {one}");
    }
    Ok(())
}

fn the_goals_are_the_launchs_else_the_repositorys(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![pair("Be careful.")]);
    world.kinds.set_file_source(REPOSITORY, "goals", GOALS);
    let begin = |name: &str, goals: Option<&str>| {
        let mut asked = launch("pair", name, Some("do it"));
        asked.goals = goals.map(str::to_string);
        launched(&world.engine().launch(&asked))?;
        world.settle(&World::id("pair", name));
        standing(&world, &World::identity("pair", name, "first", 1))
    };
    ensure_eq!(
        begin("one", Some("Ship this week."))?,
        joined(&["Ship this week.", "Be careful."]),
        "the launch's goals"
    );
    let from_repository = joined(&[GOALS, "Be careful."]);
    ensure_eq!(begin("two", None)?, from_repository, "the repository's");
    ensure_eq!(
        begin("three", Some(" \n"))?,
        from_repository,
        "the goals where the launch's are white space"
    );
    // The place keeps the goals as its launch read them.
    world
        .kinds
        .set_file_source(REPOSITORY, "goals", "Other goals.");
    let id = World::id("pair", "two");
    world.commit("pair/two", &["a.rs"]);
    for _ in 0..3 {
        world.settle(&id);
    }
    ensure_eq!(
        standing(&world, &World::identity("pair", "two", "second", 1))?,
        joined(&[GOALS]),
        "the next stage's, with no standing instructions of its own"
    );
    // Goals that the launch did not find are none for each later stage, and
    // a file of white space alone gives none.
    for (name, at_launch) in [("four", None), ("five", Some(" \n"))] {
        let world = World::new();
        world.kinds.set_kinds(REPOSITORY, vec![pair("Be careful.")]);
        if let Some(text) = at_launch {
            world.kinds.set_file_source(REPOSITORY, "goals", text);
        }
        launched(&world.engine().launch(&launch("pair", name, Some("do it"))))?;
        let id = World::id("pair", name);
        world.settle(&id);
        ensure_eq!(
            standing(&world, &World::identity("pair", name, "first", 1))?,
            Some("Be careful.".to_string()),
            format!("the first stage's of {name}")
        );
        world.kinds.set_file_source(REPOSITORY, "goals", GOALS);
        world.commit(&format!("pair/{name}"), &["a.rs"]);
        for _ in 0..3 {
            world.settle(&id);
        }
        ensure_eq!(
            standing(&world, &World::identity("pair", name, "second", 1))?,
            None,
            format!("the next stage's of {name}")
        );
    }
    Ok(())
}

fn an_intents_words_are_the_launchs_else_the_stores(_: &()) -> Outcome {
    let world = listing();
    world.bind_claims();
    world
        .claim_store
        .hold_intent("ship", Some((STORED, VERSION)), &[]);
    let names = |intent: &'static str| move |asked: &mut Launch| asked.intent = Some(intent.into());
    let given = started_with(&world, "given", |asked| {
        asked.intent = Some("ship".into());
        asked.intent_brief = Some(WORDS.into());
    })?;
    ensure_eq!(given, joined(&[WORDS]), "the launch's words");
    ensure_eq!(
        world.claim_store.log.count("intent"),
        0,
        "the store's reads where the launch gives the words"
    );
    ensure_eq!(
        started_with(&world, "stored", names("ship"))?,
        joined(&[STORED]),
        "the store's words"
    );
    let kept = |name: &str| {
        world
            .held(&World::id("fix", name))
            .and_then(|held| held.place.intent_brief)
    };
    ensure_eq!(
        kept("stored"),
        Some(GivenText {
            from: TextFrom::Claims,
            text: STORED.into(),
            version: Some(VERSION.into()),
        }),
        "the words kept, with the version read"
    );
    // Words that nobody gives leave the layer out, and the launch goes on.
    ensure_eq!(
        started_with(&world, "unknown", names("elsewhere"))?,
        None,
        "an intent that the store does not hold"
    );
    world.claim_store.cannot_read(Some("the store is locked"));
    ensure_eq!(
        started_with(&world, "unread", names("ship"))?,
        None,
        "a store that cannot be read"
    );
    let logged = world.host.logged.calls();
    for (name, why) in [
        ("unknown", "holds no intent"),
        ("unread", "the store is locked"),
    ] {
        ensure!(
            logged
                .iter()
                .any(|line| line.contains(&format!("the launch of {name} ")) && line.contains(why)),
            "flume's log says nothing of {name}: {logged:?}"
        );
    }
    let unbound = listing();
    ensure_eq!(
        started_with(&unbound, "unbound", names("ship"))?,
        None,
        "a repository that binds no store"
    );
    Ok(())
}

fn an_offered_launch_reads_its_intents_words_when_taken(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    lists(&world);
    world.bind_claims();
    world
        .claim_store
        .hold_intent("ship", Some((STORED, VERSION)), &[]);
    let mut offer = Offer::new("launch-a", 1, world.host.now() + 1800);
    offer.intent = Some("ship".into());
    // The decision alone, its take not settled.
    let store = world.offers_drive();
    store.hold_settling();
    world.bring_offer(&offer);
    world.decide_offers()?;
    ensure_eq!(world.takes().len(), 1, "the takes");
    ensure_eq!(
        world.claim_store.log.count("intent"),
        0,
        "the intents that the decision read"
    );
    store.settle();
    world.decide_offers()?;
    let id = World::id("fix", "store-drives");
    world.settle(&id);
    ensure_eq!(
        world.claim_store.log.of("intent"),
        vec![format!("intent ship {OFFERED_DRIVE}")],
        "the intents that the launch read"
    );
    ensure_eq!(
        standing(&world, &World::identity("fix", "store-drives", "code", 1))?,
        joined(&[STORED]),
        "the taken place's agent"
    );
    // A second place from an offer, of an intent with nothing said of it.
    let mut other = Offer::new("launch-b", 1, world.host.now() + 1800);
    other.name = "other".into();
    launched_from(&world, &other)?;
    ensure_eq!(
        standing(&world, &World::identity("fix", "other", "code", 1))?,
        None,
        "the agent of an offer that names no intent"
    );
    Ok(())
}

/// The launch `asked` refused with each of `named` in its words, and no
/// place, branch or record made for it.
fn refused_naming(world: &World, asked: &Launch, named: &[&str]) -> Outcome {
    let made = world.place.log.count("make");
    let reason = refused(&world.engine().launch(asked))?;
    ensure!(
        named.iter().all(|named| reason.contains(named)),
        "the refusal: {reason}"
    );
    ensure_eq!(world.place.log.count("make"), made, "the places made");
    ensure!(
        world.held(&World::id(&asked.kind, &asked.name)).is_none(),
        "a record written for {}",
        asked.name
    );
    ensure!(
        world
            .git
            .branch_head(REPOSITORY, &format!("{}/{}", asked.kind, asked.name))
            .is_none(),
        "a branch made for {}",
        asked.name
    );
    Ok(())
}

fn a_launch_whose_words_cannot_stand_is_refused(_: &()) -> Outcome {
    let world = listing();
    let nameless = Launch {
        intent_brief: Some(WORDS.into()),
        ..launch("fix", "one", Some("mend it"))
    };
    refused_naming(&world, &nameless, &["one", "names no intent"])?;
    started_with(&world, "live", |_| {})?;
    let secret = world
        .held(&World::id("fix", "live"))
        .and_then(|held| held.stages[0].start.clone())
        .map(|start| start.secret.0)
        .ok_or("no live start")?;
    let telling = Launch {
        goals: Some(format!("Use {secret}.")),
        ..launch("fix", "two", Some("mend it"))
    };
    refused_naming(&world, &telling, &["the goals of two"])?;
    let telling = Launch {
        intent: Some("ship".into()),
        intent_brief: Some(format!("Use {secret}.")),
        ..launch("fix", "three", Some("mend it"))
    };
    refused_naming(&world, &telling, &["the intent's words of three"])?;
    // White space alone is no words, so no name is missing.
    let blank = started_with(&world, "blank", |asked| {
        asked.intent_brief = Some("\n ".into());
    })?;
    ensure_eq!(blank, None, "the standing prompt of a blank intent");
    Ok(())
}

/// A statechart of one stage, which passes or is over.
const CHARTED: &str = r#"[kinds.charted]
title = "Work"

[kinds.charted.regions.main]
initial = "work"

[kinds.charted.regions.main.states.work]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "passed" }]

[kinds.charted.regions.main.states.passed]
final = true
"#;

fn standing_instructions_that_ask_for_a_part_refuse_the_launch(_: &()) -> Outcome {
    let world = World::new();
    let asking = "Stay on {{branch}}.";
    let mut work = chart_stage(listed(1), Deliverable::Commits, "Work.");
    work.standing = Some(asking.into());
    world.kinds.set_kinds(
        REPOSITORY,
        vec![
            pair(asking),
            chart_kind("charted", CHARTED, vec![("main.work", work.clone())]),
        ],
    );
    for (kind, stage) in [("pair", "first"), ("charted", "main.work")] {
        let asked = launch(kind, "one", Some("do it"));
        refused_naming(&world, &asked, &[kind, stage, "branch"])?;
    }
    // What is no part of flume's stands as written.
    work.standing = Some("Use {{other}}.".into());
    world.kinds.set_kinds(
        REPOSITORY,
        vec![
            pair("Use {{other}}."),
            chart_kind("charted", CHARTED, vec![("main.work", work)]),
        ],
    );
    for (kind, stage) in [("pair", "first"), ("charted", "main.work#1/1")] {
        launched(&world.engine().launch(&launch(kind, "two", Some("do it"))))?;
        world.settle(&World::id(kind, "two"));
        ensure_eq!(
            standing(&world, &World::identity(kind, "two", stage, 1))?,
            Some("Use {{other}}.".to_string()),
            format!("the standing prompt of {kind}'s agent")
        );
    }
    Ok(())
}

fn a_program_with_no_way_gets_it_first_in_its_prompt(_: &()) -> Outcome {
    let world = listing();
    let other = Arc::new(FakeAgent::new(world.terminal.clone()));
    other.pass_no_instructions();
    world.resolver.bind_agent("other", other);
    let mut asked = launch("fix", "one", Some("mend it"));
    asked.goals = Some(GOALS.into());
    asked.every_stage.program = Some("other".into());
    launched(&world.engine().launch(&asked))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    let start = World::identity("fix", "one", "code", 1);
    ensure_eq!(standing(&world, &start)?, None, "its command's");
    let prompt = world.prompt(&id, &start).ok_or("no prompt")?;
    let head = format!("{GOALS}{LAYERS_APART}");
    let rest = prompt
        .strip_prefix(&head)
        .ok_or_else(|| format!("the prompt begins otherwise: {prompt}"))?;
    ensure!(
        rest.contains("Mend one.") && !rest.contains(GOALS),
        "the stage's prompt after it: {rest}"
    );
    match world.engine().prompt(&id, "code") {
        Answer::Prompt { text, standing, .. } => ensure!(
            text.starts_with(&head) && standing.is_none(),
            "flume prompt's: {standing:?}, {text}"
        ),
        other => return Err(format!("the prompt answered {other:?}")),
    }
    Ok(())
}

fn an_agent_asks_for_its_intent_again(_: &()) -> Outcome {
    let world = listing();
    world.bind_claims();
    // The store gives the claims accepted under an intent alone: the
    // claim store's scenarios hold one proposed under it left out.
    world
        .claim_store
        .hold_intent("ship", Some((STORED, VERSION)), &["a-page-is-quick@1"]);
    started_with(&world, "one", |asked| {
        asked.intent = Some("ship".into());
        asked.intent_brief = Some(WORDS.into());
    })?;
    let given = GivenText {
        from: TextFrom::Launch,
        text: WORDS.into(),
        version: None,
    };
    let answered = |world: &World, name: &str| world.engine().intent(&World::id("fix", name));
    ensure_eq!(
        answered(&world, "one"),
        Answer::Intent {
            place: World::id("fix", "one"),
            name: "ship".into(),
            words: Some(given.clone()),
            claims: vec!["a-page-is-quick@1".into()],
            claims_unread: None,
        },
        "the intent asked again"
    );
    // A place that keeps no words is given the store's.
    world.claim_store.cannot_read(Some("the store is locked"));
    started_with(&world, "later", |asked| asked.intent = Some("ship".into()))?;
    match answered(&world, "later") {
        Answer::Intent {
            words: None,
            claims_unread: Some(why),
            ..
        } => ensure!(why.contains("the store is locked"), "why: {why}"),
        other => return Err(format!("with the store locked: {other:?}")),
    }
    world.claim_store.cannot_read(None);
    match answered(&world, "later") {
        Answer::Intent {
            words: Some(words), ..
        } => ensure_eq!(
            (words.from, words.text.as_str(), words.version.as_deref()),
            (TextFrom::Claims, STORED, Some(VERSION)),
            "the store's words now"
        ),
        other => return Err(format!("with the store read: {other:?}")),
    }
    let unbound = listing();
    started_with(&unbound, "one", |asked| {
        asked.intent = Some("ship".into());
        asked.intent_brief = Some(WORDS.into());
    })?;
    match answered(&unbound, "one") {
        Answer::Intent {
            words,
            claims,
            claims_unread: Some(why),
            ..
        } => ensure!(
            words == Some(given) && claims.is_empty() && why.contains("binds no claims store"),
            "with no store: {words:?} {claims:?} {why}"
        ),
        other => return Err(format!("with no store: {other:?}")),
    }
    started_with(&unbound, "none", |_| {})?;
    let reason = refused(&answered(&unbound, "none"))?;
    ensure!(reason.contains("no named intent"), "the refusal: {reason}");
    Ok(())
}

fn the_prompt_names_flume_intent(_: &()) -> Outcome {
    let world = listing();
    started_with(&world, "one", |asked| {
        asked.intent = Some("ship".into());
        asked.intent_brief = Some(WORDS.into());
    })?;
    started_with(&world, "two", |asked| asked.intent = Some("ship".into()))?;
    let prompt = |name: &str| {
        let identity = World::identity("fix", name, "code", 1);
        world
            .prompt(&World::id("fix", name), &identity)
            .ok_or_else(|| format!("no prompt of {name}"))
            .map(|prompt| (identity, prompt))
    };
    let (identity, one) = prompt("one")?;
    let way = flume_core::way_to_stop_short(world.agent.as_ref(), &identity);
    ensure!(
        one.contains(&format!("{INTENT_AGAIN}\n\n{way}")) && one.matches(INTENT_AGAIN).count() == 1,
        "the prompt with an intent's words: {one}"
    );
    let (_, two) = prompt("two")?;
    ensure!(!two.contains("flume intent"), "the prompt with none: {two}");
    Ok(())
}

/// The region `main` of `kind`, its four stages one after another.
const FOUR: &str = r#"[kinds.four]
title = "Work"

[kinds.four.regions.main]
initial = "all"

[kinds.four.regions.main.states.all]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "no-goals" }]

[kinds.four.regions.main.states.no-goals]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "no-intent" }]

[kinds.four.regions.main.states.no-intent]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "neither" }]

[kinds.four.regions.main.states.neither]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "passed" }]

[kinds.four.regions.main.states.passed]
final = true
"#;

fn a_stage_may_leave_out_the_goals_and_the_intent(_: &()) -> Outcome {
    let world = World::new();
    let stages = [
        ("all", false, false, joined(&[GOALS, WORDS])),
        ("no-goals", true, false, joined(&[WORDS])),
        ("no-intent", false, true, joined(&[GOALS])),
        ("neither", true, true, None),
    ];
    let paths = [
        "main.all",
        "main.no-goals",
        "main.no-intent",
        "main.neither",
    ];
    let declared = paths
        .into_iter()
        .zip(&stages)
        .map(|(path, (_, without_goals, without_intent, _))| {
            let left_out = [(*without_goals, "goals"), (*without_intent, "intent")];
            let mut stage = chart_stage(listed(1), Deliverable::Commits, "Work.");
            stage.context = Some(
                left_out
                    .into_iter()
                    .filter(|(without, _)| !without)
                    .map(|(_, name)| ContextEntry::Name(name.into()))
                    .collect(),
            );
            (path, stage)
        })
        .collect();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![chart_kind("four", FOUR, declared)]);
    let mut asked = launch("four", "one", Some("do it"));
    asked.goals = Some(GOALS.into());
    asked.intent = Some("ship".into());
    asked.intent_brief = Some(WORDS.into());
    launched(&world.engine().launch(&asked))?;
    let id = World::id("four", "one");
    for (path, (name, _, without_intent, due)) in paths.into_iter().zip(stages) {
        let session = format!("{path}#1/1");
        let identity = World::identity("four", "one", &session, 1);
        for _ in 0..6 {
            if world.prompt(&id, &identity).is_some() {
                break;
            }
            world.settle(&id);
        }
        ensure_eq!(standing(&world, &identity)?, due, format!("{name}'s"));
        let prompt = world.prompt(&id, &identity).ok_or("no prompt")?;
        ensure_eq!(
            prompt.contains(INTENT_AGAIN),
            !without_intent,
            format!("whether {name}'s prompt names flume intent")
        );
        match world.engine().prompt(&id, &session) {
            Answer::Prompt { standing, .. } => {
                ensure_eq!(standing, due, format!("flume prompt's of {name}"));
            }
            other => return Err(format!("the prompt answered {other:?}")),
        }
        world.commit("four/one", &[&format!("{name}.rs")]);
        world.settle(&id);
    }
    Ok(())
}

fn flume_prompt_gives_both(_: &()) -> Outcome {
    let world = listing();
    let asked = |name: &str| match world.engine().prompt(&World::id("fix", name), "code") {
        Answer::Prompt { text, standing, .. } => Ok((text, standing)),
        other => Err(format!("the prompt answered {other:?}")),
    };
    let one = started_with(&world, "one", |asked| asked.goals = Some(GOALS.into()))?;
    let (text, given) = asked("one")?;
    ensure_eq!(given, one, "the standing prompt, as the agent got it");
    ensure_eq!(given, joined(&[GOALS]), "the standing prompt");
    ensure!(!text.contains(GOALS), "the prompt holds the goals: {text}");
    started_with(&world, "two", |_| {})?;
    ensure_eq!(asked("two")?.1, None, "with no layer");
    Ok(())
}

fn status_names_each_source(_: &()) -> Outcome {
    let world = listing();
    world.kinds.set_file_source(REPOSITORY, "goals", GOALS);
    started_with(&world, "one", |asked| {
        asked.intent = Some("ship".into());
        asked.intent_brief = Some(WORDS.into());
    })?;
    let status = world.status(&World::id("fix", "one"))?;
    let of = |from, text: &str| {
        Some(TextStatus {
            from,
            digest: materials::fingerprint(text),
            version: None,
        })
    };
    ensure_eq!(
        (status.goals, status.intent_brief),
        (of(TextFrom::Repository, GOALS), of(TextFrom::Launch, WORDS)),
        "the sources"
    );
    let bare = listing();
    started_with(&bare, "two", |asked| asked.intent = Some("ship".into()))?;
    let status = bare.status(&World::id("fix", "two"))?;
    ensure_eq!(
        (status.goals, status.intent_brief),
        (None, None),
        "the sources where nobody gives either"
    );
    Ok(())
}

fn a_fix_carries_its_base_places_goals_and_intent(_: &()) -> Outcome {
    // The base place's own goals and words, and the version of words that
    // the store gave.
    let mut mending = mend();
    mending.stages[0].prompt = "Mend it.".into();
    mending.stages[0].context = goals_and_intent();
    let fixed = |given: &dyn Fn(&World, &mut Launch)| -> Result<World, String> {
        let world = World::new();
        world.terminal.add_session("ops", AgentState::Waiting);
        world.kinds.set_kinds(
            REPOSITORY,
            vec![train_naming("mend", None), mending.clone()],
        );
        let mut asked = launch("train", "spring", None);
        asked.recipients = vec!["ops".into()];
        given(&world, &mut asked);
        launched(&world.engine().launch(&asked))?;
        world.commit("train/spring", &["b.rs"]);
        // What the default branch names once the base place stands.
        world
            .kinds
            .set_file_source(REPOSITORY, "goals", "The newest goals.");
        forecast_conflict(&world, &[])?;
        world.engine().settle(None);
        world.settle(&mend_fix(1));
        Ok(world)
    };
    let code = World::identity("mend", "spring-1", "code", 1);
    let own = fixed(&|_, asked| {
        asked.goals = Some(GOALS.into());
        asked.intent = Some("ship".into());
        asked.intent_brief = Some(WORDS.into());
    })?;
    ensure_eq!(
        standing(&own, &code)?,
        joined(&[GOALS, WORDS]),
        "the fix of a base place with goals and words of its launch's"
    );
    let of_repository = fixed(&|world, asked| {
        world.kinds.set_file_source(REPOSITORY, "goals", GOALS);
        world.bind_claims();
        world
            .claim_store
            .hold_intent("ship", Some((STORED, VERSION)), &[]);
        asked.intent = Some("ship".into());
    })?;
    ensure_eq!(
        standing(&of_repository, &code)?,
        joined(&["The newest goals.", STORED]),
        "the fix of a base place whose goals are the repository's"
    );
    let kept = |id: &PlaceId| {
        of_repository
            .held(id)
            .and_then(|held| held.place.intent_brief)
    };
    ensure_eq!(
        kept(&mend_fix(1)),
        kept(&World::id("train", "spring")),
        "the words' source and version, as the base place keeps them"
    );
    Ok(())
}
