//! The computer's own documents over the fakes: each fact reads back from
//! the events that its write made, in the process that wrote it and in one
//! that starts after it.

use super::*;
use flume_fakes::{FakeDriveStore, FakeDriveStores, FakeStore};
use std::sync::Arc;

const NOW: Seconds = 1_796_641_200;

struct World {
    records: Arc<FakeDriveStore>,
    files: FakeStore,
    documents: Documents,
}

impl World {
    fn new() -> World {
        World {
            records: FakeDriveStores::default().host(),
            files: FakeStore::default(),
            documents: Documents::default(),
        }
    }

    fn read(&self, key: &HostKey) -> Option<HostVersioned> {
        self.read_by(&self.documents, key)
    }

    fn read_by(&self, documents: &Documents, key: &HostKey) -> Option<HostVersioned> {
        let read = documents.read(&*self.records, &self.files, key);
        read.expect("the store reads")
    }

    /// The document as a process that starts now reads it.
    fn after_a_restart(&self, key: &HostKey) -> Option<HostDocument> {
        self.read_by(&Documents::default(), key)
            .map(|read| read.document)
    }

    fn write_at(
        &self,
        key: &HostKey,
        at: Option<u64>,
        next: Option<&HostDocument>,
    ) -> Result<Written, String> {
        self.write_by(&self.documents, key, at, next)
    }

    fn write_by(
        &self,
        documents: &Documents,
        key: &HostKey,
        at: Option<u64>,
        next: Option<&HostDocument>,
    ) -> Result<Written, String> {
        let given = Given {
            now: NOW,
            cause: "test".into(),
            program: Some("fake".into()),
            known: Known {
                home: Some("/home/ann".into()),
                ..Known::default()
            },
        };
        documents.write(&*self.records, &self.files, key, at, next, &given)
    }

    /// Writes `next` where the document stands, and gives the names of the
    /// events that made it.
    fn write(&self, key: &HostKey, next: Option<&HostDocument>) -> Vec<&'static str> {
        let before = self.records.records().len();
        let at = self.read(key).map(|read| read.version);
        let written = self.write_at(key, at, next).expect("the write");
        assert!(matches!(written, Written::Written { .. }), "{written:?}");
        assert_eq!(self.read(key).map(|read| read.document).as_ref(), next);
        let events = self.records.records();
        events[before..].iter().map(Event::name).collect()
    }
}

fn account() -> HostKey {
    HostKey::Account {
        pool: "work".into(),
        account: "seat-1".into(),
    }
}

fn spent() -> AccountDocument {
    AccountDocument {
        spent: Some(AccountSpent {
            until: NOW + 3600,
            words: Some("the limit is reached".into()),
            recorded_at: NOW - 5,
            unread: false,
            again: true,
            window: Some("five_hour".into()),
        }),
        reading: None,
    }
}

fn reading(used: u32) -> AccountReading {
    AccountReading {
        taken_at: NOW - 60,
        agent: "fake".into(),
        session: Some("0193f0a1".into()),
        windows: vec![UsageWindow {
            name: "five_hour".into(),
            used,
            resets_at: Some(NOW + 3600),
        }],
    }
}

fn notes_key() -> HostKey {
    HostKey::Notes {
        drive: "rivet".into(),
    }
}

fn origin() -> OriginKept {
    OriginKept {
        profile: "boom".into(),
        repository: "/work/clones/api".into(),
        address: Some("acme/api".into()),
        place: PlaceId::new("/work/clones/api/places/elaborate--codes"),
        source: "flume".into(),
        kind: "elaborate".into(),
        declaration: Some("/work/kinds/flume.toml".into()),
        name: "codes".into(),
        stem: "codes".into(),
        base: "main".into(),
        priority: -2,
        recipients: vec!["ada".into(), "review".into()],
        intent: Some("sign-in".into()),
        launched_at: NOW - 900,
    }
}

fn launch(entry: u64) -> NotesLaunch {
    NotesLaunch {
        entry,
        person: "ada".into(),
        at: NOW - 300,
        origin: "elaborate/codes".into(),
        name: format!("codes-notes-{entry}"),
        notes: vec![SentNote {
            name: "note-1".into(),
            claim: "a-claim".into(),
            version: "0a1b2c3d".into(),
            paragraph: 2,
            words: "say why, as /work/notes.md does".into(),
            person: "ada".into(),
            selected: None,
            origin: Some("elaborate/codes".into()),
        }],
        refused: None,
    }
}

