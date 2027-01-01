//! flume host doing each live control that a member asks in flume's store,
//! over the fakes: each control of a store that the host has not answered,
//! done once in the store's settled order and answered once under the
//! host's id for the store's drive; a stream's pause, drain and resume for
//! the drive's places, a place's priority, a move that gives a place a new
//! stream for its later agents, its running agent staying where it opened,
//! or is not done where the host does not run the stream or it drains, and
//! the record that decides each answer
//! (a-live-control-is-the-clouds-on-every-host,
//! flume-host-does-each-live-control-and-each-host-answers-it,
//! flume-host-does-each-live-control-once-and-its-record-decides-the-answer,
//! a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place,
//! a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
//! Each scenario cites the clauses of streams, the queue and priority that
//! it holds.

use super::selected::PLACE_PRIORITY_CHANGED;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, ControlsDone, HostStatus, RoomWanted, StreamControls};
use flume_fakes::FakeDriveStore;
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "live controls: a pause and then a resume of work committed together are each answered done, the pause's answer first, and status gives work neither paused nor draining",
            cites: &["143", "70"],
            run: two_controls_of_one_stream_in_their_order,
        },
        Scenario {
            name: "live controls: a pause of work in an attached drive's store is answered done naming the host's id for it, and holds that drive's place waiting, naming the pause, while a place of local starts",
            cites: &["143", "70"],
            run: a_pause_of_an_attached_drives_stream,
        },
        Scenario {
            name: "live controls: a pause another host answered is done and answered again under this host's id",
            cites: &["143", "70"],
            run: a_control_another_host_answered,
        },
        Scenario {
            name: "live controls: a pause of a stream the host does not run is answered not done, naming it, and no stream is paused",
            cites: &["143", "70"],
            run: a_stream_the_host_does_not_run,
        },
        Scenario {
            name: "live controls: a pause, a drain and a resume of work in turn mark it paused, then paused and draining, then neither, each answered done",
            cites: &["143", "70"],
            run: pause_drain_and_resume,
        },
        Scenario {
            name: "live controls: a second pause of a paused stream is answered done, saying it was paused already, and the first pause's mark stands",
            cites: &["143", "70"],
            run: a_pause_of_a_paused_stream,
        },
        Scenario {
            name: "live controls: each store's answer names the host's id for its drive, none for local, and holds no event of the other's control",
            cites: &["143", "70"],
            run: the_hosts_id_in_the_answer,
        },
        Scenario {
            name: "live controls: on a host with room, a fix of local launched in work paused for local waits for room, naming work and the pause, waiting on the host, while a fix of an attached drive launched in work starts",
            cites: &["143", "70"],
            run: a_paused_stream_on_a_host_with_room,
        },
        Scenario {
            name: "live controls: once a resume of work is done and the host settles, the fix that waited on the pause starts its code stage",
            cites: &["143", "70"],
            run: resumed,
        },
        Scenario {
            name: "live controls: status gives work paused for local by the pause's id, with the time flume host did it, and personal no mark",
            cites: &["143", "70"],
            run: a_paused_stream_in_status,
        },
        Scenario {
            name: "live controls: with work draining for an attached drive, a launch of that drive's fix in work is refused, naming work and the drain, and nothing is made, while a launch of local's fix in work is taken",
            cites: &["143", "4"],
            run: a_launch_into_a_draining_stream,
        },
        Scenario {
            name: "live controls: a change of local in work while work drains for local runs on, its next stage starting in work once its first delivers",
            cites: &["143", "70"],
            run: a_place_already_in_the_stream,
        },
        Scenario {
            name: "live controls: a reprioritise of a fix waiting for room to 7 commits PlacePriorityChanged 7 before its answer done, and status and the store give the fix the priority 7",
            cites: &["70", "143"],
            run: a_waiting_place_reprioritised,
        },
        Scenario {
            name: "live controls: a reprioritise whose PlacePriorityChanged the store refuses is answered not done with the store's words, and the fix keeps the priority 0",
            cites: &["70", "143"],
            run: a_priority_the_store_refuses,
        },
        Scenario {
            name: "live controls: a reprioritise and a move whose turns the store took and answered as refused are each answered done, once, and not also not done",
            cites: &["70", "143"],
            run: a_control_the_store_took_and_answered_as_refused,
        },
        Scenario {
            name: "live controls: a move of a running change from work to personal, the controls done twice, is answered done once, naming personal; status gives the change personal from move, naming the control, and the change holds the answer; its construct agent runs on in work's session, status giving it work, and counts against personal; and its code agent opens in personal's session",
            cites: &["143", "70"],
            run: a_move_gives_a_running_change_a_new_stream,
        },
        Scenario {
            name: "live controls: a move to work of a change in work from launch is answered done, saying the change ran in work already, so nothing changed, and status gives the change work from launch",
            cites: &["143", "70", "8"],
            run: a_move_to_the_places_own_stream,
        },
        Scenario {
            name: "live controls: with work and personal at one agent each, a fix whose code waits for room in work, moved to personal, starts its code in personal's session while work's fix runs on, and the store holds one wait of it, begun before the move and ended at its start",
            cites: &["143", "70"],
            run: a_waiting_stage_moved_waits_in_the_new_stream,
        },
        Scenario {
            name: "live controls: a change whose construct runs in work under work-1, moved to personal, whose pool holds personal-1, starts its code under personal-1 by the pool's strategy, and the construct's start keeps work-1",
            cites: &["143", "70", "145"],
            run: a_moved_places_later_agent_takes_the_new_pools_account,
        },
        Scenario {
            name: "live controls: a move to nightly, which the host does not declare, of a change in work, the controls done twice, is answered not done once, naming nightly and that the host's configuration does not declare it; the change stays in work from launch and holds the answer",
            cites: &["143", "70", "8"],
            run: a_move_to_a_stream_the_host_does_not_run,
        },
        Scenario {
            name: "live controls: with personal draining for local, a move to personal of a change in work is answered not done, naming personal and the drain's control, and the change stays in work from launch",
            cites: &["143", "70", "8"],
            run: a_move_to_a_draining_stream,
        },
        Scenario {
            name: "live controls: a move to personal of a place the store holds launched in work and live, of which this host holds no document, is left unanswered, and the store gives the place work",
            cites: &["143", "70", "102", "8"],
            run: a_move_of_a_place_this_host_does_not_hold,
        },
        Scenario {
            name: "live controls: a move of a running change from work to personal whose answer the store refuses changes nothing, and is done and answered once by a core built afresh once the store takes it; status gives the change personal from move, and the change holds the answer",
            cites: &["143", "70", "77"],
            run: a_move_done_before_a_restart,
        },
        Scenario {
            name: "live controls: a place of the repository whose host's selector gives work, moved by a live control to personal, is answered done and runs its later stages in personal, from move naming the control, after the selectors give the repository east",
            cites: &["8", "143"],
            run: a_live_controls_move_of_the_place,
        },
        Scenario {
            name: "live controls: a construct of a place in east whose prompt listed east/ops, moved to west while it runs, stops short naming ops, and its end stands pending for east/ops alone",
            cites: &["S93", "41", "143"],
            run: a_moved_agents_stop_short_names_its_own_streams_role,
        },
        Scenario {
            name: "live controls: a reprioritise of a place the store holds live and this host holds no document of is left unanswered",
            cites: &["70", "102"],
            run: a_place_this_host_does_not_hold,
        },
        Scenario {
            name: "live controls: a move of a place that this host dropped is answered not done, its work over, and one of a place that another host dropped is left to it",
            cites: &["143", "63"],
            run: a_place_whose_work_is_over,
        },
        Scenario {
            name: "live controls: a pause and a resume done while the store refuses each answer are answered done by a core built afresh once it takes them, work neither paused nor draining and the drive's controls recording neither",
            cites: &["70", "77"],
            run: a_restart_before_the_answers,
        },
        Scenario {
            name: "live controls: a reprioritise whose answer the store refuses leaves the fix's priority as it was, and once the fix is dropped and the store takes the answer it is answered not done, once",
            cites: &["70", "62", "63"],
            run: a_refused_control_of_a_place_dropped_since,
        },
    ]
}

