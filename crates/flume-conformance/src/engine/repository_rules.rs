//! Every rule of a repository, in the standing prompt of each stage whose
//! kind asks for them: which stages get them, how whole, and what a stage
//! does while they cannot be read
//! (a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository).

use super::account_pools::{fill_first_at_homes, home, stops_at_limit};
use super::agent_settings::{drive_variables, for_every_stage, opened};
use super::standing_roles::{an_end_for_ops, declares, ops_id, ops_run};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, Retry, RoomWanted};
use flume_fakes::FakeAgent;
use flume_seams::*;
use std::collections::BTreeMap;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "repository rules: only a stage that asks gets them",
            cites: &["28"],
            run: only_a_stage_that_asks,
        },
        Scenario {
            name: "repository rules: a simple kind's stage asks",
            cites: &["28"],
            run: a_simple_kinds_stage,
        },
        Scenario {
            name: "repository rules: the text stands whole ahead of the instructions",
            cites: &["28"],
            run: the_text_whole,
        },
        Scenario {
            name: "repository rules: two places start alike",
            cites: &["28"],
            run: two_places_alike,
        },
        Scenario {
            name: "repository rules: a program with no standing prompt",
            cites: &["28"],
            run: a_program_with_no_standing_prompt,
        },
        Scenario {
            name: "repository rules: each start takes the newest",
            cites: &["28"],
            run: each_start_takes_the_newest,
        },
        Scenario {
            name: "repository rules: a resume takes the newest",
            cites: &["28"],
            run: a_resume_takes_the_newest,
        },
        Scenario {
            name: "repository rules: the command runs in the place",
            cites: &["28"],
            run: the_command_runs_in_the_place,
        },
        Scenario {
            name: "repository rules: a stage waits while they cannot be read",
            cites: &["28"],
            run: a_stage_waits,
        },
        Scenario {
            name: "repository rules: an empty text is no rules",
            cites: &["28"],
            run: an_empty_text,
        },
        Scenario {
            name: "repository rules: a slow read holds up no other start",
            cites: &["28"],
            run: a_slow_read,
        },
        Scenario {
            name: "repository rules: the stage starts once they are read",
            cites: &["28"],
            run: the_stage_starts_once_they_are_read,
        },
        Scenario {
            name: "repository rules: a restart reads them again",
            cites: &["28"],
            run: a_restart_reads_them_again,
        },
        Scenario {
            name: "repository rules: a repository with no command",
            cites: &["28"],
            run: a_repository_with_no_command,
        },
        Scenario {
            name: "repository rules: the prompt speaks of subagents",
            cites: &["28"],
            run: the_prompt_speaks_of_subagents,
        },
        Scenario {
            name: "repository rules: unread rules come before room",
            cites: &["28"],
            run: unread_rules_before_room,
        },
        Scenario {
            name: "repository rules: status gives what a start was given",
            cites: &["56"],
            run: status_gives_what_a_start_was_given,
        },
        Scenario {
            name: "repository rules: flume prompt shows them",
            cites: &["28"],
            run: flume_prompt_shows_them,
        },
    ]
}

/// The text that the command prints: several lines, a part that a prompt
/// fills, and a last line break.
const RULES: &str = "# Every rule\n\nKeep `{{brief}}` and `{{words}}` as written.\n\ttabbed \n";

/// What stands between two layers of a standing prompt.
const APART: &str = "\n\n---\n\n";

/// The word that the command ends with, by which the fake place answers it.
const COMMAND: &str = "print-all";

/// The kind `name`, landing nothing, whose one stage `code` delivers commits
/// and asks for its repository's rules where `asks`.
fn coding(name: &str, asks: bool) -> Kind {
    let code = Stage {
        repository_rules: asks,
        ..stage(
            "code",
            Some(Deliverable::Commits),
            "Do {{name}}.\n\n{{brief}}\n\n{{#words}}{{words}}\n\n{{/words}}{{needs}}",
        )
    };
    kind(name, false, vec![code])
}

