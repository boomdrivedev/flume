//! The rules that a launch names for its work: kept with the place as
//! given, and a launch whose rules cannot stand refused with nothing made
//! (a-plan-and-a-brief-name-each-rule-that-their-work-must-keep,
//! a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).

use super::account_pools::{fill_first_at_homes, home, stops_at_limit};
use super::base_places::{mend, mend_fix, retry_submission, train_naming};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, Retry, RoomWanted};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "piece rules: a place keeps its launch's rules",
            cites: &["2"],
            run: a_place_keeps_its_launchs_rules,
        },
        Scenario {
            name: "piece rules: a launch's id with other rules is told so",
            cites: &["2"],
            run: a_launchs_id_with_other_rules,
        },
        Scenario {
            name: "piece rules: a rule that is none refuses the launch",
            cites: &["2", "70"],
            run: a_rule_that_is_none,
        },
        Scenario {
            name: "piece rules: a rule that holds a start's secret refuses the launch",
            cites: &["2"],
            run: a_rule_that_holds_a_secret,
        },
        Scenario {
            name: "piece rules: a repository with no command refuses the launch",
            cites: &["2"],
            run: a_repository_with_no_command,
        },
        Scenario {
            name: "piece rules: each text stands whole after the brief",
            cites: &["28"],
            run: each_text_after_the_brief,
        },
        Scenario {
            name: "piece rules: only a stage that asks gets them",
            cites: &["28"],
            run: only_a_stage_that_asks,
        },
        Scenario {
            name: "piece rules: a statechart's stage asks",
            cites: &["28"],
            run: a_statecharts_stage_asks,
        },
        Scenario {
            name: "piece rules: a stage with no brief starts with them",
            cites: &["28"],
            run: a_stage_with_no_brief,
        },
        Scenario {
            name: "piece rules: a launch with none starts as before",
            cites: &["28"],
            run: a_launch_with_none,
        },
        Scenario {
            name: "piece rules: each fresh start reads them again",
            cites: &["28", "45"],
            run: each_fresh_start_reads_them,
        },
        Scenario {
            name: "piece rules: a carried start reads none",
            cites: &["28", "179"],
            run: a_carried_start_reads_none,
        },
        Scenario {
            name: "piece rules: a slow read holds up no other start",
            cites: &["70"],
            run: a_slow_read,
        },
        Scenario {
            name: "piece rules: a stage waits while one cannot be read",
            cites: &["2", "28", "70"],
            run: a_stage_waits_on_a_rule,
        },
        Scenario {
            name: "piece rules: an empty text is no rule",
            cites: &["28"],
            run: an_empty_text,
        },
        Scenario {
            name: "piece rules: the stage starts once each is read",
            cites: &["46", "70"],
            run: the_stage_starts_once_each_is_read,
        },
        Scenario {
            name: "piece rules: a restart reads them again",
            cites: &["46", "70"],
            run: a_restart_reads_them_again,
        },
        Scenario {
            name: "piece rules: an unread rule comes before room",
            cites: &["70"],
            run: an_unread_rule_before_room,
        },
        Scenario {
            name: "piece rules: flume prompt shows them",
            cites: &["28"],
            run: flume_prompt_shows_them,
        },
        Scenario {
            name: "piece rules: status names them",
            cites: &["56"],
            run: status_names_them,
        },
        Scenario {
            name: "piece rules: a bolt's fix gets them",
            cites: &["28", "212"],
            run: a_bolts_fix_gets_them,
        },
    ]
}

/// A world whose repository prints a rule by `rules print <rule>`, and whose
/// `fix` has one stage, which asks for the rules of its work.
fn ruled() -> World {
    let world = World::new();
    world.kinds.set_rules(REPOSITORY, &["rules", "print"]);
    let code = stage(
        "code",
        Some(Deliverable::Commits),
        "Fix {{name}}.\n\n{{brief}}\n\nCommit it.\n\n{{needs}}",
    );
    let fix = kind("fix", false, vec![asking(code)]);
    world.kinds.set_kinds(REPOSITORY, vec![fix]);
    world
}

/// `stage` as one that asks for the rules of its work.
fn asking(stage: Stage) -> Stage {
    Stage {
        work_rules: true,
        ..stage
    }
}

/// The fix named `name`, whose one stage asks for the rules, launched with the brief `x` and `rules`.
fn naming(name: &str, rules: &[&str]) -> Launch {
    Launch {
        rules: rules.iter().map(|rule| rule.to_string()).collect(),
        ..launch("fix", name, Some("x"))
    }
}

