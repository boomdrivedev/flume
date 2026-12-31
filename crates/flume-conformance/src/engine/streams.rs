//! A place's stream (each-place-runs-in-one-stream-that-the-host-declares):
//! chosen once, at its launch, the launch's, else the first the host's
//! selectors give, for its repository and kind, its kind, then its
//! repository (the-hosts-selectors-give-a-places-stream-and-label-in-one-order),
//! else its drive's own where an attachment of the host names its drive,
//! else `default`, and no other place's record chooses it; kept with where
//! it came from and the selector that gave it, and given by status. Each attached drive's stream stands
//! among the host's streams, named by the drive's name, else by its id
//! where it has none or another attached drive has the same, and takes the
//! host's settings unless the host declares it
//! (an-attached-drives-places-run-in-a-stream-of-the-drives-own). A launch naming a stream the host does not declare is
//! refused whole, and a place keeps its stream when the host's
//! configuration moves its repository to another
//! (a-launch-fixes-what-its-place-runs). A place's intent is its launch's
//! name, else its repository and base. Status gives each stream's agents
//! running, each live start they count with its label, bound, room and
//! queue.

use super::account_pools::{account, account_of, fix_of, on, pool};
use super::launching::{attached_to, naming};
use super::settling::{construct_begun, deliver_fix, write_change};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, CallerWait, RoomWanted, StageWait, TitleFrom, TitleHeld};
use flume_fakes::FakeWindow;
use flume_seams::*;
use std::sync::Arc;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "streams: a place's stream is the host's selector's for its repository and kind, else for its kind, else for its repository, else default, each with where it came from and its selector",
            cites: &["143", "56"],
            run: each_source_in_its_order,
        },
        Scenario {
            name: "streams: a launch naming a stream runs its place in it, from the launch, over the host's selector for the repository",
            cites: &["143", "7"],
            run: the_launchs_stream,
        },
        Scenario {
            name: "streams: a launch naming a stream the host does not declare is refused naming it, and nothing is made",
            cites: &["143", "4"],
            run: an_undeclared_stream,
        },
        Scenario {
            name: "streams: a stream the host's selector for a kind gives and the host does not declare refuses the launch naming it and the selector, and nothing is made",
            cites: &["143", "4"],
            run: a_selectors_undeclared_stream,
        },
        Scenario {
            name: "streams: the host's selectors moving a repository to another stream leave a running place's later stages in its own, and a place launched after runs in the new one",
            cites: &["143", "8"],
            run: the_stream_fixed_at_the_launch,
        },
        Scenario {
            name: "streams: a place's status gives its stream with where it came from, and its intent, the launch's name or its repository and base",
            cites: &["56", "143", "7"],
            run: status_gives_the_stream_and_the_intent,
        },
        Scenario {
            name: "streams: status gives a place's stream with its launch's selector and its label with the selector it reads now, each match in the JSON form, and no selector where none gave one",
            cites: &["56", "143"],
            run: status_names_each_selector,
        },
        Scenario {
            name: "streams: the host's part of status gives each stream's agents running, bound, room and stages waiting, and the place's own status its stream",
            cites: &["56", "143", "70"],
            run: a_streams_part_of_status,
        },
        Scenario {
            name: "streams: a place in a stream takes the host's settings for its stream over its settings for every agent, one in another stream the host's for every agent, each key with its layer",
            cites: &["S100", "143", "32", "56"],
            run: two_streams_status_lines,
        },
        Scenario {
            name: "streams: a later place of an intent naming no stream runs in the stream the host's selector for its repository gives, though the intent's earlier place runs in personal by its launch",
            cites: &["143", "147"],
            run: a_later_place_of_an_intent,
        },
        Scenario {
            name: "streams: a fix of the repository naming no stream runs in build by the host's selector for the repository, and a research place of the same base intent naming no stream in talks by the selector for research, which comes before the repository's",
            cites: &["143", "147"],
            run: a_talk_of_a_base_intent_a_fix_started,
        },
        Scenario {
            name: "streams: a research place of the repository's base intent launched into build runs there from the launch, and a second naming no stream runs in talks by the selector for research, the first's stream reaching no later place of its intent",
            cites: &["143", "147"],
            run: a_talk_after_one_launched_into_build,
        },
        Scenario {
            name: "streams: a research place launched fifteen minutes after its base intent's last place, a fix in build, landed and was tidied runs in talks by the host's selector for research",
            cites: &["143", "147"],
            run: a_talk_within_the_hour_after_a_tidy,
        },
        Scenario {
            name: "streams: a stream running six agents, two of them deploys labelled operation by the host's selector for deploy and four research places of no label, gives the six starts in status, two under operation and four under no label, and its number is six",
            cites: &["56", "70", "180"],
            run: a_streams_count_lists_its_starts,
        },
        Scenario {
            name: "streams: three fixes whose code ended short for quiet, one let go at its time, one stopped while kept open, and one let go and dropped, hold no start in their stream's list; a stop of each that stands finds no live agent, and the stream counts its one live fix alone",
            cites: &["43", "56", "70"],
            run: quiet_ends_hold_nothing,
        },
        Scenario {
            name: "streams: a place of an attached drive named vpp runs in vpp, from drive, and a place naming no drive in default, status giving each with where it came from",
            cites: &["143"],
            run: a_place_of_an_attached_drive,
        },
        Scenario {
            name: "streams: the host's selector for a repository comes before the stream of the drive a place's launch names",
            cites: &["143"],
            run: the_hosts_word_over_the_drives,
        },
        Scenario {
            name: "streams: each attached drive's stream stands among the host's streams, named by the drive's name, else by its id where it has none or shares one, and an open of its session shows it",
            cites: &["143", "186"],
            run: each_attached_drive_has_its_stream,
        },
        Scenario {
            name: "streams: a drive's stream the host does not declare takes the host's bound, pool and multiplexer, priority zero and its name as its title, and opens in the session named by it",
            cites: &["143", "56"],
            run: a_drives_stream_takes_the_hosts_settings,
        },
        Scenario {
            name: "streams: a drive's stream the host does not declare has the drive's name as it is, whatever a person wrote, two alike beside each other each in its own session, and status gives the name a terminal knows it by where that differs",
            cites: &["143", "56"],
            run: drives_of_any_name_beside_each_other,
        },
        Scenario {
            name: "streams: a drive given another name leaves a place's agents, the next stage's too, in the session they run in, which a person opens until the place is over, and a new place takes the new name's",
            cites: &["143", "186"],
            run: a_drive_given_another_name,
        },
        Scenario {
            name: "streams: a drive's stream the host declares keeps its own bound, a second place of the drive waiting on it",
            cites: &["143", "70"],
            run: a_declared_drives_stream_keeps_its_settings,
        },
        Scenario {
            name: "streams: the host's facts give a stream's session and its labels' shares, a kind's selector's label in any repository with where it came from, and each value of the configuration with its layer, as the core reads them",
            cites: &["143", "180", "181"],
            run: the_hosts_sessions_labels_and_layers,
        },
        Scenario {
            name: "streams: the host's facts give the sessions a stream names for a kind and for a kind's stage, and each other key of their tables, as the core reads them",
            cites: &["143", "199"],
            run: the_hosts_sessions_for_its_kinds_and_stages,
        },
        Scenario {
            name: "streams: status gives each stream's multiplexer, view, terminal app and title with where each came from, in the JSON form",
            cites: &["56", "143", "186", "190"],
            run: the_display_in_status,
        },
        Scenario {
            name: "streams: the fake host's work scripted with the title Work Agents has status give that title from stream",
            cites: &["106", "143"],
            run: a_scripted_title,
        },
        Scenario {
            name: "streams: A stage that waits on its caller and one that waits for room: work, bounded at one and running one, gives a fix whose code waits for room in its queue, short of its room at its bound of one, and a change whose kind has code wait in its waiting_on_caller, on its caller with since when, and personal gives neither",
            cites: &["56", "143"],
            run: a_streams_stages_on_their_callers,
        },
    ]
}

