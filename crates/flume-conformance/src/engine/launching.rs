//! Launching: one place made, made ready at the revision its launch read,
//! and its first stage started, held or waiting. Its kind is named with
//! its version, with none, or by its identity. Or the launch is refused
//! whole, naming why (a-launch-makes-one-place-whole-or-leaves-nothing).

use super::agent_modes::mode_from;
use super::agent_settings::{to_code, to_verify};
use super::selected::STAGE_STARTED;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::Retry;
use flume_fakes::{Log, QUEUE_REMOTE};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "launch: a fix makes one place at the merge queue's base and starts its code stage",
            cites: &["S1", "1", "2", "6", "9", "35"],
            run: a_fix_launched,
        },
        Scenario {
            name: "launch: a first stage that is manual starts its agent at the launch, and the place waits on nobody",
            cites: &["7", "47", "130", "I6"],
            run: a_first_stage_that_is_manual,
        },
        Scenario {
            name: "launch: recipients named, from the caller's environment, or the launching session, fixed at the launch",
            cites: &["7", "8", "43"],
            run: recipients_at_the_launch,
        },
        Scenario {
            name: "launch: readiness fails; a change's place waits, a fix's starts with the step in its prompt",
            cites: &["S16", "11", "12"],
            run: readiness_fails,
        },
        Scenario {
            name: "launch: a retry of a first stage whose readiness failed readies the place at the revision its launch read, not the base's as it moved on",
            cites: &["12", "20"],
            run: a_retry_readies_at_the_launchs_revision,
        },
        Scenario {
            name: "launch: each step of the merge queue's equipping is named in status as it passed, in order, and the first stage starts",
            cites: &["S89", "12"],
            run: each_step_named_as_it_passed,
        },
        Scenario {
            name: "launch: a kind no declaration holds is refused, nothing made",
            cites: &["S15", "4", "19"],
            run: a_kind_no_declaration_holds,
        },
        Scenario {
            name: "launch: a kind with a stage of two agents is refused, nothing made",
            cites: &["S31", "4", "23"],
            run: a_stage_with_two_agents,
        },
        Scenario {
            name: "launch: a repository's kind notes whose stage write delivers report:notes.md, inside the place, is refused naming the kind, the stage, the path and {{state}}, nothing made",
            cites: &["4", "24"],
            run: a_report_inside_the_place,
        },
        Scenario {
            name: "launch: a kind whose stage delivers report:{{state}}/../notes.md, and another's report:{{state}}, are each refused naming the stage and the path, nothing made",
            cites: &["4", "24", "128"],
            run: a_report_that_leaves_the_places_own_folder,
        },
        Scenario {
            name: "launch: a repository's kind whose stage delivers committed:notes.md makes its place and begins its stage",
            cites: &["24"],
            run: a_committed_report_inside_the_place,
        },
        Scenario {
            name: "launch: a brief a later stage asks for and the launch lacks refuses it",
            cites: &["S22", "4", "27"],
            run: a_brief_a_later_stage_asks_for,
        },
        Scenario {
            name: "launch: a repository binding nothing refuses a landing kind and runs one that does not land",
            cites: &["S33", "105", "4"],
            run: no_binding,
        },
        Scenario {
            name: "launch: a binding naming a place profile flume does not hold is refused, naming the place profiles there are, nothing made",
            cites: &["105", "2", "20"],
            run: a_place_profile_flume_does_not_hold,
        },
        Scenario {
            name: "launch: two launches of one place at once make one place",
            cites: &["S11", "3", "75"],
            run: two_launches_at_once,
        },
        Scenario {
            name: "launch: a place keeps the kind its launch resolved",
            cites: &["S13", "8", "19", "20", "21"],
            run: a_kinds_version_changes,
        },
        Scenario {
            name: "launch: a refused make leaves no held state",
            cites: &["2", "3", "76"],
            run: a_refused_make,
        },
        Scenario {
            name: "launch: a place the place seam gives no location refuses the launch, nothing made",
            cites: &["2", "78"],
            run: no_location,
        },
        Scenario {
            name: "launch: a base whose head the fetcher refuses on the merge queue's remote, naming a failed fetch, refuses the launch, nothing made",
            cites: &["9", "2"],
            run: no_base_revision,
        },
        Scenario {
            name: "launch: a base no merge queue lands is cut at origin's after the fetcher's head of it for a launch, the host's own and its copy lagging it, bound to a merge queue or to none, and status says so",
            cites: &["S92", "9", "56", "126"],
            run: a_base_no_queue_lands,
        },
        Scenario {
            name: "launch: a base origin lacks, or of a repository with no origin, is cut at the host's own, and status says which",
            cites: &["9", "56", "126"],
            run: a_base_origin_lacks,
        },
        Scenario {
            name: "launch: a fetch of a base from origin that fails refuses the launch, nothing made",
            cites: &["9", "2", "126"],
            run: a_fetch_from_origin_fails,
        },
        Scenario {
            name: "launch: a change name the base or a live place holds refuses the launch",
            cites: &["3", "26"],
            run: a_change_name_taken,
        },
        Scenario {
            name: "launch: a change launched naming no version runs change@15, the newest of flume's own, its region main at propose with one session whose agent is in full from the kind, and status names flume/change@15",
            cites: &["22", "154", "19", "162"],
            run: no_version_named,
        },
        Scenario {
            name: "launch: a change launched as change@14 runs change@14, its region main at propose with one session whose agent is in full from the kind, and status names flume/change@14",
            cites: &["22", "154", "19", "162"],
            run: change_14_named,
        },
        Scenario {
            name: "launch: a change launched as change@13 runs change@13, its region main at propose with one session whose agent is in full from the kind, and status names flume/change@13",
            cites: &["22", "154", "19", "162"],
            run: change_13_named,
        },
        Scenario {
            name: "launch: a change launched as change@12 runs change@12, its region main at propose with one session whose agent is in full from the kind, and status names flume/change@12",
            cites: &["22", "154", "19", "162"],
            run: change_12_named,
        },
        Scenario {
            name: "launch: a change launched as change@11 runs change@11, its region main at propose with one session whose agent is in full from the kind, and status names flume/change@11",
            cites: &["22", "154", "19", "162"],
            run: change_11_named,
        },
        Scenario {
            name: "launch: a change launched as change@10 runs change@10, its region main at propose with one session whose agent is in full from the kind, and status names flume/change@10",
            cites: &["22", "154", "19", "162"],
            run: change_10_named,
        },
        Scenario {
            name: "launch: a change launched as change@9 runs change@9, its region main at propose with one session whose agent is in full from the kind, and status names flume/change@9",
            cites: &["22", "154", "19", "162"],
            run: change_9_named,
        },
        Scenario {
            name: "launch: a change launched as change@8 runs change@8, its region main at propose with one session whose agent is in full from the kind, and status names flume/change@8",
            cites: &["22", "154", "19", "162"],
            run: change_8_named,
        },
        Scenario {
            name: "launch: a change launched as change@6 runs change@6, its region main at propose with one session whose agent is in full from the kind, and status names flume/change@6",
            cites: &["22", "154", "19", "162"],
            run: change_6_named,
        },
        Scenario {
            name: "launch: a change launched as change@5 runs change@5, its first stage construct, its code stage one agent for the whole change and each stage's agent in full from the kind, and status names flume/change@5",
            cites: &["22", "154", "19", "162", "S119"],
            run: change_5_named,
        },
        Scenario {
            name: "launch: a change launched as change@4 runs change@4, its code stage one agent for the whole change and each stage's agent in full from the kind, and status names flume/change@4",
            cites: &["22", "154", "19", "162"],
            run: change_4_named,
        },
        Scenario {
            name: "launch: a change launched as change@3 runs change@3, its code stage one agent for the whole change, and status names change@3",
            cites: &["22", "154", "19", "S119"],
            run: change_3_named,
        },
        Scenario {
            name: "launch: a change launched as change@2 runs change@2, its code stage repeating per task group, and status names change@2",
            cites: &["22", "154", "19", "140"],
            run: change_2_named,
        },
        Scenario {
            name: "launch: a change launched as change@1 runs change@1, its code stage one agent for the whole change, and status names change@1",
            cites: &["22", "154", "19"],
            run: change_1_named,
        },
        Scenario {
            name: "launch: a launch naming change@16 is refused naming it and the versions flume holds, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14 and 15, nothing made",
            cites: &["4", "22", "154"],
            run: a_version_flume_does_not_hold,
        },
        Scenario {
            name: "launch: a launch naming change@2 where the repository declares change at version 1 is refused naming the version, nothing made",
            cites: &["4", "19", "154"],
            run: a_version_the_repository_does_not_hold,
        },
        Scenario {
            name: "launch: a change named with no version, in a repository that locks nothing, is named flume/change@15 by status, one named change@14 flume/change@14, one named change@13 flume/change@13, one named change@12 flume/change@12, one named change@11 flume/change@11, one named change@10 flume/change@10, one named change@9 flume/change@9, one named change@8 flume/change@8, one named change@7 flume/change@7, one named change@6 flume/change@6, one named change@5 flume/change@5, one named change@3 flume/change@3, one named change@2 flume/change@2, and one named change@1 flume/change@1",
            cites: &["22", "154", "19"],
            run: the_identity_status_names,
        },
        Scenario {
            name: "launch: a kind of a host's source named whole, locked by the host, runs that source's kind, status naming its identity",
            cites: &["154", "155", "191"],
            run: a_kind_of_a_hosts_source_named_whole,
        },
        Scenario {
            name: "launch: a stream whose multiplexer names a terminal profile flume does not carry is refused, naming the stream, the name and the terminal profiles carried, nothing made",
            cites: &["4", "190"],
            run: a_streams_multiplexer_flume_does_not_carry,
        },
        Scenario {
            name: "launch: a launch from a session whose terminal cannot keep what its address stands for is refused in the store's words, nothing made, and takes no answerer in its place",
            cites: &["7", "193"],
            run: a_launch_whose_session_is_not_kept_is_refused,
        },
        Scenario {
            name: "launch: a recipient that no event could hold, by the flag or by the environment, refuses the launch by its field before anything is fetched or made",
            cites: &["7", "193"],
            run: a_recipient_that_no_event_holds_refuses_the_launch,
        },
        Scenario {
            name: "launch: a launch from no session naming no recipient takes the answerer behind its stream, east/operator, which status gives as from the stream's answerer declared by acme",
            cites: &["7", "193", "S93"],
            run: a_launch_from_no_session_takes_its_streams_answerer,
        },
        Scenario {
            name: "launch: each stream its own answerer, a like launch in west taking west/operator",
            cites: &["143", "193"],
            run: each_stream_its_own_answerer,
        },
        Scenario {
            name: "launch: a launch in east naming west/planner, another stream's role acme declares, takes it from the launch",
            cites: &["7", "132", "193"],
            run: another_streams_role_named,
        },
        Scenario {
            name: "launch: a launch from a shell into a stream no role stands behind is refused naming the four ways to give a recipient, nothing made",
            cites: &["4", "7", "193"],
            run: a_launch_from_a_shell_into_a_stream_no_role_stands_behind,
        },
        Scenario {
            name: "launch: a launch from no session into a stream two roles stand behind is refused naming both roles and their sources, nothing made",
            cites: &["4", "7", "193"],
            run: two_roles_behind_one_stream,
        },
        Scenario {
            name: "launch: a launch naming an address no source declares, into a stream no role stands behind, is refused naming the address, nothing made",
            cites: &["4", "132", "193"],
            run: an_address_that_wakes_nothing_with_no_answerer,
        },
        Scenario {
            name: "launch: a launch naming an address no source declares, into a stream a role stands behind, is taken, and status says the address wakes nothing",
            cites: &["4", "132", "193"],
            run: an_address_that_wakes_nothing_behind_an_answerer,
        },
        Scenario {
            name: "launch: a launch naming an address a source declares carried, into a stream no role stands behind, is taken",
            cites: &["4", "132", "193"],
            run: a_carried_address,
        },
        Scenario {
            name: "launch: a chore in a repository whose origin carries a user and a token runs in work, the stream the host's selector gives its address, status giving the address acme/acme beside its repository and nothing holding the token",
            cites: &["56", "143"],
            run: the_address_kept_and_given,
        },
        Scenario {
            name: "launch: a place in a repository whose address is acme/acme takes the model the host gives that address's tables and the label its selector gives at its start",
            cites: &["32", "180"],
            run: its_starts_take_the_addresss_tables,
        },
        Scenario {
            name: "launch: a place held with no address takes its folder's tables at its start, its repository's origin read as acme/acme only after its launch",
            cites: &["32"],
            run: a_place_held_with_no_address,
        },
        Scenario {
            name: "launch: a launch naming a role's address and a name no pane holds keeps both as its recipients, from the launch, as they were after a refused submission and its retry",
            cites: &["7", "8"],
            run: a_role_and_a_reader_beside_it,
        },
        Scenario {
            name: "launch: a launch naming no recipient, with $FLUME_RECIPIENT unset, in the pane of east-planner, which acme gives east/planner, takes east/planner, from the standing agent east-planner declared by acme",
            cites: &["7", "132"],
            run: a_launch_from_a_standing_agents_pane,
        },
        Scenario {
            name: "launch: a launch naming no recipient, with $FLUME_RECIPIENT unset, in the pane of an agent acme gives east/planner and east/ops, is refused naming the agent, each address and --recipient, nothing made",
            cites: &["7", "8", "132"],
            run: a_launch_from_the_pane_of_two_addresses,
        },
        Scenario {
            name: "launch: a fix naming drv-a, on a host whose attachments name drv-a and drv-b, takes drv-a, its launch in drv-a's store alone",
            cites: &["7", "8", "102"],
            run: a_drive_an_attachment_names,
        },
        Scenario {
            name: "launch: a fix naming drv-z, on a host whose attachments name drv-a alone, takes local",
            cites: &["7", "8", "102"],
            run: a_drive_no_attachment_names,
        },
        Scenario {
            name: "launch: a fix naming no drive, on a host whose attachments name drv-a, takes local",
            cites: &["7", "8"],
            run: no_drive_named,
        },
        Scenario {
            name: "launch: a place keeps its attached drive once the attachments name it no more, its next stage's run committed in that drive's store by a core built afresh",
            cites: &["8", "77", "103"],
            run: the_drive_after_a_restart,
        },
        Scenario {
            name: "launch: a place launched with no drive named is of local: its events are in the store of local, and its held state holds no drive",
            cites: &["8", "103"],
            run: a_place_of_local,
        },
    ]
}