/// How many commands of the repository ran.
fn commands(world: &World) -> usize {
    world.place.log.count("answer")
}

/// The refusal of `asked`, which made nothing.
fn refused_whole(world: &World, asked: &Launch) -> Result<String, String> {
    let before = (world.drive.events().len(), world.place.log.count("make"));
    let reason = refused(&world.engine.launch(asked))?;
    let id = World::id(&asked.kind, &asked.name);
    ensure!(world.held(&id).is_none(), "a refused launch is held");
    let branch = format!("{}/{}", asked.kind, asked.name);
    ensure!(
        !world.git.branch_exists(REPOSITORY, &branch),
        "a refused launch made its branch"
    );
    let after = (world.drive.events().len(), world.place.log.count("make"));
    ensure_eq!(after, before, "what a refused launch made");
    Ok(reason)
}

/// launching's "Rules kept over a restart".
fn a_place_keeps_its_launchs_rules(_: &()) -> Outcome {
    let world = ruled();
    let asked = Launch {
        brief: Some("Keep c-rule@3 too.".into()),
        ..naming("one", &["b-rule@2", "a-rule@1"])
    };
    launched(&world.engine.launch(&asked))?;
    world.restart();
    let engine = world.engine();
    engine.settle(None);
    let held = world
        .held(&World::id("fix", "one"))
        .ok_or("no held state")?;
    ensure_eq!(held.place.rules, asked.rules, "the place's rules");
    Ok(())
}

/// launching's "A launch's id again with other rules".
fn a_launchs_id_with_other_rules(_: &()) -> Outcome {
    let world = ruled();
    let asked = |rules: &[&str]| Launch {
        id: Some("unit-7f3a".into()),
        ..naming("one", rules)
    };
    launched(&world.engine.launch(&asked(&["b-rule@2", "a-rule@1"])))?;
    match world.engine.launch(&asked(&["a-rule@1", "b-rule@2"])) {
        Answer::AlreadyLaunched {
            mismatched_fields, ..
        } => ensure_eq!(mismatched_fields, vec!["rules".to_string()], "what differs"),
        other => return Err(format!("the second launch answered {other:?}")),
    }
    let held = world
        .held(&World::id("fix", "one"))
        .ok_or("no held state")?;
    ensure_eq!(held.place.rules, vec!["b-rule@2", "a-rule@1"], "its rules");
    Ok(())
}

/// launching's "A rule that is none".
fn a_rule_that_is_none(_: &()) -> Outcome {
    let world = ruled();
    let long = format!("a-rule@{}", "1".repeat(201));
    for (rules, named, wrong) in [
        (&["a-rule"][..], "a-rule", "names no version"),
        (&["a-rule@"], "a-rule@", "empty version"),
        (&["@1"], "@1", "empty name"),
        (&["--help@1"], "--help@1", "starts with no letter or digit"),
        (&["a rule@1"], "a rule@1", "' ' in its name"),
        (&["a-rule@1@2"], "a-rule@1@2", "'@' in its version"),
        (&[long.as_str()], long.as_str(), "201 characters"),
        (
            &["a-rule@1", "a-rule@2"],
            "a-rule@2",
            "second rule of the name",
        ),
    ] {
        let reason = refused_whole(&world, &naming("one", rules))?;
        ensure!(
            reason.contains(&format!("{named:?}")) && reason.contains(wrong),
            "the refusal names not the rule {named} and what is wrong with it: {reason}"
        );
    }
    let many: Vec<String> = (0..101).map(|n| format!("rule-{n}@1")).collect();
    let many: Vec<&str> = many.iter().map(String::as_str).collect();
    let reason = refused_whole(&world, &naming("one", &many))?;
    ensure!(
        reason.contains("101 rules") && reason.contains("rule-100@1"),
        "the refusal names not the rules past the most: {reason}"
    );
    launched(&world.engine.launch(&naming("one", &many[..100]))).map(drop)
}