/// The host declares `work` and `personal`.
fn two_streams(world: &World) {
    for name in ["work", "personal"] {
        world.host.set_stream(name, Some(Stream::default()));
    }
}

fn stream(name: &str, from: StreamFrom) -> StreamHeld {
    StreamHeld {
        name: name.into(),
        from,
        selector: None,
        control: None,
    }
}

/// A selector's match on `repository`, `kind` or both.
pub(super) fn matching(repository: Option<&str>, kind: Option<&str>) -> SelectorMatch {
    SelectorMatch {
        repository: repository.map(str::to_string),
        kind: kind.map(str::to_string),
    }
}

/// The stream `name` the host's selector of `repository` and `kind` gave,
/// from the step that match names.
fn selected(name: &str, repository: Option<&str>, kind: Option<&str>) -> StreamHeld {
    StreamHeld {
        name: name.into(),
        from: match (repository, kind) {
            (Some(_), Some(_)) => StreamFrom::HostRepositoryKind,
            (None, _) => StreamFrom::HostKind,
            (Some(_), None) => StreamFrom::HostRepository,
        },
        selector: Some(matching(repository, kind)),
        control: None,
    }
}

/// The stream the held state of the place `id` keeps.
fn held_stream(world: &World, id: &PlaceId) -> Result<StreamHeld, String> {
    Ok(world.held(id).ok_or("no held state")?.place.stream)
}

fn each_source_in_its_order(_: &()) -> Outcome {
    let world = World::new();
    two_streams(&world);
    world.host.set_stream("nightly", Some(Stream::default()));
    let launch_one = |kind: &str, name: &str| -> Result<StreamHeld, String> {
        Ok(launched(&world.engine.launch(&launch(kind, name, Some("x"))))?.stream)
    };
    ensure_eq!(
        launch_one("fix", "one")?,
        stream(DEFAULT_STREAM, StreamFrom::Default),
        "a place nothing names a stream for"
    );
    world.host.name_stream(Some(REPOSITORY), None, Some("work"));
    ensure_eq!(
        launch_one("fix", "two")?,
        selected("work", Some(REPOSITORY), None),
        "a fix with the repository's selector alone"
    );
    world
        .host
        .name_stream(None, Some("chore"), Some("personal"));
    ensure_eq!(
        launch_one("chore", "three")?,
        selected("personal", None, Some("chore")),
        "a chore in the repository, the kind's selector before the repository's"
    );
    world
        .host
        .name_stream(Some(REPOSITORY), Some("chore"), Some("nightly"));
    ensure_eq!(
        launch_one("chore", "four")?,
        selected("nightly", Some(REPOSITORY), Some("chore")),
        "a chore in the repository, the selector for both before the kind's"
    );
    ensure_eq!(
        held_stream(&world, &World::id("chore", "four"))?,
        selected("nightly", Some(REPOSITORY), Some("chore")),
        "the held state's stream and its selector"
    );
    Ok(())
}

fn the_launchs_stream(_: &()) -> Outcome {
    let world = World::new();
    two_streams(&world);
    world.host.name_stream(Some(REPOSITORY), None, Some("work"));
    let place = launched(&world.engine.launch(&Launch {
        stream: Some("personal".into()),
        ..launch("chore", "one", Some("x"))
    }))?;
    ensure_eq!(
        place.stream,
        stream("personal", StreamFrom::Launch),
        "the launch's stream"
    );
    Ok(())
}

/// Nothing of a refused launch stands: no held state, no place, no
/// branch and no agent.
fn nothing_made(world: &World, kind: &str, name: &str) -> Outcome {
    ensure!(world.store.places().is_empty(), "held state was left");
    ensure_eq!(world.place.log.count("make"), 0, "places made");
    ensure!(
        !world
            .git
            .branch_exists(REPOSITORY, &format!("{kind}/{name}")),
        "the branch was made"
    );
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    Ok(())
}

fn an_undeclared_stream(_: &()) -> Outcome {
    let world = attached_to(&["drv-a"]);
    world.host.name_drive("drv-a", "vpp");
    two_streams(&world);
    let reason = refused(&world.engine.launch(&Launch {
        stream: Some("nightly".into()),
        ..naming("one", Some("drv-a"))
    }))?;
    ensure!(
        reason.contains("nightly") && reason.contains("not declared"),
        "the refusal does not name the stream: {reason}"
    );
    nothing_made(&world, "fix", "one")
}

/// streams' "A selector's undeclared stream": the selector of
/// `{ kind = "chore" }` gives `nightly`, which the host does not declare.
fn a_selectors_undeclared_stream(_: &()) -> Outcome {
    let world = World::new();
    world.host.name_stream(None, Some("chore"), Some("nightly"));
    let reason = refused(&world.engine.launch(&launch("chore", "one", Some("x"))))?;
    ensure!(
        reason.contains("nightly") && reason.contains("{ kind = \"chore\" }"),
        "the refusal does not name the stream and its selector: {reason}"
    );
    nothing_made(&world, "chore", "one")
}

fn the_stream_fixed_at_the_launch(_: &()) -> Outcome {
    let world = World::new();
    two_streams(&world);
    world.host.name_stream(Some(REPOSITORY), None, Some("work"));
    let id = construct_begun(&world, "one")?;
    world
        .host
        .name_stream(Some(REPOSITORY), None, Some("personal"));
    write_change(&world, "one");
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "the later stage"
    );
    ensure_eq!(
        world.status(&id)?.stream,
        selected("work", Some(REPOSITORY), None),
        "the running place's stream once its later stage started"
    );
    let after = launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    ensure_eq!(
        after.stream,
        selected("personal", Some(REPOSITORY), None),
        "a place launched after the move"
    );
    Ok(())
}