/// A world whose host's attachments name each of `drives`, the fake store
/// of each open beside `local`'s, as flume host opens each.
pub(super) fn attached_to(drives: &[&str]) -> World {
    let world = World::new();
    world.host.set_attached_drives(drives);
    for drive in drives {
        world.drives.open(drive);
    }
    world
}

/// `launch("fix", name, ...)` naming the drive `drive`.
pub(super) fn naming(name: &str, drive: Option<&str>) -> Launch {
    Launch {
        drive: drive.map(str::to_string),
        ..launch("fix", name, Some("x"))
    }
}

/// The drive the held record of the place `fix--<name>` keeps, and the
/// drives whose fake stores hold its launch, by its trace.
fn drive_and_stores(world: &World, name: &str) -> Result<(String, Vec<String>), String> {
    let held = world
        .held(&World::id("fix", name))
        .ok_or_else(|| format!("no place fix--{name}"))?;
    let trace = held.trace.as_ref().ok_or("the place names no trace")?;
    let holding = world
        .drives
        .open_stores()
        .into_iter()
        .filter(|(_, store)| store.place(&trace.trace).ok().flatten().is_some())
        .map(|(drive, _)| drive)
        .collect();
    Ok((held.place.drive, holding))
}

/// launching's "A drive that an attachment names".
fn a_drive_an_attachment_names(_: &()) -> Outcome {
    let world = attached_to(&["drv-a", "drv-b"]);
    let place = launched(&world.engine.launch(&naming("one", Some("drv-a"))))?;
    ensure_eq!(
        drive_and_stores(&world, "one")?,
        ("drv-a".to_string(), vec!["drv-a".to_string()]),
        "the place's drive, and the stores that hold its launch"
    );
    ensure_eq!(
        place.stream,
        StreamHeld {
            name: "drv-a".into(),
            from: StreamFrom::Drive,
            selector: None,
            control: None,
        },
        "the place's stream, its drive's"
    );
    Ok(())
}

/// launching's "A drive that no attachment names".
fn a_drive_no_attachment_names(_: &()) -> Outcome {
    let world = attached_to(&["drv-a"]);
    launched(&world.engine.launch(&naming("one", Some("drv-z"))))?;
    ensure_eq!(
        drive_and_stores(&world, "one")?,
        ("local".to_string(), vec!["local".to_string()]),
        "the place's drive, and the stores that hold its launch"
    );
    ensure!(world.drives.get("drv-z").is_none(), "a store of drv-z made");
    Ok(())
}

/// launching's "No drive".
fn no_drive_named(_: &()) -> Outcome {
    let world = attached_to(&["drv-a"]);
    let place = launched(&world.engine.launch(&naming("one", None)))?;
    ensure_eq!(
        drive_and_stores(&world, "one")?,
        ("local".to_string(), vec!["local".to_string()]),
        "the place's drive, and the stores that hold its launch"
    );
    ensure_eq!(
        place.stream,
        StreamHeld {
            name: DEFAULT_STREAM.into(),
            from: StreamFrom::Default,
            selector: None,
            control: None,
        },
        "the place's stream, local's"
    );
    Ok(())
}

/// launching's "The drive after a restart": the code stage waiting
/// for its caller, the attachments then naming no drive, and the stage started by
/// a core built afresh.
fn the_drive_after_a_restart(_: &()) -> Outcome {
    let world = attached_to(&["drv-a"]);
    world.stands_unready(REPOSITORY, "fix");
    launched(&world.engine.launch(&naming("one", Some("drv-a"))))?;
    world.host.set_attached_drives(&[]);
    world.terminal.comes_up(AgentState::Unknown);
    let id = World::id("fix", "one");
    world.stands_ready(REPOSITORY);
    let answer = world.engine().retry(&id, Retry::Current, None, false);
    ensure!(answer.refusal().is_none(), "the retry: {answer:?}");
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Started),
        "the code stage"
    );
    let started = |drive: &str| {
        world.drives.get(drive).map_or(0, |store| {
            store
                .events()
                .iter()
                .filter(|event| event.name() == STAGE_STARTED)
                .count()
        })
    };
    ensure_eq!(started("drv-a"), 1, "runs started in drv-a's store");
    ensure_eq!(started("local"), 0, "runs started in local's store");
    ensure_eq!(
        drive_and_stores(&world, "one")?.0,
        "drv-a",
        "the drive the place keeps"
    );
    Ok(())
}

