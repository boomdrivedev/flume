//! Each delivery an event of the store of its drive
//! (each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it):
//! an end's delivery, each hand-over and each confirm committed in the
//! store of its place's drive with the write that records the end, a
//! message's in flume's store of the host
//! (a-message-to-a-roles-address-is-a-delivery-of-flumes-store-of-the-host)
//! and one an earlier release recorded in the store of `local` staying
//! there, each numbered by its store's settled
//! order (a-reader-keeps-its-own-position), each read only where the host's
//! own copy of the store committed it
//! (a-host-acts-only-on-the-deliveries-its-own-copy-of-a-store-committed),
//! and the claims of the hand-overs in flight held by flume host alone
//! (flume-host-holds-the-claims-of-hand-overs-in-flight).

use super::settling::deliver_fix;
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_core::{Answer, EndStatus};
use flume_fakes::{FakeDriveStore, Plan};
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "deliveries: a fix of an attached drive delivers its code end for ops, handed to ops by notice and confirmed by it; the store of that drive holds the end's v4.Delivery, a v4.Handover to ops by notice, its v4.Confirmation and ops's v4.Known, in that order, and the store of local none of them",
            cites: &["43", "102"],
            run: an_end_of_an_attached_drive,
        },
        Scenario {
            name: "deliveries: a fix's code end delivered after its store took five events, and a second fix's after it, each read in status with the number its store gave its v4.Delivery, the second's past the first's and no number between them naming a delivery",
            cites: &["43", "56"],
            run: numbers_that_skip,
        },
        Scenario {
            name: "deliveries: a v4.Delivery for ops that another host's copy of the store committed is owed to no recipient of this host: no notice goes to ops waiting, its inbox gives nothing, and its confirm of that key is refused naming the key",
            cites: &["43", "102"],
            run: another_hosts_delivery,
        },
        Scenario {
            name: "deliveries: a claim of a delivery for ops left sending when flume host restarts stands no more, and the next settle that reads ops waiting sends the delivery in its batch (75)",
            cites: &["43", "75"],
            run: a_claim_left_sending_across_a_restart,
        },
        Scenario {
            name: "deliveries: a code end delivered and confirmed by ops, its store then unreadable at a settle with ops waiting: no notice goes and nothing is committed, and once the store can be read the end reads delivered to ops and no notice goes",
            cites: &["43", "77"],
            run: a_store_that_cannot_be_read,
        },
        Scenario {
            name: "deliveries: ops owed an end in an attached drive's store and a message in the store of the host confirms the end's key; its position in the attached drive's store stands at the end's number, its position in the store of the host stays none, and the message stays owed",
            cites: &["43"],
            run: one_position_in_each_store,
        },
        Scenario {
            name: "end delivery: a fix of an attached drive delivers its code end for east/planner while a message for it is owed in the store of the host, and its inbox with --confirm gives the end with its drive and the message with host, each store holding its own delivery's hand-over and confirm, and the next inbox gives nothing",
            cites: &["43", "214"],
            run: an_end_and_a_message_in_two_stores,
        },
        Scenario {
            name: "deliveries: a message to east/planner that an earlier release recorded in the store of local, and its inbox with --confirm, gives the message with local, the store of local holding its hand-over and confirm and the store of the host no event of it, and the next inbox gives nothing",
            cites: &["43", "214"],
            run: a_message_an_earlier_release_recorded_stays_in_local,
        },
        Scenario {
            name: "drive stores: a fix for ops whose store speaks versions 1 and 2 delivers its code end with ops waiting; the store takes the run's StageEnded and no event of version 4, refuses no commit, no notice goes to ops, status, the inbox and a wait give the end owed to ops with no key, handing nothing over, and a confirm of a key no store holds is refused naming the key",
            cites: &["43", "102"],
            run: a_store_that_speaks_versions_one_and_two,
        },
        Scenario {
            name: "drive stores: a fix's code end is committed with its v4.Delivery in one commit after the run's end, before the write that records the end, which marks its delivery recorded; its landing's delivery is committed before the write that records the landing, with no event of a run",
            cites: &["43", "102"],
            run: an_ends_delivery_and_a_landings,
        },
        Scenario {
            name: "drive stores: a fix's code end delivered while its store refuses every commit of a v4.Delivery records no end of the stage, and once the store takes them again the next settle commits the end's delivery and records the end",
            cites: &["43", "102"],
            run: a_delivery_the_store_refuses,
        },
        Scenario {
            name: "drive stores: a write that records a code end commits its delivery, finds its version moved, and is made again; the store holds one v4.Delivery under the end's key",
            cites: &["43", "103"],
            run: a_write_made_again,
        },
        Scenario {
            name: "place status: each end's delivery names the drive of its store, and the host's expired ends of two tidied fixes, one of an attached drive and one of local, each name theirs",
            cites: &["43", "56"],
            run: each_ends_drive_in_status,
        },
    ]
}