/// A world whose repository prints its rules by `rules print-all`, and whose
/// kind `plan` asks for them and `fix` does not.
fn ruled() -> World {
    let world = World::new();
    world
        .kinds
        .set_rules_command(REPOSITORY, &["rules", COMMAND]);
    world.place.set_answer(COMMAND, RULES);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![coding("plan", true), coding("fix", false)]);
    world
}

/// The place `<kind>--<name>` launched with the brief `x`, and its id.
fn begins(world: &World, kind: &str, name: &str) -> Result<PlaceId, String> {
    launched(&world.engine.launch(&launch(kind, name, Some("x"))))?;
    Ok(World::id(kind, name))
}

/// The standing prompt that the agent under `identity` was opened with.
fn standing(world: &World, identity: &Identity) -> Result<Option<String>, String> {
    let args = opened(world, identity)?.args;
    let mut args = args.into_iter().skip_while(|arg| arg != "--instructions");
    Ok(args.nth(1))
}

/// Start `n` of the code of the place `<kind>--<name>`.
fn code(kind: &str, name: &str, n: u32) -> Identity {
    World::identity(kind, name, "code", n)
}

/// The prompt that the agent under `identity` was opened with.
fn prompt_of(world: &World, id: &PlaceId, identity: &Identity) -> Result<String, String> {
    world
        .prompt(id, identity)
        .ok_or_else(|| format!("{identity} was not started"))
}

/// How many commands of the repository ran.
fn commands(world: &World) -> usize {
    world.place.log.count("answer")
}

/// The place `id`'s agent commits what its stage delivers, and the place
/// settles until its next stage starts.
fn delivers(world: &World, id: &PlaceId, branch: &str, path: &str) {
    world.settle(id);
    world.commit(branch, &[path]);
    world.settle(id);
    world.settle(id);
}

/// repository-rules' "A stage that asks and one that does not".
fn only_a_stage_that_asks(_: &()) -> Outcome {
    const THREE: &str = r#"[kinds.plan]
title = "Plan"
lands = false

[kinds.plan.regions.main]
initial = "first"

[kinds.plan.regions.main.states.first]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "middle" }]

[kinds.plan.regions.main.states.middle]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "last" }]

[kinds.plan.regions.main.states.last]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "done" }]

[kinds.plan.regions.main.states.done]
final = true
"#;
    let world = ruled();
    let commits = |repository_rules, prompt| ChartStage {
        repository_rules,
        ..chart_stage(listed(1), Deliverable::Commits, prompt)
    };
    let stages = vec![
        ("main.first", commits(true, "Plan it.\n\n{{brief}}")),
        ("main.middle", commits(false, "Do what the tasks say.")),
        ("main.last", commits(true, "Judge the work.")),
    ];
    world
        .kinds
        .set_kinds(REPOSITORY, vec![chart_kind("plan", THREE, stages)]);
    let id = begins(&world, "plan", "one")?;
    ensure_eq!(commands(&world), 1, "the commands for the first");
    world.place.fail_answer(COMMAND, "the store is gone");
    delivers(&world, &id, "plan/one", "plan.md");
    let started = || -> Vec<Identity> {
        let stages = world.held(&id).map(|held| held.stages).unwrap_or_default();
        let starts = stages.into_iter().filter_map(|stage| stage.start);
        starts.map(|start| start.identity).collect()
    };
    ensure_eq!(
        started().len(),
        2,
        "the stages started with the command failing"
    );
    ensure_eq!(commands(&world), 1, "the commands once the middle started");
    world.place.set_answer(COMMAND, RULES);
    delivers(&world, &id, "plan/one", "work.rs");
    let started = started();
    ensure_eq!(started.len(), 3, "the stages started");
    let given = started
        .iter()
        .map(|identity| standing(&world, identity))
        .collect::<Result<Vec<_>, _>>()?;
    let rules = Some(RULES.to_string());
    ensure_eq!(
        given,
        vec![rules.clone(), None, rules],
        "each standing prompt"
    );
    ensure!(
        !prompt_of(&world, &id, &started[1])?.contains("rule"),
        "the middle's prompt has a word on rules"
    );
    ensure_eq!(
        commands(&world),
        2,
        "the commands of the first and the last"
    );
    Ok(())
}

