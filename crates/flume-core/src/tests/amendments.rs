//! The amendments of a place: kept whole in their order, received by the
//! runs whose agents have them, and refused where no event may hold them.

use super::*;
use crate::telemetry::tests::{start, World, REPOSITORY};

const TOKEN: &str = "ghp_0123456789abcdefghijABCDEFGHIJ012345";

/// The amendment of the id that `digit` makes, following the one of
/// `follows`.
fn amendment(digit: char, follows: Option<char>) -> Amendment {
    let id = |digit: char| digit.to_string().repeat(32);
    Amendment {
        id: id(digit),
        follows: follows.map(id),
        made_by: None,
        claims: vec![AmendedClaim {
            claim: "a-lock-is-one-files@5ae0c91b7d24".into(),
            replaces: "a-lock-is-one-files@4f0d6b7c8a91".into(),
        }],
        words: format!("Lock the file, and not its folder. {digit}"),
        change: "Take the lock on the file.".into(),
    }
}

/// A world with a live place whose stage `code` works in its first run.
fn at_work() -> (World, PlaceId) {
    let world = World::new();
    world.drive.speak(VERSIONS);
    let mut held = crate::telemetry::tests::held();
    held.place.repository = REPOSITORY.into();
    held.stages[0].state = StageState::Begun;
    held.stages[0].starts = 1;
    held.stages[0].start = Some(start(1, 1_000_000));
    let id = held.place.id.clone();
    world.store.put(&id, held);
    // A caller keeps watch, so that no amendment settles the place itself.
    let watched = Watched {
        began: world.host.now(),
        bound: 60 * 60,
        by: None,
        ended: None,
        own: true,
    };
    let watch = HostDocument::Watch(watched);
    world.store.write_host(&HostKey::Watch, None, Some(&watch));
    (world, id)
}

fn ids(held: &HeldState) -> Vec<String> {
    let ids = held.amendments.iter().map(|of| of.amendment.id.clone());
    ids.collect()
}

#[test]
fn an_amendment_and_its_receipts_fold() {
    // Each amendment stands whole and in order, with whether the work was in
    // the merge queue as it was kept, and one receipt for each run whose
    // agent has it.
    let (world, id) = at_work();
    let (first, second) = (amendment('a', None), amendment('b', Some('a')));
    let engine = world.engine();
    let kept = engine.amend(&id, &first).expect("an answer");
    assert_eq!(kept.answer, AmendmentAnswer::Kept { queued: false });
    let received = |ids: &[String], by| {
        world.store.change(&id, |held| {
            crate::amendments::received(held, ("code", 1), ids, by, 1_000_000)
        })
    };
    received(std::slice::from_ref(&first.id), AmendmentBy::Message);
    world
        .store
        .change(&id, |held| held.submission.submitting = true);
    let kept = engine.amend(&id, &second).expect("an answer");
    assert_eq!(kept.answer, AmendmentAnswer::Kept { queued: true });
    received(std::slice::from_ref(&second.id), AmendmentBy::Prompt);

    world.store.restart();
    let held = world.store.held(&id).expect("the place");
    let words: Vec<&Amendment> = held.amendments.iter().map(|of| &of.amendment).collect();
    assert_eq!(words, [&first, &second]);
    let queued: Vec<bool> = held.amendments.iter().map(|of| of.queued).collect();
    assert_eq!(queued, [false, true]);
    let by = held.amendments.iter().map(|of| {
        let receipts = of.receipts.iter();
        let read = receipts.map(|of| (of.stage.as_str(), of.start, of.by));
        read.collect::<Vec<_>>()
    });
    assert_eq!(
        by.collect::<Vec<_>>(),
        [
            [("code", 1, AmendmentBy::Message)],
            [("code", 1, AmendmentBy::Prompt)]
        ]
    );

    // The same receipt again changes nothing.
    let was = world.drive.events().len();
    received(std::slice::from_ref(&first.id), AmendmentBy::Prompt);
    assert_eq!(world.drive.events().len(), was);
    let events = world.drive.events();
    let of = |name: &str| events.iter().filter(|event| event.name() == name).count();
    assert_eq!(of("v10.AmendmentKept"), 2);
    assert_eq!(of("v10.AmendmentReceived"), 2);
}

#[test]
fn an_amendment_with_a_secret_is_refused_and_nothing_is_written() {
    // One that cannot be kept writes nothing, and neither its answer nor
    // flume's log holds what it was refused for.
    let (world, id) = at_work();
    let engine = world.engine();
    let secret = world.store.held(&id).expect("the place").stages[0]
        .start
        .as_ref()
        .expect("its start")
        .secret
        .0
        .clone();
    let path = "/etc/hosts";
    let beside = format!("{path} with {TOKEN}");
    let words = |text: &str| Amendment {
        words: format!("use {text} for it"),
        ..amendment('a', None)
    };
    let change = |text: &str| Amendment {
        change: format!("use {text} for it"),
        ..amendment('a', None)
    };
    let claimed = Amendment {
        claims: vec![AmendedClaim {
            claim: path.into(),
            replaces: "a-lock-is-one-files@4f0d6b7c8a91".into(),
        }],
        ..amendment('a', None)
    };
    let of_no_claim = Amendment {
        claims: vec![],
        ..amendment('a', None)
    };
    let was = world.drive.events().len();
    for (given, reason, value) in [
        (words(TOKEN), NotKept::SecretInWords, TOKEN),
        (words(&secret), NotKept::SecretInWords, &secret),
        (words(&beside), NotKept::SecretInWords, TOKEN),
        (change(TOKEN), NotKept::SecretInChange, TOKEN),
        (change(&secret), NotKept::SecretInChange, &secret),
        (change(&beside), NotKept::SecretInChange, TOKEN),
        (claimed, NotKept::Other, path),
        (of_no_claim, NotKept::Other, "Lock the file"),
        (amendment('b', Some('c')), NotKept::Follows, "Lock the file"),
    ] {
        let told = engine.amend(&id, &given).expect("an answer");
        assert_eq!(told.answer, AmendmentAnswer::NotKept { reason });
        let why = told.why.expect("the longer explanation");
        assert!(!why.contains(value), "{reason:?} repeats its value");
    }
    assert_eq!(world.drive.events().len(), was, "an event was written");
    let held = world.store.held(&id).expect("the place");
    assert_eq!(ids(&held), Vec::<String>::new());
    let log = world.host.logged.calls().join("\n");
    for value in [TOKEN, secret.as_str(), "Lock the file"] {
        assert!(!log.contains(value), "flume's log repeats a value");
    }
}

