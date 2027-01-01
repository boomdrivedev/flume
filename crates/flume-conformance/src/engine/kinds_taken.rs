//! The kinds that a host's settings take, `[host] kinds`, judged for each
//! way that a kind starts: an offer, a launch by hand, a role's run, a base
//! place's fixes, and each start and resume of a place that is older than
//! the setting (a-launch-is-offered-only-to-hosts-that-can-take-it).

use super::account_pools::host;
use super::base_places::{
    main_moves_against, mend, mend_fix, spring_mended, train_naming, waiting_words,
};
use super::hibernation::{hibernated_talk, taken};
use super::kind_sources::{holds, host_locks};
use super::role_waking::{planner_run, PLANNER};
use super::world::*;
use crate::seams::kinds::{entry, hash_of};
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::Retry;
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "kinds taken: an_offer_of_a_kind_the_settings_do_not_take_is_declined: a kind named with its source before the clone is looked for, and a bare name by what it resolves to, each once as `kind` in the settings' words, and the same lease is taken once the settings take the kind",
            cites: &["4", "102"],
            run: an_offer_of_a_kind_the_settings_do_not_take_is_declined,
        },
        Scenario {
            name: "kinds taken: a_kind_added_tomorrow_under_each_form: a kind that no list names is refused under `only` and launched under `except`, and a kind that is named the other way about",
            cites: &["4"],
            run: a_kind_added_tomorrow_under_each_form,
        },
        Scenario {
            name: "kinds taken: a_repositorys_kind_is_not_its_namesake: a repository that declares a kind of the name of flume's own is judged by the identity that the name resolved to",
            cites: &["4"],
            run: a_repositorys_kind_is_not_its_namesake,
        },
        Scenario {
            name: "kinds taken: a_locked_kind_the_settings_do_not_take_is_refused: a repository's lock and the host's do not have the host take a kind that its settings do not",
            cites: &["4"],
            run: a_locked_kind_the_settings_do_not_take_is_refused,
        },
        Scenario {
            name: "kinds taken: a_roles_run_of_a_kind_not_taken_is_not_launched: the wake is refused in the settings' words and makes nothing",
            cites: &["4"],
            run: a_roles_run_of_a_kind_not_taken_is_not_launched,
        },
        Scenario {
            name: "kinds taken: a_base_places_fixes_are_judged: a base place whose fixes are not taken is refused, and a fix that an older base place asks for is refused with the settings' words, which its caller reads",
            cites: &["4"],
            run: a_base_places_fixes_are_judged,
        },
        Scenario {
            name: "kinds taken: an_older_places_next_start_is_refused_and_keeps_its_work: a place launched before the setting starts no agent, says why, keeps its branch and its worktree, and goes on at a retry once the settings take its kind",
            cites: &["27", "32"],
            run: an_older_places_next_start_is_refused_and_keeps_its_work,
        },
        Scenario {
            name: "kinds taken: an_older_places_resume_is_refused: a conversation that hibernated before the setting is not resumed, and goes on in its session once the settings take its kind",
            cites: &["27", "32"],
            run: an_older_places_resume_is_refused,
        },
        Scenario {
            name: "kinds taken: an_older_places_setup_is_not_run_again: a retry of a place whose readiness failed before the setting runs no step of it",
            cites: &["27", "32"],
            run: an_older_places_setup_is_not_run_again,
        },
        Scenario {
            name: "kinds taken: an_entry_with_a_version_is_judged_by_the_version_that_a_name_resolves_to: the version that the locks choose is refused under `only` of another and under `except` of it, an offer's too, the words naming both versions where they differ",
            cites: &["4", "102"],
            run: an_entry_with_a_version_is_judged_by_the_version_that_a_name_resolves_to,
        },
        Scenario {
            name: "kinds taken: an_older_places_version_is_judged_at_its_next_start_and_resume: a place whose version the settings left out starts and resumes no stage, and goes on once an entry names it",
            cites: &["27", "32"],
            run: an_older_places_version_is_judged_at_its_next_start_and_resume,
        },
        Scenario {
            name: "kinds taken: status_says_once_which_kinds_the_host_takes: the host's part gives the settings' words, none where they take every kind, and a repository's part refuses each kind that is not taken",
            cites: &["4"],
            run: status_says_once_which_kinds_the_host_takes,
        },
        Scenario {
            name: "kinds taken: Status says the host's name: the system's as not kept, then the one that its attach kept, each as every other act names the host",
            cites: &["4"],
            run: status_says_the_hosts_name,
        },
    ]
}

