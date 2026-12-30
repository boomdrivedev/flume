//! The notes the person sent on what a place proposed, which launch its
//! kind again in a new place
//! (flume-launches-an-elaboration-again-for-the-notes-sent-on-its-work). A
//! launch that names a claims origin keeps it on the host after its place
//! is tidied, and each watch keeps the origin of each place held before.
//! Each watch reads the sends of each drive that keeps an origin once,
//! after its position, a drive that cannot be read holding back no other,
//! and owes one launch for each noted origin kept. A live place of the
//! origin gets the notes as one message. Else each owed launch is made
//! once, as its earlier place's, in the same elaboration, named after its
//! stem and the send's entry, its brief the notes, what was said and what
//! the earlier place proposed. Of an elaboration only a send after its close
//! launches, on the one computer that made its newest place. One
//! whose round cannot be read stays owed, and one refused is held with its
//! words. Status gives each drive's notes and a place launched for notes.
//! The statement's clause list holds no clause of this decision's own, so
//! each scenario cites its kin's: 2 for a launch and the origin it keeps,
//! 225 for the watch, 203 for a launch flume makes, 28 for a brief, 17
//! and 75 for a repeat and two settles, 4 for a refusal, 56 for status.

use super::account_pools::stream_on;
use super::launch_offers::{asked_and_answered, study_concluding, study_offered};
use super::proposing_stages::{conclude_of, study, ELABORATION, LAUNCHED_BY};
use super::world::*;
use crate::{ensure, ensure_eq, Outcome, Scenario};
use flume_fakes::{FakeAgent, FakeClaimStore, Plan, QUEUE_REMOTE};
use flume_seams::host_store::Event as HostEvent;
use flume_seams::*;

pub fn scenarios() -> Vec<Scenario<()>> {
    vec![
        Scenario {
            name: "sent notes: An origin kept after the tidy: study--cache launched in acme on main in the stream east at priority 3 with the recipient ops, for the elaboration elb-1, and the place later dropped and tidied, the drive's notes hold elb-1 with the claims profile, the repository's folder, the place, study, cache, main, 3 and ops, and no stream",
            cites: &["2"],
            run: an_origin_kept_after_the_tidy,
        },
        Scenario {
            name: "sent notes: A later place of the same origin: a second study--cache launched after the first was tidied, on the base trial, for the same elaboration, and the drive's notes hold the origin once, with the second place and trial",
            cites: &["2"],
            run: a_later_place_of_the_same_origin,
        },
        Scenario {
            name: "sent notes: A kind that delivers no claims: a kind none of whose stages delivers claims is launched, and the drive's notes keep its origin, since its agent can propose",
            cites: &["2"],
            run: a_kind_that_delivers_no_claims,
        },
        Scenario {
            name: "sent notes: A place launched before: a held place study--cache names its origin, its drive's notes hold no entry for it, and a caller keeping watch settles twice, and after the first settle the drive's notes hold the origin with that place, and the second settle writes no entry",
            cites: &["225"],
            run: a_place_launched_before,
        },
        Scenario {
            name: "sent notes: One read at each watch: the drive local's notes keep the origin of study--cache through the fake claim store, and a caller keeping watch settles twice, and the fake claim store records two reads of the sends on local, the first after 0",
            cites: &["225"],
            run: one_read_at_each_watch,
        },
        Scenario {
            name: "sent notes: A drive that keeps no origin: the host serves local and drv-a, and only local's notes keep an origin, and a watch's settle reads the sends on local alone",
            cites: &["225"],
            run: a_drive_that_keeps_no_origin,
        },
        Scenario {
            name: "sent notes: A drive the host no longer serves: drv-b's notes keep an origin, and no attachment and no held place of the host names drv-b any more, and a watch's settle reads nothing on drv-b",
            cites: &["225"],
            run: a_drive_the_host_no_longer_serves,
        },
        Scenario {
            name: "sent notes: One drive cannot be read: the fake claim store cannot read the sends of drv-a with the words \"the store cannot be opened\", and gives a send on local that notes a version of a kept origin, and drv-a's position is unchanged and status gives those words for it, and local's send launches its place at the same settle",
            cites: &["225"],
            run: one_drive_cannot_be_read,
        },
        Scenario {
            name: "sent notes: Notes on two origins and on none: study--cache and study--wire were tidied, and ada's send in entry 3712 holds two notes on the origin of the first, one on the origin of the second, one on an origin which the notes do not keep, and one on a version of no origin, and the read gives 3720 as the last entry, and one place is launched for study--cache with its two notes, one for study--wire with its note, nothing for the others, and the position is 3720",
            cites: &["203"],
            run: notes_on_two_origins_and_on_none,
        },
        Scenario {
            name: "sent notes: Notes on three versions: ada's send in entry 3712 notes a version of an open elaboration, one that a dropped place of no elaboration proposed, and one that no place of flume proposed; the elaboration's agent gets the first as a message, the second launches its kind again under its own id, and nothing is launched for the third",
            cites: &["203"],
            run: notes_on_the_three_versions,
        },
        Scenario {
            name: "sent notes: A note on a version of a correlation id: ada's send in entry 3712 holds a note on a version of the id of study--cache and one on a version of an id that no kept place has, and one place is launched for study--cache with its note, its launch owed under the origin that the notes keep",
            cites: &["203"],
            run: a_note_on_a_version_of_a_correlation_id,
        },
        Scenario {
            name: "sent notes: A dropped place that is kept beside the place for its notes: study--cache is dropped and kept since its folder cannot be read, ada's send launches its kind again under the same id, whose agent proposes c@1, and no settle or tidy of the dropped place asks the claims store a withdrawal, while the new place lives and once it is over",
            cites: &["203"],
            run: a_dropped_place_that_is_kept_beside_its_notes_place,
        },
        Scenario {
            name: "sent notes: A note on a version of an older store: ada's send in entry 3712 holds a note on a version of the origin that the id of study--cache makes, and one place is launched for it, which keeps that id and is told the origin",
            cites: &["203"],
            run: a_note_on_an_origin_that_an_id_makes,
        },
        Scenario {
            name: "sent notes: A note on a place that an earlier flume launched: study--cache keeps an origin in place of an id, ada's send in entry 3712 holds a note on a version of its own id, and one place is launched for the origin that the notes keep",
            cites: &["203"],
            run: a_note_on_a_place_that_an_earlier_flume_launched,
        },
        Scenario {
            name: "sent notes: A send flume launches nothing for: a send holds notes only on origins the drive's notes do not keep, and nothing is launched, and the position moves to the read's last entry",
            cites: &["203"],
            run: a_send_flume_launches_nothing_for,
        },
        Scenario {
            name: "sent notes: Two sends: one read gives ada's sends in entries 3712 and 3800, each noting the origin of study--cache, which was tidied, and one place is launched for the first send, and its agent gets the notes of the second as a message",
            cites: &["203"],
            run: two_sends,
        },
        Scenario {
            name: "sent notes: The place launched for a send: ada's send in entry 3712 notes a version of the origin of study--cache, which was tidied and ran in east by its launch and is kept with main, priority 3 and the recipient ops, the host's selector for study giving talks, and the repository's study is now at version 2, and a place of study@2 is launched in acme on main in talks, from host-kind, and not in east, at priority 3 with the recipient ops and no holds, and status gives it the earlier place study--cache, its origin and entry 3712",
            cites: &["143", "203"],
            run: the_place_launched_for_a_send,
        },
        Scenario {
            name: "sent notes: A kind its launch carried: the earlier place ran a kind its launch carried as a declaration, and the new place's launch carries the same declaration",
            cites: &["203"],
            run: a_kind_its_launch_carried,
        },
        Scenario {
            name: "sent notes: The new place proposes under its own origin: the new place's kind proposes, and the earlier place kept the origin elb-1, or its own id where no elaboration started it, and its stage's prompt names that same origin, and the drive's notes keep it once, with the new place",
            cites: &["203"],
            run: the_new_place_proposes_under_its_own_origin,
        },
        Scenario {
            name: "sent notes: A first send: ada's send in entry 3712 notes a version that study--cache proposed, and the new place is study--cache-notes-3712",
            cites: &["203"],
            run: a_first_send,
        },
        Scenario {
            name: "sent notes: A send on what a place for notes proposed: ada's send in entry 3800 notes a version that study--cache-notes-3712 proposed, and the new place is study--cache-notes-3800",
            cites: &["203"],
            run: a_send_on_what_a_place_for_notes_proposed,
        },
        Scenario {
            name: "sent notes: The brief of two notes: ada's send in entry 3712 holds a note on paragraph 2 of a@1 and a note on the words \"a drive\" of paragraph 3 of b@1, and the fake claim store answers the origin of study--cache ended accepted by ada, closing a@1 and b@1, and the brief's first line asks for versions answering each note, then gives the note on a@1 paragraph 2 with its words and ada, the note on b@1 paragraph 3 with \"a drive\", then study--cache with its origin, and a@1 and b@1 accepted by ada",
            cites: &["203", "28"],
            run: the_brief_of_two_notes,
        },
        Scenario {
            name: "sent notes: The round cannot be read: a launch is owed for entry 3712, the fake claim store cannot read the round of its origin at one settle, and reads it ended accepted at the next, and the first settle launches nothing and the launch stays owed, and the second launches study--cache-notes-3712 with its brief whole",
            cites: &["203", "28"],
            run: the_round_cannot_be_read,
        },
        Scenario {
            name: "sent notes: Two settles at once: two settles at once read ada's send in entry 3712, noting the origin of study--cache, and one place study--cache-notes-3712 is launched, and the drive's notes owe nothing",
            cites: &["17", "75"],
            run: two_settles_at_once,
        },
        Scenario {
            name: "sent notes: A settle that died after its write: a settle wrote the position and the launch owed for entry 3712, and its command died before it launched, and the next watch's settle runs, and that settle launches study--cache-notes-3712, and reads the sends after the position written",
            cites: &["17", "75"],
            run: a_settle_that_died_after_its_write,
        },
        Scenario {
            name: "sent notes: A launch made before its owed entry was cleared: the drive's notes owe the launch for entry 3712, and the fake drive store already holds the place study--cache-notes-3712 launched, and the next settle launches nothing, and the drive's notes owe nothing",
            cites: &["17", "75"],
            run: a_launch_made_before_its_owed_entry_was_cleared,
        },
        Scenario {
            name: "sent notes: A base that no longer stands: the earlier place's base train/spring stands neither at origin nor on the host, and ada's send in entry 3712 notes its version, and the launch of study--cache-notes-3712 is refused naming the base, the drive's notes hold it refused with those words, flume's log names study--cache-notes-3712 and 3712 and not the words, and a later settle launches nothing for it",
            cites: &["4"],
            run: a_base_that_no_longer_stands,
        },
        Scenario {
            name: "sent notes: The merge queue away: ada's send in entry 3712 is read while the merge queue cannot be read, and the launch stays owed, flume's log saying once that it waits, and a settle once the queue reads launches study--cache-notes-3712",
            cites: &["4"],
            run: the_merge_queue_away,
        },
        Scenario {
            name: "sent notes: Status of a drive's notes: local's position is 3720, a launch for entry 3800 is owed, and a launch for entry 3712 was refused, and status gives local with the position 3720, the owed launch for 3800 and the refused one for 3712 with its words",
            cites: &["56"],
            run: status_of_a_drives_notes,
        },
        Scenario {
            name: "sent notes: Status of a place launched for notes: study--cache-notes-3712 runs, and status gives it launched for 2 notes sent in entry 3712 on what study--cache proposed under its origin",
            cites: &["56"],
            run: status_of_a_place_launched_for_notes,
        },
        Scenario {
            name: "sent notes: a send reaches an open elaboration: ada sends, in entry 3712, two notes on versions of elb-1, whose talk conclude hibernates on this host, and two settles run, and conclude's own session resumes with one message that gives both notes, and no place is launched, and a note on what a live place of no elaboration proposed reaches its agent as a message, and no place is launched",
            cites: &["203"],
            run: a_send_reaches_an_open_elaboration,
        },
        Scenario {
            name: "sent notes: a send opens a closed elaboration again: elb-1 is closed at entry 3700, and ada then sends a note on its version in entry 3712, and one place is launched for elb-1 under the launch id of entry 3712, and its claims carry elb-1, and a send of ada's in entry 3698, read after that close, whose time is after the close's, launches nothing, and the log says it once",
            cites: &["203"],
            run: a_send_opens_a_closed_elaboration_again,
        },
        Scenario {
            name: "sent notes: one computer acts on a send: two hosts keep elb-1, whose newest place the second one made, and both read ada's send, and the second alone launches, while the first says once in its log that the other acts on it, and where a yes opened elb-1 again and its launch is offered, a send read before its place stands launches nothing, and the place's agent gets the notes as one message once it is launched here",
            cites: &["17", "203"],
            run: one_computer_acts_on_a_send,
        },
        Scenario {
            name: "sent notes: the brief holds what was said: a send opens elb-1 again, whose earlier place was launched with \"how do we cache\" and had one question answered, and the brief holds those words, the question and its answer, after the notes and before what was proposed",
            cites: &["203", "28"],
            run: the_brief_holds_what_was_said,
        },
        Scenario {
            name: "sent notes: A place whose work waits in the merge queue: the last agent of a place of elb-1 delivered, and the merge queue holds its submission, so no agent of it reads a message; ada's send in entry 3712 launches one place in elb-1, whose brief holds the note, and the first place gets no message; so it is with a place of no elaboration, whose kind is launched under the place's own id",
            cites: &["203", "2"],
            run: a_place_whose_work_waits_in_the_merge_queue,
        },
        Scenario {
            name: "sent notes: A dropped place of an open elaboration: the place of elb-1 was dropped and nobody closed elb-1; ada's send in entry 3712 launches nothing and stays owed, which the log says once, and once elb-1 is launched again its agent gets the note as one message",
            cites: &["225", "17"],
            run: a_dropped_place_of_an_open_elaboration,
        },
    ]
}

