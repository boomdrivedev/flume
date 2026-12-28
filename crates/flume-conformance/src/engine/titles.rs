//! The title that a launch gives its place's work: kept with the place as
//! given, and a launch whose title is no line refused with nothing made; and
//! the subject that each place is submitted under, the type that its kind
//! lands as and its title, or for a base place `chore(bolt)` and its title;
//! none for a base place with no title, nor for a take; and both in status,
//! and the title in the list
//! (flume-lands-a-place-under-its-title-and-its-kinds-type).

use super::base_places::{mend, retry_submission, take, takes, train_naming};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::machine::{files, materials};
use flume_core::Answer;
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "titles: a place keeps its launch's title",
            cites: &["2"],
            run: a_place_keeps_its_launchs_title,
        },
        Scenario {
            name: "titles: a title that is no line refuses the launch",
            cites: &["2", "70"],
            run: a_title_that_is_no_line,
        },
        Scenario {
            name: "titles: a place is submitted under its type and its title",
            cites: &["111", "117"],
            run: under_its_type_and_its_title,
        },
        Scenario {
            name: "titles: a base place is submitted under its launch's title",
            cites: &["111", "203"],
            run: under_its_launchs_title,
        },
        Scenario {
            name: "titles: a base place with no title gives no subject",
            cites: &["111"],
            run: a_base_place_with_no_title,
        },
        Scenario {
            name: "titles: a take of a base place gives no subject",
            cites: &["111", "212"],
            run: a_take_gives_no_subject,
        },
        Scenario {
            name: "titles: a place launched before titles lands under its name",
            cites: &["111", "117"],
            run: a_place_launched_before_titles,
        },
        Scenario {
            name: "titles: a fix of a bolt lands as a chore",
            cites: &["111", "117"],
            run: a_fix_of_a_bolt,
        },
        Scenario {
            name: "titles: an unread default branch holds no submission",
            cites: &["111", "117"],
            run: an_unread_default_branch,
        },
        Scenario {
            name: "titles: status gives each place's title and the subject it lands under, and the list its title",
            cites: &["56", "61", "111", "200"],
            run: status_and_the_list_give_them,
        },
    ]
}

const TITLE: &str = "A settle reads each place once";

/// The fix named `name`, launched under `title`.
fn titled(name: &str, title: Option<&str>) -> Launch {
    Launch {
        title: title.map(str::to_string),
        ..launch("fix", name, Some("x"))
    }
}

/// launching's "A title kept over a restart".
fn a_place_keeps_its_launchs_title(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&titled("one", Some(TITLE))))?;
    launched(&world.engine.launch(&titled("two", None)))?;
    world.restart();
    let engine = world.engine();
    engine.settle(None);
    for (name, title) in [("one", Some(TITLE)), ("two", None)] {
        let held = world.held(&World::id("fix", name)).ok_or("no held state")?;
        ensure_eq!(
            held.place.title.as_deref(),
            title,
            format!("{name}'s title")
        );
    }
    Ok(())
}

/// launching's "A title that is no line".
fn a_title_that_is_no_line(_: &()) -> Outcome {
    let world = World::new();
    let long = "a".repeat(201);
    for (title, wrong) in [
        ("  ", "is blank"),
        ("one\ntwo", "holds a line break"),
        (long.as_str(), "has 201 characters"),
    ] {
        let reason = refused(&world.engine.launch(&titled("one", Some(title))))?;
        ensure!(
            reason.contains(&format!("title {title:?}")) && reason.contains(wrong),
            "the refusal names not the title and what is wrong with it: {reason}"
        );
        ensure!(
            world.held(&World::id("fix", "one")).is_none(),
            "a refused launch is held"
        );
        ensure!(
            !world.git.branch_exists(REPOSITORY, "fix/one"),
            "a refused launch made its branch"
        );
    }
    ensure_eq!(world.drive.events().len(), 0, "the store's events");
    ensure_eq!(world.place.log.count("make"), 0, "makes");
    launched(&world.engine.launch(&titled("one", Some(&"a".repeat(200))))).map(drop)
}