fn notes() -> DriveNotes {
    DriveNotes {
        origins: BTreeMap::from([("elaborate/codes".into(), origin())]),
        reads: BTreeMap::from([(
            "boom".into(),
            NotesRead {
                position: Some(3712),
                unread: None,
                read_at: NOW - 30,
            },
        )]),
        launches: vec![launch(3711), launch(3712)],
    }
}

fn controls_key() -> HostKey {
    HostKey::Controls {
        drive: "rivet".into(),
    }
}

/// Does `act` on the stream `default` in `controls`, as a live control does.
fn control(controls: &mut DriveControls, act: StreamAct, id: &str, at: Seconds) {
    let (drive, stream) = ("rivet".to_string().into(), "default".to_string().into());
    let time = rfc3339_of(at).into();
    did(
        controls,
        act,
        &drive,
        &stream,
        &id.to_string().into(),
        &time,
    );
}

/// flume's own watch, kept by the process `by` where it is given.
fn watched(by: Option<&str>, began: Seconds, ended: Option<Seconds>) -> HostDocument {
    HostDocument::Watch(Watched {
        began,
        bound: 300,
        by: by.map(str::to_string),
        ended,
        own: true,
    })
}

/// The watch of a caller whose settle the process `by` runs, where it is
/// given.
fn callers(by: Option<&str>, began: Seconds, ended: Option<Seconds>) -> HostDocument {
    match watched(by, began, ended) {
        HostDocument::Watch(watched) => HostDocument::Watch(Watched {
            own: false,
            ..watched
        }),
        other => other,
    }
}

fn kept_key() -> HostKey {
    HostKey::Kept {
        repository: "/work/clones/api".into(),
        branch: "fix/codes".into(),
    }
}

fn kept(head: char) -> KeptBranch {
    KeptBranch {
        kind: "fix".into(),
        name: "codes".into(),
        head: Revision::new(head.to_string().repeat(40)),
        kept_at: NOW - 10,
    }
}

#[test]
fn a_fact_that_no_event_says_is_told_as_lost() {
    let world = World::new();
    let mut controls = DriveControls::default();
    control(&mut controls, StreamAct::Pause, "ctl-1", NOW);
    controls.done.push(ControlDone {
        id: "ctl-2".into(),
        words: "an invented act".into(),
    });
    let next = HostDocument::Controls(controls);
    let refused = world.write_at(&controls_key(), None, Some(&next));
    let why = refused.expect_err("the invented act is told");
    assert!(
        why.contains("no event says") && why.contains("done"),
        "{why}"
    );
    assert!(world.records.records().is_empty(), "nothing is written");
    assert_eq!(world.read(&controls_key()), None);

    world.write(&account(), Some(&HostDocument::Account(spent())));
    let at = world.read(&account()).map(|read| read.version);
    let gone = HostDocument::Account(AccountDocument::default());
    let why = world.write_at(&account(), at, Some(&gone));
    let why = why.expect_err("an account's spent time goes by no event");
    assert!(why.contains("account work/seat-1"), "{why}");
}

#[test]
fn an_account_reads_back_from_its_events() {
    let world = World::new();
    let mut next = spent();
    let write = |next: &AccountDocument| {
        world.write(&account(), Some(&HostDocument::Account(next.clone())))
    };
    assert_eq!(write(&next), ["v1.AccountSpent"]);
    next.reading = Some(reading(4200));
    assert_eq!(write(&next), ["v1.AccountRead"]);
    let read = world.after_a_restart(&account());
    assert_eq!(read, Some(HostDocument::Account(next.clone())));

    // The part under one percent and the words that an event cannot hold
    // stay with the process, and what a threshold reads stays for ever.
    next.reading = Some(AccountReading {
        taken_at: NOW,
        agent: "flume:api:fix--codes:code:1".into(),
        ..reading(9999)
    });
    next.spent = Some(AccountSpent {
        words: Some("the limit of /work/home is reached".into()),
        ..spent().spent.expect("spent")
    });
    assert_eq!(write(&next), ["v1.AccountSpent", "v1.AccountRead"]);
    let Some(HostDocument::Account(read)) = world.after_a_restart(&account()) else {
        panic!("the account reads back");
    };
    let read = (read.spent.expect("spent"), read.reading.expect("a reading"));
    assert_eq!(
        read.0.words.as_deref(),
        Some("the limit of <path> is reached")
    );
    assert_eq!(
        (read.1.windows[0].used, read.1.agent.as_str()),
        (9900, "fake")
    );
}