/// repository-rules' "A simple kind's stage".
fn a_simple_kinds_stage(_: &()) -> Outcome {
    let world = ruled();
    begins(&world, "plan", "one")?;
    let given = standing(&world, &code("plan", "one", 1))?;
    ensure_eq!(given, Some(RULES.to_string()), "the standing prompt");
    begins(&world, "fix", "two")?;
    let given = standing(&world, &code("fix", "two", 1))?;
    ensure_eq!(given, None, "the standing prompt of one that does not ask");
    ensure_eq!(commands(&world), 1, "the commands run");
    Ok(())
}

/// Settings that give the instructions `words`.
fn instructions(words: &str) -> Settings {
    Settings {
        instructions: Some(words.into()),
        ..Settings::default()
    }
}

/// repository-rules' "The text and the instructions".
fn the_text_whole(_: &()) -> Outcome {
    let world = ruled();
    const LINE: &str = "A longword stands in `{{brief}}`.\n";
    let lines = 200_000 / LINE.len();
    let text = "#".repeat(200_000 - lines * LINE.len()) + &LINE.repeat(lines);
    ensure_eq!(text.chars().count(), 200_000, "the characters printed");
    world.place.set_answer(COMMAND, &text);
    let asked = Launch {
        every_stage: instructions("be brief"),
        ..launch("plan", "one", Some("x"))
    };
    launched(&world.engine.launch(&asked))?;
    let identity = code("plan", "one", 1);
    ensure!(
        standing(&world, &identity)? == Some(format!("{text}{APART}be brief")),
        "the standing prompt is not the text, the separator and the instructions"
    );
    let prompt = prompt_of(&world, &World::id("plan", "one"), &identity)?;
    ensure!(
        !prompt.contains("longword"),
        "the prompt holds a word of the text: {prompt}"
    );
    Ok(())
}

/// repository-rules' "Two places alike".
fn two_places_alike(_: &()) -> Outcome {
    let world = ruled();
    for (name, brief) in [("one", "mend the parser"), ("two", "write the page")] {
        launched(&world.engine.launch(&launch("plan", name, Some(brief))))?;
    }
    let first = standing(&world, &code("plan", "one", 1))?.ok_or("no standing prompt")?;
    let second = standing(&world, &code("plan", "two", 1))?.ok_or("no standing prompt")?;
    ensure_eq!(first, second, "the two standing prompts");
    for of in ["one", "two"] {
        let id = World::id("plan", of);
        for named in [format!("plan--{of}"), format!("plan/{of}"), id.to_string()] {
            ensure!(!first.contains(&named), "the standing prompt holds {named}");
        }
    }
    Ok(())
}

/// repository-rules' "Such a program".
fn a_program_with_no_standing_prompt(_: &()) -> Outcome {
    let world = ruled();
    world.agent.pass_no_instructions();
    world.kinds.set_kinds(REPOSITORY, vec![coding("fix", true)]);
    fill_first_at_homes(&world);
    let session = "s-1".to_string();
    world
        .agent
        .carry_to(&home("work-2"), Carry::Yes { session });
    let id = begins(&world, "fix", "one")?;
    let first = code("fix", "one", 1);
    ensure_eq!(standing(&world, &first)?, None, "a standing prompt passed");
    let prompt = prompt_of(&world, &id, &first)?;
    ensure!(
        prompt.starts_with(&format!("{RULES}{APART}Do one.")),
        "the first prompt: {prompt}"
    );
    world.settle(&id);
    stops_at_limit(&world, "one", 1, Some(world.host.now() + 3600));
    world.place.fail_answer(COMMAND, "the store is gone");
    world.settle(&id);
    let held = world.held(&id).ok_or("no held state")?;
    let start = held.stages[0].start.as_ref().ok_or("no start")?;
    ensure_eq!(
        (start.n, start.start_record.session.as_deref()),
        (2, Some("s-1")),
        "the start that carries the conversation"
    );
    ensure!(
        !start.prompt.text.contains("Every rule") && !start.prompt.text.contains(APART),
        "its prompt holds the rules: {}",
        start.prompt.text
    );
    ensure_eq!(
        standing(&world, &start.identity)?,
        None,
        "its standing prompt"
    );
    ensure_eq!(
        rules_given(&world, &id)?,
        given("those that its conversation began with"),
        "what the start that carries the conversation was given"
    );
    ensure_eq!(commands(&world), 1, "the commands run");
    Ok(())
}