/// The drive every scenario of an attached drive names.
const ATTACHED: &str = "drv-a";

/// A world whose host's attachments name `drv-a`, its store open beside
/// `local`'s, speaking what every store of the world speaks.
fn attached() -> World {
    let world = World::new();
    world.host.set_attached_drives(&[ATTACHED]);
    world.drives.open(ATTACHED);
    world
}

/// A fix `name` launched for `recipients` in the drive `drive`, where one
/// is named, its submission held, and begun.
fn fix(
    world: &World,
    name: &str,
    recipients: &[&str],
    drive: Option<&str>,
) -> Result<PlaceId, String> {
    let launch = Launch {
        drive: drive.map(str::to_string),
        recipients: recipients.iter().map(|name| name.to_string()).collect(),
        hold_submission: true,
        ..launch("fix", name, Some("mend it"))
    };
    launched(&world.engine().launch(&launch))?;
    let id = World::id("fix", name);
    world.settle(&id);
    ensure_eq!(
        world.stage_state(&id, "code"),
        Some(StageState::Begun),
        "code"
    );
    Ok(id)
}

/// A fix `name` launched for `recipients` in the drive `drive`, where one
/// is named, begun and its code delivered, its submission held at the
/// merge queue until a scenario decides it.
fn submitted(
    world: &World,
    name: &str,
    recipients: &[&str],
    drive: Option<&str>,
) -> Result<PlaceId, String> {
    world.queue.plan_submits(vec![Plan::Hold]);
    let launch = Launch {
        drive: drive.map(str::to_string),
        recipients: recipients.iter().map(|name| name.to_string()).collect(),
        ..launch("fix", name, Some("mend it"))
    };
    launched(&world.engine().launch(&launch))?;
    let id = World::id("fix", name);
    world.settle(&id);
    deliver_fix(world, &id);
    Ok(id)
}

/// A fix as `fix` launches it, its code end delivered and settled.
fn delivered(
    world: &World,
    name: &str,
    recipients: &[&str],
    drive: Option<&str>,
) -> Result<PlaceId, String> {
    let id = fix(world, name, recipients, drive)?;
    deliver_fix(world, &id);
    world.settle(&id);
    Ok(id)
}

/// The store of `drive`.
fn store(world: &World, drive: &str) -> Result<std::sync::Arc<FakeDriveStore>, String> {
    world
        .drives
        .get(drive)
        .ok_or_else(|| format!("no store of {drive}"))
}

/// The delivery events of the store of `drive` naming `key`, or naming no
/// key, as each spells its format, in the store's order.
fn events_of(world: &World, drive: &str, key: &str) -> Result<Vec<String>, String> {
    Ok(store(world, drive)?
        .delivery_events(0)?
        .into_iter()
        .filter_map(|numbered| match &numbered.event {
            weir_delivery::Event::Delivery(delivery) if delivery.key().as_str() == key => {
                Some("delivery".to_string())
            }
            weir_delivery::Event::Handover(handover) if handover.key.as_str() == key => {
                Some(format!("handover {} by {}", handover.reader, handover.by))
            }
            weir_delivery::Event::Confirmation(confirmation)
                if confirmation.key.as_str() == key =>
            {
                Some(format!("confirmation by {}", confirmation.reader))
            }
            weir_delivery::Event::Known(known) => Some(format!("known {}", known.reader)),
            _ => None,
        })
        .collect())
}