/// An origin that a drive's notes keep, of a place that the store does not
/// hold.
const KEPT: &str = "0f1e2d3c4b5a69788796a5b4c3d2e1f0";

/// The id of a later launch of the elaboration.
const LATER: &str = "fedcba9876543210fedcba9876543210";

/// The published id of the launch that a send in entry 3712 gives `elb-1` on
/// the drive `local`.
const LAUNCHED_BY_3712: &str = "lch-affc02852940196de30c59a3ef980de7";

/// An origin that no drive's notes keep.
const NOT_KEPT: &str = "11112222333344445555666677778888";

/// The world's repository binding the fake claim store and declaring
/// `study`, its conclude proposing narrative and decision, and the host
/// declaring the stream `east`.
fn studying(world: &World) {
    world.bind_claims();
    world.kinds.set_kinds(REPOSITORY, vec![study()]);
    stream_on(world, "east", None, 0);
}

/// The launch of `study--<name>` on `base`, in `east` at priority 3 with
/// the recipient `ops`.
fn study_launch(name: &str, base: &str) -> Launch {
    Launch {
        base: base.into(),
        stream: Some("east".into()),
        priority: 3,
        recipients: vec!["ops".into()],
        ..launch("study", name, Some("weigh it"))
    }
}

/// `study--<name>` launched on `base` as [`study_launch`] gives it.
fn launched_study(world: &World, name: &str, base: &str) -> Result<PlaceId, String> {
    launched(&world.engine.launch(&study_launch(name, base)))?;
    Ok(World::id("study", name))
}

/// `study--<name>` launched on `main` as [`study_launch`] gives it, then
/// dropped and tidied; its origin, which is its own id.
fn tidied_study(world: &World, name: &str) -> Result<String, String> {
    let id = launched_study(world, name, "main")?;
    let origin = world.origin(&id);
    dropped_and_tidied(world, &id)?;
    Ok(origin)
}

/// `study--cache` launched on `base` for the elaboration `elb-1`.
fn elaborated(world: &World, base: &str) -> Result<PlaceId, String> {
    elaborated_by(world, LAUNCHED_BY, base)
}

/// [`elaborated`], by the launch `launch`.
fn elaborated_by(world: &World, launch: &str, base: &str) -> Result<PlaceId, String> {
    launched(&world.engine.launch(&Launch {
        id: Some(launch.into()),
        elaboration: Some(ELABORATION.into()),
        ..study_launch("cache", base)
    }))?;
    Ok(World::id("study", "cache"))
}

/// The notes of the drive `drive` as the host holds them, none read as
/// empty.
pub fn notes_of(world: &World, drive: &str) -> DriveNotes {
    match world.store.host_document(&HostKey::Notes {
        drive: drive.into(),
    }) {
        Some(HostDocument::Notes(notes)) => notes,
        _ => DriveNotes::default(),
    }
}

/// Drops the place `id` and settles it until it is tidied.
fn dropped_and_tidied(world: &World, id: &PlaceId) -> Outcome {
    if let Some(reason) = world.engine.drop_place(id, true).refusal() {
        return Err(format!("the drop was refused: {reason}"));
    }
    world.settle(id);
    ensure!(
        world
            .held(id)
            .is_none_or(|held| matches!(held.phase, Phase::Tidied { .. })),
        "the place {id} was not tidied: {:?}",
        world.held(id).map(|held| held.phase)
    );
    Ok(())
}