/// launching's "A rule that holds a start's secret".
fn a_rule_that_holds_a_secret(_: &()) -> Outcome {
    let world = ruled();
    launched(&world.engine.launch(&naming("one", &[])))?;
    let secret = world
        .held(&World::id("fix", "one"))
        .and_then(|held| held.stages.first()?.start.clone())
        .map(|start| start.secret.0)
        .ok_or("the first fix has no start")?;
    let asked = Launch {
        rules: vec![format!("a-rule@{secret}")],
        ..naming("two", &[])
    };
    let reason = refused_whole(&world, &asked)?;
    ensure!(
        !reason.contains(&secret) && reason.contains("the rules of two"),
        "the refusal repeats the secret or names not the rules: {reason}"
    );
    let brief = Launch {
        brief: Some(format!("keep {secret}")),
        ..naming("two", &[])
    };
    ensure_eq!(
        reason.replace("the rules of two", "the brief of two"),
        refused_whole(&world, &brief)?,
        "the refusal beside a brief's"
    );
    Ok(())
}

/// launching's "A repository with no command".
fn a_repository_with_no_command(_: &()) -> Outcome {
    let world = World::new();
    let asked = naming("one", &["a-rule@1"]);
    let reason = refused_whole(&world, &asked)?;
    ensure!(reason.contains("rules.one"), "the refusal: {reason}");
    world.kinds.unreadable_rules(REPOSITORY, "no such revision");
    let reason = refused_whole(&world, &asked)?;
    ensure!(
        reason.contains("rules.one") && reason.contains("no such revision"),
        "the refusal of a command that cannot be read: {reason}"
    );
    launched(&world.engine.launch(&naming("one", &[])))?;
    ensure_eq!(commands(&world), 0, "commands run");
    Ok(())
}

/// The text of `b-rule@2`: several lines, a part that a prompt fills, and
/// a last line break.
const B_TEXT: &str = "# B rule\n\n  Keep `{{words}}` and `{{brief}}` as written.\n\ttabbed \n";

/// The text of `a-rule@1`, with no last line break.
const A_TEXT: &str = "A rule,\nof two lines";

/// [`ruled`], its command printing `b-rule@2` and `a-rule@1`.
fn answering() -> World {
    let world = ruled();
    world.place.set_answer("b-rule@2", B_TEXT);
    world.place.set_answer("a-rule@1", A_TEXT);
    world
}

/// The rules as a prompt gives them, by each one's name and text.
fn block(rules: &[(&str, &str)]) -> String {
    let mut text = "The rules that this work must keep, each whole as this repository keeps it. You hold them from here on. To read one again later, run `rules print <name>@<version>`.\n\n".to_string();
    for (at, (rule, whole)) in rules.iter().enumerate() {
        let ends = if whole.ends_with('\n') { "\n" } else { "\n\n" };
        let (n, of) = (at + 1, rules.len());
        text.push_str(&format!(
            "=== Rule {n} of {of}: {rule} ===\n\n{whole}{ends}"
        ));
    }
    text + "=== End of the rules ==="
}

/// The prompt that start `n` of the fix `name`'s code was opened with.
fn prompt_of(world: &World, name: &str, n: u32) -> Result<String, String> {
    let identity = World::identity("fix", name, "code", n);
    let text = world
        .prompt(&World::id("fix", name), &identity)
        .ok_or_else(|| format!("{identity} was not started"))?;
    ensure_eq!(
        world.terminal.sent_to(&identity).first().cloned(),
        Some(text.clone()),
        "what its agent was sent"
    );
    Ok(text)
}

/// `prompt` with `rules` taken out from where they stand after the brief
/// `x`, or why they do not stand there once.
fn without(prompt: &str, rules: &str) -> Result<String, String> {
    let stands = format!("x\n\n{rules}");
    ensure_eq!(
        prompt.matches(&stands).count(),
        1,
        format!("the rules after the brief of {prompt:?}")
    );
    Ok(prompt.replacen(&stands, "x", 1))
}

/// piece-rules' "Two rules after the brief".
fn each_text_after_the_brief(_: &()) -> Outcome {
    let world = answering();
    launched(
        &world
            .engine
            .launch(&naming("one", &["b-rule@2", "a-rule@1"])),
    )?;
    launched(&world.engine.launch(&naming("two", &[])))?;
    let rules = block(&[("b-rule@2", B_TEXT), ("a-rule@1", A_TEXT)]);
    ensure_eq!(
        without(&prompt_of(&world, "one", 1)?, &rules)?,
        prompt_of(&world, "two", 1)?.replace("two", "one"),
        "the rest of the prompt"
    );
    let at = World::id("fix", "one");
    ensure_eq!(
        world.place.log.of("answer"),
        vec![
            format!("answer {at} rules print b-rule@2"),
            format!("answer {at} rules print a-rule@1"),
        ],
        "the commands run"
    );
    Ok(())
}