/// The stopped agent of start `n` of the plan `name`'s code retried with
/// `words`, and the place settled.
fn retried(world: &World, name: &str, n: u32, words: Option<&str>) -> Outcome {
    let id = World::id("plan", name);
    world
        .terminal
        .set_state(&code("plan", name, n), AgentState::Stopped);
    let words = words.map(str::to_string);
    let answer = world.engine().retry(&id, Retry::Current, words, true);
    if let Some(reason) = answer.refusal() {
        return Err(format!("the retry was refused: {reason}"));
    }
    world.settle(&id);
    Ok(())
}

/// repository-rules' "A retry gets the newest".
fn each_start_takes_the_newest(_: &()) -> Outcome {
    let world = ruled();
    begins(&world, "plan", "one")?;
    world.place.set_answer(COMMAND, "Another text.\n");
    retried(&world, "one", 1, None)?;
    ensure_eq!(
        (
            standing(&world, &code("plan", "one", 1))?,
            standing(&world, &code("plan", "one", 2))?
        ),
        (Some(RULES.to_string()), Some("Another text.\n".to_string())),
        "the standing prompts of the two starts"
    );
    ensure_eq!(commands(&world), 2, "the commands run");
    Ok(())
}

/// repository-rules' "A conversation that goes on".
fn a_resume_takes_the_newest(_: &()) -> Outcome {
    let world = ruled();
    let mut research = research_that_hibernates();
    research.stages[0].repository_rules = true;
    world.kinds.set_kinds(REPOSITORY, vec![research]);
    let talk = World::identity("research", "one", "talk", 1);
    world.agent.set_session(&talk, "s-1");
    let session = "s-1".to_string();
    world
        .agent
        .carry_to(FakeAgent::LOGIN, Carry::Yes { session });
    let id = begins(&world, "research", "one")?;
    world.settle(&id);
    ensure_eq!(
        standing(&world, &talk)?,
        Some(RULES.to_string()),
        "the first standing prompt"
    );
    for (act, answer) in [
        ("hibernate", world.engine().hibernate(&id, false)),
        ("resume", {
            world.place.set_answer(COMMAND, "Another text.\n");
            world.engine().resume(&id)
        }),
    ] {
        if let Some(reason) = answer.refusal() {
            return Err(format!("the {act} was refused: {reason}"));
        }
    }
    world.settle(&id);
    let resumed = Identity { resume: 1, ..talk };
    ensure_eq!(
        standing(&world, &resumed)?,
        Some("Another text.\n".to_string()),
        "the resumed agent's standing prompt"
    );
    ensure_eq!(commands(&world), 2, "the commands run");
    Ok(())
}

/// repository-rules' "Where and with what it runs".
fn the_command_runs_in_the_place(_: &()) -> Outcome {
    let world = ruled();
    world.host.set_attached_drives(&["drv-a"]);
    world.drives.open("drv-a");
    fill_first_at_homes(&world);
    world.host.set_every_agent(drive_variables(&["BOOM_DRIVE"]));
    let asked = Launch {
        drive: Some("drv-a".into()),
        ..launch("plan", "one", Some("x"))
    };
    launched(&world.engine.launch(&asked))?;
    let command = opened(&world, &code("plan", "one", 1))?;
    ensure!(
        command.env.contains_key(FakeAgent::HOME),
        "the account gives its agent no variable"
    );
    let id = World::id("plan", "one");
    ensure_eq!(
        world.place.log.of("answer"),
        vec![format!("answer {id} rules print-all")],
        "where the command ran"
    );
    ensure_eq!(
        world.place.answer_envs(),
        vec![BTreeMap::from([(
            "BOOM_DRIVE".to_string(),
            "drv-a".to_string()
        )])],
        "the variables that the command got"
    );

    let world = World::new();
    world
        .kinds
        .set_rules_command(REPOSITORY, &["rules", COMMAND]);
    world.place.set_answer(COMMAND, RULES);
    world.blueprints();
    let mut asking = desk();
    asking.stages[0].repository_rules = true;
    declares(&world, vec![asking], ops_run());
    an_end_for_ops(&world, "one")?;
    let role = ops_id();
    ensure_eq!(
        world.place.log.of("answer"),
        vec![format!("answer {role}/repository rules print-all")],
        "where the command ran for the standing role"
    );
    let talk = World::identity("desk", "east-ops", "talk", 1);
    ensure_eq!(
        standing(&world, &talk)?,
        Some(RULES.to_string()),
        "the role's standing prompt"
    );
    Ok(())
}