/// The origin `origin` as the drive `local`'s notes keep it, with what
/// launching its kind again needs: the place `id` on `base`, of `study` at
/// priority 3 with the recipient `ops`, and no stream, though the place
/// ran in `east` by its launch.
fn kept_as(world: &World, id: &PlaceId, origin: &str, base: &str) -> Outcome {
    let notes = notes_of(world, "local");
    ensure_eq!(
        notes.origins.keys().collect::<Vec<_>>(),
        vec![origin],
        "the origins kept"
    );
    let kept = &notes.origins[origin];
    ensure_eq!(
        *kept,
        OriginKept {
            profile: "claims".into(),
            repository: REPOSITORY.into(),
            address: None,
            place: id.clone(),
            source: REPO_SOURCE.into(),
            kind: "study".into(),
            declaration: None,
            name: "cache".into(),
            stem: "cache".into(),
            base: base.into(),
            priority: 3,
            recipients: vec!["ops".into()],
            intent: None,
            launched_at: kept.launched_at,
        },
        "the origin kept: its profile, repository, place, kind's source and name, declaration, name, stem, base, priority, recipients and intent"
    );
    let written = serde_json::to_value(HostDocument::Notes(notes.clone()))
        .map_err(|error| error.to_string())?;
    ensure!(
        written["origins"][origin].get("stream").is_none(),
        "the origin kept holds a stream: {}",
        written["origins"][origin]
    );
    Ok(())
}

fn an_origin_kept_after_the_tidy(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let id = elaborated(&world, "main")?;
    ensure_eq!(
        world.held(&id).and_then(|held| held.place.claims_origin),
        Some(ELABORATION.to_string()),
        "the place's origin"
    );
    dropped_and_tidied(&world, &id)?;
    kept_as(&world, &id, ELABORATION, "main")
}

fn a_later_place_of_the_same_origin(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let first = elaborated(&world, "main")?;
    dropped_and_tidied(&world, &first)?;
    world.commit("trial", &["trial.md"]);
    world.host.advance(60);
    let second = elaborated_by(&world, LATER, "trial")?;
    ensure_eq!(
        world.held(&second).map(|held| held.place.base),
        Some("trial".to_string()),
        "the second place's base"
    );
    kept_as(&world, &second, ELABORATION, "trial")
}

fn a_kind_that_delivers_no_claims(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    world.kinds.set_kinds(
        REPOSITORY,
        vec![kind(
            "patch",
            false,
            vec![stage("code", Some(Deliverable::Commits), "{{brief}}")],
        )],
    );
    launched(
        &world
            .engine
            .launch(&launch("patch", "cache", Some("mend it"))),
    )?;
    let notes = notes_of(&world, "local");
    ensure_eq!(
        notes
            .origins
            .values()
            .map(|kept| (kept.kind.as_str(), kept.place.clone()))
            .collect::<Vec<_>>(),
        vec![("patch", World::id("patch", "cache"))],
        "the origins kept"
    );
    Ok(())
}

/// A caller's watch settles the host once, with the bound of a minute.
pub fn watch(world: &World) -> Outcome {
    match world.engine().settle_every(60) {
        flume_core::Answer::Settled { .. } => Ok(()),
        other => Err(format!("the watch's settle answered {other:?}")),
    }
}

fn a_place_launched_before(_: &()) -> Outcome {
    // The place stands on a host whose notes keep nothing of its launch.
    let held = {
        let elsewhere = World::new();
        studying(&elsewhere);
        let id = launched_study(&elsewhere, "cache", "main")?;
        elsewhere.held(&id).ok_or("no held state")?
    };
    let world = World::new();
    studying(&world);
    let id = held.place.id.clone();
    let origin = held.place.claims_origin.clone().ok_or("no origin")?;
    world.store.put(&id, held);
    ensure_eq!(
        notes_of(&world, "local"),
        DriveNotes::default(),
        "the drive's notes before a watch"
    );
    world.host.advance(60);
    watch(&world)?;
    kept_as(&world, &id, &origin, "main")?;
    let first = notes_of(&world, "local").origins;
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(
        notes_of(&world, "local").origins,
        first,
        "the origins after the second settle"
    );
    Ok(())
}

/// ada's note `name` on paragraph `paragraph` of `<claim>@1`, a version
/// proposed under `origin` where given, with `words`.
pub fn note_on(origin: Option<&str>, claim: &str, paragraph: u64, words: &str) -> SentNote {
    FakeClaimStore::sent_note(
        &format!("{claim}-{paragraph}"),
        claim,
        "1",
        paragraph,
        words,
        "ada",
        None,
        origin,
    )
}

/// ada's send in `entry` of `notes`, at the entry's number of seconds.
pub fn send_of(entry: u64, notes: Vec<SentNote>) -> NotesSent {
    FakeClaimStore::sent("ada", entry, entry, notes)
}

/// The fake claim store answers the round of `origin` ended accepted by ada
/// in entry 12, closing `a@1` and `b@1`.
pub fn accepted(world: &World, origin: &str) {
    world.claim_store.answer(
        origin,
        FakeClaimStore::accepted("ada", 12, world.host.now(), &["a@1", "b@1"]),
    );
}

/// The drive `drive`'s notes keep `origin` of the place `name` of
/// `study`, launched in the world's repository on `main`, through the
/// fake claim store.
pub fn keep_on(world: &World, drive: &str, origin: &str, name: &str) {
    let mut notes = notes_of(world, drive);
    notes.origins.insert(
        origin.into(),
        OriginKept {
            profile: "claims".into(),
            repository: REPOSITORY.into(),
            address: None,
            place: World::id("study", name),
            source: REPO_SOURCE.into(),
            kind: "study".into(),
            declaration: None,
            name: name.into(),
            stem: name.into(),
            base: "main".into(),
            priority: 3,
            recipients: vec!["ops".into()],
            intent: None,
            launched_at: world.host.now(),
        },
    );
    world.store.put_host(
        &HostKey::Notes {
            drive: drive.into(),
        },
        HostDocument::Notes(notes),
    );
}

fn one_read_at_each_watch(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    launched_study(&world, "cache", "main")?;
    world.claim_store.log.clear();
    for _ in 0..2 {
        world.host.advance(60);
        watch(&world)?;
    }
    ensure_eq!(
        world.claim_store.log.of("sends"),
        vec!["sends local 0", "sends local 0"],
        "the reads of the sends, each after the position the fake's empty log gave"
    );
    ensure_eq!(
        notes_of(&world, "local").reads["claims"].position,
        Some(0),
        "the position kept"
    );
    Ok(())
}

fn a_drive_that_keeps_no_origin(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    world.host.set_attached_drives(&["drv-a"]);
    launched_study(&world, "cache", "main")?;
    world.claim_store.log.clear();
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(
        world.claim_store.log.of("sends"),
        vec!["sends local 0"],
        "the reads of the sends"
    );
    Ok(())
}

fn a_drive_the_host_no_longer_serves(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    keep_on(&world, "drv-b", KEPT, "wire");
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(
        world.claim_store.log.of("sends"),
        Vec::<String>::new(),
        "the reads of the sends"
    );
    ensure_eq!(
        notes_of(&world, "drv-b").reads,
        std::collections::BTreeMap::new(),
        "drv-b's reads"
    );
    Ok(())
}

fn one_drive_cannot_be_read(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    world.host.set_attached_drives(&["drv-a"]);
    let origin = tidied_study(&world, "cache")?;
    keep_on(&world, "drv-a", KEPT, "wire");
    let position = |world: &World| {
        notes_of(world, "drv-a")
            .reads
            .get("claims")
            .and_then(|read| read.position)
    };
    let before = position(&world);
    world
        .claim_store
        .cannot_read_sends("drv-a", Some("the store cannot be opened"));
    world.claim_store.give_sends(
        "local",
        vec![send_of(
            3712,
            vec![note_on(Some(&origin), "a", 2, "say why")],
        )],
        3720,
    );
    accepted(&world, &origin);
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(position(&world), before, "drv-a's position");
    ensure_eq!(
        notes_of(&world, "drv-a")
            .reads
            .get("claims")
            .and_then(|read| read.unread.clone()),
        Some("the store cannot be opened".to_string()),
        "drv-a's words"
    );
    ensure!(
        world
            .held(&World::id("study", "cache-notes-3712"))
            .is_some(),
        "local's send launched no place: {:?}",
        notes_of(&world, "local").launches
    );
    let host = host_status(&world)?;
    let words = host
        .notes
        .iter()
        .find(|notes| notes.drive == "drv-a")
        .and_then(|notes| notes.reads.first())
        .map(|read| (read.profile.clone(), read.unread.clone()));
    ensure_eq!(
        words,
        Some((
            "claims".to_string(),
            Some("the store cannot be opened".to_string())
        )),
        "the words status gives drv-a's read"
    );
    Ok(())
}