/// The code end of the place `id` as status gives it.
fn code_of(world: &World, id: &PlaceId) -> Result<EndStatus, String> {
    world
        .status(id)?
        .ends
        .into_iter()
        .find(|end| end.key.to_string() == "stage/code/1/delivered")
        .ok_or_else(|| "no code end in status".to_string())
}

/// The delivery key of the end `end_key` of the fix `name`.
fn key_of(world: &World, name: &str, end_key: &str) -> Result<String, String> {
    world
        .delivery_key(&format!("fix--{name}"), end_key)
        .ok_or_else(|| format!("no delivery of fix--{name} [{end_key}]"))
}

fn an_end_of_an_attached_drive(_: &()) -> Outcome {
    let world = attached();
    world.terminal.add_session("ops", AgentState::Waiting);
    let id = delivered(&world, "one", &["ops"], Some(ATTACHED))?;
    ensure_eq!(world.terminal.notices("ops").len(), 1, "notices to ops");
    let key = key_of(&world, "one", "stage/code/1/delivered")?;
    ensure!(
        key.starts_with("fix--one/") && code_of(&world, &id)?.delivery.as_ref() == Some(&key),
        "the end's delivery key {key}"
    );
    world.confirm("ops", "fix--one", &["stage/code/1/delivered"])?;
    ensure_eq!(
        events_of(&world, ATTACHED, &key)?,
        vec![
            "delivery".to_string(),
            "handover ops by notice".to_string(),
            "confirmation by ops".to_string(),
            "known ops".to_string(),
        ],
        "the attached drive's store"
    );
    ensure!(
        store(&world, LOCAL_DRIVE)?.delivery_events(0)?.is_empty(),
        "the store of local holds a delivery's event"
    );
    ensure_eq!(
        code_of(&world, &id)?.drive,
        Some(ATTACHED.to_string()),
        "the drive status names"
    );
    Ok(())
}

fn numbers_that_skip(_: &()) -> Outcome {
    let world = World::new();
    fix(&world, "zero", &["boomdrive"], None)?;
    let one = delivered(&world, "one", &["ops"], None)?;
    let two = delivered(&world, "two", &["ops"], None)?;
    let numbered = world.drive.numbered();
    let number_of = |key: &str| {
        numbered
            .iter()
            .find_map(|(number, event)| match flume_seams::delivery_of(event)? {
                Ok(weir_delivery::Event::Delivery(delivery)) if delivery.key().as_str() == key => {
                    Some(*number)
                }
                _ => None,
            })
    };
    let first = code_of(&world, &one)?;
    let second = code_of(&world, &two)?;
    let (first_key, second_key) = (
        first.delivery.clone().ok_or("no key of one's end")?,
        second.delivery.clone().ok_or("no key of two's end")?,
    );
    ensure_eq!(
        (first.number, second.number),
        (number_of(&first_key), number_of(&second_key)),
        "the numbers status gives and the store's"
    );
    let (first, second) = (
        first.number.ok_or("no number of one's end")?,
        second.number.ok_or("no number of two's end")?,
    );
    ensure!(
        first > 5 && second > first,
        "the numbers {first} and {second}"
    );
    let between: Vec<&Event> = numbered
        .iter()
        .filter(|(number, _)| *number > first && *number < second)
        .map(|(_, event)| event)
        .collect();
    ensure!(
        !between.is_empty() && between.iter().all(|event| event.name() != "v4.Delivery"),
        "the events between: {between:?}"
    );
    Ok(())
}

