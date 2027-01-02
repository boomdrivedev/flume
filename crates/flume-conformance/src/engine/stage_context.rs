//! What an agent starts with: the list that its stage gives, in the list's
//! order and nothing else, each text from the launch, a file or a command,
//! and what a stage does while a source cannot be asked
//! (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name,
//! an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order,
//! a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository).

use super::account_pools::{fill_first_at_homes, home, stops_at_limit};
use super::agent_settings::{drive_variables, opened};
use super::standing_roles::{an_end_for_ops, declares, ops_id, ops_run};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Act, Answer, ContextSourceStatus, Retry, RoomWanted, StageWait, WaitsOn};
use flume_fakes::FakeAgent;
use flume_seams::*;
use serde_json::json;
use std::collections::BTreeMap;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "stage context: each list of the family's kinds, read whole",
            cites: &["28"],
            run: each_list_of_the_familys_kinds,
        },
        Scenario {
            name: "stage context: no list gives what an empty one does",
            cites: &["28"],
            run: no_list_and_an_empty_one,
        },
        Scenario {
            name: "stage context: each stage of a statechart gets its own list",
            cites: &["28"],
            run: each_stage_of_a_statechart,
        },
        Scenario {
            name: "stage context: the entry instructions places them",
            cites: &["28"],
            run: the_entry_instructions,
        },
        Scenario {
            name: "stage context: a long text stands byte for byte",
            cites: &["28"],
            run: a_long_text_stands_whole,
        },
        Scenario {
            name: "stage context: a source gets its entry and the work's rules",
            cites: &["28"],
            run: a_source_gets_its_entry_and_the_rules,
        },
        Scenario {
            name: "stage context: a command runs in the place",
            cites: &["28"],
            run: a_command_runs_in_the_place,
        },
        Scenario {
            name: "stage context: the launch stands over the repository and it over the host",
            cites: &["28"],
            run: the_launch_over_the_repository_over_the_host,
        },
        Scenario {
            name: "stage context: a source that fails and comes back",
            cites: &["28"],
            run: a_source_that_fails_and_comes_back,
        },
        Scenario {
            name: "stage context: a source that cannot be read waits on the caller, told once",
            cites: &["28", "56"],
            run: an_unread_source_waits_on_the_caller,
        },
        Scenario {
            name: "stage context: a source that is asked again and stays silent leaves the place waiting on its caller, and status says both",
            cites: &["8", "130"],
            run: an_unread_source_asked_again,
        },
        Scenario {
            name: "stage context: what could mend a source asks it at once",
            cites: &["28"],
            run: what_could_mend_a_source,
        },
        Scenario {
            name: "stage context: each waiting stage asks its source for itself",
            cites: &["28"],
            run: each_waiting_stage_asks_for_itself,
        },
        Scenario {
            name: "stage context: status gives each source's file and program",
            cites: &["28", "56"],
            run: each_sources_file_and_program,
        },
        Scenario {
            name: "stage context: sources that cannot be read hold a stage that lists one",
            cites: &["28"],
            run: sources_that_cannot_be_read,
        },
        Scenario {
            name: "stage context: a restart asks again",
            cites: &["28"],
            run: a_restart_asks_again,
        },
        Scenario {
            name: "stage context: an unasked source comes before room",
            cites: &["28"],
            run: an_unasked_source_before_room,
        },
        Scenario {
            name: "stage context: a slow command holds up no other start",
            cites: &["28"],
            run: a_slow_command,
        },
        Scenario {
            name: "stage context: a status reads a repository's sources once",
            cites: &["28", "56"],
            run: a_status_reads_the_sources_once,
        },
        Scenario {
            name: "stage context: an entry that nobody gives",
            cites: &["28", "56"],
            run: an_entry_that_nobody_gives,
        },
        Scenario {
            name: "stage context: a list that cannot stand refuses the launch",
            cites: &["4"],
            run: a_list_that_cannot_stand,
        },
        Scenario {
            name: "stage context: each fresh start asks again",
            cites: &["28"],
            run: each_fresh_start_asks_again,
        },
        Scenario {
            name: "stage context: a resumed session keeps its texts",
            cites: &["213"],
            run: a_resumed_session_keeps_its_texts,
        },
        Scenario {
            name: "stage context: a program with no standing prompt",
            cites: &["28"],
            run: a_program_with_no_standing_prompt,
        },
        Scenario {
            name: "stage context: status gives each entry's size",
            cites: &["56"],
            run: status_gives_each_entrys_size,
        },
        Scenario {
            name: "stage context: flume prompt shows it",
            cites: &["28"],
            run: flume_prompt_shows_it,
        },
    ]
}

const GOALS: &str = "# Goals\n\nEach page is quick.\n";
const INTENT: &str = "Checkout takes under a minute.";
const BRIEF: &str = "Mend the parser, and keep `{{words}}` as written.";

/// Every rule of the repository as its source prints them: several lines, a
/// part that a prompt fills, and a last line break.
pub(super) const RULES: &str = "# Every rule\n\nKeep `{{brief}}` as written.\n\ttabbed \n";

/// The rules that the work names, as the source prints them.
const WORK: &str = "# b-rule@2\n\nA test for each act.\n";

/// The word that the source's command ends with, by which the fake place
/// answers it.
pub(super) const COMMAND: &str = "print";

/// What the command says where the drive has no store.
const NO_STORE: &str = "no store for the drive";

fn name(of: &str) -> ContextEntry {
    ContextEntry::Name(of.into())
}

