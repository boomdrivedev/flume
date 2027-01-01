//! The facts of a place that an event of version 10 once had no form for:
//! each is written, and reads back from the events alone.

use crate::telemetry::tests::{held, start, World, REPOSITORY};
use flume_fakes::not_begun;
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
/// in the claims of the round.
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
            began: since,
            since,
            waiting: claims.clone(),
            unread: None,
            taken: None,
            ended: None,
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
}

/// A wait on a person's round says the entry of Boom's log that it began at,
/// and no time, and why flume waits where the stage's agent was cut off. The
/// time of its start reads back from the stage's own.
#[test]
fn a_round_begins_at_an_entry_of_booms_log() {
    for was_cut_off in [false, true] {
        let world = World::new();
        let mut before = at_work(&world);
        let start = before.stages[0].start.as_mut().expect("the start");
        start.boom = Some(BoomEntry::Read { entry: 40 });
        let began = match was_cut_off {
            true => crate::round::CUT_OFF,
            false => start.started_at,
        };
        // The start's event has the time at which the store takes it.
        let id = &before.place.id;
        world.store.put(id, before.clone());
        world.host.advance(60);
        let since = world.host.now();
        let turned = world.engine().turned(id, |next| {
            next.stages[0].round = Some(RoundHeld {
                began,
                since,
                ..RoundHeld::default()
            });
        });
        turned.expect("each fact has its event");
        world.store.restart();
        let read = world.store.held(id).expect("the place after a restart");
        let round = read.stages[0].round.as_ref().expect("the round");
        assert_eq!((round.began, round.since), (began, since));
        let (entry, why) = the_one(&world, |event| match event {
            Event::WaitStarted(of) => Some((of.review_start_boom_entry.0, of.reason.is_some())),
            _ => None,
        });
        assert_eq!((entry, why), (Some(40), was_cut_off));
    }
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
        not_begun(&mut start);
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
        let missing = the_one(&world, |event| match event {
            Event::StageStartRefused(of) => Some(*of.is_setting_missing),
            _ => None,
        });
        assert_eq!(missing, of_a_setting);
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
            sent: None,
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

/// A launch whose name, base or recipient no event could hold is refused
/// with words, before anything is made.
#[test]
fn a_launch_of_a_name_that_no_form_holds_is_refused() {
    let world = World::new();
    let named = launch(&"n".repeat(201));
    // One character more than the address of its agent holds.
    let unaddressed = launch(&"n".repeat(181));
    let mut asked = launch("one");
    asked.recipients = vec!["ops\nplanner".into()];
    let mut based = launch("one");
    based.base = "b".repeat(301);
    for (launch, what) in [
        (named, "the launch's name has"),
        (unaddressed, "the launch's name has"),
        (asked, "--recipient has"),
        (based, "the launch's base has"),
    ] {
        let answer = world.engine().launch(&launch);
        let reason = answer.refusal().unwrap_or_else(|| panic!("{answer:?}"));
        assert!(reason.contains(what), "{reason}");
        assert_eq!(world.store.places(), vec![]);
    }
    world.launch(&"n".repeat(180));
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
        matches!(event, Event::ExternalCallStarted(of) if matches!(of.call_type, v10::CallType::CloseAgent))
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
        Event::ExternalCallFinished(of) if of.result_file.is_some() => Some(of),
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
        Event::StageTimeLimitPassed(of) => Some(*of.limit_seconds),
        _ => None,
    });
    assert_eq!(u64::try_from(limit), Ok(crate::QUIET_LIMIT));
    let on = the_one(&world, |event| match event {
        Event::WaitStarted(of) => Some(of.waiting_on),
        _ => None,
    });
    assert!(matches!(on, v10::WaitOn::PlacesOnBranch), "{on:?}");
}