/// The attached drive of these scenarios, and the host's id for it.
const ATTACHED: &str = "drv-a";
const HOST_ID: &str = "hst-a";

/// The time each control of these scenarios was asked at.
const ASKED_AT: &str = "2026-12-11T09:00:00Z";

/// The host's id for the drive `drive`, as the attachment of the account
/// that holds it names it: `hst-a` for the attached drive, none for local.
fn host_of(drive: &str) -> Option<&'static str> {
    (drive == ATTACHED).then_some(HOST_ID)
}

/// A live control `id` with the act `act`, asked and not answered.
pub(super) fn control(id: &str, act: ControlActFacts) -> ControlFacts {
    ControlFacts {
        id: id.into(),
        act,
        at: ASKED_AT.into(),
        answers: vec![],
    }
}

pub(super) fn pause(id: &str, stream: &str) -> ControlFacts {
    control(
        id,
        ControlActFacts::Pause {
            stream: stream.into(),
        },
    )
}

fn drain(id: &str, stream: &str) -> ControlFacts {
    control(
        id,
        ControlActFacts::Drain {
            stream: stream.into(),
        },
    )
}

fn resume(id: &str, stream: &str) -> ControlFacts {
    control(
        id,
        ControlActFacts::Resume {
            stream: stream.into(),
        },
    )
}

/// Commits the asks of `controls` together to `store`, as the store's sync
/// brings them from the page.
pub(super) fn ask(store: &FakeDriveStore, controls: &[&ControlFacts]) -> Outcome {
    let asks: Vec<Event> = controls
        .iter()
        .map(|control| control.asked_event())
        .collect();
    store.commit(&asks)?;
    Ok(())
}

/// flume host doing the controls of `drive`'s store as its lead does, under
/// the host's id for the drive, nothing refused.
pub(super) fn answer(world: &World, drive: &str) -> Result<ControlsDone, String> {
    let done = world.engine().answer_controls(drive, host_of(drive))?;
    ensure!(
        done.refused.is_empty(),
        "{drive}'s controls refused: {:?}",
        done.refused
    );
    Ok(done)
}

/// The answer of `id` that `store` holds under `host`.
fn answer_of(
    store: &FakeDriveStore,
    id: &str,
    host: Option<&str>,
) -> Result<ControlAnswerFacts, String> {
    store
        .controls()?
        .into_iter()
        .find(|control| control.id == id)
        .ok_or_else(|| format!("the store holds no control {id}"))?
        .answer_of(host)
        .cloned()
        .ok_or_else(|| format!("the store holds no answer of {id} by {host:?}"))
}

/// The host's part of status.
fn host(world: &World) -> Result<HostStatus, String> {
    match world.engine().status(None) {
        Answer::Status { host, .. } => Ok(host),
        other => Err(format!("status answered {other:?}")),
    }
}

/// A drive's marks on a stream as these scenarios compare them: the drive,
/// and the ids of the controls that paused the stream and drain it.
type Marks = (String, Option<String>, Option<String>);

/// The marks status gives the stream `stream`, each drive with the ids of
/// the controls that paused it and drain it.
fn marks(world: &World, stream: &str) -> Result<Vec<Marks>, String> {
    let host = host(world)?;
    let of = host
        .streams
        .iter()
        .find(|given| given.name == stream)
        .ok_or_else(|| format!("status gives no stream {stream}"))?;
    Ok(of
        .controls
        .iter()
        .map(
            |StreamControls {
                 drive,
                 paused,
                 draining,
             }| {
                (
                    drive.clone(),
                    paused.as_ref().map(|mark| mark.control.clone()),
                    draining.as_ref().map(|mark| mark.control.clone()),
                )
            },
        )
        .collect())
}

/// The host declares `work`, at `agents` where given, and `personal`.
fn work_and_personal(world: &World, agents: Option<u32>) {
    world.host.set_stream(
        "work",
        Some(Stream {
            agents,
            ..Stream::default()
        }),
    );
    world.host.set_stream("personal", Some(Stream::default()));
}

/// A fix `name` of `drive` launched in `stream` and settled once.
fn fix_in(world: &World, name: &str, stream: &str, drive: Option<&str>) -> Result<PlaceId, String> {
    launched(&world.engine.launch(&Launch {
        stream: Some(stream.into()),
        drive: drive.map(str::to_string),
        ..launch("fix", name, Some("x"))
    }))?;
    let id = World::id("fix", name);
    world.settle(&id);
    Ok(id)
}

/// The place of each `LiveControlAnswered` of `store`'s log, by the
/// control's id, in order.
fn answered_in_order(store: &FakeDriveStore) -> Vec<String> {
    store
        .events()
        .iter()
        .filter_map(|event| match event {
            Event::LiveControlAnswered(answered) => Some(answered.id.0.clone()),
            _ => None,
        })
        .collect()
}

fn two_controls_of_one_stream_in_their_order(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, None);
    let (paused, resumed) = (pause("ctl-1", "work"), resume("ctl-2", "work"));
    ask(&world.drive, &[&paused, &resumed])?;
    let done = answer(&world, LOCAL_DRIVE)?;
    ensure_eq!(
        done.answered
            .iter()
            .map(|(id, answer)| (id.as_str(), answer.done))
            .collect::<Vec<_>>(),
        vec![("ctl-1", true), ("ctl-2", true)],
        "the controls answered"
    );
    ensure_eq!(
        answered_in_order(&world.drive),
        vec!["ctl-1".to_string(), "ctl-2".to_string()],
        "the answers in the store's log"
    );
    ensure_eq!(marks(&world, "work")?, vec![], "work's marks");
    Ok(())
}