/// The places the world holds that were launched for notes, each with the
/// entry and the count of notes it answers, by its id.
fn launched_for_notes(world: &World) -> Vec<(PlaceId, u64, u64)> {
    world
        .store
        .places()
        .into_iter()
        .filter_map(|id| {
            let of = world.held(&id)?.place.notes_of?;
            Some((id, of.entry, of.notes))
        })
        .collect()
}

fn notes_on_two_origins_and_on_none(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let origin = tidied_study(&world, "cache")?;
    let wire = tidied_study(&world, "wire")?;
    world.claim_store.give_sends(
        "local",
        vec![send_of(
            3712,
            vec![
                note_on(Some(&origin), "a", 2, "say why"),
                note_on(Some(&wire), "c", 1, "name the wire"),
                note_on(Some(&origin), "b", 3, "say what a drive is"),
                note_on(Some(NOT_KEPT), "x", 1, "elsewhere"),
                note_on(None, "d", 4, "of no origin"),
            ],
        )],
        3720,
    );
    accepted(&world, &origin);
    world.claim_store.answer(
        &wire,
        FakeClaimStore::accepted("ada", 13, world.host.now(), &["c@1"]),
    );
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(
        launched_for_notes(&world),
        vec![
            (World::id("study", "cache-notes-3712"), 3712, 2),
            (World::id("study", "wire-notes-3712"), 3712, 1),
        ],
        "the places launched for notes, with the entry and the count of notes each answers"
    );
    let notes = notes_of(&world, "local");
    ensure_eq!(notes.reads["claims"].position, Some(3720), "the position");
    ensure_eq!(notes.launches, vec![], "the launches owed");
    Ok(())
}

fn notes_on_the_three_versions(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let talk = elaborated(&world, "main")?;
    world.settle(&talk);
    let of_elaboration = world.origin(&talk);
    let of_chore = tidied_study(&world, "wire")?;
    let places = world.drive.places()?.len();
    accepted(&world, &of_chore);
    world.claim_store.give_sends(
        "local",
        vec![send_of(
            3712,
            vec![
                note_on(Some(&of_elaboration), "a", 2, "say why"),
                note_on(Some(&of_chore), "c", 1, "name the wire"),
                note_on(None, "d", 4, "of no place"),
            ],
        )],
        3712,
    );
    world.host.advance(60);
    watch(&world)?;
    let told = noted(&world, &talk, 3712)?.ok_or("no message of the send")?;
    ensure!(
        told.contains("say why") && !told.contains("of no place"),
        "the elaboration's message: {told}"
    );
    ensure_eq!(
        launched_for_notes(&world),
        vec![(World::id("study", "wire-notes-3712"), 3712, 1)],
        "the places launched for notes"
    );
    ensure_eq!(world.drive.places()?.len(), places + 1, "the places");
    Ok(())
}

fn a_note_on_a_version_of_a_correlation_id(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let id = launched_study(&world, "cache", "main")?;
    let own = world.status(&id)?.store_id.ok_or("no store_id")?;
    dropped_and_tidied(&world, &id)?;
    world.claim_store.give_sends(
        "local",
        vec![send_of(
            3712,
            vec![
                note_on(Some(&own), "a", 2, "say why"),
                note_on(
                    Some("4bf92f3577b34da6a3ce929d0e0e4736"),
                    "x",
                    1,
                    "elsewhere",
                ),
            ],
        )],
        3720,
    );
    let read = FakeClaimStore::accepted("ada", 12, world.host.now(), &["a@1"]);
    world.claim_store.answer(&own, read);
    world.host.advance(60);
    watch(&world)?;
    let new = World::id("study", "cache-notes-3712");
    ensure_eq!(
        launched_for_notes(&world),
        vec![(new.clone(), 3712, 1)],
        "the places launched for notes"
    );
    let of = world.held(&new).and_then(|held| held.place.notes_of);
    ensure_eq!(
        of.map(|of| of.origin),
        Some(own),
        "the origin that the new place answers"
    );
    Ok(())
}

fn a_dropped_place_that_is_kept_beside_its_notes_place(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let id = launched_study(&world, "cache", "main")?;
    let own = world.status(&id)?.store_id.ok_or("no store_id")?;
    world.place.unreadable(&id.0, "the folder cannot be read");
    if let Some(reason) = world.engine().drop_place(&id, true).refusal() {
        return Err(format!("the drop was refused: {reason}"));
    }
    ensure!(
        matches!(
            world.held(&id).map(|held| held.phase),
            Some(Phase::Over { kept: Some(_), .. })
        ),
        "the dropped place is not kept"
    );
    world.claim_store.give_sends(
        "local",
        vec![send_of(3712, vec![note_on(Some(&own), "a", 2, "say why")])],
        3720,
    );
    let read = FakeClaimStore::accepted("ada", 12, world.host.now(), &["a@1"]);
    world.claim_store.answer(&own, read);
    world.host.advance(60);
    watch(&world)?;
    let new = World::id("study", "cache-notes-3712");
    ensure_eq!(
        launched_for_notes(&world),
        vec![(new.clone(), 3712, 1)],
        "the places launched for notes"
    );

    // The new place's agent proposes under the same id, and what it proposed
    // still waits once that place is over.
    world
        .claim_store
        .answer(&own, FakeClaimStore::waiting(&["c@1"]));
    for lives in [true, false] {
        if !lives {
            dropped_and_tidied(&world, &new)?;
        }
        world.host.advance(120);
        world.settle(&id);
        world.engine().tidy(Some(&id));
        ensure!(world.held(&id).is_some(), "the dropped place is gone");
        ensure_eq!(
            super::proposing_stages::withdrawals(&world),
            Vec::<String>::new(),
            format!("the withdrawals while the new place lives: {lives}")
        );
    }
    Ok(())
}

fn a_note_on_an_origin_that_an_id_makes(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    world.claim_store.take_no_correlation();
    let id = launched_study(&world, "cache", "main")?;
    let own = world.origin(&id);
    let origin = FakeClaimStore::origin_of(&own);
    dropped_and_tidied(&world, &id)?;
    let sent = send_of(3712, vec![note_on(Some(&origin), "a", 2, "say why")]);
    world.claim_store.give_sends("local", vec![sent], 3720);
    accepted(&world, &origin);
    world.host.advance(60);
    watch(&world)?;
    let new = World::id("study", "cache-notes-3712");
    let held = world.held(&new).ok_or("no place for the notes")?;
    ensure_eq!(held.place.claims_origin, Some(own), "the new place's id");
    let brief = held.place.brief.unwrap_or_default();
    ensure!(
        brief.contains(&format!("proposed under {origin}: "))
            && brief.contains("under this same origin."),
        "the brief: {brief}"
    );
    Ok(())
}

/// What a place that an earlier flume launched keeps in place of an id.
const EARLIER: &str = "elaboration:acme/study--cache";

fn a_note_on_a_place_that_an_earlier_flume_launched(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let id = launched_study(&world, "cache", "main")?;
    world.drive.write_as_earlier(|event| match event {
        Event::V10PlaceLaunched(of) => {
            let mut of = of.clone();
            of.claims_origin = Some(EARLIER.to_string()).into();
            Event::V10PlaceLaunched(of)
        }
        other => other.clone(),
    });
    let host = world.drives.host();
    host.lose_records(|event| matches!(event, HostEvent::OriginAdded(_)));
    world.restart();
    let held = world.held(&id).ok_or("no held state")?;
    ensure_eq!(
        held.place.claims_origin.as_deref(),
        Some(EARLIER),
        "what the place keeps"
    );
    let own = world.status(&id)?.store_id.ok_or("no store_id")?;
    // The next watch keeps the origin as the place holds it.
    world.host.advance(60);
    watch(&world)?;
    let kept: Vec<String> = notes_of(&world, "local").origins.into_keys().collect();
    ensure_eq!(kept, vec![EARLIER.to_string()], "the origins kept");
    dropped_and_tidied(&world, &id)?;
    let sent = send_of(3712, vec![note_on(Some(&own), "a", 2, "say why")]);
    world.claim_store.give_sends("local", vec![sent], 3720);
    accepted(&world, &own);
    world.host.advance(60);
    watch(&world)?;
    let new = World::id("study", "cache-notes-3712");
    let of = world.held(&new).and_then(|held| held.place.notes_of);
    ensure_eq!(
        of.map(|of| of.origin),
        Some(EARLIER.to_string()),
        "the origin that the new place answers"
    );
    Ok(())
}

