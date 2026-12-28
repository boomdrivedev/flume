//! The rules that a launch names for its work: kept with the place as
//! given, named by status, and a launch whose rules cannot stand refused
//! with nothing made. A source of a stage's context gets their names
//! (a-plan-and-a-brief-name-each-rule-that-their-work-must-keep,
//! a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).

use super::base_places::{mend, mend_fix, retry_submission, train_naming};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::Answer;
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

/// A world whose `fix` has one stage, which starts with its brief.
fn ruled() -> World {
    let world = World::new();
    let code = Stage {
        context: Some(vec![ContextEntry::Name("brief".into())]),
        ..stage(
            "code",
            Some(Deliverable::Commits),
            "Fix {{name}}.\n\nCommit it.\n\n{{needs}}",
        )
    };
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("fix", false, vec![code])]);
    world
}

/// The fix named `name` launched with the brief `x` and `rules`.
fn naming(name: &str, rules: &[&str]) -> Launch {
    Launch {
        rules: rules.iter().map(|rule| rule.to_string()).collect(),
        ..launch("fix", name, Some("x"))
    }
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

/// place-status's "Rules in status".
fn status_names_them(_: &()) -> Outcome {
    let world = World::new();
    let code = Stage {
        context: Some(vec![ContextEntry::Name("store".into())]),
        ..stage("code", Some(Deliverable::Commits), "Fix it.\n\n{{needs}}")
    };
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("fix", false, vec![code])]);
    world
        .kinds
        .set_command_source(REPOSITORY, "store", &["rules", "print"]);
    world.place.set_answer("print", "A rule.");
    let rules = ["b-rule@2", "a-rule@1"];
    launched(&world.engine.launch(&naming("one", &rules)))?;
    launched(&world.engine.launch(&naming("two", &[])))?;
    let commands = || world.place.log.count("answer");
    let ran = commands();
    ensure_eq!(ran, 2, "the commands of the two starts");
    let given = |name: &str| Ok::<_, String>(world.status(&World::id("fix", name))?.rules);
    ensure_eq!(given("one")?, rules, "the first place's rules");
    ensure_eq!(given("two")?, Vec::<String>::new(), "the second's");
    ensure_eq!(commands(), ran, "the commands that status ran");
    Ok(())
}

/// base-places' "A fix of a bolt with rules".
fn a_bolts_fix_gets_them(_: &()) -> Outcome {
    let world = World::new();
    let mut asks = mend();
    asks.stages[0].prompt = "Mend it.".into();
    asks.stages[0].context = Some(vec![
        ContextEntry::Name("brief".into()),
        ContextEntry::Name("store".into()),
    ]);
    world
        .kinds
        .set_kinds(REPOSITORY, vec![train_naming("mend", None), asks]);
    world
        .kinds
        .set_command_source(REPOSITORY, "store", &["rules", "print"]);
    world.place.set_answer_to("a-rule@1", "A rule.");
    let asked = Launch {
        rules: vec!["a-rule@1".into()],
        ..launch("train", "spring", None)
    };
    launched(&world.engine.launch(&asked))?;
    ensure_eq!(
        world.place.log.count("answer"),
        0,
        "the commands of a place with no agent"
    );
    let failed = flume_fakes::Plan::Fail("the check test failed on main".into());
    world.queue.plan_submits(vec![failed]);
    retry_submission(&world, &World::id("train", "spring"))?;
    world.engine().settle(None);
    let fix = mend_fix(1);
    let held = world.held(&fix).ok_or("no fix was launched")?;
    ensure_eq!(held.place.rules, asked.rules, "the fix's rules");
    let brief = held.place.brief.ok_or("the fix has no brief")?;
    let start = held.stages[0].start.as_ref().ok_or("no start of the fix")?;
    ensure_eq!(
        start.standing.clone().and_then(|standing| standing.text),
        Some(format!("{brief}\n\n---\n\nA rule.")),
        "what the fix's agent starts with"
    );
    Ok(())
}