/// The name of each stage of the place `id` that started, with the prompt
/// that its newest agent got.
fn started(world: &World, id: &PlaceId) -> Vec<(String, String)> {
    let held = world.held(id).map(|held| held.stages).unwrap_or_default();
    held.into_iter()
        .filter_map(|stage| Some((stage.name, stage.start?.prompt.text)))
        .collect()
}

/// The place `id`'s agent commits what its stage delivers, and the place
/// settles until its next stage starts.
fn delivers(world: &World, id: &PlaceId, branch: &str, path: &str) {
    world.settle(id);
    world.commit(branch, &[path]);
    world.settle(id);
    world.settle(id);
}

/// piece-rules' "A change's proposal and its verify hold them, and its
/// apply does not".
fn only_a_stage_that_asks(_: &()) -> Outcome {
    let world = answering();
    let commits = |name: &str, prompt: &str| stage(name, Some(Deliverable::Commits), prompt);
    let stages = vec![
        asking(commits("propose", "Plan it.\n\n{{brief}}\n\nWrite it.")),
        commits("apply", "Do what the tasks say."),
        asking(commits("verify", "Judge the work.")),
    ];
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("plan", false, stages)]);
    let asked = Launch {
        kind: "plan".into(),
        ..naming("one", &["b-rule@2", "a-rule@1"])
    };
    launched(&world.engine.launch(&asked))?;
    let id = World::id("plan", "one");
    let rules = block(&[("b-rule@2", B_TEXT), ("a-rule@1", A_TEXT)]);
    ensure_eq!(commands(&world), 2, "the commands for propose");
    for rule in ["b-rule@2", "a-rule@1"] {
        world.place.fail_answer(rule, NO_CLAIM);
    }
    delivers(&world, &id, "plan/one", "plan.md");
    let texts = started(&world, &id);
    ensure_eq!(texts.len(), 2, "the stages started once propose delivered");
    without(&texts[0].1, &rules)?;
    let (name, apply) = &texts[1];
    ensure_eq!(name.as_str(), "apply", "the stage that does not ask");
    ensure!(
        apply.starts_with("Do what the tasks say.") && !apply.contains("ule"),
        "apply's prompt has a word on rules: {apply}"
    );
    ensure_eq!(commands(&world), 2, "the commands once apply started");
    match world.engine().prompt(&id, "apply") {
        Answer::Prompt { text, .. } => {
            ensure!(!text.contains("ule"), "flume prompt of apply: {text}")
        }
        other => return Err(format!("the prompt of apply answered {other:?}")),
    }
    world.place.set_answer("b-rule@2", B_TEXT);
    world.place.set_answer("a-rule@1", A_TEXT);
    delivers(&world, &id, "plan/one", "work.rs");
    let texts = started(&world, &id);
    ensure_eq!(texts.len(), 3, "the stages started once apply delivered");
    ensure!(
        texts[2]
            .1
            .starts_with(&format!("{rules}\n\nJudge the work.")),
        "verify's prompt: {}",
        texts[2].1
    );
    ensure_eq!(commands(&world), 4, "the commands for propose and verify");
    Ok(())
}

/// piece-rules' "A statechart's stages".
fn a_statecharts_stage_asks(_: &()) -> Outcome {
    const TWO: &str = r#"[kinds.plan]
title = "Plan"
lands = false

[kinds.plan.regions.main]
initial = "first"

[kinds.plan.regions.main.states.first]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "second" }]

[kinds.plan.regions.main.states.second]
machine = "stage"
transitions = [{ when = { final = "passed" }, to = "done" }]

[kinds.plan.regions.main.states.done]
final = true
"#;
    let world = answering();
    let commits = |work_rules, prompt| ChartStage {
        work_rules,
        ..chart_stage(listed(1), Deliverable::Commits, prompt)
    };
    let stages = vec![
        ("main.first", commits(true, "Plan it.\n\n{{brief}}")),
        ("main.second", commits(false, "Do what the tasks say.")),
    ];
    world
        .kinds
        .set_kinds(REPOSITORY, vec![chart_kind("plan", TWO, stages)]);
    let asked = Launch {
        kind: "plan".into(),
        ..naming("one", &["a-rule@1"])
    };
    launched(&world.engine.launch(&asked))?;
    let id = World::id("plan", "one");
    delivers(&world, &id, "plan/one", "plan.md");
    let texts = started(&world, &id);
    ensure_eq!(texts.len(), 2, "the stages started");
    without(&texts[0].1, &block(&[("a-rule@1", A_TEXT)]))?;
    ensure!(
        texts[1].1.starts_with("Do what the tasks say.") && !texts[1].1.contains("ule"),
        "the second's prompt has a word on rules: {}",
        texts[1].1
    );
    ensure_eq!(commands(&world), 1, "the commands run");
    Ok(())
}