fn a_send_flume_launches_nothing_for(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let origin = tidied_study(&world, "cache")?;
    world.claim_store.give_sends(
        "local",
        vec![send_of(
            3712,
            vec![note_on(Some(NOT_KEPT), "x", 1, "elsewhere")],
        )],
        3720,
    );
    accepted(&world, &origin);
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(
        launched_for_notes(&world),
        vec![],
        "the places launched for notes"
    );
    let notes = notes_of(&world, "local");
    ensure_eq!(
        (notes.reads["claims"].position, notes.launches),
        (Some(3720), vec![]),
        "the position and the launches owed"
    );
    Ok(())
}

fn two_sends(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let origin = tidied_study(&world, "cache")?;
    world.claim_store.give_sends(
        "local",
        vec![
            send_of(3712, vec![note_on(Some(&origin), "a", 2, "say why")]),
            send_of(3800, vec![note_on(Some(&origin), "b", 3, "say more")]),
        ],
        3800,
    );
    accepted(&world, &origin);
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(
        launched_for_notes(&world),
        vec![(World::id("study", "cache-notes-3712"), 3712, 1)],
        "the places launched for notes"
    );
    let place = World::id("study", "cache-notes-3712");
    let told = noted(&world, &place, 3800)?.ok_or("no message of the second send")?;
    ensure!(told.contains("b@1, paragraph 3"), "the message: {told}");
    ensure_eq!(notes_of(&world, "local").launches, vec![], "the notes owed");
    Ok(())
}

/// ada's send in `entry` of one note on paragraph 2 of `a@1`, a version of
/// `origin`, given on `local` with the last entry `entry`, the round on
/// `origin` ended accepted by ada closing `a@1` and `b@1`; then a watch.
fn sent_on(world: &World, origin: &str, entry: u64) -> Outcome {
    world.claim_store.give_sends(
        "local",
        vec![send_of(
            entry,
            vec![note_on(Some(origin), "a", 2, "say why")],
        )],
        entry,
    );
    world.claim_store.answer(
        origin,
        FakeClaimStore::accepted("ada", 12, world.host.now(), &["a@1", "b@1"]),
    );
    world.host.advance(60);
    watch(world)
}

/// The place for notes `study--<name>` as its held state gives it.
fn held_for_notes(world: &World, name: &str) -> Result<HeldState, String> {
    world.held(&World::id("study", name)).ok_or_else(|| {
        format!(
            "no place study--{name}: the places are {:?}, the launches owed {:?}",
            world.store.places(),
            notes_of(world, "local").launches
        )
    })
}

/// sent-notes' "The place launched for a send": the earlier place runs in
/// `east` by its launch, and the host's selector for `study` gives
/// `talks`, which the new place takes.
fn the_place_launched_for_a_send(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    stream_on(&world, "talks", None, 0);
    world.host.name_stream(None, Some("study"), Some("talks"));
    let earlier = launched_study(&world, "cache", "main")?;
    let origin = world.origin(&earlier);
    ensure_eq!(
        world.held(&earlier).map(|held| held.place.stream),
        Some(StreamHeld {
            name: "east".into(),
            from: StreamFrom::Launch,
            selector: None,
            control: None,
        }),
        "the earlier place's stream"
    );
    let mut again = study();
    again.version = 2;
    world.kinds.set_kinds(REPOSITORY, vec![again]);
    dropped_and_tidied(&world, &earlier)?;
    sent_on(&world, &origin, 3712)?;
    let held = held_for_notes(&world, "cache-notes-3712")?;
    let place = &held.place;
    ensure_eq!(
        (
            place.kind.version,
            place.kind_from.as_ref().map(|from| from.identity.version),
            place.repository.as_str(),
            place.base.as_str(),
            place.stream.clone(),
            held.priority,
            place.recipients.clone(),
            place.drive.as_str(),
        ),
        (
            2,
            Some(2),
            REPOSITORY,
            "main",
            StreamHeld {
                name: "talks".into(),
                from: StreamFrom::HostKind,
                selector: Some(SelectorMatch {
                    repository: None,
                    kind: Some("study".into()),
                }),
                control: None,
            },
            3,
            vec!["ops".to_string()],
            "local"
        ),
        "the new place's kind's version, repository, base, stream, priority, recipients and drive"
    );
    ensure!(
        place.settings.is_empty() && place.mark.is_none() && place.params.is_none(),
        "the new place holds a setting, mark or parameters of its own: {place:?}"
    );
    ensure_eq!(
        place.notes_of,
        Some(NotesOf {
            place: earlier,
            origin: origin.clone(),
            entry: 3712,
            notes: 1,
            stem: "cache".into(),
        }),
        "the notes the new place answers"
    );
    let status = world.status(&place.id)?;
    ensure_eq!(
        status.notes_of.map(|of| (of.place, of.origin, of.entry)),
        Some((World::id("study", "cache"), origin, 3712)),
        "the earlier place, its origin and the entry status gives"
    );
    Ok(())
}

fn a_kind_its_launch_carried(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    world.kinds.set_kinds(REPOSITORY, vec![]);
    world.kinds.set_declaration("study.toml", vec![study()]);
    launched(&world.engine.launch(&Launch {
        declaration: Some("study.toml".into()),
        ..study_launch("cache", "main")
    }))?;
    let earlier = World::id("study", "cache");
    let origin = world.origin(&earlier);
    let notes = notes_of(&world, "local");
    ensure_eq!(
        notes.origins[&origin].declaration.as_deref(),
        Some("study.toml"),
        "the declaration kept"
    );
    dropped_and_tidied(&world, &earlier)?;
    world.kinds.log.clear();
    sent_on(&world, &origin, 3712)?;
    let held = held_for_notes(&world, "cache-notes-3712")?;
    let from = held
        .place
        .kind_from
        .ok_or("the new place holds no kind's source")?;
    ensure_eq!(
        (from.source.as_str(), from.declaration_file.as_deref()),
        (LAUNCH_SOURCE, Some("study.toml")),
        "where the new place's kind came from"
    );
    ensure!(
        world
            .kinds
            .log
            .calls()
            .contains(&"read_declaration study.toml".to_string()),
        "the new place's launch read no declaration: {:?}",
        world.kinds.log.calls()
    );
    Ok(())
}

fn the_new_place_proposes_under_its_own_origin(_: &()) -> Outcome {
    for elaboration in [true, false] {
        let world = World::new();
        studying(&world);
        let own = match elaboration {
            true => {
                closed_at(&world, 3700)?;
                ELABORATION.to_string()
            }
            false => tidied_study(&world, "cache")?,
        };
        sent_on(&world, &own, 3712)?;
        let id = World::id("study", "cache-notes-3712");
        ensure_eq!(
            world.held(&id).and_then(|held| held.place.claims_origin),
            Some(own.clone()),
            "the new place's origin"
        );
        world.claim_store.answer(&own, FakeClaimStore::waiting(&[]));
        world.commit("study/cache-notes-3712", &["gather.md"]);
        world.host.advance(60);
        world.settle(&id);
        let conclude = World::identity("study", "cache-notes-3712", "conclude", 1);
        let prompt = world.prompt(&id, &conclude).ok_or_else(|| {
            format!(
                "conclude did not start: {:?}",
                world.stage_state(&id, "conclude")
            )
        })?;
        ensure!(
            prompt.contains(&own),
            "conclude's prompt names not its own origin: {prompt}"
        );
        let notes = notes_of(&world, "local");
        let kept: Vec<_> = notes.origins.iter().collect();
        ensure_eq!(kept.len(), 1, "the origins kept");
        ensure_eq!(
            (kept[0].0, &kept[0].1.place),
            (&own, &id),
            "the origin kept"
        );
    }
    Ok(())
}

fn a_first_send(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let origin = tidied_study(&world, "cache")?;
    sent_on(&world, &origin, 3712)?;
    held_for_notes(&world, "cache-notes-3712").map(|_| ())
}

fn a_send_on_what_a_place_for_notes_proposed(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let origin = tidied_study(&world, "cache")?;
    sent_on(&world, &origin, 3712)?;
    held_for_notes(&world, "cache-notes-3712")?;
    dropped_and_tidied(&world, &World::id("study", "cache-notes-3712"))?;
    sent_on(&world, &origin, 3800)?;
    let held = held_for_notes(&world, "cache-notes-3800")?;
    ensure_eq!(
        held.place.notes_of.map(|of| (of.place, of.entry, of.stem)),
        Some((
            World::id("study", "cache-notes-3712"),
            3800,
            "cache".to_string()
        )),
        "the earlier place, the entry and the stem the new place keeps"
    );
    ensure!(
        world
            .held(&World::id("study", "cache-notes-3712-notes-3800"))
            .is_none(),
        "a place named after the earlier place's whole name was launched"
    );
    Ok(())
}