/// launching's "A place of local".
fn a_place_of_local(_: &()) -> Outcome {
    let world = World::new();
    launched(&world.engine.launch(&naming("one", None)))?;
    let held = world.held(&World::id("fix", "one")).ok_or("no place")?;
    ensure_eq!(held.place.drive, "local", "the place's drive");
    let state = serde_json::to_value(&held).map_err(|error| error.to_string())?;
    ensure!(
        state.pointer("/place/drive").is_none(),
        "the held state holds a drive: {state}"
    );
    let trace = held.trace.ok_or("the held state names no trace")?;
    ensure!(
        world.drive.place(&trace.trace)?.is_some(),
        "local's store holds no place {}",
        trace.trace
    );
    Ok(())
}

/// The host's settings giving every stage of a kind's agents `model`.
fn every_stage_model(model: &str) -> KindSettings {
    KindSettings {
        every_stage: Settings {
            model: Some(model.into()),
            ..Settings::default()
        },
        stages: Default::default(),
    }
}

/// Where the current agent of `place` took its model.
fn model_given(world: &World, place: &PlaceId) -> Result<Option<Given>, String> {
    Ok(world
        .status(place)?
        .agent
        .ok_or("no agent")?
        .settings
        .from
        .get("model")
        .cloned())
}

fn the_address_kept_and_given(_: &()) -> Outcome {
    // The repository's address is read from its origin and kept, and the
    // URL is dropped.
    let world = World::new();
    world
        .git
        .set_origin_url(REPOSITORY, "https://user:sekrit@github.com/acme/acme.git");
    world.host.set_stream("work", Some(Stream::default()));
    world
        .host
        .name_stream(Some("acme/acme"), None, Some("work"));
    let place = launched(&world.engine.launch(&launch("chore", "one", Some("x"))))?;
    ensure_eq!(
        place.stream,
        StreamHeld {
            name: "work".into(),
            from: StreamFrom::HostRepository,
            selector: Some(super::streams::matching(Some("acme/acme"), None)),
            control: None,
        },
        "the place's stream"
    );
    let id = World::id("chore", "one");
    let status = world.status(&id)?;
    ensure_eq!(
        (status.repository.as_str(), status.address.as_deref()),
        (REPOSITORY, Some("acme/acme")),
        "the repository and its address in status"
    );
    let held = world.held(&id).ok_or("no place")?;
    ensure_eq!(
        held.place.address.as_deref(),
        Some("acme/acme"),
        "the held address"
    );
    let held = serde_json::to_string(&held).map_err(|error| error.to_string())?;
    ensure!(
        !held.contains("sekrit") && !held.contains("user:"),
        "the held state holds the origin's credential"
    );
    let status = serde_json::to_string(&status).map_err(|error| error.to_string())?;
    ensure!(!status.contains("token"), "status holds the token");
    Ok(())
}

fn its_starts_take_the_addresss_tables(_: &()) -> Outcome {
    // The address's tables are read at the start for the model, and its
    // selectors for the label
    // (an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order,
    // the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
    let world = World::new();
    world
        .git
        .set_origin_url(REPOSITORY, "git@github.com:acme/acme.git");
    world
        .host
        .set_settings(Some("acme/acme"), "chore", every_stage_model("haiku"));
    world
        .host
        .name_label(Some("acme/acme"), Some("chore"), Some("construction"));
    let place = launched(&world.engine.launch(&launch("chore", "one", Some("x"))))?;
    let id = World::id("chore", "one");
    ensure_eq!(
        model_given(&world, &id)?,
        Some(Given {
            layer: Layer::HostRepository,
            value: "haiku".into(),
            file: None,
        }),
        "the agent's model"
    );
    ensure_eq!(
        place.label,
        Some(LabelHeld {
            name: "construction".into(),
            from: LabelFrom::HostRepositoryKind,
            selector: Some(super::streams::matching(Some("acme/acme"), Some("chore"))),
        }),
        "the place's label"
    );
    Ok(())
}

fn a_place_held_with_no_address(_: &()) -> Outcome {
    // 32: a place launched with no address held takes its folder's tables
    // at a later start, though its origin now gives an address.
    let world = World::new();
    world
        .host
        .set_settings(Some(REPOSITORY), "chore", every_stage_model("opus"));
    world
        .host
        .set_settings(Some("acme/acme"), "chore", every_stage_model("haiku"));
    world.stands_unready(REPOSITORY, "chore");
    launched(&world.engine.launch(&launch("chore", "one", Some("x"))))?;
    let id = World::id("chore", "one");
    ensure_eq!(
        world.held(&id).ok_or("no place")?.place.address,
        None,
        "the held address"
    );
    world
        .git
        .set_origin_url(REPOSITORY, "git@github.com:acme/acme.git");
    world.stands_ready(REPOSITORY);
    if let Some(reason) = world
        .engine
        .retry(&id, Retry::Stage("code".into()), None, false)
        .refusal()
    {
        return Err(format!("the retry was refused: {reason}"));
    }
    ensure_eq!(
        model_given(&world, &id)?,
        Some(Given {
            layer: Layer::HostRepository,
            value: "opus".into(),
            file: None,
        }),
        "the agent's model"
    );
    Ok(())
}

fn the_identity_status_names(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    let fifteen = launched_as(&world, "change", "fifteen")?;
    ensure_eq!(
        fifteen.identity.as_deref(),
        Some("flume/change@15"),
        "the identity of a change named with no version"
    );
    let fourteen = launched_as(&world, "change@14", "fourteen")?;
    ensure_eq!(
        fourteen.identity.as_deref(),
        Some("flume/change@14"),
        "the identity of change@14"
    );
    let thirteen = launched_as(&world, "change@13", "thirteen")?;
    ensure_eq!(
        thirteen.identity.as_deref(),
        Some("flume/change@13"),
        "the identity of change@13"
    );
    let twelve = launched_as(&world, "change@12", "twelve")?;
    ensure_eq!(
        twelve.identity.as_deref(),
        Some("flume/change@12"),
        "the identity of change@12"
    );
    let eleven = launched_as(&world, "change@11", "eleven")?;
    ensure_eq!(
        eleven.identity.as_deref(),
        Some("flume/change@11"),
        "the identity of change@11"
    );
    let ten = launched_as(&world, "change@10", "ten")?;
    ensure_eq!(
        ten.identity.as_deref(),
        Some("flume/change@10"),
        "the identity of change@10"
    );
    let nine = launched_as(&world, "change@9", "nine")?;
    ensure_eq!(
        nine.identity.as_deref(),
        Some("flume/change@9"),
        "the identity of change@9"
    );
    let eight = launched_as(&world, "change@8", "eight")?;
    ensure_eq!(
        eight.identity.as_deref(),
        Some("flume/change@8"),
        "the identity of change@8"
    );
    let seven = launched_as(&world, "change@7", "seven")?;
    ensure_eq!(
        seven.identity.as_deref(),
        Some("flume/change@7"),
        "the identity of change@7"
    );
    let six = launched_as(&world, "change@6", "six")?;
    ensure_eq!(
        six.identity.as_deref(),
        Some("flume/change@6"),
        "the identity of change@6"
    );
    let five = launched_as(&world, "change@5", "five")?;
    ensure_eq!(
        five.identity.as_deref(),
        Some("flume/change@5"),
        "the identity of change@5"
    );
    let three = launched_as(&world, "change@3", "three")?;
    ensure_eq!(
        three.identity.as_deref(),
        Some("flume/change@3"),
        "the identity of change@3"
    );
    let two = launched_as(&world, "change@2", "two")?;
    ensure_eq!(
        two.identity.as_deref(),
        Some("flume/change@2"),
        "the identity of change@2"
    );
    let one = launched_as(&world, "change@1", "one")?;
    ensure_eq!(
        one.identity.as_deref(),
        Some("flume/change@1"),
        "the identity of change@1"
    );
    let held = world.held(&World::id("change", "one")).ok_or("no place")?;
    ensure!(!held.declared(1).repeats, "change@1's code repeats");
    Ok(())
}

fn a_kind_of_a_hosts_source_named_whole(_: &()) -> Outcome {
    use crate::seams::kinds::{entry, hash_of};
    let world = World::new();
    super::kind_sources::holds(&world, "acme", "/kinds/acme", &[("review", 2, '2')]);
    super::kind_sources::host_locks(&world, vec![entry("acme", "review", 2, &hash_of('2'))]);
    let place = launched(
        &world
            .engine
            .launch(&launch("acme/review@2", "one", Some("x"))),
    )?;
    ensure_eq!(
        (place.declared, place.identity.as_deref()),
        (Declared::Host, Some("acme/review@2")),
        "the kind run"
    );
    let held = world.held(&World::id("review", "one")).ok_or("no place")?;
    ensure_eq!(
        held.place.kind,
        super::kind_sources::packaged("review", 2),
        "the place's kind"
    );
    Ok(())
}