/// repository-rules' "A slow command holds up nothing".
fn a_slow_read(_: &()) -> Outcome {
    let world = ruled();
    world.host.set_bound(Some(2));
    let gate = world.place.hold_answers();
    let agents = || world.terminal.log.count("open");
    let pause = || std::thread::sleep(std::time::Duration::from_millis(5));
    let (fix, during, plan) = std::thread::scope(|scope| {
        let plan = scope.spawn(|| begins(&world, "plan", "one"));
        while gate.waiting() == 0 && !plan.is_finished() {
            pause();
        }
        let fix = scope.spawn(|| begins(&world, "fix", "two"));
        // A launch that the read held would never end before the gate.
        let mut turns = 0;
        while !fix.is_finished() && turns < 2000 {
            pause();
            turns += 1;
        }
        let during = (gate.waiting(), agents(), fix.is_finished());
        gate.open();
        (fix.join(), during, plan.join())
    });
    ensure_eq!(
        during,
        (1, 1, true),
        "the reads, the agents and the fix's launch while the command ran"
    );
    fix.map_err(|_| "the fix's launch panicked")??;
    plan.map_err(|_| "the plan's launch panicked")??;
    ensure_eq!(agents(), 2, "the agents once the command answered");
    let given = standing(&world, &code("plan", "one", 1))?;
    ensure_eq!(given.as_deref(), Some(RULES), "the standing prompt");
    Ok(())
}

/// repository-rules' "No command".
fn a_repository_with_no_command(_: &()) -> Outcome {
    let world = World::new();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![coding("plan", true)]);
    world.host.set_settings(
        Some(REPOSITORY),
        "plan",
        for_every_stage(instructions("be brief")),
    );
    let id = begins(&world, "plan", "one")?;
    let identity = code("plan", "one", 1);
    ensure_eq!(
        standing(&world, &identity)?,
        Some("be brief".to_string()),
        "the standing prompt"
    );
    let prompt = prompt_of(&world, &id, &identity)?;
    ensure!(
        !prompt.contains("rule"),
        "the prompt has a word on rules: {prompt}"
    );
    ensure_eq!(commands(&world), 0, "the commands run");
    Ok(())
}

/// What the command says where the drive has no store.
const NO_STORE: &str = "no store for the drive";

/// The queue's reason that the stage `code` of the place `<kind>--<name>`,
/// which holds no start, waits for room.
fn waits_on(world: &World, kind: &str, name: &str) -> Result<RoomWanted, String> {
    let id = World::id(kind, name);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::WaitingForRoom),
        format!("{id}'s code")
    );
    match world.engine().status(None) {
        Answer::Status { host, .. } => host
            .queue
            .into_iter()
            .find(|queued| queued.place == id)
            .map(|queued| queued.wants)
            .ok_or_else(|| format!("the queue does not hold {id}")),
        other => Err(format!("status answered {other:?}")),
    }
}

/// The rules of the repository, unread for `why`.
fn unread(why: &str) -> RoomWanted {
    RoomWanted::Rules { why: why.into() }
}