/// A stage read stuck names a file of its agent's last words, and holds none
/// of them.
#[test]
fn a_stuck_stage_names_the_file_of_its_last_words() {
    let world = World::new();
    let words = "I wait for the tests".to_string();
    let quiet = world.host.now();
    let read = reads_back(&world, &at_work(&world), |next| {
        let stage = &mut next.stages[0];
        stage.state = StageState::Stuck;
        stage.start.as_mut().expect("the start").first_quiet = Some(quiet);
        stage.end = Some(StageEnd {
            last_words: Some(words.clone()),
            ..StageEnd::default()
        });
    });
    let end = read.stages[0].end.as_ref().expect("the end");
    assert_eq!(end.last_words.as_ref(), Some(&words));
    let stuck = the_one(&world, |event| match event {
        Event::StageStuck(_) => Some(event.args().to_string()),
        _ => None,
    });
    assert!(!stuck.contains(&words), "{stuck}");
}

/// A start in a place with no branch, and what its stage counts from, name no
/// head, and never the base's revision.
#[test]
fn a_head_that_was_not_read_is_named_by_no_event() {
    let world = World::new();
    let now = world.host.now();
    let counts = Counted {
        start: 1,
        at: now,
        head: Revision::unread(),
        made_from: 0,
        boom: None,
    };
    let read = reads_back(&world, &held(), |next| {
        next.current = Some(0);
        let stage = &mut next.stages[0];
        let mut start = start(2, now);
        not_begun(&mut start);
        start.stream = Some(DEFAULT_STREAM.into());
        start.session = Some(SessionHeld {
            name: None,
            from: SessionFrom::Own,
        });
        start.start_head = Revision::unread();
        start.last_head = Revision::unread();
        start.counts = Some(counts.clone());
        stage.counts = Some(counts.clone());
        stage.state = StageState::Starting;
        stage.since = Some(now);
        stage.starts = 2;
        stage.start = Some(start);
    });
    let start = read.stages[0].start.as_ref().expect("the start");
    assert_eq!(start.counts, Some(counts));
    assert_eq!(
        read.place.counts_from(&start.start_head),
        &read.place.base_revision
    );
    let started = the_one(&world, |event| match event {
        Event::V10StageStarted(of) => Some(of),
        _ => None,
    });
    let counted = started.deliverable_baseline.0.expect("what it counts from");
    assert_eq!((started.branch_head.0, counted.branch_head.0), (None, None));
}

/// The outcome of each end of a submission or of a take, as its event says
/// it.
fn outcomes(world: &World) -> Vec<String> {
    let of = |event: Event| match event {
        Event::SubmissionEnded(_) | Event::BaseMergeEnded(_) => {
            event.args()["outcome"].as_str().map(str::to_string)
        }
        _ => None,
    };
    world.drive.events().into_iter().filter_map(of).collect()
}

/// The acts of the kind `kind` that began.
fn begun(world: &World, kind: &str) -> usize {
    let events = world.drive.events();
    let of = |event: &&Event| {
        matches!(event, Event::ExternalCallStarted(_)) && event.args()["call_type"] == kind
    };
    events.iter().filter(of).count()
}

/// A submission that a later one replaced, and that the merge queue holds no
/// record of, is not told as withdrawn.
#[test]
fn a_replaced_submission_with_no_record_is_not_withdrawn() {
    let world = World::new();
    let mut before = held();
    before.submission.submits = 1;
    before.submission.id = Some("5".into());
    let id = before.place.id.clone();
    world.store.put(&id, before);
    let engine = world.engine();
    let earlier = EarlierSubmission {
        submit: 1,
        id: "5".into(),
        replaced: true,
        verdict: None,
        sent: None,
    };
    let submits = engine.turned(&id, |next| {
        next.submission.submitting = true;
        next.submission.id = None;
        next.submission.before = Some("5".into());
        next.submission.earlier = vec![EarlierSubmission {
            replaced: false,
            ..earlier.clone()
        }];
    });
    submits.expect("the submit after it");
    let made = engine.turned(&id, |next| {
        next.submission.submitting = false;
        next.submission.submits = 2;
        next.submission.id = Some("6".into());
        next.submission.earlier = vec![earlier.clone()];
    });
    made.expect("its answer");
    let gone = engine.turned(&id, |next| {
        next.submission.earlier.clear();
        next.asks.push(CallerAsk::NoRecord(1));
    });
    gone.expect("the end of the first");
    assert_eq!(outcomes(&world), ["no_record"]);
}