/// The kind named `name`, one code stage that delivers commits, whose
/// places land as `lands_as`.
fn landing_as(name: &str, lands_as: Option<&str>) -> Kind {
    Kind {
        name: name.into(),
        branch_prefix: name.into(),
        lands_as: lands_as.map(str::to_string),
        ..mend()
    }
}

/// The repository declares `feature`, which lands as `feat`, `repair`,
/// which lands as `fix`, and `tidy`, which gives no type.
fn declare(world: &World) {
    world.kinds.set_kinds(
        REPOSITORY,
        vec![
            landing_as("feature", Some("feat")),
            landing_as("repair", Some("fix")),
            landing_as("tidy", None),
        ],
    );
}

/// The launch of `kind` named `name` on `base` under `title`.
fn on(base: &str, kind: &str, name: &str, title: Option<&str>) -> Launch {
    Launch {
        base: base.into(),
        title: title.map(str::to_string),
        ..launch(kind, name, Some("x"))
    }
}

/// `asked` launched and its work delivered, unsettled: its place.
fn delivered(world: &World, asked: &Launch) -> Result<PlaceId, String> {
    launched(&world.engine.launch(asked))?;
    let id = World::id(&asked.kind, &asked.name);
    world.settle(&id);
    let file = format!("{}.rs", asked.name);
    world.commit(&format!("{}/{}", asked.kind, asked.name), &[&file]);
    Ok(id)
}

/// The subject of the one submission that the settle of `id` makes.
fn submitted(world: &World, id: &PlaceId) -> Result<Option<String>, String> {
    let before = world.queue.asked_as().len();
    world.settle(id);
    match &world.queue.asked_as()[before..] {
        [of] => Ok(of.subject.clone()),
        other => Err(format!("the settle of {id} submitted {other:?}")),
    }
}

/// place-submitter's "A title given and a name in words".
fn under_its_type_and_its_title(_: &()) -> Outcome {
    let world = World::new();
    declare(&world);
    for (asked, subject) in [
        (
            on(
                "main",
                "feature",
                "one",
                Some("Release notes name each piece of work"),
            ),
            "feat: Release notes name each piece of work",
        ),
        (
            on("main", "feature", "a-settle-reads-each-place-once", None),
            "feat: a settle reads each place once",
        ),
        (
            on("main", "tidy", "two", Some("Tidy the docs")),
            "chore: Tidy the docs",
        ),
    ] {
        let id = delivered(&world, &asked)?;
        ensure_eq!(
            submitted(&world, &id)?,
            Some(subject.to_string()),
            "the subject"
        );
    }
    Ok(())
}

/// The repository declares `train`, whose places are base places and which
/// lands as `feat`, and `mend`, the kind of its fixes.
fn declare_trains(world: &World) {
    let train = Kind {
        lands_as: Some("feat".into()),
        ..train_naming("mend", None)
    };
    world.kinds.set_kinds(REPOSITORY, vec![train, mend()]);
}

/// The base place `train--spring` launched on `main` under `title`, work on
/// its branch.
fn spring_titled(world: &World, title: Option<&str>) -> Result<PlaceId, String> {
    launched(&world.engine.launch(&on("main", "train", "spring", title)))?;
    world.commit("train/spring", &["spring.rs"]);
    Ok(World::id("train", "spring"))
}

/// The subject of each submission that the merge queue was asked for.
fn subjects(world: &World) -> Vec<Option<String>> {
    let asked = world.queue.asked_as();
    asked.into_iter().map(|of| of.subject).collect()
}