/// The change place `name` launched as `kind`, and its status.
fn launched_as(world: &World, kind: &str, name: &str) -> Result<flume_core::PlaceStatus, String> {
    launched(&world.engine.launch(&launch(kind, name, Some("plan it"))))?;
    world.status(&World::id("change", name))
}

fn no_version_named(_: &()) -> Outcome {
    a_chart_change_launched("change", 15)
}

fn change_14_named(_: &()) -> Outcome {
    a_chart_change_launched("change@14", 14)
}

fn change_13_named(_: &()) -> Outcome {
    a_chart_change_launched("change@13", 13)
}

fn change_12_named(_: &()) -> Outcome {
    a_chart_change_launched("change@12", 12)
}

fn change_11_named(_: &()) -> Outcome {
    a_chart_change_launched("change@11", 11)
}

fn change_10_named(_: &()) -> Outcome {
    a_chart_change_launched("change@10", 10)
}

fn change_9_named(_: &()) -> Outcome {
    a_chart_change_launched("change@9", 9)
}

fn change_8_named(_: &()) -> Outcome {
    a_chart_change_launched("change@8", 8)
}

fn change_6_named(_: &()) -> Outcome {
    a_chart_change_launched("change@6", 6)
}

/// A change launched as `kind` by a flume holding every version of its
/// own runs change at `version`, a statechart version: its region main at
/// propose with one session whose agent is in `full` from the kind, and
/// status naming `flume/change@<version>`.
fn a_chart_change_launched(kind: &str, version: u32) -> Outcome {
    let world = World::with_every_own_version();
    let status = launched_as(&world, kind, "plan")?;
    let identity = format!("flume/change@{version}");
    ensure_eq!(
        (
            status.kind.as_str(),
            status.version,
            status.identity.as_deref()
        ),
        ("change", version, Some(identity.as_str())),
        "the kind status names"
    );
    let id = World::id("change", "plan");
    world.settle(&id);
    ensure_eq!(
        super::statecharts::at(&world, &id, "main"),
        Some("propose".to_string()),
        "the region main"
    );
    let held = world.held(&id).ok_or("no place")?;
    ensure_eq!(held.place.branch, "change/plan", "the place's branch");
    let sessions: Vec<&str> = held
        .stages
        .iter()
        .map(|stage| stage.name.as_str())
        .collect();
    ensure_eq!(sessions, vec!["main.propose#1/1"], "the sessions");
    let start = held.stages[0].start.as_ref().ok_or("propose's start")?;
    ensure_eq!(
        start.settings.mode,
        Some(ModeSetting::Flume(Mode::Full)),
        "propose's start's mode"
    );
    ensure_eq!(
        mode_from(&world, &id)?,
        Some(Given {
            layer: Layer::Kind,
            value: "full".into(),
            file: None,
        }),
        "propose's mode"
    );
    Ok(())
}

fn change_5_named(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    let status = launched_as(&world, "change@5", "plan")?;
    ensure_eq!(
        (
            status.kind.as_str(),
            status.version,
            status.identity.as_deref()
        ),
        ("change", 5, Some("flume/change@5")),
        "the kind status names"
    );
    let held = world.held(&World::id("change", "plan")).ok_or("no place")?;
    ensure_eq!(
        held.stages.first().map(|stage| stage.name.as_str()),
        Some("construct"),
        "change@5's first stage"
    );
    one_agent_in_full_from_the_kind(&world, 5)
}

fn change_4_named(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    let status = launched_as(&world, "change@4", "plan")?;
    ensure_eq!(
        (
            status.kind.as_str(),
            status.version,
            status.identity.as_deref()
        ),
        ("change", 4, Some("flume/change@4")),
        "the kind status names"
    );
    one_agent_in_full_from_the_kind(&world, 4)
}

/// The change place `plan` launched in `world` at change@`version`: its
/// code stage one agent for the whole change, started once, and each
/// stage's agent given `full` by the kind through construct, code and
/// verify (one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify,
/// flumes-own-kinds-give-their-agents-full-and-one-way-to-ask).
fn one_agent_in_full_from_the_kind(world: &World, version: u32) -> Outcome {
    let id = World::id("change", "plan");
    let held = world.held(&id).ok_or("no place")?;
    let code = held.declared(1);
    ensure!(
        !code.repeats && code.agents.len() == 1,
        "change@{version}'s code is not one agent for the whole change: {code:?}"
    );
    let full = Some(Given {
        layer: Layer::Kind,
        value: "full".into(),
        file: None,
    });
    world.settle(&id);
    ensure_eq!(mode_from(world, &id)?, full, "construct's mode");
    to_code(world, &id, "plan")?;
    ensure_eq!(mode_from(world, &id)?, full, "code's mode");
    to_verify(world, &id, "plan")?;
    ensure_eq!(mode_from(world, &id)?, full, "verify's mode");
    ensure_eq!(
        world.held(&id).ok_or("no place")?.stages[1].starts,
        1,
        "code's starts"
    );
    Ok(())
}

fn change_3_named(_: &()) -> Outcome {
    let world = World::new();
    let status = launched_as(&world, "change@3", "plan")?;
    ensure_eq!(
        (
            status.kind.as_str(),
            status.version,
            status.identity.as_deref()
        ),
        ("change", 3, Some("flume/change@3")),
        "the kind status names"
    );
    let held = world.held(&World::id("change", "plan")).ok_or("no place")?;
    ensure_eq!(held.place.branch, "change/plan", "the place's branch");
    ensure!(!held.declared(1).repeats, "change@3's code repeats");
    Ok(())
}

fn change_2_named(_: &()) -> Outcome {
    let world = World::new();
    let status = launched_as(&world, "change@2", "plan")?;
    ensure_eq!(
        (
            status.kind.as_str(),
            status.version,
            status.identity.as_deref()
        ),
        ("change", 2, Some("flume/change@2")),
        "the kind status names"
    );
    let held = world.held(&World::id("change", "plan")).ok_or("no place")?;
    ensure_eq!(held.place.branch, "change/plan", "the place's branch");
    ensure!(held.declared(1).repeats, "change@2's code does not repeat");
    Ok(())
}

fn change_1_named(_: &()) -> Outcome {
    let world = World::new();
    let status = launched_as(&world, "change@1", "plan")?;
    ensure_eq!(
        (status.kind.as_str(), status.version),
        ("change", 1),
        "the kind status names"
    );
    let held = world.held(&World::id("change", "plan")).ok_or("no place")?;
    ensure_eq!(held.place.branch, "change/plan", "the place's branch");
    ensure!(!held.declared(1).repeats, "change@1's code repeats");
    Ok(())
}

fn a_version_flume_does_not_hold(_: &()) -> Outcome {
    let world = World::with_every_own_version();
    let reason = refused(&world.engine.launch(&launch("change@16", "plan", Some("x"))))?;
    ensure!(
        reason.contains("change@16")
            && reason.contains("versions 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15"),
        "the refusal names not the version and the versions held: {reason}"
    );
    nothing_made(&world)
}

fn a_version_the_repository_does_not_hold(_: &()) -> Outcome {
    let world = World::new();
    let declared = crate::fake_harness::flumes_own()
        .into_iter()
        .find(|kind| kind.name == "change" && kind.version == 1)
        .ok_or("no change@1")?;
    world.kinds.set_kinds(REPOSITORY, vec![declared]);
    let reason = refused(&world.engine.launch(&launch("change@2", "plan", Some("x"))))?;
    ensure!(
        reason.contains("change@2") && reason.contains("version 1"),
        "the refusal names not the version and the one declared: {reason}"
    );
    nothing_made(&world)
}

fn makes(log: &Log) -> usize {
    log.count("make")
}

fn a_fix_launched(_: &()) -> Outcome {
    let world = World::new();
    let remote = world.git.commit(REPOSITORY, "main", &["remote.rs"]);
    let local = world.git.commit(REPOSITORY, "main-local", &[]);
    world.git.set_branch(REPOSITORY, "main", &local);
    world.queue.set_base(
        REPOSITORY,
        "main",
        BaseRevision::At {
            revision: remote.clone(),
        },
    );
    // origin's main, elsewhere again, is not read where the merge queue
    // lands the base
    // (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin).
    let origins = world.git.commit(REPOSITORY, "origin-main", &["origin.rs"]);
    world.git.set_origin(REPOSITORY, "main", &origins);
    world.terminal.comes_up(AgentState::Unknown);
    let answer = world
        .engine
        .launch(&launch("fix", "one", Some("bump the pin")));
    let place = launched(&answer)?;
    ensure_eq!(place.branch, "fix/one", "the branch");
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "fix/one"),
        Some(remote),
        "the place's revision"
    );
    ensure_eq!(
        place.base_from,
        Some(BaseFrom::MergeQueue),
        "where the base was read"
    );
    ensure_eq!(
        world.fetcher.log.calls(),
        vec![format!("head {REPOSITORY} {QUEUE_REMOTE} main launch")],
        "the fetcher's one head, where the merge queue lands the base, and origin asked nothing"
    );
    ensure_eq!(world.place.log.count("ready"), 1, "readiness runs");
    ensure_eq!(
        place.stages[0].state,
        StageState::Started,
        "the code stage, its agent come up saying it started"
    );
    let agent = place.agent.ok_or("no agent in the answer")?;
    ensure_eq!(agent.state, AgentState::Unknown, "the agent's state");
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    ensure_eq!(
        world.terminal.log.count("send"),
        0,
        "prompts sent before the agent waits"
    );
    Ok(())
}