/// A submit that the merge queue refused is in no queue: it ends as refused,
/// which alone counts it.
#[test]
fn a_refused_submit_is_not_queued() {
    let world = World::new();
    let before = held();
    let id = before.place.id.clone();
    world.store.put(&id, before);
    let engine = world.engine();
    let asked = engine.turned(&id, |next| next.submission.submitting = true);
    asked.expect("the submit");
    let reason = "the queue is closed".to_string();
    let refused = engine.turned(&id, |next| {
        let ours = &mut next.submission;
        ours.submitting = false;
        ours.submits = 1;
        ours.verdict = Some(Verdict::Refused {
            reason: reason.clone(),
        });
        ours.waiting = Some(format!("the merge queue refused the submission: {reason}"));
    });
    refused.expect("its refusal");
    world.store.restart();
    let read = world.store.held(&id).expect("the place").submission;
    assert_eq!((read.submits, read.due, read.cut_off), (1, false, false));
    assert_eq!(outcomes(&world), ["refused"]);
    let queued = |event: &Event| matches!(event, Event::SubmissionQueued(_));
    assert!(!world.drive.events().iter().any(queued));
}

/// A take that flume found in the merge queue begins no act; one that landed
/// names the head that was read; and one whose entry is gone has no record.
#[test]
fn a_found_take_is_no_act_and_ends_with_its_head() {
    let world = World::new();
    let now = world.host.now();
    let found = |take: u32, entry: &str| TakeHeld {
        takes: take,
        id: Some(entry.into()),
        asked: Some(now),
        ..TakeHeld::default()
    };
    let id = held().place.id;
    let landed = reads_back(&world, &held(), |next| {
        next.take = TakeHeld {
            verdict: Some(Verdict::Landed {
                commit: flume_fakes::commit(7),
                place_removed: false,
                branch_removed: false,
            }),
            head: Some(flume_fakes::commit(8)),
            ..found(1, "9")
        };
    });
    assert_eq!(landed.take.head, Some(flume_fakes::commit(8)));
    let engine = world.engine();
    let next = engine.turned(&id, |next| next.take = found(2, "10"));
    next.expect("the next take");
    let gone = Verdict::Refused {
        reason: crate::machine::asks::merges::GONE.into(),
    };
    let ended = engine.turned(&id, |next| next.take.verdict = Some(gone.clone()));
    ended.expect("its end");
    world.store.restart();
    let read = world.store.held(&id).expect("the place");
    assert_eq!(read.take.verdict, Some(gone));
    assert_eq!(outcomes(&world), ["landed", "no_record"]);
    assert_eq!(begun(&world, "merge_base_branch"), 0);
}

/// A retry and a finish name who asked for them, as a stop does.
#[test]
fn a_finish_names_who_asked() {
    let world = World::new();
    reads_back(&world, &at_work(&world), |next| {
        next.asks.push(CallerAsk::Finish {
            stage: Some(0),
            words: None,
            by: Some("ops".into()),
            forced: false,
            close: None,
            head: None,
        });
        next.asks.push(CallerAsk::Retry {
            stage: None,
            words: None,
            by: Some("ops".into()),
            forced: false,
        });
    });
    let asked: Vec<_> = world
        .drive
        .events()
        .iter()
        .filter(|event| matches!(event, Event::FinishRequested(_) | Event::RetryRequested(_)))
        .map(|event| event.args()["requested_by"].clone())
        .collect();
    assert_eq!(asked, ["ops", "ops"]);
}

/// A limit met again while a guessed pause stands, with no time given, keeps
/// that the time is flume's guess.
#[test]
fn a_guess_that_stands_stays_a_guess() {
    let world = World::new();
    let account = AccountHeld {
        pool: "work".into(),
        name: "seat-1".into(),
        from: AccountFrom::Strategy,
        pool_from: None,
    };
    let engine = world.engine();
    let began = world.host.now();
    engine.record_spent(&account, None, "the limit was met", began);
    world.host.advance(60);
    engine.record_spent(&account, None, "the limit was met", world.host.now());
    let sources: Vec<_> = world
        .drives
        .host()
        .records()
        .iter()
        .filter(|event| event.name() == "v1.AccountSpent")
        .map(|event| event.args()["reset_source"].clone())
        .collect();
    assert_eq!(sources, ["guess", "guess"]);
}