/// place-submitter's "A title that names no type" and "A title with a type
/// of its own".
fn under_its_launchs_title(_: &()) -> Outcome {
    const GOAL: &str = "People sign in with a passkey";
    let typed = format!("feat: {GOAL}");
    let of_a_bolt = format!("chore(bolt): {GOAL}");
    for (title, subject) in [(GOAL, &of_a_bolt), (typed.as_str(), &typed)] {
        let world = World::new();
        declare_trains(&world);
        let id = spring_titled(&world, Some(title))?;
        retry_submission(&world, &id)?;
        ensure_eq!(
            subjects(&world),
            vec![Some(subject.clone())],
            format!("the subjects of a retry of {title:?}")
        );
    }

    let world = World::new();
    declare_trains(&world);
    world.commit("bolt/old", &["old.rs"]);
    launched(&world.engine.launch(&Launch {
        id: Some("lch-1".into()),
        ..on("bolt/old", "train", "autumn", Some(GOAL))
    }))?;
    let head = world.commit("train/autumn", &["autumn.rs"]);
    let request = merge_requested_event("lch-1", 1, &head.to_string(), "2026-12-27T10:00:00Z");
    world.drive.commit(&[request])?;
    let done = world.engine().answer_merges(LOCAL_DRIVE)?;
    ensure!(
        done.refused.is_empty(),
        "the request refused: {:?}",
        done.refused
    );
    ensure_eq!(
        subjects(&world),
        vec![Some(of_a_bolt)],
        "the subjects of a request to merge onto a bolt"
    );
    Ok(())
}

/// place-submitter's "No title".
fn a_base_place_with_no_title(_: &()) -> Outcome {
    let world = World::new();
    declare_trains(&world);
    let id = spring_titled(&world, None)?;
    retry_submission(&world, &id)?;
    ensure_eq!(subjects(&world), vec![None], "the base place's subjects");
    Ok(())
}

/// place-submitter's "A base place and its takes".
fn a_take_gives_no_subject(_: &()) -> Outcome {
    let world = World::new();
    declare_trains(&world);
    let id = spring_titled(&world, Some(TITLE))?;
    world.commit("main", &["CHANGELOG.md"]);
    take(&world, &id);
    ensure_eq!(takes(&world).len(), 1, "the takes");
    ensure_eq!(world.queue.asked_as(), vec![], "a take asked as a place's");
    Ok(())
}

/// place-submitter's "A place launched by an older flume": an older one
/// wrote neither field, and the files that this place keeps read the same
/// without them.
fn a_place_launched_before_titles(_: &()) -> Outcome {
    let world = World::new();
    declare(&world);
    let id = delivered(&world, &on("main", "tidy", "the-docs-read-well", None))?;
    let event = world
        .drive
        .events()
        .into_iter()
        .find(|event| event.name() == super::selected::PLACE_LAUNCHED)
        .ok_or("no launch in the store")?;
    let kept = |field: &str| -> Result<serde_json::Value, String> {
        let args = event.args();
        let file = args[field].as_str().ok_or("the launch names no file")?;
        // The files that an event names lie under the place's id in the store.
        let of = PlaceId::new(args["place_id"].as_str().unwrap_or_default());
        let text = materials::read(&*world.store, &of, file)?.ok_or("no file stands")?;
        serde_json::from_str(&text).map_err(|why| why.to_string())
    };
    let kind = kept("kind_file")?;
    ensure!(
        kind["kind"].get("lands_as").is_none(),
        "the kept kind holds a type: {kind}"
    );
    let now = kept("settings_file")?;
    let mut older = now.clone();
    if let Some(fields) = older.as_object_mut() {
        fields.remove("title");
    }
    let read = |of| serde_json::from_value::<files::SettingsFile>(of).map_err(|e| e.to_string());
    ensure_eq!(read(older)?, read(now)?, "the settings with no title");
    world.restart();
    ensure_eq!(
        submitted(&world, &id)?,
        Some("chore: the docs read well".to_string()),
        "the subject"
    );
    Ok(())
}