fn another_hosts_delivery(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let key = "fix--elsewhere/0a1b2c3d/stage/code/1/delivered";
    let weir_delivery::Recorded::Add(delivery) = weir_delivery::record(
        &[],
        key,
        "flume: fix--elsewhere code delivered",
        &["ops"],
        &flume_core::deliveries::time(world.host.now()),
        604_800,
    )
    .map_err(|refusal| refusal.to_string())?
    else {
        return Err("a first record held its key".into());
    };
    world
        .drive
        .commit_as_another_host(&[event_of_delivery(&delivery.into())?]);
    world.engine().settle(None);
    ensure!(world.terminal.notices("ops").is_empty(), "a notice to ops");
    let answer = world.engine().inbox("ops", None, false);
    ensure!(
        matches!(&answer, Answer::Inbox { ends, messages, .. } if ends.is_empty() && messages.is_empty()),
        "ops's inbox: {answer:?}"
    );
    let refused = world.engine().confirm("ops", &[key.to_string()]);
    let why = refused
        .refusal()
        .ok_or("the confirm was taken")?
        .to_string();
    ensure!(why.contains(key), "the refusal names the key: {why}");
    Ok(())
}

fn a_claim_left_sending_across_a_restart(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Asking);
    let id = delivered(&world, "one", &["ops"], None)?;
    let key = key_of(&world, "one", "stage/code/1/delivered")?;
    Claims::claim(
        &*world.claims,
        &[Claim {
            drive: LOCAL_DRIVE.into(),
            key: key.clone(),
            recipient: "ops".into(),
            at: world.host.now(),
            sending: true,
            start: None,
        }],
    )?;
    world.terminal.set_session_state("ops", AgentState::Waiting);
    world.host.advance(30);
    world.settle(&id);
    ensure!(
        world.terminal.notices("ops").is_empty(),
        "a notice of a delivery a claim held sending"
    );
    world.restart();
    ensure!(
        Claims::read(&*world.claims)?.is_empty(),
        "a claim outlived flume host"
    );
    world.host.advance(30);
    world.settle(&id);
    ensure_eq!(
        world.terminal.notices("ops").len(),
        1,
        "the notices once flume host restarted"
    );
    ensure!(
        world.terminal.notices("ops")[0].contains(&key),
        "the notice names the key: {:?}",
        world.terminal.notices("ops")
    );
    Ok(())
}

fn a_store_that_cannot_be_read(_: &()) -> Outcome {
    let world = World::new();
    world.terminal.add_session("ops", AgentState::Waiting);
    let id = delivered(&world, "one", &["ops"], None)?;
    world.confirm("ops", "fix--one", &["stage/code/1/delivered"])?;
    let notices = world.terminal.notices("ops");
    world
        .drive
        .unreadable(Some("flume's store of local is shut"));
    let taken = world.drive.taken().len();
    world.host.advance(60);
    world.settle(&id);
    ensure_eq!(world.terminal.notices("ops"), notices, "the notices");
    ensure_eq!(world.drive.taken().len(), taken, "the commits taken");
    world.drive.unreadable(None);
    world.host.advance(60);
    world.settle(&id);
    let code = code_of(&world, &id)?;
    ensure!(
        code.pending_for.is_empty()
            && code
                .confirmed
                .iter()
                .any(|confirmed| confirmed.recipient == "ops"),
        "code's end once the store could be read: {code:?}"
    );
    ensure_eq!(world.terminal.notices("ops"), notices, "the notices after");
    Ok(())
}