/// The end of a place whose work landed or was dropped says that flume keeps
/// its branch, where the branch holds what its base lacks.
#[test]
fn an_end_with_no_words_says_whether_the_branch_is_kept() {
    for (commits, landed) in [(true, true), (true, false), (false, false)] {
        let world = World::new();
        let id = world.launch("one");
        let head = match commits {
            true => Some(world.git.commit(REPOSITORY, "fix/one", &["notes.md"])),
            false => None,
        };
        let over = match landed {
            true => Over::Landed {
                commit: flume_fakes::commit(7),
            },
            false => Over::Dropped,
        };
        assert!(world.engine().over(&id, over));
        let ended = the_one(&world, |event| match event {
            Event::V10PlaceEnded(of) => Some(of),
            _ => None,
        });
        assert_eq!(
            (ended.branch_head.0.clone(), *ended.is_branch_kept),
            (head.map(|head| head.0), commits)
        );
    }
}

/// A stage of a place whose branch cannot be read ends with no head, and
/// nothing says that its branch moved.
#[test]
fn an_end_whose_head_was_not_read_names_none() {
    use crate::machine::asks::runs::StageEnded;
    use crate::machine::decide::{Decides, Step};
    let world = World::new();
    let identity = start(1, 0).identity;
    let read = reads_back(&world, &at_work(&world), |next| {
        let ended = StageEnded {
            identity,
            state: StageState::Delivered,
            head: Revision::unread(),
            report: None,
            last_words: None,
            words: None,
            lines: vec![],
            round: None,
        };
        let step = ended.decide(next, world.host.now());
        assert!(matches!(step, Step::Write(true)));
    });
    let end = read.stages[0].end.as_ref().expect("the end");
    assert_eq!(end.head, None);
    let ended = the_one(&world, |event| match event {
        Event::V10StageEnded(of) => Some(of),
        _ => None,
    });
    assert_eq!(ended.branch_head.0, None);
    let events = world.drive.events();
    assert!(!events
        .iter()
        .any(|event| matches!(event, Event::BranchHeadMoved(_))));
}

/// The one `StageEnded` of a place whose stage ended well as `state`, `said`
/// its agent's last words, and that stage read from the events after a
/// restart.
fn ended_well(
    world: &World,
    state: StageState,
    said: Option<&str>,
) -> (flume_events::v10::StageEnded, StageHeld) {
    let held = at_work(world);
    let id = &held.place.id;
    let identity = start(1, 0).identity;
    world.store.put(id, held.clone());
    if let Some(said) = said {
        world.agent.set_last_words(&identity, said);
    }
    let head = flume_fakes::commit(7);
    assert!(world.engine().ended(id, &identity, state, head, None));
    world.store.restart();
    let read = world.store.held(id).expect("the place");
    let ended = the_one(world, |event| match event {
        Event::V10StageEnded(of) => Some(of),
        _ => None,
    });
    (ended, read.stages[0].clone())
}

/// A stage that ended well closes with its agent's last words, a repetition
/// among them. The place's state, which its recipients and status read,
/// holds none of them.
#[test]
fn a_good_end_closes_with_the_agents_last_words() {
    let said = "1 sentence is left: it names no place";
    for state in [
        StageState::Delivered,
        StageState::Finished,
        StageState::Repeating,
    ] {
        let world = World::new();
        let (ended, stage) = ended_well(&world, state, Some(said));
        let closing = ended.closing_message.as_ref().expect("the last words");
        assert_eq!(closing.text.to_string(), said, "{state:?}");
        assert_eq!(closing.full_text_file.0, None, "{state:?}");
        let end = stage.end.unwrap_or_default();
        assert_eq!((end.words, end.last_words), (None, None), "{state:?}");
    }
}

/// An agent that said nothing, or whose last words its profile reads from
/// its terminal, leaves the closing message of a good end empty.
#[test]
fn a_good_end_with_no_last_words_leaves_them_empty() {
    for said in [None, Some(" \n")] {
        let world = World::new();
        let (ended, _) = ended_well(&world, StageState::Delivered, said);
        assert!(ended.closing_message.is_none(), "{said:?}");
    }
    let world = World::new();
    world.agent.reads_from_its_terminal(&[Part::LastWords]);
    let (ended, _) = ended_well(&world, StageState::Delivered, Some("of the record"));
    assert!(ended.closing_message.is_none());
}

