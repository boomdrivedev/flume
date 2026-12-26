//! The facts of a place that an event of version 10 once had no form for:
//! each is written, and reads back from the events alone.

use crate::telemetry::tests::{held, start, World, REPOSITORY};
use flume_seams::*;

/// The place that `before` is, with what `change` makes of it, as a restart
/// of flume host reads it from its events.
fn reads_back(world: &World, before: &HeldState, change: impl FnOnce(&mut HeldState)) -> HeldState {
    let id = &before.place.id;
    world.store.put(id, before.clone());
    let turned = world.engine().turned(id, change);
    turned.expect("each fact has its event");
    world.store.restart();
    world.store.held(id).expect("the place after a restart")
}

/// The place [`held`] with its stage's first start at work.
fn at_work(world: &World) -> HeldState {
    let mut held = held();
    let now = world.host.now();
    held.stages[0].state = StageState::Begun;
    held.stages[0].starts = 1;
    held.stages[0].start = Some(start(1, now));
    held
}

fn unread() -> Option<BoomEntry> {
    let reason = "Boom did not answer.".to_string();
    Some(BoomEntry::Unread { reason })
}

fn launch(name: &str) -> Launch {
    Launch {
        repository: REPOSITORY.into(),
        kind: "fix".into(),
        name: name.into(),
        base: "main".into(),
        brief: Some("mend it".into()),
        ..Launch::default()
    }
}

/// drive-store-schema's `WaitChanged`: a claim's name and version stand whole
/// in the claims of the round, and in no entry of the merge queue.
#[test]
fn a_rounds_claims_of_long_names_read_back() {
    let world = World::new();
    let mut claims = vec![
        format!("{}@4f0d6b7c8a91", "each-place-".repeat(8)),
        "a-bolts-close-waits-on-no-review@f51c20009fed".to_string(),
    ];
    claims.extend((0..600).map(|n| format!("a-claim-{n}@f51c20009fed")));
    let since = world.host.now();
    let read = reads_back(&world, &at_work(&world), |next| {
        next.stages[0].round = Some(RoundHeld {
            began: 40,
            since,
            waiting: claims.clone(),
            unread: None,
            taken: None,
        });
    });
    let round = read.stages[0].round.as_ref().expect("the round");
    assert_eq!(round.waiting, claims[..500], "the first of them");
    let events = world.drive.events();
    let changed = events.iter().find_map(|event| match event {
        Event::WaitChanged(of) => Some(of),
        _ => None,
    });
    let changed = changed.expect("the wait's change");
    assert_eq!(changed.unanswered_claim_count.0, Some(602));
    assert!(changed.queue_entries.is_empty(), "{changed:?}");
}

/// A stage that proposes waits for room, and then starts, while Boom's log
/// cannot be read.
#[test]
fn a_log_of_booms_that_could_not_be_read_reads_back() {
    let world = World::new();
    let now = world.host.now();
    let counts = Counted {
        start: 1,
        at: now,
        head: flume_fakes::commit(1),
        made_from: 0,
        boom: unread(),
    };
    let waits = reads_back(&world, &held(), |next| {
        next.current = Some(0);
        let stage = &mut next.stages[0];
        stage.state = StageState::WaitingForRoom;
        stage.since = Some(now);
        stage.wait_recorded = Some(now);
        stage.counts = Some(counts.clone());
        stage.room = Some(RoomWait {
            order: 1,
            ..RoomWait::default()
        });
    });
    assert_eq!(waits.stages[0].counts, Some(counts.clone()));
    let world = World::new();
    let starts = reads_back(&world, &held(), |next| {
        next.current = Some(0);
        let stage = &mut next.stages[0];
        let mut start = start(2, now);
        start.begun_at = None;
        start.stream = Some(DEFAULT_STREAM.into());
        start.session = Some(SessionHeld {
            name: None,
            from: SessionFrom::Own,
        });
        start.boom = unread();
        start.counts = Some(counts.clone());
        stage.counts = Some(counts.clone());
        stage.state = StageState::Starting;
        stage.since = Some(now);
        stage.starts = 2;
        stage.start = Some(start);
    });
    let start = starts.stages[0].start.as_ref().expect("the start");
    assert_eq!(
        (&start.boom, &start.counts),
        (&unread(), &Some(counts)),
        "what the start counts from"
    );
}