/// piece-rules' "A stage that does not ask for the brief".
fn a_stage_with_no_brief(_: &()) -> Outcome {
    let world = answering();
    let code = stage(
        "code",
        Some(Deliverable::Commits),
        "Mend {{name}}.\n\n{{needs}}",
    );
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("mend", false, vec![asking(code)])]);
    for (name, rules) in [("one", vec!["a-rule@1".to_string()]), ("two", vec![])] {
        let asked = Launch {
            rules,
            ..launch("mend", name, None)
        };
        launched(&world.engine.launch(&asked))?;
    }
    let prompt = |name: &str| {
        let identity = World::identity("mend", name, "code", 1);
        world
            .prompt(&World::id("mend", name), &identity)
            .ok_or_else(|| format!("{identity} was not started"))
    };
    ensure_eq!(
        prompt("one")?,
        format!(
            "{}\n\n{}",
            block(&[("a-rule@1", A_TEXT)]),
            prompt("two")?.replace("two", "one")
        ),
        "the prompt"
    );
    Ok(())
}

/// piece-rules' "A launch that names none".
fn a_launch_with_none(_: &()) -> Outcome {
    let world = answering();
    launched(&world.engine.launch(&naming("one", &[])))?;
    let prompt = prompt_of(&world, "one", 1)?;
    ensure!(
        !prompt.contains("ule"),
        "the prompt has a word on rules: {prompt}"
    );
    ensure_eq!(commands(&world), 0, "the commands run");
    Ok(())
}

/// piece-rules' "A retry reads them again".
fn each_fresh_start_reads_them(_: &()) -> Outcome {
    let world = answering();
    launched(&world.engine.launch(&naming("one", &["a-rule@1"])))?;
    let id = World::id("fix", "one");
    let first = block(&[("a-rule@1", A_TEXT)]);
    without(&prompt_of(&world, "one", 1)?, &first)?;
    world.place.set_answer("a-rule@1", "Another text.\n");
    world.terminal.set_state(
        &World::identity("fix", "one", "code", 1),
        AgentState::Stopped,
    );
    let retried = world.engine().retry(&id, Retry::Current, None, true);
    if let Some(reason) = retried.refusal() {
        return Err(format!("the retry was refused: {reason}"));
    }
    world.settle(&id);
    let second = prompt_of(&world, "one", 2)?;
    without(&second, &block(&[("a-rule@1", "Another text.\n")]))?;
    ensure!(!second.contains(A_TEXT), "the first text stands: {second}");
    ensure_eq!(commands(&world), 2, "the commands of two starts");
    Ok(())
}

/// piece-rules' "A conversation that goes on".
fn a_carried_start_reads_none(_: &()) -> Outcome {
    let world = answering();
    fill_first_at_homes(&world);
    let session = "s-1".to_string();
    world
        .agent
        .carry_to(&home("work-2"), Carry::Yes { session });
    let asked = Launch {
        intent: Some("one".into()),
        ..naming("one", &["a-rule@1"])
    };
    launched(&world.engine.launch(&asked))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    stops_at_limit(&world, "one", 1, Some(world.host.now() + 3600));
    world.place.fail_answer("a-rule@1", "the store is gone");
    world.settle(&id);
    let held = world.held(&id).ok_or("no held state")?;
    let start = held.stages[0].start.as_ref().ok_or("no start")?;
    ensure_eq!(
        (start.n, start.start_record.session.as_deref()),
        (2, Some("s-1")),
        "the start that carries the conversation"
    );
    ensure!(
        !start.prompt.text.contains("=== "),
        "its prompt holds a rule: {}",
        start.prompt.text
    );
    ensure_eq!(commands(&world), 1, "the commands run");
    Ok(())
}