/// Last words over the most that an event holds are cut, say so, and name
/// the file of the whole.
#[test]
fn a_good_ends_long_last_words_are_cut_and_say_so() {
    let world = World::new();
    let said = "é".repeat(8001);
    let (ended, _) = ended_well(&world, StageState::Delivered, Some(&said));
    let closing = ended.closing_message.as_ref().expect("the last words");
    assert!(closing.text.chars().count() <= 8000);
    assert!(closing.text.ends_with(" characters left out]"));
    assert!(closing.full_text_file.is_some());
}

/// What a settle reads of a place with no branch is no head, and never its
/// base's revision.
#[test]
fn a_place_with_no_branch_reads_no_head() {
    let world = World::new();
    let id = world.launch("one");
    let engine = world.engine();
    let mut held = world.store.held(&id).expect("the place");
    held.place.branch = String::new();
    let Ok(bound) = engine.bound(&held.place) else {
        panic!("no seams");
    };
    assert!(engine.facts(&held, &bound, Some(0)).head.is_unread());
}

/// A stuck, lost or never-begun end whose head cannot be read names none,
/// and never the head that its start began from.
#[test]
fn a_run_that_ends_with_its_head_unread_names_no_head() {
    let world = World::new();
    let mut held = at_work(&world);
    held.place.branch = "a/branch-that-is-not-read".into();
    let start = held.stages[0].start.clone().expect("the start");
    assert!(!start.start_head.is_unread());
    let end = world.engine().read_out(&held, &start, true);
    assert_eq!((end.head, end.commit_count), (None, 0));
}

/// Words of a merge queue that begin as the random line of a hidden text does
/// stand whole, and a hidden text has no such line.
#[test]
fn a_failure_whose_words_begin_with_random_reads_back() {
    use crate::machine::materials::{hidden, shown};
    let world = World::new();
    let mut before = held();
    before.submission.submits = 1;
    before.submission.id = Some("5".into());
    let reason = "random test failed\nat /home/someone/work/test.rs:7".to_string();
    let verdict = Verdict::Refused { reason };
    let read = reads_back(&world, &before, |next| {
        next.submission.verdict = Some(verdict.clone());
    });
    assert_eq!(read.submission.verdict, Some(verdict));
    let text = hidden("a secret", &"0a".repeat(32));
    assert_eq!(shown(text), "a secret");
}

/// A start whose settings held a key that flume sets itself passed the rest
/// to its program, which refused none.
#[test]
fn a_key_left_out_of_a_programs_settings_is_no_refusal() {
    let world = World::new();
    let now = world.host.now();
    reads_back(&world, &held(), |next| {
        next.current = Some(0);
        let mut start = start(1, now);
        not_begun(&mut start);
        start.own = Some(OwnHeld {
            files: vec![OwnFile {
                layer: Layer::Host,
                written: "a.json".into(),
                read: "/a.json".into(),
                left_out: vec!["hooks".into()],
            }],
            passed: Some("--settings".into()),
        });
        start.stream = Some(DEFAULT_STREAM.into());
        start.session = Some(SessionHeld {
            name: None,
            from: SessionFrom::Own,
        });
        let counts = Counted {
            start: 1,
            at: now,
            head: flume_fakes::commit(1),
            made_from: 0,
            boom: None,
        };
        start.counts = Some(counts.clone());
        let stage = &mut next.stages[0];
        stage.counts = Some(counts);
        stage.state = StageState::Starting;
        stage.since = Some(now);
        stage.starts = 1;
        stage.start = Some(start);
    });
    let said = the_one(&world, |event| match event {
        Event::V10StageStarted(of) => Some(of),
        _ => None,
    });
    let said = serde_json::to_value(&said.program_settings_status).expect("a word");
    assert_eq!(said, "passed");
}