fn a_first_stage_that_is_manual(_: &()) -> Outcome {
    let world = World::new();
    let mut code = stage("code", Some(Deliverable::Commits), "{{brief}}");
    code.policy = Policy::Manual;
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("mend", true, vec![code])]);
    let place = launched(&world.engine.launch(&launch("mend", "one", Some("x"))))?;
    ensure!(
        place.stages[0].state.running(),
        "the code stage: {:?}",
        place.stages[0].state
    );
    ensure_eq!(world.place.log.count("ready"), 1, "readiness");
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    ensure!(
        place.waiting_on.is_none(),
        "the place waits on {:?}",
        place.waiting_on
    );
    Ok(())
}

fn recipients_at_the_launch(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.set_session(Some("pane-7"));
    let mut named = launch("fix", "named", Some("x"));
    named.recipients = vec!["operator".into(), "role:planner".into()];
    launched(&world.engine.launch(&named))?;
    world.host.set_recipient(Some("conductor"));
    launched(&world.engine().launch(&launch("fix", "variable", Some("x"))))?;
    world.host.set_recipient(None);
    launched(&world.engine().launch(&launch("fix", "session", Some("x"))))?;
    world.terminal.set_session(None);
    world.host.set_recipient(Some("someone else"));
    world.settle(&World::id("fix", "named"));
    for (name, recipients, from) in [
        (
            "named",
            vec!["operator", "role:planner"],
            RecipientsFrom::Launch,
        ),
        ("variable", vec!["conductor"], RecipientsFrom::Environment),
        ("session", vec!["pane-7"], RecipientsFrom::Session),
    ] {
        let status = world.status(&World::id("fix", name))?;
        ensure_eq!(
            status.recipients,
            recipients
                .iter()
                .map(|recipient| recipient.to_string())
                .collect::<Vec<_>>(),
            format!("the recipients of {name}")
        );
        ensure_eq!(
            status.recipients_from,
            Some(from),
            format!("where {name}'s recipients came from")
        );
    }
    Ok(())
}

fn readiness_fails(_: &()) -> Outcome {
    let world = World::new();
    world.place.set_readiness(
        REPOSITORY,
        &[("toolchain", false, "the toolchain did not install")],
    );
    let change = launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )?;
    ensure_eq!(
        change.stages[0].state,
        StageState::WaitingOnReadiness,
        "the change's construct stage"
    );
    let failed = change
        .readiness
        .failed()
        .ok_or("status names no failed step")?;
    ensure_eq!(failed.step, "toolchain", "the failed step");
    ensure_eq!(
        failed.words,
        "the toolchain did not install",
        "the step's words"
    );
    let fix = launched(&world.engine.launch(&launch("fix", "mend", Some("mend it"))))?;
    ensure_eq!(
        fix.stages[0].state,
        StageState::Begun,
        "the fix's code stage, its prompt sent at the launch"
    );
    let prompt = world
        .prompt(
            &World::id("fix", "mend"),
            &World::identity("fix", "mend", "code", 1),
        )
        .ok_or("no prompt")?;
    ensure!(
        prompt.contains("toolchain") && prompt.contains("the toolchain did not install"),
        "the fix's prompt lacks the step and its words: {prompt}"
    );
    ensure_eq!(world.terminal.log.count("open"), 1, "agents opened");
    Ok(())
}

fn a_retry_readies_at_the_launchs_revision(_: &()) -> Outcome {
    let world = World::new();
    let launched_at = world
        .git
        .branch_head(REPOSITORY, "main")
        .ok_or("main has no revision")?;
    world
        .place
        .set_readiness(REPOSITORY, &[("toolchain", false, "offline")]);
    let change = launched(&world.engine.launch(&launch("change", "plan", Some("x"))))?;
    ensure_eq!(
        change.stages[0].state,
        StageState::WaitingOnReadiness,
        "construct at the launch"
    );
    let moved = world.git.commit(REPOSITORY, "main", &["moved.rs"]);
    world
        .place
        .set_readiness(REPOSITORY, &[("toolchain", true, "installed")]);
    let id = World::id("change", "plan");
    if let Some(reason) = world
        .engine
        .retry(&id, Retry::Stage("construct".into()), None, false)
        .refusal()
    {
        return Err(format!("the retry was refused: {reason}"));
    }
    let readied = world.place.log.of("ready");
    ensure_eq!(readied.len(), 2, "readiness runs");
    ensure!(
        readied
            .iter()
            .all(|line| line.ends_with(&format!(" {launched_at}"))),
        "the place was not readied at the launch's revision {launched_at}, main now {moved}: {readied:?}"
    );
    ensure!(
        world
            .stage_state(&id, "construct")
            .is_some_and(StageState::running),
        "construct did not start"
    );
    Ok(())
}

fn each_step_named_as_it_passed(_: &()) -> Outcome {
    let world = World::new();
    let equipped = [
        ("toolchain", true, "activated"),
        ("proto install", true, "installed moon 2.6.1"),
        ("moon --version", true, "moon 2.6.1"),
        ("moon setup", true, "set up"),
    ];
    world.place.set_readiness(REPOSITORY, &equipped);
    let change = launched(&world.engine.launch(&launch("change", "plan", Some("x"))))?;
    let named: Vec<(&str, bool, &str)> = change
        .readiness
        .steps
        .iter()
        .map(|step| (step.step.as_str(), step.passed, step.words.as_str()))
        .collect();
    ensure_eq!(named, equipped.to_vec(), "the steps status names");
    ensure!(
        change.stages[0].state.running(),
        "construct did not start: {:?}",
        change.stages[0].state
    );
    Ok(())
}

pub(crate) fn nothing_made(world: &World) -> Outcome {
    ensure_eq!(makes(&world.place.log), 0, "makes");
    ensure!(world.store.places().is_empty(), "held state was left");
    ensure_eq!(world.terminal.log.count("open"), 0, "agents opened");
    ensure_eq!(world.terminal.log.count("send"), 0, "prompts sent");
    Ok(())
}

fn a_kind_no_declaration_holds(_: &()) -> Outcome {
    let world = World::new();
    let reason = refused(&world.engine.launch(&launch("bump", "one", Some("x"))))?;
    ensure!(
        reason.contains("bump"),
        "the refusal names no kind: {reason}"
    );
    nothing_made(&world)
}

fn a_stage_with_two_agents(_: &()) -> Outcome {
    let world = World::new();
    let mut code = stage("code", Some(Deliverable::Commits), "{{brief}}");
    code.agents.push(Settings::default());
    world
        .kinds
        .set_kinds(REPOSITORY, vec![kind("pair", true, vec![code])]);
    let reason = refused(&world.engine.launch(&launch("pair", "one", Some("x"))))?;
    ensure!(
        reason.contains("pair"),
        "the refusal names no kind: {reason}"
    );
    nothing_made(&world)
}

/// A repository's kind named `name` whose one stage `stage`, which does not
/// land, delivers `deliverable`.
fn delivering(name: &str, stage_name: &str, deliverable: Deliverable) -> Kind {
    kind(
        name,
        false,
        vec![stage(stage_name, Some(deliverable), "write {{brief}}")],
    )
}

/// launching's "A report inside the place": a report lies in the place's
/// own folder, so a stage that delivers one inside the place refuses the
/// launch whole (a-steps-report-is-written-where-no-gate-reads).
fn a_report_inside_the_place(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![delivering(
            "notes",
            "write",
            Deliverable::Report {
                path: "notes.md".into(),
            },
        )],
    );
    let reason = refused(&world.engine.launch(&launch("notes", "one", Some("x"))))?;
    ensure!(
        reason.contains("the kind repo/notes@1")
            && reason.contains("stage write")
            && reason.contains("report notes.md,")
            && reason.contains("{{state}}"),
        "the refusal names not the kind, the stage, the path and {{state}}: {reason}"
    );
    nothing_made(&world)
}

/// launching's "A report that leaves the place's own folder": a path under
/// `{{state}}` that climbs out of it by `..`, or names the folder itself,
/// refuses its launch (a-steps-report-is-written-where-no-gate-reads).
fn a_report_that_leaves_the_places_own_folder(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![
            delivering(
                "climbs",
                "write",
                Deliverable::Report {
                    path: "{{state}}/../notes.md".into(),
                },
            ),
            delivering(
                "folder",
                "read",
                Deliverable::Report {
                    path: "{{state}}".into(),
                },
            ),
        ],
    );
    for (name, stage, path) in [
        ("climbs", "write", "{{state}}/../notes.md"),
        ("folder", "read", "{{state}}"),
    ] {
        let reason = refused(&world.engine.launch(&launch(name, "one", Some("x"))))?;
        ensure!(
            reason.contains(&format!("stage {stage}"))
                && reason.contains(&format!("report {path},")),
            "the refusal of {name} names not its stage and its path: {reason}"
        );
        nothing_made(&world)?;
    }
    Ok(())
}