/// An ask of the source `boom` with `words` beside its name.
fn asks(words: &[(&str, serde_json::Value)]) -> ContextEntry {
    let words = words.iter().map(|(word, value)| (*word, value.clone()));
    let from = (CONTEXT_FROM, json!("boom"));
    ContextEntry::Asks(
        std::iter::once(from)
            .chain(words)
            .map(|(word, value)| (word.to_string(), value))
            .collect(),
    )
}

/// The entry of a stage that starts with every rule of its repository.
pub(super) fn repository() -> ContextEntry {
    asks(&[
        ("of", json!("repository")),
        ("kinds", json!(["invariant", "decision", "assumption"])),
    ])
}

/// The entry of a stage that starts with the rules of its work.
fn work() -> ContextEntry {
    asks(&[
        ("of", json!("work")),
        ("kinds", json!(["invariant", "decision"])),
    ])
}

/// The kind `name`, landing nothing, whose one stage `code` delivers commits
/// and lists `context`.
pub(super) fn listing(name: &str, context: Option<Vec<ContextEntry>>) -> Kind {
    let code = Stage {
        context,
        ..stage(
            "code",
            Some(Deliverable::Commits),
            "Do {{name}}.\n\n{{#words}}{{words}}\n\n{{/words}}{{needs}}",
        )
    };
    kind(name, false, vec![code])
}