fn status_gives_the_stream_and_the_intent(_: &()) -> Outcome {
    let world = World::new();
    two_streams(&world);
    launched(&world.engine.launch(&Launch {
        stream: Some("work".into()),
        intent: Some("the-surfaces".into()),
        ..launch("fix", "one", Some("x"))
    }))?;
    launched(&world.engine.launch(&launch("fix", "two", Some("x"))))?;
    launched(&world.engine.launch(&launch("chore", "three", Some("x"))))?;
    let one = world.status(&World::id("fix", "one"))?;
    ensure_eq!(
        one.stream,
        stream("work", StreamFrom::Launch),
        "the named place's stream"
    );
    let IntentKey::Launch { name, digest } = &one.intent else {
        return Err(format!("the named place's intent: {:?}", one.intent));
    };
    ensure_eq!(name.as_str(), "the-surfaces", "the intent's name");
    let json = serde_json::to_value(&one).map_err(|error| error.to_string())?;
    ensure_eq!(
        (
            json["stream"]["name"].as_str(),
            json["stream"]["from"].as_str(),
            json["intent"]["from"].as_str(),
            json["intent"]["name"].as_str(),
        ),
        (
            Some("work"),
            Some("launch"),
            Some("launch"),
            Some("the-surfaces")
        ),
        "the JSON form's stream and intent"
    );
    let two = world.status(&World::id("fix", "two"))?;
    ensure_eq!(
        two.stream,
        stream(DEFAULT_STREAM, StreamFrom::Default),
        "the other place's stream"
    );
    let IntentKey::Base {
        repository,
        base,
        digest: base_digest,
    } = &two.intent
    else {
        return Err(format!("the other place's intent: {:?}", two.intent));
    };
    ensure_eq!(
        (repository.as_str(), base.as_str()),
        (REPOSITORY, "main"),
        "the intent of a place naming none"
    );
    ensure!(digest != base_digest, "two intents share a digest");
    let three = world.status(&World::id("chore", "three"))?;
    ensure_eq!(
        three.intent.digest(),
        base_digest.as_str(),
        "a third place on the same repository and base"
    );
    Ok(())
}

/// host-selectors' "A place's stream and label in status", "A selector
/// edited after the launch" and "A stream or a label no selector gave",
/// in the JSON form.
fn status_names_each_selector(_: &()) -> Outcome {
    use serde_json::json;
    let world = World::new();
    let one_stage = |name: &str| {
        kind(
            name,
            false,
            vec![stage("work", Some(Deliverable::Commits), "{{brief}}")],
        )
    };
    world
        .kinds
        .set_kinds(REPOSITORY, vec![one_stage("research"), one_stage("deploy")]);
    world.kinds.set_label("deploy", Some("operation"));
    for name in ["talks", "work"] {
        world.host.set_stream(name, Some(Stream::default()));
    }
    world
        .host
        .name_stream(Some(REPOSITORY), Some("research"), Some("talks"));
    world
        .host
        .name_label(None, Some("research"), Some("inception"));
    launched(&world.engine.launch(&launch("research", "one", Some("x"))))?;
    let research = World::id("research", "one");
    let json_of = |id: &PlaceId| -> Result<serde_json::Value, String> {
        serde_json::to_value(world.status(id)?).map_err(|error| error.to_string())
    };
    let talks = json!({
        "name": "talks",
        "from": "host-repository-kind",
        "selector": {"repository": REPOSITORY, "kind": "research"},
    });
    let status = json_of(&research)?;
    ensure_eq!(
        (status["stream"].clone(), status["label"].clone()),
        (
            talks.clone(),
            json!({"name": "inception", "from": "host-kind", "selector": {"kind": "research"}})
        ),
        "the research place's stream and label in the JSON form"
    );
    world
        .host
        .name_stream(Some(REPOSITORY), Some("research"), None);
    world.host.name_label(None, Some("research"), None);
    world.host.name_stream(Some(REPOSITORY), None, Some("work"));
    world
        .host
        .name_label(Some(REPOSITORY), None, Some("planning"));
    let status = json_of(&research)?;
    ensure_eq!(
        (status["stream"].clone(), status["label"].clone()),
        (
            talks,
            json!({"name": "planning", "from": "host-repository", "selector": {"repository": REPOSITORY}})
        ),
        "the stream its launch's selector gave, the label the one it reads now"
    );
    world.host.name_stream(Some(REPOSITORY), None, None);
    world.host.name_label(Some(REPOSITORY), None, None);
    launched(&world.engine.launch(&Launch {
        stream: Some("work".into()),
        ..launch("deploy", "two", Some("x"))
    }))?;
    let status = json_of(&World::id("deploy", "two"))?;
    ensure_eq!(
        (status["stream"].clone(), status["label"].clone()),
        (
            json!({"name": "work", "from": "launch"}),
            json!({"name": "operation", "from": "kind"})
        ),
        "a stream and a label no selector gave, each with no selector"
    );
    Ok(())
}

fn a_streams_part_of_status(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_bound(Some(3));
    world.host.set_stream(
        "work",
        Some(Stream {
            agents: Some(4),
            priority: 10,
            pool: None,
            ..Stream::default()
        }),
    );
    let mut places = vec![];
    for name in ["one", "two", "three", "four"] {
        launched(&world.engine.launch(&Launch {
            stream: Some("work".into()),
            ..launch("fix", name, Some("x"))
        }))?;
        let id = World::id("fix", name);
        world.settle(&id);
        places.push(id);
    }
    let flume_core::Answer::Status { host, .. } = world.engine().status(None) else {
        return Err("status answered no status".into());
    };
    let work = host
        .streams
        .iter()
        .find(|stream| stream.name == "work")
        .ok_or("the host's streams give no work")?;
    ensure_eq!(
        (work.running, work.bound, work.room),
        (3, Some(4), Some(1)),
        "work's agents running, bound and room"
    );
    ensure_eq!(
        work.queue
            .iter()
            .map(|queued| queued.place.clone())
            .collect::<Vec<_>>(),
        vec![places[3].clone()],
        "the stage waiting in work"
    );
    ensure_eq!(
        world.status(&places[3])?.stream,
        stream("work", StreamFrom::Launch),
        "the waiting place's own stream"
    );
    Ok(())
}