/// The kinds `spelled`, each `<source>/<name>` or `<source>/<name>@<version>`, as the host's settings list
/// them.
fn listed(spelled: &[&str]) -> Vec<KindNamed> {
    let named = |spelled: &&str| {
        let (source, rest) = spelled.split_once('/').expect("a source and a name");
        let (name, version) = match rest.split_once('@') {
            Some((name, version)) => (name, Some(version.parse().expect("a version"))),
            None => (rest, None),
        };
        KindNamed {
            source: Some(source.into()),
            name: name.into(),
            version,
            spelled: spelled.to_string(),
        }
    };
    spelled.iter().map(named).collect()
}

fn only(world: &World, kinds: &[&str]) {
    world.host.set_kinds_taken(KindsTaken::Only(listed(kinds)));
}

fn except(world: &World, kinds: &[&str]) {
    world
        .host
        .set_kinds_taken(KindsTaken::Except(listed(kinds)));
}

fn every(world: &World) {
    world.host.set_kinds_taken(KindsTaken::Every);
}

const ONLY_APPLY: &str = "this computer's settings take only timber/apply";

/// A kind of the repository's own named `name`, of one stage.
fn own_kind(name: &str) -> Kind {
    Kind {
        name: name.into(),
        branch_prefix: name.into(),
        ..mend()
    }
}

fn an_offer_of_a_kind_the_settings_do_not_take_is_declined(_: &()) -> Outcome {
    let world = World::new();
    except(&world, &["timber/apply"]);
    let until = world.host.now() + 30 * 60;
    // No clone is here: the settings are read first.
    let mut sourced = Offer::new("launch-sourced", 1, until);
    sourced.repository = "acme/gone".into();
    sourced.kind = "timber/apply".into();
    world.bring_offer(&sourced);
    world.decide_offers()?;
    world.keep_clone();
    only(&world, &["timber/apply"]);
    // `fix` is flume's own once it resolves.
    let bare = Offer::new("launch-bare", 1, until);
    world.bring_offer(&bare);
    world.decide_offers()?;
    world.decide_offers()?;
    let mut declines: Vec<(String, String, String)> = world
        .declines()
        .into_iter()
        .map(|(launch, _, _, lack, words)| (launch, lack, words))
        .collect();
    declines.sort();
    let named: Vec<(&str, &str)> = declines
        .iter()
        .map(|(launch, lack, _)| (launch.as_str(), lack.as_str()))
        .collect();
    // Under `only`, the first offer's kind is taken and its clone lacks.
    ensure_eq!(
        named,
        vec![
            ("launch-bare", "kind"),
            ("launch-sourced", "kind"),
            ("launch-sourced", "repository"),
        ],
        "the declines"
    );
    let only_words = &declines[0].2;
    ensure!(
        only_words.starts_with(&format!("{ONLY_APPLY}. ")),
        "the words under `only`: {only_words}"
    );
    let no_words = &declines[1].2;
    ensure!(
        no_words.starts_with("this computer's settings take no timber/apply. "),
        "the words under `except`: {no_words}"
    );
    let logged = world.host.logged.calls();
    ensure!(
        !logged.iter().any(|line| line.contains("lacking its kind")),
        "the log names a lack: {logged:?}"
    );
    ensure_eq!(world.takes(), vec![], "the takes");
    every(&world);
    world.decide_offers()?;
    let takes = world.takes();
    ensure!(
        matches!(takes.as_slice(), [(launch, 1, ..)] if launch == "launch-bare"),
        "the takes once the settings take the kind: {takes:?}"
    );
    Ok(())
}