#[test]
fn words_that_name_this_computer_are_written_clean_and_stand_whole() {
    let world = World::new();
    let whole = "/home/ann/.agent is full, told by k3y-of-a-start";
    let given = |secret: Option<&str>| Given {
        now: NOW,
        cause: "test".into(),
        program: Some("fake".into()),
        known: Known {
            home: Some("/home/ann".into()),
            secrets: secret.into_iter().map(Into::into).collect(),
            ..Known::default()
        },
    };
    let write = |at, next: &AccountDocument, secret| {
        let (records, next) = (&*world.records, HostDocument::Account(next.clone()));
        let documents = &world.documents;
        documents.write(
            records,
            &world.files,
            &account(),
            at,
            Some(&next),
            &given(secret),
        )
    };
    let mut next = spent();
    next.spent.as_mut().expect("the limit").words = Some(whole.into());
    let written = write(None, &next, Some("k3y-of-a-start")).expect("the write");
    let Written::Written { version } = written else {
        panic!("{written:?}");
    };
    let args = world.records.records()[0].args().to_string();
    assert!(
        !args.contains("/home/ann") && !args.contains("k3y"),
        "{args}"
    );
    assert_eq!(
        world.read(&account()).map(|read| read.document),
        Some(HostDocument::Account(next.clone()))
    );
    // The start has ended, so its secret is known no more, and a reading
    // beside the same words writes that reading alone.
    next.reading = Some(reading(4200));
    let written = write(Some(version), &next, None);
    assert!(
        matches!(written, Ok(Written::Written { .. })),
        "{written:?}"
    );
    assert_eq!(world.records.records().len(), 2);
}

#[test]
fn a_reading_of_no_known_program_is_refused() {
    let world = World::new();
    let next = HostDocument::Account(AccountDocument {
        spent: None,
        reading: Some(reading(4200)),
    });
    let given = Given {
        now: NOW,
        cause: "test".into(),
        program: None,
        known: Known::default(),
    };
    let (records, documents) = (&*world.records, &world.documents);
    let written = documents.write(records, &world.files, &account(), None, Some(&next), &given);
    assert!(written.is_err_and(|why| why.contains("which program")));
}

#[test]
fn the_notes_of_a_drive_read_back_from_their_events() {
    let world = World::new();
    let mut next = notes();
    let write =
        |next: &DriveNotes| world.write(&notes_key(), Some(&HostDocument::Notes(next.clone())));
    let made = [
        "v1.OriginAdded",
        "v1.NotesLaunchOwed",
        "v1.NotesLaunchOwed",
        "v1.NotesRead",
    ];
    assert_eq!(write(&next), made);
    let read = || world.after_a_restart(&notes_key());
    assert_eq!(read(), Some(HostDocument::Notes(next.clone())));

    next.launches.remove(0);
    next.launches[0].refused = Some("a place of that name is live".into());
    assert_eq!(write(&next), ["v1.NotesLaunchEnded", "v1.NotesLaunchEnded"]);
    assert_eq!(read(), Some(HostDocument::Notes(next.clone())));

    // A read that gave nothing new is no event.
    let boom = next.reads.get_mut("boom").expect("a read");
    boom.read_at = NOW + 60;
    assert!(write(&next).is_empty());
    let boom = next.reads.get_mut("boom").expect("a read");
    (boom.unread, boom.read_at) = (Some("boom gave no answer".into()), NOW + 120);
    assert_eq!(write(&next), ["v1.NotesRead"]);
    assert_eq!(read(), Some(HostDocument::Notes(next)));
}

#[test]
fn notes_whose_file_is_gone_are_unread_and_hold_back_no_other_document() {
    let world = World::new();
    world.write(&notes_key(), Some(&HostDocument::Notes(notes())));
    world.write(&account(), Some(&HostDocument::Account(spent())));
    let (empty, started) = (FakeStore::default(), Documents::default());
    for _ in 0..2 {
        let why = started.read(&*world.records, &empty, &notes_key());
        assert!(why.is_err_and(|why| why.contains("is missing")));
    }
    let read = started.read(&*world.records, &empty, &account());
    let read = read.expect("the account reads").expect("it stands");
    assert_eq!(read.document, HostDocument::Account(spent()));
    assert_eq!(
        world
            .read_by(&started, &notes_key())
            .map(|read| read.document),
        Some(HostDocument::Notes(notes())),
        "the notes read once their files do"
    );
}