/// The brief of the place launched for ada's two notes in entry 3712 on
/// what `study--cache` proposed, the round on its origin ended accepted
/// by ada in entry 12.
fn brief_of_two_notes(origin: &str) -> String {
    format!(
        "ada sent notes on what study--cache proposed under {origin}: propose new versions of the claims that answer each note, under this same correlation id.\n\n\
         - a@1, paragraph 2, by ada, quoted:\n  > say why the cache is read once\n\
         - b@1, paragraph 3, on the words \"a drive\" in \"each place names a drive when it is made\", by ada, quoted:\n  > say what a drive is\n\n\
         What was said before under {origin}:\n\nstudy--cache was launched with:\nweigh it\n\n\
         study--cache proposed under {origin}, as the claim store's last round on it gives:\n\
         - a@1, accepted by ada in entry 12\n\
         - b@1, accepted by ada in entry 12"
    )
}

/// ada's send in entry 3712 of a note on paragraph 2 of `a@1` and one on
/// the words "a drive" of paragraph 3 of `b@1`, both of `origin`, given on
/// `local` with the last entry 3720.
fn two_notes(world: &World, origin: &str) {
    let mut drive = note_on(Some(origin), "b", 3, "say what a drive is");
    drive.selected = Some(SelectedWords {
        words: "a drive".into(),
        before: "each place names ".into(),
        after: " when it is made".into(),
    });
    world.claim_store.give_sends(
        "local",
        vec![send_of(
            3712,
            vec![
                note_on(Some(origin), "a", 2, "say why the cache is read once"),
                drive,
            ],
        )],
        3720,
    );
}

fn the_brief_of_two_notes(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let origin = tidied_study(&world, "cache")?;
    two_notes(&world, &origin);
    accepted(&world, &origin);
    world.host.advance(60);
    watch(&world)?;
    let held = held_for_notes(&world, "cache-notes-3712")?;
    ensure_eq!(
        held.place.brief,
        Some(brief_of_two_notes(&origin)),
        "the new place's brief"
    );
    Ok(())
}

fn the_merge_queue_away(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    // The merge queue is read for a kind that lands.
    let lands = Kind {
        lands: true,
        ..study()
    };
    world.kinds.set_kinds(REPOSITORY, vec![lands]);
    let origin = tidied_study(&world, "cache")?;
    two_notes(&world, &origin);
    accepted(&world, &origin);
    world.queue.unreadable("the merge queue is away");
    for _ in 0..3 {
        world.host.advance(60);
        watch(&world)?;
    }
    let owed: Vec<(u64, Option<String>)> = notes_of(&world, "local")
        .launches
        .into_iter()
        .map(|owed| (owed.entry, owed.refused))
        .collect();
    ensure_eq!(owed, vec![(3712, None)], "the launches owed");
    ensure_eq!(launched_for_notes(&world), vec![], "the places for notes");
    let said = world.host.logged.calls();
    let said = said.iter().filter(|line| {
        line.contains("study--cache-notes-3712") && line.contains("waits, and stays owed")
    });
    ensure_eq!(said.count(), 1, "the lines of the log that say it waits");

    // The base's head is asked of the remote first, and the fetcher is away.
    world.queue.readable();
    world.base_on_the_queues_remote("main")?;
    let words = "the fetcher is away";
    world.fetcher.refuse(REPOSITORY, QUEUE_REMOTE, words);
    for _ in 0..3 {
        world.host.advance(60);
        watch(&world)?;
    }
    let refused = notes_of(&world, "local").launches.remove(0).refused;
    ensure_eq!(refused, None, "the launch owed while the fetcher is away");
    ensure_eq!(launched_for_notes(&world), vec![], "the places for notes");

    world.fetcher.answer(REPOSITORY, QUEUE_REMOTE);
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(launched_for_notes(&world).len(), 1, "the places after");
    Ok(())
}

fn the_round_cannot_be_read(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let origin = tidied_study(&world, "cache")?;
    two_notes(&world, &origin);
    accepted(&world, &origin);
    world
        .claim_store
        .cannot_read(Some("the store cannot be opened"));
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(
        launched_for_notes(&world),
        vec![],
        "the places launched for notes"
    );
    let owed: Vec<(u64, String, Option<String>)> = notes_of(&world, "local")
        .launches
        .into_iter()
        .map(|owed| (owed.entry, owed.name, owed.refused))
        .collect();
    ensure_eq!(
        owed,
        vec![(3712, "cache-notes-3712".to_string(), None)],
        "the launches owed"
    );
    world.claim_store.cannot_read(None);
    world.host.advance(60);
    watch(&world)?;
    let held = held_for_notes(&world, "cache-notes-3712")?;
    ensure_eq!(
        held.place.brief,
        Some(brief_of_two_notes(&origin)),
        "the new place's brief"
    );
    ensure_eq!(
        notes_of(&world, "local").launches,
        vec![],
        "the launches owed"
    );
    Ok(())
}

/// The launch owed for ada's send in entry 3712 of one note on paragraph
/// 2 of `a@1`, a version of `origin`.
fn owed_3712(origin: &str) -> NotesLaunch {
    NotesLaunch {
        entry: 3712,
        person: "ada".into(),
        at: 3712,
        origin: origin.into(),
        name: "cache-notes-3712".into(),
        notes: vec![note_on(Some(origin), "a", 2, "say why")],
        refused: None,
    }
}

/// The drive `local`'s notes owe `owed`, their position `position`.
fn owing(world: &World, owed: NotesLaunch, position: u64) {
    let mut notes = notes_of(world, "local");
    notes.launches = vec![owed];
    notes.reads.insert(
        "claims".into(),
        NotesRead {
            position: Some(position),
            unread: None,
            read_at: world.host.now(),
        },
    );
    world.store.put_host(
        &HostKey::Notes {
            drive: "local".into(),
        },
        HostDocument::Notes(notes),
    );
}

fn two_settles_at_once(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let origin = tidied_study(&world, "cache")?;
    world.claim_store.give_sends(
        "local",
        vec![send_of(
            3712,
            vec![note_on(Some(&origin), "a", 2, "say why")],
        )],
        3720,
    );
    accepted(&world, &origin);
    world.host.advance(60);
    world.claim_store.log.clear();
    // The other settle runs whole between this one's read of the sends and
    // its write of what it read.
    let other = world.engine();
    world.claim_store.after_next_sends(move || {
        other.settle_every(60);
    });
    watch(&world)?;
    ensure_eq!(
        world.claim_store.log.of("sends"),
        vec!["sends local 0", "sends local 0"],
        "the two settles' reads of the sends"
    );
    ensure_eq!(
        launched_for_notes(&world),
        vec![(World::id("study", "cache-notes-3712"), 3712, 1)],
        "the places launched for notes"
    );
    ensure_eq!(
        world.place.log.count("make"),
        2,
        "the places made: study--cache and one for its notes"
    );
    let notes = notes_of(&world, "local");
    ensure_eq!(
        (notes.reads["claims"].position, notes.launches),
        (Some(3720), vec![]),
        "the position and the launches owed"
    );
    Ok(())
}

fn a_settle_that_died_after_its_write(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let origin = tidied_study(&world, "cache")?;
    world.claim_store.give_sends(
        "local",
        vec![send_of(
            3712,
            vec![note_on(Some(&origin), "a", 2, "say why")],
        )],
        3720,
    );
    accepted(&world, &origin);
    owing(&world, owed_3712(&origin), 3720);
    world.claim_store.log.clear();
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(
        launched_for_notes(&world),
        vec![(World::id("study", "cache-notes-3712"), 3712, 1)],
        "the places launched for notes"
    );
    ensure_eq!(
        world.claim_store.log.of("sends"),
        vec!["sends local 3720"],
        "the read of the sends"
    );
    ensure_eq!(
        notes_of(&world, "local").launches,
        vec![],
        "the launches owed"
    );
    Ok(())
}

fn a_launch_made_before_its_owed_entry_was_cleared(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let origin = tidied_study(&world, "cache")?;
    sent_on(&world, &origin, 3712)?;
    let id = World::id("study", "cache-notes-3712");
    dropped_and_tidied(&world, &id)?;
    if let Some(version) = world.store.versioned(&id).map(|read| read.version) {
        world.store.write(&id, Some(version), None);
    }
    ensure!(world.held(&id).is_none(), "the place's held state stands");
    ensure!(
        world.drive.places().is_ok_and(|places| places
            .iter()
            .any(|facts| facts.launch.name == "cache-notes-3712" && facts.launch.base == "main")),
        "the fake drive store holds no place launched as cache-notes-3712"
    );
    owing(&world, owed_3712(&origin), 3712);
    let made = world.place.log.count("make");
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(world.place.log.count("make"), made, "the places made");
    ensure!(world.held(&id).is_none(), "the place was launched again");
    ensure_eq!(
        notes_of(&world, "local").launches,
        vec![],
        "the launches owed"
    );
    Ok(())
}