/// A world whose repository names the source `boom`, a command that prints
/// [`RULES`] for the repository and [`WORK`] for the work, and declares
/// `kinds`.
pub(super) fn sourced(kinds: Vec<Kind>) -> World {
    let world = World::new();
    world
        .kinds
        .set_command_source(REPOSITORY, "boom", &["rules", COMMAND]);
    world.place.set_answer(COMMAND, RULES);
    world.place.set_answer_to(r#""of":"work""#, WORK);
    world.kinds.set_kinds(REPOSITORY, kinds);
    world
}

/// The kind `plan`, whose stage starts with every rule, and `fix`, whose
/// stage starts with nothing.
pub(super) fn plan_and_fix() -> World {
    sourced(vec![
        listing("plan", Some(vec![repository()])),
        listing("fix", Some(vec![])),
    ])
}

/// A launch of `kind` that gives every text that a launch can.
fn giving_all(kind: &str, of: &str) -> Launch {
    Launch {
        goals: Some(GOALS.into()),
        intent: Some("ship".into()),
        intent_brief: Some(INTENT.into()),
        rules: vec!["b-rule@2".into()],
        ..launch(kind, of, Some(BRIEF))
    }
}

/// The place `<kind>--<name>` launched with [`BRIEF`], and its id.
pub(super) fn begins(world: &World, kind: &str, name: &str) -> Result<PlaceId, String> {
    launched(&world.engine().launch(&launch(kind, name, Some(BRIEF))))?;
    Ok(World::id(kind, name))
}

/// The standing prompt that the agent under `identity` was opened with.
pub(super) fn standing(world: &World, identity: &Identity) -> Result<Option<String>, String> {
    let args = opened(world, identity)?.args;
    let mut args = args.into_iter().skip_while(|arg| arg != "--instructions");
    Ok(args.nth(1))
}

/// Start `n` of the code of the place `<kind>--<name>`.
pub(super) fn code(kind: &str, name: &str, n: u32) -> Identity {
    World::identity(kind, name, "code", n)
}

/// The prompt that the agent under `identity` was opened with.
pub(super) fn prompt_of(
    world: &World,
    id: &PlaceId,
    identity: &Identity,
) -> Result<String, String> {
    world
        .prompt(id, identity)
        .ok_or_else(|| format!("{identity} was not started"))
}

/// How many commands of the repository ran.
pub(super) fn commands(world: &World) -> usize {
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

/// The source `source`, not asked for `why`.
fn unasked(source: &str, why: &str) -> RoomWanted {
    RoomWanted::Context {
        source: source.into(),
        why: why.into(),
        set_in: (source == "boom").then(|| ".config/flume.toml".into()),
    }
}

/// What the caller of a place whose stage's source `boom` failed with `why`
/// reads.
fn told_unread(why: &str) -> String {
    format!(
        "the source boom of its context, set in .config/flume.toml, could not be read: {why}. flume asks it again by itself, and a retry asks it at once"
    )
}

/// What status gives of each entry of the context that the place `id`'s
/// agent was given, in the list's order.
fn given(world: &World, id: &PlaceId) -> Result<Vec<(Layer, String)>, String> {
    let agent = world.status(id)?.agent.ok_or("no agent")?;
    let entries = agent.settings.from.into_iter();
    Ok(entries
        .filter(|(setting, _)| setting.starts_with("context."))
        .map(|(_, given)| (given.layer, given.value))
        .collect())
}

/// The stopped agent of start `n` of the plan `name`'s code retried with
/// `words`, and the place settled.
pub(super) fn retried(world: &World, name: &str, n: u32, words: Option<&str>) -> Outcome {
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

/// stage-context's "The lists of the family's kinds": each standing prompt
/// written out, byte for byte.
fn each_list_of_the_familys_kinds(_: &()) -> Outcome {
    let lists = [
        (
            "judging",
            vec![
                name("goals"),
                repository(),
                name("intent"),
                name("brief"),
                work(),
            ],
            Some("# Goals\n\nEach page is quick.\n\n\n---\n\n# Every rule\n\nKeep `{{brief}}` as written.\n\ttabbed \n\n\n---\n\nCheckout takes under a minute.\n\n---\n\nMend the parser, and keep `{{words}}` as written.\n\n---\n\n# b-rule@2\n\nA test for each act.\n"),
        ),
        ("applying", vec![], None),
        (
            "building",
            vec![name("goals"), name("intent"), name("brief"), work()],
            Some("# Goals\n\nEach page is quick.\n\n\n---\n\nCheckout takes under a minute.\n\n---\n\nMend the parser, and keep `{{words}}` as written.\n\n---\n\n# b-rule@2\n\nA test for each act.\n"),
        ),
        (
            "planning",
            vec![name("goals"), repository(), name("intent"), name("brief")],
            Some("# Goals\n\nEach page is quick.\n\n\n---\n\n# Every rule\n\nKeep `{{brief}}` as written.\n\ttabbed \n\n\n---\n\nCheckout takes under a minute.\n\n---\n\nMend the parser, and keep `{{words}}` as written."),
        ),
        (
            "sorting",
            vec![name("goals"), name("intent"), name("brief")],
            Some("# Goals\n\nEach page is quick.\n\n\n---\n\nCheckout takes under a minute.\n\n---\n\nMend the parser, and keep `{{words}}` as written."),
        ),
    ];
    let world = sourced(
        lists
            .iter()
            .map(|(kind, list, _)| listing(kind, Some(list.clone())))
            .collect(),
    );
    for (kind, _, due) in &lists {
        launched(&world.engine().launch(&giving_all(kind, "one")))?;
        let identity = code(kind, "one", 1);
        ensure_eq!(
            standing(&world, &identity)?,
            due.map(str::to_string),
            format!("the standing prompt of {kind}")
        );
        let prompt = prompt_of(&world, &World::id(kind, "one"), &identity)?;
        for text in [GOALS, RULES, INTENT, BRIEF, WORK] {
            ensure!(
                !prompt.contains(text),
                "the prompt of {kind} holds a text of its context: {prompt}"
            );
        }
    }
    Ok(())
}

fn no_list_and_an_empty_one(_: &()) -> Outcome {
    let world = sourced(vec![listing("none", None), listing("empty", Some(vec![]))]);
    for kind in ["none", "empty"] {
        launched(&world.engine().launch(&giving_all(kind, "one")))?;
        ensure_eq!(
            standing(&world, &code(kind, "one", 1))?,
            None,
            format!("the standing prompt of {kind}")
        );
        ensure_eq!(
            given(&world, &World::id(kind, "one"))?,
            vec![],
            format!("what status gives of {kind}'s context")
        );
    }
    ensure_eq!(commands(&world), 0, "the commands run");
    Ok(())
}

fn each_stage_of_a_statechart(_: &()) -> Outcome {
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
    let commits = |context: Vec<ContextEntry>| ChartStage {
        context: Some(context),
        ..chart_stage(listed(1), Deliverable::Commits, "Work.")
    };
    let stages = vec![
        ("main.first", commits(vec![repository()])),
        ("main.middle", commits(vec![])),
        ("main.last", commits(vec![name("brief"), work()])),
    ];
    let world = sourced(vec![chart_kind("plan", THREE, stages)]);
    let id = begins(&world, "plan", "one")?;
    ensure_eq!(commands(&world), 1, "the commands for the first");
    world.place.fail_answer(COMMAND, "the store is gone");
    delivers(&world, &id, "plan/one", "plan.md");
    ensure_eq!(commands(&world), 1, "the commands once the middle started");
    delivers(&world, &id, "plan/one", "work.rs");
    let stages = world.held(&id).ok_or("no held state")?.stages;
    let prompts = stages
        .into_iter()
        .filter_map(|stage| stage.start)
        .map(|start| standing(&world, &start.identity))
        .collect::<Result<Vec<_>, _>>()?;
    ensure_eq!(
        prompts,
        vec![
            Some(RULES.to_string()),
            None,
            Some(format!("{BRIEF}\n\n---\n\n{WORK}")),
        ],
        "each standing prompt"
    );
    Ok(())
}

fn the_entry_instructions(_: &()) -> Outcome {
    let mut placed = listing(
        "placed",
        Some(vec![name("goals"), name("instructions"), name("brief")]),
    );
    placed.stages[0].standing = Some("Keep each commit small.".into());
    let mut last = listing("last", Some(vec![name("goals"), name("brief")]));
    last.stages[0].standing = Some("Keep each commit small.".into());
    let world = sourced(vec![placed, last]);
    for (kind, due) in [
        (
            "placed",
            format!(
                "{GOALS}\n\n---\n\nKeep each commit small.\n\n---\n\nBe brief.\n\n---\n\n{BRIEF}"
            ),
        ),
        (
            "last",
            format!(
                "{GOALS}\n\n---\n\n{BRIEF}\n\n---\n\nKeep each commit small.\n\n---\n\nBe brief."
            ),
        ),
    ] {
        let mut asked = giving_all(kind, "one");
        asked.every_stage.instructions = Some("Be brief.".into());
        launched(&world.engine().launch(&asked))?;
        ensure_eq!(
            standing(&world, &code(kind, "one", 1))?,
            Some(due),
            format!("the standing prompt of {kind}")
        );
    }
    Ok(())
}

fn a_long_text_stands_whole(_: &()) -> Outcome {
    let world = plan_and_fix();
    const LINE: &str = "A longword stands in `{{brief}}`.\n";
    let lines = 200_000 / LINE.len();
    let text = "#".repeat(200_000 - lines * LINE.len()) + &LINE.repeat(lines);
    ensure_eq!(text.chars().count(), 200_000, "the characters printed");
    world.place.set_answer(COMMAND, &text);
    begins(&world, "plan", "one")?;
    ensure!(
        standing(&world, &code("plan", "one", 1))? == Some(text),
        "the standing prompt is not the text"
    );
    Ok(())
}

fn a_source_gets_its_entry_and_the_rules(_: &()) -> Outcome {
    let world = sourced(vec![listing(
        "plan",
        Some(vec![
            work(),
            name("boom"),
            asks(&[("a-new-word", json!(3))]),
        ]),
    )]);
    let asked = Launch {
        rules: vec!["b-rule@2".into(), "a-rule@1".into()],
        ..launch("plan", "one", Some(BRIEF))
    };
    launched(&world.engine().launch(&asked))?;
    let inputs = world
        .place
        .answer_inputs()
        .iter()
        .map(|input| serde_json::from_str(input).map_err(|error| format!("{input}: {error}")))
        .collect::<Result<Vec<serde_json::Value>, _>>()?;
    let rules = json!(["b-rule@2", "a-rule@1"]);
    ensure_eq!(
        inputs,
        vec![
            json!({
                "entry": { "from": "boom", "of": "work", "kinds": ["invariant", "decision"] },
                "rules": rules,
            }),
            json!({ "entry": "boom", "rules": rules }),
            json!({ "entry": { "from": "boom", "a-new-word": 3 }, "rules": rules }),
        ],
        "what the command read"
    );
    Ok(())
}

fn a_command_runs_in_the_place(_: &()) -> Outcome {
    let world = plan_and_fix();
    world.host.set_attached_drives(&["drv-a"]);
    world.drives.open("drv-a");
    fill_first_at_homes(&world);
    world.host.set_every_agent(drive_variables(&["BOOM_DRIVE"]));
    let asked = Launch {
        drive: Some("drv-a".into()),
        ..launch("plan", "one", Some(BRIEF))
    };
    launched(&world.engine().launch(&asked))?;
    let command = opened(&world, &code("plan", "one", 1))?;
    ensure!(
        command.env.contains_key(FakeAgent::HOME),
        "the account gives its agent no variable"
    );
    let id = World::id("plan", "one");
    ensure_eq!(
        world.place.log.of("answer"),
        vec![format!("answer {id} rules print")],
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
        .set_command_source(REPOSITORY, "boom", &["rules", COMMAND]);
    world.place.set_answer(COMMAND, RULES);
    world.blueprints();
    let mut asking = desk();
    asking.stages[0].context = Some(vec![repository()]);
    asking.stages[0].prompt = asking.stages[0].prompt.replace("{{brief}}", "");
    declares(&world, vec![asking], ops_run());
    an_end_for_ops(&world, "one")?;
    let role = ops_id();
    ensure_eq!(
        world.place.log.of("answer"),
        vec![format!("answer {role}/repository rules print")],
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

fn the_launch_over_the_repository_over_the_host(_: &()) -> Outcome {
    let world = sourced(vec![listing(
        "plan",
        Some(vec![name("goals"), name("style")]),
    )]);
    let file = |text: &str| ContextSource {
        gives: ContextGives::File {
            path: "/host/text.md".into(),
            text: text.into(),
        },
        plugin: None,
        set_in: Some("/host/config.toml".into()),
    };
    world
        .host
        .set_context_source("style", file("The host's style."));
    let begin = |of: &str, goals: Option<&str>| {
        let asked = Launch {
            goals: goals.map(str::to_string),
            ..launch("plan", of, Some(BRIEF))
        };
        launched(&world.engine().launch(&asked))?;
        standing(&world, &code("plan", of, 1))
    };
    let due = |layers: &[&str]| Some(layers.join("\n\n---\n\n"));
    ensure_eq!(
        begin("one", Some("The launch's."))?,
        due(&["The launch's.", "The host's style."]),
        "the launch's goals and the host's style"
    );
    world
        .kinds
        .set_file_source(REPOSITORY, "goals", "The repository's.");
    world
        .kinds
        .set_file_source(REPOSITORY, "style", "Its own style.");
    ensure_eq!(
        begin("two", None)?,
        due(&["The repository's.", "Its own style."]),
        "the repository's goals and style"
    );
    ensure_eq!(
        begin("three", Some("The launch's."))?,
        due(&["The launch's.", "Its own style."]),
        "the launch's goals over the repository's"
    );
    Ok(())
}

/// stage-context's "A source that fails": the stage waits, takes no room,
/// status gives the words, and the source is asked again each minute.
fn a_source_that_fails_and_comes_back(_: &()) -> Outcome {
    let world = plan_and_fix();
    world.host.set_bound(Some(1));
    fill_first_at_homes(&world);
    world.place.fail_answer(COMMAND, NO_STORE);
    let id = begins(&world, "plan", "one")?;
    let due = unasked("boom", NO_STORE);
    ensure_eq!(waits_on(&world, "plan", "one")?, due, "what holds it");
    let held = world.held(&id).ok_or("no held state")?;
    ensure!(
        held.stages[0].start.is_none(),
        "the stage that waits holds a start"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "the agents opened");
    let fix = begins(&world, "fix", "two")?;
    prompt_of(&world, &fix, &code("fix", "two", 1))?;
    ensure_eq!(world.queue_running(), 1, "the agents once the fix started");
    world.host.set_bound(Some(2));
    ensure_eq!(commands(&world), 1, "the commands at first");
    world.host.advance(30);
    world.engine().settle(None);
    ensure_eq!(commands(&world), 1, "the commands 30 seconds after");
    world.host.advance(30);
    world.engine().settle(None);
    ensure_eq!(commands(&world), 2, "the commands a minute after");
    ensure_eq!(waits_on(&world, "plan", "one")?, due, "what still holds it");
    world.place.set_answer(COMMAND, RULES);
    world.host.advance(60);
    world.engine().settle(None);
    ensure_eq!(commands(&world), 3, "the commands two minutes after");
    ensure_eq!(
        standing(&world, &code("plan", "one", 1))?,
        Some(RULES.to_string()),
        "the standing prompt once the source answers"
    );
    // A retry waits the same way, and keeps its words.
    world.place.fail_answer(COMMAND, NO_STORE);
    retried(&world, "one", 1, Some("mind the tabs"))?;
    ensure_eq!(
        waits_on(&world, "plan", "one")?,
        due,
        "what holds the retry"
    );
    world.place.set_answer(COMMAND, "Mended.\n");
    world.host.advance(60);
    world.engine().settle(None);
    let second = code("plan", "one", 2);
    ensure_eq!(
        standing(&world, &second)?,
        Some("Mended.\n".to_string()),
        "the retry's standing prompt"
    );
    let prompt = prompt_of(&world, &id, &second)?;
    ensure!(
        prompt.contains("mind the tabs"),
        "the prompt lost the retry's words: {prompt}"
    );
    Ok(())
}

/// stage-context's "An unread source that stays silent".
fn an_unread_source_asked_again(_: &()) -> Outcome {
    let world = plan_and_fix();
    world.place.fail_answer(COMMAND, NO_STORE);
    let id = begins(&world, "plan", "one")?;
    world.host.advance(60);
    let gate = world.place.hold_answers();
    let (status, whole) = std::thread::scope(|scope| {
        let settles = scope.spawn(|| world.engine().settle(None));
        while gate.waiting() == 0 && !settles.is_finished() {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let read = (world.status(&id), waits_on(&world, "plan", "one"));
        gate.open();
        read
    });
    let mut status = status?;
    let on = status.waiting_on.map(|on| (on.why, on.words));
    ensure_eq!(
        on,
        Some((Waits::Context, Some(told_unread(NO_STORE)))),
        "what the place waits on while its source is asked again"
    );
    let waits = status.stages.remove(0).waits;
    let both = |words: &str| {
        words.contains(NO_STORE.trim_end_matches('.')) && words.ends_with("has not answered yet")
    };
    ensure!(
        matches!(&waits, Some(StageWait::Context { words, .. }) if both(words)),
        "what the stage waits on: {waits:?}"
    );
    let whole = whole?;
    ensure!(both(&whole.words()), "the queue's reason: {whole:?}");
    Ok(())
}

/// stage-context's "Whom the stage waits on".
fn an_unread_source_waits_on_the_caller(_: &()) -> Outcome {
    let world = plan_and_fix();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.host.set_recipient(Some("ops"));
    world.place.fail_answer(COMMAND, NO_STORE);
    let id = begins(&world, "plan", "one")?;
    let since = world.host.now();
    let status = world.status(&id)?;
    ensure_eq!(status.waits_on, Some(WaitsOn::Caller), "whom it waits on");
    let waiting = status.waiting_on.ok_or("the place waits on nobody")?;
    ensure_eq!(
        (waiting.act, waiting.stage.as_deref(), waiting.why),
        (Act::Retry, Some("code"), Waits::Context),
        "the move"
    );
    ensure_eq!(waiting.words, Some(told_unread(NO_STORE)), "its words");
    ensure_eq!(
        status.stages[0].waits,
        Some(StageWait::Context {
            words: told_unread(NO_STORE),
            since: Some(since),
        }),
        "what the stage waits on"
    );
    let listed = world.engine().capacity().streams;
    ensure!(
        listed.iter().all(|stream| stream.waiting.is_empty()),
        "the capacity lists it as short of room"
    );
    ensure!(
        !status.line.full.contains("room"),
        "its line says it waits for room: {}",
        status.line.full
    );
    // It stands past a restart, whose memory holds nothing of the ask.
    world.reads("ops");
    world.restart();
    world.host.set_recipient(Some("ops"));
    ensure_eq!(
        world.status(&id)?.waiting_on.map(|on| (on.why, on.words)),
        Some((Waits::Context, Some(told_unread(NO_STORE)))),
        "the move after a restart"
    );
    let again = world.status(&id)?.stages[0].waits.clone();
    ensure!(
        matches!(again, Some(StageWait::Context { .. })),
        "what the stage waits on after a restart: {again:?}"
    );
    let stalls = || {
        let notices = world.terminal.notices("ops").into_iter();
        notices.filter(|text| text.contains(" stalled: ")).count()
    };
    for _ in 0..12 {
        world.host.advance(60);
        world.engine().settle(None);
    }
    ensure!(commands(&world) > 2, "the source was not asked again");
    ensure!(world.status(&id)?.stalled, "it did not stall");
    ensure_eq!(stalls(), 1, "the notices");
    world.place.set_answer(COMMAND, RULES);
    world.host.advance(60);
    world.engine().settle(None);
    prompt_of(&world, &id, &code("plan", "one", 1))?;
    ensure_eq!(
        world.status(&id)?.waiting_on,
        None,
        "once the source answers"
    );
    Ok(())
}

/// stage-context's "What could mend a source".
fn what_could_mend_a_source(_: &()) -> Outcome {
    let world = plan_and_fix();
    world.place.fail_answer(COMMAND, NO_STORE);
    let id = begins(&world, "plan", "one")?;
    let settled = |times: usize| {
        (0..times).for_each(|_| {
            world.host.advance(1);
            world.engine().settle(None);
        });
        commands(&world)
    };
    ensure_eq!(settled(5), 1, "the commands of five settles");
    // The settings: another command gives the source.
    world
        .kinds
        .set_command_source(REPOSITORY, "boom", &["rules", "again", COMMAND]);
    ensure_eq!(settled(5), 2, "the commands once the settings changed");
    launched_or_acted(&world.engine().message(&id, "the store is there now"))?;
    ensure_eq!(settled(5), 3, "the commands after a message");
    let answer = world.engine().retry(&id, Retry::Current, None, false);
    launched_or_acted(&answer)?;
    ensure_eq!(settled(5), 4, "the commands after a retry");
    world.place.set_answer(COMMAND, RULES);
    let words = Some("mind the tabs".to_string());
    launched_or_acted(&world.engine().retry(&id, Retry::Current, words, false))?;
    let prompt = prompt_of(&world, &id, &code("plan", "one", 1))?;
    ensure!(prompt.contains("mind the tabs"), "the words: {prompt}");
    Ok(())
}

/// stage-context's "Three stages wait on one source".
fn each_waiting_stage_asks_for_itself(_: &()) -> Outcome {
    let world = plan_and_fix();
    world.place.fail_answer(COMMAND, NO_STORE);
    let names = ["one", "two", "three"];
    for name in names {
        let asked = Launch {
            rules: vec![format!("{name}-rule@1")],
            ..launch("plan", name, Some(BRIEF))
        };
        launched(&world.engine().launch(&asked))?;
    }
    ensure_eq!(commands(&world), 3, "the commands at first");
    world.host.advance(30);
    world.engine().settle(None);
    ensure_eq!(commands(&world), 3, "the commands 30 seconds after");
    world.host.advance(30);
    world.engine().settle(None);
    let ran = world.place.log.of("answer");
    ensure_eq!(ran.len(), 6, "the commands a minute after");
    let inputs = world.place.answer_inputs();
    for name in names {
        let folder = format!("answer {} rules print", World::id("plan", name));
        let rule = format!("{name}-rule@1");
        ensure_eq!(
            (
                ran.iter().filter(|line| **line == folder).count(),
                inputs.iter().filter(|input| input.contains(&rule)).count(),
            ),
            (2, 2),
            format!("the commands in the folder of {name}, and those with its rules")
        );
    }
    Ok(())
}

/// The act was not refused.
fn launched_or_acted(answer: &Answer) -> Outcome {
    match answer.refusal() {
        Some(reason) => Err(format!("refused: {reason}")),
        None => Ok(()),
    }
}

fn sources_that_cannot_be_read(_: &()) -> Outcome {
    let world = plan_and_fix();
    begins(&world, "plan", "one")?;
    world
        .kinds
        .unreadable_context(REPOSITORY, "context.boom.run: is no list");
    let refusal = refused(&world.engine().launch(&launch("plan", "two", Some(BRIEF))))?;
    ensure!(
        refusal.contains("context.boom.run: is no list"),
        "the refusal: {refusal}"
    );
    retried(&world, "one", 1, None)?;
    ensure_eq!(
        waits_on(&world, "plan", "one")?,
        unasked("[context]", "context.boom.run: is no list"),
        "what holds a stage that lists an entry"
    );
    let fix = begins(&world, "fix", "three")?;
    prompt_of(&world, &fix, &code("fix", "three", 1)).map(drop)
}

fn a_restart_asks_again(_: &()) -> Outcome {
    let world = plan_and_fix();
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

/// host-queue's "A source before room".
fn an_unasked_source_before_room(_: &()) -> Outcome {
    let world = plan_and_fix();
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
    let due = unasked("boom", NO_STORE);
    ensure_eq!(
        waits_on(&world, "plan", "one")?,
        due,
        "what holds the first on a full host"
    );
    // The host has no room, so the ask waits for it past its minute.
    world.host.advance(60);
    world.engine().settle(None);
    ensure_eq!(commands(&world), 1, "the commands on a full host");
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

fn a_slow_command(_: &()) -> Outcome {
    let world = plan_and_fix();
    world.host.set_bound(Some(2));
    let gate = world.place.hold_answers();
    let agents = || world.terminal.log.count("open");
    let pause = || std::thread::sleep(std::time::Duration::from_millis(5));
    let (fix, during, plan, status) = std::thread::scope(|scope| {
        let plan = scope.spawn(|| begins(&world, "plan", "one"));
        while gate.waiting() == 0 && !plan.is_finished() {
            pause();
        }
        let fix = scope.spawn(|| begins(&world, "fix", "two"));
        // A launch that the command held would never end before the gate.
        let mut turns = 0;
        while !fix.is_finished() && turns < 2000 {
            pause();
            turns += 1;
        }
        let during = (gate.waiting(), agents(), fix.is_finished());
        // What the plan's start asks shows while it is asked.
        let status = world.status(&World::id("plan", "one"));
        gate.open();
        (fix.join(), during, plan.join(), status)
    });
    ensure_eq!(
        during,
        (1, 1, true),
        "the commands, the agents and the fix's launch while the command ran"
    );
    let waits = status?.stages.remove(0).waits;
    ensure!(
        matches!(
            &waits,
            Some(flume_core::StageWait::Host { wants: RoomWanted::Context { source, why, .. }, since: Some(_) })
                if source == "boom" && why.ends_with("has not answered yet")
        ),
        "what the plan's stage waits on while the command ran: {waits:?}"
    );
    fix.map_err(|_| "the fix's launch panicked")??;
    plan.map_err(|_| "the plan's launch panicked")??;
    ensure_eq!(agents(), 2, "the agents once the command answered");
    ensure_eq!(
        standing(&world, &code("plan", "one", 1))?,
        Some(RULES.to_string()),
        "the standing prompt"
    );
    Ok(())
}

/// stage-context's "An entry that nobody gives": the start goes on without
/// it, and the launch's answer and status name it.
fn an_entry_that_nobody_gives(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![listing(
            "plan",
            Some(vec![name("goals"), repository(), name("brief")]),
        )],
    );
    let asked = launch("plan", "one", Some(BRIEF));
    let answered = launched(&world.engine().launch(&asked))?;
    let ask = repository().to_string();
    let due = vec![
        "code: goals, since nobody gives it".to_string(),
        format!("code: {ask}, since nobody names the source boom"),
    ];
    ensure_eq!(
        answered.context_left_out,
        due,
        "what the launch's answer names"
    );
    let id = World::id("plan", "one");
    ensure_eq!(
        world.status(&id)?.context_left_out,
        due,
        "what status names"
    );
    ensure_eq!(
        standing(&world, &code("plan", "one", 1))?,
        Some(BRIEF.to_string()),
        "the standing prompt"
    );
    let entries = given(&world, &id)?;
    ensure_eq!(
        entries[..2].to_vec(),
        vec![
            (
                Layer::Default,
                "goals: left out, since nobody gives it".to_string()
            ),
            (
                Layer::Default,
                format!("{ask}: left out, since nobody names the source boom")
            ),
        ],
        "what status gives of the two"
    );

    // A source that prints nothing has nothing for the entry.
    let world = plan_and_fix();
    world.place.set_answer(COMMAND, " \n\t\n");
    let id = begins(&world, "plan", "one")?;
    ensure_eq!(
        standing(&world, &code("plan", "one", 1))?,
        None,
        "the standing prompt with nothing printed"
    );
    ensure_eq!(
        given(&world, &id)?,
        vec![(
            Layer::Repository,
            format!("{ask}: left out, since its command printed nothing")
        )],
        "what status gives of it"
    );
    Ok(())
}

/// place-status's "Where each source comes from".
fn each_sources_file_and_program(_: &()) -> Outcome {
    let world = plan_and_fix();
    let command = |run: &[&str], set_in: &str| ContextSource {
        gives: ContextGives::Command {
            run: run.iter().map(|word| word.to_string()).collect(),
        },
        plugin: None,
        set_in: Some(set_in.into()),
    };
    let hosts = ["boom", "claims"].map(|name| (name, command(&[name], "/host/config.toml")));
    for (name, source) in hosts {
        world.host.set_context_source(name, source);
    }
    world.host.set_program("rules", "/opt/bin/rules");
    let id = begins(&world, "plan", "one")?;
    let boom = ContextSourceStatus {
        name: "boom".into(),
        run: vec!["rules".into(), COMMAND.into()],
        program: Some("/opt/bin/rules".into()),
        file: None,
        from: Layer::Repository,
        set_in: Some(".config/flume.toml".into()),
        over: Some("/host/config.toml".into()),
    };
    ensure_eq!(
        world.status(&id)?.context_sources,
        vec![boom.clone()],
        "the one source that the place's stages ask"
    );
    let claims = ContextSourceStatus {
        name: "claims".into(),
        run: vec!["claims".into()],
        program: None,
        file: None,
        from: Layer::Host,
        set_in: Some("/host/config.toml".into()),
        over: None,
    };
    let read = world.engine().repository(REPOSITORY);
    ensure_eq!(read.context, vec![boom, claims], "the repository's");
    world.kinds.unreadable_context(REPOSITORY, "no table");
    let read = world.engine().repository(REPOSITORY);
    ensure_eq!(
        (read.context, read.context_unread),
        (vec![], Some("no table".to_string())),
        "sources that cannot be read"
    );
    Ok(())
}

/// place-status's "Three places of one repository".
fn a_status_reads_the_sources_once(_: &()) -> Outcome {
    let world = plan_and_fix();
    let reads = || world.kinds.log.count("read_context");
    begins(&world, "fix", "none")?;
    let before = reads();
    world.engine().status(None);
    ensure_eq!(reads(), before, "the reads where no stage lists an entry");
    for name in ["one", "two", "three"] {
        begins(&world, "plan", name)?;
    }
    let before = reads();
    world.engine().status(None);
    ensure_eq!(reads(), before + 1, "the reads for three places");
    Ok(())
}

/// stage-context's "A misspelt list".
fn a_list_that_cannot_stand(_: &()) -> Outcome {
    let mut briefed = listing("plan", Some(vec![]));
    briefed.stages[0].prompt = "Do it.\n\n{{brief}}".into();
    for (declared, says) in [
        (
            listing(
                "plan",
                Some(vec![name("brief"), name("goals"), name("brief")]),
            ),
            "its stage code lists brief twice",
        ),
        (
            listing("plan", Some(vec![work(), work()])),
            "its stage code lists boom {",
        ),
        (
            listing("plan", Some(vec![name("goal")])),
            "\"goal\" in its context, which stands for nothing",
        ),
        (briefed, "{{brief}}"),
    ] {
        let world = sourced(vec![declared]);
        let made = world.place.log.count("make");
        let reason = refused(&world.engine().launch(&launch("plan", "one", Some(BRIEF))))?;
        ensure!(reason.contains(says), "{says}: {reason}");
        ensure_eq!(world.place.log.count("make"), made, "the places made");
        ensure_eq!(commands(&world), 0, "the commands of a refused launch");
    }
    // Two asks of one source that differ in a word are two entries.
    let world = sourced(vec![listing("plan", Some(vec![repository(), work()]))]);
    begins(&world, "plan", "one").map(drop)
}

fn each_fresh_start_asks_again(_: &()) -> Outcome {
    let world = plan_and_fix();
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

fn a_resumed_session_keeps_its_texts(_: &()) -> Outcome {
    let mut research = research_that_hibernates();
    research.stages[0].context = Some(vec![repository()]);
    research.stages[0].prompt = "Talk {{name}} over.\n\n{{needs}}".into();
    let world = sourced(vec![research]);
    let talk = World::identity("research", "one", "talk", 1);
    world.agent.set_session(&talk, "s-1");
    let session = "s-1".to_string();
    world
        .agent
        .carry_to(FakeAgent::LOGIN, Carry::Yes { session });
    let id = begins(&world, "research", "one")?;
    world.settle(&id);
    let first = given(&world, &id)?;
    // The source fails from here on, and no resume asks it; nor does a
    // restart of flume lose the text.
    world.place.fail_answer(COMMAND, "the store is gone");
    let hibernated = world.engine().hibernate(&id, false);
    ensure!(
        hibernated.refusal().is_none(),
        "the hibernate: {hibernated:?}"
    );
    world.restart();
    let resumed = world.engine().resume(&id);
    ensure!(resumed.refusal().is_none(), "the resume: {resumed:?}");
    world.settle(&id);
    let resumed = Identity { resume: 1, ..talk };
    ensure_eq!(
        standing(&world, &resumed)?,
        Some(RULES.to_string()),
        "the resumed agent's standing prompt"
    );
    ensure_eq!(given(&world, &id)?, first, "what status gives of it");
    ensure_eq!(commands(&world), 1, "the commands run");
    Ok(())
}

fn a_program_with_no_standing_prompt(_: &()) -> Outcome {
    let world = sourced(vec![listing("fix", Some(vec![repository()]))]);
    world.agent.pass_no_instructions();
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
        prompt.starts_with(&format!("{RULES}\n\n---\n\nDo one.")),
        "the first prompt: {prompt}"
    );
    world.settle(&id);
    let first = given(&world, &id)?;
    ensure_eq!(first.len(), 1, "the entries that status gives");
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
        !start.prompt.text.contains("Every rule"),
        "its prompt holds the rules: {}",
        start.prompt.text
    );
    ensure_eq!(
        given(&world, &id)?,
        first,
        "what status gives of the start that carries the conversation"
    );
    ensure_eq!(commands(&world), 1, "the commands run");
    Ok(())
}

/// place-status's "What arrived".
fn status_gives_each_entrys_size(_: &()) -> Outcome {
    let world = sourced(vec![listing(
        "plan",
        Some(vec![name("goals"), name("boom")]),
    )]);
    world.place.set_answer(COMMAND, "Every rule.\n");
    launched(&world.engine().launch(&giving_all("plan", "one")))?;
    let id = World::id("plan", "one");
    let ran = commands(&world);
    let entries = given(&world, &id)?;
    let characters = GOALS.chars().count();
    ensure!(
        entries.len() == 2
            && entries[0].0 == Layer::Launch
            && entries[0]
                .1
                .starts_with(&format!("goals, {characters} characters, sha256:")),
        "the goals: {entries:?}"
    );
    ensure_eq!(
        entries[1],
        (
            Layer::Repository,
            "boom: rules print, 12 characters, sha256:01a533baadd7bbfe926e5f515d50cdd2573a1192588519555ee1a3bd65d9ca0a".to_string()
        ),
        "the source's text"
    );
    let shown = format!("{entries:?}");
    ensure!(
        !shown.contains("Every rule") && !shown.contains("quick"),
        "status shows a text of the context: {shown}"
    );
    ensure_eq!(commands(&world), ran, "the commands that status ran");
    Ok(())
}

/// command-line's "Both prompts".
fn flume_prompt_shows_it(_: &()) -> Outcome {
    let world = plan_and_fix();
    world.place.fail_answer(COMMAND, NO_STORE);
    let id = begins(&world, "plan", "one")?;
    let before = world.written();
    world.place.set_answer(COMMAND, RULES);
    let (shown, text) = match world.engine().prompt(&id, "code") {
        Answer::Prompt { standing, text, .. } => (standing, text),
        other => return Err(format!("the prompt answered {other:?}")),
    };
    ensure_eq!(shown, Some(RULES.to_string()), "the standing prompt shown");
    world.place.fail_answer(COMMAND, "the store is locked");
    let reason = refused(&world.engine().prompt(&id, "code"))?;
    ensure_eq!(
        reason.as_str(),
        "the stage code starts with what boom gives, which flume could not read: the store is locked",
        "the refusal"
    );
    ensure_eq!(world.written(), before, "what the two wrote");
    ensure_eq!(
        waits_on(&world, "plan", "one")?,
        unasked("boom", NO_STORE),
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