/// piece-rules' "Another place starts while a rule is read".
fn a_slow_read(_: &()) -> Outcome {
    let world = answering();
    world.host.set_bound(Some(2));
    let gate = world.place.hold_answers();
    let opened = || world.terminal.log.count("open");
    let pause = || std::thread::sleep(std::time::Duration::from_millis(5));
    let (second, during, first) = std::thread::scope(|scope| {
        let first = scope.spawn(|| world.engine().launch(&naming("one", &["a-rule@1"])));
        while gate.waiting() == 0 && !first.is_finished() {
            pause();
        }
        let second = scope.spawn(|| world.engine().launch(&naming("two", &[])));
        // A second launch that the read held would never end before the gate.
        let mut turns = 0;
        while !second.is_finished() && turns < 2000 {
            pause();
            turns += 1;
        }
        let during = (gate.waiting(), opened(), second.is_finished());
        gate.open();
        (second.join(), during, first.join())
    });
    ensure_eq!(
        during,
        (1, 1, true),
        "the reads, the agents and the second launch"
    );
    launched(&second.map_err(|_| "the second launch panicked")?)?;
    launched(&first.map_err(|_| "the first launch panicked")?)?;
    ensure_eq!(opened(), 2, "the agents once the command answered");
    prompt_of(&world, "two", 1)?;
    without(
        &prompt_of(&world, "one", 1)?,
        &block(&[("a-rule@1", A_TEXT)]),
    )
    .map(drop)
}

/// What holds the fix `name`'s code stage, which waits with no agent.
fn waits_on(world: &World, name: &str) -> Result<RoomWanted, String> {
    let id = World::id("fix", name);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::WaitingForRoom),
        format!("{name}'s code")
    );
    match world.engine().status(None) {
        Answer::Status { host, .. } => host
            .queue
            .into_iter()
            .find(|queued| queued.place == id)
            .map(|queued| queued.wants)
            .ok_or_else(|| format!("the queue holds not {name}")),
        other => Err(format!("status answered {other:?}")),
    }
}

/// The rule `b-rule@2`, unread for `why`.
fn b_rule(why: &str) -> RoomWanted {
    RoomWanted::Rule {
        rule: "b-rule@2".into(),
        why: why.into(),
    }
}

const NO_CLAIM: &str = "no claim has the name b-rule";

/// piece-rules' "A rule that fails", and launching's "A rule that cannot be
/// read is no refusal".
fn a_stage_waits_on_a_rule(_: &()) -> Outcome {
    let world = answering();
    world.host.set_bound(Some(1));
    world.place.fail_answer("b-rule@2", NO_CLAIM);
    launched(
        &world
            .engine
            .launch(&naming("one", &["a-rule@1", "b-rule@2"])),
    )?;
    ensure_eq!(waits_on(&world, "one")?, b_rule(NO_CLAIM), "what holds it");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    launched(&world.engine.launch(&naming("two", &[])))?;
    prompt_of(&world, "two", 1)?;
    ensure_eq!(
        waits_on(&world, "one")?,
        b_rule(NO_CLAIM),
        "what holds it after"
    );
    Ok(())
}