/// launching's "A committed report inside the place": a committed report
/// lies inside the place, in a commit, so its launch is made and its stage
/// begins (a-steps-report-is-written-where-no-gate-reads).
fn a_committed_report_inside_the_place(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![delivering(
            "notes",
            "write",
            Deliverable::CommittedReport {
                path: "notes.md".into(),
            },
        )],
    );
    let place = launched(&world.engine.launch(&launch("notes", "one", Some("x"))))?;
    ensure_eq!(makes(&world.place.log), 1, "makes");
    ensure_eq!(
        place.stages[0].state,
        StageState::Begun,
        "the stage, its prompt sent at the launch"
    );
    Ok(())
}

fn a_brief_a_later_stage_asks_for(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "review",
            false,
            vec![
                stage("code", Some(Deliverable::Commits), "code {{name}}"),
                stage("check", Some(Deliverable::Commits), "check {{brief}}"),
            ],
        )],
    );
    let reason = refused(&world.engine.launch(&launch("review", "one", None)))?;
    ensure!(
        reason.contains("check") && reason.contains("brief"),
        "the refusal names not the stage and the brief: {reason}"
    );
    nothing_made(&world)
}

fn no_binding(_: &()) -> Outcome {
    let world = World::new();
    let plain = "/plain";
    world.git.init(plain, "main");
    world.kinds.set_kinds(
        plain,
        vec![kind(
            "notes",
            false,
            vec![stage(
                "write",
                Some(Deliverable::Commits),
                "write {{brief}}",
            )],
        )],
    );
    let mut fix = launch("fix", "one", Some("x"));
    fix.repository = plain.into();
    let reason = refused(&world.engine.launch(&fix))?;
    ensure!(
        reason.contains("fix") && reason.contains("merge queue"),
        "the refusal names not the kind and the merge queue: {reason}"
    );
    nothing_made(&world)?;
    let mut notes = launch("notes", "one", Some("x"));
    notes.repository = plain.into();
    let place = launched(&world.engine.launch(&notes))?;
    ensure_eq!(
        place.stages[0].state,
        StageState::Begun,
        "the stage, its prompt sent at the launch"
    );
    ensure_eq!(
        makes(&world.place.log),
        1,
        "makes through the no-tool place"
    );
    ensure_eq!(world.queue.log.calls().len(), 0, "merge queue calls");
    Ok(())
}

fn a_place_profile_flume_does_not_hold(_: &()) -> Outcome {
    let world = World::new();
    world.kinds.set_binding(
        REPOSITORY,
        Binding {
            place: Some("groves".into()),
            change: Some("plans".into()),
            merge_queue: Some("queue".into()),
            claims: None,
        },
    );
    let reason = refused(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure!(
        reason.contains("groves") && reason.contains("trees"),
        "the refusal names not the profile asked for and the ones there are: {reason}"
    );
    nothing_made(&world)?;
    Ok(())
}

fn two_launches_at_once(_: &()) -> Outcome {
    let world = World::new();
    let other = world.engine();
    world.store.before_next_write(move || {
        let _ = other.launch(&launch("fix", "one", Some("from a send")));
    });
    let reason = refused(
        &world
            .engine
            .launch(&launch("fix", "one", Some("from a key"))),
    )?;
    ensure!(
        reason.contains(&World::id("fix", "one").0),
        "the refusal names not the place: {reason}"
    );
    ensure_eq!(makes(&world.place.log), 1, "makes");
    ensure_eq!(world.store.places().len(), 1, "places held");
    Ok(())
}

fn a_kinds_version_changes(_: &()) -> Outcome {
    let world = World::new();
    let first = world.git.branch_head(REPOSITORY, "main").ok_or("main")?;
    let mut version_one = kind(
        "bump",
        false,
        vec![stage("code", Some(Deliverable::Commits), "{{brief}}")],
    );
    world
        .kinds
        .set_kinds_at(REPOSITORY, &first, vec![version_one.clone()]);
    let one = launched(&world.engine.launch(&launch("bump", "one", Some("x"))))?;
    let second = world.git.commit(REPOSITORY, "main", &[".config/kinds"]);
    version_one.version = 2;
    version_one
        .stages
        .push(stage("check", Some(Deliverable::Commits), "{{brief}}"));
    world
        .kinds
        .set_kinds_at(REPOSITORY, &second, vec![version_one]);
    let two = launched(&world.engine.launch(&launch("bump", "two", Some("x"))))?;
    ensure_eq!((one.version, two.version), (1, 2), "the places' versions");
    ensure_eq!(one.declared, Declared::Repository, "the declaration");
    let held = world
        .held(&World::id("bump", "one"))
        .ok_or("no place one")?;
    ensure_eq!(held.place.kind.version, 1, "the first place's kind");
    ensure_eq!(held.stages.len(), 1, "the first place's stages");
    let status = match world.engine.status(None) {
        flume_core::Answer::Status { places, .. } => places,
        other => return Err(format!("status answered {other:?}")),
    };
    let versions: Vec<(String, u32)> = status
        .iter()
        .map(|place| (place.name.clone(), place.version))
        .collect();
    ensure_eq!(
        versions,
        vec![("one".to_string(), 1), ("two".to_string(), 2)],
        "the versions status names"
    );
    Ok(())
}

fn a_refused_make(_: &()) -> Outcome {
    let world = World::new();
    let location = World::id("fix", "one").0;
    world.place.occupy(&location);
    let reason = refused(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure!(
        reason.contains(&location),
        "the refusal names not the location: {reason}"
    );
    ensure!(world.store.places().is_empty(), "held state was left");
    ensure!(
        world.git.branch_head(REPOSITORY, "fix/one").is_none(),
        "a branch was left"
    );
    Ok(())
}

fn no_location(_: &()) -> Outcome {
    let world = World::new();
    world
        .place
        .refuse_locations("neither $XDG_DATA_HOME nor $HOME is set");
    let reason = refused(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure!(
        reason.contains("location") && reason.contains("$XDG_DATA_HOME"),
        "the refusal names not why: {reason}"
    );
    ensure_eq!(makes(&world.place.log), 0, "makes");
    ensure!(world.store.places().is_empty(), "held state was left");
    ensure!(
        world.git.branch_head(REPOSITORY, "fix/one").is_none(),
        "a branch was left"
    );
    Ok(())
}

/// seam-contracts' "No base revision readable": the fake fetcher refuses
/// the head of the base on the merge queue's remote, naming a failed
/// fetch, and the launch is refused naming it, nothing made.
fn no_base_revision(_: &()) -> Outcome {
    let world = World::new();
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("main")?;
    world
        .queue
        .set_base(REPOSITORY, "main", BaseRevision::At { revision: main });
    world.fetcher.refuse(
        REPOSITORY,
        QUEUE_REMOTE,
        "the fetch of main from the queue's remote failed",
    );
    let reason = refused(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure!(
        reason.contains("the fetch of main from the queue's remote failed"),
        "the refusal names no fetch: {reason}"
    );
    nothing_made(&world)
}

/// The repository's main at a first commit, and origin's two commits past
/// it, pushed from elsewhere, which the host's own main and its copy of
/// origin lack until a fetch.
pub(crate) fn origin_ahead(world: &World) -> Result<(Revision, Revision), String> {
    let local = world.git.branch_head(REPOSITORY, "main").ok_or("main")?;
    world.git.set_origin(REPOSITORY, "main", &local);
    world.git.set_branch(REPOSITORY, "origin-main", &local);
    world.git.commit(REPOSITORY, "origin-main", &["one.rs"]);
    let origins = world.git.commit(REPOSITORY, "origin-main", &["two.rs"]);
    world.git.push_remote(REPOSITORY, ORIGIN, "main", &origins);
    Ok((local, origins))
}

fn a_base_no_queue_lands(_: &()) -> Outcome {
    // A merge queue bound that lands no such base.
    let world = World::new();
    let (local, origins) = origin_ahead(&world)?;
    world
        .queue
        .set_base(REPOSITORY, "main", BaseRevision::Unlanded);
    ensure_eq!(
        world.history.origin_held(REPOSITORY, "main"),
        OriginBranch::At {
            revision: local.clone()
        },
        "the copy of origin's main, lagging it"
    );
    let place = launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure_eq!(
        world.fetcher.log.calls(),
        vec![format!("head {REPOSITORY} origin main launch")],
        "the fetcher's head of origin's main for the launch"
    );
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "fix/one"),
        Some(origins.clone()),
        "the place's revision, under a merge queue that lands no main"
    );
    ensure_eq!(
        place.base_from,
        Some(BaseFrom::Origin),
        "where the base was read"
    );
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "main"),
        Some(local.clone()),
        "the host's own main, moved"
    );
    let status = world.engine.status(Some(&World::id("fix", "one")));
    let flume_core::Answer::Status { places, .. } = status else {
        return Err(format!("status answered {status:?}"));
    };
    ensure_eq!(
        places.first().and_then(|place| place.base_from),
        Some(BaseFrom::Origin),
        "where status says the base was read"
    );
    // No merge queue bound at all, a kind that does not land.
    let world = World::new();
    let (local, origins) = origin_ahead(&world)?;
    world.kinds.set_binding(
        REPOSITORY,
        Binding {
            place: Some("trees".into()),
            change: None,
            merge_queue: None,
            claims: None,
        },
    );
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "tweak",
            false,
            vec![stage("code", Some(Deliverable::Commits), "{{brief}}")],
        )],
    );
    let place = launched(&world.engine.launch(&launch("tweak", "one", Some("x"))))?;
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "tweak/one"),
        Some(origins),
        "the place's revision, under no merge queue"
    );
    ensure_eq!(
        place.base_from,
        Some(BaseFrom::Origin),
        "where the base was read"
    );
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "main"),
        Some(local),
        "the host's own main, moved"
    );
    ensure_eq!(world.queue.log.calls().len(), 0, "merge queue calls");
    Ok(())
}