fn a_base_that_no_longer_stands(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    keep_on(&world, "local", KEPT, "cache");
    let mut notes = notes_of(&world, "local");
    if let Some(kept) = notes.origins.get_mut(KEPT) {
        kept.base = "train/spring".into();
    }
    world.store.put_host(
        &HostKey::Notes {
            drive: "local".into(),
        },
        HostDocument::Notes(notes),
    );
    world.claim_store.give_sends(
        "local",
        vec![send_of(3712, vec![note_on(Some(KEPT), "a", 2, "say why")])],
        3720,
    );
    accepted(&world, KEPT);
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(
        launched_for_notes(&world),
        vec![],
        "the places launched for notes"
    );
    let launches = notes_of(&world, "local").launches;
    let refused = match launches.as_slice() {
        [launch] if launch.entry == 3712 => launch.refused.clone(),
        _ => None,
    }
    .ok_or_else(|| format!("the drive's notes hold no refused launch for 3712: {launches:?}"))?;
    ensure!(
        refused.contains("train/spring"),
        "the refusal names not the base: {refused}"
    );
    let logged: Vec<String> = world
        .host
        .logged
        .calls()
        .into_iter()
        .filter(|line| line.contains("study--cache-notes-3712"))
        .collect();
    ensure!(
        logged.len() == 1
            && logged[0].contains("3712")
            && !logged[0].contains(&refused)
            && !logged[0].contains("train/spring"),
        "flume's log of the refusal: {logged:?}"
    );
    let made = world.place.log.count("make");
    world.kinds.log.clear();
    world.host.advance(60);
    watch(&world)?;
    ensure_eq!(world.place.log.count("make"), made, "the places made");
    ensure_eq!(
        notes_of(&world, "local").launches,
        launches,
        "the launches held"
    );
    ensure!(
        world
            .kinds
            .log
            .calls()
            .iter()
            .all(|call| !call.starts_with("read_named")),
        "a later settle launched it again: {:?}",
        world.kinds.log.calls()
    );
    Ok(())
}

/// The host's part of status.
fn host_status(world: &World) -> Result<flume_core::HostStatus, String> {
    match world.engine().status(None) {
        flume_core::Answer::Status { host, .. } => Ok(host),
        other => Err(format!("status answered {other:?}")),
    }
}

fn status_of_a_drives_notes(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let origin = tidied_study(&world, "cache")?;
    world.keep_watch();
    let refused = "the base train/spring stands neither at origin nor on this host";
    owing(
        &world,
        NotesLaunch {
            entry: 3800,
            name: "cache-notes-3800".into(),
            ..owed_3712(&origin)
        },
        3720,
    );
    let mut notes = notes_of(&world, "local");
    notes.launches.push(NotesLaunch {
        refused: Some(refused.into()),
        ..owed_3712(&origin)
    });
    world.store.put_host(
        &HostKey::Notes {
            drive: "local".into(),
        },
        HostDocument::Notes(notes),
    );
    let host = host_status(&world)?;
    let local = host
        .notes
        .iter()
        .find(|notes| notes.drive == "local")
        .ok_or_else(|| format!("status gives no notes of local: {:?}", host.notes))?;
    ensure_eq!(
        local
            .reads
            .iter()
            .map(|read| (read.profile.as_str(), read.position, read.unread.clone()))
            .collect::<Vec<_>>(),
        vec![("claims", Some(3720), None)],
        "the reads status gives"
    );
    let earlier = World::id("study", "cache");
    ensure_eq!(
        local.launches,
        vec![
            flume_core::NotesLaunchStatus {
                place: earlier.clone(),
                origin: origin.clone(),
                entry: 3800,
                name: "study--cache-notes-3800".into(),
                notes: 1,
                refused: None,
            },
            flume_core::NotesLaunchStatus {
                place: earlier,
                origin: origin.clone(),
                entry: 3712,
                name: "study--cache-notes-3712".into(),
                notes: 1,
                refused: Some(refused.into()),
            },
        ],
        "the launches status gives"
    );
    Ok(())
}

fn status_of_a_place_launched_for_notes(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let origin = tidied_study(&world, "cache")?;
    two_notes(&world, &origin);
    accepted(&world, &origin);
    world.host.advance(60);
    watch(&world)?;
    let id = World::id("study", "cache-notes-3712");
    let status = world.status(&id)?;
    ensure_eq!(
        status.notes_of,
        Some(NotesOf {
            place: World::id("study", "cache"),
            origin: origin.clone(),
            entry: 3712,
            notes: 2,
            stem: "cache".into(),
        }),
        "the notes status gives the place launched for"
    );
    let words = "launched for the notes sent in entry 3712 on what study--cache proposed";
    ensure_eq!(
        status.line.notes.as_deref(),
        Some(words),
        "the place's line's words of its notes"
    );
    ensure!(
        status.line.full.contains(words),
        "the place's full line gives not its notes: {}",
        status.line.full
    );
    Ok(())
}

/// The words of the message at the place's agent's address that gives the
/// notes of the send in `entry`; none where none is recorded.
fn noted(world: &World, id: &PlaceId, entry: u64) -> Result<Option<String>, String> {
    let key = format!("message/{}/notes-{entry}", world.address(id)?);
    let owing = world.owing();
    Ok(owing.deliveries.get(&key).map(|of| of.message.clone()))
}

/// The elaboration of the place `id` closed at `entry` of the claim store's
/// log, no later stage to run, and the place tidied.
fn closes_at(world: &World, id: &PlaceId, entry: i64) -> Outcome {
    let by = Some("ada".to_string());
    let engine = world.engine();
    let closed = engine.finish_closing(id, true, Some(false), Some(entry), by);
    ensure!(closed.refusal().is_none(), "the close: {closed:?}");
    world.settle(id);
    let live = world.held(id).filter(|held| held.phase == Phase::Live);
    ensure!(live.is_none(), "the place stands after its close");
    Ok(())
}

/// `study--cache` launched for `elb-1`, which was closed at `entry`.
fn closed_at(world: &World, entry: i64) -> Outcome {
    let id = elaborated(world, "main")?;
    closes_at(world, &id, entry)
}

/// The launch and the elaboration of each place that the drive's store holds.
fn launches(places: &[PlaceFacts]) -> Vec<(Option<String>, Option<String>)> {
    let of = places.iter().map(|place| &place.launch);
    of.map(|launch| (launch.launch_id.clone(), launch.elaboration.clone()))
        .collect()
}

/// The host reads and does the sends once more, a minute later.
fn watch_again(world: &World) -> Outcome {
    world.host.advance(60);
    watch(world)
}

fn a_send_reaches_an_open_elaboration(_: &()) -> Outcome {
    for elaboration in [Some(ELABORATION), None] {
        let world = World::new();
        studying(&world);
        let mut kind = study();
        kind.stages[1].hibernates = true;
        world.kinds.set_kinds(REPOSITORY, vec![kind]);
        world.agent.set_session(&conclude_of(1), "s-1");
        let carried = Carry::Yes {
            session: "s-1".into(),
        };
        world.agent.carry_to(FakeAgent::LOGIN, carried);
        let id = match elaboration {
            Some(_) => elaborated(&world, "main")?,
            None => launched_study(&world, "cache", "main")?,
        };
        let origin = world.origin(&id);
        world.commit("study/cache", &["gather.md"]);
        world.settle(&id);
        world
            .claim_store
            .answer(&origin, FakeClaimStore::waiting(&["a@1", "b@1"]));
        world.settle(&id);
        let asleep = world.engine().hibernate(&id, false);
        ensure!(asleep.refusal().is_none(), "the hibernate: {asleep:?}");
        let places = world.drive.places()?.len();
        two_notes(&world, &origin);
        for _ in 0..2 {
            watch_again(&world)?;
        }
        let told = noted(&world, &id, 3712)?.ok_or("no message of the send")?;
        for words in [
            "say why the cache is read once",
            "say what a drive is",
            "a drive",
        ] {
            ensure!(told.contains(words), "the message lacks {words:?}: {told}");
        }
        let resumed = Identity {
            resume: 1,
            ..conclude_of(1)
        };
        ensure!(
            world.terminal.opened(&resumed).is_some(),
            "conclude's session was not resumed: {:?}",
            world.stage_state(&id, "conclude")
        );
        ensure_eq!(world.drive.places()?.len(), places, "the places launched");
        ensure_eq!(notes_of(&world, "local").launches, vec![], "the notes owed");
    }
    Ok(())
}