/// The end of a place that does not read here says that its branch is kept
/// where it has one, as a standing role has none.
#[test]
fn an_unread_places_end_keeps_a_branch_only_where_it_has_one() {
    for branch in ["fix/one", ""] {
        let world = World::new();
        let mut held = held();
        held.place.branch = branch.into();
        let id = held.place.id.clone();
        world.store.put(&id, held);
        let open = world.engine().places_of_drive(LOCAL_DRIVE);
        let place = open.expect("the places").remove(0);
        let host = world.drives.host();
        host.unreadable_place(&place, Some("an event of a later flume"));
        let dropped = world.engine().drop_place(&id, true);
        assert_eq!(dropped.refusal(), None, "{dropped:?}");
        let ended = the_one(&world, |event| match event {
            Event::V10PlaceEnded(of) => Some(of),
            _ => None,
        });
        assert_eq!(*ended.is_branch_kept, !branch.is_empty());
        let reason = ended.reason.as_ref().expect("why it ended");
        assert_eq!(reason.text.contains("branch"), !branch.is_empty());
    }
}

/// A place whose submission the merge queue has.
fn submitted(world: &World) -> HeldState {
    let mut held = at_work(world);
    held.submission.submits = 1;
    held.submission.id = Some("5".into());
    held
}

/// What the write of `verdict` makes of the place, with the entries `with`
/// that the merge queue named.
fn ends_as(next: &mut HeldState, verdict: Verdict, with: Vec<Contester>, now: Seconds) {
    use crate::machine::asks::merges::VerdictGiven;
    use crate::machine::decide::{Decides, Step};
    let conflict = matches!(verdict, Verdict::Conflict { .. });
    let given = VerdictGiven {
        verdict,
        onto: conflict.then(|| flume_fakes::commit(3)),
        with,
        limit: 2,
        places: crate::fixes::FixPlaces {
            before: String::new(),
        },
        kept: None,
    };
    assert!(matches!(given.decide(next, now), Step::Write(_)));
}

/// A conflict that the merge queue named an entry in, of a place that is no
/// base place, names it in the submission's end.
#[test]
fn a_conflicts_entries_are_named_for_any_place() {
    let world = World::new();
    reads_back(&world, &submitted(&world), |next| {
        let verdict = Verdict::Conflict {
            files: vec!["README.md".into()],
            words: "they conflict".into(),
        };
        let with = vec![Contester {
            id: "4".into(),
            from: "fix/two".into(),
        }];
        ends_as(next, verdict, with, world.host.now());
    });
    let ended = the_one(&world, |event| match event {
        Event::SubmissionEnded(of) => Some(of),
        _ => None,
    });
    let named = ended
        .conflicting_submissions
        .iter()
        .map(|of| of.id.to_string());
    assert_eq!(named.collect::<Vec<_>>(), ["4"]);
}

/// The caller's wait says whom it waits on: a role that the question names,
/// a person otherwise, and the stop after one, which never stalls. Each
/// reads back, and ends as the stage starts again.
#[test]
fn a_callers_wait_names_a_role_a_person_or_the_stop() {
    let asks = |addressee: Option<&str>| {
        let end = StageEnd {
            words: Some("which one?".into()),
            needs: Some(StopKind::NeedsAnswer),
            addressee: addressee.map(str::to_string),
            ..StageEnd::default()
        };
        (StageState::EndedShort, Some(end))
    };
    for (on, (state, end)) in [
        ("answering_agent", asks(Some("ops"))),
        ("person", asks(None)),
        ("restart_after_stop", (StageState::Stopped, None)),
    ] {
        let world = World::new();
        let id = held().place.id;
        let read = reads_back(&world, &at_work(&world), |next| {
            next.current = Some(0);
            next.stages[0].state = state;
            next.stages[0].end = end;
        });
        assert!(read.waiting.is_some(), "{on}");
        let began = the_one(&world, |event| match event {
            Event::WaitStarted(of) => Some(of),
            _ => None,
        });
        assert_eq!(serde_json::to_value(&began.waiting_on).expect("a word"), on);
        assert_eq!(began.question_id.is_none(), on == "restart_after_stop");

        world.host.advance(3600);
        let engine = world.engine();
        let now = world.host.now();
        let late = engine.turned(&id, |next| {
            crate::held::read_stall(next, now, Some(0), &|_| None);
        });
        // The look makes a stall of a wait alone that can have one.
        let none = (on == "restart_after_stop").then_some("the change changes nothing");
        assert_eq!(late.err().as_deref(), none, "{on}");
        let events = world.drive.events();
        let stalled = |event: &Event| matches!(event, Event::WaitOverdue(_));
        assert_eq!(
            events.iter().any(stalled),
            on != "restart_after_stop",
            "{on}"
        );

        let over = engine.turned(&id, |next| {
            next.phase = Phase::Over {
                over: Over::Dropped,
                kept: None,
            }
        });
        over.expect("its drop");
        world.store.restart();
        let read = world.store.held(&id).expect("the place");
        assert_eq!(read.waiting, None, "{on}");
        let events = world.drive.events();
        let ended = |event: &Event| matches!(event, Event::WaitEnded(_));
        assert!(events.iter().any(ended), "{on}");
    }
}