/// piece-rules' "A command that prints nothing".
fn an_empty_text(_: &()) -> Outcome {
    let world = answering();
    world.place.set_answer("b-rule@2", " \n\t\n");
    launched(&world.engine.launch(&naming("one", &["b-rule@2"])))?;
    ensure_eq!(
        waits_on(&world, "one")?,
        b_rule("the command printed nothing for the rule"),
        "what holds it"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    Ok(())
}

/// piece-rules' "The rule can be read again".
fn the_stage_starts_once_each_is_read(_: &()) -> Outcome {
    let world = answering();
    world.place.fail_answer("b-rule@2", NO_CLAIM);
    launched(
        &world
            .engine
            .launch(&naming("one", &["b-rule@2", "a-rule@1"])),
    )?;
    ensure_eq!(
        commands(&world),
        1,
        "the commands up to the first that fails"
    );
    world.host.advance(30);
    world.engine().settle(None);
    ensure_eq!(commands(&world), 1, "the commands 30 seconds after");
    ensure_eq!(waits_on(&world, "one")?, b_rule(NO_CLAIM), "what holds it");
    world.place.set_answer("b-rule@2", B_TEXT);
    world.host.advance(30);
    world.engine().settle(None);
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    let rules = block(&[("b-rule@2", B_TEXT), ("a-rule@1", A_TEXT)]);
    without(&prompt_of(&world, "one", 1)?, &rules)?;
    ensure_eq!(commands(&world), 3, "the commands of both reads");
    Ok(())
}

/// piece-rules' "flume host starts again".
fn a_restart_reads_them_again(_: &()) -> Outcome {
    let world = answering();
    world.place.fail_answer("b-rule@2", NO_CLAIM);
    launched(&world.engine.launch(&naming("one", &["b-rule@2"])))?;
    waits_on(&world, "one")?;
    world.place.set_answer("b-rule@2", B_TEXT);
    world.restart();
    world.engine().settle(None);
    without(
        &prompt_of(&world, "one", 1)?,
        &block(&[("b-rule@2", B_TEXT)]),
    )
    .map(drop)
}

/// host-queue's "A rule before room".
fn an_unread_rule_before_room(_: &()) -> Outcome {
    let world = answering();
    world.host.set_bound(Some(1));
    world.place.fail_answer("b-rule@2", NO_CLAIM);
    launched(&world.engine.launch(&naming("one", &["b-rule@2"])))?;
    launched(&world.engine.launch(&naming("two", &[])))?;
    ensure_eq!(world.queue_running(), 1, "the host's agents");
    ensure_eq!(waits_on(&world, "one")?, b_rule(NO_CLAIM), "what holds it");
    // The host has no room, so the read waits for it past its minute.
    world.host.advance(60);
    world.engine().settle(None);
    ensure_eq!(commands(&world), 1, "the commands on a full host");
    Ok(())
}

/// piece-rules' "The prompt of a place with rules".
fn flume_prompt_shows_them(_: &()) -> Outcome {
    let world = answering();
    launched(&world.engine.launch(&naming("one", &["b-rule@2"])))?;
    let id = World::id("fix", "one");
    let before = world.written();
    match world.engine().prompt(&id, "code") {
        Answer::Prompt { text, .. } => without(&text, &block(&[("b-rule@2", B_TEXT)]))?,
        other => return Err(format!("the prompt answered {other:?}")),
    };
    world.place.fail_answer("b-rule@2", NO_CLAIM);
    let reason = refused(&world.engine().prompt(&id, "code"))?;
    ensure!(
        reason.contains("b-rule@2") && reason.contains(NO_CLAIM),
        "the refusal names not the rule and why: {reason}"
    );
    ensure_eq!(world.written(), before, "what the two wrote");
    Ok(())
}

/// place-status's "Rules in status".
fn status_names_them(_: &()) -> Outcome {
    let world = answering();
    let rules = ["b-rule@2", "a-rule@1"];
    launched(&world.engine.launch(&naming("one", &rules)))?;
    launched(&world.engine.launch(&naming("two", &[])))?;
    let ran = commands(&world);
    let given = |name: &str| Ok::<_, String>(world.status(&World::id("fix", name))?.rules);
    ensure_eq!(given("one")?, rules, "the first place's rules");
    ensure_eq!(given("two")?, Vec::<String>::new(), "the second's");
    ensure_eq!(commands(&world), ran, "the commands that status ran");
    Ok(())
}

/// base-places' "A fix of a bolt with rules".
fn a_bolts_fix_gets_them(_: &()) -> Outcome {
    let world = answering();
    let mut asks = mend();
    asks.stages[0].work_rules = true;
    world
        .kinds
        .set_kinds(REPOSITORY, vec![train_naming("mend", None), asks]);
    let asked = Launch {
        rules: vec!["a-rule@1".into()],
        ..launch("train", "spring", None)
    };
    launched(&world.engine.launch(&asked))?;
    ensure_eq!(commands(&world), 0, "the commands of a place with no agent");
    let failed = flume_fakes::Plan::Fail("the check test failed on main".into());
    world.queue.plan_submits(vec![failed]);
    retry_submission(&world, &World::id("train", "spring"))?;
    world.engine().settle(None);
    let fix = mend_fix(1);
    let held = world.held(&fix).ok_or("no fix was launched")?;
    ensure_eq!(held.place.rules, asked.rules, "the fix's rules");
    let brief = held.place.brief.ok_or("the fix has no brief")?;
    let prompt = world
        .prompt(&fix, &World::identity("mend", "spring-1", "code", 1))
        .ok_or("the fix's code was not started")?;
    let due = format!("{brief}\n\n{}", block(&[("a-rule@1", A_TEXT)]));
    ensure!(prompt.starts_with(&due), "the fix's prompt: {prompt}");
    Ok(())
}