/// repository-rules' "A command that fails".
fn a_stage_waits(_: &()) -> Outcome {
    let world = ruled();
    world.host.set_bound(Some(1));
    fill_first_at_homes(&world);
    world.place.fail_answer(COMMAND, NO_STORE);
    let id = begins(&world, "plan", "one")?;
    ensure_eq!(
        waits_on(&world, "plan", "one")?,
        unread(NO_STORE),
        "what holds it"
    );
    let held = world.held(&id).ok_or("no held state")?;
    ensure!(
        held.stages[0].start.is_none(),
        "the stage that waits holds a start"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "the agents opened");
    let fix = begins(&world, "fix", "two")?;
    prompt_of(&world, &fix, &code("fix", "two", 1))?;
    ensure_eq!(world.queue_running(), 1, "the agents once the fix started");
    ensure_eq!(
        waits_on(&world, "plan", "one")?,
        unread(NO_STORE),
        "what holds it after"
    );
    Ok(())
}

/// repository-rules' "An empty text".
fn an_empty_text(_: &()) -> Outcome {
    let world = ruled();
    world.place.set_answer(COMMAND, " \n\t\n");
    begins(&world, "plan", "one")?;
    ensure_eq!(
        waits_on(&world, "plan", "one")?,
        unread("the command printed nothing"),
        "what holds it"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "the agents opened");
    Ok(())
}

/// repository-rules' "The command answers again".
fn the_stage_starts_once_they_are_read(_: &()) -> Outcome {
    let world = ruled();
    let id = begins(&world, "plan", "one")?;
    world.place.fail_answer(COMMAND, NO_STORE);
    retried(&world, "one", 1, Some("mind the tabs"))?;
    ensure_eq!(
        waits_on(&world, "plan", "one")?,
        unread(NO_STORE),
        "what holds it"
    );
    ensure_eq!(commands(&world), 2, "the commands of the two starts");
    world.host.advance(30);
    world.engine().settle(None);
    ensure_eq!(commands(&world), 2, "the commands 30 seconds after");
    world.place.set_answer(COMMAND, "Mended.\n");
    world.host.advance(30);
    world.engine().settle(None);
    ensure_eq!(commands(&world), 3, "the commands a minute after");
    let second = code("plan", "one", 2);
    ensure_eq!(
        standing(&world, &second)?,
        Some("Mended.\n".to_string()),
        "the standing prompt"
    );
    let prompt = prompt_of(&world, &id, &second)?;
    ensure!(
        prompt.contains("mind the tabs"),
        "the prompt lost the retry's words: {prompt}"
    );
    Ok(())
}

/// repository-rules' "A restart".
fn a_restart_reads_them_again(_: &()) -> Outcome {
    let world = ruled();
    world.place.fail_answer(COMMAND, NO_STORE);
    begins(&world, "plan", "one")?;
    waits_on(&world, "plan", "one")?;
    world.place.set_answer(COMMAND, RULES);
    world.restart();
    world.engine().settle(None);
    ensure_eq!(
        standing(&world, &code("plan", "one", 1))?,
        Some(RULES.to_string()),
        "the standing prompt"
    );
    Ok(())
}

/// repository-rules' "The words", as the design gives them.
fn the_prompt_speaks_of_subagents(_: &()) -> Outcome {
    const WORDS: &str = "You started with every rule of this repository. A subagent that you start gets none of them: judge against them yourself, or name to it each rule that it must apply.";
    let world = ruled();
    for (kind, name, times) in [("plan", "one", 1), ("fix", "two", 0)] {
        let id = begins(&world, kind, name)?;
        let identity = code(kind, name, 1);
        let prompt = prompt_of(&world, &id, &identity)?;
        ensure_eq!(
            prompt.matches(WORDS).count(),
            times,
            format!("the words in {kind}'s prompt")
        );
        let way = flume_core::way_to_stop_short(world.agent.as_ref(), &identity);
        ensure_eq!(
            prompt.contains(&format!("{WORDS}\n\n{way}")),
            times == 1,
            format!("the words directly before the way to stop short in {kind}'s prompt")
        );
        ensure!(
            times == 1 || !prompt.contains("subagent"),
            "the prompt of a stage that does not ask speaks of subagents: {prompt}"
        );
    }
    Ok(())
}