fn a_base_origin_lacks(_: &()) -> Outcome {
    let world = World::new();
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("main")?;
    world.git.set_branch(REPOSITORY, "trial", &main);
    let trial = world.git.commit(REPOSITORY, "trial", &["trial.rs"]);
    world.git.set_origin(REPOSITORY, "main", &main);
    world
        .queue
        .set_base(REPOSITORY, "trial", BaseRevision::Unlanded);
    let place = launched(&world.engine.launch(&Launch {
        base: "trial".into(),
        ..launch("fix", "one", Some("x"))
    }))?;
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "fix/one"),
        Some(trial),
        "the place's revision, origin holding no trial"
    );
    ensure_eq!(
        place.base_from,
        Some(BaseFrom::OriginLacks),
        "where the base was read"
    );
    let world = World::new();
    let main = world.git.branch_head(REPOSITORY, "main").ok_or("main")?;
    world
        .queue
        .set_base(REPOSITORY, "main", BaseRevision::Unlanded);
    let place = launched(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure_eq!(
        world.git.branch_head(REPOSITORY, "fix/one"),
        Some(main),
        "the place's revision, the repository having no origin"
    );
    ensure_eq!(
        place.base_from,
        Some(BaseFrom::NoOrigin),
        "where the base was read"
    );
    Ok(())
}

/// launching's "A fetch from origin that fails": the launch is refused
/// naming the fetcher's words for main on origin, nothing made.
fn a_fetch_from_origin_fails(_: &()) -> Outcome {
    let world = World::new();
    world
        .queue
        .set_base(REPOSITORY, "main", BaseRevision::Unlanded);
    world.git.origin_fails(
        REPOSITORY,
        "the fetch of main from origin failed: unreachable",
    );
    let reason = refused(&world.engine.launch(&launch("fix", "one", Some("x"))))?;
    ensure!(
        reason.contains("the fetch of main from origin failed: unreachable")
            && reason.contains("main on origin"),
        "the refusal names not the fetcher's words for main on origin: {reason}"
    );
    nothing_made(&world)
}

fn a_change_name_taken(_: &()) -> Outcome {
    let world = World::new();
    let base = world.git.branch_head(REPOSITORY, "main").ok_or("main")?;
    world.change.set(
        REPOSITORY,
        &base,
        "filed",
        ChangeFacts {
            archived: true,
            ..ChangeFacts::default()
        },
    );
    let reason = refused(&world.engine.launch(&launch("change", "filed", Some("x"))))?;
    ensure!(
        reason.contains("filed"),
        "the refusal names no change: {reason}"
    );
    launched(&world.engine.launch(&launch("change", "plan", Some("x"))))?;
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "spec",
            false,
            vec![stage(
                "write",
                Some(Deliverable::ChangeWritten),
                "{{brief}}",
            )],
        )],
    );
    let reason = refused(&world.engine.launch(&launch("spec", "plan", Some("x"))))?;
    ensure!(
        reason.contains("plan") && reason.contains(&World::id("change", "plan").0),
        "the refusal names not the live place: {reason}"
    );
    Ok(())
}

fn a_streams_multiplexer_flume_does_not_carry(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_display("trial", Some("cmux"), None, None);
    let reason = refused(&world.engine.launch(&Launch {
        stream: Some("trial".into()),
        ..launch("fix", "one", Some("x"))
    }))?;
    ensure!(
        reason.contains("trial")
            && reason.contains("cmux")
            && reason.contains("the terminal profiles there are: fake"),
        "the refusal: {reason}"
    );
    nothing_made(&world)
}

/// A run the scratch source `source` declares for a role of its own kind
/// `turn`, standing behind its address's stream where `answerer` holds.
fn role_run(source: &str, answerer: bool) -> RoleRun {
    RoleRun {
        source: source.into(),
        repository: REPOSITORY.into(),
        kind: "turn".into(),
        priority: 0,
        base: None,
        brief: None,
        name: None,
        intent: None,
        intent_brief: None,
        agents: RoleAgents::default(),
        answers: None,
        answerer,
        repositories: Vec::new(),
        kinds: Default::default(),
    }
}

/// The scratch host declares `stream`, and `source` declares
/// `<stream>/<role>` with a run, standing behind the stream where
/// `answerer` holds.
pub fn declares(world: &World, source: &str, address: &str, answerer: bool) {
    world
        .host
        .set_stream(stream_of(address), Some(Stream::default()));
    world
        .host
        .set_role(address, Some(role_run(source, answerer)));
}

/// The launching command runs in no session the terminal names, and its
/// environment names no recipient.
pub fn from_no_session(world: &World) {
    world.host.set_recipient(None);
    world.terminal.set_session(None);
}

/// A fix named `name` launched in `stream` naming `recipients`.
fn fix_in(stream: &str, name: &str, recipients: &[&str]) -> Launch {
    Launch {
        stream: Some(stream.into()),
        recipients: recipients.iter().map(|name| name.to_string()).collect(),
        ..launch("fix", name, Some("mend it"))
    }
}

/// The place's recipients and where they came from, as status gives
/// them.
fn recipients_of(
    world: &World,
    name: &str,
) -> Result<(Vec<String>, Option<RecipientsFrom>), String> {
    let status = world.status(&World::id("fix", name))?;
    Ok((status.recipients, status.recipients_from))
}

/// A launch from no session naming no recipient takes the answerer
/// behind its stream, and status gives it as from that answerer.
fn a_launch_from_no_session_takes_its_streams_answerer(_: &()) -> Outcome {
    let world = World::new();
    from_no_session(&world);
    declares(&world, "acme", "east/operator", true);
    launched(&world.engine.launch(&fix_in("east", "one", &[])))?;
    ensure_eq!(
        recipients_of(&world, "one")?,
        (
            vec!["east/operator".to_string()],
            Some(RecipientsFrom::Answerer {
                source: "acme".into()
            })
        ),
        "the place's recipients and where they came from"
    );
    Ok(())
}

/// A launch from a session whose terminal cannot keep what its address
/// stands for says so, and goes to nobody else, though an answerer stands
/// behind its stream.
fn a_launch_whose_session_is_not_kept_is_refused(_: &()) -> Outcome {
    let world = World::new();
    from_no_session(&world);
    declares(&world, "acme", "east/operator", true);
    world.terminal.set_session(Some("ops"));
    world.terminal.refuse_session(Some("the store is full"));
    let answer = world.engine.launch(&fix_in("east", "one", &[]));
    let refusal = answer.refusal().ok_or("the launch was taken")?;
    ensure!(refusal.contains("the store is full"), "{refusal}");
    ensure!(
        world.store.held(&World::id("fix", "one")).is_none(),
        "a place was made"
    );
    world.terminal.refuse_session(None);
    launched(&world.engine().launch(&fix_in("east", "one", &[])))?;
    ensure_eq!(
        recipients_of(&world, "one")?,
        (vec!["ops".to_string()], Some(RecipientsFrom::Session)),
        "the place's recipients once the session is kept"
    );
    Ok(())
}

/// A recipient of a launch is an asked name, by the flag and by the
/// environment alike: one that no event could hold refuses the launch, naming
/// its field, before the fetcher is asked anything.
fn a_recipient_that_no_event_holds_refuses_the_launch(_: &()) -> Outcome {
    let token = ["ghp_", "0123456789abcdefghijABCDEFGHIJ012345"].concat();
    let long = "o".repeat(201);
    let unfit = [
        "",
        "two\nlines",
        "/start",
        "ops at /home/someone/ops",
        &token,
        &long,
    ];
    for name in unfit {
        let world = World::new();
        world.fetcher.log.clear();
        world.host.set_recipient(None);
        let by_flag = world.engine().launch(&fix_in("default", "one", &[name]));
        world.host.set_recipient(Some(name));
        let by_variable = world.engine().launch(&fix_in("default", "one", &[]));
        for (answer, field) in [
            (by_flag, "--recipient "),
            (by_variable, "$FLUME_RECIPIENT "),
        ] {
            let refusal = answer.refusal().ok_or("the launch was taken")?;
            ensure!(refusal.starts_with(field), "{refusal}");
            ensure!(!refusal.contains(&token), "a secret in {refusal}");
        }
        ensure_eq!(world.fetcher.log.calls(), Vec::<String>::new(), "fetches");
        ensure!(
            world.store.held(&World::id("fix", "one")).is_none(),
            "a place was made"
        );
    }
    Ok(())
}