/// place-submitter's "One fix on each base".
fn a_fix_of_a_bolt(_: &()) -> Outcome {
    let world = World::new();
    declare(&world);
    world.commit("bolt/spring", &["spring.rs"]);
    for (base, kind, name, of) in [
        ("main", "repair", "one", "fix"),
        ("bolt/spring", "repair", "two", "chore"),
        ("bolt/spring", "feature", "three", "feat"),
    ] {
        let id = delivered(&world, &on(base, kind, name, Some(TITLE)))?;
        ensure_eq!(
            submitted(&world, &id)?,
            Some(format!("{of}: {TITLE}")),
            format!("the subject of a {kind} onto {base}")
        );
    }
    Ok(())
}

/// place-submitter's "A default branch that cannot be read".
fn an_unread_default_branch(_: &()) -> Outcome {
    let world = World::new();
    declare(&world);
    world.commit("bolt/spring", &["spring.rs"]);
    let id = delivered(&world, &on("bolt/spring", "repair", "one", Some(TITLE)))?;
    world.git.default_unrecorded(REPOSITORY);
    ensure!(
        world.history.default_branch(REPOSITORY).is_err(),
        "the default branch is read"
    );
    ensure_eq!(
        submitted(&world, &id)?,
        Some(format!("fix: {TITLE}")),
        "the subject"
    );
    Ok(())
}

/// place-status's "What each place lands under" and the-list's "A titled
/// place and one with no title".
fn status_and_the_list_give_them(_: &()) -> Outcome {
    let world = World::new();
    let train = train_naming("repair", None);
    let look = Kind {
        lands: false,
        ..landing_as("look", None)
    };
    let fix = landing_as("repair", Some("fix"));
    world.kinds.set_kinds(REPOSITORY, vec![train, look, fix]);
    world.commit("bolt/spring", &["spring.rs"]);
    let titled = Some(TITLE);
    let cases = [
        (
            "main",
            "repair",
            "one",
            titled,
            Some(format!("fix: {TITLE}")),
        ),
        (
            "bolt/spring",
            "repair",
            "two",
            titled,
            Some(format!("chore: {TITLE}")),
        ),
        (
            "main",
            "repair",
            "a-word-kept",
            None,
            Some("fix: a word kept".into()),
        ),
        (
            "main",
            "train",
            "titled",
            titled,
            Some(format!("chore(bolt): {TITLE}")),
        ),
        ("main", "train", "untitled", None, None),
        ("main", "look", "around", titled, None),
    ];
    for (base, kind, name, title, _) in &cases {
        launched(&world.engine.launch(&on(base, kind, name, *title)))?;
    }
    world.history.log.clear();
    let Answer::Status { places, .. } = world.engine().status(None) else {
        return Err("status gave no status".into());
    };
    ensure_eq!(
        world.history.log.count("default_branch"),
        1,
        "the reads of the default branch"
    );
    world.history.log.clear();
    let Answer::List { places: listed, .. } = world.engine().list(false) else {
        return Err("the list gave no list".into());
    };
    ensure_eq!(
        world.history.log.calls(),
        Vec::<String>::new(),
        "the list's reads"
    );
    for (_, kind, name, title, subject) in &cases {
        let id = World::id(kind, name);
        let status = places
            .iter()
            .find(|place| place.place == id)
            .ok_or_else(|| format!("no status of {id}"))?;
        ensure_eq!(status.title.as_deref(), *title, format!("{id}'s title"));
        ensure_eq!(&status.subject, subject, format!("{id}'s subject"));
        let line = listed
            .iter()
            .find(|place| place.place == id)
            .ok_or_else(|| format!("no line of {id}"))?;
        ensure_eq!(
            line.title.as_deref(),
            *title,
            format!("{id}'s listed title")
        );
        ensure!(!line.line.contains(TITLE), "a title in {:?}", line.line);
    }
    Ok(())
}