fn a_pause_of_an_attached_drives_stream(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_attached_drives(&[ATTACHED]);
    let attached = world.drives.open(ATTACHED);
    work_and_personal(&world, Some(1));
    let third = fix_in(&world, "three", "work", None)?;
    ensure!(
        world
            .stage_state(&third, "code")
            .is_some_and(StageState::running),
        "the third place's code stage does not run"
    );
    let theirs = fix_in(&world, "one", "work", Some(ATTACHED))?;
    let ours = fix_in(&world, "two", "work", None)?;
    for id in [&theirs, &ours] {
        ensure_eq!(
            world.stage_state(id, "code"),
            Some(StageState::WaitingForRoom),
            format!("{id}'s code stage")
        );
    }
    let paused = pause("ctl-pause", "work");
    ask(&attached, &[&paused])?;
    for drive in world.drives.drives()? {
        answer(&world, &drive)?;
    }
    let answered = answer_of(&attached, "ctl-pause", Some(HOST_ID))?;
    ensure!(answered.done, "the pause was not done: {answered:?}");
    ensure_eq!(
        marks(&world, "work")?,
        vec![(ATTACHED.to_string(), Some("ctl-pause".to_string()), None)],
        "work's marks"
    );
    super::settling::deliver_fix(&world, &third);
    world.settle(&third);
    world.engine().settle(None);
    ensure!(
        world
            .stage_state(&ours, "code")
            .is_some_and(StageState::running),
        "local's place did not start: {:?}",
        world.stage_state(&ours, "code")
    );
    ensure_eq!(
        world.stage_state(&theirs, "code"),
        Some(StageState::WaitingForRoom),
        "the attached drive's place's code stage"
    );
    let wants = host(&world)?
        .queue
        .into_iter()
        .find(|queued| queued.place == theirs)
        .map(|queued| queued.wants)
        .ok_or("the host's queue holds not the attached drive's place")?;
    ensure_eq!(
        wants,
        RoomWanted::Paused {
            stream: "work".into(),
            drive: ATTACHED.into(),
            control: "ctl-pause".into(),
        },
        "what the attached drive's place waits on"
    );
    Ok(())
}

fn a_control_another_host_answered(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_attached_drives(&[ATTACHED]);
    let attached = world.drives.open(ATTACHED);
    work_and_personal(&world, None);
    let paused = pause("ctl-pause", "work");
    let theirs = ControlAnswerFacts {
        done: true,
        words: Some("paused on hst-b".into()),
        host: Some("hst-b".into()),
        at: "2026-12-11T09:00:05Z".into(),
    };
    attached.commit_as_another_host(&[paused.asked_event(), paused.answered_event(&theirs)]);
    answer(&world, ATTACHED)?;
    let ours = answer_of(&attached, "ctl-pause", Some(HOST_ID))?;
    ensure!(ours.done, "this host's answer is not done: {ours:?}");
    ensure_eq!(
        answer_of(&attached, "ctl-pause", Some("hst-b"))?,
        theirs,
        "the other host's answer"
    );
    ensure_eq!(
        marks(&world, "work")?,
        vec![(ATTACHED.to_string(), Some("ctl-pause".to_string()), None)],
        "work's marks on this host"
    );
    Ok(())
}

fn a_stream_the_host_does_not_run(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, None);
    ask(&world.drive, &[&pause("ctl-nightly", "nightly")])?;
    answer(&world, LOCAL_DRIVE)?;
    let answered = answer_of(&world.drive, "ctl-nightly", None)?;
    ensure!(!answered.done, "the pause was done: {answered:?}");
    ensure!(
        answered
            .words
            .as_deref()
            .is_some_and(|words| words.contains("nightly")),
        "the answer names not the stream: {answered:?}"
    );
    for stream in host(&world)?.streams {
        ensure_eq!(
            stream.controls,
            vec![],
            format!("the marks of {}", stream.name)
        );
    }
    Ok(())
}

fn pause_drain_and_resume(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, None);
    let local = || LOCAL_DRIVE.to_string();
    let steps = [
        (
            pause("ctl-1", "work"),
            vec![(local(), Some("ctl-1".to_string()), None)],
        ),
        (
            drain("ctl-2", "work"),
            vec![(
                local(),
                Some("ctl-1".to_string()),
                Some("ctl-2".to_string()),
            )],
        ),
        (resume("ctl-3", "work"), vec![]),
    ];
    for (asked, after) in steps {
        ask(&world.drive, &[&asked])?;
        answer(&world, LOCAL_DRIVE)?;
        let answered = answer_of(&world.drive, &asked.id, None)?;
        ensure!(answered.done, "{} was not done: {answered:?}", asked.id);
        ensure_eq!(
            marks(&world, "work")?,
            after,
            format!("work's marks after {}", asked.id)
        );
    }
    Ok(())
}

fn a_pause_of_a_paused_stream(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, None);
    ask(&world.drive, &[&pause("ctl-1", "work")])?;
    answer(&world, LOCAL_DRIVE)?;
    let first = host(&world)?
        .streams
        .into_iter()
        .find(|stream| stream.name == "work")
        .and_then(|stream| stream.controls.into_iter().next())
        .and_then(|marks| marks.paused)
        .ok_or("work is not paused")?;
    world.host.advance(60);
    ask(&world.drive, &[&pause("ctl-2", "work")])?;
    answer(&world, LOCAL_DRIVE)?;
    let second = answer_of(&world.drive, "ctl-2", None)?;
    ensure!(second.done, "the second pause was not done: {second:?}");
    ensure!(
        second
            .words
            .as_deref()
            .is_some_and(|words| words.contains("paused already")),
        "the second pause's words say not that work was paused already: {second:?}"
    );
    let now = host(&world)?
        .streams
        .into_iter()
        .find(|stream| stream.name == "work")
        .and_then(|stream| stream.controls.into_iter().next())
        .and_then(|marks| marks.paused)
        .ok_or("work is not paused")?;
    ensure_eq!(now, first, "work's pause, its control and its time");
    Ok(())
}

fn the_hosts_id_in_the_answer(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_attached_drives(&[ATTACHED]);
    let attached = world.drives.open(ATTACHED);
    work_and_personal(&world, None);
    ask(&attached, &[&pause("ctl-theirs", "work")])?;
    ask(&world.drive, &[&pause("ctl-ours", "work")])?;
    for drive in world.drives.drives()? {
        answer(&world, &drive)?;
    }
    ensure_eq!(
        answer_of(&attached, "ctl-theirs", Some(HOST_ID))?.host,
        Some(HOST_ID.to_string()),
        "the attached store's answer"
    );
    ensure!(
        answer_of(&world.drive, "ctl-ours", None)?.done,
        "local's pause was not done"
    );
    for (store, other) in [(&attached, "ctl-ours"), (&world.drive, "ctl-theirs")] {
        ensure!(
            store.controls()?.iter().all(|control| control.id != other),
            "{} holds {other}",
            store.id()
        );
    }
    Ok(())
}

/// On a host with room, `work` paused for local by `ctl-pause`, a fix of
/// local launched in it, and then a fix of the attached drive launched in
/// it: the fix of local and the fix of the attached drive.
fn paused_for_local(world: &World) -> Result<(PlaceId, PlaceId), String> {
    world.host.set_bound(Some(4));
    world.host.set_attached_drives(&[ATTACHED]);
    world.drives.open(ATTACHED);
    work_and_personal(world, None);
    ask(&world.drive, &[&pause("ctl-pause", "work")])?;
    answer(world, LOCAL_DRIVE)?;
    let ours = fix_in(world, "one", "work", None)?;
    let theirs = fix_in(world, "two", "work", Some(ATTACHED))?;
    Ok((ours, theirs))
}