fn two_streams_status_lines(_: &()) -> Outcome {
    use super::own_settings::{by_file, given, inline, key_from, own_passed, HOST_FILE};
    use serde_json::json;
    let world = World::new();
    world.agent.take_own();
    world.host.set_stream("work", Some(Stream::default()));
    world.host.set_every_agent(by_file(
        "agent",
        HOST_FILE,
        json!({ "line": "host", "tui": "fullscreen" }),
        json!({}),
    ));
    world
        .host
        .set_stream_settings("work", inline("agent", json!({ "line": "work" })));
    for (name, stream, line, line_from) in [
        (
            "one",
            Some("work"),
            "work",
            given(Layer::HostStream, json!("work"), None),
        ),
        (
            "two",
            None,
            "host",
            given(Layer::Host, json!("host"), Some(HOST_FILE)),
        ),
    ] {
        launched(&world.engine.launch(&Launch {
            stream: stream.map(str::to_string),
            ..launch("fix", name, Some("x"))
        }))?;
        let id = World::id("fix", name);
        world.settle(&id);
        let place = stream.unwrap_or("default");
        ensure_eq!(
            own_passed(&world, &World::identity("fix", name, "code", 1))?,
            Some(json!({ "line": line, "tui": "fullscreen" })),
            format!("the keys in {place}")
        );
        ensure_eq!(
            key_from(&world, &id, "line")?,
            line_from,
            format!("where line came from in {place}")
        );
        ensure_eq!(
            key_from(&world, &id, "tui")?,
            given(Layer::Host, json!("fullscreen"), Some(HOST_FILE)),
            format!("where tui came from in {place}")
        );
    }
    Ok(())
}

/// streams' "A later place of an intent": an earlier place of the intent
/// launched with `--stream personal` and started, a later launch of the
/// intent naming no stream, and a launch of another intent.
fn a_later_place_of_an_intent(_: &()) -> Outcome {
    let world = World::new();
    two_streams(&world);
    super::account_pools::pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![super::account_pools::account("work-1", None)],
    );
    world.host.set_host_pool(Some("work"));
    world.host.name_stream(Some(REPOSITORY), None, Some("work"));
    let earlier =
        super::account_pools::fix_of(&world, Some("personal"), "one", Some("the-surfaces"))?;
    ensure_eq!(
        world.held(&earlier).map(|held| held.place.stream),
        Some(stream("personal", StreamFrom::Launch)),
        "the earlier place's stream"
    );
    let later = launched(&world.engine.launch(&Launch {
        intent: Some("the-surfaces".into()),
        ..launch("fix", "two", Some("x"))
    }))?;
    ensure_eq!(
        later.stream,
        selected("work", Some(REPOSITORY), None),
        "the later place's stream, no affinity read for it"
    );
    let other = launched(&world.engine.launch(&Launch {
        intent: Some("another".into()),
        ..launch("fix", "three", Some("x"))
    }))?;
    ensure_eq!(
        other.stream,
        selected("work", Some(REPOSITORY), None),
        "another intent's place's stream"
    );
    Ok(())
}

/// The host declares `build` and `talks`, its selector of
/// `match = { kind = "research" }` giving `talks` and its selector of
/// `match = { repository = "/r" }` giving `build`; the repository holds
/// the kind `research`.
fn build_and_talks(world: &World) {
    for name in ["build", "talks"] {
        world.host.set_stream(name, Some(Stream::default()));
    }
    world
        .host
        .name_stream(None, Some("research"), Some("talks"));
    world
        .host
        .name_stream(Some(REPOSITORY), None, Some("build"));
    world.kinds.set_kinds(
        REPOSITORY,
        vec![research_that_hibernates(), patch_that_hibernates()],
    );
}

/// The research place `research--<name>` launched by `given`, its talk
/// begun.
fn talking(world: &World, given: Launch) -> Result<PlaceId, String> {
    let id = World::id("research", &given.name);
    launched(&world.engine.launch(&given))?;
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::Begun),
        "the talk"
    );
    Ok(id)
}

/// The intent the held state of the place `id` serves.
fn intent_of(world: &World, id: &PlaceId) -> Result<IntentKey, String> {
    Ok(world.held(id).ok_or("no held state")?.place.intent)
}

/// streams' "A talk of a base intent a fix started": a fix of the
/// repository on `main` naming no stream and no intent, then a research
/// place of the same base intent naming no stream.
fn a_talk_of_a_base_intent_a_fix_started(_: &()) -> Outcome {
    let world = World::new();
    build_and_talks(&world);
    let fix = fix_of(&world, None, "one", None)?;
    ensure_eq!(
        held_stream(&world, &fix)?,
        selected("build", Some(REPOSITORY), None),
        "the fix's stream"
    );
    let talk = talking(&world, launch("research", "two", Some("x")))?;
    ensure_eq!(
        intent_of(&world, &talk)?,
        intent_of(&world, &fix)?,
        "the talk's intent, the fix's base intent"
    );
    ensure_eq!(
        held_stream(&world, &talk)?,
        selected("talks", None, Some("research")),
        "the talk's stream"
    );
    ensure_eq!(
        world.status(&talk)?.stream,
        selected("talks", None, Some("research")),
        "the talk's stream in status"
    );
    Ok(())
}

/// streams' "A talk after one launched into build": a research place of
/// the repository's base intent launched with `--stream build`, then a
/// second naming no stream.
fn a_talk_after_one_launched_into_build(_: &()) -> Outcome {
    let world = World::new();
    build_and_talks(&world);
    let first = talking(
        &world,
        Launch {
            stream: Some("build".into()),
            ..launch("research", "one", Some("x"))
        },
    )?;
    ensure_eq!(
        held_stream(&world, &first)?,
        stream("build", StreamFrom::Launch),
        "the first talk's stream"
    );
    let second = talking(&world, launch("research", "two", Some("x")))?;
    ensure_eq!(
        intent_of(&world, &second)?,
        intent_of(&world, &first)?,
        "the second talk's intent, the first's"
    );
    ensure_eq!(
        held_stream(&world, &second)?,
        selected("talks", None, Some("research")),
        "the second talk's stream"
    );
    Ok(())
}