#[test]
fn a_drives_controls_read_back_from_their_events() {
    let world = World::new();
    let mut next = DriveControls::default();
    for (n, (act, event)) in [
        (StreamAct::Pause, "v1.StreamPaused"),
        (StreamAct::Pause, "v1.StreamPaused"),
        (StreamAct::Drain, "v1.StreamDrained"),
        (StreamAct::Drain, "v1.StreamDrained"),
        (StreamAct::Resume, "v1.StreamResumed"),
        (StreamAct::Resume, "v1.StreamResumed"),
        (StreamAct::Pause, "v1.StreamPaused"),
    ]
    .into_iter()
    .enumerate()
    {
        control(&mut next, act, &format!("ctl-{n}"), NOW + n as Seconds);
        let document = HostDocument::Controls(next.clone());
        assert_eq!(world.write(&controls_key(), Some(&document)), [event]);
        assert_eq!(world.after_a_restart(&controls_key()), Some(document));
    }
    // The drive's store says that a control was answered, so letting go of
    // its record is no event.
    next.done.clear();
    let document = HostDocument::Controls(next.clone());
    assert!(world.write(&controls_key(), Some(&document)).is_empty());
    let Some(HostDocument::Controls(read)) = world.after_a_restart(&controls_key()) else {
        panic!("the controls read back");
    };
    assert_eq!((read.streams, read.done.len()), (next.streams.clone(), 7));

    control(&mut next, StreamAct::Resume, "ctl-9", NOW + 9);
    world.write(&controls_key(), Some(&HostDocument::Controls(next)));
    assert!(world.write(&controls_key(), None).is_empty());
}

#[test]
fn a_watchs_process_is_named_where_its_start_is_a_time() {
    let named = process_named("4711@1766600000.250000").expect("a process");
    assert_eq!(
        (*named.pid, named.started_at.as_str()),
        (4711, rfc3339_of(1_766_600_000).as_str())
    );
    for other in ["4711@", "4711@88213", "command-1"] {
        assert!(process_named(other).is_none(), "{other}");
    }
}

#[test]
fn a_watch_reads_back_and_its_settles_write_nothing() {
    let world = World::new();
    let write = |next: &HostDocument| world.write(&HostKey::Watch, Some(next));
    assert_eq!(write(&watched(None, NOW, None)), ["v1.WatchStarted"]);
    let ended = watched(None, NOW, Some(NOW + 5));
    assert_eq!(write(&ended), ["v1.WatchFinished"]);
    assert_eq!(world.after_a_restart(&HostKey::Watch), Some(ended));

    let by = Some("4711@1796641000.000001");
    assert_eq!(write(&watched(by, NOW + 10, None)), ["v1.WatchStarted"]);
    for settle in 1..4 {
        let began = NOW + 10 * settle;
        assert!(write(&watched(by, began, Some(began + 2))).is_empty());
        assert!(write(&watched(by, began + 10, None)).is_empty());
    }
    let after = world.after_a_restart(&HostKey::Watch);
    assert_eq!(after, Some(watched(None, NOW + 10, None)));

    // The flume host that starts next begins a watch of its own.
    let (started, next) = (
        Documents::default(),
        watched(Some("4712@1"), NOW + 90, None),
    );
    let at = world
        .read_by(&started, &HostKey::Watch)
        .map(|read| read.version);
    let written = world.write_by(&started, &HostKey::Watch, at, Some(&next));
    assert!(matches!(written, Ok(Written::Written { .. })));
    assert_eq!(world.records.records().len(), 4);
}

#[test]
fn a_watch_that_its_process_ends_reads_back_ended() {
    let world = World::new();
    let write = |next: &HostDocument| world.write(&HostKey::Watch, Some(next));
    let by = Some("4711@1796641000.000001");
    assert_eq!(write(&watched(by, NOW, None)), ["v1.WatchStarted"]);
    assert!(write(&watched(by, NOW, Some(NOW + 2))).is_empty());
    assert!(write(&watched(by, NOW + 60, None)).is_empty());
    // The process stops in the middle of a look.
    let over = watched(None, NOW + 60, Some(NOW + 61));
    assert_eq!(write(&over), ["v1.WatchFinished"]);
    let after = world.after_a_restart(&HostKey::Watch);
    assert_eq!(after, Some(watched(None, NOW, Some(NOW + 61))));

    // The next one begins its own, which has no end yet.
    let next = watched(Some("4712@1"), NOW + 90, None);
    assert_eq!(write(&next), ["v1.WatchStarted"]);
    let after = world.after_a_restart(&HostKey::Watch);
    assert_eq!(after, Some(watched(None, NOW + 90, None)));
}