/// Work that a stage finds after an earlier submission failed was sent back
/// by the stage, and found work past the bound of its kind goes back to no
/// stage, whose words the stage of the fix round keeps all the same.
#[test]
fn work_says_what_sent_it_back_and_only_where_it_went_back() {
    let backs = |world: &World| -> Vec<(serde_json::Value, serde_json::Value)> {
        let events = world.drive.events();
        let of = events.iter().map(Event::args);
        of.filter(|of| of.get("sent_back_by").is_some())
            .map(|of| (of["sent_back_by"].clone(), of["sent_back_count"].clone()))
            .collect()
    };
    let world = World::new();
    let before = submitted(&world);
    let id = before.place.id.clone();
    reads_back(&world, &before, |next| {
        let words = "a check failed".to_string();
        ends_as(next, Verdict::Failed { words }, vec![], world.host.now());
    });
    let engine = world.engine();
    let found = engine.turned(&id, |next| {
        next.submission.send_backs = 2;
        next.submission.waiting = None;
        next.submission.due = false;
        next.current = Some(0);
        let stage = &mut next.stages[0];
        stage.sent_back = Some("a case is left out".into());
        stage.untaken = None;
        stage.state = StageState::NotReached;
        stage.counts = None;
        stage.room = None;
        stage.made_from = None;
    });
    found.expect("the found work");
    let said = [("submission", 1), ("later_stage", 2)];
    let said = said.map(|(by, count)| (by.into(), count.into()));
    assert_eq!(backs(&world), said);

    let world = World::new();
    let mut before = held();
    let mut check = crate::telemetry::tests::code_stage();
    check.name = "check".into();
    check.send_back_to = Some("code".into());
    check.send_back_limit = Some(0);
    before.place.kind.stages.push(check);
    let mut last = at_work(&world).stages.remove(0);
    last.name = "check".into();
    if let Some(start) = &mut last.start {
        start.identity.stage = "check".into();
    }
    before.stages.push(last);
    before.current = Some(1);
    let id = before.place.id.clone();
    world.store.put(&id, before);
    let short = world.engine().turned(&id, |next| {
        let stage = &mut next.stages[1];
        stage.state = StageState::EndedShort;
        stage.end = Some(StageEnd {
            words: Some("a case is left out".into()),
            needs: Some(StopKind::FoundWork),
            ..StageEnd::default()
        });
    });
    short.expect("the found work");
    assert!(world.engine().found_work(&id, None));
    world.store.restart();
    let read = world.store.held(&id).expect("the place");
    assert!(read.submission.waiting.is_some());
    let kept = read.stages[0].sent_back.as_deref();
    assert_eq!(kept, Some("a case is left out"));
    assert_eq!(backs(&world), []);

    // Its caller lands it all the same, and the merge queue fails it.
    let mut again = read;
    again.waiting = None;
    again.submission.waiting = None;
    again.submission.waiting_since = None;
    again.submission.submits = 1;
    again.submission.id = Some("5".into());
    let read = reads_back(&world, &again, |next| {
        let words = "a check failed".to_string();
        ends_as(next, Verdict::Failed { words }, vec![], world.host.now());
    });
    let why = read.submission.waiting.as_deref().expect("the wait");
    assert!(why.contains("a check failed"), "{why}");
    let kept = read.stages[0].sent_back.as_deref();
    assert_eq!(kept, Some("a check failed"));
    assert_eq!(backs(&world), []);
}