fn a_kind_added_tomorrow_under_each_form(_: &()) -> Outcome {
    let world = World::new();
    only(&world, &["repo/mend"]);
    let mended = launch("mend", "one", Some("x"));
    let tomorrow = launch("later", "one", Some("x"));
    world
        .kinds
        .set_kinds(REPOSITORY, vec![mend(), own_kind("later")]);
    let words = refused(&world.engine.launch(&tomorrow))?;
    ensure_eq!(
        words.as_str(),
        "this computer's settings take only repo/mend",
        "the refusal under `only`"
    );
    ensure_eq!(world.place.log.count("make"), 0, "makes");
    launched(&world.engine.launch(&mended))?;

    except(&world, &["repo/mend"]);
    launched(&world.engine.launch(&tomorrow))?;
    let words = refused(&world.engine.launch(&launch("mend", "two", Some("x"))))?;
    ensure_eq!(
        words.as_str(),
        "this computer's settings take no repo/mend",
        "the refusal under `except`"
    );
    ensure_eq!(world.place.log.count("make"), 2, "makes");
    Ok(())
}

fn a_repositorys_kind_is_not_its_namesake(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![own_kind("fix")]);
    only(&world, &["flume/fix"]);
    let words = refused(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure!(
        words.contains("take only flume/fix"),
        "the refusal: {words}"
    );
    launched(&world.engine.launch(&launch("flume/fix", "one", Some("x"))))?;
    Ok(())
}

fn a_locked_kind_the_settings_do_not_take_is_refused(_: &()) -> Outcome {
    let world = World::new();
    holds(&world, "acme", "/kinds/acme", &[("review", 1, '1')]);
    let locked = || vec![entry("acme", "review", 1, &hash_of('1'))];
    host_locks(&world, locked());
    world.kinds.set_lock(REPOSITORY, locked());
    except(&world, &["acme/review"]);
    for kind in ["acme/review", "acme/review@1"] {
        let words = refused(&world.engine.launch(&launch(kind, "one", Some("x"))))?;
        ensure_eq!(
            words.as_str(),
            "this computer's settings take no acme/review",
            kind
        );
    }
    every(&world);
    launched(
        &world
            .engine
            .launch(&launch("acme/review@1", "one", Some("x"))),
    )?;
    Ok(())
}

fn a_roles_run_of_a_kind_not_taken_is_not_launched(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(REPOSITORY, vec![own_kind("turn")]);
    world.host.set_stream("east", Some(Stream::default()));
    let run = planner_run(None, Some("Plan the next unit."));
    world.host.set_role(PLANNER, Some(run));
    only(&world, &["timber/apply"]);
    let words = refused(&world.engine.wake(PLANNER))?;
    ensure!(words.contains(ONLY_APPLY), "the refusal: {words}");
    ensure_eq!(world.place.log.count("make"), 0, "makes");
    ensure!(world.store.places().is_empty(), "a place is held");
    Ok(())
}

fn a_base_places_fixes_are_judged(_: &()) -> Outcome {
    let no_mend = "this computer's settings take no repo/mend";
    let world = World::new();
    world
        .kinds
        .set_kinds(REPOSITORY, vec![train_naming("mend", None), mend()]);
    except(&world, &["repo/mend"]);
    let words = refused(&world.engine.launch(&launch("train", "spring", None)))?;
    ensure!(
        words.contains("the kind of its fixes") && words.contains(no_mend),
        "the base place's refusal: {words}"
    );

    let world = World::new();
    let spring = spring_mended(&world, None)?;
    except(&world, &["repo/mend"]);
    main_moves_against(&world)?;
    ensure!(world.held(&mend_fix(1)).is_none(), "the fix was launched");
    let words = waiting_words(&world, &spring)?;
    ensure!(words.contains(no_mend), "what the caller reads: {words}");
    Ok(())
}