fn a_send_opens_a_closed_elaboration_again(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    closed_at(&world, 3700)?;
    accepted(&world, ELABORATION);
    // Its time is after the close's, and its entry is not.
    let mut early = send_of(3698, vec![note_on(Some(ELABORATION), "a", 2, "say why")]);
    early.at = world.host.now() + 30;
    world.claim_store.give_sends("local", vec![early], 3699);
    for _ in 0..2 {
        watch_again(&world)?;
    }
    ensure_eq!(
        launched_for_notes(&world),
        vec![],
        "launched for entry 3698"
    );
    let logged = world.host.logged.calls();
    let said = logged.iter().filter(|line| line.contains("3698"));
    ensure_eq!(said.count(), 1, "the lines of the log that name entry 3698");

    sent_on(&world, ELABORATION, 3712)?;
    watch_again(&world)?;
    let id = World::id("study", "cache-notes-3712");
    ensure_eq!(
        launched_for_notes(&world),
        vec![(id.clone(), 3712, 1)],
        "launched for entry 3712"
    );
    ensure_eq!(
        world.origin(&id),
        ELABORATION.to_string(),
        "its claims' origin"
    );
    let launched = launches(&world.drive.places()?);
    let of = launched
        .iter()
        .filter(|(_, elaboration)| elaboration.as_deref() == Some(ELABORATION))
        .count();
    ensure_eq!(of, 2, "the places of the elaboration");
    let published: Option<&str> = launched
        .iter()
        .filter_map(|(launch, _)| launch.as_deref())
        .find(|launch| *launch != LAUNCHED_BY);
    // The SHA-256 of `elaboration:local:<elb-1>:send:3712`.
    ensure_eq!(published, Some(LAUNCHED_BY_3712), "the launch's id");
    Ok(())
}

fn one_computer_acts_on_a_send(_: &()) -> Outcome {
    let one = World::new();
    studying(&one);
    closed_at(&one, 3600)?;
    // Each fake host draws the same ids, so the second draws some first.
    let two = World::new();
    two.begun("notes", Some(Deliverable::Commits), "one")?;
    studying(&two);
    two.drive.commit_as_another_host(&one.drive.events());
    let before = two.drive.events().len();
    let second = elaborated_by(&two, LATER, "main")?;
    closes_at(&two, &second, 3700)?;
    one.drive
        .commit_as_another_host(&two.drive.events()[before..]);
    for world in [&one, &two] {
        ensure!(
            notes_of(world, "local").origins.contains_key(ELABORATION),
            "a host does not keep the elaboration"
        );
        sent_on(world, ELABORATION, 3712)?;
        watch_again(world)?;
        ensure_eq!(notes_of(world, "local").launches, vec![], "the notes owed");
    }
    for (world, says) in [(&one, 1), (&two, 0)] {
        let logged = world.host.logged.calls();
        let said = logged
            .iter()
            .filter(|line| line.contains("3712") && line.contains("another computer"));
        ensure_eq!(
            said.count(),
            says,
            "the lines that leave the send to another"
        );
    }
    ensure_eq!(launched_for_notes(&one), vec![], "launched by the first");
    ensure_eq!(launched_for_notes(&two).len(), 1, "launched by the second");

    let world = World::new();
    let first = study_offered(&world, "launch-a", Some(ELABORATION));
    let id = study_concluding(&world, &first)?;
    closes_at(&world, &id, 3700)?;
    let mut second = study_offered(&world, "launch-b", Some(ELABORATION));
    second.name = "again".into();
    world.bring_offer(&second);
    accepted(&world, ELABORATION);
    let sent = send_of(3712, vec![note_on(Some(ELABORATION), "a", 2, "say why")]);
    world
        .claim_store
        .give_sends(OFFERED_DRIVE, vec![sent], 3712);
    watch_again(&world)?;
    ensure_eq!(
        world.offers_drive().places()?.len(),
        1,
        "the places launched"
    );
    ensure_eq!(
        notes_of(&world, OFFERED_DRIVE).launches.len(),
        1,
        "the notes owed before the place stands"
    );
    for _ in 0..2 {
        world.decide_offers()?;
        world.offers_drive().settle();
    }
    watch_again(&world)?;
    let launched = launches(&world.offers_drive().places()?);
    ensure_eq!(
        launched.len(),
        2,
        format!("the places launched: {launched:?}")
    );
    ensure!(
        noted(&world, &World::id("study", "again"), 3712)?
            .is_some_and(|told| told.contains("say why")),
        "the place of the later launch got no message"
    );
    ensure_eq!(
        notes_of(&world, OFFERED_DRIVE).launches,
        vec![],
        "the notes owed"
    );
    Ok(())
}

fn a_place_whose_work_waits_in_the_merge_queue(_: &()) -> Outcome {
    for elaboration in [Some(ELABORATION), None] {
        let world = World::new();
        studying(&world);
        let mut lands = study();
        lands.lands = true;
        lands.stages.truncate(1);
        world.kinds.set_kinds(REPOSITORY, vec![lands]);
        world.queue.plan_submits(vec![Plan::Hold]);
        let id = match elaboration {
            Some(_) => elaborated(&world, "main")?,
            None => launched_study(&world, "cache", "main")?,
        };
        let origin = world.origin(&id);
        world.settle(&id);
        world.commit("study/cache", &["gather.md"]);
        world.settle(&id);
        let held = world.held(&id).ok_or("no held state")?;
        ensure_eq!(
            (held.phase, held.submission.submits),
            (Phase::Live, 1),
            "the place's phase and its submissions"
        );
        sent_on(&world, &origin, 3712)?;
        ensure_eq!(noted(&world, &id, 3712)?, None, "the first place's message");
        let new = held_for_notes(&world, "cache-notes-3712")?;
        ensure_eq!(
            (
                new.place.elaboration.as_deref(),
                new.place.claims_origin.as_deref()
            ),
            (elaboration, Some(origin.as_str())),
            "the new place's elaboration and origin"
        );
        let brief = new.place.brief.unwrap_or_default();
        ensure!(brief.contains("say why"), "the new place's brief: {brief}");
        ensure_eq!(notes_of(&world, "local").launches, vec![], "the notes owed");
    }
    Ok(())
}

fn a_dropped_place_of_an_open_elaboration(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    let id = elaborated(&world, "main")?;
    dropped_and_tidied(&world, &id)?;
    sent_on(&world, ELABORATION, 3712)?;
    watch_again(&world)?;
    ensure_eq!(launched_for_notes(&world), vec![], "the places for notes");
    let owed = notes_of(&world, "local").launches;
    let owed: Vec<_> = owed.iter().map(|of| (of.entry, &of.refused)).collect();
    ensure_eq!(owed, vec![(3712, &None)], "the notes owed");
    let logged = world.host.logged.calls();
    let said = logged.iter().filter(|line| line.contains("stay owed"));
    ensure_eq!(said.count(), 1, "the lines of the log that say it");

    let again = elaborated_by(&world, LATER, "main")?;
    watch_again(&world)?;
    let told = noted(&world, &again, 3712)?.ok_or("no message of the send")?;
    ensure!(told.contains("say why"), "the message: {told}");
    ensure_eq!(notes_of(&world, "local").launches, vec![], "the notes owed");
    Ok(())
}

fn the_brief_holds_what_was_said(_: &()) -> Outcome {
    let world = World::new();
    studying(&world);
    launched(&world.engine.launch(&Launch {
        id: Some(LAUNCHED_BY.into()),
        elaboration: Some(ELABORATION.into()),
        brief: Some("how do we cache".into()),
        ..study_launch("cache", "main")
    }))?;
    let id = World::id("study", "cache");
    world.settle(&id);
    world.commit("study/cache", &["gather.md"]);
    world.settle(&id);
    asked_and_answered(&world, &id, "Which of the two?", "the first")?;
    closes_at(&world, &id, 3700)?;
    let brief_of = |world: &World, entry: u64| -> Result<String, String> {
        sent_on(world, ELABORATION, entry)?;
        let held = held_for_notes(world, &format!("cache-notes-{entry}"))?;
        held.place.brief.ok_or_else(|| "no brief".into())
    };
    let brief = brief_of(&world, 3712)?;
    let mut last = 0;
    for part in [
        "a@1, paragraph 2, by ada, quoted:\n  > say why",
        "how do we cache",
        "Which of the two?",
        "answered: the first",
        "a@1, accepted by ada in entry 12",
    ] {
        let at = brief[last..].find(part);
        last += at.ok_or_else(|| format!("the brief lacks {part:?} there: {brief}"))?;
    }
    // What was said comes once, however often the elaboration is opened again.
    closes_at(&world, &World::id("study", "cache-notes-3712"), 3750)?;
    let brief = brief_of(&world, 3800)?;
    for part in ["how do we cache", "Which of the two?"] {
        ensure_eq!(
            brief.matches(part).count(),
            1,
            format!("{part:?} in {brief}")
        );
    }
    Ok(())
}