fn one_position_in_each_store(_: &()) -> Outcome {
    let world = attached();
    let id = delivered(&world, "one", &["ops"], Some(ATTACHED))?;
    let message = "message/east/ops/1b2c3d4e";
    world.record(HOST_STORE, message, "A message to ops:\nlook", &["ops"])?;
    let key = key_of(&world, "one", "stage/code/1/delivered")?;
    world.confirm("ops", "fix--one", &["stage/code/1/delivered"])?;
    let owing = world.owing();
    ensure_eq!(
        owing
            .position(ATTACHED, "ops")
            .map(|position| position.number),
        code_of(&world, &id)?.number,
        "ops's position in the attached drive's store"
    );
    ensure_eq!(
        owing
            .position(ATTACHED, "ops")
            .map(|position| position.key.clone()),
        Some(key),
        "the delivery ops's position names"
    );
    ensure!(
        owing.position(HOST_STORE, "ops").is_none(),
        "ops's position in the store of the host"
    );
    ensure!(
        owing
            .deliveries
            .get(message)
            .is_some_and(|delivery| delivery.owed.iter().any(|owed| owed.recipient == "ops")),
        "the message owed to ops"
    );
    Ok(())
}

/// acme declares a standing agent for east/planner in the world.
fn planner_stands(world: &World, planner: &str) {
    world.host.set_stream("east", Some(Stream::default()));
    world.host.set_standing(
        planner,
        Some(StandingAgent {
            source: "acme".into(),
            agent: "east-planner".into(),
            session: Some("east".into()),
            answers: None,
            answerer: false,
        }),
    );
}

fn an_end_and_a_message_in_two_stores(_: &()) -> Outcome {
    let world = attached();
    let planner = "east/planner";
    planner_stands(&world, planner);
    delivered(&world, "one", &[planner], Some(ATTACHED))?;
    let message = "message/east/planner/1b2c3d4e";
    world.record(
        HOST_STORE,
        message,
        "A message to east/planner:\nlook",
        &[planner],
    )?;
    let key = key_of(&world, "one", "stage/code/1/delivered")?;
    let answer = world.engine().inbox(planner, None, true);
    let Answer::Inbox { ends, messages, .. } = &answer else {
        return Err(format!("the inbox answered {answer:?}"));
    };
    ensure_eq!(
        ends.iter()
            .map(|collected| (collected.end.delivery.clone(), collected.end.drive.clone()))
            .collect::<Vec<_>>(),
        vec![(Some(key.clone()), Some(ATTACHED.to_string()))],
        "the ends the inbox gave"
    );
    ensure_eq!(
        messages
            .iter()
            .map(|message| (message.key.as_str(), message.drive.as_str()))
            .collect::<Vec<_>>(),
        vec![(message, HOST_STORE)],
        "the messages the inbox gave"
    );
    let handed = format!("handover {planner} by inbox");
    let confirmed = format!("confirmation by {planner}");
    for (drive, key) in [(ATTACHED, key.as_str()), (HOST_STORE, message)] {
        let events = events_of(&world, drive, key)?;
        ensure!(
            events.contains(&handed) && events.contains(&confirmed),
            "{drive}'s store of {key}: {events:?}"
        );
    }
    let next = world.engine().inbox(planner, None, false);
    ensure!(
        matches!(&next, Answer::Inbox { ends, messages, .. } if ends.is_empty() && messages.is_empty()),
        "the next inbox: {next:?}"
    );
    Ok(())
}

fn a_message_an_earlier_release_recorded_stays_in_local(_: &()) -> Outcome {
    let world = World::new();
    let planner = "east/planner";
    planner_stands(&world, planner);
    let message = "message/east/planner/1b2c3d4e";
    world.record(
        LOCAL_DRIVE,
        message,
        "A message to east/planner:\nlook",
        &[planner],
    )?;
    let answer = world.engine().inbox(planner, None, true);
    let Answer::Inbox { messages, .. } = &answer else {
        return Err(format!("the inbox answered {answer:?}"));
    };
    ensure_eq!(
        messages
            .iter()
            .map(|message| (message.key.as_str(), message.drive.as_str()))
            .collect::<Vec<_>>(),
        vec![(message, LOCAL_DRIVE)],
        "the messages the inbox gave"
    );
    let events = events_of(&world, LOCAL_DRIVE, message)?;
    ensure!(
        events.contains(&format!("handover {planner} by inbox"))
            && events.contains(&format!("confirmation by {planner}")),
        "local's store of {message}: {events:?}"
    );
    ensure_eq!(
        world.drives.host().events(),
        vec![],
        "the events of the store of the host"
    );
    let next = world.engine().inbox(planner, None, false);
    ensure!(
        matches!(&next, Answer::Inbox { ends, messages, .. } if ends.is_empty() && messages.is_empty()),
        "the next inbox: {next:?}"
    );
    Ok(())
}