/// host-queue's "Rules before room".
fn unread_rules_before_room(_: &()) -> Outcome {
    let world = ruled();
    world.host.set_bound(Some(1));
    world.place.fail_answer(COMMAND, NO_STORE);
    begins(&world, "plan", "one")?;
    begins(&world, "fix", "two")?;
    ensure_eq!(world.queue_running(), 1, "the host's agents");
    begins(&world, "fix", "three")?;
    ensure_eq!(
        waits_on(&world, "fix", "three")?,
        RoomWanted::Host { bound: Some(1) },
        "what holds the third"
    );
    ensure_eq!(
        waits_on(&world, "plan", "one")?,
        unread(NO_STORE),
        "what holds the first on a full host"
    );
    // The host has no room, so the read waits for it past its minute.
    world.host.advance(60);
    world.engine().settle(None);
    ensure_eq!(commands(&world), 1, "the commands on a full host");
    ensure_eq!(
        waits_on(&world, "plan", "one")?,
        unread(NO_STORE),
        "what holds the first a minute after"
    );
    // With room for one more, the third waits only its turn, and the first,
    // which came before it, is not ahead of it.
    world.host.set_bound(Some(2));
    ensure_eq!(
        waits_on(&world, "fix", "three")?,
        RoomWanted::Turn { ahead: 0 },
        "what holds the third once there is room"
    );
    Ok(())
}

/// What status gives of the rules that the place `id`'s agent was given.
fn rules_given(world: &World, id: &PlaceId) -> Result<Option<Given>, String> {
    let agent = world.status(id)?.agent.ok_or("no agent")?;
    Ok(agent.settings.from.get("repository_rules").cloned())
}

/// `value`, from the repository.
fn given(value: &str) -> Option<Given> {
    Some(Given {
        layer: Layer::Repository,
        value: value.into(),
        file: None,
    })
}

/// place-status's "What arrived".
fn status_gives_what_a_start_was_given(_: &()) -> Outcome {
    let world = ruled();
    world.place.set_answer(COMMAND, "Every rule.\n");
    let asks = begins(&world, "plan", "one")?;
    let other = begins(&world, "fix", "two")?;
    let ran = commands(&world);
    ensure_eq!(
        rules_given(&world, &asks)?,
        given("rules print-all, 12 characters, sha256:01a533baadd7bbfe926e5f515d50cdd2573a1192588519555ee1a3bd65d9ca0a"),
        "what the start of a stage that asks was given"
    );
    ensure_eq!(
        rules_given(&world, &other)?,
        None,
        "what the start of a stage that does not ask was given"
    );
    ensure_eq!(commands(&world), ran, "the commands that status ran");

    let world = World::new();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![coding("plan", true)]);
    let id = begins(&world, "plan", "one")?;
    ensure_eq!(
        rules_given(&world, &id)?,
        given("none: the default branch names no command, rules.command"),
        "what the start was given with no command"
    );
    Ok(())
}

/// command-line's "Both prompts".
fn flume_prompt_shows_them(_: &()) -> Outcome {
    let world = ruled();
    world.place.fail_answer(COMMAND, NO_STORE);
    let id = begins(&world, "plan", "one")?;
    let before = world.written();
    world.place.set_answer(COMMAND, RULES);
    let (shown, text) = match world.engine().prompt(&id, "code") {
        Answer::Prompt { standing, text, .. } => (standing, text),
        other => return Err(format!("the prompt answered {other:?}")),
    };
    ensure_eq!(shown, Some(RULES.to_string()), "the standing prompt shown");
    ensure!(
        !text.contains("Every rule"),
        "the prompt holds the rules: {text}"
    );
    world.place.fail_answer(COMMAND, "the store is locked");
    let reason = refused(&world.engine().prompt(&id, "code"))?;
    ensure_eq!(
        reason.as_str(),
        "the stage code starts with the rules of its repository, which flume could not read: the store is locked",
        "the refusal"
    );
    ensure_eq!(world.written(), before, "what the two wrote");
    ensure_eq!(
        waits_on(&world, "plan", "one")?,
        unread(NO_STORE),
        "what holds the stage after the two"
    );
    world.place.set_answer(COMMAND, RULES);
    world.host.advance(60);
    world.engine().settle(None);
    let first = code("plan", "one", 1);
    ensure_eq!(standing(&world, &first)?, shown, "what its agent then got");
    ensure_eq!(prompt_of(&world, &id, &first)?, text, "its prompt");
    Ok(())
}