fn a_paused_stream_on_a_host_with_room(_: &()) -> Outcome {
    let world = World::new();
    let (ours, theirs) = paused_for_local(&world)?;
    ensure_eq!(
        world.stage_state(&ours, "code"),
        Some(StageState::WaitingForRoom),
        "local's fix's code stage"
    );
    let host = host(&world)?;
    ensure_eq!(host.room, Some(3), "the host's room");
    let wants = host
        .queue
        .iter()
        .find(|queued| queued.place == ours)
        .map(|queued| queued.wants.clone())
        .ok_or("the host's queue holds not local's fix")?;
    ensure_eq!(
        wants,
        RoomWanted::Paused {
            stream: "work".into(),
            drive: LOCAL_DRIVE.into(),
            control: "ctl-pause".into(),
        },
        "what local's fix waits on"
    );
    ensure!(
        wants.words().contains("work") && wants.words().contains("ctl-pause"),
        "the want's words name not the stream and the control: {}",
        wants.words()
    );
    let status = world.status(&ours)?;
    ensure!(
        status.waiting_on.is_none(),
        "local's fix waits on its caller: {:?}",
        status.waiting_on
    );
    ensure!(!status.stalled, "local's fix is stalled");
    ensure!(
        world
            .stage_state(&theirs, "code")
            .is_some_and(StageState::running),
        "the attached drive's fix did not start: {:?}",
        world.stage_state(&theirs, "code")
    );
    Ok(())
}

fn resumed(_: &()) -> Outcome {
    let world = World::new();
    let (ours, _) = paused_for_local(&world)?;
    ask(&world.drive, &[&resume("ctl-resume", "work")])?;
    answer(&world, LOCAL_DRIVE)?;
    world.engine().settle(None);
    ensure!(
        world
            .stage_state(&ours, "code")
            .is_some_and(StageState::running),
        "local's fix did not start once work was resumed: {:?}",
        world.stage_state(&ours, "code")
    );
    Ok(())
}

fn a_paused_stream_in_status(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, None);
    world.host.advance(3600);
    let done_at = world.host.now();
    ask(&world.drive, &[&pause("ctl-pause", "work")])?;
    answer(&world, LOCAL_DRIVE)?;
    world.host.advance(60);
    let streams = host(&world)?.streams;
    let controls = |name: &str| -> Result<Vec<StreamControls>, String> {
        Ok(streams
            .iter()
            .find(|stream| stream.name == name)
            .ok_or_else(|| format!("status gives no stream {name}"))?
            .controls
            .clone())
    };
    ensure_eq!(
        controls("work")?,
        vec![StreamControls {
            drive: LOCAL_DRIVE.into(),
            paused: Some(ControlMark {
                control: "ctl-pause".into(),
                at: done_at,
            }),
            draining: None,
        }],
        "work's marks"
    );
    ensure_eq!(controls("personal")?, vec![], "personal's marks");
    Ok(())
}

fn a_launch_into_a_draining_stream(_: &()) -> Outcome {
    let world = World::new();
    world.host.set_attached_drives(&[ATTACHED]);
    let attached = world.drives.open(ATTACHED);
    work_and_personal(&world, None);
    ask(&attached, &[&drain("ctl-drain", "work")])?;
    answer(&world, ATTACHED)?;
    let theirs = world.engine.launch(&Launch {
        stream: Some("work".into()),
        drive: Some(ATTACHED.into()),
        ..launch("fix", "one", Some("x"))
    });
    let words = refused(&theirs)?;
    ensure!(
        words.contains("work") && words.contains("ctl-drain"),
        "the refusal names not the stream and the drain: {words}"
    );
    let id = World::id("fix", "one");
    ensure!(
        world.held(&id).is_none(),
        "the refused launch made its place"
    );
    ensure_eq!(attached.places()?, vec![], "the attached drive's places");
    launched(&world.engine.launch(&Launch {
        stream: Some("work".into()),
        ..launch("fix", "two", Some("x"))
    }))?;
    ensure!(
        world.held(&World::id("fix", "two")).is_some(),
        "local's fix was not made"
    );
    Ok(())
}

/// A change `name` of local launched in `stream`, its construct stage
/// begun.
fn change_in(world: &World, name: &str, stream: &str) -> Result<PlaceId, String> {
    launched(&world.engine.launch(&Launch {
        stream: Some(stream.into()),
        ..launch("change", name, Some("plan it"))
    }))?;
    let id = World::id("change", name);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "construct"),
        Some(StageState::Begun),
        "construct"
    );
    Ok(id)
}

fn a_place_already_in_the_stream(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, None);
    let id = change_in(&world, "plan", "work")?;
    ask(&world.drive, &[&drain("ctl-drain", "work")])?;
    answer(&world, LOCAL_DRIVE)?;
    super::settling::write_change(&world, "plan");
    world.settle(&id);
    ensure!(
        world
            .stage_state(&id, "code")
            .is_some_and(StageState::running),
        "the change's code stage did not start: {:?}",
        world.stage_state(&id, "code")
    );
    ensure_eq!(
        world.status(&id)?.stream.name,
        "work".to_string(),
        "the change's stream"
    );
    Ok(())
}

/// The id of the place `id` in flume's store.
fn store_id(world: &World, id: &PlaceId) -> Result<String, String> {
    world
        .held(id)
        .and_then(|held| held.trace.map(|trace| trace.trace))
        .ok_or_else(|| format!("the place {id} names no trace"))
}

/// A reprioritise `id` of the place `place` to `priority`, asked in
/// local's store and done.
pub(super) fn reprioritised(world: &World, id: &str, place: &PlaceId, priority: i64) -> Outcome {
    let stored = store_id(world, place)?;
    ask(
        &world.drive,
        &[&control(
            id,
            ControlActFacts::Reprioritise {
                place: stored,
                priority,
            },
        )],
    )?;
    answer(world, LOCAL_DRIVE)?;
    Ok(())
}

/// On a host of one agent, a fix
/// that runs and a fix `two` that waits for room, and a reprioritise of
/// `two` to 7 asked: `two` and its id in flume's store.
fn waiting_reprioritised(world: &World) -> Result<(PlaceId, String), String> {
    world.host.set_bound(Some(1));
    super::settling::fix_begun(world, "one")?;
    let two = super::settling::fix_begun(world, "two")?;
    ensure_eq!(
        world.stage_state(&two, "code"),
        Some(StageState::WaitingForRoom),
        "the second fix's code stage"
    );
    let place = store_id(world, &two)?;
    ask(
        &world.drive,
        &[&control(
            "ctl-priority",
            ControlActFacts::Reprioritise {
                place: place.clone(),
                priority: 7,
            },
        )],
    )?;
    Ok((two, place))
}

fn a_waiting_place_reprioritised(_: &()) -> Outcome {
    let world = World::new();
    let (two, place) = waiting_reprioritised(&world)?;
    answer(&world, LOCAL_DRIVE)?;
    let events = world.drive.events();
    let changed = events.iter().position(|event| {
        matches!(event, Event::V10PlacePriorityChanged(changed)
            if *changed.place_id == place && *changed.priority == 7)
    });
    let answered = events.iter().position(|event| {
        matches!(event, Event::LiveControlAnswered(answered)
            if *answered.id == "ctl-priority" && answered.done)
    });
    ensure!(
        matches!((changed, answered), (Some(changed), Some(answered)) if changed < answered),
        "the store's log holds not PlacePriorityChanged 7 before the answer done: {changed:?}, {answered:?}"
    );
    let taken = world.drive.taken();
    ensure!(
        taken.iter().any(|events| {
            let names: Vec<&str> = events.iter().map(Event::name).collect();
            names == [PLACE_PRIORITY_CHANGED, "v1.LiveControlAnswered"]
        }),
        "no one turn sets the priority and answers the control"
    );
    ensure_eq!(world.status(&two)?.priority, 7, "status's priority");
    ensure_eq!(
        world
            .drive
            .place(&place)?
            .and_then(|stored| stored.priority),
        Some(7),
        "the store's priority"
    );
    Ok(())
}