/// Each stream has its own answerer, and a launch in each takes its own.
fn each_stream_its_own_answerer(_: &()) -> Outcome {
    let world = World::new();
    from_no_session(&world);
    declares(&world, "acme", "east/operator", true);
    declares(&world, "acme", "west/operator", true);
    launched(&world.engine.launch(&fix_in("east", "one", &[])))?;
    launched(&world.engine().launch(&fix_in("west", "two", &[])))?;
    ensure_eq!(
        recipients_of(&world, "one")?.0,
        vec!["east/operator".to_string()],
        "east's place's recipients"
    );
    ensure_eq!(
        recipients_of(&world, "two")?.0,
        vec!["west/operator".to_string()],
        "west's place's recipients"
    );
    Ok(())
}

/// A launch naming another stream's role takes it from the launch.
fn another_streams_role_named(_: &()) -> Outcome {
    let world = World::new();
    from_no_session(&world);
    declares(&world, "acme", "east/operator", true);
    declares(&world, "acme", "west/planner", false);
    launched(
        &world
            .engine
            .launch(&fix_in("east", "one", &["west/planner"])),
    )?;
    ensure_eq!(
        recipients_of(&world, "one")?,
        (
            vec!["west/planner".to_string()],
            Some(RecipientsFrom::Launch)
        ),
        "the place's recipients and where they came from"
    );
    Ok(())
}

/// A launch from a shell into a stream no role stands behind is refused,
/// naming the four ways to give a recipient, and makes nothing.
fn a_launch_from_a_shell_into_a_stream_no_role_stands_behind(_: &()) -> Outcome {
    let world = World::new();
    from_no_session(&world);
    declares(&world, "acme", "east/operator", true);
    let reason = refused(&world.engine.launch(&fix_in(DEFAULT_STREAM, "one", &[])))?;
    for way in [
        "--recipient",
        "$FLUME_RECIPIENT",
        "session",
        "stream default",
    ] {
        ensure!(reason.contains(way), "the refusal names no {way}: {reason}");
    }
    nothing_made(&world)
}

/// A launch into a stream two roles stand behind is refused, naming both
/// roles and their sources, and makes nothing.
fn two_roles_behind_one_stream(_: &()) -> Outcome {
    let world = World::new();
    from_no_session(&world);
    declares(&world, "acme", "east/operator", true);
    declares(&world, "beta", "east/door", true);
    let reason = refused(&world.engine.launch(&fix_in("east", "one", &[])))?;
    ensure!(
        reason.contains("east/operator, declared by acme")
            && reason.contains("east/door, declared by beta"),
        "the refusal names not both roles and their sources: {reason}"
    );
    nothing_made(&world)
}

/// A launch naming an address that wakes nothing, into a stream with no
/// answerer, is refused naming the address and the stream, and makes
/// nothing.
fn an_address_that_wakes_nothing_with_no_answerer(_: &()) -> Outcome {
    let world = World::new();
    declares(&world, "acme", "east/operator", true);
    let reason = refused(
        &world
            .engine
            .launch(&fix_in(DEFAULT_STREAM, "one", &["east/planner"])),
    )?;
    ensure!(
        reason.contains("east/planner") && reason.contains("stream default"),
        "the refusal names not the address and the stream: {reason}"
    );
    nothing_made(&world)
}

/// A launch naming an address that wakes nothing, into a stream with an
/// answerer, is taken. Once an end stands pending for the address, status
/// says that it wakes nothing.
fn an_address_that_wakes_nothing_behind_an_answerer(_: &()) -> Outcome {
    let world = World::new();
    declares(&world, "acme", "east/operator", true);
    launched(
        &world
            .engine
            .launch(&fix_in("east", "one", &["east/planner"])),
    )?;
    ensure_eq!(
        recipients_of(&world, "one")?,
        (
            vec!["east/planner".to_string()],
            Some(RecipientsFrom::Launch)
        ),
        "the place's recipients and where they came from"
    );
    let id = World::id("fix", "one");
    world.settle(&id);
    world.queue.plan_submits(vec![flume_fakes::Plan::Hold]);
    super::settling::deliver_fix(&world, &id);
    world.settle(&id);
    let host = match world.engine().status(None) {
        flume_core::Answer::Status { host, .. } => host,
        other => return Err(format!("status answered {other:?}")),
    };
    let planner = host
        .addresses
        .iter()
        .find(|address| address.address == "east/planner")
        .ok_or("status names no east/planner")?;
    ensure!(
        !planner.pending.is_empty(),
        "no end pending for east/planner"
    );
    ensure_eq!(
        planner.wakes_nothing.as_deref(),
        Some("no source of the host declares east/planner"),
        "why the address wakes nothing"
    );
    Ok(())
}

/// A launch naming an address a source declares carried is taken
/// (a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares).
fn a_carried_address(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_carried(
        "north/planner",
        Some(CarriedRole {
            source: "acme".into(),
            answers: None,
        }),
    );
    launched(
        &world
            .engine
            .launch(&fix_in(DEFAULT_STREAM, "one", &["north/planner"])),
    )?;
    ensure_eq!(
        recipients_of(&world, "one")?.0,
        vec!["north/planner".to_string()],
        "the place's recipients"
    );
    Ok(())
}

/// A role's address and a reader beside it: the recipients
/// `madswan/planner` and `boomdrive`, a name no pane holds, each from the
/// launch and as they were after a refused submission and its retry
/// (a-launch-fixes-what-its-place-runs).
fn a_role_and_a_reader_beside_it(_: &()) -> Outcome {
    let world = World::new();
    world.queue.plan_submits(vec![
        flume_fakes::Plan::Refuse("the queue is closed".into()),
        flume_fakes::Plan::Hold,
    ]);
    declares(&world, "acme", "madswan/planner", false);
    let named = fix_in("madswan", "one", &["madswan/planner", "boomdrive"]);
    launched(&world.engine.launch(&named))?;
    let id = World::id("fix", "one");
    let both = (
        vec!["madswan/planner".to_string(), "boomdrive".to_string()],
        Some(RecipientsFrom::Launch),
    );
    ensure_eq!(
        recipients_of(&world, "one")?,
        both.clone(),
        "the place's recipients and where they came from"
    );
    world.settle(&id);
    super::settling::deliver_fix(&world, &id);
    world.settle(&id);
    let retried = world.engine.retry(&id, Retry::Submission, None, false);
    ensure!(retried.refusal().is_none(), "the retry: {retried:?}");
    ensure_eq!(world.queue.log.count("submit"), 2, "submissions");
    ensure_eq!(
        recipients_of(&world, "one")?,
        both,
        "the place's recipients after a refused submission and its retry"
    );
    Ok(())
}

/// acme gives each of `addresses` the standing agent `east-planner` in
/// the session `east`, the fake terminal holds it there, and the
/// launching command runs in its pane with no recipient in its
/// environment.
fn in_east_planners_pane(world: &World, addresses: &[&str]) {
    world.host.set_stream("east", Some(Stream::default()));
    for address in addresses {
        world.host.set_standing(
            address,
            Some(StandingAgent {
                source: "acme".into(),
                agent: "east-planner".into(),
                session: Some("east".into()),
                answers: None,
                answerer: false,
            }),
        );
    }
    let at = world
        .terminal
        .add_agent(Some("east"), "east-planner", AgentState::Waiting);
    world.terminal.set_session(Some(&at));
    world.host.set_recipient(None);
}

/// A launch from a standing agent's pane takes the agent's address as its
/// recipient. Status gives where the recipient came from, the standing
/// agent and its source, in its JSON form too.
fn a_launch_from_a_standing_agents_pane(_: &()) -> Outcome {
    let world = World::new();
    in_east_planners_pane(&world, &["east/planner"]);
    launched(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    ensure_eq!(
        recipients_of(&world, "one")?,
        (
            vec!["east/planner".to_string()],
            Some(RecipientsFrom::Standing {
                agent: "east-planner".into(),
                source: "acme".into(),
            })
        ),
        "the place's recipients and where they came from"
    );
    let from = serde_json::to_value(world.status(&World::id("fix", "one"))?.recipients_from)
        .map_err(|error| format!("recipients_from as JSON: {error}"))?;
    ensure_eq!(
        (
            from["from"].as_str(),
            from["agent"].as_str(),
            from["source"].as_str()
        ),
        (Some("standing"), Some("east-planner"), Some("acme")),
        "recipients_from in the JSON form"
    );
    Ok(())
}

/// A launch from the pane of an agent standing for two addresses is
/// refused, naming the agent and each address, and makes nothing.
fn a_launch_from_the_pane_of_two_addresses(_: &()) -> Outcome {
    let world = World::new();
    in_east_planners_pane(&world, &["east/planner", "east/ops"]);
    let reason = refused(&world.engine.launch(&launch("fix", "one", Some("mend it"))))?;
    ensure_eq!(
        reason.as_str(),
        "the agent east-planner this command runs in stands for east/ops and east/planner: \
         name which with --recipient",
        "the refusal"
    );
    nothing_made(&world)?;
    ensure!(
        world.git.branch_head(REPOSITORY, "fix/one").is_none(),
        "the branch was made"
    );
    ensure!(
        world.queue.submissions(REPOSITORY, "fix/one").is_empty(),
        "the merge queue holds a submission of it"
    );
    Ok(())
}