/// The published words of the two events: "The process that watches, or null
/// for flume's own.", and "A watch of flume's own ended. A caller's watch has
/// no end here."
#[test]
fn a_callers_watch_names_its_process_and_has_no_end() {
    let world = World::new();
    let write = |next: &HostDocument| world.write(&HostKey::Watch, Some(next));
    let by = Some("4711@1796641000.000001");
    let named = || {
        let records = world.records.records();
        let last = records.last().expect("a record").args();
        last["by"].clone()
    };
    assert_eq!(write(&callers(by, NOW, None)), ["v1.WatchStarted"]);
    assert_eq!(named()["pid"], 4711, "the process of a caller's");
    assert!(write(&callers(by, NOW, Some(NOW + 2))).is_empty(), "no end");
    let after = world.after_a_restart(&HostKey::Watch);
    assert_eq!(after, Some(callers(None, NOW, None)));

    // A look of the same process with the same bound is flume's own.
    let look = watched(by, NOW + 60, None);
    assert_eq!(write(&look), ["v1.WatchStarted"]);
    assert!(named().is_null(), "flume's own names {}", named());
    // A caller's settle stands as flume host stops: its own ends for itself.
    assert_eq!(write(&callers(by, NOW + 70, None)), ["v1.WatchStarted"]);
    let over = watched(None, NOW + 71, Some(NOW + 71));
    assert_eq!(write(&over), ["v1.WatchStarted", "v1.WatchFinished"]);
    assert_eq!(world.after_a_restart(&HostKey::Watch), Some(over));
}

#[test]
fn a_kept_branch_reads_back_until_it_is_released() {
    let world = World::new();
    let first = HostDocument::Kept(kept('a'));
    assert_eq!(world.write(&kept_key(), Some(&first)), ["v1.BranchKept"]);
    assert_eq!(world.after_a_restart(&kept_key()), Some(first.clone()));
    let again = HostDocument::Kept(kept('b'));
    assert_eq!(world.write(&kept_key(), Some(&again)), ["v1.BranchKept"]);
    assert_eq!(world.write(&kept_key(), None), ["v1.BranchReleased"]);
    assert_eq!(world.after_a_restart(&kept_key()), None);
    assert_eq!(world.write(&kept_key(), Some(&first)), ["v1.BranchKept"]);
}

#[test]
fn the_times_of_notices_stand_in_memory_alone() {
    let world = World::new();
    let key = HostKey::Notices {
        recipient: "ops".into(),
    };
    let next = HostDocument::Notices(NoticeTimes {
        at: NOW,
        again: 1,
        turn_ended: None,
    });
    assert!(world.write(&key, Some(&next)).is_empty());
    let moved = world.write_at(&key, None, Some(&next));
    assert_eq!(moved, Ok(Written::Moved));
    assert_eq!(world.after_a_restart(&key), None);
    assert!(world.write(&key, None).is_empty());
}

#[test]
fn documents_of_one_name_under_two_keys_lie_apart() {
    let world = World::new();
    let of = |repository: &str| HostKey::Kept {
        repository: repository.into(),
        branch: "fix/one".into(),
    };
    let times = |again| {
        HostDocument::Notices(NoticeTimes {
            at: NOW,
            again,
            turn_ended: Some(NOW + 20),
        })
    };
    let to = |recipient: &str| HostKey::Notices {
        recipient: recipient.into(),
    };
    let on = |drive: &str| HostKey::Notes {
        drive: drive.into(),
    };
    let mut other = notes();
    other.launches.clear();
    let read = |key: &HostKey| world.read(key).map(|read| read.document);
    for (one, two, first, second) in [
        (
            of("/r/one"),
            of("/r/two"),
            HostDocument::Kept(kept('a')),
            HostDocument::Kept(kept('b')),
        ),
        (to("east/ops"), to("ops"), times(0), times(3)),
        (
            on("local"),
            on("drv/a"),
            HostDocument::Notes(notes()),
            HostDocument::Notes(other),
        ),
    ] {
        world.write(&one, Some(&first));
        world.write(&two, Some(&second));
        assert_eq!(read(&one), Some(first), "{one}");
        // The notes of a drive are never removed.
        if !matches!(one, HostKey::Notes { .. }) {
            world.write(&one, None);
            assert_eq!(read(&one), None, "{one}");
        }
        assert_eq!(read(&two), Some(second), "{two}");
    }
}