/// streams' "A talk within the hour after a tidy": the base intent's last
/// place, a fix in `build`, lands and is tidied, and fifteen minutes
/// after a research place of the intent naming no stream is launched.
fn a_talk_within_the_hour_after_a_tidy(_: &()) -> Outcome {
    let world = World::new();
    build_and_talks(&world);
    let fix = fix_of(&world, None, "one", None)?;
    ensure_eq!(
        held_stream(&world, &fix)?,
        selected("build", Some(REPOSITORY), None),
        "the fix's stream"
    );
    let intent = intent_of(&world, &fix)?;
    deliver_fix(&world, &fix);
    world.settle(&fix);
    ensure!(
        world
            .held(&fix)
            .is_none_or(|held| matches!(held.phase, Phase::Tidied { .. })),
        "the fix was not landed and tidied: {:?}",
        world.held(&fix).map(|held| held.phase)
    );
    world.host.advance(15 * 60);
    let talk = talking(&world, launch("research", "two", Some("x")))?;
    ensure_eq!(
        intent_of(&world, &talk)?,
        intent,
        "the talk's intent, the tidied fix's"
    );
    ensure_eq!(
        held_stream(&world, &talk)?,
        selected("talks", None, Some("research")),
        "the talk's stream"
    );
    Ok(())
}

/// The stream `name` as the host's part of status gives it.
fn stream_status(world: &World, name: &str) -> Result<flume_core::StreamStatus, String> {
    let Answer::Status { host, .. } = world.engine().status(None) else {
        return Err("status answered no status".into());
    };
    host.streams
        .into_iter()
        .find(|stream| stream.name == name)
        .ok_or_else(|| format!("status gives no stream {name}"))
}

/// The first start of the stage `stage` of the place `kind--name`, under
/// `label`, as a stream's list gives it.
fn start_of(kind: &str, name: &str, stage: &str, label: Option<&str>) -> flume_core::StreamStart {
    flume_core::StreamStart {
        place: World::id(kind, name),
        stage: stage.into(),
        start: 1,
        label: label.map(str::to_string),
    }
}

/// streams' "A stream's count lists its starts": `work`, of six agents,
/// owing `operation` one; two deploys, labelled `operation` by the host's
/// selector of `match = { kind = "deploy" }`, and four research places,
/// of no label, each running.
fn a_streams_count_lists_its_starts(_: &()) -> Outcome {
    use super::labels::{labelled_kinds, placed, shared};
    let world = World::new();
    labelled_kinds(&world);
    shared(&world, "work", Some(6), &[("operation", 1, 0)]);
    let mut expected = vec![];
    for name in ["a", "b"] {
        placed(&world, "work", "deploy", name, 0)?;
        expected.push(start_of("deploy", name, "work", Some("operation")));
    }
    for name in ["c", "d", "e", "f"] {
        placed(&world, "work", "research", name, 0)?;
        expected.push(start_of("research", name, "work", None));
    }
    let work = stream_status(&world, "work")?;
    let mut starts = work.starts.clone();
    starts.sort_by(|a, b| a.place.0.cmp(&b.place.0));
    expected.sort_by(|a, b| a.place.0.cmp(&b.place.0));
    ensure_eq!(starts, expected, "the stream's starts");
    ensure_eq!(
        (work.running, work.room),
        (6, Some(0)),
        "the stream's agents running and its room"
    );
    ensure_eq!(
        usize::try_from(work.running).ok(),
        Some(work.starts.len()),
        "the stream's number against its list"
    );
    let operation = work
        .labels
        .iter()
        .find(|label| label.name == "operation")
        .ok_or("status gives no label operation")?;
    let under = |label: Option<&str>| {
        work.starts
            .iter()
            .filter(|start| start.label.as_deref() == label)
            .count()
    };
    ensure_eq!(
        (operation.running, under(Some("operation")), under(None)),
        (2, 2, 4),
        "operation's agents running, its starts listed and those of no label"
    );
    let json = serde_json::to_value(&work).map_err(|error| error.to_string())?;
    let listed = json["starts"]
        .as_array()
        .ok_or("the JSON form gives no starts")?;
    ensure_eq!(listed.len(), 6, "the JSON form's starts");
    ensure!(
        listed
            .iter()
            .filter(|start| start.get("label").is_none())
            .count()
            == 4,
        "the JSON form gives a label to a start of none: {listed:?}"
    );
    Ok(())
}

/// A fix `name` in `work` answering to ops, its code begun, its agent's
/// last words set.
fn quiet_fix(world: &World, name: &str) -> Result<PlaceId, String> {
    let mut given = launch("fix", name, Some("mend it"));
    given.recipients = vec!["ops".into()];
    given.stream = Some("work".into());
    launched(&world.engine.launch(&given))?;
    let id = World::id("fix", name);
    world.settle(&id);
    world.agent.set_last_words(
        &World::identity("fix", name, "code", 1),
        "I wait on nothing",
    );
    Ok(id)
}

/// Whether the place `id` holds a live start.
fn live(world: &World, id: &PlaceId) -> bool {
    world.held(id).is_some_and(|held| {
        held.stages
            .iter()
            .any(|stage| stage.start.as_ref().is_some_and(|start| !start.exited()))
    })
}

/// streams' "Quiet ends hold nothing", a guard: three fixes whose code
/// ends short for quiet, each agent kept open an hour for its answer.
/// `one`'s is let go when its hour passes and the place is then held;
/// `two`'s is stopped while kept open and the place is then held;
/// `three`'s is let go when its hour passes and the place is then
/// dropped. A fourth fix works on. No ended agent is in the stream's
/// list, a stop finds no live agent in either held place, and the stream
/// counts the fourth alone.
fn quiet_ends_hold_nothing(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    world.agent.no_send_back();
    world.host.set_stream(
        "work",
        Some(Stream {
            agents: Some(6),
            ..Stream::default()
        }),
    );
    let quiet: Vec<PlaceId> = ["one", "two", "three"]
        .into_iter()
        .map(|name| quiet_fix(&world, name))
        .collect::<Result<_, _>>()?;
    let working = quiet_fix(&world, "four")?;
    let four = World::identity("fix", "four", "code", 1);
    world.terminal.set_state(&four, AgentState::Working);
    world.host.advance(31 * 60);
    world.engine().settle(None);
    for id in &quiet {
        ensure_eq!(
            world.stage_state(id, "code"),
            Some(StageState::EndedShort),
            format!("{id}'s code")
        );
        ensure!(live(&world, id), "{id}'s agent is not kept open");
    }
    ensure_eq!(
        stream_status(&world, "work")?.running,
        4,
        "the stream's agents while three are kept open"
    );
    let stopped = world.engine.stop(&quiet[1], false);
    ensure!(stopped.refusal().is_none(), "the stop of two: {stopped:?}");
    world.host.advance(61 * 60);
    world.terminal.set_state(&four, AgentState::Working);
    world.engine().settle(None);
    for id in &quiet {
        ensure!(!live(&world, id), "{id}'s agent is still live");
    }
    let dropped = world.engine.drop_place(&quiet[2], false);
    ensure!(
        dropped.refusal().is_none(),
        "the drop of three: {dropped:?}"
    );
    world.engine().settle(None);
    ensure!(live(&world, &working), "four's agent is not live");
    let work = stream_status(&world, "work")?;
    ensure_eq!(
        (work.running, work.starts.clone()),
        (1, vec![start_of("fix", "four", "code", None)]),
        "the stream's agents and its list"
    );
    for id in &quiet[..2] {
        let reason = refused(&world.engine.stop(id, false))?;
        ensure!(
            reason.contains("no live agent"),
            "the stop of {id} found an agent: {reason}"
        );
        ensure!(
            world.status(id)?.agent.is_none(),
            "status gives {id} an agent"
        );
    }
    Ok(())
}