fn a_priority_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    let (two, _) = waiting_reprioritised(&world)?;
    world.drive.refuse_holding(
        PLACE_PRIORITY_CHANGED,
        Some("the store takes no priority now"),
    );
    answer(&world, LOCAL_DRIVE)?;
    let answered = answer_of(&world.drive, "ctl-priority", None)?;
    ensure!(!answered.done, "the reprioritise was done: {answered:?}");
    ensure!(
        answered
            .words
            .as_deref()
            .is_some_and(|words| words.contains("the store takes no priority now")),
        "the answer holds not the store's words: {answered:?}"
    );
    ensure_eq!(world.status(&two)?.priority, 0, "status's priority");
    Ok(())
}

/// The store took a control's turn and did not hear in time that its events
/// are held, so it answers as if it refused them.
fn a_control_the_store_took_and_answered_as_refused(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, None);
    let id = change_in(&world, "plan", "work")?;
    let place = store_id(&world, &id)?;
    let priority = ControlActFacts::Reprioritise {
        place: place.clone(),
        priority: 5,
    };
    let controls = [
        control("ctl-priority", priority),
        move_to("ctl-stream", &place, "personal"),
    ];
    for one in &controls {
        ask(&world.drive, &[one])?;
        world
            .drive
            .unheld_next("the store does not hold the events within 30 s");
        let first = answer(&world, LOCAL_DRIVE)?;
        let told: Vec<_> = first.answered.iter().map(|(_, told)| told.done).collect();
        ensure_eq!(told, vec![true], "what the run answered");
        answer(&world, LOCAL_DRIVE)?;
        // The store drops an answer that it holds, so its commits are
        // counted as they were asked.
        let commits = world.drive.commits();
        let answers = commits
            .iter()
            .flat_map(|(events, _)| events)
            .filter(|event| matches!(event, Event::LiveControlAnswered(of) if *of.id == one.id));
        ensure_eq!(answers.count(), 1, "the answers that flume wrote");
        answered_once(&world.drive, &one.id, true, &[])?;
    }
    let status = world.status(&id)?;
    ensure_eq!(
        (status.priority, status.stream.name.as_str()),
        (5, "personal"),
        "the change's priority and its stream"
    );
    Ok(())
}

/// A move of the place whose id in flume's store is `place` to `stream`.
fn move_to(id: &str, place: &str, stream: &str) -> ControlFacts {
    control(
        id,
        ControlActFacts::Move {
            place: place.into(),
            stream: stream.into(),
        },
    )
}

/// The agents status gives running in the stream `stream`.
fn running_in(world: &World, stream: &str) -> Result<u32, String> {
    host(world)?
        .streams
        .into_iter()
        .find(|given| given.name == stream)
        .map(|given| given.running)
        .ok_or_else(|| format!("status gives no stream {stream}"))
}

/// A stream that a live control's move gave a place: `name`, from `move`,
/// naming the control `control`.
fn moved(name: &str, control: &str) -> StreamHeld {
    StreamHeld {
        name: name.into(),
        from: StreamFrom::Move,
        selector: None,
        control: Some(control.into()),
    }
}

/// The stream a launch named, `name`.
fn from_launch(name: &str) -> StreamHeld {
    StreamHeld {
        name: name.into(),
        from: StreamFrom::Launch,
        selector: None,
        control: None,
    }
}

/// Commits a move of the place `id` to `stream` as the control `control`,
/// and has flume host do the controls of local once.
fn move_place(world: &World, id: &PlaceId, control: &str, stream: &str) -> Outcome {
    let place = store_id(world, id)?;
    ask(&world.drive, &[&move_to(control, &place, stream)])?;
    answer(world, LOCAL_DRIVE)?;
    Ok(())
}

/// Why flume host did not do a live control's move of the place `id` to a
/// stream `personal`, none where it did.
pub(super) fn moved_by_control(world: &World, id: &PlaceId) -> Option<String> {
    work_and_personal(world, None);
    let of = match stored_id(world, id) {
        Ok(of) => of,
        Err(why) => return Some(why),
    };
    let answered = ask(&world.drive, &[&move_to("ctl-move", &of, "personal")])
        .and_then(|()| answer(world, LOCAL_DRIVE))
        .and_then(|_| answer_of(&world.drive, "ctl-move", None));
    match answered {
        Ok(answer) if answer.done => None,
        Ok(answer) => Some(answer.words.unwrap_or_default()),
        Err(why) => Some(why),
    }
}

/// The id in flume's store of the place `id`, live or tidied.
fn stored_id(world: &World, id: &PlaceId) -> Result<String, String> {
    store_id(world, id).or_else(|why| {
        world
            .drive
            .events()
            .iter()
            .rev()
            .find_map(|event| match event {
                Event::V10PlaceEnded(ended) => Some(ended.place_id.to_string()),
                _ => None,
            })
            .ok_or(why)
    })
}

/// The one answer of `id` that `store` holds, done as `done` and its words
/// holding each of `words`.
fn answered_once(store: &FakeDriveStore, id: &str, done: bool, words: &[&str]) -> Outcome {
    ensure_eq!(answers_in_log(store, id), 1, "the control's answers");
    let answered = answer_of(store, id, None)?;
    ensure_eq!(answered.done, done, format!("whether {id} was done"));
    ensure!(
        answered
            .words
            .as_deref()
            .is_some_and(|said| words.iter().all(|word| said.contains(word))),
        "the answer of {id} names not each of {words:?}: {answered:?}"
    );
    Ok(())
}

/// The place `id` remembers its one control, `control`, as answered.
fn remembers(world: &World, id: &PlaceId, control: &str, done: bool) -> Outcome {
    let held = world.held(id).ok_or("no place")?;
    let answers: Vec<(&str, bool)> = held
        .answered_controls
        .iter()
        .map(|(id, answer)| (id.as_str(), answer.done))
        .collect();
    ensure_eq!(
        answers,
        vec![(control, done)],
        "the answers the place holds"
    );
    Ok(())
}

/// The stream that status gives the agent of the place `id`.
fn agents_stream(world: &World, id: &PlaceId) -> Result<Option<String>, String> {
    Ok(world
        .status(id)?
        .agent
        .ok_or("status gives the place no agent")?
        .stream)
}

/// Where the agent `identity` opened: the session `name`.
fn in_session(name: &str) -> Option<OpenIn> {
    Some(OpenIn::Session { name: name.into() })
}

