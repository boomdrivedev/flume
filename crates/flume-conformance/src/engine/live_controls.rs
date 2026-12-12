//! flume host doing each live control that a member asks in flume's store,
//! over the fakes: each control of a store that the host has not answered,
//! done once in the store's settled order and answered once under the
//! host's id for the store's drive; a stream's pause, drain and resume for
//! the drive's places, a place's priority and its stream, and the record
//! that decides each answer
//! (a-live-control-is-the-clouds-on-every-host,
//! flume-host-does-each-live-control-and-each-host-answers-it,
//! flume-host-does-each-live-control-once-and-its-record-decides-the-answer,
//! a-paused-stream-starts-no-agent-and-a-draining-stream-takes-no-place,
//! a-live-controls-move-gives-a-place-a-new-stream-for-its-later-agents).
//! Each scenario cites the clauses of streams, the queue and priority that
//! it holds.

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
fn control(id: &str, act: ControlActFacts) -> ControlFacts {
    ControlFacts {
        id: id.into(),
        act,
        at: ASKED_AT.into(),
        answers: vec![],
    }
}

fn pause(id: &str, stream: &str) -> ControlFacts {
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
fn ask(store: &FakeDriveStore, controls: &[&ControlFacts]) -> Outcome {
    let asks: Vec<Event> = controls
        .iter()
        .map(|control| control.asked_event())
        .collect();
    store.commit(&asks)?;
    Ok(())
}

/// flume host doing the controls of `drive`'s store as its lead does, under
/// the host's id for the drive, nothing refused.
fn answer(world: &World, drive: &str) -> Result<ControlsDone, String> {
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