/// A world attached to each of `drives`, each named as `names` gives it.
fn drives_named(drives: &[&str], names: &[(&str, &str)]) -> World {
    let world = attached_to(drives);
    for (drive, name) in names {
        world.host.name_drive(drive, name);
    }
    world
}

/// The names of the host's streams as status gives them, in its order.
fn status_streams(world: &World) -> Result<Vec<String>, String> {
    let Answer::Status { host, .. } = world.engine().status(None) else {
        return Err("status answered no status".into());
    };
    Ok(host.streams.into_iter().map(|stream| stream.name).collect())
}

/// streams' "A place of an attached drive": `drv-a` named `vpp`, no
/// stream declared, a fix naming `drv-a` and one naming no drive.
fn a_place_of_an_attached_drive(_: &()) -> Outcome {
    let world = drives_named(&["drv-a"], &[("drv-a", "vpp")]);
    let one = launched(&world.engine.launch(&naming("one", Some("drv-a"))))?;
    let two = launched(&world.engine.launch(&naming("two", None)))?;
    ensure_eq!(
        one.stream,
        stream("vpp", StreamFrom::Drive),
        "the fix of drv-a"
    );
    ensure_eq!(
        two.stream,
        stream(DEFAULT_STREAM, StreamFrom::Default),
        "the fix of no drive"
    );
    for (name, expected, from) in [("one", "vpp", "drive"), ("two", DEFAULT_STREAM, "default")] {
        let status = world.status(&World::id("fix", name))?;
        let json = serde_json::to_value(&status).map_err(|error| error.to_string())?;
        ensure_eq!(
            (
                json["stream"]["name"].as_str(),
                json["stream"]["from"].as_str()
            ),
            (Some(expected), Some(from)),
            format!("fix--{name}'s stream in the JSON form")
        );
    }
    ensure_eq!(
        held_stream(&world, &World::id("fix", "one"))?,
        stream("vpp", StreamFrom::Drive),
        "the held state's stream"
    );
    Ok(())
}

/// streams' "The host's word over the drive's".
fn the_hosts_word_over_the_drives(_: &()) -> Outcome {
    let world = drives_named(&["drv-a"], &[("drv-a", "vpp")]);
    two_streams(&world);
    world.host.name_stream(Some(REPOSITORY), None, Some("work"));
    let place = launched(&world.engine.launch(&naming("one", Some("drv-a"))))?;
    ensure_eq!(
        place.stream,
        selected("work", Some(REPOSITORY), None),
        "the fix of drv-a"
    );
    Ok(())
}

/// streams' "Two drives, each its stream", with an open of the session
/// `vpp` over the fake window, and "Two drives of one name".
fn each_attached_drive_has_its_stream(_: &()) -> Outcome {
    let world = drives_named(&["drv-a", "drv-b"], &[("drv-a", "vpp"), ("drv-b", "atlas")]);
    ensure_eq!(
        status_streams(&world)?,
        vec!["atlas", "default", "vpp"],
        "status's streams"
    );
    let Answer::Opened(opened) = world.engine.open_session(Some("vpp")) else {
        return Err("the open of vpp opened nothing".into());
    };
    ensure_eq!(
        (opened.stream.as_str(), opened.session.clone()),
        (
            "vpp",
            SessionHeld {
                name: Some("vpp".into()),
                from: SessionFrom::StreamName,
            }
        ),
        "the stream and session opened"
    );
    ensure_eq!(
        world.window.log.of("show"),
        vec!["show fake-terminal attach vpp titled vpp".to_string()],
        "the window's shows"
    );
    world.host.set_attached_drives(&["drv-a", "drv-b", "drv-c"]);
    world.host.name_drive("drv-a", "vpp");
    world.host.name_drive("drv-b", "vpp");
    ensure_eq!(
        status_streams(&world)?,
        vec!["default", "drv-a", "drv-b", "drv-c"],
        "status's streams with two drives of one name and one of none"
    );
    Ok(())
}

/// streams' "A drive's stream that the host does not declare": `[host]
/// agents = 4` and `pool = "work"`, `drv-a` named `vpp`.
fn a_drives_stream_takes_the_hosts_settings(_: &()) -> Outcome {
    let world = drives_named(&["drv-a"], &[("drv-a", "vpp")]);
    world.host.set_bound(Some(4));
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("work-1", None)],
    );
    world.host.set_host_pool(Some("work"));
    world.host.set_host_display(Some("fake"), None, None);
    launched(&world.engine.launch(&naming("one", Some("drv-a"))))?;
    let id = World::id("fix", "one");
    world.settle(&id);
    let agent = World::identity("fix", "one", "code", 1);
    ensure_eq!(
        world.terminal.opened_at(&agent),
        Some(OpenIn::Session { name: "vpp".into() }),
        "where the fix's agent opened"
    );
    let status = world.status(&id)?;
    ensure_eq!(
        status.agent.and_then(|agent| agent.session),
        Some(SessionHeld {
            name: Some("vpp".into()),
            from: SessionFrom::StreamName,
        }),
        "the agent's session"
    );
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("work", "work-1"),
        "the agent's account"
    );
    let Answer::Status { host, .. } = world.engine().status(None) else {
        return Err("status answered no status".into());
    };
    let vpp = host
        .streams
        .iter()
        .find(|stream| stream.name == "vpp")
        .ok_or("the host's streams give no vpp")?;
    ensure_eq!(
        (vpp.priority, vpp.bound, vpp.running),
        (0, None, 1),
        "vpp's priority, bound and agents running"
    );
    ensure_eq!(
        (vpp.multiplexer.clone(), vpp.title.clone()),
        (
            ProfileHeld {
                profile: "fake".into(),
                from: NamedBy::Host,
            },
            TitleHeld {
                title: "vpp".into(),
                from: TitleFrom::StreamName,
            }
        ),
        "vpp's multiplexer and title"
    );
    Ok(())
}