/// live-controls' "A running change moved", "The construct agent after
/// the move" and "The next stage after the move": a change runs its
/// construct stage in `work`, a move of it to `personal` is committed, and
/// flume host does the controls twice. The store holds one answer, done,
/// naming `personal`; status gives the change `personal` from `move`,
/// naming the control; it holds the answer. The construct
/// agent runs on in `work`'s session, status giving it `work`, and counts
/// against `personal`; the code agent opens in `personal`'s session.
fn a_move_gives_a_running_change_a_new_stream(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, None);
    let id = change_in(&world, "plan", "work")?;
    let construct = World::identity("change", "plan", "construct", 1);
    ensure_eq!(
        world.terminal.opened_at(&construct),
        in_session("work"),
        "where the construct agent opened"
    );
    move_place(&world, &id, "ctl-move", "personal")?;
    let again = answer(&world, LOCAL_DRIVE)?;
    ensure!(
        again.answered.is_empty(),
        "the second run answered: {again:?}"
    );
    answered_once(&world.drive, "ctl-move", true, &["personal"])?;
    ensure_eq!(
        world.status(&id)?.stream,
        moved("personal", "ctl-move"),
        "the change's stream"
    );
    remembers(&world, &id, "ctl-move", true)?;
    // The construct agent after the move.
    ensure!(
        world
            .stage_state(&id, "construct")
            .is_some_and(StageState::running),
        "the construct agent runs not on"
    );
    ensure_eq!(
        world.terminal.opened_at(&construct),
        in_session("work"),
        "where the construct agent stays"
    );
    ensure_eq!(
        agents_stream(&world, &id)?,
        Some("work".to_string()),
        "the construct agent's stream"
    );
    ensure_eq!(
        (running_in(&world, "work")?, running_in(&world, "personal")?),
        (0, 1),
        "the agents running in work and in personal"
    );
    let personal = host(&world)?
        .streams
        .into_iter()
        .find(|given| given.name == "personal")
        .ok_or("status gives no stream personal")?;
    ensure!(
        personal
            .starts
            .iter()
            .any(|start| start.place == id && start.stage == "construct"),
        "the construct's start is not among personal's starts: {:?}",
        personal.starts
    );
    // The next stage after the move.
    super::settling::write_change(&world, "plan");
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(
        world
            .terminal
            .opened_at(&World::identity("change", "plan", "code", 1)),
        in_session("personal"),
        "where the code agent opened"
    );
    ensure_eq!(
        agents_stream(&world, &id)?,
        Some("personal".to_string()),
        "the code agent's stream"
    );
    Ok(())
}

/// live-controls' "A move to the place's own stream": a move to `work` of
/// a change in `work` from `launch` is done, its words saying that the
/// change ran in `work` already, so nothing changed; status gives the
/// change `work` from `launch`.
fn a_move_to_the_places_own_stream(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, None);
    let id = change_in(&world, "plan", "work")?;
    move_place(&world, &id, "ctl-move", "work")?;
    answered_once(
        &world.drive,
        "ctl-move",
        true,
        &["ran in the stream work already", "nothing changed"],
    )?;
    ensure_eq!(
        world.status(&id)?.stream,
        from_launch("work"),
        "the change's stream"
    );
    Ok(())
}

/// live-controls' "A waiting stage moved": `work` and `personal` at one
/// agent each; a fix's code runs
/// in `work` while a second fix's code waits for room in `work`, and a move
/// of the second fix to `personal` is done. Its code starts in
/// `personal`'s session while the first's runs on, and the store holds one
/// wait of it, begun before the move and ended at its start.
fn a_waiting_stage_moved_waits_in_the_new_stream(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, Some(1));
    world.host.set_stream(
        "personal",
        Some(Stream {
            agents: Some(1),
            ..Stream::default()
        }),
    );
    let one = fix_in(&world, "one", "work", None)?;
    let two = fix_in(&world, "two", "work", None)?;
    ensure!(
        world
            .stage_state(&one, "code")
            .is_some_and(StageState::running),
        "the first fix's code does not run"
    );
    ensure_eq!(
        world.stage_state(&two, "code"),
        Some(StageState::WaitingForRoom),
        "the second fix's code"
    );
    let place = store_id(&world, &two)?;
    let waits = |world: &World| -> Result<Vec<RoomWaitFacts>, String> {
        Ok(world
            .drive
            .place(&place)?
            .ok_or("the store holds not the second fix")?
            .waits)
    };
    let before = waits(&world)?;
    ensure_eq!(
        before
            .iter()
            .map(|wait| wait.ended_at.is_none())
            .collect::<Vec<_>>(),
        vec![true],
        "the second fix's wait before the move"
    );
    move_place(&world, &two, "ctl-move", "personal")?;
    answered_once(&world.drive, "ctl-move", true, &["personal"])?;
    world.settle(&two);
    ensure!(
        world
            .stage_state(&two, "code")
            .is_some_and(StageState::running),
        "the second fix's code did not start: {:?}",
        world.stage_state(&two, "code")
    );
    ensure_eq!(
        world
            .terminal
            .opened_at(&World::identity("fix", "two", "code", 1)),
        in_session("personal"),
        "where the second fix's code opened"
    );
    ensure!(
        world
            .stage_state(&one, "code")
            .is_some_and(StageState::running),
        "the first fix's code runs not on"
    );
    let after = waits(&world)?;
    ensure_eq!(
        after
            .iter()
            .map(|wait| (wait.began_at.as_str(), wait.ended_at.is_some()))
            .collect::<Vec<_>>(),
        vec![(before[0].began_at.as_str(), true)],
        "the second fix's one wait, begun before the move and ended at its start"
    );
    Ok(())
}

/// live-controls' "The new stream's pool": `work` on the pool `work`,
/// holding work-1, and `personal` on the pool `personal`, holding
/// personal-1; a change's construct runs in `work` under work-1, a move of
/// it to `personal` is done, and construct delivers. Its code starts under
/// personal-1, chosen by the pool's strategy, and the construct's start
/// keeps work-1.
fn a_moved_places_later_agent_takes_the_new_pools_account(_: &()) -> Outcome {
    use super::account_pools::{account, account_of, on, pool, stream_on};
    let world = World::new();
    pool(
        &world,
        "work",
        Strategy::FillFirst,
        vec![account("work-1", None)],
    );
    pool(
        &world,
        "personal",
        Strategy::FillFirst,
        vec![account("personal-1", None)],
    );
    stream_on(&world, "work", Some("work"), 0);
    stream_on(&world, "personal", Some("personal"), 0);
    let id = change_in(&world, "plan", "work")?;
    ensure_eq!(
        account_of(&world, &id, "construct"),
        on("work", "work-1"),
        "the construct's account"
    );
    move_place(&world, &id, "ctl-move", "personal")?;
    answered_once(&world.drive, "ctl-move", true, &["personal"])?;
    super::settling::write_change(&world, "plan");
    world.settle(&id);
    world.settle(&id);
    ensure_eq!(
        account_of(&world, &id, "code"),
        on("personal", "personal-1"),
        "the code's account"
    );
    let code = world
        .held(&id)
        .and_then(|held| held.stages.into_iter().find(|stage| stage.name == "code"))
        .and_then(|stage| stage.start)
        .ok_or("code has no start")?;
    ensure_eq!(
        code.account.map(|account| account.from),
        Some(AccountFrom::Strategy),
        "what chose the code's account"
    );
    ensure_eq!(
        account_of(&world, &id, "construct"),
        on("work", "work-1"),
        "the construct's account after the move"
    );
    Ok(())
}