#[test]
fn an_amendments_words_keep_a_path_as_it_was_written() {
    // A path of the computer stands in the words and in what to change letter
    // by letter, one in the repository and one whose folder has a long name
    // with a number among them, and flume's log holds none.
    let (world, id) = at_work();
    let session = "/home/ann/.agent/projects/\
                   -Home-ann--local-share-flume-places-2274b896deda-fix--one/1.jsonl";
    let given = Amendment {
        words: format!("read /home/ann/notes.md,\n  then {REPOSITORY}/src\tand ~/a "),
        change: format!("compare it with {session} and file:///srv/a"),
        ..amendment('a', None)
    };
    let told = world.engine().amend(&id, &given).expect("an answer");
    assert_eq!(told.answer, AmendmentAnswer::Kept { queued: false });
    world.store.restart();
    let held = world.store.held(&id).expect("the place");
    let kept: Vec<&Amendment> = held.amendments.iter().map(|of| &of.amendment).collect();
    assert_eq!(kept, [&given]);
    let log = world.host.logged.calls().join("\n");
    for part in ["notes.md", "/srv/a", session] {
        assert!(!log.contains(part), "flume's log holds the words: {log}");
    }
}

#[test]
fn an_amendment_is_not_refused_for_what_only_looks_like_a_secret() {
    // The store of today's weir takes no such run, which is a fault and no
    // answer, so the same amendment is kept once the store takes it.
    let (world, id) = at_work();
    let given = Amendment {
        words: "the key is 3rd-Party-Logins2-And-TheRestOfThem99".into(),
        ..amendment('a', None)
    };
    match world.engine().amend(&id, &given) {
        Ok(told) => assert_eq!(told.answer, AmendmentAnswer::Kept { queued: false }),
        Err(Unanswered::Fault(why)) => assert!(!why.contains("3rd-Party"), "{why}"),
        Err(other) => panic!("{other:?}"),
    }
}

/// The kind of the states `states` of one region `main`, `path` giving
/// parameters where one is named, a command's where `command` is one.
fn of_states(states: &str, given: &[(&str, bool)]) -> flume_seams::Kind {
    use flume_seams::*;
    let stage = |command: bool| ChartStage {
        policy: Policy::Auto,
        command: command.then(|| StageCommand {
            program: CommandProgram::Named("deliver".into()),
            arguments: vec![],
        }),
        standing: None,
        context: None,
        agents: ChartAgents::Entries(vec![]),
        join: Join::All,
        deliverables: vec![],
        prompt: None,
        on_fail: None,
        send_back_limit: None,
    };
    let given = given.iter();
    Kind {
        name: "deliver".into(),
        version: 1,
        branch_prefix: "deliver".into(),
        starts_unready: false,
        lands: false,
        lands_as: None,
        agents: KindSettings::default(),
        stages: vec![],
        label: None,
        fix: None,
        fix_limit: None,
        statechart: Some(KindStatechart {
            title: "A delivery".into(),
            text: format!("[kinds.deliver.regions.main]\ninitial = \"put\"\n{states}"),
            stages: given
                .map(|(path, command)| (path.to_string(), stage(*command)))
                .collect(),
        }),
    }
}

/// launching's "A stage that gives no parameters".
#[test]
fn a_kind_runs_no_agent_where_no_state_of_its_own_is_an_agents_stage() {
    use super::runs_no_agent;
    let state =
        |name: &str, holds: &str| format!("[kinds.deliver.regions.main.states.{name}]\n{holds}\n");
    let put = state("put", "machine = \"command\"");
    let asked = state("put", "decision = { kind = \"ship\", answers = [\"yes\"] }");
    let command = [("main.put", true)];
    assert!(runs_no_agent(&of_states(&put, &command)), "a command alone");
    assert!(runs_no_agent(&of_states(&asked, &[])), "a decision alone");
    assert!(
        runs_no_agent(&of_states(&asked, &[("main.put", false)])),
        "a decision that gives parameters, which runs no template"
    );
    let mend = put.clone() + &state("mend", "machine = \"stage\"");
    assert!(
        !runs_no_agent(&of_states(&mend, &command)),
        "a stage that gives no parameters"
    );
    let within = put + &state("mend.regions.in.states.work", "machine = \"stage\"");
    assert!(
        !runs_no_agent(&of_states(&within, &command)),
        "such a stage in a state's own region"
    );
}