/// streams' "Drives of any name": `Test bakery` and `Test-bakery`, the
/// first known to the terminal by another name.
fn drives_of_any_name_beside_each_other(_: &()) -> Outcome {
    let (one, two) = ("Test bakery", "Test-bakery");
    let world = drives_named(&["drv-a", "drv-b"], &[("drv-a", one), ("drv-b", two)]);
    world.host.set_host_display(Some("fake"), None, None);
    world.terminal.knows_as(one, "Test-bakery-1");
    for (short, drive, name) in [("one", "drv-a", one), ("two", "drv-b", two)] {
        launched(&world.engine.launch(&naming(short, Some(drive))))?;
        world.settle(&World::id("fix", short));
        ensure_eq!(
            world
                .terminal
                .opened_at(&World::identity("fix", short, "code", 1)),
            Some(OpenIn::Session { name: name.into() }),
            "where the fix of {name} opened"
        );
        let Answer::Opened(opened) = world.engine.open_session(Some(name)) else {
            return Err(format!("the open of {name} opened nothing"));
        };
        ensure_eq!(
            opened.title.map(|title| title.title),
            Some(name.to_string()),
            "the title of {name}'s window"
        );
    }
    let Answer::Status { host, .. } = world.engine().status(None) else {
        return Err("status answered no status".into());
    };
    let known: Vec<(&str, &str, Option<&str>)> = host
        .streams
        .iter()
        .filter(|stream| stream.name != DEFAULT_STREAM)
        .map(|stream| {
            (
                stream.name.as_str(),
                stream.title.title.as_str(),
                stream.known_as.as_deref(),
            )
        })
        .collect();
    ensure_eq!(
        known,
        vec![(one, one, Some("Test-bakery-1")), (two, two, None)],
        "each stream, its title and the name its terminal knows it by"
    );
    Ok(())
}

/// streams' "A drive given another name": a change of `vpp` whose next
/// stage starts once the drive is `atlas`.
fn a_drive_given_another_name(_: &()) -> Outcome {
    let world = drives_named(&["drv-a"], &[("drv-a", "vpp")]);
    launched(&world.engine.launch(&Launch {
        drive: Some("drv-a".into()),
        ..launch("change", "one", Some("plan it"))
    }))?;
    let id = World::id("change", "one");
    world.settle(&id);
    world.host.name_drive("drv-a", "atlas");
    write_change(&world, "one");
    world.settle(&id);
    world.settle(&id);
    let code = World::identity("change", "one", "code", 1);
    ensure_eq!(
        world.terminal.opened_at(&code),
        Some(OpenIn::Session { name: "vpp".into() }),
        "where the next stage's agent opened"
    );
    let Answer::Opened(opened) = world.engine.open_session(Some("vpp")) else {
        return Err("the open of the session the place runs in opened nothing".into());
    };
    ensure_eq!(opened.stream.as_str(), "vpp", "the stream opened");
    launched(&world.engine.launch(&naming("two", Some("drv-a"))))?;
    world.settle(&World::id("fix", "two"));
    ensure_eq!(
        world
            .terminal
            .opened_at(&World::identity("fix", "two", "code", 1)),
        Some(OpenIn::Session {
            name: "atlas".into()
        }),
        "where a new place's agent opened"
    );
    world.engine.drop_place(&id, true);
    world.settle(&id);
    ensure!(
        !matches!(world.engine.open_session(Some("vpp")), Answer::Opened(_)),
        "a session no place runs in and no stream names opened"
    );
    Ok(())
}

/// streams' "The host declares the drive's stream": `[streams.vpp]
/// agents = 1`, `drv-a` named `vpp`, two fixes of `drv-a`.
fn a_declared_drives_stream_keeps_its_settings(_: &()) -> Outcome {
    let world = drives_named(&["drv-a"], &[("drv-a", "vpp")]);
    world.host.set_stream(
        "vpp",
        Some(Stream {
            agents: Some(1),
            ..Stream::default()
        }),
    );
    let mut places = vec![];
    for name in ["one", "two"] {
        let place = launched(&world.engine.launch(&naming(name, Some("drv-a"))))?;
        ensure_eq!(
            place.stream,
            stream("vpp", StreamFrom::Drive),
            format!("fix--{name}'s stream")
        );
        let id = World::id("fix", name);
        world.settle(&id);
        places.push(id);
    }
    ensure!(
        world
            .stage_state(&places[0], "code")
            .is_some_and(StageState::running),
        "the first fix's code does not run"
    );
    ensure_eq!(
        world.stage_state(&places[1], "code"),
        Some(StageState::WaitingForRoom),
        "the second fix's code"
    );
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    let Answer::Status { host, .. } = world.engine().status(None) else {
        return Err("status answered no status".into());
    };
    ensure_eq!(
        host.queue
            .iter()
            .map(|queued| (queued.place.clone(), queued.wants.clone()))
            .collect::<Vec<_>>(),
        vec![(
            places[1].clone(),
            RoomWanted::Stream {
                stream: "vpp".into(),
                bound: 1
            }
        )],
        "the host's queue"
    );
    Ok(())
}

fn the_hosts_sessions_labels_and_layers(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_stream_session("work", Some("office"));
    let operation = Share {
        owed: 2,
        reserved: 1,
        unknown: vec![],
    };
    world
        .host
        .set_share("work", "operation", Some(operation.clone()));
    world
        .host
        .name_label(None, Some("research"), Some("inception"));
    world
        .host
        .set_value("streams.work.agents", "3", ConfigLayer::Local);
    let host: &dyn Host = world.host.as_ref();
    let streams = host.streams();
    let work = streams
        .get("work")
        .ok_or("the host's streams give no work")?;
    ensure_eq!(work.session.as_deref(), Some("office"), "work's session");
    ensure_eq!(
        work.labels.get("operation"),
        Some(&operation),
        "operation's share of work"
    );
    for repository in [REPOSITORY, "/another"] {
        ensure_eq!(
            host.label_for(&RepositoryName::of_folder(repository), "research"),
            Some(LabelHeld {
                name: "inception".into(),
                from: LabelFrom::HostKind,
                selector: Some(matching(None, Some("research"))),
            }),
            "research's label in {repository}"
        );
    }
    let configuration = host.configuration();
    ensure_eq!(
        configuration
            .values
            .iter()
            .find(|value| value.key == "streams.work.agents")
            .map(|value| (value.value.as_str(), value.layer)),
        Some(("3", ConfigLayer::Local)),
        "streams.work.agents and its layer"
    );
    Ok(())
}