/// live-controls' "A stream the host does not run": a move to `nightly`,
/// which the host does not declare, of a change in `work`, the controls
/// done twice, is answered not done once, naming `nightly` and that the
/// host's configuration does not declare it; the change stays in `work`
/// from `launch`, and it holds the answer.
fn a_move_to_a_stream_the_host_does_not_run(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, None);
    let id = change_in(&world, "plan", "work")?;
    move_place(&world, &id, "ctl-move", "nightly")?;
    let again = answer(&world, LOCAL_DRIVE)?;
    ensure!(
        again.answered.is_empty(),
        "the second run answered: {again:?}"
    );
    answered_once(
        &world.drive,
        "ctl-move",
        false,
        &["nightly", "is not declared by the host's configuration"],
    )?;
    ensure_eq!(
        world.status(&id)?.stream,
        from_launch("work"),
        "the change's stream"
    );
    remembers(&world, &id, "ctl-move", false)
}

/// live-controls' "A stream that drains": with `personal` draining for
/// local, a move to `personal` of a change in `work` is answered not done,
/// naming `personal` and the drain's control; the change stays in `work`
/// from `launch`.
fn a_move_to_a_draining_stream(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, None);
    ask(&world.drive, &[&drain("ctl-drain", "personal")])?;
    answer(&world, LOCAL_DRIVE)?;
    let id = change_in(&world, "plan", "work")?;
    move_place(&world, &id, "ctl-move", "personal")?;
    answered_once(&world.drive, "ctl-move", false, &["personal", "ctl-drain"])?;
    ensure_eq!(
        world.status(&id)?.stream,
        from_launch("work"),
        "the change's stream"
    );
    remembers(&world, &id, "ctl-move", false)
}

/// live-controls' "A move of a place this host does not hold": a move to
/// `personal` of a place the store holds launched in `work` and not ended,
/// of which this host holds no document, is left unanswered, and the store
/// gives the place `work`.
fn a_move_of_a_place_this_host_does_not_hold(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, None);
    let place = "4bf92f3577b34da6a3ce929d0e0e4736";
    elsewhere(&world, place, "work", false)?;
    ask(&world.drive, &[&move_to("ctl-move", place, "personal")])?;
    let done = answer(&world, LOCAL_DRIVE)?;
    ensure_eq!(done.left, vec!["ctl-move".to_string()], "the controls left");
    ensure!(done.answered.is_empty(), "a control was answered: {done:?}");
    ensure_eq!(
        answers_in_log(&world.drive, "ctl-move"),
        0,
        "the move's answers in the store"
    );
    let stored = world
        .drive
        .place(place)?
        .ok_or("the store holds not the place")?;
    ensure_eq!(
        (stored.launch.stream.as_deref(), stored.stream.as_deref()),
        (Some("work"), Some("work")),
        "the place's launch's stream and its stream in the store"
    );
    Ok(())
}

/// live-controls' "A move done before a restart": a move of a running
/// change from `work` to `personal` is one turn with its answer, so it
/// changes nothing while the store refuses each answer; a core built afresh
/// does it once the store takes them, and it is answered done once; status
/// gives the change `personal` from `move`, and the change holds the answer.
fn a_move_done_before_a_restart(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, None);
    let id = change_in(&world, "plan", "work")?;
    let place = store_id(&world, &id)?;
    ask(&world.drive, &[&move_to("ctl-move", &place, "personal")])?;
    world
        .drive
        .refuse_holding("v1.LiveControlAnswered", Some("the disk is full"));
    let first = world.engine().answer_controls(LOCAL_DRIVE, None)?;
    ensure_eq!(first.refused.len(), 1, "the answers the store refused");
    ensure_eq!(
        world.status(&id)?.stream.name,
        "work".to_string(),
        "the change's stream while the store refuses the answer"
    );
    world.drive.refuse_holding("v1.LiveControlAnswered", None);
    world.restart();
    let again = answer(&world, LOCAL_DRIVE)?;
    ensure_eq!(
        again
            .answered
            .iter()
            .map(|(id, answer)| (id.as_str(), answer.done))
            .collect::<Vec<_>>(),
        vec![("ctl-move", true)],
        "the move answered after the restart"
    );
    answered_once(&world.drive, "ctl-move", true, &["personal"])?;
    ensure_eq!(
        world.status(&id)?.stream,
        moved("personal", "ctl-move"),
        "the change's stream"
    );
    remembers(&world, &id, "ctl-move", true)
}

/// streams' "A live control's move of the place": a place of the
/// repository whose host's selector gives `work`, moved by a live control
/// to `personal`, runs its later stages in `personal`, from `move` naming
/// the control, after the selectors give the repository `east`.
fn a_live_controls_move_of_the_place(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, None);
    world.host.set_stream("east", Some(Stream::default()));
    world.host.name_stream(Some(REPOSITORY), None, Some("work"));
    launched(
        &world
            .engine
            .launch(&launch("change", "plan", Some("plan it"))),
    )?;
    let id = World::id("change", "plan");
    world.settle(&id);
    ensure_eq!(
        world.status(&id)?.stream,
        StreamHeld {
            name: "work".into(),
            from: StreamFrom::HostRepository,
            selector: Some(SelectorMatch {
                repository: Some(REPOSITORY.into()),
                kind: None,
            }),
            control: None,
        },
        "the change's stream at its launch"
    );
    move_place(&world, &id, "ctl-move", "personal")?;
    answered_once(&world.drive, "ctl-move", true, &["personal"])?;
    world.host.name_stream(Some(REPOSITORY), None, Some("east"));
    super::settling::write_change(&world, "plan");
    world.settle(&id);
    world.settle(&id);
    ensure!(
        world
            .stage_state(&id, "code")
            .is_some_and(StageState::running),
        "the change's code stage did not start"
    );
    ensure_eq!(
        world.status(&id)?.stream,
        moved("personal", "ctl-move"),
        "the change's stream for its later stages"
    );
    ensure_eq!(
        world
            .terminal
            .opened_at(&World::identity("change", "plan", "code", 1)),
        in_session("personal"),
        "where the code agent opened"
    );
    Ok(())
}

/// stage-runs' "A role named after a move": a construct of a place in
/// `east`, whose prompt listed `east/ops`, moved to `west` by a live
/// control while it runs, stops short naming `ops`. The stage ends short,
/// and the end stands pending for `east/ops` alone.
fn a_moved_agents_stop_short_names_its_own_streams_role(_: &()) -> Outcome {
    let world = World::new();
    let (id, construct, secret) = super::stage_runs::construct_in_east_kept(&world, None)?;
    world.host.set_stream("west", Some(Stream::default()));
    move_place(&world, &id, "ctl-move", "west")?;
    answered_once(&world.drive, "ctl-move", true, &["west"])?;
    ensure_eq!(
        world.status(&id)?.stream.name,
        "west".to_string(),
        "the place's stream"
    );
    let answer = world.engine.needs_to(
        &construct,
        &secret,
        "Which queue does east run in production?",
        StopKind::NeedsAnswer,
        Some("ops"),
    );
    ensure!(
        answer.refusal().is_none(),
        "the stop-short was refused: {answer:?}"
    );
    ensure_eq!(
        world.stage_state(&id, "construct"),
        Some(StageState::EndedShort),
        "construct"
    );
    let held = world.held(&id).ok_or("no place")?;
    let end = held.ends.last().ok_or("no end")?;
    ensure_eq!(
        end.pending(&held.place, &world.owing()),
        vec!["east/ops".to_string()],
        "the end's recipients"
    );
    Ok(())
}