fn an_older_places_next_start_is_refused_and_keeps_its_work(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    let id = World::id("fix", "one");
    taken(&world.engine().stop(&id, true))?;
    let work = world.commit("fix/one", &["src/lib.rs"]);
    only(&world, &["timber/apply"]);
    world.terminal.log.clear();
    let retry = || {
        world
            .engine()
            .retry(&id, Retry::Stage("code".into()), None, false)
    };
    let words = refused(&retry())?;
    ensure!(words.contains(ONLY_APPLY), "the retry's refusal: {words}");
    let status = world.status(&id)?;
    ensure_eq!(status.stages[0].state, StageState::Refused, "code");
    ensure_eq!(
        status.stages[0].refused_setting.as_deref(),
        Some(ONLY_APPLY),
        "why, in status"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    world.settle(&id);
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "fix/one"),
        Some(work),
        "the branch"
    );
    ensure_eq!(world.place.log.count("remove"), 0, "worktrees removed");
    ensure_eq!(
        world.held(&id).ok_or("the place is gone")?.phase,
        Phase::Live,
        "the place"
    );
    every(&world);
    taken(&retry())?;
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened then");
    Ok(())
}

fn an_older_places_resume_is_refused(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = hibernated_talk(&world, "one")?;
    only(&world, &["timber/apply"]);
    world.terminal.log.clear();
    let words = refused(&world.engine().resume(&id))?;
    ensure!(words.contains(ONLY_APPLY), "the resume's refusal: {words}");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::Refused),
        "talk"
    );
    every(&world);
    taken(
        &world
            .engine()
            .retry(&id, Retry::Stage("talk".into()), None, false),
    )?;
    let held = world.held(&id).ok_or("the place is gone")?;
    let start = held.stages[0].start.as_ref().ok_or("talk has no start")?;
    ensure_eq!(
        (start.identity.start, start.identity.resume),
        (1, 1),
        "the start that goes on in the session"
    );
    Ok(())
}

fn an_older_places_setup_is_not_run_again(_: &()) -> Outcome {
    let world = World::new();
    world
        .place
        .set_readiness(REPOSITORY, &[("toolchain", false, "offline")]);
    launched(&world.engine.launch(&launch("change", "plan", Some("x"))))?;
    let id = World::id("change", "plan");
    let ran = world.place.log.count("ready");
    only(&world, &["timber/apply"]);
    world
        .engine()
        .retry(&id, Retry::Stage("construct".into()), None, false);
    ensure_eq!(world.place.log.count("ready"), ran, "readiness runs");
    let waiting = world.status(&id)?.waiting_on.ok_or("it waits on nothing")?;
    let words = waiting.words.unwrap_or_default();
    ensure!(words.contains(ONLY_APPLY), "what it waits on: {words}");
    Ok(())
}