#[test]
fn a_refusal_of_many_words_reads_back() {
    for of_a_setting in [true, false] {
        let world = World::new();
        let words = format!("no {} is set for the stage", "variable ".repeat(40));
        let read = reads_back(&world, &held(), |next| {
            next.current = Some(0);
            let stage = &mut next.stages[0];
            stage.state = StageState::Refused;
            stage.since = Some(world.host.now());
            match of_a_setting {
                true => stage.refused_setting = Some(words.clone()),
                false => stage.refused_part = Some(words.clone()),
            }
        });
        let stage = &read.stages[0];
        let (setting, part) = (&stage.refused_setting, &stage.refused_part);
        match of_a_setting {
            true => assert_eq!((setting, part), (&Some(words), &None)),
            false => assert_eq!((setting, part), (&None, &Some(words))),
        }
    }
}

/// An earlier submission that the merge queue holds no record of any more
/// goes, and nobody is told of it. The submit after it has no answer yet, so
/// nothing took its place.
#[test]
fn an_earlier_submission_with_no_record_goes() {
    let world = World::new();
    let mut before = held();
    before.submission.submits = 1;
    before.submission.id = Some("5".into());
    let id = before.place.id.clone();
    world.store.put(&id, before.clone());
    let engine = world.engine();
    let submits = engine.turned(&id, |next| {
        next.submission.submitting = true;
        next.submission.id = None;
        next.submission.before = Some("5".into());
        next.submission.earlier = vec![EarlierSubmission {
            submit: 1,
            id: "5".into(),
            replaced: false,
            verdict: None,
        }];
    });
    submits.expect("the submit after it");
    let gone = engine.turned(&id, |next| next.submission.earlier.clear());
    gone.expect("its end");
    world.store.restart();
    let read = world.store.held(&id).expect("the place");
    assert_eq!((read.submission.earlier, read.ends), (vec![], vec![]));
    let outcome = world
        .drive
        .events()
        .into_iter()
        .find_map(|event| match event {
            Event::SubmissionEnded(of) => Some(of.outcome),
            _ => None,
        });
    assert!(
        matches!(outcome, Some(v10::Verdict::NoRecord)),
        "{outcome:?}"
    );
}

/// A repository whose owner no store's form holds is launched in, and
/// recorded with no address.
#[test]
fn a_launch_in_a_repository_of_an_owner_that_no_form_holds() {
    let world = World::new();
    world
        .git
        .set_origin_url(REPOSITORY, "git@git.example.org:_acme/widgets.git");
    let place = world.launch("one");
    let held = world.store.held(&place).expect("the place");
    assert_eq!(held.place.address, None);
}

/// A launch whose name or whose recipient no event could hold is refused
/// with words, before anything is made.
#[test]
fn a_launch_of_a_name_that_no_form_holds_is_refused() {
    let world = World::new();
    let named = launch(&"n".repeat(201));
    let mut asked = launch("one");
    asked.recipients = vec!["ops\nplanner".into()];
    for (launch, what) in [(named, "the launch's name"), (asked, "the recipient")] {
        let answer = world.engine().launch(&launch);
        let reason = answer.refusal().unwrap_or_else(|| panic!("{answer:?}"));
        assert!(
            reason.contains(what) && reason.contains("no name that flume's store holds"),
            "{reason}"
        );
        assert_eq!(world.store.places(), vec![]);
    }
}

#[test]
fn a_name_made_of_a_long_stem_fits() {
    use crate::machine::words::{fits_a_name, name_of};
    let stem = "s".repeat(200);
    for tail in ["-notes-3712", "-12"] {
        let name = name_of(&stem, tail);
        assert!(fits_a_name(&name) && name.ends_with(tail), "{name}");
    }
    assert_eq!(name_of("steady", "-notes-7"), "steady-notes-7");
}

/// The one event that `of` picks among those of the drive.
fn the_one<T>(world: &World, of: impl Fn(Event) -> Option<T>) -> T {
    let mut found: Vec<T> = world.drive.events().into_iter().filter_map(of).collect();
    assert_eq!(found.len(), 1, "the events of its kind");
    found.remove(0)
}