/// A place that another host launched in flume's store of local, under the
/// id `place`, which no document of this host's names: in `stream` at
/// priority 0.
fn elsewhere(world: &World, place: &str, stream: &str, ended: bool) -> Outcome {
    let mut facts = PlaceFacts::launched(
        place,
        None,
        LaunchFacts {
            name: "elsewhere".into(),
            kind: "flume/fix@1".into(),
            repository: Some("madswan/atlas".into()),
            branch: "fix/elsewhere".into(),
            base: "main".into(),
            launched_at: "2026-12-11T08:00:00Z".into(),
            stream: Some(stream.to_string()),
            priority: Some(0),
            launch_id: None,
            elaboration: None,
        },
    );
    let mut events: Vec<Event> = facts.launched_event().into_iter().collect();
    if ended {
        facts.ended = Some(EndedFacts {
            outcome: "dropped".into(),
            commit: None,
            ended_at: "2026-12-11T08:30:00Z".into(),
            launch_id: None,
            reason: None,
            head: None,
        });
        events.extend(facts.ended_event());
    }
    world.drive.commit(&events)?;
    Ok(())
}

fn a_place_this_host_does_not_hold(_: &()) -> Outcome {
    let world = World::new();
    let place = "4bf92f3577b34da6a3ce929d0e0e4736";
    elsewhere(&world, place, DEFAULT_STREAM, false)?;
    ask(
        &world.drive,
        &[&control(
            "ctl-priority",
            ControlActFacts::Reprioritise {
                place: place.into(),
                priority: 5,
            },
        )],
    )?;
    let done = answer(&world, LOCAL_DRIVE)?;
    ensure_eq!(
        done.left,
        vec!["ctl-priority".to_string()],
        "the controls left"
    );
    ensure!(done.answered.is_empty(), "a control was answered: {done:?}");
    ensure!(
        world
            .drive
            .events()
            .iter()
            .all(|event| !matches!(event, Event::LiveControlAnswered(_))),
        "the store holds an answer of the control"
    );
    Ok(())
}

fn a_place_whose_work_is_over(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, None);
    let id = super::settling::fix_begun(&world, "one")?;
    let place = store_id(&world, &id)?;
    let dropped = world.engine().drop_place(&id, true);
    ensure!(dropped.refusal().is_none(), "the drop: {dropped:?}");
    let theirs = "4bf92f3577b34da6a3ce929d0e0e4736";
    elsewhere(&world, theirs, DEFAULT_STREAM, true)?;
    ask(
        &world.drive,
        &[
            &move_to("ctl-move", &place, "personal"),
            &move_to("ctl-theirs", theirs, "personal"),
        ],
    )?;
    let done = answer(&world, LOCAL_DRIVE)?;
    ensure_eq!(
        done.left,
        vec!["ctl-theirs".to_string()],
        "the controls left"
    );
    let answered = answer_of(&world.drive, "ctl-move", None)?;
    ensure!(!answered.done, "the move was done: {answered:?}");
    ensure!(
        answered
            .words
            .as_deref()
            .is_some_and(|words| words.contains("work of the place") && words.contains("is over")),
        "the answer says not that the place's work is over: {answered:?}"
    );
    Ok(())
}

/// The answers of `id` that `store`'s log holds.
fn answers_in_log(store: &FakeDriveStore, id: &str) -> usize {
    store
        .events()
        .iter()
        .filter(|event| matches!(event, Event::LiveControlAnswered(answered) if *answered.id == id))
        .count()
}

fn a_restart_before_the_answers(_: &()) -> Outcome {
    let world = World::new();
    work_and_personal(&world, None);
    ask(
        &world.drive,
        &[&pause("ctl-1", "work"), &resume("ctl-2", "work")],
    )?;
    world
        .drive
        .refuse_holding("v1.LiveControlAnswered", Some("the disk is full"));
    let first = world.engine().answer_controls(LOCAL_DRIVE, None)?;
    ensure_eq!(first.refused.len(), 2, "the answers the store refused");
    let recorded = |world: &World| -> Vec<String> {
        match world.store.host_document(&HostKey::Controls {
            drive: LOCAL_DRIVE.into(),
        }) {
            Some(HostDocument::Controls(controls)) => {
                controls.done.into_iter().map(|done| done.id).collect()
            }
            _ => vec![],
        }
    };
    ensure_eq!(
        recorded(&world),
        vec!["ctl-1".to_string(), "ctl-2".to_string()],
        "the drive's controls' records before the answers"
    );
    ensure_eq!(
        marks(&world, "work")?,
        vec![],
        "work's marks before the answers"
    );
    world.drive.refuse_holding("v1.LiveControlAnswered", None);
    world.restart();
    let again = answer(&world, LOCAL_DRIVE)?;
    ensure_eq!(
        again
            .answered
            .iter()
            .map(|(id, answer)| (id.as_str(), answer.done))
            .collect::<Vec<_>>(),
        vec![("ctl-1", true), ("ctl-2", true)],
        "the controls answered after the restart"
    );
    ensure_eq!(marks(&world, "work")?, vec![], "work's marks");
    ensure_eq!(
        recorded(&world),
        Vec::<String>::new(),
        "the drive's controls' records"
    );
    Ok(())
}

fn a_refused_control_of_a_place_dropped_since(_: &()) -> Outcome {
    let world = World::new();
    let id = super::settling::fix_begun(&world, "one")?;
    let place = store_id(&world, &id)?;
    ask(
        &world.drive,
        &[&control(
            "ctl-priority",
            ControlActFacts::Reprioritise {
                place: place.clone(),
                priority: 5,
            },
        )],
    )?;
    world
        .drive
        .refuse_holding("v1.LiveControlAnswered", Some("the disk is full"));
    let first = world.engine().answer_controls(LOCAL_DRIVE, None)?;
    ensure_eq!(first.refused.len(), 1, "the answers the store refused");
    ensure_eq!(world.status(&id)?.priority, 0, "the fix's priority");
    let dropped = world.engine().drop_place(&id, true);
    ensure!(
        dropped.refusal().is_none(),
        "the drop was refused: {dropped:?}"
    );
    world.engine().settle(None);
    world.drive.refuse_holding("v1.LiveControlAnswered", None);
    let again = answer(&world, LOCAL_DRIVE)?;
    ensure_eq!(
        again
            .answered
            .iter()
            .map(|(id, answer)| (id.as_str(), answer.done))
            .collect::<Vec<_>>(),
        vec![("ctl-priority", false)],
        "the control answered once the store takes it"
    );
    answer(&world, LOCAL_DRIVE)?;
    ensure_eq!(
        answers_in_log(&world.drive, "ctl-priority"),
        1,
        "the control's answers in the store's log"
    );
    Ok(())
}