fn a_store_that_speaks_versions_one_and_two(_: &()) -> Outcome {
    let world = World::new();
    world.drive.speak(&[1, 2]);
    world.terminal.add_session("ops", AgentState::Waiting);
    let id = delivered(&world, "one", &["ops"], None)?;
    let names: Vec<String> = world
        .drive
        .events()
        .iter()
        .map(|event| event.name().to_string())
        .collect();
    ensure!(
        names.iter().any(|name| name.ends_with(".StageEnded"))
            && names.iter().all(|name| !name.starts_with("v4.")),
        "the store's events: {names:?}"
    );
    ensure!(
        world.drive.commits().iter().all(|(_, taken)| *taken),
        "a commit refused: {:?}",
        world.drive.commits()
    );
    ensure!(world.terminal.notices("ops").is_empty(), "a notice to ops");
    let code = code_of(&world, &id)?;
    ensure_eq!(
        (code.pending_for, code.delivery, code.number),
        (vec!["ops".to_string()], None, None),
        "code's end, owed with no key"
    );
    // The inbox and a wait give the end owed with no key, handing nothing
    // over, and a confirm of a key no store holds is refused naming it.
    let inbox = world.engine().inbox("ops", None, true);
    let Answer::Inbox { ends, .. } = &inbox else {
        return Err(format!("the inbox answered {inbox:?}"));
    };
    ensure!(
        ends.len() == 1
            && ends[0].end.delivery.is_none()
            && ends[0].end.pending_for == vec!["ops".to_string()]
            && !ends[0].confirmed,
        "the ends the inbox gave: {inbox:?}"
    );
    let waited = world.engine().wait(
        &id,
        &flume_core::WaitFor::Stage("code".into()),
        "ops",
        Some(0),
        true,
    );
    ensure!(
        matches!(&waited, Answer::Waited { end: Some(end), delivered: false, .. }
            if end.delivery.is_none() && end.pending_for == vec!["ops".to_string()]),
        "the wait: {waited:?}"
    );
    let key = "fix--one/0a1b2c3d/stage/code/1/delivered";
    let refused = world.engine().confirm("ops", &[key.to_string()]);
    ensure!(
        refused
            .refusal()
            .is_some_and(|why| why.to_string().contains(key)),
        "the confirm of a key no store holds: {refused:?}"
    );
    ensure!(
        world
            .drive
            .events()
            .iter()
            .all(|event| event.version() != DELIVERIES),
        "a delivery's event committed"
    );
    Ok(())
}

fn an_ends_delivery_and_a_landings(_: &()) -> Outcome {
    let world = World::new();
    let id = submitted(&world, "one", &["ops"], None)?;
    let seen = std::sync::Arc::new(std::sync::Mutex::new(None));
    let (drive, into) = (world.drive.clone(), seen.clone());
    world.store.before_next_write(move || {
        let held: Vec<String> = drive
            .events()
            .iter()
            .map(|event| event.name().to_string())
            .collect();
        *into.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(held);
    });
    world.settle(&id);
    let key = key_of(&world, "one", "stage/code/1/delivered")?;
    let together = world.drive.taken().iter().any(|events| {
        let names: Vec<&str> = events.iter().map(Event::name).collect();
        names.len() == 2 && names[0].ends_with(".StageEnded") && names[1] == "v4.Delivery"
    });
    ensure!(
        together,
        "no commit of the run's end and then its delivery: {:?}",
        world.drive.taken()
    );
    let before = seen
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take()
        .ok_or("no write")?;
    ensure!(
        before.iter().any(|name| name == "v4.Delivery"),
        "the store before the write that records the end: {before:?}"
    );
    let held = world.held(&id).ok_or("no place")?;
    ensure!(
        held.ends.iter().any(
            |end| held.place.delivery_key(&end.of).as_ref() == Some(&key) && end.delivery_recorded
        ),
        "the end marks its delivery recorded"
    );
    world.queue.decide(REPOSITORY, "fix/one", Plan::Land);
    world.settle(&id);
    let landing = key_of(&world, "one", "submission/1/landed")?;
    let of_landing = world.drive.taken().into_iter().find(|events| {
        events.iter().any(|event| {
            matches!(flume_seams::delivery_of(event), Some(Ok(weir_delivery::Event::Delivery(delivery))) if delivery.key().as_str() == landing)
        })
    });
    let of_landing = of_landing.ok_or("no commit of the landing's delivery")?;
    ensure!(
        of_landing
            .iter()
            .all(|event| !event.name().contains("Stage")),
        "the landing's commit holds an event of a run: {of_landing:?}"
    );
    Ok(())
}