/// An end with nothing to land says so itself, also where no head was read;
/// and a launch that gives an intent's name alone names no document of it.
#[test]
fn an_end_with_nothing_to_land_says_so() {
    let world = World::new();
    let of = EndOf::Nothing {
        words: "nothing is left to land".into(),
        head: None,
    };
    let read = reads_back(&world, &at_work(&world), |next| {
        next.phase = Phase::Over {
            over: Over::Done,
            kept: None,
        };
        next.ends.push(EndHeld {
            of: of.clone(),
            read_at: world.host.now(),
            delivery_recorded: false,
            answer: None,
            claim: None,
        });
    });
    assert_eq!(read.ends[0].of, of);
    let ended = the_one(&world, |event| match event {
        Event::V10PlaceEnded(of) => Some(of),
        _ => None,
    });
    assert!(*ended.had_nothing_to_land && !*ended.is_branch_kept);
    let launched = the_one(&world, |event| match event {
        Event::V10PlaceLaunched(of) => Some(of),
        _ => None,
    });
    let intent = launched.intent.as_ref().expect("the intent");
    assert_eq!(intent.digest.0, None);
}

/// A failure of the place is an event of its own, and begins no act.
#[test]
fn a_failure_of_a_place_is_no_act() {
    let world = World::new();
    let words = "the hook of the place failed".to_string();
    let read = reads_back(&world, &at_work(&world), |next| {
        next.failures.push(words.clone());
    });
    assert_eq!(read.failures, [words]);
    let closes = world.drive.events().into_iter().any(|event| {
        matches!(event, Event::ActStarted(of) if matches!(of.kind, v10::ActKind::CloseAgent))
    });
    assert!(!closes, "an act that closes an agent");
}

/// What keeps a finished place stands in words, beside the file that holds it
/// whole.
#[test]
fn a_kept_place_says_what_keeps_it() {
    let world = World::new();
    let mut before = at_work(&world);
    before.stages[0].state = StageState::Stopped;
    before.phase = Phase::Over {
        over: Over::Dropped,
        kept: None,
    };
    before.ends = vec![EndHeld {
        of: EndOf::Over {
            over: Over::Dropped,
            words: None,
            head: None,
        },
        read_at: world.host.now(),
        delivery_recorded: false,
        answer: None,
        claim: None,
    }];
    let kept = Kept::Holds {
        holds: Holds {
            uncommitted: vec!["notes.md".into(), "src/lib.rs".into()],
            untracked: vec![],
            lock: None,
        },
    };
    let read = reads_back(&world, &before, |next| {
        next.phase = Phase::Over {
            over: Over::Dropped,
            kept: Some(kept.clone()),
        };
    });
    let Phase::Over { kept: read, .. } = read.phase else {
        panic!("{:?}", read.phase);
    };
    assert_eq!(read, Some(kept));
    let said = the_one(&world, |event| match event {
        Event::ActEnded(of) if of.result_file.is_some() => Some(of),
        _ => None,
    });
    let said = said.external_message.0.expect("the words").text;
    assert!(said.contains("not committed"), "{said:?}");
}

/// A stage past its limit names the limit, and a base place's fix waits for
/// the places on its branch and for no other work.
#[test]
fn a_limit_and_a_wait_for_the_places_on_a_branch_are_named() {
    let world = World::new();
    let read = reads_back(&world, &at_work(&world), |next| {
        let start = next.stages[0].start.as_mut();
        start.expect("the start").past_limit = true;
        next.take.fix_waits = true;
    });
    assert!(read.take.fix_waits);
    let limit = the_one(&world, |event| match event {
        Event::StageLimitPassed(of) => Some(*of.limit_seconds),
        _ => None,
    });
    assert_eq!(u64::try_from(limit), Ok(crate::QUIET_LIMIT));
    let on = the_one(&world, |event| match event {
        Event::WaitBegan(of) => Some(of.waiting_on),
        _ => None,
    });
    assert!(matches!(on, v10::WaitOn::PlacesOnBranch), "{on:?}");
}