#[test]
fn of_two_writers_at_one_version_the_later_moved() {
    let world = World::new();
    let first = HostDocument::Account(spent());
    let mut later = spent();
    later.reading = Some(reading(4200));
    let later = HostDocument::Account(later);
    world.write(&account(), Some(&first));
    assert_eq!(
        world.write_at(&account(), None, Some(&later)),
        Ok(Written::Moved)
    );
    let at = world.read(&account()).map(|read| read.version);

    // In one process, and in another over the same store.
    let other = Documents::default();
    assert_eq!(
        world.read_by(&other, &account()).map(|read| read.version),
        at
    );
    world.write(&account(), Some(&later));
    assert_eq!(
        world.write_at(&account(), at, Some(&first)),
        Ok(Written::Moved)
    );
    let moved = world.write_by(&other, &account(), at, Some(&first));
    assert_eq!(moved, Ok(Written::Moved));
    let read = world.read_by(&other, &account()).map(|read| read.document);
    assert_eq!(read, Some(later));

    // A write that no event says moves the version on too.
    let by = |began| watched(Some("4711@1"), began, None);
    world.write(&HostKey::Watch, Some(&by(NOW)));
    let at = world.read(&HostKey::Watch).map(|read| read.version);
    world.write(&HostKey::Watch, Some(&by(NOW + 10)));
    let moved = world.write_at(&HostKey::Watch, at, Some(&by(NOW + 5)));
    assert_eq!(moved, Ok(Written::Moved));
}

#[test]
fn a_write_that_changes_nothing_writes_nothing() {
    let world = World::new();
    let by = watched(Some("4711@1"), NOW, None);
    let mut paused = DriveControls::default();
    control(&mut paused, StreamAct::Pause, "ctl-1", NOW);
    for (key, document) in [
        (account(), HostDocument::Account(spent())),
        (HostKey::Watch, by),
        (notes_key(), HostDocument::Notes(notes())),
        (controls_key(), HostDocument::Controls(paused)),
        (kept_key(), HostDocument::Kept(kept('a'))),
    ] {
        assert!(!world.write(&key, Some(&document)).is_empty(), "{key}");
        let version = world.read(&key).map(|read| read.version);
        assert!(world.write(&key, Some(&document)).is_empty(), "{key}");
        assert_eq!(world.read(&key).map(|read| read.version), version, "{key}");
    }
}

#[test]
fn a_store_that_cannot_be_read_or_written_is_no_empty_document() {
    let world = World::new();
    let first = HostDocument::Account(spent());
    world.write(&account(), Some(&first));
    world.records.unreadable(Some("the store is shut"));
    let read = world
        .documents
        .read(&*world.records, &world.files, &account());
    assert_eq!(read, Err("the store is shut".to_string()));
    let written = world.write_at(&account(), None, Some(&first));
    assert_eq!(written, Err("the store is shut".to_string()));
    world.records.unreadable(None);

    let mut next = spent();
    next.reading = Some(reading(4200));
    let next = HostDocument::Account(next);
    let at = world.read(&account()).map(|read| read.version);
    world.records.refuse_next_record("the disk is full");
    let written = world.write_at(&account(), at, Some(&next));
    assert_eq!(written, Err("the disk is full".to_string()));
    assert_eq!(
        world.read(&account()).map(|read| read.document),
        Some(first)
    );
}

#[test]
fn a_document_is_built_from_the_events_of_its_key_alone() {
    let world = World::new();
    world.write(&account(), Some(&HostDocument::Account(spent())));
    world.write(&kept_key(), Some(&HostDocument::Kept(kept('a'))));
    let events = world.records.records();
    let file = |named: &str| -> Result<String, String> { Err(format!("no file {named}")) };
    let read = document(&account(), &events, &file);
    assert_eq!(read, Ok(Some((1, HostDocument::Account(spent())))));
    assert_eq!(document(&notes_key(), &events, &file), Ok(None));
}