fn a_delivery_the_store_refuses(_: &()) -> Outcome {
    let world = World::new();
    let id = fix(&world, "one", &["ops"], None)?;
    deliver_fix(&world, &id);
    world
        .drive
        .refuse_holding("v4.Delivery", Some("the cloud speaks no version 4"));
    world.settle(&id);
    let held = world.held(&id).ok_or("no place")?;
    ensure!(
        !held
            .ends
            .iter()
            .any(|end| matches!(&end.of, EndOf::Stage { stage, .. } if stage == "code")),
        "an end of code recorded while its delivery was refused: {:?}",
        held.ends
    );
    world.drive.refuse_holding("v4.Delivery", None);
    world.host.advance(30);
    world.settle(&id);
    let key = key_of(&world, "one", "stage/code/1/delivered")?;
    let held = world.held(&id).ok_or("no place")?;
    ensure!(
        held.ends.iter().any(
            |end| held.place.delivery_key(&end.of).as_ref() == Some(&key) && end.delivery_recorded
        ),
        "the end recorded with its delivery: {:?}",
        held.ends
    );
    Ok(())
}

fn a_write_made_again(_: &()) -> Outcome {
    let world = World::new();
    let id = fix(&world, "one", &["ops"], None)?;
    deliver_fix(&world, &id);
    let (store, at) = (world.store.clone(), id.clone());
    world.store.before_next_write(move || {
        if let Some(held) = store.held(&at) {
            store.put(&at, held);
        }
    });
    world.settle(&id);
    let key = key_of(&world, "one", "stage/code/1/delivered")?;
    let under: Vec<String> = events_of(&world, LOCAL_DRIVE, &key)?
        .into_iter()
        .filter(|event| event == "delivery")
        .collect();
    ensure_eq!(under.len(), 1, "the deliveries under {key}");
    Ok(())
}

fn each_ends_drive_in_status(_: &()) -> Outcome {
    let world = attached();
    world.host.set_ends_expire(60);
    for (name, drive) in [("one", Some(ATTACHED)), ("two", None)] {
        let id = submitted(&world, name, &["bomdrive"], drive)?;
        world.settle(&id);
        world
            .queue
            .decide(REPOSITORY, &format!("fix/{name}"), Plan::Land);
        world.settle(&id);
    }
    world.host.advance(120);
    let answer = world.engine().status(None);
    let Answer::Status { host, .. } = &answer else {
        return Err(format!("status answered {answer:?}"));
    };
    let mut expired: Vec<(String, String, bool)> = host
        .expired
        .iter()
        .filter(|end| end.key.to_string() == "submission/1/landed")
        .map(|end| (end.drive.clone(), end.recipient.clone(), end.known))
        .collect();
    expired.sort();
    ensure_eq!(
        expired,
        vec![
            (ATTACHED.to_string(), "bomdrive".to_string(), false),
            (LOCAL_DRIVE.to_string(), "bomdrive".to_string(), false),
        ],
        "the expired landings"
    );
    Ok(())
}