/// The fake host's sessions for its kinds and stages: `work` naming
/// `work-design` for research and for release's review, and `work-plan`
/// for plan with the other key `label`.
fn the_hosts_sessions_for_its_kinds_and_stages(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_kind_sessions(
        "work",
        "research",
        Some(KindSessions {
            session: Some("work-design".into()),
            ..KindSessions::default()
        }),
    );
    world.host.set_kind_sessions(
        "work",
        "release",
        Some(KindSessions {
            stages: [(
                "review".to_string(),
                StageSession {
                    session: Some("work-design".into()),
                    unknown: vec![],
                },
            )]
            .into(),
            ..KindSessions::default()
        }),
    );
    world.host.set_kind_sessions(
        "work",
        "plan",
        Some(KindSessions {
            session: Some("work-plan".into()),
            unknown: vec!["label".into()],
            ..KindSessions::default()
        }),
    );
    let host: &dyn Host = world.host.as_ref();
    let streams = host.streams();
    let work = streams
        .get("work")
        .ok_or("the host's streams give no work")?;
    let research = work.kinds.get("research").ok_or("work names no research")?;
    ensure_eq!(
        research.session.as_deref(),
        Some("work-design"),
        "work's session for research"
    );
    let review = work
        .kinds
        .get("release")
        .and_then(|release| release.stages.get("review"))
        .ok_or("work names nothing for release's review")?;
    ensure_eq!(
        review.session.as_deref(),
        Some("work-design"),
        "work's session for release's review"
    );
    let plan = work.kinds.get("plan").ok_or("work names no plan")?;
    ensure_eq!(
        (plan.session.as_deref(), plan.unknown.clone()),
        (Some("work-plan"), vec!["label".to_string()]),
        "work's session for plan and its table's other key"
    );
    ensure_eq!(work.session, None, "work's own session unnamed");
    Ok(())
}

/// The fake host's scripted title: its `work` titled `Work Agents`, and
/// status asked.
fn a_scripted_title(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_title("work", Some("Work Agents"));
    let Answer::Status { host, .. } = world.engine().status(None) else {
        return Err("status answered no status".into());
    };
    let work = host
        .streams
        .iter()
        .find(|stream| stream.name == "work")
        .ok_or("the host's streams give no work")?;
    ensure_eq!(
        work.title,
        TitleHeld {
            title: "Work Agents".into(),
            from: TitleFrom::Stream,
        },
        "work's title"
    );
    Ok(())
}

fn the_display_in_status(_: &()) -> Outcome {
    let world = World::new();
    world
        .resolver
        .with_window("office-window", Arc::new(FakeWindow::default()));
    world
        .host
        .set_host_display(Some("fake"), None, Some("fake-window"));
    world
        .host
        .set_display("office", None, None, Some("office-window"));
    world.host.set_title("office", Some("Office Agents"));
    world.host.set_stream("personal", Some(Stream::default()));
    let Answer::Status { host, .. } = world.engine().status(None) else {
        return Err("status answered no status".into());
    };
    let stream = |name: &str| {
        host.streams
            .iter()
            .find(|stream| stream.name == name)
            .cloned()
            .ok_or_else(|| format!("the host's streams give no {name}"))
    };
    let (office, personal) = (stream("office")?, stream("personal")?);
    let profile = |name: &str, from| ProfileHeld {
        profile: name.into(),
        from,
    };
    ensure_eq!(
        (office.terminal_app.clone(), office.title.clone()),
        (
            profile("office-window", NamedBy::Stream),
            TitleHeld {
                title: "Office Agents".into(),
                from: TitleFrom::Stream,
            }
        ),
        "office's terminal app and title"
    );
    ensure_eq!(
        (
            personal.multiplexer.clone(),
            personal.terminal_app.clone(),
            personal.view.clone(),
            personal.title.clone()
        ),
        (
            profile("fake", NamedBy::Host),
            profile("fake-window", NamedBy::Host),
            ViewHeld {
                view: View::Terminal,
                from: NamedBy::Neither,
            },
            TitleHeld {
                title: "personal".into(),
                from: TitleFrom::StreamName,
            }
        ),
        "personal's display and title"
    );
    ensure!(
        office.refused.is_none() && personal.refused.is_none(),
        "a stream refused: {:?}, {:?}",
        office.refused,
        personal.refused
    );
    let json = serde_json::to_value(&personal).map_err(|error| error.to_string())?;
    ensure_eq!(
        (
            json["multiplexer"]["from"].as_str(),
            json["view"]["view"].as_str(),
            json["view"]["from"].as_str(),
            json["terminal_app"]["profile"].as_str(),
            json["title"]["title"].as_str(),
            json["title"]["from"].as_str()
        ),
        (
            Some("host"),
            Some("terminal"),
            Some("neither"),
            Some("fake-window"),
            Some("personal"),
            Some("stream-name")
        ),
        "personal's display in the JSON form"
    );
    Ok(())
}

fn a_streams_stages_on_their_callers(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_stream(
        "work",
        Some(Stream {
            agents: Some(1),
            ..Stream::default()
        }),
    );
    world.host.set_stream("personal", Some(Stream::default()));
    world.has_wait("change", &["code"]);
    let in_work = |kind: &str, name: &str| -> Result<PlaceId, String> {
        launched(&world.engine.launch(&Launch {
            stream: Some("work".into()),
            ..launch(kind, name, Some("x"))
        }))?;
        let id = World::id(kind, name);
        world.settle(&id);
        Ok(id)
    };
    let held = in_work("change", "asks")?;
    super::settling::write_change(&world, "asks");
    let since = world.host.now();
    world.settle(&held);
    let running = in_work("fix", "running")?;
    world.host.advance(30);
    let waiting = in_work("fix", "waiting")?;
    ensure!(
        world
            .stage_state(&running, "code")
            .is_some_and(StageState::running),
        "the first fix's code does not run"
    );
    ensure_eq!(
        (
            world.stage_state(&held, "code"),
            world.stage_state(&waiting, "code")
        ),
        (
            Some(StageState::WaitingOnCaller),
            Some(StageState::WaitingForRoom)
        ),
        "the change's code and the waiting one's"
    );
    let work = stream_status(&world, "work")?;
    ensure_eq!(
        work.queue
            .iter()
            .map(|queued| (queued.place.clone(), queued.wants.clone()))
            .collect::<Vec<_>>(),
        vec![(
            waiting,
            RoomWanted::Stream {
                stream: "work".into(),
                bound: 1,
            }
        )],
        "work's queue"
    );
    ensure_eq!(
        work.waiting_on_caller,
        vec![CallerWait {
            place: held,
            stage: "code".into(),
            label: None,
            priority: 0,
            waits: StageWait::Caller {
                words: Some("its kind has code wait for its caller".into()),
                since: Some(since),
            },
        }],
        "work's stages on their callers"
    );
    let personal = stream_status(&world, "personal")?;
    ensure!(
        personal.queue.is_empty() && personal.waiting_on_caller.is_empty(),
        "personal gives a stage waiting: {:?} {:?}",
        personal.queue,
        personal.waiting_on_caller
    );
    Ok(())
}