fn an_entry_with_a_version_is_judged_by_the_version_that_a_name_resolves_to(_: &()) -> Outcome {
    let world = World::new();
    world.keep_clone();
    holds(
        &world,
        "acme",
        "/kinds/acme",
        &[("review", 1, '1'), ("review", 2, '2')],
    );
    let entries = || {
        vec![
            entry("acme", "review", 1, &hash_of('1')),
            entry("acme", "review", 2, &hash_of('2')),
        ]
    };
    host_locks(&world, entries());
    world.kinds.set_lock(REPOSITORY, entries());
    // The locks choose review@2 for a name with no version.
    let one = "this computer's settings take only acme/review@1";
    let differs = format!("{one}, not acme/review@2");
    only(&world, &["acme/review@1"]);
    for kind in ["acme/review", "acme/review@2"] {
        let words = refused(&world.engine.launch(&launch(kind, "one", Some("x"))))?;
        ensure_eq!(words, differs, kind);
    }
    let words = refused(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure_eq!(words.as_str(), one, "another kind's refusal");
    let mut offer = Offer::new("launch-review", 1, world.host.now() + 30 * 60);
    offer.kind = "acme/review".into();
    world.bring_offer(&offer);
    world.decide_offers()?;
    let declines = world.declines();
    ensure!(
        matches!(declines.as_slice(), [(_, _, _, lack, words)]
            if lack == "kind" && words.starts_with(&format!("{differs}. "))),
        "the declines: {declines:?}"
    );
    launched(
        &world
            .engine
            .launch(&launch("acme/review@1", "one", Some("x"))),
    )?;

    except(&world, &["acme/review@2"]);
    let words = refused(
        &world
            .engine
            .launch(&launch("acme/review", "two", Some("x"))),
    )?;
    ensure_eq!(
        words.as_str(),
        "this computer's settings take no acme/review@2",
        "the refusal under `except`"
    );
    launched(
        &world
            .engine
            .launch(&launch("acme/review@1", "two", Some("x"))),
    )?;
    Ok(())
}

fn an_older_places_version_is_judged_at_its_next_start_and_resume(_: &()) -> Outcome {
    let world = World::new();
    let (id, _) = hibernated_talk(&world, "one")?;
    let from = world
        .held(&id)
        .and_then(|held| held.place.kind_from.clone())
        .ok_or("the place names no kind")?;
    let at = &from.identity;
    let next = format!("{}/{}@{}", at.source, at.name, at.version + 1);
    only(&world, &[&next]);
    world.terminal.log.clear();
    let differs = format!("this computer's settings take only {next}, not {at}");
    let words = refused(&world.engine().resume(&id))?;
    ensure!(words.contains(&differs), "the resume's refusal: {words}");
    let retry = || {
        world
            .engine()
            .retry(&id, Retry::Stage("talk".into()), None, false)
    };
    let words = refused(&retry())?;
    ensure!(words.contains(&differs), "the start's refusal: {words}");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    only(&world, &[&next, &at.to_string()]);
    taken(&retry())?;
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened then");
    Ok(())
}

fn status_says_once_which_kinds_the_host_takes(_: &()) -> Outcome {
    let world = World::new();
    ensure_eq!(host(&world)?.kinds_taken, None, "with no setting");
    only(&world, &["timber/apply", "flume/fix"]);
    let only = "this computer's settings take only timber/apply and flume/fix";
    ensure_eq!(host(&world)?.kinds_taken, Some(only.to_string()), "`only`");
    world.kinds.set_kinds(REPOSITORY, vec![mend()]);
    let kinds = world.engine().repository(REPOSITORY).kinds;
    let refused = |of: &str| {
        let mut kinds = kinds.iter().filter(|kind| kind.kind.starts_with(of));
        kinds.next().and_then(|kind| kind.refused.clone())
    };
    ensure!(!kinds.is_empty(), "the repository gives no kind");
    ensure_eq!(
        refused("flume/chore@"),
        Some(only.to_string()),
        "a kind that is not taken"
    );
    ensure!(
        refused("flume/fix@").as_deref() != Some(only),
        "a kind that is taken is refused"
    );
    except(&world, &["timber/apply", "flume/fix"]);
    ensure_eq!(
        host(&world)?.kinds_taken,
        Some("this computer's settings take no timber/apply or flume/fix".to_string()),
        "`except`"
    );
    Ok(())
}

fn status_says_the_hosts_name(_: &()) -> Outcome {
    let world = World::new();
    let named = || -> Result<(String, bool), String> {
        let computer = host(&world)?.computer.ok_or("status names no computer")?;
        ensure_eq!(computer.name, world.host.machine(), "the name of its acts");
        Ok((computer.name, computer.kept))
    };
    ensure!(!named()?.1, "no attach kept the system's name");
    world.host.keep_machine("studio-agents");
    ensure_eq!(
        named()?,
        ("studio-agents".to_string(), true),
        "the name kept"
    );
    Ok(())
}
