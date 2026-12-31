//! The fakes' own behaviour: each answer settable, refusals and unknowns
//! among them, every call logged in order, and a clock that moves only
//! when told. Their contracts are the conformance suite's seam scenarios.

use flume_fakes::*;
use flume_seams::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn identity(stage: &str, start: u32) -> Identity {
    Identity {
        repository: "/r".into(),
        place: "fix--one".into(),
        stage: stage.into(),
        start,
        resume: 0,
    }
}

fn place_ref() -> PlaceRef {
    PlaceRef {
        repository: "/r".into(),
        location: "/r/places/fix--one".into(),
        branch: "fix/one".into(),
        base: "main".into(),
        drive: "local".into(),
    }
}

#[test]
fn the_clock_moves_only_when_advanced_or_slept_on() {
    let host = FakeHost::default();
    let at = host.now();
    assert_eq!(host.now(), at);
    host.advance(30);
    assert_eq!(host.now(), at + 30);
    host.sleep(60);
    assert_eq!(host.now(), at + 90);
    assert_eq!(host.log.calls(), vec!["sleep 60"]);
}

#[test]
fn the_fake_host_reboots() {
    // seam-fakes: the fake host reboots, giving no boot time before.
    let host = FakeHost::default();
    assert_eq!(host.booted_at(), None);
    let before = host.now();
    host.reboot();
    assert_eq!(host.booted_at(), Some(before + 1));
    assert_eq!(host.now(), before + 1, "the clock reads the boot");
}

#[test]
fn the_fake_hosts_user_signs_in_again() {
    // seam-fakes: the fake host's user signs out and in, giving no sign-in
    // before.
    let host = FakeHost::default();
    assert_eq!(host.signed_in_at(), None);
    let before = host.now();
    host.sign_in_again();
    assert_eq!(host.signed_in_at(), Some(before + 1));
    assert_eq!(host.booted_at(), None, "a sign-in is no boot");
}

#[test]
fn the_fake_host_records_when_it_stopped() {
    // seam-fakes: the fake host records each shutdown and each sign-out at its
    // time, and none where its power went.
    let host = FakeHost::default();
    let at = host.now();
    host.lose_power();
    assert!(!host.stopped_between(0, at + 10), "its power went");
    let stopped = host.now();
    host.reboot_after(840);
    assert_eq!(host.booted_at(), Some(stopped + 840));
    assert!(host.stopped_between(stopped, stopped), "its shutdown");
    assert!(!host.stopped_between(stopped + 1, stopped + 840));
    let signed_out = host.now();
    host.sign_in_again();
    assert!(host.stopped_between(signed_out, signed_out), "the sign-out");
}

#[test]
fn what_another_process_does_runs_once_at_the_next_sleep() {
    // seam-fakes: another process acting while a command sleeps.
    let host = Arc::new(FakeHost::default());
    let at = host.now();
    let seen = Arc::new(Mutex::new(Vec::new()));
    let (by, on) = (seen.clone(), host.clone());
    host.at_next_sleep(move || by.lock().unwrap().push(on.now()));
    host.advance(30);
    assert!(seen.lock().unwrap().is_empty(), "ran before a sleep");
    host.sleep(5);
    host.sleep(5);
    assert_eq!(*seen.lock().unwrap(), vec![at + 35]);
}

#[test]
fn the_host_names_its_commands_and_forgets_them_on_a_restart() {
    let host = FakeHost::default();
    let first = host.command();
    assert!(host.alive(&first));
    host.restart();
    assert!(!host.alive(&first));
    assert!(host.alive(&host.command()));
    assert_ne!(host.secret(), host.secret());
    host.write_file("/f");
    assert_eq!(host.write_time("/f"), Some(host.now()));
    assert_eq!(host.write_time("/g"), None);
}

#[test]
fn the_host_gives_its_machines_name() {
    // A take is read as this host's only where the names match.
    let host = FakeHost::default();
    assert_eq!(host.machine(), FAKE_MACHINE);
    host.set_machine("deneb");
    assert_eq!(host.machine(), "deneb");
}

#[test]
fn the_hosts_bound_is_set() {
    let host = FakeHost::default();
    assert_eq!(host.bound(), None);
    host.set_bound(Some(2));
    assert_eq!(host.bound(), Some(2));
    host.set_bound(None);
    assert_eq!(host.bound(), None);
}

#[test]
fn the_callers_recipient_is_set() {
    let host = FakeHost::default();
    assert_eq!(host.recipient(), None);
    host.set_recipient(Some("operator"));
    assert_eq!(host.recipient(), Some("operator".into()));
    assert_eq!(host.log.count("recipient"), 2);
}

#[test]
fn the_room_lock_is_exclusive() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;
    let host = Arc::new(FakeHost::default());
    let guard = host.room();
    assert!(host.room_taken());
    let entered = Arc::new(AtomicBool::new(false));
    let other = {
        let host = host.clone();
        let entered = entered.clone();
        std::thread::spawn(move || {
            let _guard = host.room();
            entered.store(true, Ordering::SeqCst);
        })
    };
    std::thread::sleep(Duration::from_millis(50));
    assert!(
        !entered.load(Ordering::SeqCst),
        "a second taker entered a held room"
    );
    drop(guard);
    other.join().expect("the second taker");
    assert!(entered.load(Ordering::SeqCst));
    assert!(!host.room_taken());
    assert_eq!(host.log.count("room"), 2);
}

#[test]
fn every_call_is_logged_in_order() {
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    let place = FakePlace::new(git.clone());
    let at = place_ref();
    place.make("/r", &base, &at.branch, &at.location);
    place.ready(&at, &base);
    place.read(&at);
    place.remove(&at);
    place.remove_branch("/r", &at.branch, "main", None);
    let calls: Vec<String> = place
        .log
        .calls()
        .iter()
        .map(|line| line.split(' ').next().unwrap().to_string())
        .collect();
    assert_eq!(
        calls,
        vec!["make", "ready", "read", "remove", "remove_branch"]
    );
}

#[test]
fn a_scripted_teardown_refusal_and_an_unreadable_place() {
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    let place = FakePlace::new(git.clone());
    let at = place_ref();
    place.make("/r", &base, &at.branch, &at.location);
    place.fail_teardown(&at.location, "pre-remove", "busy");
    assert_eq!(
        place.remove(&at),
        Removed::Refused {
            step: "pre-remove".into(),
            words: "busy".into()
        }
    );
    place.unreadable(&at.location, "no git");
    assert!(matches!(place.read(&at), PlaceRead::CouldNotRead { .. }));
}

#[test]
fn the_agents_answers_are_settable_unknowns_among_them() {
    let host = Arc::new(FakeHost::default());
    let terminal = Arc::new(FakeTerminal::new(host.clone()));
    let agent = FakeAgent::new(terminal.clone());
    let who = identity("code", 1);
    let folder = "/state/fix--one";
    assert_eq!(agent.received(folder, &who, "go"), Received::Unknown);
    terminal.open(
        &place_ref(),
        "/state/fix--one",
        &AgentCommand::default(),
        &who,
        &OpenIn::Own,
        None,
    );
    agent.set_own_work(&who, Reading::Unknown);
    agent.set_asking(&who, Reading::Yes);
    assert_eq!(agent.own_work(folder, &who), Reading::Unknown);
    assert_eq!(agent.asking(folder, &who), Reading::Yes);
    assert!(matches!(
        agent.received(folder, &who, "go"),
        Received::NotReceived { .. }
    ));
    terminal.send(&who, "go");
    assert!(matches!(
        agent.received(folder, &who, "go"),
        Received::Received { .. }
    ));
    agent.received_unknown(&who);
    assert_eq!(agent.received(folder, &who, "go"), Received::Unknown);
    agent.refuse_act(&who, "submit");
    assert_eq!(
        agent.guard(folder, &who),
        Guarded::Refused {
            acts: vec!["submit".into()]
        }
    );
    assert_eq!(agent.spent(folder, &who), Spent::No);
    let limit = Spent::Yes {
        until: Some(host.now() + 3600),
        words: "a usage limit this test writes".into(),
    };
    agent.set_spent(&who, limit.clone());
    assert_eq!(agent.spent(folder, &who), limit);
    assert_eq!(agent.started(folder, &who), Reading::Yes);
    assert_eq!(agent.started_without(folder, &who), None);
    let unsettled = Unsettled {
        missing: vec!["AGENT_HOME".into()],
        ..Unsettled::default()
    };
    agent.set_started_without(&who, unsettled.clone());
    assert_eq!(agent.started_without(folder, &who), Some(unsettled));
    assert_eq!(
        agent.started(folder, &who),
        Reading::No,
        "an agent begun without its settings says it started nothing"
    );
    assert_eq!(
        agent.log.of("started_without").len(),
        2,
        "each reading logged"
    );
    agent.no_send_back();
    agent.no_on_quiet();
    agent.no_guard();
    assert_eq!(agent.send_back(), Offered::NotOffered);
    assert_eq!(agent.on_quiet(), Offered::NotOffered);
    assert_eq!(agent.guard(folder, &who), Guarded::NotOffered);
    assert_eq!(
        agent.log.of("asking"),
        vec![format!("asking {who} in {folder}")]
    );
}

/// The seam-fakes spec's scenario "A channel scripted".
#[test]
fn the_fake_agent_scripts_its_channel() {
    let host = Arc::new(FakeHost::default());
    let agent = FakeAgent::new(Arc::new(FakeTerminal::new(host)));
    let who = identity("code", 1);
    let line = "flume: 1 waits for east/ops.";
    let post = || agent.post("/state/fix--one", &who, line);
    assert_eq!(
        post(),
        Posted::NotReached {
            why: NO_CHANNEL.into()
        }
    );
    assert_eq!(agent.posted(&who), Vec::<String>::new());
    agent.give_channel();
    assert_eq!(post(), Posted::Posted);
    assert_eq!(agent.posted(&who), vec![line.to_string()]);
    agent.channel_not_reached(&who, Some("its session is gone"));
    assert_eq!(
        post(),
        Posted::NotReached {
            why: "its session is gone".into()
        }
    );
    assert_eq!(agent.posted(&who), vec![line.to_string()]);
    assert_eq!(
        agent.log.of("post"),
        vec![format!("post {who} {line}"); 3],
        "each post logged"
    );
}

/// The seam-fakes spec's scenario "The fake as a new fake makes it".
#[test]
fn a_new_fake_agent_builds_its_default_parts() {
    let host = Arc::new(FakeHost::default());
    let agent = FakeAgent::new(Arc::new(FakeTerminal::new(host)));
    let parts = agent.parts();
    for part in [
        Part::Started,
        Part::Instructions,
        Part::Received,
        Part::Asking,
        Part::OwnWork,
        Part::LastWords,
        Part::SendBack,
        Part::Guard,
        Part::OnQuiet,
        Part::Windows,
        Part::Spent,
    ] {
        assert!(parts.builds(part), "a new fake degrades {}", part.name());
    }
    assert_eq!(
        parts.degraded(),
        vec![Part::Notice, Part::Mode, Part::Carry, Part::OwnSettings]
    );
    assert_eq!(agent.send_back(), Offered::Offered);
    assert_eq!(agent.on_quiet(), Offered::Offered);
    assert_eq!(agent.reports_windows(), Offered::Offered);
    assert_eq!(agent.mode_read_back(), Offered::NotOffered);
    agent.pass_no_instructions();
    assert!(!agent.parts().builds(Part::Instructions));
}

#[test]
fn the_agents_record_is_read_in_its_folder_alone() {
    let host = Arc::new(FakeHost::default());
    let terminal = Arc::new(FakeTerminal::new(host));
    let agent = FakeAgent::new(terminal.clone());
    let who = identity("code", 1);
    terminal.open(
        &place_ref(),
        "/state/fix--one",
        &AgentCommand::default(),
        &who,
        &OpenIn::Own,
        None,
    );
    agent.keep_record_in(&who, "/state/fix--one");
    assert_eq!(agent.asking("/state/fix--one", &who), Reading::No);
    assert_eq!(agent.asking("/state/fix--two", &who), Reading::Unknown);
    assert_eq!(agent.own_work("/state/fix--two", &who), Reading::Unknown);
    assert_eq!(
        agent.received("/state/fix--two", &who, "go"),
        Received::Unknown
    );
}

/// The windows a test scripts for a start read back, the later of two
/// reports standing and none read in another folder; a profile scripted
/// to report none builds no windows.
#[test]
fn the_agents_windows_are_scripted() {
    let host = Arc::new(FakeHost::default());
    let terminal = Arc::new(FakeTerminal::new(host));
    let agent = FakeAgent::new(terminal.clone());
    let who = identity("code", 1);
    terminal.open(
        &place_ref(),
        "/state/fix--one",
        &AgentCommand::default(),
        &who,
        &OpenIn::Own,
        None,
    );
    agent.keep_record_in(&who, "/state/fix--one");
    agent.set_session(&who, "s-1");
    assert_eq!(agent.reports_windows(), Offered::Offered);
    assert_eq!(agent.windows("/state/fix--one", &who), Windows::NoneYet);
    let window = |used| UsageWindow {
        name: "five_hour".into(),
        used,
        resets_at: None,
    };
    agent.report_windows(&who, 14 * 3600 + 2 * 60, &[window(4_200)]);
    agent.report_windows(&who, 14 * 3600 + 5 * 60, &[window(5_000)]);
    agent.report_windows(&who, 14 * 3600 + 3 * 60, &[window(4_600)]);
    let latest = Windows::Reported {
        taken_at: 14 * 3600 + 5 * 60,
        windows: vec![window(5_000)],
        session: Some("s-1".into()),
    };
    assert_eq!(agent.windows("/state/fix--one", &who), latest);
    assert_eq!(agent.windows("/state/fix--two", &who), Windows::Unknown);
    assert_eq!(
        agent.log.of("windows"),
        vec![
            format!("windows {who} in /state/fix--one"),
            format!("windows {who} in /state/fix--one"),
            format!("windows {who} in /state/fix--two"),
        ],
        "each read logged, and no report"
    );
    agent.reports_no_windows();
    assert_eq!(agent.reports_windows(), Offered::NotOffered);
    assert_eq!(agent.windows("/state/fix--one", &who), Windows::Unknown);
    assert_eq!(
        agent.windows("/state/fix--one", &identity("code", 2)),
        Windows::Unknown
    );
}

#[test]
fn the_agents_modes_are_scripted() {
    // Unscripted, the fake maps no mode and reads none back, as the
    // seam's defaults do; scripted, it maps the four and its own values,
    // its command passing the value mapped and its log naming each
    // mapping.
    let host = Arc::new(FakeHost::default());
    let terminal = Arc::new(FakeTerminal::new(host));
    let agent = FakeAgent::new(terminal.clone());
    let full = ModeEntry::Flume(Mode::Full);
    assert!(agent.mode(&full).is_err(), "an unscripted fake mapped full");
    assert_eq!(agent.mode_read_back(), Offered::NotOffered);
    agent.map_mode(Mode::Full, "all");
    agent.map_mode(Mode::Ask, "ask-each");
    agent.own_mode("careful");
    assert_eq!(agent.mode(&full), Ok("all".to_string()));
    assert_eq!(
        agent.mode(&ModeEntry::Own("careful".into())),
        Ok("careful".to_string())
    );
    let words = agent
        .mode(&ModeEntry::Flume(Mode::Edits))
        .expect_err("a mode left unscripted");
    assert!(words.contains("`edits`"), "{words}");
    let words = agent
        .mode(&ModeEntry::Own("yolo".into()))
        .expect_err("an own value it does not name");
    assert!(
        words.contains("`yolo`") && words.contains("careful"),
        "{words}"
    );
    assert_eq!(
        agent.log.of("mode"),
        vec![
            "mode full",
            "mode full",
            "mode careful",
            "mode edits",
            "mode yolo"
        ]
    );

    let folder = "/state/fix--one";
    let opened = |who: &Identity, mode: Option<&str>| {
        let command = agent.command(
            folder,
            &Settings::default(),
            None,
            mode,
            &BTreeMap::new(),
            &flume_seams::Held::default(),
            None,
            &BTreeMap::new(),
            &place_ref(),
            who,
            &Secret("s".into()),
            "go",
        );
        terminal.open(&place_ref(), folder, &command, who, &OpenIn::Own, None);
        command
    };
    let who = identity("code", 1);
    let command = opened(&who, Some("all"));
    assert!(
        command
            .args
            .windows(2)
            .any(|pair| pair == ["--mode", "all"]),
        "{:?}",
        command.args
    );

    // Begun in another mode, read only once the fake reads the mode back.
    agent.set_began_in(&who, "ask-each");
    assert_eq!(
        agent.started_without(folder, &who),
        None,
        "a fake that reads no mode back compares none"
    );
    assert_eq!(agent.started(folder, &who), Reading::Yes);
    agent.read_mode_back();
    assert_eq!(agent.mode_read_back(), Offered::Offered);
    let began = ModeBegan {
        asked: "all".into(),
        began: Some("ask-each".into()),
    };
    assert_eq!(
        agent.started_without(folder, &who),
        Some(Unsettled {
            mode: Some(began.clone()),
            ..Unsettled::default()
        })
    );
    assert_eq!(
        agent.started(folder, &who),
        Reading::No,
        "an agent begun in another mode says it started nothing"
    );
    agent.set_started_without(
        &who,
        Unsettled {
            missing: vec!["AGENT_HOME".into()],
            ..Unsettled::default()
        },
    );
    assert_eq!(
        agent.started_without(folder, &who),
        Some(Unsettled {
            missing: vec!["AGENT_HOME".into()],
            mode: Some(began),
            ..Unsettled::default()
        }),
        "a variable and the mode named together"
    );

    // Begun in the mode asked, or where its command passed none.
    let same = identity("code", 2);
    opened(&same, Some("all"));
    agent.set_began_in(&same, "all");
    assert_eq!(agent.started_without(folder, &same), None);
    let bare = identity("code", 3);
    let none = opened(&bare, None);
    assert!(!none.args.iter().any(|arg| arg == "--mode"));
    agent.set_began_in(&bare, "ask-each");
    assert_eq!(
        agent.started_without(folder, &bare),
        None,
        "a start that passed no mode compares none"
    );
}

#[test]
fn the_agent_names_its_mode_at_its_first_prompt() {
    // Scripted to name its mode only at its start's first prompt: its word
    // that it started is taken whatever mode it began in, and once a prompt
    // reached it, it names the mode and does not receive the prompt; begun
    // in the mode asked, it receives it.
    let host = Arc::new(FakeHost::default());
    let terminal = Arc::new(FakeTerminal::new(host));
    let agent = FakeAgent::new(terminal.clone());
    agent.map_mode(Mode::Full, "all");
    agent.read_mode_at_prompt();
    assert_eq!(agent.mode_read_back(), Offered::Offered);
    let folder = "/state/fix--one";
    let opened = |who: &Identity| {
        let command = agent.command(
            folder,
            &Settings::default(),
            None,
            Some("all"),
            &BTreeMap::new(),
            &flume_seams::Held::default(),
            None,
            &BTreeMap::new(),
            &place_ref(),
            who,
            &Secret("s".into()),
            "go",
        );
        terminal.open(&place_ref(), folder, &command, who, &OpenIn::Own, None);
    };
    let who = identity("code", 1);
    opened(&who);
    agent.set_began_in(&who, "ask-each");
    assert_eq!(agent.started(folder, &who), Reading::Yes);
    assert_eq!(
        agent.started_without(folder, &who),
        None,
        "the mode named before any prompt reached it"
    );
    assert_eq!(terminal.send(&who, "go"), Sent::Sent);
    assert_eq!(
        agent.started_without(folder, &who),
        Some(Unsettled {
            mode: Some(ModeBegan {
                asked: "all".into(),
                began: Some("ask-each".into()),
            }),
            ..Unsettled::default()
        })
    );
    assert_eq!(
        agent.started(folder, &who),
        Reading::Yes,
        "its word that it started still stands"
    );
    assert!(
        matches!(
            agent.received(folder, &who, "go"),
            Received::NotReceived { .. }
        ),
        "the prompt held back was received"
    );

    let same = identity("code", 2);
    opened(&same);
    agent.set_began_in(&same, "all");
    assert_eq!(terminal.send(&same, "go"), Sent::Sent);
    assert_eq!(agent.started_without(folder, &same), None);
    assert!(matches!(
        agent.received(folder, &same, "go"),
        Received::Received { .. }
    ));
}

#[test]
fn the_agents_carry_is_scripted_by_each_accounts_home() {
    // Unscripted, the fake carries nothing, as the seam's default; scripted,
    // it answers yes with the session to one account and no with the words
    // to another, no naming the variable to an account none is scripted
    // for and for a start kept in another folder, and logs each answer.
    let host = Arc::new(FakeHost::default());
    let terminal = Arc::new(FakeTerminal::new(host));
    let agent = FakeAgent::new(terminal);
    let folder = "/state/fix--one";
    let stopped = identity("code", 1);
    let home = |home: &str| BTreeMap::from([(FakeAgent::HOME.to_string(), home.to_string())]);
    assert_eq!(
        agent.carry(folder, &stopped, &home("/scratch/work-2")),
        Carry::NotOffered
    );
    agent.carry_to(
        "/scratch/work-2",
        Carry::Yes {
            session: "s-1".into(),
        },
    );
    agent.carry_to(
        "/scratch/work-3",
        Carry::No {
            why: "work-3 shares nothing".into(),
        },
    );
    assert_eq!(
        agent.carry(folder, &stopped, &home("/scratch/work-2")),
        Carry::Yes {
            session: "s-1".into()
        }
    );
    assert_eq!(
        agent.carry(folder, &stopped, &home("/scratch/work-3")),
        Carry::No {
            why: "work-3 shares nothing".into()
        }
    );
    match agent.carry(folder, &stopped, &home("/scratch/work-4")) {
        Carry::No { why } => {
            assert!(why.contains(FakeAgent::HOME), "{why}");
            assert!(!why.contains("/scratch"), "{why}");
        }
        other => panic!("an account none is scripted for: {other:?}"),
    }
    assert!(matches!(
        agent.carry(folder, &stopped, &BTreeMap::new()),
        Carry::No { .. }
    ));
    agent.keep_record_in(&stopped, folder);
    assert!(matches!(
        agent.carry("/state/fix--two", &stopped, &home("/scratch/work-2")),
        Carry::No { .. }
    ));
    assert_eq!(
        agent.log.of("carry"),
        vec![
            format!("carry {stopped} in {folder} to /scratch/work-2: not offered"),
            format!("carry {stopped} in {folder} to /scratch/work-2: yes s-1"),
            format!("carry {stopped} in {folder} to /scratch/work-3: no"),
            format!("carry {stopped} in {folder} to /scratch/work-4: no"),
            format!("carry {stopped} in {folder} to no home: no"),
            format!("carry {stopped} in /state/fix--two to /scratch/work-2: no"),
        ]
    );
}

#[test]
fn the_agents_command_resumes_the_session_it_is_given() {
    // The command passes `--resume <session>` where it is given one, and
    // its log names it.
    let host = Arc::new(FakeHost::default());
    let agent = FakeAgent::new(Arc::new(FakeTerminal::new(host)));
    let command = |who: &Identity, resume: Option<&str>| {
        agent.command(
            "/state/fix--one",
            &Settings::default(),
            None,
            None,
            &BTreeMap::new(),
            &flume_seams::Held::default(),
            resume,
            &BTreeMap::new(),
            &place_ref(),
            who,
            &Secret("s".into()),
            "go",
        )
    };
    let carried = identity("code", 2);
    let args = command(&carried, Some("s-1")).args;
    assert!(
        args.windows(2).any(|pair| pair == ["--resume", "s-1"]),
        "{args:?}"
    );
    let fresh = identity("code", 3);
    let args = command(&fresh, None).args;
    assert!(!args.iter().any(|arg| arg == "--resume"), "{args:?}");
    assert_eq!(
        agent.log.of("command"),
        vec![
            format!("command {carried} --resume s-1"),
            format!("command {fresh}")
        ]
    );
}

#[test]
fn the_agents_word_names_the_session_it_resumes() {
    // A start that resumes a session says it started in that session
    // unless scripted otherwise; in another, it says it started nothing
    // and began in another conversation; a start that resumes none
    // compares none.
    let host = Arc::new(FakeHost::default());
    let terminal = Arc::new(FakeTerminal::new(host));
    let agent = FakeAgent::new(terminal.clone());
    let folder = "/state/fix--one";
    let opened = |who: &Identity, resume: Option<&str>| {
        let command = agent.command(
            folder,
            &Settings::default(),
            None,
            None,
            &BTreeMap::new(),
            &flume_seams::Held::default(),
            resume,
            &BTreeMap::new(),
            &place_ref(),
            who,
            &Secret("s".into()),
            "go",
        );
        terminal.open(&place_ref(), folder, &command, who, &OpenIn::Own, None);
    };
    let carried = identity("code", 2);
    opened(&carried, Some("s-1"));
    assert_eq!(agent.started(folder, &carried), Reading::Yes);
    assert_eq!(agent.started_without(folder, &carried), None);
    agent.set_session(&carried, "s-1");
    assert_eq!(agent.started(folder, &carried), Reading::Yes);
    agent.set_session(&carried, "s-2");
    assert_eq!(
        agent.started_without(folder, &carried),
        Some(Unsettled {
            session: true,
            ..Unsettled::default()
        })
    );
    assert_eq!(
        agent.started(folder, &carried),
        Reading::No,
        "an agent begun in another session says it started nothing"
    );

    let fresh = identity("code", 3);
    opened(&fresh, None);
    agent.set_session(&fresh, "s-2");
    assert_eq!(agent.started_without(folder, &fresh), None);
    assert_eq!(agent.started(folder, &fresh), Reading::Yes);
}

/// A bare agent brought back: the terminal holds the start's agent again,
/// waiting, its word that it started reads no, the log names the bringing
/// back, and the terminal reads it as the test scripts.
#[test]
fn a_bare_agent_brought_back() {
    let host = Arc::new(FakeHost::default());
    let terminal = Arc::new(FakeTerminal::new(host.clone()));
    let agent = FakeAgent::new(terminal.clone());
    let talk = identity("talk", 1);
    let folder = "/state/fix--one";
    terminal.open(
        &place_ref(),
        folder,
        &AgentCommand::default(),
        &talk,
        &OpenIn::Own,
        None,
    );
    agent.keep_record_in(&talk, folder);
    assert_eq!(agent.started(folder, &talk), Reading::Yes);
    host.restart();
    terminal.forget_all();
    assert_eq!(terminal.state(&talk), AgentState::Stopped);
    agent.bring_back_bare(&talk);
    assert_eq!(terminal.state(&talk), AgentState::Waiting);
    assert_eq!(agent.started(folder, &talk), Reading::No);
    assert_eq!(
        agent.log.of("bring"),
        vec![format!("bring back bare {talk}")]
    );
    for state in [
        AgentState::Working,
        AgentState::Waiting,
        AgentState::Stopped,
    ] {
        terminal.set_state(&talk, state);
        assert_eq!(terminal.state(&talk), state);
    }
}

/// A scripted live session that ends: live answers the processes
/// scripted for the session a start's word names, the words scripted
/// where it cannot be read, and none where nothing is scripted or the
/// session ended, each reading and each scripting logged.
#[test]
fn a_scripted_live_session_that_ends() {
    let host = Arc::new(FakeHost::default());
    let terminal = Arc::new(FakeTerminal::new(host.clone()));
    let agent = FakeAgent::new(terminal.clone());
    let folder = "/state/fix--one";
    let talk = identity("talk", 1);
    let other = identity("talk", 2);
    let unset = identity("code", 1);
    agent.keep_record_in(&talk, folder);
    agent.set_session(&talk, "s-1");
    agent.set_session(&other, "s-2");
    let home = BTreeMap::from([(FakeAgent::HOME.to_string(), "/scratch/work-1".to_string())]);
    let envs = [BTreeMap::new(), home];
    assert_eq!(agent.live(folder, &talk, &envs), Live::None);
    let process = LiveProcess {
        pid: 4242,
        started: host.now(),
    };
    agent.live_runs("s-1", std::slice::from_ref(&process));
    agent.live_unknown("s-2", "the sessions under AGENT_HOME cannot be read");
    assert_eq!(
        agent.live(folder, &talk, &envs),
        Live::Runs(vec![process.clone()])
    );
    assert_eq!(
        agent.live(folder, &other, &envs),
        Live::Unknown {
            what: "the sessions under AGENT_HOME cannot be read".into()
        }
    );
    assert_eq!(agent.live(folder, &unset, &envs), Live::None);
    // A start whose record is kept in another place's folder is not read
    // there, so it names no session.
    assert_eq!(agent.live("/state/fix--two", &talk, &envs), Live::None);
    agent.live_ended("s-1");
    assert_eq!(agent.live(folder, &talk, &[]), Live::None);
    let talk_lives: Vec<String> = agent
        .log
        .of("live")
        .into_iter()
        .filter(|line| line.starts_with(&format!("live {talk} in {folder} ")))
        .collect();
    assert_eq!(
        talk_lives,
        vec![
            format!("live {talk} in {folder} under no home, /scratch/work-1: none"),
            format!("live {talk} in {folder} under no home, /scratch/work-1: runs 4242"),
            format!("live {talk} in {folder} under no account: none"),
        ]
    );
    assert_eq!(
        (
            agent.log.of("live_runs"),
            agent.log.count("live_unknown"),
            agent.log.of("live_ended")
        ),
        (
            vec!["live_runs s-1: 4242".to_string()],
            1,
            vec!["live_ended s-1".to_string()]
        )
    );
    // Set to read none, it answers the seam's default whatever is scripted.
    agent.live_runs("s-1", &[process]);
    agent.live_not_read();
    assert_eq!(
        agent.live(folder, &talk, &envs),
        Live::Unknown {
            what: READS_NO_SESSION.into()
        }
    );
}

#[test]
fn a_carried_start_scripted_to_end_before_its_word() {
    // Scripted so, a start that resumes a session ends before its word
    // that it started: it reads not started and ended, and the terminal
    // reads it stopped; a start that resumes none is not touched.
    let host = Arc::new(FakeHost::default());
    let terminal = Arc::new(FakeTerminal::new(host));
    let agent = FakeAgent::new(terminal.clone());
    agent.carried_starts_end();
    let folder = "/state/fix--one";
    let opened = |who: &Identity, resume: Option<&str>| {
        let command = agent.command(
            folder,
            &Settings::default(),
            None,
            None,
            &BTreeMap::new(),
            &flume_seams::Held::default(),
            resume,
            &BTreeMap::new(),
            &place_ref(),
            who,
            &Secret("s".into()),
            "go",
        );
        terminal.open(&place_ref(), folder, &command, who, &OpenIn::Own, None);
    };
    let carried = identity("code", 2);
    opened(&carried, Some("s-1"));
    assert_ne!(terminal.state(&carried), AgentState::Stopped);
    assert_eq!(agent.started(folder, &carried), Reading::No);
    assert_eq!(terminal.state(&carried), AgentState::Stopped);

    let fresh = identity("code", 3);
    opened(&fresh, None);
    assert_eq!(agent.started(folder, &fresh), Reading::Yes);
    assert_ne!(terminal.state(&fresh), AgentState::Stopped);
}

#[test]
fn the_agents_efforts_are_scripted() {
    // Unscripted, the fake takes no effort, refusing every word in the
    // seam's default words, and names no variable read over it; scripted
    // to take `low` and `high`, it takes each and refuses any other naming
    // it and both, names the variable scripted, its log names each effort
    // asked, as at a launch and a start, and its command passes the
    // effort its settings give as `--effort <word>`, and none where they
    // give none.
    let host = Arc::new(FakeHost::default());
    let agent = FakeAgent::new(Arc::new(FakeTerminal::new(host)));
    assert_eq!(agent.effort("high"), Err(no_effort("high")));
    assert_eq!(agent.effort_variable(), None);

    agent.take_efforts(&["low", "high"]);
    agent.read_effort_over("FAKE_EFFORT");
    assert_eq!(agent.effort("high"), Ok(()));
    assert_eq!(agent.effort("high"), Ok(()));
    assert_eq!(agent.effort("low"), Ok(()));
    let words = agent.effort("med").expect_err("a word it does not take");
    assert!(
        words.contains("`med`") && words.contains("low") && words.contains("high"),
        "{words}"
    );
    assert_eq!(agent.effort_variable(), Some("FAKE_EFFORT"));
    assert_eq!(
        agent.log.of("effort"),
        vec![
            "effort high",
            "effort high",
            "effort high",
            "effort low",
            "effort med"
        ]
    );

    let who = identity("code", 1);
    let command = |effort: Option<&str>| {
        agent.command(
            "/state/fix--one",
            &Settings {
                effort: effort.map(Into::into),
                ..Settings::default()
            },
            None,
            None,
            &BTreeMap::new(),
            &flume_seams::Held::default(),
            None,
            &BTreeMap::new(),
            &place_ref(),
            &who,
            &Secret("s".into()),
            "go",
        )
    };
    let high = command(Some("high"));
    assert!(
        high.args
            .windows(2)
            .any(|pair| pair == ["--effort", "high"]),
        "{:?}",
        high.args
    );
    let none = command(None);
    assert!(
        !none.args.iter().any(|arg| arg == "--effort"),
        "{:?}",
        none.args
    );
}

#[test]
fn the_agents_home_is_scripted() {
    // Unscripted, the fake names no variable as an account's
    // configuration home; scripted to name `FAKE_HOME`, it names it, so
    // the engine's scenarios read a home through the seam as a profile
    // gives it.
    let host = Arc::new(FakeHost::default());
    let agent = FakeAgent::new(Arc::new(FakeTerminal::new(host)));
    assert_eq!(agent.home_variable(), None);

    agent.read_home_from("FAKE_HOME");
    assert_eq!(agent.home_variable(), Some("FAKE_HOME"));
}

#[test]
fn the_agents_own_settings_are_scripted() {
    // Unscripted, the fake reserves no key and refuses own settings in the
    // seam's default words, taking an empty entry, and its command lists
    // no file; scripted, it reserves each key with its owner, a nested one
    // by its path, takes them, and its command lists them as one JSON
    // object in a file under the place's own folder named by `--own
    // <file>`; every command given own settings logs their keys, and one
    // given none lists nothing.
    let host = Arc::new(FakeHost::default());
    let agent = FakeAgent::new(Arc::new(FakeTerminal::new(host)));
    let given = BTreeMap::from([
        (
            "line".to_string(),
            serde_json::json!({"type": "command", "command": "line"}),
        ),
        ("tips".to_string(), serde_json::json!(false)),
    ]);
    assert_eq!(agent.reserved(), vec![]);
    assert_eq!(agent.own(&given), Err(NO_OWN.to_string()));
    assert_eq!(agent.own(&BTreeMap::new()), Ok(()));
    let folder = "/state/fix--one";
    let who = identity("code", 1);
    let command = |own: &BTreeMap<String, serde_json::Value>| {
        agent.command(
            folder,
            &Settings::default(),
            None,
            None,
            own,
            &flume_seams::Held::default(),
            None,
            &BTreeMap::new(),
            &place_ref(),
            &who,
            &Secret("s".into()),
            "go",
        )
    };
    let lists_none = |command: &AgentCommand| {
        command.files.is_empty() && !command.args.iter().any(|arg| arg == "--own")
    };
    assert!(lists_none(&command(&given)), "a fake that takes none");

    agent.take_own();
    agent.reserve("env", "the account");
    agent.reserve("permissions.default", "flume's mode");
    assert_eq!(
        agent.reserved(),
        vec![
            Reserved {
                key: "env".into(),
                owner: "the account".into(),
            },
            Reserved {
                key: "permissions.default".into(),
                owner: "flume's mode".into(),
            },
        ]
    );
    assert_eq!(agent.own(&given), Ok(()));
    let taken = command(&given);
    let file = FakeAgent::own_file(folder, &who);
    assert!(file.starts_with("/state/fix--one/"), "{file}");
    assert!(
        taken
            .args
            .windows(2)
            .any(|pair| pair == ["--own", file.as_str()]),
        "{:?}",
        taken.args
    );
    assert_eq!(taken.files.keys().collect::<Vec<_>>(), vec![&file]);
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&taken.files[&file]).expect("JSON"),
        serde_json::json!({"line": {"type": "command", "command": "line"}, "tips": false})
    );
    assert!(
        lists_none(&command(&BTreeMap::new())),
        "a command given none"
    );
    assert_eq!(
        agent.log.of("own"),
        vec![format!("own {who}: line, tips"); 2]
    );
}

#[test]
fn the_agent_gives_both_stop_shorts() {
    let host = Arc::new(FakeHost::default());
    let agent = FakeAgent::new(Arc::new(FakeTerminal::new(host)));
    let way = agent.stop_short(&identity("code", 1));
    assert!(way.contains("flume needs \""), "{way}");
    assert!(way.contains("flume needs --found"), "{way}");
}

#[test]
fn the_terminals_states_follow_the_fake_clock() {
    let host = Arc::new(FakeHost::default());
    let terminal = FakeTerminal::new(host.clone());
    let who = identity("code", 1);
    terminal.comes_up(AgentState::Unknown);
    terminal.open(
        &place_ref(),
        "/state/fix--one",
        &AgentCommand::default(),
        &who,
        &OpenIn::Own,
        None,
    );
    terminal.schedule(&who, host.now() + 240, AgentState::Waiting);
    assert_eq!(terminal.state(&who), AgentState::Unknown);
    host.advance(240);
    assert_eq!(terminal.state(&who), AgentState::Waiting);
    terminal.refuse_close(&who);
    assert!(matches!(terminal.close(&who), Closed::Refused { .. }));
    terminal.allow_close(&who);
    assert_eq!(terminal.close(&who), Closed::Closed);
    assert_eq!(terminal.state(&who), AgentState::Stopped);
    terminal.cannot_send();
    assert!(matches!(terminal.send(&who, "x"), Sent::Refused { .. }));
    assert_eq!(terminal.session(), Ok(None));
    terminal.set_session(Some("pane-3"));
    assert_eq!(terminal.session(), Ok(Some("pane-3".into())));
}

/// What a place submits from its worktree at `head`.
/// The seam-fakes spec's scenario "Each thing an open leaves".
#[test]
fn the_fake_terminal_scripts_an_open_with_no_answer() {
    let terminal = FakeTerminal::new(Arc::new(FakeHost::default()));
    let wake: flume_seams::Wake = Arc::new(|| {});
    let heard = |who: &Identity| terminal.watch(who, wake.clone()).heard();
    let why = "no answer within 10 seconds";
    let three = [
        identity("code", 1),
        identity("code", 2),
        identity("code", 3),
    ];
    for who in &three {
        terminal.leave_next_unanswered(why);
        let opened = terminal.open(
            &place_ref(),
            "/state/fix--one",
            &AgentCommand::default(),
            who,
            &OpenIn::Own,
            None,
        );
        assert_eq!(opened, Opened::Unanswered { why: why.into() }, "{who}");
        assert_eq!(terminal.state(who), AgentState::Unknown, "{who}");
        assert_eq!(heard(who), Heard::Lost { why: why.into() }, "{who}");
        assert!(
            matches!(terminal.close(who), Closed::Refused { .. }),
            "{who}'s close before the terminal answers"
        );
    }
    let [bare, working, nothing] = &three;
    terminal.left_no_program(bare);
    assert_eq!(terminal.state(bare), AgentState::Stopped);
    assert_eq!(heard(bare), Heard::Nothing, "what it made stands");
    assert_eq!(terminal.close(bare), Closed::Closed);
    assert_eq!(heard(bare), Heard::Exited { exit: Exit::Gone });

    terminal.came_up(working, AgentState::Working);
    assert_eq!(terminal.state(working), AgentState::Working);
    assert_eq!(heard(working), Heard::Nothing);

    terminal.left_nothing(nothing);
    assert_eq!(terminal.state(nothing), AgentState::Stopped);
    assert_eq!(heard(nothing), Heard::Exited { exit: Exit::Gone });
}

fn worktree(head: Revision) -> SubmitHead {
    SubmitHead::Worktree { head }
}

fn submitted(answer: Submitted) -> Submission {
    match answer {
        Submitted::Submitted { submission } => submission,
        other => panic!("submit answered {other:?}"),
    }
}

fn outcomes(answer: Inbox) -> Vec<SubmissionOutcome> {
    handed(answer)
        .into_iter()
        .map(|handed| handed.outcome)
        .collect()
}

fn handed(answer: Inbox) -> Vec<Owed> {
    match answer {
        Inbox::Outcomes { outcomes, .. } => outcomes,
        other => panic!("the inbox answered {other:?}"),
    }
}

#[test]
fn submit_holds_no_wait_and_a_step_decides() {
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    let queue = FakeMergeQueue::new(git.clone());
    let at = place_ref();
    git.set_branch("/r", "fix/one", &base);
    let head = worktree(git.commit("/r", "fix/one", &["a"]));
    let submission = submitted(queue.submit(&at, &a_submission(), &head, 0));
    assert!(submission.state.open());
    assert_eq!(outcomes(queue.inbox(&at)), vec![]);
    assert_eq!(queue.step("/r", "main"), Stepped::Stepped);
    let landed = handed(queue.inbox(&at));
    assert!(
        matches!(
            landed.as_slice(),
            [Owed { outcome: SubmissionOutcome::Landed { .. }, submission, .. }]
                if *submission == landed_id(&queue)
        ),
        "{landed:?}"
    );
    assert_eq!(handed(queue.inbox(&at)), landed, "given again unconfirmed");
    let key = landed[0].key.clone().expect("a key to confirm it by");
    assert_eq!(key, format!("{}:landed", landed[0].submission));
    assert_eq!(queue.confirm(&at, &key), Confirmed::Confirmed);
    assert_eq!(outcomes(queue.inbox(&at)), vec![], "given once confirmed");
    assert_eq!(queue.confirm(&at, &key), Confirmed::Confirmed, "again");
    assert_eq!(
        queue
            .log
            .calls()
            .iter()
            .map(|line| line.split(' ').next().unwrap())
            .collect::<Vec<_>>(),
        vec!["submit", "inbox", "step", "inbox", "inbox", "confirm", "inbox", "confirm"]
    );
}

/// seam-fakes' "A test's count of the asks".
#[test]
fn the_fake_queue_counts_what_it_is_asked() {
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    let queue = FakeMergeQueue::new(git.clone());
    for branch in ["fix/one", "fix/two"] {
        git.set_branch("/r", branch, &base);
        git.commit("/r", branch, &["a"]);
    }
    let open = queue.hand_submission("/r", "fix/one", "main", SubmissionState::Waiting);
    let heard = |branch: &str| queue.heard("/r", "main", branch);
    let found = Some(ReadAcross::from(SubmissionRead::Found { submission: open }));
    assert_eq!(heard("fix/one"), found);
    assert_eq!(heard("fix/one"), found);
    assert_eq!(queue.asks(), vec!["status main"], "two reads of one record");
    queue.hand_submission("/r", "fix/two", "main", SubmissionState::Waiting);
    assert_eq!(heard("fix/one"), found);
    assert_eq!(queue.asks().len(), 2, "once main's records moved");
    assert_eq!(heard("fix/none"), Some(SubmissionRead::None.into()));
    assert_eq!(queue.asks().len(), 2, "a branch submitted nowhere");
    queue.hear_nothing();
    assert_eq!(heard("fix/one"), None);
    assert_eq!(queue.asks().len(), 2, "with nothing heard");
    assert_eq!(queue.log.count("heard"), 5, "the reads of what was heard");
    queue.hear_again();
    assert_eq!(heard("fix/one"), found);
}

#[test]
fn the_fakes_checks_name_the_base_and_log_nothing() {
    // Forming the checks is no act of the merge queue: the fake names the
    // base, logs no call and records no submission
    // (an-agent-checks-its-places-changes-with-the-merge-queues-own-command).
    let queue = FakeMergeQueue::new(FakeGit::new());
    let at = place_ref();
    assert_eq!(queue.checks(&at), "queue-checks main");
    assert_eq!(queue.log.calls(), Vec::<String>::new(), "the fake's log");
    assert_eq!(queue.submissions("/r", "fix/one"), vec![], "its record");
    assert_eq!(queue.given(), vec![], "the places it was given");
}

#[test]
fn the_fake_gives_its_refresh_unless_it_keeps_no_copy() {
    // Forming the refresh is no act of the merge queue: the fake names
    // its own command, or none once it keeps no copy, and logs no call
    // (an-agent-in-a-place-calls-no-git-remote-where-sluice-runs).
    let queue = FakeMergeQueue::new(FakeGit::new());
    let at = place_ref();
    assert_eq!(queue.refresh(&at), Some("queue-refresh".to_string()));
    queue.keep_no_copy();
    assert_eq!(queue.refresh(&at), None, "it keeps no copy");
    assert_eq!(queue.log.calls(), Vec::<String>::new(), "the fake's log");
}

#[test]
fn the_fake_merge_queue_keeps_each_claim_until_its_release() {
    let queue = FakeMergeQueue::new(FakeGit::new());
    let at = place_ref();
    assert_eq!(queue.claim_worktree(&at), WorktreeClaimed::Taken);
    assert_eq!(
        queue.worktree_claims(),
        BTreeMap::from([("/r/places/fix--one".to_string(), "fix/one".to_string())]),
        "held with its branch"
    );
    assert_eq!(queue.release_worktree(&at), WorktreeReleased::Released);
    assert!(queue.worktree_claims().is_empty(), "none after its release");
    queue.refuse_worktree_claims(Some("the merge queue is down"));
    assert_eq!(
        queue.claim_worktree(&at),
        WorktreeClaimed::Refused {
            reason: "the merge queue is down".into()
        }
    );
    assert!(
        queue.worktree_claims().is_empty(),
        "a refused claim is held nowhere"
    );
    queue.offer_no_worktree_claim();
    assert_eq!(queue.claim_worktree(&at), WorktreeClaimed::NotOffered);
    assert!(queue.worktree_claims().is_empty());
    assert_eq!(
        queue.log.calls(),
        vec![
            "claim_worktree /r/places/fix--one on fix/one",
            "release_worktree /r/places/fix--one",
            "claim_worktree /r/places/fix--one on fix/one",
            "claim_worktree /r/places/fix--one on fix/one",
        ]
    );
}

#[test]
fn the_fake_submitter_records_each_act() {
    let submitter = FakeSubmitter::default();
    let place = || PlaceId::new("/r/places/fix--one");
    assert_eq!(
        submitter.act(&SubmitterAct::Claim { place: place() }),
        Ok(())
    );
    assert_eq!(
        submitter.act(&SubmitterAct::Submit {
            place: place(),
            retried: true
        }),
        Ok(())
    );
    assert_eq!(
        submitter.act(&SubmitterAct::Release { place: place() }),
        Ok(())
    );
    submitter.refuse(Some("flume host is not running"));
    let train = PlaceId::new("/r/places/train--a");
    assert_eq!(
        submitter.act(&SubmitterAct::Take {
            place: train.clone()
        }),
        Err(NotMade::Refused("flume host is not running".into()))
    );
    assert_eq!(
        submitter.acts(),
        vec![
            SubmitterAct::Claim { place: place() },
            SubmitterAct::Submit {
                place: place(),
                retried: true
            },
            SubmitterAct::Release { place: place() },
            SubmitterAct::Take { place: train },
        ]
    );
    assert_eq!(
        submitter.log.calls(),
        vec![
            "claim /r/places/fix--one",
            "submit /r/places/fix--one retried",
            "release /r/places/fix--one",
            "take /r/places/train--a",
        ]
    );
}

/// The id of the one submission of `fix/one` the queue holds.
fn landed_id(queue: &FakeMergeQueue) -> String {
    queue.submissions("/r", "fix/one")[0].id.clone()
}

#[test]
fn the_fake_merge_queue_names_a_conflicts_entries_and_reads_one_by_its_id() {
    // seam-fakes: a conflict contested by an entry ahead.
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    let queue = FakeMergeQueue::new(git.clone());
    git.set_branch("/r", "bolt/a", &base);
    git.commit("/r", "bolt/a", &["README.md"]);
    let ahead = queue.hand_submission("/r", "bolt/a", "main", SubmissionState::Waiting);
    queue.plan_entry(&ahead.id, Plan::Hold);
    let entry = Contester {
        id: ahead.id.clone(),
        from: "bolt/a".into(),
    };
    let at = PlaceRef {
        location: "/r/places/bolt--b".into(),
        branch: "bolt/b".into(),
        ..place_ref()
    };
    git.set_branch("/r", "bolt/b", &base);
    let head = worktree(git.commit("/r", "bolt/b", &["README.md"]));
    queue.plan_submits(vec![Plan::ConflictWith(
        vec!["README.md".into()],
        format!("conflict on main: README.md with #{}", ahead.id),
        vec![entry.clone()],
    )]);
    submitted(queue.submit(&at, &a_submission(), &head, 0));
    queue.run_round("/r", "main");
    let SubmissionRead::Found { submission } = queue.read_submission("/r", "bolt/b").read else {
        panic!("bolt/b's record");
    };
    match submission.state {
        SubmissionState::Conflict { files, with, .. } => {
            assert_eq!(files, vec!["README.md".to_string()]);
            assert_eq!(with, vec![entry.clone()], "the record names the entry");
        }
        other => panic!("bolt/b came to {other:?}"),
    }
    match outcomes(queue.inbox(&at)).as_slice() {
        [SubmissionOutcome::Conflict { files, with, .. }] => {
            assert_eq!(files, &vec!["README.md".to_string()]);
            assert_eq!(with, &vec![entry.clone()], "the outcome names the entry");
        }
        other => panic!("bolt/b's outcomes {other:?}"),
    }
    match queue.read_entry("/r", "main", &ahead.id) {
        SubmissionRead::Found { submission } => {
            assert_eq!(submission.branch, "bolt/a");
            assert!(submission.state.open(), "{:?}", submission.state);
        }
        other => panic!("the entry ahead read {other:?}"),
    }
    queue.decide("/r", "bolt/a", Plan::Land);
    let landed = git.branch_head("/r", "main").expect("main");
    assert_eq!(
        queue.read_entry("/r", "main", &ahead.id),
        SubmissionRead::Found {
            submission: Submission {
                state: SubmissionState::Landed { commit: landed },
                ..ahead.clone()
            }
        }
    );
    assert_eq!(queue.read_entry("/r", "main", "999"), SubmissionRead::None);
    let reads: Vec<String> = queue
        .log
        .calls()
        .into_iter()
        .filter(|call| call.starts_with("read_entry"))
        .collect();
    let named = format!("read_entry #{} of main", ahead.id);
    assert_eq!(
        reads,
        vec![named.clone(), named, "read_entry #999 of main".to_string()]
    );
}

#[test]
fn the_merge_queues_outcomes_are_planned() {
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    let queue = FakeMergeQueue::new(git.clone());
    let at = place_ref();
    git.set_branch("/r", "fix/one", &base);
    let head = worktree(git.commit("/r", "fix/one", &["a"]));
    queue.plan_submits(vec![
        Plan::Fail("test x".into()),
        Plan::Conflict(vec!["a".into()], "conflicts with main".into()),
        Plan::Withdraw,
        Plan::Refuse("no such base".into()),
        Plan::Hold,
    ]);
    for _ in 0..3 {
        submitted(queue.submit(&at, &a_submission(), &head, 0));
        queue.step("/r", "main");
    }
    assert_eq!(
        outcomes(queue.inbox(&at)),
        vec![
            SubmissionOutcome::Failed {
                words: "test x".into()
            },
            SubmissionOutcome::Conflict {
                files: vec!["a".into()],
                base: base.clone(),
                words: "conflicts with main".into(),
                with: vec![],
            },
        ],
        "a withdrawal is never in the inbox"
    );
    assert!(matches!(
        queue.read_submission("/r", "fix/one").read,
        SubmissionRead::Found {
            submission: Submission {
                state: SubmissionState::Withdrawn,
                ..
            }
        }
    ));
    assert_eq!(
        queue.submit(&at, &a_submission(), &head, 0),
        Submitted::Refused {
            reason: "no such base".into()
        }
    );
    for given in handed(queue.inbox(&at)) {
        queue.confirm(&at, &given.key.expect("a key"));
    }
    submitted(queue.submit(&at, &a_submission(), &head, 0));
    queue.step("/r", "main");
    assert_eq!(outcomes(queue.inbox(&at)), vec![], "a held submission");
    queue.decide("/r", "fix/one", Plan::Land);
    assert!(matches!(
        outcomes(queue.inbox(&at)).as_slice(),
        [SubmissionOutcome::Landed { .. }]
    ));
    queue.moves_on_its_own();
    assert_eq!(queue.step("/r", "main"), Stepped::MovesOnItsOwn);
    queue.unreadable("down");
    assert!(matches!(queue.inbox(&at), Inbox::CouldNotRead { .. }));
    assert!(matches!(
        queue.step("/r", "main"),
        Stepped::CouldNotRead { .. }
    ));
    assert!(matches!(
        queue.read_submission("/r", "fix/one").read,
        SubmissionRead::CouldNotRead { .. }
    ));
    queue.set_base(
        "/r",
        "main",
        BaseRevision::Refused {
            reason: "fetch failed".into(),
        },
    );
    assert!(matches!(
        queue.base_lives("/r", "main"),
        BaseLives::Refused { .. }
    ));
}

/// seam-fakes' "A head, a refusal and a record": the fake fetcher answers
/// each head from the fake git's remote, bringing the copy up, refuses as
/// scripted, records a default branch, and logs each ask in order.
#[test]
fn the_fake_fetcher_answers_from_the_fake_git() {
    let git = FakeGit::new();
    let host = Arc::new(FakeHost::default());
    let first = git.init("/r", "main");
    git.set_origin("/r", "main", &first);
    let second = git.commit("/r", "main", &["a"]);
    git.push_remote("/r", "origin", "main", &second);
    let history = FakeHistory::new(git.clone());
    assert_eq!(
        history.origin_held("/r", "main"),
        OriginBranch::At {
            revision: first.clone()
        },
        "the copy lags origin until a fetch"
    );
    let fetcher = FakeFetcher::new(git.clone(), host.clone());
    assert_eq!(
        fetcher.copies("/r"),
        CopiesRead::Read { copies: vec![] },
        "no copy before a fetch"
    );
    assert_eq!(
        fetcher.head("/r", "origin", "main", HeadFor::Launch),
        RemoteHead::At {
            revision: second.clone()
        }
    );
    assert_eq!(
        history.origin_held("/r", "main"),
        OriginBranch::At {
            revision: second.clone()
        },
        "the head brought the copy up"
    );
    assert_eq!(
        fetcher.copies("/r"),
        CopiesRead::Read {
            copies: vec![RemoteCopy {
                remote: "origin".into(),
                began: Some(rfc3339_of(host.now())),
                ended: Some(rfc3339_of(host.now())),
                refused: None,
            }]
        },
        "the copy of the launch's fetch"
    );
    fetcher.refuse("/r", "origin", "could not read from remote");
    assert_eq!(
        fetcher.head("/r", "origin", "main", HeadFor::Take),
        RemoteHead::Refused {
            reason: "could not read from remote".into()
        }
    );
    let CopiesRead::Read { copies } = fetcher.copies("/r") else {
        panic!("the copies read");
    };
    assert_eq!(
        copies[0].refused.as_deref(),
        Some("could not read from remote"),
        "the refusal stands beside the last answered fetch"
    );
    fetcher.answer("/r", "origin");
    assert_eq!(
        fetcher.head("/r", "origin", "trial", HeadFor::Move),
        RemoteHead::Lacks
    );
    assert_eq!(
        fetcher.head("/r", "upstream", "main", HeadFor::Submit),
        RemoteHead::NoRemote
    );
    fetcher.log.clear();
    let head = fetcher.head("/r", "origin", "main", HeadFor::Launch);
    assert_eq!(
        head,
        RemoteHead::At {
            revision: second.clone()
        }
    );
    fetcher.refuse("/r", "origin", "could not read from remote");
    assert!(matches!(
        fetcher.head("/r", "origin", "main", HeadFor::Take),
        RemoteHead::Refused { .. }
    ));
    fetcher.answer("/r", "origin");
    git.default_unrecorded("/r");
    assert!(history.default_branch("/r").is_err(), "the copy names none");
    assert_eq!(fetcher.record_default_branch("/r"), Ok(()));
    assert_eq!(history.default_branch("/r"), Ok("main".to_string()));
    assert_eq!(
        fetcher.log.calls(),
        vec![
            "head /r origin main launch",
            "head /r origin main take",
            "record_default_branch /r",
        ]
    );
    git.init("/s", "main");
    assert_eq!(
        fetcher.record_default_branch("/s"),
        Ok(()),
        "a repository with no origin is recorded with no call"
    );
    git.default_unrecorded("/t");
    git.init("/t", "main");
    git.record_sets_none("/t");
    assert_eq!(fetcher.record_default_branch("/t"), Ok(()));
    assert!(
        history.default_branch("/t").is_err(),
        "a record that sets no default branch leaves the copy naming none"
    );
    git.origin_fails("/t", "origin does not appear to be a git repository");
    let Err(words) = fetcher.record_default_branch("/t") else {
        panic!("a record of an origin out of reach is refused");
    };
    assert!(
        words.contains("origin does not appear to be a git repository")
            && words.contains("remote set-head origin"),
        "{words}"
    );
}

/// seam-contracts' "The fake fetcher's refresh": forming the refresh is no
/// act of the fetcher, so the fake names its own command, or none once it
/// fetches for flume itself, and logs no ask
/// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
#[test]
fn the_fake_fetcher_gives_its_refresh_unless_flume_fetches_for_itself() {
    let fetcher = FakeFetcher::new(FakeGit::new(), Arc::new(FakeHost::default()));
    assert_eq!(fetcher.refresh(), Some("fetcher-refresh".to_string()));
    fetcher.fetch_for_itself();
    assert_eq!(fetcher.refresh(), None, "flume fetches for itself");
    assert_eq!(fetcher.log.calls(), Vec::<String>::new(), "the fake's log");
}

/// seam-fakes' "A base the fake merge queue scripts": a base scripted at
/// a revision lives on the fake merge queue's remote, where the fake
/// fetcher reads its head.
#[test]
fn a_base_the_fake_merge_queue_scripts_lives_on_its_remote() {
    let git = FakeGit::new();
    git.init("/r", "main");
    let queue = FakeMergeQueue::new(git.clone());
    let fetcher = FakeFetcher::new(git.clone(), Arc::new(FakeHost::default()));
    assert_eq!(
        queue.base_lives("/r", "main"),
        BaseLives::Local,
        "a base not scripted lives in the host's own branch"
    );
    let at = Revision::new("d00d");
    queue.set_base(
        "/r",
        "main",
        BaseRevision::At {
            revision: at.clone(),
        },
    );
    assert_eq!(
        queue.base_lives("/r", "main"),
        BaseLives::Remote {
            remote: QUEUE_REMOTE.into()
        }
    );
    assert_eq!(QUEUE_REMOTE, "queue");
    assert_eq!(
        fetcher.head("/r", QUEUE_REMOTE, "main", HeadFor::Launch),
        RemoteHead::At {
            revision: at.clone()
        }
    );
    assert_eq!(
        queue.base_held("/r", "main"),
        BaseRevision::At { revision: at },
        "the held base is the scripted revision"
    );
    queue.set_base("/r", "trial", BaseRevision::Unlanded);
    assert_eq!(queue.base_lives("/r", "trial"), BaseLives::Unlanded);
    assert_eq!(
        queue.log.of("base_lives"),
        vec![
            "base_lives /r main",
            "base_lives /r main",
            "base_lives /r trial"
        ]
    );
    git.set_branch("/r", "train", &Revision::new("d00d"));
    let at = Revision::new("d00d");
    queue.set_base("/r", "train", BaseRevision::At { revision: at });
    queue.copy_lacks("/r", "train");
    let lives = |lives| assert_eq!(queue.base_lives("/r", "train"), lives);
    lives(BaseLives::Remote {
        remote: QUEUE_REMOTE.into(),
    });
    git.delete_branch("/r", "train");
    lives(BaseLives::Unlanded);
    assert_eq!(
        queue.base_held("/r", "train"),
        BaseRevision::Unlanded,
        "a base with no ref left"
    );
}

/// seam-contracts' "A repository's read with no branch": the seam's own
/// `read_repository`, which the fake keeps, reads the copies, and the
/// submissions only of a branch asked.
#[test]
fn a_repository_is_read_with_its_copies_and_only_the_branches_asked() {
    let git = FakeGit::new();
    git.init("/r", "main");
    let queue = FakeMergeQueue::new(git.clone());
    let until = Instant::now() + Duration::from_secs(10);
    let read = queue.read_repository("/r", &[], until);
    assert_eq!(read.submissions, vec![]);
    assert_eq!(read.copies, CopiesRead::Read { copies: vec![] });
    assert_eq!(queue.log.count("read_submission"), 0, "no submission read");
    assert_eq!(queue.log.count("copies"), 1, "the copies read");
    let read = queue.read_repository("/r", &["fix/one", "fix/two"], until);
    assert_eq!(read.submissions.len(), 2, "one for each branch");
    assert_eq!(
        queue.log.of("read_submission"),
        vec!["read_submission /r fix/one fix/two"]
    );
}

#[test]
fn a_conflict_at_submit_is_answered_and_owed_until_confirmed() {
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    let queue = FakeMergeQueue::new(git.clone());
    let at = place_ref();
    git.set_branch("/r", "fix/one", &base);
    let head = worktree(git.commit("/r", "fix/one", &["a"]));
    queue.plan_submits(vec![Plan::ConflictAtSubmit(
        vec!["a".into()],
        "conflict on main: a with #1".into(),
    )]);
    let Submitted::Decided {
        submission,
        outcome,
        key,
    } = queue.submit(&at, &a_submission(), &head, 0)
    else {
        panic!("a conflict at submit was not answered decided");
    };
    assert_eq!(
        outcome,
        SubmissionOutcome::Conflict {
            files: vec!["a".into()],
            base,
            words: "conflict on main: a with #1".into(),
            with: vec![],
        }
    );
    assert!(matches!(
        queue.read_submission("/r", "fix/one").read,
        SubmissionRead::Found { submission: found } if found == submission
    ));
    queue.step("/r", "main");
    assert_eq!(
        outcomes(queue.inbox(&at)),
        vec![outcome],
        "an outcome unconfirmed"
    );
    assert_eq!(key, Some(format!("{}:conflict", submission.id)));
    queue.confirm(&at, &key.expect("a key"));
    assert_eq!(outcomes(queue.inbox(&at)), vec![], "an outcome confirmed");
}

#[test]
fn a_base_places_open_and_close_are_scripted() {
    // Open and close answer as a test scripts them, and the log names
    // each ask.
    let git = FakeGit::new();
    git.init("/r", "main");
    let queue = FakeMergeQueue::new(git.clone());
    let refused = BranchOpened::Refused {
        reason: "train/x is not a branch the policy lands on".into(),
    };
    let kept = BranchClosed::Kept {
        reason: "train/y has submission #3 open".into(),
    };
    queue.answer_open("/r", "train/x", refused.clone());
    queue.answer_close("/r", "train/y", kept.clone());
    assert_eq!(queue.open("/r", "train/x", "main"), refused);
    assert!(
        !git.branch_exists("/r", "train/x"),
        "a refused open made it"
    );
    assert!(matches!(
        queue.open("/r", "train/y", "main"),
        BranchOpened::Made { .. }
    ));
    assert_eq!(queue.close("/r", "train/y", "main"), kept);
    assert!(git.branch_exists("/r", "train/y"), "a kept branch removed");
    assert_eq!(
        queue.log.calls(),
        vec![
            "open train/x from main",
            "open train/y from main",
            "close train/y into main",
        ]
    );
}

#[test]
fn the_fake_merge_queue_scripts_a_forecast() {
    // A forecast is clear at the base's revision where nothing is
    // scripted, a scripted answer standing at every ask until scripted
    // again, each ask logged, and no submission added.
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    let queue = FakeMergeQueue::new(git.clone());
    assert!(matches!(
        queue.open("/r", "train/x", "main"),
        BranchOpened::Made { .. }
    ));
    let head = git.commit("/r", "train/x", &["README.md"]);
    let clear = Forecast::Clear {
        head: head.clone(),
        onto: base.clone(),
    };
    assert_eq!(queue.forecast("/r", "train/x", "main"), clear);
    let conflict = Forecast::Conflict {
        head: head.clone(),
        onto: base.clone(),
        files: vec!["README.md".into()],
        with: vec!["#7".into()],
        words: "would conflict: README.md with #7".into(),
        entries: vec![],
    };
    queue.answer_forecast("/r", "train/x", conflict.clone());
    assert_eq!(queue.forecast("/r", "train/x", "main"), conflict);
    assert_eq!(queue.forecast("/r", "train/x", "main"), conflict);
    queue.answer_forecast("/r", "train/x", clear.clone());
    assert_eq!(queue.forecast("/r", "train/x", "main"), clear);
    let forecasts: Vec<String> = queue
        .log
        .calls()
        .into_iter()
        .filter(|call| call.starts_with("forecast"))
        .collect();
    assert_eq!(forecasts, vec!["forecast train/x onto main"; 4]);
    assert!(queue.submissions("/r", "train/x").is_empty());
    assert_eq!(
        queue.read_submission("/r", "train/x").read,
        SubmissionRead::None
    );
}

#[test]
fn the_fake_merge_queue_scripts_a_take() {
    // Scripted takes: a take refused as scripted, one held under test
    // until the test lands it, the branch then holding the base's new
    // revision, read-taken giving the take and read-submission of the
    // branch none, and the log naming two takes.
    let git = FakeGit::new();
    git.init("/r", "main");
    let queue = FakeMergeQueue::new(git.clone());
    assert!(matches!(
        queue.open("/r", "train/x", "main"),
        BranchOpened::Made { .. }
    ));
    let moved = git.commit("/r", "main", &["CHANGELOG.md"]);
    let bolt = PlaceRef {
        repository: "/r".into(),
        location: "/r/places/train--x".into(),
        branch: "train/x".into(),
        base: "main".into(),
        drive: "local".into(),
    };
    assert_eq!(
        queue.read_taken("/r", "train/x", "main").read,
        SubmissionRead::None,
        "nothing taken yet"
    );
    queue.plan_takes(vec![
        Plan::Refuse("main is not a branch train/x takes".into()),
        Plan::Hold,
    ]);
    assert_eq!(
        queue.take(&bolt, &moved, 0),
        Submitted::Refused {
            reason: "main is not a branch train/x takes".into()
        }
    );
    let take = submitted(queue.take(&bolt, &moved, 0));
    assert_eq!(take.branch, "main");
    assert_eq!(take.target, "train/x");
    assert_eq!(take.state, SubmissionState::UnderTest);
    assert_eq!(
        queue.read_taken("/r", "train/x", "main").read,
        SubmissionRead::Found {
            submission: take.clone()
        }
    );
    assert!(
        !git.lacking("/r", "main", "train/x").is_empty(),
        "a take under test moved the branch"
    );
    queue.decide_take("/r", "train/x", Plan::Land);
    let head = git.branch_head("/r", "train/x").expect("train/x");
    let landed = found_taken(&queue, "train/x", "main");
    assert_eq!(landed.id, take.id);
    assert_eq!(
        landed.state,
        SubmissionState::Landed {
            commit: head.clone()
        }
    );
    assert!(
        git.lacking("/r", "main", "train/x").is_empty(),
        "train/x lacks main's new revision"
    );
    assert_eq!(
        queue.read_submission("/r", "train/x").read,
        SubmissionRead::None,
        "a take read as a submission of the branch"
    );
    assert_eq!(
        queue.log.of("take"),
        vec!["take main into train/x at 0", "take main into train/x at 0"]
    );

    // Unscripted, a take lands at once; scripted, it fails, conflicts at
    // the revision it took, or is withdrawn, each read from the record.
    let again = git.commit("/r", "main", &["src/lib.rs"]);
    let clean = submitted(queue.take(&bolt, &again, 0));
    assert!(matches!(clean.state, SubmissionState::Landed { .. }));
    assert!(git.lacking("/r", "main", "train/x").is_empty());
    queue.plan_takes(vec![
        Plan::Fail("the check test failed".into()),
        Plan::Conflict(vec!["README.md".into()], "README.md conflicts".into()),
        Plan::Withdraw,
    ]);
    let failed = submitted(queue.take(&bolt, &again, 0));
    assert_eq!(
        failed.state,
        SubmissionState::Failed {
            words: "the check test failed".into()
        }
    );
    let conflict = submitted(queue.take(&bolt, &again, 0));
    assert_eq!(
        conflict.state,
        SubmissionState::Conflict {
            files: vec!["README.md".into()],
            base: Some(again.clone()),
            words: "README.md conflicts".into(),
            with: vec![],
        }
    );
    submitted(queue.take(&bolt, &again, 0));
    assert_eq!(
        found_taken(&queue, "train/x", "main").state,
        SubmissionState::Withdrawn
    );

    // A take held under test keeps the branch at its close.
    queue.plan_takes(vec![Plan::Hold]);
    let open = submitted(queue.take(&bolt, &again, 0));
    assert!(matches!(
        queue.close("/r", "train/x", "main"),
        BranchClosed::Kept { reason } if reason.contains(&format!("#{}", open.id))
    ));
}

/// The take read-taken gives of `base` into `branch`.
fn found_taken(queue: &FakeMergeQueue, branch: &str, base: &str) -> Submission {
    match queue.read_taken("/r", branch, base).read {
        SubmissionRead::Found { submission } => submission,
        other => panic!("read-taken of {branch} from {base}: {other:?}"),
    }
}

#[test]
fn a_submission_by_name_is_decided_in_the_record() {
    // A branch the fake opened is one it lands on, a submission of it by
    // name is logged so and decided in its record alone, and the inbox
    // gives nothing for any place.
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    let queue = FakeMergeQueue::new(git.clone());
    assert_eq!(
        queue.open("/r", "train/z", "main"),
        BranchOpened::Made {
            revision: base.clone()
        }
    );
    let work = git.commit("/r", "train/z", &["a"]);
    let base_place = PlaceRef {
        repository: "/r".into(),
        location: "/r/places/train--z".into(),
        branch: "train/z".into(),
        base: "main".into(),
        drive: "local".into(),
    };
    queue.plan_submits(vec![Plan::Land]);
    let submission = submitted(queue.submit(
        &base_place,
        &a_submission(),
        &SubmitHead::Branch {
            branch: "train/z".into(),
            revision: work.clone(),
        },
        0,
    ));
    assert_eq!(submission.branch, "train/z");
    assert!(submission.state.open(), "submit waited on the verdict");
    assert_eq!(queue.step("/r", "main"), Stepped::Stepped);
    assert!(matches!(
        queue.read_submission("/r", "train/z").read,
        SubmissionRead::Found { submission }
            if matches!(submission.state, SubmissionState::Landed { .. })
    ));
    assert!(
        git.lacking("/r", "train/z", "main").is_empty(),
        "not landed"
    );
    assert_eq!(outcomes(queue.inbox(&base_place)), vec![]);
    assert_eq!(outcomes(queue.inbox(&place_ref())), vec![]);
    assert_eq!(queue.log.of("submit"), vec!["submit train/z named at 0"]);
    assert_eq!(queue.close("/r", "train/z", "main"), BranchClosed::Removed);
    assert_eq!(queue.close("/r", "train/z", "main"), BranchClosed::Gone);
}

#[test]
fn a_request_is_an_entry_only_once_taken_in_and_its_outcome_goes_to_the_request() {
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    let queue = FakeMergeQueue::new(git.clone());
    let at = place_ref();
    git.set_branch("/r", "fix/one", &base);
    let head = worktree(git.commit("/r", "fix/one", &["a"]));
    let request = |then, to_place| Plan::Request {
        then: Box::new(then),
        to_place,
    };
    queue.plan_submits(vec![
        request(Plan::Fail("check x failed".into()), true),
        request(Plan::Land, false),
    ]);
    assert_eq!(
        queue.submit(&at, &a_submission(), &head, 0),
        Submitted::Requested {
            request: "1".into()
        }
    );
    assert_eq!(
        queue.read_submission("/r", "fix/one"),
        SubmissionRead::None.into()
    );
    queue.step("/r", "main");
    assert_eq!(
        queue.read_submission("/r", "fix/one"),
        SubmissionRead::None.into(),
        "a round takes no request in"
    );
    let entry = queue.take_in("/r", "fix/one").expect("the request");
    assert_eq!(entry.request.as_deref(), Some("1"));
    assert_eq!(queue.take_in("/r", "fix/one"), None, "taken in once");
    queue.step("/r", "main");
    let left = handed(queue.inbox(&at));
    assert_eq!(
        left.iter()
            .map(|owed| (owed.submission.clone(), owed.outcome.clone()))
            .collect::<Vec<_>>(),
        vec![(
            entry.id.clone(),
            SubmissionOutcome::Failed {
                words: "check x failed".into()
            }
        )],
        "an outcome left for the place as well"
    );
    queue.confirm(&at, left[0].key.as_deref().expect("a key"));
    assert_eq!(
        queue.submit(&at, &a_submission(), &head, 0),
        Submitted::Requested {
            request: "1".into()
        },
        "the open request, updated"
    );
    queue.take_in("/r", "fix/one").expect("the request again");
    queue.step("/r", "main");
    assert!(matches!(
        queue.read_submission("/r", "fix/one").read,
        SubmissionRead::Found { submission }
            if matches!(submission.state, SubmissionState::Landed { .. })
                && submission.request.as_deref() == Some("1")
    ));
    assert_eq!(
        outcomes(queue.inbox(&at)),
        vec![],
        "delivered to the request"
    );
}

#[test]
fn the_change_is_scripted_as_groups() {
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    let change = FakeChange::new(git.clone());
    change.set(
        "/r",
        &base,
        "one",
        FakeChange::groups(&[("1", "Parser", 2), ("2", "Tests", 1)], 2),
    );
    let ChangeRead::Read { facts } = change.read_change("/r", &base, "one") else {
        panic!("the change read");
    };
    assert_eq!(
        facts.groups,
        vec![
            TaskGroup {
                number: Some("1".into()),
                title: Some("Parser".into()),
            },
            TaskGroup {
                number: Some("2".into()),
                title: Some("Tests".into()),
            },
        ]
    );
    assert_eq!(
        facts
            .tasks
            .iter()
            .map(|task| (task.text.as_str(), task.ticked, task.group))
            .collect::<Vec<_>>(),
        vec![
            ("1.1 task", true, Some(0)),
            ("1.2 task", true, Some(0)),
            ("2.1 task", false, Some(1)),
        ]
    );
    assert_eq!(facts.first_unticked_group(), Some(1));
}

#[test]
fn the_kinds_and_change_are_set() {
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    let kinds = FakeKinds::default();
    kinds.unreadable_binding("/r", "fetch failed");
    assert!(matches!(
        kinds.read_binding("/r"),
        BindingRead::CouldNotRead { .. }
    ));
    kinds.unreadable_kinds("/r", "bad toml");
    assert!(matches!(
        kinds.read_kinds("/r", &base),
        KindsRead::CouldNotRead { .. }
    ));
    let change = FakeChange::new(git.clone());
    change.set(
        "/r",
        &base,
        "one",
        ChangeFacts {
            exists: true,
            ..ChangeFacts::default()
        },
    );
    let later = git.commit("/r", "main", &["x"]);
    assert!(matches!(
        change.read_change("/r", &later, "one"),
        ChangeRead::Read { facts } if facts.exists
    ));
    change.unreadable("/r");
    assert!(matches!(
        change.read_change("/r", &later, "one"),
        ChangeRead::CouldNotRead { .. }
    ));
}

#[test]
fn the_clock_lets_the_hosts_watch_lapse() {
    // A watch the clock lets lapse, which names the command running its
    // settle and when that settle ended: written at the fake clock's time it
    // is kept while its settle runs, lapses once the clock passes twice its
    // bound after it ended, and is kept again by the next one; the fake
    // terminal answers nothing of a watch (no-terminal-settles-a-place).
    let host = Arc::new(FakeHost::default());
    let alive = |by: &str| host.alive(by);
    let first = Watched {
        began: host.now(),
        bound: 30,
        by: Some(host.command()),
        ended: None,
        own: false,
    };
    host.advance(90);
    assert!(
        first.kept(host.now(), alive),
        "a watch whose settle runs, lapsed"
    );
    let ended = Watched {
        ended: Some(host.now()),
        ..first
    };
    host.advance(59);
    assert!(
        ended.kept(host.now(), alive),
        "a watch lapsed before twice its bound after its settle ended"
    );
    host.advance(1);
    assert!(
        !ended.kept(host.now(), alive),
        "a watch kept twice its bound after its settle ended"
    );
    assert_eq!(ended.lapses(alive), Some(host.now()));
    let next = Watched {
        began: host.now(),
        bound: 30,
        by: Some(host.command()),
        ended: Some(host.now()),
        own: false,
    };
    assert!(next.kept(host.now(), alive));
}

#[test]
fn the_store_gives_each_place_a_folder_of_flumes_state() {
    let id = PlaceId::new("/r/places/fix--one");
    assert!(FakeStore::default()
        .folder(&id)
        .starts_with("/host/state/flume/"));
}

#[test]
fn one_resolver_from_profile_names_to_fakes() {
    let git = FakeGit::new();
    let kinds = Arc::new(FakeKinds::default());
    let resolver = FakeResolver::new(kinds);
    let place = Arc::new(FakePlace::new(git.clone()));
    resolver.bind_no_tool_place(place.clone());
    resolver.bind_place("trees", place.clone());
    resolver.bind_change("plans", Arc::new(FakeChange::new(git.clone())));
    resolver.bind_merge_queue("queue", Arc::new(FakeMergeQueue::new(git.clone())));
    let host = Arc::new(FakeHost::default());
    resolver.bind_agent(
        "agent",
        Arc::new(FakeAgent::new(Arc::new(FakeTerminal::new(host)))),
    );
    let binding = |place: Option<&str>| Binding {
        place: place.map(str::to_string),
        change: None,
        merge_queue: Some("queue".into()),
        claims: None,
    };
    assert!(resolver.place("/r", &binding(None)).is_some());
    assert!(resolver.place("/r", &binding(Some("trees"))).is_some());
    assert!(resolver.place("/r", &binding(Some("other"))).is_none());
    assert_eq!(resolver.place_profiles(), vec!["trees".to_string()]);
    assert_eq!(resolver.log.of("place")[1], "place /r trees queue");
    assert!(resolver.change("plans").is_some());
    assert!(resolver.merge_queue("queue").is_some());
    assert!(resolver.merge_queue("other").is_none());
    assert!(resolver.agent("agent").is_some());
    assert!(resolver.agent("other").is_none());
}

#[test]
fn the_settings_of_the_host_and_of_a_repository_are_set() {
    let given = |model: &str| KindSettings {
        every_stage: Settings {
            model: Some(model.into()),
            ..Settings::default()
        },
        stages: Default::default(),
    };
    let host = FakeHost::default();
    host.set_settings(None, "change", given("opus"));
    host.set_settings(Some("/r"), "change", given("sonnet"));
    let model = |model: &str| Settings {
        model: Some(model.into()),
        ..Settings::default()
    };
    host.set_every_kind("/r", model("haiku"));
    host.set_stream_settings("work", model("fast"));
    host.set_every_agent(model("any"));
    let in_r = host.settings(&RepositoryName::of_folder("/r"), "change", "work");
    assert_eq!(in_r.kind, given("opus"));
    assert_eq!(in_r.repository, given("sonnet"));
    assert_eq!(in_r.every_kind, model("haiku"));
    assert_eq!(in_r.stream, model("fast"));
    assert_eq!(in_r.every_agent, model("any"));
    assert_eq!(
        host.log.of("settings"),
        vec!["settings /r change work".to_string()]
    );
    let in_s = host.settings(&RepositoryName::of_folder("/s"), "change", "default");
    assert_eq!(in_s.repository, KindSettings::default());
    assert_eq!(in_s.every_kind, Settings::default());
    assert_eq!(in_s.stream, Settings::default());
    assert_eq!(in_s.every_agent, model("any"));
    host.set_settings(None, "change", KindSettings::default());
    host.set_every_kind("/r", Settings::default());
    host.set_stream_settings("work", Settings::default());
    host.set_every_agent(Settings::default());
    assert_eq!(
        host.settings(&RepositoryName::of_folder("/r"), "change", "work"),
        HostSettings {
            repository: given("sonnet"),
            ..HostSettings::default()
        }
    );
    assert_eq!(host.login("HOME").as_deref(), Some("/home/user"));
    host.set_login("ACCOUNT", Some("work"));
    assert_eq!(host.login("ACCOUNT").as_deref(), Some("work"));
    assert_eq!(host.login("NOT_SET"), None);

    let git = FakeGit::new();
    let base = git.init("/r", "main");
    let next = git.commit("/r", "main", &["next.rs"]);
    let kinds = FakeKinds::default();
    kinds.set_settings("/r", "change", given("opus"));
    kinds.set_settings_at("/r", &next, "change", given("sonnet"));
    let settings = |revision: &Revision| match kinds.read_kinds("/r", revision) {
        KindsRead::Read { settings, .. } => settings,
        other => panic!("read-kinds gave {other:?}"),
    };
    assert_eq!(settings(&base)["change"], given("opus"));
    assert_eq!(settings(&next)["change"], given("sonnet"));
}

#[test]
fn the_terminal_holds_recipients_sessions_by_name() {
    let host = Arc::new(FakeHost::default());
    let terminal = FakeTerminal::new(host);
    assert_eq!(terminal.session_state("ops"), None);
    assert_eq!(terminal.send_to("ops", "one"), ToSession::NotFound);
    terminal.add_session("ops", AgentState::Asking);
    assert_eq!(terminal.session_state("ops"), Some(AgentState::Asking));
    terminal.set_session_state("ops", AgentState::Waiting);
    assert_eq!(terminal.send_to("ops", "two"), ToSession::Sent);
    terminal.remove_session("ops");
    assert_eq!(terminal.send_to("ops", "three"), ToSession::NotFound);
    terminal.add_session("ops", AgentState::Working);
    assert_eq!(
        terminal.send_to("ops", "four"),
        ToSession::Refused {
            reason: "the session ops works; nothing was typed".into()
        },
        "a session at work is typed nothing (54, 214)"
    );
    terminal.set_session_state("ops", AgentState::Waiting);
    assert_eq!(terminal.send_to("ops", "four"), ToSession::Sent);
    assert_eq!(terminal.notices("ops"), vec!["two", "four"]);

    let who = identity("code", 1);
    let opened = terminal.open(
        &place_ref(),
        "/state/fix--one",
        &AgentCommand::default(),
        &who,
        &OpenIn::Own,
        Some("madswan/planner"),
    );
    assert!(matches!(opened, Opened::Opened { .. }));
    assert_eq!(
        terminal.session_state("madswan/planner"),
        Some(AgentState::Waiting)
    );
    assert_eq!(terminal.send_to("madswan/planner", "five"), ToSession::Sent);
    assert_eq!(terminal.sent_to(&who), vec!["five"]);
    let second = terminal.open(
        &place_ref(),
        "/state/fix--one",
        &AgentCommand::default(),
        &identity("code", 2),
        &OpenIn::Own,
        Some("madswan/planner"),
    );
    assert!(matches!(second, Opened::Refused { .. }), "{second:?}");
    terminal.kill(&who);
    assert_eq!(terminal.session_state("madswan/planner"), None);
    assert_eq!(
        terminal.send_to("madswan/planner", "six"),
        ToSession::NotFound
    );

    terminal.cannot_send();
    assert!(matches!(
        terminal.send_to("ops", "seven"),
        ToSession::Refused { .. }
    ));
    assert_eq!(terminal.notices("ops"), vec!["two", "four"]);
}

/// A standing agent a source declares for `madswan/planner` is among the
/// host's standing entries until a test takes it away, and each read
/// logged.
#[test]
fn an_entry_set_and_taken_away() {
    let host = FakeHost::default();
    assert!(host.standing().is_empty());
    let planner = StandingAgent {
        source: "acme".into(),
        agent: "madswan-planner".into(),
        session: Some("madswan".into()),
        answers: None,
        answerer: false,
    };
    host.set_standing("madswan/planner", Some(planner.clone()));
    assert_eq!(
        host.standing(),
        BTreeMap::from([("madswan/planner".to_string(), planner)])
    );
    assert_eq!(host.role("madswan/planner"), None, "no run for it");
    host.set_standing("madswan/planner", None);
    assert!(host.standing().is_empty());
    assert_eq!(
        host.log.calls(),
        vec!["standing", "standing", "role madswan/planner", "standing"]
    );
}

/// The fake host scripts what its sources declare of roles: a run, a
/// standing agent and a carried address, each in place of the entry
/// before it and taken away by its own kind alone; an entry that declares
/// nothing, with why; a roles file not read; and each stream's answerer
/// and the answering roles, read from them as the test sets them.
#[test]
fn the_roles_its_sources_declare() {
    let host = FakeHost::default();
    let run = |source: &str, answers: Option<&str>, answerer: bool| RoleRun {
        source: source.into(),
        repository: "/r".into(),
        kind: "turn".into(),
        priority: 5,
        base: None,
        brief: None,
        name: None,
        intent: None,
        intent_brief: None,
        agents: RoleAgents::default(),
        answers: answers.map(str::to_string),
        answerer,
        repositories: Vec::new(),
        kinds: BTreeMap::new(),
    };
    host.set_role(
        "east/planner",
        Some(run("acme", Some("The work's scope."), false)),
    );
    host.set_role("east/operator", Some(run("acme", None, true)));
    host.set_carried(
        "north/design",
        Some(CarriedRole {
            source: "acme".into(),
            answers: Some("A decision the design has not made.".into()),
        }),
    );
    host.refuse_role("east/ops", "acme", "its kind beta/turn is not acme's own");
    host.set_roles_unread("beta", Some(("/state/beta/roles.toml", "is not TOML")));
    assert_eq!(
        host.role("east/planner"),
        Some(run("acme", Some("The work's scope."), false))
    );
    assert!(matches!(
        host.declared("north/design"),
        Ok(RoleEntry::Carried(_))
    ));
    assert_eq!(
        host.declared("east/ops"),
        Err("its kind beta/turn is not acme's own".into())
    );
    assert_eq!(
        host.answerer("east"),
        Some(StreamAnswerer::Stands(DeclaredBy {
            address: "east/operator".into(),
            source: "acme".into(),
        }))
    );
    assert_eq!(host.answerer("west"), None);
    assert_eq!(
        host.answering()
            .into_iter()
            .map(|role| (role.address, role.stream))
            .collect::<Vec<_>>(),
        [
            ("east/planner".to_string(), "east".to_string()),
            ("north/design".to_string(), "north".to_string()),
        ]
    );
    let roles = host.roles();
    assert_eq!(roles.unread["beta"].file, "/state/beta/roles.toml");
    assert_eq!(roles.refused.len(), 1);
    host.set_standing("east/planner", None);
    assert!(
        host.role("east/planner").is_some(),
        "a run kept from a standing agent's taking away"
    );
    host.set_standing(
        "east/planner",
        Some(StandingAgent {
            source: "acme".into(),
            agent: "east-planner".into(),
            session: None,
            answers: None,
            answerer: false,
        }),
    );
    assert_eq!(host.role("east/planner"), None, "the run replaced");
    host.set_carried("north/design", None);
    host.set_roles_unread("beta", None);
    assert!(host.declared("north/design").is_err());
    assert!(host.roles().unread.is_empty());
    assert_eq!(host.log.of("answerer"), ["answerer east", "answerer west"]);
}

/// An agent added, removed and refused: `w-planner` added waiting in `w`
/// is listed there by its name under its key, which a send and a state
/// reach and whose notices are kept; gone once removed; and `w` refused
/// answers not read in the test's words, each asking logged and nothing
/// opened.
#[test]
fn an_agent_added_removed_and_refused() {
    let terminal = FakeTerminal::new(Arc::new(FakeHost::default()));
    assert_eq!(
        terminal.agents_in(Some("w")),
        AgentsIn::Read { agents: vec![] },
        "a part holding none"
    );
    let at = terminal.add_agent(Some("w"), "w-planner", AgentState::Waiting);
    assert_eq!(
        terminal.agents_in(Some("w")),
        AgentsIn::Read {
            agents: vec![NamedAgent {
                name: "w-planner".into(),
                at: at.clone(),
                state: AgentState::Waiting,
            }]
        }
    );
    assert_eq!(
        terminal.agents_in(Some("office")),
        AgentsIn::Read { agents: vec![] },
        "another part's agents are its own"
    );
    assert_eq!(terminal.agents_in(None), AgentsIn::Read { agents: vec![] });
    assert_eq!(terminal.session_state(&at), Some(AgentState::Waiting));
    assert_eq!(terminal.send_to(&at, "an end of fix--one"), ToSession::Sent);
    assert_eq!(terminal.notices(&at), vec!["an end of fix--one"]);
    terminal.set_session_state(&at, AgentState::Asking);
    let AgentsIn::Read { agents } = terminal.agents_in(Some("w")) else {
        panic!("w is read");
    };
    assert_eq!(agents[0].state, AgentState::Asking, "its state as set");

    terminal.remove_agent(&at);
    assert_eq!(
        terminal.agents_in(Some("w")),
        AgentsIn::Read { agents: vec![] }
    );
    assert_eq!(terminal.session_state(&at), None);
    assert_eq!(terminal.send_to(&at, "another"), ToSession::NotFound);

    terminal.refuse_agents_in(Some("w"), "the session w did not answer");
    assert_eq!(
        terminal.agents_in(Some("w")),
        AgentsIn::Unread {
            reason: "the session w did not answer".into()
        }
    );
    let own = terminal.add_agent(None, "planner", AgentState::Working);
    assert!(own.ends_with("@own"), "{own}");
    assert_eq!(
        terminal.agents_in(None),
        AgentsIn::Read {
            agents: vec![NamedAgent {
                name: "planner".into(),
                at: own,
                state: AgentState::Working,
            }]
        },
        "the terminal's own part, read while w is refused"
    );
    assert_eq!(
        terminal.log.of("agents_in"),
        vec![
            "agents_in w",
            "agents_in w",
            "agents_in office",
            "agents_in own",
            "agents_in w",
            "agents_in w",
            "agents_in w",
            "agents_in own",
        ]
    );
    assert_eq!(terminal.log.count("open"), 0, "nothing started");
}

/// Two of one name: `w-planner` added twice in `w` is listed twice, each
/// under its own key, which the core reads as no one agent.
#[test]
fn two_of_one_name() {
    let terminal = FakeTerminal::new(Arc::new(FakeHost::default()));
    let first = terminal.add_agent(Some("w"), "w-planner", AgentState::Waiting);
    let second = terminal.add_agent(Some("w"), "w-planner", AgentState::Working);
    assert_ne!(first, second);
    assert_eq!(
        terminal.agents_in(Some("w")),
        AgentsIn::Read {
            agents: vec![
                NamedAgent {
                    name: "w-planner".into(),
                    at: first.clone(),
                    state: AgentState::Waiting,
                },
                NamedAgent {
                    name: "w-planner".into(),
                    at: second.clone(),
                    state: AgentState::Working,
                },
            ]
        }
    );
    terminal.set_session_state(&second, AgentState::Waiting);
    assert_eq!(terminal.send_to(&second, "one"), ToSession::Sent);
    assert_eq!(terminal.notices(&second), vec!["one"]);
    assert!(
        terminal.notices(&first).is_empty(),
        "each reached by its key"
    );
}

fn attach_command(part: &str) -> Attached {
    Attached::Command {
        command: ViewCommand {
            program: "fake-terminal".into(),
            arguments: vec!["attach".into(), part.into()],
            environment: BTreeMap::new(),
        },
    }
}

/// A scripted attach: the app's view scripted to refuse, a window's
/// command for `work` and then the refusal, each asking logged with its
/// view; and a command of the fake's own for its own session, shown for
/// its app once the script is gone, and either view scripted apart from
/// the other.
#[test]
fn a_scripted_attach() {
    let terminal = FakeTerminal::new(Arc::new(FakeHost::default()));
    let no_app = Attached::Refused {
        reason: "no app".into(),
    };
    terminal.attaches_as(View::App, Some(no_app.clone()));
    assert_eq!(
        terminal.attach(Some("work"), View::Terminal),
        attach_command("work")
    );
    assert_eq!(terminal.attach(Some("work"), View::App), no_app);
    assert_eq!(
        terminal.log.of("attach"),
        vec!["attach work for terminal", "attach work for app"]
    );

    assert_eq!(terminal.attach(None, View::Terminal), attach_command("own"));
    terminal.attaches_as(View::App, None);
    assert_eq!(terminal.attach(Some("work"), View::App), Attached::Shown);
    let no_session = Attached::Refused {
        reason: "the terminal holds no session".into(),
    };
    terminal.attaches_as(View::Terminal, Some(no_session.clone()));
    assert_eq!(terminal.attach(Some("work"), View::Terminal), no_session);
    assert_eq!(terminal.attach(None, View::App), Attached::Shown);
    assert_eq!(
        terminal.log.of("attach")[2..],
        [
            "attach own for terminal",
            "attach work for app",
            "attach work for terminal",
            "attach own for app",
        ]
    );
}

/// A scripted runs: the fake terminal scripted to read `work` running
/// answers it so, and `office`, never scripted, not running, each asking
/// logged and nothing opened; its own part not running as `own`.
#[test]
fn a_scripted_runs() {
    let terminal = FakeTerminal::new(Arc::new(FakeHost::default()));
    terminal.runs_as(
        "work",
        SessionRuns::Runs {
            name: "work".into(),
        },
    );
    assert_eq!(
        terminal.runs(&[Some("work")]),
        vec![SessionRuns::Runs {
            name: "work".into()
        }]
    );
    assert_eq!(
        terminal.runs(&[Some("office")]),
        vec![SessionRuns::NotRunning {
            name: "office".into()
        }]
    );
    assert_eq!(terminal.log.of("runs"), vec!["runs work", "runs office"]);
    assert_eq!(terminal.log.count("open"), 0);
    assert_eq!(
        terminal.runs(&[None]),
        vec![SessionRuns::NotRunning { name: "own".into() }]
    );
    assert_eq!(
        terminal.log.calls(),
        vec!["runs work", "runs office", "runs own"]
    );
}

/// Several parts in one runs: `work`, `office` and its own part asked in
/// one call answer as each does alone, in that order, and the call is
/// logged once.
#[test]
fn several_parts_in_one_runs() {
    let terminal = FakeTerminal::new(Arc::new(FakeHost::default()));
    terminal.runs_as(
        "work",
        SessionRuns::Runs {
            name: "work".into(),
        },
    );
    assert_eq!(
        terminal.runs(&[Some("work"), Some("office"), None]),
        vec![
            SessionRuns::Runs {
                name: "work".into()
            },
            SessionRuns::NotRunning {
                name: "office".into()
            },
            SessionRuns::NotRunning { name: "own".into() },
        ]
    );
    assert_eq!(terminal.log.calls(), vec!["runs work office own"]);
}

/// A scripted window, the fakes' part of it: the window scripted to print
/// `attach work` answers that line for the terminal's command under the
/// title the host declares for `work`, its log naming one show under that
/// title and no window opened; then it opens one and refuses as scripted.
/// The scenario through the core's open is conformance's `open: the fake
/// window scripted to print attach work …`.
#[test]
fn a_scripted_window() {
    let host = Arc::new(FakeHost::default());
    host.set_title("work", Some("Work Agents"));
    let title = host.streams()["work"].title.clone().expect("work's title");
    let terminal = FakeTerminal::new(host);
    let Attached::Command { command } = terminal.attach(Some("work"), View::Terminal) else {
        panic!("the fake terminal answers a command");
    };
    let window = FakeWindow::default();
    let printed = WindowShown::Printed {
        line: "attach work".into(),
    };
    window.answers(Some(printed.clone()));
    assert_eq!(window.show(&command, &title), printed);
    assert_eq!(
        window.log.calls(),
        vec!["show fake-terminal attach work titled Work Agents"]
    );
    assert!(window.windows().is_empty());

    window.answers(None);
    assert_eq!(window.show(&command, &title), WindowShown::Opened);
    assert_eq!(window.windows(), vec![(command.clone(), title.clone())]);
    let refused = WindowShown::Refused {
        reason: "no display".into(),
    };
    window.answers(Some(refused.clone()));
    assert_eq!(window.show(&command, &title), refused);
    assert_eq!(window.windows().len(), 1);
    assert_eq!(window.log.count("show"), 3);
}

/// A scripted title, the fakes' part of it: the fake host's `work` titled
/// as scripted and every other stream with none. The scenario through
/// status is conformance's `streams: the fake host's work scripted with
/// the title Work Agents …`.
#[test]
fn a_scripted_title() {
    let host = FakeHost::default();
    host.set_stream(
        "personal",
        Some(Stream {
            agents: Some(3),
            threshold: Some(60),
            ..Stream::default()
        }),
    );
    host.set_title("work", Some("Work Agents"));
    host.set_title("personal", Some("Personal"));
    host.set_title("personal", None);
    let streams = host.streams();
    assert_eq!(streams["work"].title.as_deref(), Some("Work Agents"));
    assert_eq!(streams["personal"].title, None);
    assert_eq!(streams["personal"].agents, Some(3));
    assert_eq!(streams["personal"].threshold, Some(60));
    assert_eq!(streams[DEFAULT_STREAM].title, None);
}

/// A scripted display: the host's own view `app` and `trial`'s
/// multiplexer `other`, `trial` giving `other` from `stream`, every
/// stream the view `app` from `host`, and every other key the fakes' own
/// from `neither`, each asking logged; then a stream's key over the
/// host's, and the host's over the fakes' own.
#[test]
fn a_scripted_display() {
    let host = FakeHost::default();
    host.set_host_display(None, Some(View::App), None);
    host.set_display("trial", Some("other"), None, None);
    host.set_stream("work", Some(Stream::default()));
    let held = |profile: &str, from| ProfileHeld {
        profile: profile.into(),
        from,
    };
    for name in host.streams().keys() {
        let multiplexer = match name.as_str() {
            "trial" => held("other", NamedBy::Stream),
            _ => held("fake", NamedBy::Neither),
        };
        assert_eq!(
            host.display_for(name),
            StreamDisplay {
                multiplexer,
                view: ViewHeld {
                    view: View::App,
                    from: NamedBy::Host,
                },
                terminal_app: held("fake-window", NamedBy::Neither),
            },
            "{name}'s display"
        );
    }
    assert_eq!(
        host.log.of("display_for"),
        vec![
            "display_for default",
            "display_for trial",
            "display_for work"
        ]
    );

    host.set_host_display(Some("host-terminal"), None, Some("host-window"));
    host.set_display("trial", None, Some(View::Terminal), Some("trial-window"));
    assert_eq!(
        host.display_for("trial"),
        StreamDisplay {
            multiplexer: held("host-terminal", NamedBy::Host),
            view: ViewHeld {
                view: View::Terminal,
                from: NamedBy::Stream,
            },
            terminal_app: held("trial-window", NamedBy::Stream),
        }
    );
    assert_eq!(
        host.display_for("work").view,
        ViewHeld {
            view: View::Terminal,
            from: NamedBy::Neither,
        }
    );
    assert_eq!(
        host.display_for("work").terminal_app,
        held("host-window", NamedBy::Host)
    );
}

/// The fake resolver's terminals and windows by name: none until a test
/// names one, each the very fake it was given, with a log of its own,
/// and a name it holds none for none.
#[test]
fn the_resolver_holds_terminals_and_windows_by_name() {
    let resolver = FakeResolver::new(Arc::new(FakeKinds::default()));
    assert!(resolver.terminal("fake").is_none());
    assert!(resolver.window("fake-window").is_none());
    let host = Arc::new(FakeHost::default());
    let own = Arc::new(FakeTerminal::new(host.clone()));
    let other = Arc::new(FakeTerminal::new(host));
    let window = Arc::new(FakeWindow::default());
    resolver.with_terminal("fake", own.clone());
    resolver.with_terminal("other", other.clone());
    resolver.with_window("fake-window", window.clone());

    let Attached::Command { command } = resolver
        .terminal("other")
        .expect("the terminal other")
        .attach(Some("work"), View::Terminal)
    else {
        panic!("the fake terminal answers a command");
    };
    let shown = resolver
        .window("fake-window")
        .expect("the window fake-window")
        .show(&command, "Work Agents");
    assert_eq!(shown, WindowShown::Opened);
    assert_eq!(other.log.of("attach"), vec!["attach work for terminal"]);
    assert!(own.log.calls().is_empty());
    assert_eq!(window.windows(), vec![(command, "Work Agents".to_string())]);
    assert_eq!(resolver.terminal_profiles(), vec!["fake", "other"]);
    assert_eq!(resolver.window_profiles(), vec!["fake-window"]);
    assert!(resolver.terminal("cmux").is_none());
    assert!(resolver.window("kitty").is_none());
}

/// The host's streams and pools: a stream's pool and the host's, each
/// with where it came from, and the streams declared, `default` among
/// them, as the configuration stands when asked.
#[test]
fn a_streams_pool_and_the_hosts() {
    let host = FakeHost::default();
    assert_eq!(
        host.streams().keys().collect::<Vec<_>>(),
        vec!["default"],
        "default stands with nothing declared"
    );
    let pool = Pool {
        strategy: Strategy::FillFirst,
        threshold: None,
        accounts: vec![Account {
            name: "work-1".into(),
            program: "agent".into(),
            env: BTreeMap::from([("AGENT_HOME".into(), "/scratch/work-1".into())]),
            agents: Some(4),
            usage: None,
        }],
    };
    host.set_pool("work", Some(pool.clone()));
    host.set_stream(
        "work",
        Some(Stream {
            agents: Some(5),
            priority: 10,
            pool: Some("work".into()),
            ..Stream::default()
        }),
    );
    host.set_stream("personal", Some(Stream::default()));
    host.set_host_pool(Some("personal"));
    assert_eq!(
        host.streams().keys().collect::<Vec<_>>(),
        vec!["default", "personal", "work"]
    );
    assert_eq!(
        host.pool_for("work"),
        Some(PoolNamed {
            name: "work".into(),
            from: PoolFrom::Stream,
        })
    );
    for stream in ["personal", "default"] {
        assert_eq!(
            host.pool_for(stream),
            Some(PoolNamed {
                name: "personal".into(),
                from: PoolFrom::Host,
            })
        );
    }
    assert_eq!(host.pool("work"), Some(pool));
    host.set_host_pool(None);
    assert_eq!(host.pool_for("default"), None, "read as it stands now");
}

/// The host's own reading of an account as a test scripts it by its
/// path, or why there is none; a path no test scripted is a missing file,
/// and each read is logged with its path
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
#[test]
fn the_hosts_reading_by_its_path() {
    let host = FakeHost::default();
    let read = HostUsage {
        read_at: 54_000,
        windows: vec![UsageWindow {
            name: "7-day".into(),
            used: 10_000,
            resets_at: Some(313_200),
        }],
    };
    host.set_usage("/home/user/usage/work-1.json", Ok(read.clone()));
    host.set_usage(
        "/home/user/usage/work-2.json",
        Err("the file is not JSON: expected value".into()),
    );
    assert_eq!(host.usage("/home/user/usage/work-1.json"), Ok(read));
    assert_eq!(
        host.usage("/home/user/usage/work-2.json"),
        Err("the file is not JSON: expected value".to_string())
    );
    assert_eq!(
        host.usage("/home/user/usage/work-3.json"),
        Err("the file is missing".to_string())
    );
    assert_eq!(
        host.log.of("usage"),
        vec![
            "usage /home/user/usage/work-1.json",
            "usage /home/user/usage/work-2.json",
            "usage /home/user/usage/work-3.json",
        ]
    );
}

/// The fake host's selectors, read in the host's one order: the
/// repository and kind, the kind, then the repository, a repository's
/// selector giving a label too, each value with the selector that gave
/// it (the-hosts-selectors-give-a-places-stream-and-label-in-one-order).
#[test]
fn the_fake_hosts_selectors_in_the_hosts_order() {
    let host = FakeHost::default();
    host.name_stream(None, Some("chore"), Some("personal"));
    host.name_stream(Some("/r"), None, Some("work"));
    host.name_label(Some("/r"), None, Some("planning"));
    host.name_label(Some("/r"), Some("fix"), Some("construction"));
    let r = RepositoryName::of_folder("/r");
    let at = |repository: Option<&str>, kind: Option<&str>| {
        Some(SelectorMatch {
            repository: repository.map(str::to_string),
            kind: kind.map(str::to_string),
        })
    };
    assert_eq!(
        host.stream_for(&r, "chore"),
        Some(StreamHeld {
            name: "personal".into(),
            from: StreamFrom::HostKind,
            selector: at(None, Some("chore")),
            control: None,
        })
    );
    assert_eq!(
        host.label_for(&r, "chore"),
        Some(LabelHeld {
            name: "planning".into(),
            from: LabelFrom::HostRepository,
            selector: at(Some("/r"), None),
        })
    );
    assert_eq!(
        host.stream_for(&r, "fix"),
        Some(StreamHeld {
            name: "work".into(),
            from: StreamFrom::HostRepository,
            selector: at(Some("/r"), None),
            control: None,
        })
    );
    assert_eq!(
        host.label_for(&r, "fix"),
        Some(LabelHeld {
            name: "construction".into(),
            from: LabelFrom::HostRepositoryKind,
            selector: at(Some("/r"), Some("fix")),
        })
    );
    let s = RepositoryName::of_folder("/s");
    assert_eq!(
        host.stream_for(&s, "chore").map(|held| held.from),
        Some(StreamFrom::HostKind)
    );
    assert_eq!(host.label_for(&s, "chore"), None);
    host.name_label(Some("/r"), Some("fix"), None);
    assert_eq!(
        host.label_for(&r, "fix").map(|held| held.from),
        Some(LabelFrom::HostRepository),
        "the selector gone once it gives nothing"
    );
    let acme = RepositoryName {
        address: Some("acme/acme".into()),
        folder: "/r".into(),
    };
    host.name_stream(Some("acme/acme"), None, Some("nightly"));
    assert_eq!(
        host.stream_for(&acme, "fix"),
        Some(StreamHeld {
            name: "nightly".into(),
            from: StreamFrom::HostRepository,
            selector: at(Some("acme/acme"), None),
            control: None,
        }),
        "the address's selectors over the folder's"
    );
    assert_eq!(host.label_for(&acme, "fix"), None);
}

/// A one-stage kind `name` at `version`.
fn kind_at(name: &str, version: u32) -> Kind {
    Kind {
        name: name.into(),
        version,
        branch_prefix: name.into(),
        starts_unready: false,
        lands: true,
        agents: KindSettings::default(),
        stages: vec![],
        label: None,
        fix: None,
        fix_limit: None,
        lands_as: None,
        statechart: None,
    }
}

fn hash_of(digit: char) -> String {
    format!("sha256:{}", digit.to_string().repeat(64))
}

fn lock_entry(name: &str, version: u32, hash: &str) -> LockEntry {
    LockEntry {
        kind: kind_identity("acme", name, version),
        hash: hash.into(),
    }
}

#[test]
fn a_kinds_name_is_read_as_written_or_refused_as_scripted() {
    let kinds = FakeKinds::default();
    assert_eq!(
        kinds.read_named("acme/review@2"),
        Ok(KindNamed {
            source: Some("acme".into()),
            name: "review".into(),
            version: Some(2),
            spelled: "acme/review@2".into(),
        })
    );
    assert_eq!(
        kinds.read_named("review"),
        Ok(KindNamed {
            source: None,
            name: "review".into(),
            version: None,
            spelled: "review".into(),
        })
    );
    for text in ["acme/", "review@0", "review@x", "a/b/c"] {
        assert!(kinds.read_named(text).is_err(), "`{text}` read");
    }
    kinds.unreadable_named("review", "scripted");
    assert_eq!(kinds.read_named("review"), Err("scripted".into()));
    assert_eq!(
        kinds.log.of("read_named"),
        [
            "read_named acme/review@2",
            "read_named review",
            "read_named acme/",
            "read_named review@0",
            "read_named review@x",
            "read_named a/b/c",
            "read_named review",
        ]
    );
}

#[test]
fn flumes_own_are_packages_at_a_stand_in_hash_or_as_scripted() {
    let kinds = FakeKinds::default();
    kinds.set_own(vec![kind_at("fix", 1), kind_at("change", 2)]);
    let own = kinds.flumes_own();
    assert_eq!(
        own.iter()
            .map(|package| package.identity.spelled.as_str())
            .collect::<Vec<_>>(),
        ["flume/fix@1", "flume/change@2"]
    );
    assert!(own
        .iter()
        .all(|package| package.hash.starts_with("sha256:")
            && package.hash.len() == "sha256:".len() + 64));
    assert_ne!(own[0].hash, own[1].hash, "two kinds at one stand-in hash");
    kinds.set_own(vec![kind_at("fix", 1)]);
    assert_eq!(
        kinds.flumes_own()[0].hash,
        own[0].hash,
        "one kind's hash moved"
    );
    kinds.set_own_packages(vec![packaged(
        "flume",
        kind_at("fix", 1),
        Some(&hash_of('f')),
    )]);
    assert_eq!(kinds.flumes_own()[0].hash, hash_of('f'));
    assert_eq!(kinds.log.count("flumes_own"), 3);
}

#[test]
fn a_sources_packages_are_scripted_by_its_directory() {
    let kinds = FakeKinds::default();
    kinds.set_package("/kinds/acme", kind_at("review", 2), &hash_of('2'));
    kinds.set_package("/kinds/acme", kind_at("review", 1), &hash_of('1'));
    kinds.refuse_package(
        "/kinds/acme",
        "lint",
        1,
        "kinds.lint.env: no declaration gives one",
    );
    assert_eq!(
        kinds.read_source("acme", "/kinds/acme"),
        SourceRead::Read {
            kinds: vec![
                kind_identity("acme", "lint", 1),
                kind_identity("acme", "review", 1),
                kind_identity("acme", "review", 2),
            ],
        },
        "every package by identity, the refused one among them"
    );
    assert_eq!(
        kinds.read_package("acme", "/kinds/acme", "review", 2),
        PackageRead::Read {
            package: Box::new(Packaged {
                dir: Some(package_dir("/kinds/acme", "review", 2)),
                ..packaged("acme", kind_at("review", 2), Some(&hash_of('2')))
            }),
        },
        "the package with its directory as read"
    );
    assert_eq!(
        kinds.read_package("acme", "/kinds/acme", "lint", 1),
        PackageRead::CouldNotRead {
            reason: "kinds.lint.env: no declaration gives one".into(),
        }
    );
    assert!(matches!(
        kinds.read_package("acme", "/kinds/acme", "review", 3),
        PackageRead::CouldNotRead { reason } if reason.contains("review@3")
    ));
    kinds.set_package("/kinds/acme", kind_at("review", 2), &hash_of('3'));
    assert!(
        matches!(
            kinds.read_package("acme", "/kinds/acme", "review", 2),
            PackageRead::Read { package } if package.hash == hash_of('3')
        ),
        "a package scripted again at another hash"
    );
    kinds.remove_package("/kinds/acme", "review", 1);
    assert!(matches!(
        kinds.read_source("acme", "/kinds/acme"),
        SourceRead::Read { kinds } if kinds.len() == 2
    ));
    assert!(matches!(
        kinds.read_source("beta", "/kinds/beta"),
        SourceRead::CouldNotRead { reason } if reason.contains("/kinds/beta")
    ));
    kinds.unreadable_source("/kinds/acme", "permission denied");
    assert_eq!(
        kinds.read_source("acme", "/kinds/acme"),
        SourceRead::CouldNotRead {
            reason: "permission denied".into(),
        }
    );
    assert_eq!(
        kinds.read_package("acme", "/kinds/acme", "review", 2),
        PackageRead::CouldNotRead {
            reason: "permission denied".into(),
        }
    );
    assert_eq!(
        kinds.log.of("read_source")[0],
        "read_source acme /kinds/acme"
    );
    assert_eq!(
        kinds.log.of("read_package")[0],
        "read_package acme /kinds/acme review@2"
    );
}

#[test]
fn the_repositorys_lock_is_scripted_at_a_revision_or_every_revision() {
    let git = FakeGit::new();
    let first = git.init("/r", "main");
    let second = git.commit("/r", "main", &["x"]);
    let third = git.commit("/r", "main", &["y"]);
    let kinds = FakeKinds::default();
    assert_eq!(kinds.read_lock_at("/r", &first), LockRead::None);
    kinds.set_lock("/r", vec![lock_entry("review", 1, &hash_of('1'))]);
    kinds.set_lock_at("/r", &second, vec![]);
    kinds.unreadable_lock_at("/r", &third, "kinds: must be an array of tables");
    assert_eq!(
        kinds.read_lock_at("/r", &first),
        LockRead::Read {
            entries: vec![lock_entry("review", 1, &hash_of('1'))],
        }
    );
    assert_eq!(
        kinds.read_lock_at("/r", &second),
        LockRead::Read { entries: vec![] }
    );
    assert_eq!(
        kinds.read_lock_at("/r", &third),
        LockRead::CouldNotRead {
            reason: "kinds: must be an array of tables".into(),
        }
    );
    assert_eq!(
        kinds.log.of("read_lock_at")[0],
        format!("read_lock_at /r {first}")
    );
}

#[test]
fn a_lock_on_disk_is_scripted_and_a_lock_written_replaces_it() {
    let kinds = FakeKinds::default();
    let host_lock = "/config/flume/flume.lock";
    assert_eq!(kinds.read_lock_file(host_lock), LockRead::None);
    kinds.set_lock_file(host_lock, vec![lock_entry("review", 1, &hash_of('1'))]);
    assert_eq!(
        kinds.read_lock_file(host_lock),
        LockRead::Read {
            entries: vec![lock_entry("review", 1, &hash_of('1'))],
        }
    );
    let written = [
        lock_entry("review", 2, &hash_of('2')),
        lock_entry("lint", 1, &hash_of('3')),
    ];
    kinds.write_lock(host_lock, &written).expect("written");
    assert_eq!(
        kinds.read_lock_file(host_lock),
        LockRead::Read {
            entries: vec![written[1].clone(), written[0].clone()],
        },
        "written whole, in identity order"
    );
    assert_eq!(
        kinds.log.of("write_lock"),
        [format!(
            "write_lock {host_lock} acme/review@2={},acme/lint@1={}",
            hash_of('2'),
            hash_of('3')
        )]
    );
    kinds.unwritable_lock(host_lock, "read-only");
    assert_eq!(kinds.write_lock(host_lock, &[]), Err("read-only".into()));
    assert!(
        matches!(
            kinds.read_lock_file(host_lock),
            LockRead::Read { entries } if entries.len() == 2
        ),
        "a write that failed left the lock as it was"
    );
    kinds.unreadable_lock_file("/bad.lock", "not TOML");
    assert_eq!(
        kinds.read_lock_file("/bad.lock"),
        LockRead::CouldNotRead {
            reason: "not TOML".into(),
        }
    );
}

#[test]
fn the_hosts_sources_are_scripted() {
    let host = FakeHost::default();
    assert!(
        host.sources().is_empty(),
        "a host with no sources directory"
    );
    host.set_source("acme", "/kinds/acme");
    host.faulty_source("bad", "it gives no kinds_dir");
    let sources = host.sources();
    assert_eq!(
        sources.get("acme"),
        Some(&HostSource {
            file: source_file("acme"),
            read: HostSourceRead::Read {
                kinds_dir: "/kinds/acme".into(),
                roles: None,
            },
        })
    );
    assert_eq!(
        sources.get("bad"),
        Some(&HostSource {
            file: format!("{SOURCES}/bad.toml"),
            read: HostSourceRead::CouldNotRead {
                reason: "it gives no kinds_dir".into(),
            },
        })
    );
    host.set_source("acme", "/kinds/acme-2");
    assert!(
        matches!(
            &host.sources()["acme"].read,
            HostSourceRead::Read { kinds_dir, .. } if kinds_dir == "/kinds/acme-2"
        ),
        "a file renamed over another"
    );
    host.remove_source("bad");
    assert_eq!(host.sources().keys().collect::<Vec<_>>(), ["acme"]);
    assert_eq!(host.log.count("sources"), 4);
    assert_eq!(
        (host.sources_dir(), host.kinds_lock()),
        (Some(SOURCES.to_string()), Some(HOST_LOCK.to_string())),
        "where the sources' files and the host's lock lie"
    );
}

#[test]
fn a_declarations_identity_and_the_repositorys_files() {
    let kinds = FakeKinds::default();
    assert_eq!(
        kinds.identity_of("repo", "bump", 2),
        Ok(kind_identity("repo", "bump", 2))
    );
    assert_eq!(
        kinds.log.of("identity_of"),
        vec!["identity_of repo bump@2".to_string()]
    );
    assert_eq!(
        (kinds.declaration_path(), kinds.lock_path()),
        (
            Some(".config/flume.toml".to_string()),
            Some(".config/flume.lock".to_string())
        )
    );
}

/// A one-stage kind of the name given, which declares no label.
fn kind_named(name: &str) -> Kind {
    Kind {
        name: name.into(),
        version: 1,
        branch_prefix: name.into(),
        starts_unready: false,
        lands: true,
        agents: KindSettings::default(),
        stages: vec![],
        label: None,
        fix: None,
        fix_limit: None,
        lands_as: None,
        statechart: None,
    }
}

/// Where an agent opens: the fake terminal asked to open one agent beside
/// the pane `operator`, one in the session `work` and one in its own logs
/// each where it was asked, and answers each the same.
#[test]
fn the_terminal_logs_where_each_agent_opens() {
    let terminal = FakeTerminal::new(Arc::new(FakeHost::default()));
    let at = [
        OpenIn::Beside {
            pane: "operator".into(),
        },
        OpenIn::Session {
            name: "work".into(),
        },
        OpenIn::Own,
    ];
    let mut answers = vec![];
    for (n, at) in at.iter().enumerate() {
        let who = identity("code", n as u32 + 1);
        answers.push(terminal.open(
            &place_ref(),
            "/state/fix--one",
            &AgentCommand::default(),
            &who,
            at,
            None,
        ));
        assert_eq!(terminal.opened_at(&who).as_ref(), Some(at));
    }
    assert_eq!(
        terminal.log.of("at"),
        vec![
            format!("at {} beside operator", identity("code", 1)),
            format!("at {} in session work", identity("code", 2)),
            format!("at {} in own", identity("code", 3)),
        ],
        "where each open was asked"
    );
    assert_eq!(
        terminal.log.of("open"),
        (1..=3)
            .map(|n| format!("open {} /r/places/fix--one", identity("code", n)))
            .collect::<Vec<_>>(),
        "each open logged as before"
    );
    assert!(
        answers.iter().all(|answer| *answer == answers[0]),
        "{answers:?}"
    );
    assert_eq!(
        terminal.beside(&identity("code", 1)).as_deref(),
        Some("operator")
    );
    assert_eq!(terminal.beside(&identity("code", 2)), None);
}

/// A workspace per session and base: an agent opened in a session makes
/// its place's tab in its base's workspace there; `shown_at` names the
/// tab and workspace of the live agent's session and each of the base's
/// workspaces in `bases`; a tidy closes the place's tab in each session,
/// and each workspace it leaves empty, keeping one a person's pane holds
/// (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
#[test]
fn a_workspace_per_session_and_base() {
    let terminal = FakeTerminal::new(Arc::new(FakeHost::default()));
    let open = |start, at: OpenIn| {
        terminal.open(
            &place_ref(),
            "/state/fix--one",
            &AgentCommand::default(),
            &identity("code", start),
            &at,
            None,
        )
    };
    open(1, OpenIn::Own);
    terminal.kill(&identity("code", 1));
    open(
        2,
        OpenIn::Session {
            name: "work".into(),
        },
    );
    assert_eq!(
        terminal.made(),
        (
            vec!["/r/places/fix--one".to_string(); 2],
            vec!["r main".to_string(), "r main in work".to_string()],
        )
    );
    assert_eq!(
        terminal.tabs_of(&place_ref()),
        vec![None, Some("work".to_string())]
    );
    let live = identity("code", 2);
    assert_eq!(
        terminal.shown_at(&place_ref(), Some(&live)),
        ShownAt {
            place: Some("tab fix--one in work".into()),
            agent: Some(format!("pane {live}")),
            base: Some("workspace r main in work".into()),
            bases: vec!["workspace r main".into(), "workspace r main in work".into()],
        }
    );
    assert_eq!(
        terminal.shown_at(&place_ref(), None).place.as_deref(),
        Some("tab fix--one in work"),
        "the newest tab where no agent is named"
    );
    terminal.person_pane_in(Some("work"), &place_ref(), "w4:p1");
    let tidy = terminal.tidy(&place_ref());
    assert_eq!(
        tidy,
        TerminalTidy {
            closed: vec![
                "the tab fix--one".into(),
                "the tab fix--one in work".into(),
                "the workspace r main".into(),
            ],
            kept: vec!["the workspace r main in work, held by the pane w4:p1".into()],
        }
    );
    assert_eq!(
        terminal.kept(),
        vec!["the workspace r main in work, held by the pane w4:p1".to_string()]
    );
    assert_eq!(
        terminal.made(),
        (vec![], vec!["r main in work".to_string()])
    );
}

/// A scripted session: the fake host gives `work` the session `office`,
/// and a fix's agent of `work` opened in the session its stream names is
/// logged opened in `office`.
#[test]
fn a_scripted_session() {
    let host = Arc::new(FakeHost::default());
    host.set_stream_session("work", Some("office"));
    let terminal = FakeTerminal::new(host.clone());
    let session = host
        .streams()
        .get("work")
        .and_then(|stream| stream.session.clone())
        .expect("work's session");
    let who = identity("code", 1);
    terminal.open(
        &place_ref(),
        "/state/fix--one",
        &AgentCommand::default(),
        &who,
        &OpenIn::Session { name: session },
        None,
    );
    assert_eq!(
        terminal.log.of("at"),
        vec![format!("at {who} in session office")]
    );
    assert_eq!(terminal.tabs_of(&place_ref()), vec![Some("office".into())]);
    host.set_stream_session("work", None);
    assert_eq!(
        host.streams()["work"].session,
        None,
        "read as it stands now"
    );
}

/// The fake host's sessions for a stream's kinds and their stages, each
/// table's other keys kept, as the test scripts them and as they stand
/// when asked.
#[test]
fn a_streams_sessions_for_its_kinds_and_stages_are_scripted() {
    let host = FakeHost::default();
    let research = KindSessions {
        session: Some("work-design".into()),
        ..KindSessions::default()
    };
    let release = KindSessions {
        stages: BTreeMap::from([(
            "review".to_string(),
            StageSession {
                session: Some("work-design".into()),
                unknown: vec![],
            },
        )]),
        ..KindSessions::default()
    };
    let plan = KindSessions {
        session: Some("work-plan".into()),
        unknown: vec!["label".into()],
        ..KindSessions::default()
    };
    host.set_kind_sessions("work", "research", Some(research.clone()));
    host.set_kind_sessions("work", "release", Some(release.clone()));
    host.set_kind_sessions("work", "plan", Some(plan.clone()));
    assert_eq!(
        host.streams()["work"].kinds,
        BTreeMap::from([
            ("plan".to_string(), plan),
            ("release".to_string(), release),
            ("research".to_string(), research),
        ])
    );
    assert_eq!(host.streams()["work"].session, None, "work's own unnamed");
    host.set_kind_sessions("work", "plan", None);
    assert!(
        !host.streams()["work"].kinds.contains_key("plan"),
        "read as it stands now"
    );
}

/// A scripted label: the fake kinds give `deploy` the label `operation`
/// wherever it is read, and with the fake host giving none, a deploy
/// place's label is `operation` from `kind`.
#[test]
fn a_scripted_label() {
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    let kinds = FakeKinds::default();
    kinds.set_kinds("/r", vec![kind_named("deploy"), kind_named("fix")]);
    kinds.set_own(vec![kind_named("deploy")]);
    kinds.set_label("deploy", Some("operation"));
    let KindsRead::Read { kinds: read, .. } = kinds.read_kinds("/r", &base) else {
        panic!("the kinds were not read");
    };
    let labels: Vec<Option<&str>> = read.iter().map(|kind| kind.label.as_deref()).collect();
    assert_eq!(labels, vec![Some("operation"), None]);
    assert_eq!(
        kinds.flumes_own()[0].kind.label.as_deref(),
        Some("operation")
    );
    let host = FakeHost::default();
    assert_eq!(
        host.label_for(&RepositoryName::of_folder("/r"), "deploy"),
        None
    );
    let label = host
        .label_for(&RepositoryName::of_folder("/r"), "deploy")
        .or_else(|| {
            read[0].label.clone().map(|name| LabelHeld {
                name,
                from: LabelFrom::Kind,
                selector: None,
            })
        });
    assert_eq!(
        label,
        Some(LabelHeld {
            name: "operation".into(),
            from: LabelFrom::Kind,
            selector: None,
        })
    );
    kinds.set_label("deploy", None);
    assert_eq!(kinds.flumes_own()[0].kind.label, None, "as it was set");
}

/// The fake host's streams' shares, and its configuration's values with
/// their layers, its local layer's state and the keys passed over, each
/// as scripted when asked.
#[test]
fn the_hosts_shares_and_layers_are_scripted() {
    let host = FakeHost::default();
    let share = Share {
        owed: 2,
        reserved: 1,
        unknown: vec![],
    };
    host.set_share("work", "operation", Some(share.clone()));
    host.set_share("work", "construction", Some(Share::default()));
    host.set_share("work", "construction", None);
    assert_eq!(
        host.streams()["work"].labels,
        BTreeMap::from([("operation".to_string(), share)])
    );

    assert_eq!(host.configuration(), HostConfiguration::default());
    host.set_value("streams.work.agents", "6", ConfigLayer::Managed);
    host.set_value("streams.work.agents", "3", ConfigLayer::Local);
    host.set_value("streams.work.pool", "\"work\"", ConfigLayer::Managed);
    let values = host.configuration().values;
    assert_eq!(
        values
            .iter()
            .map(|value| (value.key.as_str(), value.value.as_str(), value.layer))
            .collect::<Vec<_>>(),
        vec![
            ("streams.work.agents", "3", ConfigLayer::Local),
            ("streams.work.pool", "\"work\"", ConfigLayer::Managed),
        ]
    );
    let configuration = HostConfiguration {
        local: LocalLayer::NotTaken {
            keys: vec!["pools.work".into()],
            fault: None,
        },
        values,
        passed_over: vec![PinnedKey {
            key: "streams.work.agents".into(),
            pin: "streams.work.agents".into(),
        }],
        left_out: None,
    };
    host.set_configuration(configuration.clone());
    assert_eq!(host.configuration(), configuration);
    assert_eq!(host.log.count("configuration"), 3);
}

#[test]
fn shows_clues_in_the_log() {
    // Show's clues in the log: the fake terminal logs the place, its stage
    // and state, its line's short form and its base's count, and keeps the
    // clues as given.
    let terminal = FakeTerminal::new(Arc::new(FakeHost::default()));
    let clues = Clues {
        stage: "code 1/2".into(),
        state: "working".into(),
        agent: Some(identity("code", 1)),
        base: BaseCount {
            running: 1,
            ..BaseCount::default()
        },
        line: "code 1/2 · run 1 · tasks 2/5 · working".into(),
    };
    assert_eq!(terminal.show(&place_ref(), &clues), Shown::Shown);
    assert_eq!(
        terminal.log.of("show"),
        vec![
            "show /r/places/fix--one code 1/2 · working; code 1/2 · run 1 · tasks 2/5 · working; \
             1 running · 0 asking · 0 waiting on caller · 0 stalled"
                .to_string()
        ]
    );
    assert_eq!(
        terminal.shown(),
        vec![("/r/places/fix--one".to_string(), clues)]
    );
}

#[test]
fn a_fake_terminal_that_hands_no_words() {
    // Scripted to hand no words to a running agent, it says it cannot, and
    // a send to it is refused with nothing typed.
    let host = Arc::new(FakeHost::default());
    let terminal = FakeTerminal::new(host);
    assert!(terminal.sends(), "a fake terminal sends unless scripted");
    let who = identity("code", 1);
    terminal.open(
        &place_ref(),
        "/state/fix--one",
        &AgentCommand::default(),
        &who,
        &OpenIn::Own,
        None,
    );
    terminal.cannot_send();
    assert!(!terminal.sends());
    assert!(matches!(
        terminal.send(&who, "notes.md"),
        Sent::Refused { .. }
    ));
    assert!(terminal.sent_to(&who).is_empty(), "words were sent");
    assert_eq!(
        terminal.typed(&who),
        Some((String::new(), 0)),
        "words typed"
    );
    assert!(
        !terminal.log.calls().iter().any(|call| call == "sends"),
        "asking whether it sends asks nothing"
    );
}

#[test]
fn a_fake_agents_session_ended_after_its_stop_short() {
    // Scripted to end its session after a stop-short, the agent reads
    // stopped and its session ended from then on; one not so scripted
    // reads as it did.
    let host = Arc::new(FakeHost::default());
    let terminal = Arc::new(FakeTerminal::new(host.clone()));
    let agent = FakeAgent::new(terminal.clone());
    let folder = "/state/fix--one";
    let (asking, other) = (identity("code", 1), identity("review", 1));
    for who in [&asking, &other] {
        terminal.open(
            &place_ref(),
            folder,
            &AgentCommand::default(),
            who,
            &OpenIn::Own,
            None,
        );
        terminal.set_state(who, AgentState::Waiting);
    }
    agent.ends_after_stop_short(&asking);
    assert_eq!(terminal.state(&asking), AgentState::Waiting, "before");
    agent.stopped_short(&asking);
    agent.stopped_short(&other);
    host.advance(3600);
    assert_eq!(terminal.state(&asking), AgentState::Stopped);
    assert_eq!(terminal.state(&other), AgentState::Waiting);
    let ended: Vec<String> = agent
        .log
        .calls()
        .into_iter()
        .filter(|call| call.starts_with("session ended"))
        .collect();
    assert_eq!(ended, vec![format!("session ended {asking}")]);
}

#[test]
fn the_fake_telemetry_keeps_every_signal_in_order() {
    // It sends nothing until a test sets what it sends, and keeps every
    // signal it is handed, in order, whatever it sends; the fake host
    // scripts `[telemetry]`, and the fake agent a conversation.
    let telemetry = FakeTelemetry::default();
    assert_eq!(telemetry.sends(), Sends::default());
    let record = |event: &str| Signal::Record {
        trace: "t".into(),
        span: "s".into(),
        at: 1,
        event: event.into(),
        attributes: Attributes::new(),
    };
    telemetry.send(record("start"));
    telemetry.send(Signal::Warning {
        at: 2,
        words: "a teardown failed".into(),
    });
    telemetry.set_sends(Sends {
        traces: true,
        ..Sends::default()
    });
    assert!(telemetry.sends().traces && !telemetry.sends().metrics);
    let span = Signal::Span {
        trace: "t".into(),
        span: "s".into(),
        parent: None,
        name: "code".into(),
        from: 1,
        to: 3,
        attributes: Attributes::new(),
    };
    telemetry.send(span.clone());
    telemetry.send(record("end"));
    assert_eq!(
        telemetry.signals(),
        vec![
            record("start"),
            Signal::Warning {
                at: 2,
                words: "a teardown failed".into(),
            },
            span.clone(),
            record("end"),
        ]
    );
    assert_eq!(telemetry.spans(), vec![span]);
    assert_eq!(telemetry.events(), vec!["start", "end"]);
    telemetry.clear();
    assert!(telemetry.signals().is_empty());

    let host = FakeHost::default();
    assert_eq!(host.telemetry(), None);
    let table = TelemetryTable {
        send: true,
        collector: Some("http://localhost:4318".into()),
        ..TelemetryTable::default()
    };
    host.set_telemetry(Some(table.clone()));
    assert_eq!(host.telemetry(), Some(table));

    let agent = FakeAgent::new(Arc::new(FakeTerminal::new(Arc::new(FakeHost::default()))));
    let who = identity("code", 1);
    assert_eq!(agent.conversation("/r/places/fix--one", &who), None);
    agent.set_session(&who, "s-0");
    assert_eq!(
        agent.conversation("/r/places/fix--one", &who).as_deref(),
        Some("s-0")
    );
    agent.set_conversation(&who, Some("s-1"));
    assert_eq!(
        agent.conversation("/r/places/fix--one", &who).as_deref(),
        Some("s-1")
    );
    assert!(agent.log.calls().is_empty(), "read by no logged call");
}

/// A statechart kind's held text, one region of a stage running the
/// template `stage`.
const CHART_TEXT: &str = r#"[kinds.review]
title = "Review"
lands = true

[kinds.review.regions.main]
initial = "work"

[kinds.review.regions.main.states.work]
machine = "stage"
params = { agents = [{}], deliverables = ["commits"], prompt = "prompts/work.md" }
transitions = [{ when = { final = "passed" }, to = "done" }]

[kinds.review.regions.main.states.done]
final = true
"#;

/// A template `stage` of one region, final once it ends.
const TEMPLATE_TEXT: &str = r#"[kinds.stage]
title = "A stage"

[kinds.stage.regions.run]
initial = "working"

[kinds.stage.regions.run.states.working]
transitions = [{ when = { ev = "stage.end", is = "passed" }, to = "passed" }]

[kinds.stage.regions.run.states.passed]
final = true
"#;

#[test]
fn the_fake_kinds_reads_a_held_statechart() {
    // A statechart kind scripted as the seam's kind with its text reads
    // back through weir's crate as the kinds profile reads it, with the
    // template `stage`; a text that is none refused.
    let kinds = FakeKinds::default();
    let statechart = KindStatechart {
        title: "Review".into(),
        text: CHART_TEXT.into(),
        stages: BTreeMap::new(),
    };
    let review = Kind {
        name: "review".into(),
        version: 1,
        branch_prefix: "review".into(),
        starts_unready: false,
        lands: true,
        agents: KindSettings::default(),
        stages: vec![],
        label: None,
        fix: None,
        fix_limit: None,
        lands_as: None,
        statechart: Some(statechart.clone()),
    };
    kinds.set_kinds("/r", vec![review.clone()]);
    let KindsRead::Read { kinds: read, .. } = kinds.read_kinds("/r", &flume_fakes::commit(1))
    else {
        panic!("the scripted kinds did not read");
    };
    assert_eq!(read, vec![review]);
    let charts = kinds
        .read_statechart(&statechart, TEMPLATE_TEXT)
        .expect("read back");
    let declared = weir_kinds::read_kinds(CHART_TEXT).expect("the text reads");
    assert_eq!(charts.chart, declared.statecharts["review"].statechart);
    assert_eq!(charts.templates.keys().collect::<Vec<_>>(), vec!["stage"]);
    assert_eq!(
        kinds.read_statechart(&statechart, TEMPLATE_TEXT),
        Ok(charts),
        "the same texts read back the same"
    );
    let words = kinds
        .read_statechart(&statechart, "[kinds.stage")
        .expect_err("an unreadable template read");
    assert!(words.contains("the templates' text"), "{words}");
}

/// A place's launch, valid by its schema.
fn launched(place: &str) -> flume_seams::Event {
    flume_seams::Event::read(
        "v3.PlaceLaunched",
        serde_json::json!({
            "place": place, "lease": null, "name": "store-drives", "kind": "flume/fix@2",
            "repository": "madswan/atlas", "branch": "fix/store-drives", "base": "main",
            "launched_at": "2026-11-30T09:15:00Z", "stream": "work", "priority": 5
        }),
    )
    .expect("a launch")
}

#[test]
fn the_fake_drive_store_refuses_an_event_its_schema_refuses() {
    use flume_seams::DriveStore;
    let store = flume_fakes::FakeDriveStore::default();
    let place = "0af7651916cd43dd8448eb211c80319c";
    // A run's start whose place is no place's id: its Rust type takes it,
    // and the read of an event, which holds it to its schema first,
    // refuses it. So the event is made by its type alone.
    let args = serde_json::json!({
        "run_id": "019ad4a2-7c3e-7b10-8f2a-3c5d6e7f8a9b", "place": "abc", "lease": null,
        "stage": "code", "run": 1, "started_at": "2026-11-30T09:20:00Z", "runs": "agent"
    });
    assert!(
        flume_seams::Event::read("v8.StageStarted", args.clone()).is_err(),
        "the read holds the run's place to its schema"
    );
    let started = flume_seams::Event::V8StageStarted(
        serde_json::from_value(args).expect("a run's start, which its Rust type takes"),
    );
    let refused = store
        .commit(&[launched(place), started])
        .expect_err("the schema refuses the run's place");
    assert!(
        refused.contains("v8.StageStarted") && refused.contains("/place"),
        "{refused}"
    );
    assert_eq!(store.places(), Ok(vec![]), "neither event is taken");
    assert_eq!(store.commits().len(), 1);
    assert!(!store.commits()[0].1);

    // A scripted refusal refuses the next commit alone, logged.
    store.refuse_next("the disk is full");
    assert_eq!(
        store.commit(&[launched(place)]),
        Err("the disk is full".to_string())
    );
    assert_eq!(store.commit(&[launched(place)]), Ok(1));
    assert_eq!(store.commit(&[launched(place)]), Ok(0), "a repeat");
    let places = store.places().expect("the places");
    assert_eq!(places.len(), 1);
    assert_eq!(places[0].id, place);
    assert_eq!(store.log.count("commit"), 4);
    assert_eq!(
        store.taken(),
        vec![vec![launched(place)], vec![launched(place)]]
    );
    assert_eq!(store.events(), vec![launched(place)]);
    assert_eq!(store.place(place), Ok(Some(places[0].clone())));
    assert_eq!(store.id(), "flume_local");
}

#[test]
fn the_fake_drive_store_gives_the_moves_with_no_answer() {
    use flume_seams::DriveStore;
    let store = flume_fakes::FakeDriveStore::default();
    let place = "0af7651916cd43dd8448eb211c80319c";
    let question = "019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91";
    let event = |name: &str, json: serde_json::Value| {
        flume_seams::Event::read(name, json).expect("an event of version 1")
    };
    let made = |id: &str, made: &str, words: Option<&str>| {
        event(
            "v1.MoveMade",
            serde_json::json!({
                "id": id, "place": place, "lease": null, "question": question,
                "move": made, "words": words, "by": "member-7f3a",
                "made_at": "2026-11-30T09:30:00Z"
            }),
        )
    };
    let later = "019ad3b1-0460-7c22-9d33-4e55f6607182";
    let first = "019ad3b0-1a00-7b11-8c22-3d44e55f6071";
    store.seed(&[
        launched(place),
        made(later, "retry", None),
        made(first, "answer", Some("local")),
    ]);
    let ids = |moves: Vec<flume_seams::MoveFacts>| -> Vec<String> {
        moves.into_iter().map(|made| made.id).collect()
    };
    assert_eq!(
        store.unanswered().map(ids),
        Ok(vec![first.to_string(), later.to_string()]),
        "in order of their ids"
    );
    store.seed(&[event(
        "v1.MoveAnswered",
        serde_json::json!({
            "id": first, "place": place, "lease": null, "done": true, "words": null,
            "host": null, "at": "2026-11-30T09:30:02Z"
        }),
    )]);
    assert_eq!(store.unanswered().map(ids), Ok(vec![later.to_string()]));
    assert_eq!(store.log.count("unanswered"), 2);
    store.unreadable(Some("the disk is gone"));
    assert_eq!(store.unanswered(), Err("the disk is gone".to_string()));
}

/// The fake drive store gives a question's new words among the events that a
/// place's state is built from, and counts them, as the real store does, and
/// its new moves in neither.
#[test]
fn the_fake_drive_store_gives_a_questions_new_words_of_its_place() {
    use flume_seams::DriveStore;
    let store = flume_fakes::FakeDriveStore::default();
    let place = "0af7651916cd43dd8448eb211c80319c";
    let question = "019ad3a4-5b00-7a3c-9e21-4f0d6b7c8a91";
    let at = "2026-11-30T09:30:00Z";
    let words = flume_events::question_words_changed(place, None, question, "lost: why", at);
    let event = |name: &str, json: serde_json::Value| {
        flume_seams::Event::read(name, json).expect("an event of version 1")
    };
    let asked = event(
        "v1.QuestionAsked",
        serde_json::json!({
            "id": question, "place": place, "lease": null,
            "question": "wait/lost/code/1", "stage": "code", "words": "lost",
            "addressee": null, "asked_at": at, "moves": ["retry", "drop"]
        }),
    );
    let moves = event(
        "v1.QuestionMovesChanged",
        serde_json::json!({
            "place": place, "lease": null, "question": question,
            "moves": ["retry"], "at": at
        }),
    );
    store.seed(&[launched(place), asked, moves, words.clone()]);
    assert_eq!(store.events_of(place), Ok(vec![words]));
    assert_eq!(store.event_count(place), Ok(1));
    let other = "1bf7651916cd43dd8448eb211c80319d";
    assert_eq!(store.events_of(other), Ok(vec![]));
}

/// The fake drive store gives its live controls from its log in commit
/// order, each with each host's answer, and holds each commit's answers by
/// the guard of a repeated commit: a repeat commits nothing, and an answer
/// of no control refuses its batch (flume-host-does-each-live-control-and-each-host-answers-it).
#[test]
fn the_fake_drive_store_gives_its_live_controls() {
    use flume_seams::DriveStore;
    let store = flume_fakes::FakeDriveStore::default();
    let asked = |id: &str, control: serde_json::Value| {
        flume_seams::Event::read(
            "v1.LiveControlAsked",
            serde_json::json!({ "id": id, "control": control, "at": "2026-12-11T09:00:00Z" }),
        )
        .expect("a live control")
    };
    let answered = |id: &str, done: bool, host: Option<&str>| {
        flume_seams::Event::read(
            "v1.LiveControlAnswered",
            serde_json::json!({
                "id": id, "done": done, "words": null, "host": host,
                "at": "2026-12-11T09:01:00Z"
            }),
        )
        .expect("a live control's answer")
    };
    store.seed(&[asked(
        "ctl-2",
        serde_json::json!({ "act": "pause", "stream": "work" }),
    )]);
    assert_eq!(
        store.commit(&[
            asked(
                "ctl-1",
                serde_json::json!({ "act": "drain", "stream": "work" })
            ),
            answered("ctl-2", true, Some("hst-a")),
            answered("ctl-2", false, Some("hst-a")),
        ]),
        Ok(2)
    );
    assert_eq!(store.commit(&[answered("ctl-2", true, None)]), Ok(1));
    let controls = store.controls().expect("the controls");
    let read: Vec<(&str, &str, Vec<Option<&str>>)> = controls
        .iter()
        .map(|control| {
            (
                control.id.as_str(),
                control.act.word(),
                control
                    .answers
                    .iter()
                    .map(|answer| answer.host.as_deref())
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        read,
        [
            ("ctl-2", "pause", vec![Some("hst-a"), None]),
            ("ctl-1", "drain", vec![]),
        ],
        "in commit order, whatever their ids"
    );
    assert!(controls[0].answers[0].done);

    let refused = store
        .commit(&[answered("ctl-1", true, None), answered("ctl-9", true, None)])
        .expect_err("no control ctl-9");
    assert!(refused.contains("ctl-9"), "{refused}");
    assert!(store.controls().expect("the controls")[1]
        .answers
        .is_empty());
    assert_eq!(store.log.count("controls"), 2);

    store.unreadable(Some("the disk is gone"));
    assert_eq!(store.controls(), Err("the disk is gone".to_string()));
}

/// seam-fakes' "Two drives' fakes": the fake store of `drv-a` beside that
/// of `local`, each with its own place's launch, gives its own place
/// alone, and its commits hold its own event alone.
#[test]
fn the_fake_stores_keep_each_drives_events_apart() {
    const LOCAL_PLACE: &str = "0123456789abcdef0123456789abcdef";
    const ATTACHED_PLACE: &str = "fedcba9876543210fedcba9876543210";
    let stores = FakeDriveStores::default();
    stores.open("drv-a");
    let local = stores.store("local");
    let attached = stores.store("drv-a");
    assert_eq!(local.commit(&[launched(LOCAL_PLACE)]), Ok(1));
    assert_eq!(attached.commit(&[launched(ATTACHED_PLACE)]), Ok(1));
    let ids = |store: &Arc<dyn DriveStore>| -> Vec<String> {
        store
            .places()
            .expect("the store reads")
            .into_iter()
            .map(|place| place.id)
            .collect()
    };
    assert_eq!(ids(&local), vec![LOCAL_PLACE]);
    assert_eq!(ids(&attached), vec![ATTACHED_PLACE]);
    let events = |drive: &str| stores.get(drive).expect("an open fake").events();
    assert_eq!(events("local"), vec![launched(LOCAL_PLACE)]);
    assert_eq!(events("drv-a"), vec![launched(ATTACHED_PLACE)]);
}

/// seam-contracts' "Each drive's store": the fake stores of `local` and
/// `drv-a` give `drv-a` and `local`, in that order, each store's id
/// `flume_<drive>`.
#[test]
fn the_fake_stores_give_each_drive_in_order() {
    let stores = FakeDriveStores::default();
    assert_eq!(stores.drives(), Ok(vec!["local".to_string()]));
    stores.open("drv-a");
    assert_eq!(
        stores.drives(),
        Ok(vec!["drv-a".to_string(), "local".to_string()])
    );
    for drive in ["drv-a", "local"] {
        assert_eq!(stores.store(drive).id(), format!("flume_{drive}"));
    }
}

/// seam-contracts' "The store of the host": the fake stores give the
/// store of `host`, `flume_host`, which takes a message's delivery that the
/// store of `local` never holds, and the drives read `local` alone
/// (a-hosts-own-bookkeeping-stays-apart-from-every-drive).
#[test]
fn the_fake_store_of_the_host_is_no_drive() {
    let stores = FakeDriveStores::default();
    let host = stores.store(HOST_STORE);
    assert_eq!(host.id(), "flume_host");
    let delivery = flume_seams::Event::read(
        "v4.Delivery",
        serde_json::json!({
            "format": "weir-delivery/3",
            "key": "message/east/planner/0a1b2c3d",
            "readers": ["east/planner"],
            "message": "ops messages:\nthe nightly job failed",
            "recorded_at": "2026-12-13T09:20:00Z",
            "expires_at": "2026-12-20T09:20:00Z"
        }),
    )
    .expect("a delivery");
    assert_eq!(host.commit(std::slice::from_ref(&delivery)), Ok(1));
    let given = host
        .deliveries(0)
        .expect("the store of the host reads")
        .events;
    assert_eq!(given.len(), 1);
    let weir_delivery::Event::Delivery(message) = &given[0].event else {
        panic!("the store of the host gives no delivery")
    };
    assert_eq!(message.key().as_str(), "message/east/planner/0a1b2c3d");
    assert_eq!(
        stores.store(LOCAL_DRIVE).deliveries(0),
        Ok(CommittedDeliveries::default())
    );
    assert_eq!(stores.drives(), Ok(vec!["local".to_string()]));
    assert_eq!(stores.host().events(), vec![delivery]);
    let open: Vec<String> = stores
        .open_stores()
        .into_iter()
        .map(|(drive, _)| drive)
        .collect();
    assert_eq!(open, ["local"]);
    assert!(Arc::ptr_eq(&stores.open(HOST_STORE), &stores.host()));
}

/// seam-contracts' "A drive with no store": the store of a drive a test
/// opened no fake of refuses each read and commit, naming the drive.
#[test]
fn a_drive_with_no_fake_store_is_refused() {
    let stores = FakeDriveStores::default();
    let none = stores.store("drv-z");
    assert_eq!(none.id(), "flume_drv-z");
    let words = none.places().expect_err("no store of drv-z is open");
    assert!(words.contains("drv-z"), "{words}");
    assert!(none.place("p").is_err());
    assert!(none.unanswered().is_err());
    let words = none
        .commit(&[launched("0123456789abcdef0123456789abcdef")])
        .expect_err("no store takes the commit");
    assert!(words.contains("drv-z"), "{words}");
    assert_eq!(
        stores.drives(),
        Ok(vec!["local".to_string()]),
        "none opened"
    );
}

/// seam-contracts' "The fake host's drives": the drives a test sets, in
/// order of their ids, each with the name a test gives it, and none
/// unless a test sets them.
#[test]
fn the_fake_host_scripts_its_attached_drives() {
    let host = FakeHost::default();
    assert!(host.attached_drives().is_empty());
    host.set_attached_drives(&["drv-b", "drv-a"]);
    host.name_drive("drv-a", "vpp");
    assert_eq!(
        host.attached_drives(),
        vec![
            AttachedDrive {
                id: "drv-a".to_string(),
                name: Some("vpp".to_string()),
            },
            AttachedDrive {
                id: "drv-b".to_string(),
                name: None,
            },
        ]
    );
    host.set_attached_drives(&[]);
    assert!(host.attached_drives().is_empty());
}

#[test]
fn the_fake_store_reads_back_a_file_put_under_a_folder() {
    // A file put under a place's folder, as a run's script would write
    // it, reads back whole, and a path nothing was put at reads none.
    let store = FakeStore::default();
    let place = PlaceId::new("/r/places/update--one");
    let folder = store.folder(&place);
    let exit = format!("{folder}/ran/r1~update--one~main.move#1/1~1/exit.json");
    store.put_file(&place, &exit, "{\"exit\": 0}\n");
    assert_eq!(
        store.read_file(&place, &exit).as_deref(),
        Some("{\"exit\": 0}\n")
    );
    let launched = format!("{folder}/ran/r1~update--one~main.move#1/1~1/launched.json");
    assert_eq!(store.read_file(&place, &launched), None);
    assert_eq!(
        store.read_file(&PlaceId::new("/r/places/fix--two"), &exit),
        None,
        "another place's folder holds nothing at the path"
    );
    assert!(store
        .log
        .calls()
        .contains(&format!("read_file {place} {exit}")));
}

#[test]
fn the_fake_terminal_scripts_that_it_holds_no_agent() {
    let terminal = FakeTerminal::new(Arc::new(FakeHost::default()));
    let agent = identity("code", 1);
    terminal.open(
        &place_ref(),
        "/host/state/flume/r%places%fix--one",
        &AgentCommand::default(),
        &agent,
        &OpenIn::Own,
        None,
    );
    let watch = terminal.watch(&agent, Arc::new(|| {}));
    assert!(terminal.holds_agents());
    terminal.holds_nothing();
    assert!(!terminal.holds_agents());
    assert_eq!(terminal.state(&agent), AgentState::Unknown);
    assert!(matches!(terminal.close(&agent), Closed::Refused { .. }));
    assert_eq!(watch.heard(), Heard::Nothing);
    terminal.kill(&agent);
    assert_eq!(terminal.state(&agent), AgentState::Unknown);
    assert!(matches!(watch.heard(), Heard::Exited { .. }));
}

#[test]
fn the_fake_terminal_keeps_a_run_and_scripts_its_state() {
    // A run is taken as an open is, logged `run` with no `open`, its
    // command kept whole; a second run under its identity is refused while
    // it is live; its state reads as scripted, and it closes.
    let host = Arc::new(FakeHost::default());
    let terminal = FakeTerminal::new(host.clone());
    let place = place_ref();
    let run = identity("main.move#1/1", 1);
    let command = AgentCommand {
        program: "/bin/sh".into(),
        args: vec!["/host/state/flume/r%places%update--one/ran/run".into()],
        env: BTreeMap::from([
            ("FLUME_AGENT".into(), run.to_string()),
            ("FLUME_SECRET".into(), "secret-1".into()),
        ]),
        ..AgentCommand::default()
    };
    let folder = "/host/state/flume/r%places%update--one";
    assert!(matches!(
        terminal.run(&place, folder, &command, &run, &OpenIn::Own, None),
        Opened::Opened { .. }
    ));
    assert_eq!(terminal.ran(&run), Some(command.clone()));
    assert_eq!(terminal.state(&run), AgentState::Working);
    let again = terminal.run(&place, folder, &command, &run, &OpenIn::Own, None);
    assert!(
        matches!(&again, Opened::Refused { reason } if reason.contains(&run.to_string())),
        "{again:?}"
    );
    terminal.set_state(&run, AgentState::Stopped);
    assert_eq!(terminal.state(&run), AgentState::Stopped);
    assert_eq!(terminal.close(&run), Closed::Closed);
    let calls = terminal.log.calls();
    let runs = calls
        .iter()
        .filter(|call| call.starts_with(&format!("run {run} ")))
        .count();
    assert_eq!(runs, 2, "{calls:?}");
    assert!(
        !calls.iter().any(|call| call.starts_with("open ")),
        "{calls:?}"
    );

    // An agent opened is no run.
    let agent = identity("code", 1);
    terminal.open(
        &place,
        folder,
        &AgentCommand::default(),
        &agent,
        &OpenIn::Own,
        None,
    );
    assert_eq!(terminal.ran(&agent), None);
}

/// The seam-fakes spec's scenario "A kind refused, then started".
#[test]
fn the_fake_terminal_scripts_a_kind_it_cannot_start() {
    let host = Arc::new(FakeHost::default());
    let terminal = FakeTerminal::new(host);
    let words = "the agent's integration is not installed";
    terminal.refuse_kind("agent", words);
    let env = BTreeMap::from([("AGENT_HOME".to_string(), "/scratch/secret-home".to_string())]);
    assert_eq!(terminal.starts("agent", &env), Err(words.to_string()));
    assert_eq!(terminal.starts("other", &BTreeMap::new()), Ok(()));
    terminal.start_kind("agent");
    assert_eq!(terminal.starts("agent", &BTreeMap::new()), Ok(()));
    assert_eq!(
        terminal.log.of("starts"),
        vec![
            "starts agent AGENT_HOME".to_string(),
            "starts other".to_string(),
            "starts agent".to_string(),
        ]
    );
    assert!(
        !terminal
            .log
            .of("starts")
            .iter()
            .any(|line| line.contains("secret-home")),
        "a value logged"
    );
}

/// The seam-fakes spec's scenario "A process read, then another".
#[test]
fn the_fake_terminal_scripts_the_process_it_reads() {
    let host = Arc::new(FakeHost::default());
    let terminal = FakeTerminal::new(host);
    let who = identity("code", 1);
    terminal.process_of(&who, ProgramProcess::Runs { pid: 41 });
    assert_eq!(
        terminal.program_process(&who),
        ProgramProcess::Runs { pid: 41 }
    );
    terminal.process_of(&who, ProgramProcess::Runs { pid: 42 });
    assert_eq!(
        terminal.program_process(&who),
        ProgramProcess::Runs { pid: 42 }
    );
    let other = identity("verify", 1);
    assert_eq!(
        terminal.program_process(&other),
        ProgramProcess::Unknown {
            why: NO_PROCESS.into()
        }
    );
    assert_eq!(
        terminal.log.of("process"),
        vec![
            format!("process {who}"),
            format!("process {who}"),
            format!("process {other}"),
        ]
    );
}

/// The seam-fakes spec's scenario "A turn seen, then not".
#[test]
fn the_fake_terminal_scripts_a_watched_sends_turn() {
    let host = Arc::new(FakeHost::default());
    let terminal = FakeTerminal::new(host);
    let who = identity("code", 1);
    terminal.open(
        &place_ref(),
        "/state/fix--one",
        &AgentCommand::default(),
        &who,
        &OpenIn::Own,
        None,
    );
    let within = std::time::Duration::from_secs(60);
    assert_eq!(
        terminal.send_watching(&who, "go", within),
        SentWatching::Began
    );
    terminal.watch_as(
        &who,
        SentWatching::NotSeen {
            why: "the agent showed no turn".into(),
        },
    );
    assert_eq!(
        terminal.send_watching(&who, "again", within),
        SentWatching::NotSeen {
            why: "the agent showed no turn".into()
        }
    );
    assert_eq!(terminal.sent_to(&who), vec!["go", "again"]);
    let stopped = identity("verify", 1);
    assert!(matches!(
        terminal.send_watching(&stopped, "nothing", within),
        SentWatching::Refused { .. }
    ));
    assert!(terminal.sent_to(&stopped).is_empty());
    assert_eq!(
        terminal.log.of("send-watching"),
        vec![
            format!("send-watching {who}"),
            format!("send-watching {who}"),
            format!("send-watching {stopped}"),
        ]
    );
    assert!(terminal.log.of("send").is_empty(), "a send logged");
}

/// The seam-fakes spec's scenario "Two fake programs' ways".
#[test]
fn two_fake_programs_give_two_ways_to_stop_short() {
    let host = Arc::new(FakeHost::default());
    let terminal = Arc::new(FakeTerminal::new(host));
    let resolver = FakeResolver::new(Arc::new(FakeKinds::default()));
    let agent = Arc::new(FakeAgent::new(terminal.clone()));
    let other = Arc::new(FakeAgent::new(terminal));
    other.stop_short_as("to stop short, run `other-needs`");
    resolver.bind_agent("agent", agent.clone());
    resolver.bind_agent("other", other.clone());
    let fixed = FakeAgent::new(Arc::new(FakeTerminal::new(Arc::new(FakeHost::default()))))
        .stop_short(&identity("code", 1));
    for start in [1, 2] {
        let who = identity("code", start);
        assert_eq!(
            resolver
                .agent("agent")
                .expect("agent bound")
                .stop_short(&who),
            fixed,
            "agent's way at start {start}"
        );
        assert_eq!(
            resolver
                .agent("other")
                .expect("other bound")
                .stop_short(&who),
            "to stop short, run `other-needs`",
            "other's way at start {start}"
        );
    }
}

/// seam-fakes' "An event of a version the fake does not speak": the fake
/// drive store speaks every version flume-events gives until a test gives
/// it others, and refuses a commit whole at an event of a
/// version it does not speak, naming the event, as weir-resident's commit
/// refuses it
/// (flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds).
#[test]
fn the_fake_drive_store_speaks_the_versions_a_test_gives_it() {
    use flume_seams::DriveStore;
    let store = flume_fakes::FakeDriveStore::default();
    let place = "0af7651916cd43dd8448eb211c80319c";
    let launched = flume_seams::Event::read(
        "v3.PlaceLaunched",
        serde_json::json!({
            "place": place, "lease": null, "name": "store-drives", "kind": "flume/fix@2",
            "repository": "madswan/atlas", "branch": "fix/store-drives", "base": "main",
            "launched_at": "2026-12-08T09:15:00Z", "stream": "work", "priority": 5
        }),
    )
    .expect("a launch of version 3");

    let but_three = flume_fakes::every_version_but(3);
    store.speak(&but_three);
    for version in flume_seams::VERSIONS {
        assert_eq!(store.speaks(*version), *version != 3, "version {version}");
    }
    let refused = store
        .commit(std::slice::from_ref(&launched))
        .expect_err("the store does not speak version 3");
    assert!(
        refused.contains("v3.PlaceLaunched") && refused.contains("version 3"),
        "{refused}"
    );
    assert_eq!(store.places(), Ok(vec![]), "the fake gives no place");
    assert_eq!(store.commits(), vec![(vec![launched.clone()], false)]);

    let store = flume_fakes::FakeDriveStore::default();
    for version in flume_seams::VERSIONS {
        assert!(store.speaks(*version), "version {version}");
    }
    assert_eq!(store.commit(std::slice::from_ref(&launched)), Ok(1));
    let places = store.places().expect("the places");
    assert_eq!(places.len(), 1);
    assert_eq!(places[0].launch.stream.as_deref(), Some("work"));
}

/// The seam-fakes spec's "Rounds in turn" and "A read that cannot run
/// while told": the fake claim store answers an origin's reads in turn, the
/// last again, could not read while told, and log each read with its
/// origin and drive.
#[test]
fn the_fake_claim_store_scripts_rounds_in_turn() {
    let claims = FakeClaimStore::new();
    let origin = "elb-1";
    let accepted = FakeClaimStore::accepted("ada", 12, 100, &["a@1"]);
    claims.script(
        origin,
        vec![FakeClaimStore::waiting(&["a@1"]), accepted.clone()],
    );
    let reads: Vec<RoundRead> = (0..3)
        .map(|_| claims.round(origin, None, "local"))
        .collect();
    assert_eq!(
        reads,
        vec![
            FakeClaimStore::waiting(&["a@1"]),
            accepted.clone(),
            accepted.clone()
        ],
        "waiting on a@1, ended accepted, and ended accepted again"
    );
    assert_eq!(
        claims.log.of("round"),
        vec![format!("round {origin} local"); 3],
        "the three reads with the origin and the drive"
    );

    claims.cannot_read(Some("the store cannot be opened"));
    assert_eq!(
        claims.round(origin, None, "local"),
        RoundRead::CouldNotRead {
            reason: "the store cannot be opened".into()
        },
        "a read that could not run, with its words"
    );
    claims.cannot_read(None);
    assert_eq!(
        claims.round(origin, None, "local"),
        accepted,
        "the scripted round once it reads again"
    );

    // An origin it holds no round of waits on no version. It serves each
    // repository but one it is told to refuse, with the words given.
    assert_eq!(
        claims.round("elb-2", None, "local"),
        FakeClaimStore::waiting(&[])
    );
    claims.refuse("/elsewhere", "no repository for this folder");
    assert_eq!(claims.serves("/r", "local"), Ok(()));
    assert_eq!(
        claims.serves("/elsewhere", "dev"),
        Err("no repository for this folder".into())
    );
    assert_eq!(
        claims.log.of("serves"),
        vec!["serves /r local", "serves /elsewhere dev"]
    );
    assert_eq!(
        claims.variables(origin),
        BTreeMap::from([(CLAIMS_VARIABLE.to_string(), origin.to_string())])
    );

    // A round scripted under the id answers, else the origin's. An older
    // store gives no variable, and reads by the origin alone.
    let named = FakeClaimStore::origin_of(origin);
    assert_eq!(
        claims.origin("/r", "local", origin),
        Ok(Some(named.clone()))
    );
    assert_eq!(claims.origin("/elsewhere", "dev", origin), Ok(None));
    assert_eq!(claims.round(&named, Some(origin), "local"), accepted);
    claims.answer(&named, FakeClaimStore::waiting(&["b@1"]));
    assert_eq!(
        claims.round(&named, Some("elb-3"), "local"),
        FakeClaimStore::waiting(&["b@1"])
    );
    claims.take_no_correlation();
    assert_eq!(claims.variables(origin), BTreeMap::new());
    assert_eq!(
        claims.round(&named, Some(origin), "local"),
        FakeClaimStore::waiting(&["b@1"])
    );

    claims.keep_kinds(&["decision", "narrative"]);
    assert_eq!(claims.kinds(), vec!["decision", "narrative"]);
}

/// The seam-fakes spec's scenario "A scope, an end that leaves a
/// process, and what runs during an end".
#[test]
fn the_fake_host_scripts_a_hold_and_its_end() {
    let host = FakeHost::default();
    let (s1, s2) = (Secret("s1".into()), Secret("s2".into()));
    assert_eq!(host.hold(&s1), StartHold::default());
    host.scope_fails("no user manager");
    assert_eq!(
        host.hold(&s1),
        StartHold {
            unscoped: Some("no user manager".into()),
            ..StartHold::default()
        }
    );
    host.has_scope(true);
    assert_eq!(
        host.hold(&s2),
        StartHold {
            words: vec!["/host/bin/hold".into(), "s2".into(), "--".into()],
            scope: Some("hold-s2".into()),
            unscoped: None,
        }
    );
    host.leave_at_next_end("41 sleep");
    let ran = Arc::new(Mutex::new(0));
    let during = ran.clone();
    host.during_next_end(move || *during.lock().unwrap() += 1);
    assert_eq!(
        host.end_hold(&s2),
        HoldEnded::Left {
            words: "41 sleep".into()
        }
    );
    assert_eq!(*ran.lock().unwrap(), 1, "what was given ran during the end");
    assert_eq!(host.end_hold(&s2), HoldEnded::Ended);
    assert_eq!(*ran.lock().unwrap(), 1, "the second end ran nothing");
    let holds: Vec<String> = host
        .log
        .calls()
        .into_iter()
        .filter(|line| line.starts_with("hold ") || line.starts_with("end_hold "))
        .collect();
    assert_eq!(
        holds,
        [
            "hold s1",
            "hold s1",
            "hold s2",
            "end_hold s2",
            "end_hold s2"
        ]
        .map(String::from)
    );
}

/// The seam-fakes spec's "Sends after a position" and "One drive that
/// cannot be read": the fake claim store answers each read of a drive's
/// sends after its position with the drive's last entry, could not read a
/// drive while told, and logs each read with its drive and position.
#[test]
fn the_fake_claim_store_scripts_the_sends_of_each_drive() {
    let claims = FakeClaimStore::new();
    let note = FakeClaimStore::sent_note(
        "note-a-2",
        "a",
        "1",
        2,
        "say why",
        "ada",
        None,
        Some("elb-1"),
    );
    let first = FakeClaimStore::sent("ada", 3712, 100, vec![note.clone()]);
    let second = FakeClaimStore::sent("ada", 3800, 200, vec![note]);
    claims.give_sends("local", vec![first.clone(), second.clone()], 3820);

    assert_eq!(
        claims.sends("local", 0),
        SendsRead::Read {
            last: 3820,
            sends: vec![first, second.clone()]
        },
        "both sends after 0, and the last entry"
    );
    assert_eq!(
        claims.sends("local", 3712),
        SendsRead::Read {
            last: 3820,
            sends: vec![second]
        },
        "the send of 3800 alone after 3712"
    );
    assert_eq!(
        claims.log.of("sends"),
        vec!["sends local 0", "sends local 3712"],
        "both reads with the drive and their positions"
    );

    claims.cannot_read_sends("drv-a", Some("the store cannot be opened"));
    assert_eq!(
        claims.sends("drv-a", 0),
        SendsRead::CouldNotRead {
            reason: "the store cannot be opened".into()
        },
        "drv-a could not be read, with its words"
    );
    assert!(
        matches!(claims.sends("local", 0), SendsRead::Read { last: 3820, ref sends } if sends.len() == 2),
        "local reads its sends"
    );
    claims.cannot_read_sends("drv-a", None);
    assert_eq!(
        claims.sends("drv-a", 0),
        SendsRead::Read {
            last: 0,
            sends: vec![]
        },
        "a drive with no send given, once it reads again"
    );
}

/// A wake that counts its calls, and the count.
fn counted_wake() -> (Wake, Arc<std::sync::atomic::AtomicUsize>) {
    let woken = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counter = woken.clone();
    let wake: Wake = Arc::new(move || {
        counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    });
    (wake, woken)
}

fn woken(count: &std::sync::atomic::AtomicUsize) -> usize {
    count.load(std::sync::atomic::Ordering::SeqCst)
}

/// The seam-fakes spec's scenario "Each way an exit is heard".
#[test]
fn the_fake_terminal_sends_each_watched_exit() {
    let host = Arc::new(FakeHost::default());
    let terminal = FakeTerminal::new(host.clone());
    let opened = |who: &Identity| {
        terminal.open(
            &place_ref(),
            "/state/fix--one",
            &AgentCommand::default(),
            who,
            &OpenIn::Own,
            None,
        );
    };
    let ended = Heard::Exited { exit: Exit::Ended };

    // Killed: nothing before, the exit after, the wake called once.
    let killed = identity("code", 1);
    opened(&killed);
    let (wake, count) = counted_wake();
    let watch = terminal.watch(&killed, wake);
    assert_eq!(watch.heard(), Heard::Nothing, "a killed agent, before");
    terminal.kill(&killed);
    assert_eq!(woken(&count), 1, "a killed agent's wake");
    assert_eq!(watch.heard(), ended, "a killed agent");
    assert_eq!(watch.heard(), ended, "a killed agent, again");
    assert_eq!(woken(&count), 1, "a killed agent's wake, once");
    let of = |operation: &str| {
        terminal
            .log
            .of(operation)
            .into_iter()
            .filter(|line| *line == format!("{operation} {killed}"))
            .count()
    };
    assert_eq!(
        (of("watch"), of("heard")),
        (1, 3),
        "one arm and each read of it logged"
    );

    // Closed.
    let closed = identity("code", 2);
    opened(&closed);
    let (wake, count) = counted_wake();
    let watch = terminal.watch(&closed, wake);
    assert_eq!(terminal.close(&closed), Closed::Closed);
    assert_eq!(woken(&count), 1, "a closed agent's wake");
    assert_eq!(watch.heard(), ended, "a closed agent");

    // Scheduled stopped: heard once the clock passes it.
    let scheduled = identity("code", 3);
    opened(&scheduled);
    terminal.schedule(&scheduled, host.now() + 60, AgentState::Stopped);
    let (wake, count) = counted_wake();
    let watch = terminal.watch(&scheduled, wake);
    assert_eq!(watch.heard(), Heard::Nothing, "a scheduled stop, before");
    host.advance(60);
    assert_eq!(watch.heard(), ended, "a scheduled stop");
    assert_eq!(woken(&count), 1, "a scheduled stop's wake");

    // Held back, then sent with its code.
    let held = identity("code", 4);
    opened(&held);
    let (wake, count) = counted_wake();
    let watch = terminal.watch(&held, wake);
    terminal.hold_exit(&held);
    terminal.set_state(&held, AgentState::Stopped);
    assert_eq!(terminal.state(&held), AgentState::Stopped, "a held agent");
    assert_eq!(watch.heard(), Heard::Nothing, "a held exit");
    assert_eq!(woken(&count), 0, "a held exit's wake");
    terminal.send_exit(&held, Exit::Code { code: 3 });
    assert_eq!(woken(&count), 1, "a sent exit's wake");
    assert_eq!(
        watch.heard(),
        Heard::Exited {
            exit: Exit::Code { code: 3 }
        },
        "a sent exit"
    );

    // No sender yet.
    let unsent = identity("code", 5);
    opened(&unsent);
    terminal.no_sender(&unsent);
    let (wake, count) = counted_wake();
    let watch = terminal.watch(&unsent, wake);
    assert_eq!(watch.heard(), Heard::NotYet, "no sender");
    assert_eq!(woken(&count), 0, "no sender's wake");

    // Out of reach, lost for good, then brought back for a new watch.
    let lost = identity("code", 6);
    opened(&lost);
    let (wake, count) = counted_wake();
    let watch = terminal.watch(&lost, wake);
    terminal.lose(&lost);
    let out = Heard::Lost {
        why: FAKE_LOST.into(),
    };
    assert_eq!(woken(&count), 1, "a lost sender's wake");
    assert_eq!(watch.heard(), out, "a lost sender");
    let (wake, again) = counted_wake();
    assert_eq!(terminal.watch(&lost, wake).heard(), out, "armed while lost");
    assert_eq!(woken(&again), 0, "armed while lost, its wake");
    terminal.reach(&lost);
    assert_eq!(watch.heard(), out, "lost for good");
    let (wake, _) = counted_wake();
    let back = terminal.watch(&lost, wake);
    assert_eq!(back.heard(), Heard::Nothing, "armed once reached");

    // Brought back bare: the watch on the start's run hears its exit, and
    // one armed after hears the run gone.
    let bare = identity("code", 7);
    opened(&bare);
    let (wake, count) = counted_wake();
    let watch = terminal.watch(&bare, wake);
    terminal.forget_all();
    assert_eq!(woken(&count), 1, "a forgotten agent's wake");
    assert_eq!(watch.heard(), ended, "a forgotten agent");
    terminal.resume(&bare);
    assert_eq!(terminal.state(&bare), AgentState::Waiting, "brought back");
    let (wake, count) = counted_wake();
    assert_eq!(
        terminal.watch(&bare, wake).heard(),
        Heard::Exited { exit: Exit::Gone },
        "armed after a bare bring-back"
    );
    assert_eq!(woken(&count), 0, "gone at its arming, no wake");

    // Never opened.
    let (wake, _) = counted_wake();
    assert_eq!(
        terminal.watch(&identity("verify", 1), wake).heard(),
        Heard::Exited { exit: Exit::Gone },
        "never opened"
    );
    assert_eq!(terminal.log.of("watch").len(), 11, "each arm logged");
}

/// seam-contracts' "The seam's own read".
#[test]
fn a_read_that_waits_on_no_other_process_is_never_a_last_read() {
    let git = FakeGit::new();
    git.init("/r", "main");
    let host = Arc::new(FakeHost::default());
    let queue = FakeMergeQueue::new(git.clone());
    let fetcher = FakeFetcher::new(git, host);
    queue.hand_submission("/r", "fix/one", "main", SubmissionState::Waiting);
    let past = Instant::now()
        .checked_sub(Duration::from_secs(1))
        .expect("a moment past");
    let read = queue.read_repository("/r", &["fix/one"], past);
    assert!(
        matches!(read.submissions[0].read, SubmissionRead::Found { .. }),
        "{read:?}"
    );
    assert_eq!(read.copies, CopiesRead::Read { copies: vec![] });
    assert_eq!(read.last_read, None, "the queue answered as it read");
    assert_eq!(
        fetcher.read_copies("/r", past),
        CopiesBy {
            copies: CopiesRead::Read { copies: vec![] },
            last_read: None,
        },
        "the fetcher answered as it read"
    );
}

/// seam-fakes' "Silent, then answering".
#[test]
fn the_fake_merge_queue_goes_silent() {
    let git = FakeGit::new();
    git.init("/r", "main");
    git.init("/s", "main");
    let host = Arc::new(FakeHost::default());
    let queue = FakeMergeQueue::new(git);
    queue.time_reads_by(&host);
    let copies = |refused: &str| CopiesRead::Read {
        copies: vec![RemoteCopy {
            remote: "origin".into(),
            began: None,
            ended: None,
            refused: Some(refused.into()),
        }],
    };
    let entry = queue.hand_submission("/r", "fix/one", "main", SubmissionState::Waiting);
    let found = |submission: &Submission| {
        vec![ReadAcross::from(SubmissionRead::Found {
            submission: submission.clone(),
        })]
    };
    queue.set_copies("/r", copies("first"));
    let until = Instant::now() + Duration::from_secs(10);
    let read = |repository: &str| queue.read_repository(repository, &["fix/one"], until);
    let at = host.now();
    let first = read("/r");
    assert_eq!(
        (first.copies.clone(), first.last_read.clone()),
        (copies("first"), None)
    );

    queue.go_silent("no answer in 10s");
    host.advance(60);
    queue.set_copies("/r", copies("second"));
    let silent = read("/r");
    assert_eq!(silent.copies, copies("first"), "the first read's copies");
    assert_eq!(silent.submissions, found(&entry), "and its submission");
    assert_eq!(
        silent.last_read,
        Some(LastRead {
            at,
            words: "no answer in 10s".into(),
        })
    );
    let other = read("/s");
    assert_eq!(
        other,
        RepositoryRead {
            submissions: vec![SubmissionRead::CouldNotRead {
                reason: "no answer in 10s".into(),
            }
            .into()],
            copies: CopiesRead::CouldNotRead {
                reason: "no answer in 10s".into(),
            },
            last_read: None,
        },
        "a repository it gave no read of"
    );

    queue.answer_again();
    let again = read("/r");
    assert_eq!((again.copies, again.last_read), (copies("second"), None));
    queue.read_at(7);
    read("/r");
    queue.go_silent("down");
    assert_eq!(
        read("/r").last_read.map(|read| read.at),
        Some(7),
        "the time the test set"
    );
    let bounds: Vec<String> = queue
        .bounds()
        .into_iter()
        .map(|(repository, bound)| {
            assert_eq!(bound, until, "each read's bound");
            repository
        })
        .collect();
    assert_eq!(bounds, vec!["/r", "/r", "/s", "/r", "/r", "/r"]);
    assert_eq!(queue.log.count("copies"), 3, "the reads it answered");
}

/// The words `call` ended halted with.
fn halted(call: impl FnOnce() + Send + 'static) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(call))
            .expect_err("the call ended")
            .downcast::<Halted>()
            .expect("the call ended halted")
            .words
    })
}

/// seam-fakes' "Halted, its entry made or not".
#[test]
fn a_gate_halts_the_calls_held_at_it() {
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    git.set_branch("/r", "fix/one", &base);
    let head = worktree(git.commit("/r", "fix/one", &["a"]));
    let queue = Arc::new(FakeMergeQueue::new(git));
    for (makes, entries) in [(true, 1), (false, 1)] {
        queue.halted_makes_its_entry(makes);
        let gate = queue.hold_submits();
        let (asked, head) = (queue.clone(), head.clone());
        let held = halted(move || {
            asked.submit(&place_ref(), &a_submission(), &head, 0);
        });
        while gate.waiting() == 0 {
            std::thread::yield_now();
        }
        gate.halt("the submit: the process stops");
        assert_eq!(held.join().unwrap(), "the submit: the process stops");
        assert_eq!(gate.passed(), 0, "let through");
        assert_eq!(
            queue.submissions("/r", "fix/one").len(),
            entries,
            "its entry made: {makes}"
        );
    }

    let gate = queue.hold_takes();
    gate.halt("the take: the process stops");
    let asked = queue.clone();
    let take = halted(move || {
        asked.take(&place_ref(), &base, 0);
    });
    assert_eq!(
        take.join().unwrap(),
        "the take: the process stops",
        "a call that reaches a halted gate"
    );
    assert_eq!(queue.log.count("take"), 0, "a take it never got");
    let gate = queue.hold_confirms();
    gate.halt("the confirm: the process stops");
    let asked = queue.clone();
    let confirm = halted(move || {
        asked.confirm(&place_ref(), "1:landed");
    });
    assert_eq!(confirm.join().unwrap(), "the confirm: the process stops");
    let gate = queue.hold_repository_reads();
    gate.halt("the read: the process stops");
    let asked = queue.clone();
    let read = halted(move || {
        asked.read_repository("/r", &[], std::time::Instant::now());
    });
    assert_eq!(read.join().unwrap(), "the read: the process stops");
    assert!(queue.bounds().is_empty(), "a read it never got");
}

/// seam-fakes' "Given back".
#[test]
fn the_fake_merge_queue_gives_an_open_entry_back() {
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    git.set_branch("/r", "fix/one", &base);
    let queue = FakeMergeQueue::new(git.clone());
    queue.give_open_entries_back();
    let submit = |head: &SubmitHead| match queue.submit(&place_ref(), &a_submission(), head, 0) {
        Submitted::Submitted { submission } => submission.id,
        other => panic!("the submit answered {other:?}"),
    };
    let first = worktree(git.commit("/r", "fix/one", &["a"]));
    let entry = submit(&first);
    assert_eq!(submit(&first), entry, "the same head's entry given back");
    let second = worktree(git.commit("/r", "fix/one", &["b"]));
    assert_ne!(submit(&second), entry, "a new head's entry");
    assert_eq!(queue.submissions("/r", "fix/one").len(), 2);
}

/// The fake keeps the subject that each submission was given, and tells one
/// submission from another by its place, launch and number, never by the
/// subject (flume-lands-a-place-under-its-title-and-its-kinds-type).
#[test]
fn the_fake_merge_queue_tells_submissions_apart_without_their_subject() {
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    git.set_branch("/r", "fix/one", &base);
    let queue = FakeMergeQueue::new(git.clone());
    queue.reads_numbers();
    let head = worktree(git.commit("/r", "fix/one", &["a"]));
    let under = |subject: &str| SubmissionOf {
        subject: Some(subject.into()),
        ..a_submission()
    };
    let submit = |of: &SubmissionOf| submitted(queue.submit(&place_ref(), of, &head, 0)).id;
    let first = submit(&under("fix: one"));
    assert_eq!(submit(&under("chore: one")), first, "asked again");
    assert_eq!(queue.asked_as(), [under("fix: one"), under("chore: one")]);
}

/// seam-fakes' "Another priority at the same head".
#[test]
fn the_fake_merge_queue_keeps_each_priority() {
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    git.set_branch("/r", "fix/one", &base);
    let queue = FakeMergeQueue::new(git.clone());
    queue.give_open_entries_back();
    let head = git.commit("/r", "fix/one", &["a"]);
    let submit = |priority| match queue.submit(
        &place_ref(),
        &a_submission(),
        &worktree(head.clone()),
        priority,
    ) {
        Submitted::Submitted { submission } => submission,
        other => panic!("the submit answered {other:?}"),
    };
    let first = submit(5);
    assert_eq!(
        (&first.head, first.priority),
        (&Some(head.clone()), Some(5))
    );
    assert_eq!(
        submit(5),
        first,
        "the entry at the same priority given back"
    );
    let last = submit(9);
    assert_ne!(last.id, first.id, "another priority's entry");
    assert_eq!((&last.head, last.priority), (&Some(head.clone()), Some(9)));
    let states: Vec<SubmissionState> = queue
        .submissions("/r", "fix/one")
        .into_iter()
        .map(|submission| submission.state)
        .collect();
    assert_eq!(
        states,
        vec![SubmissionState::Withdrawn, SubmissionState::Waiting]
    );
    assert_eq!(
        queue.log.of("submit"),
        [5, 5, 9].map(|at| format!("submit fix/one {head} main at {at}"))
    );
}

/// seam-fakes' "Held and let go" and seam-contracts' "Given until
/// confirmed".
#[test]
fn the_fake_merge_queue_holds_a_branch() {
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    git.set_branch("/r", "fix/one", &base);
    git.set_branch("/r", "train/x", &base);
    let queue = FakeMergeQueue::new(git.clone());
    let at = place_ref();
    let named = PlaceRef {
        location: "/r/places/train--x".into(),
        branch: "train/x".into(),
        ..place_ref()
    };
    let one = submitted(queue.submit(
        &at,
        &a_submission(),
        &worktree(git.commit("/r", "fix/one", &["a"])),
        0,
    ));
    let by_name = submitted(queue.submit(
        &named,
        &a_submission(),
        &SubmitHead::Branch {
            branch: "train/x".into(),
            revision: git.commit("/r", "train/x", &["b"]),
        },
        0,
    ));
    let read = |id: &str| match queue.read_entry("/r", "main", id) {
        SubmissionRead::Found { submission } => submission,
        other => panic!("entry #{id} read {other:?}"),
    };
    let hold = BranchHold {
        check: "root:format".into(),
        file: "src/lib.rs".into(),
        since: 100,
    };
    queue.hold_branch("/r", "main", &hold, &[&one.id, &by_name.id]);
    let key = format!("{}:held-100", one.id);
    let notice = vec![Owed {
        submission: one.id.clone(),
        outcome: SubmissionOutcome::BranchHeld {
            branch: "main".into(),
            hold: hold.clone(),
        },
        key: Some(key.clone()),
    }];
    for _ in 0..2 {
        assert_eq!(handed(queue.inbox(&at)), notice, "given until confirmed");
    }
    assert_eq!(handed(queue.inbox(&named)), vec![], "an entry by name");
    queue.run_round("/r", "main");
    let waits = |id: &str| {
        let entry = read(id);
        assert_eq!(
            (entry.state, entry.branch_hold),
            (SubmissionState::Waiting, Some(hold.clone())),
            "#{id}"
        );
    };
    waits(&one.id);
    waits(&by_name.id);
    queue.confirm(&at, &key);
    queue.hold_branch("/r", "main", &hold, &[&one.id]);
    assert_eq!(handed(queue.inbox(&at)), vec![], "once confirmed");
    waits(&one.id);

    queue.release_branch("/r", "main");
    assert_eq!(read(&one.id).branch_hold, None);
    let later = BranchHold { since: 200, ..hold };
    queue.hold_branch("/r", "main", &later, &[&one.id]);
    assert_eq!(handed(queue.inbox(&at)).len(), 1, "a later hold's notice");
    queue.release_branch("/r", "main");
    assert_eq!(handed(queue.inbox(&at)), vec![], "the hold ended");
    queue.run_round("/r", "main");
    for id in [&one.id, &by_name.id] {
        let entry = read(id);
        assert!(
            matches!(entry.state, SubmissionState::Landed { .. }) && entry.branch_hold.is_none(),
            "#{id} after the hold: {entry:?}"
        );
    }
}

/// seam-fakes' "Each state".
#[test]
fn the_fake_merge_queue_scripts_a_requests_state() {
    let queue = FakeMergeQueue::new(FakeGit::new());
    let read = |is: RequestIs| {
        queue.set_request("/r", "56", is);
        queue.read_request(&place_ref(), "56")
    };
    assert_eq!(read(RequestIs::Open), RequestRead::Held);
    for (is, why) in [
        (RequestIs::Closed, "closed"),
        (RequestIs::Gone, "gone"),
        (RequestIs::Draft, "draft"),
    ] {
        match read(is) {
            RequestRead::NotHeld { words } => {
                assert!(words.contains("#56") && words.contains(why), "{words}")
            }
            other => panic!("a request that is {why} read {other:?}"),
        }
    }
    assert_eq!(
        read(RequestIs::Unreadable("the forge is down".into())),
        RequestRead::CouldNotRead {
            reason: "the forge is down".into()
        }
    );
    assert_eq!(
        queue.log.of("read_request"),
        vec!["read_request #56 of fix/one"; 5]
    );
}

/// seam-fakes' "Each scripted".
#[test]
fn the_fake_merge_queue_scripts_how_an_entry_ends() {
    let git = FakeGit::new();
    let base = git.init("/r", "main");
    git.set_branch("/r", "fix/one", &base);
    let queue = FakeMergeQueue::new(git.clone());
    let head = worktree(git.commit("/r", "fix/one", &["a"]));
    let submit = || match queue.submit(&place_ref(), &a_submission(), &head, 0) {
        Submitted::Submitted { submission } => submission.id,
        other => panic!("the submit answered {other:?}"),
    };
    let state = |id: &str| match queue.read_entry("/r", "main", id) {
        SubmissionRead::Found { submission } => Some(submission.state),
        SubmissionRead::None => None,
        other => panic!("entry #{id} read {other:?}"),
    };
    let failed = |words: &str| {
        Some(SubmissionState::Failed {
            words: words.into(),
        })
    };

    let first = submit();
    queue.decide_entry("/r", &first, Plan::Fail("test x failed".into()));
    assert_eq!(state(&first), failed("test x failed"), "decided by its id");
    queue.forget_entry("/r", &first);
    assert_eq!(state(&first), None, "taken off the records");

    let second = submit();
    queue.decide_at_next_submit(Plan::Fail("test y failed".into()));
    let third = submit();
    assert_eq!(
        state(&second),
        failed("test y failed"),
        "decided as the next was asked"
    );
    assert_eq!(state(&third), Some(SubmissionState::Waiting));

    queue.refuse_entry_reads(Some("the store is locked"));
    assert_eq!(
        queue.read_entry("/r", "main", &third),
        SubmissionRead::CouldNotRead {
            reason: "the store is locked".into()
        }
    );
    assert!(
        matches!(
            queue.read_submission("/r", "fix/one").read,
            SubmissionRead::Found { .. }
        ),
        "the read by an id fails alone"
    );
    queue.refuse_entry_reads(None);

    queue.plan_submits(vec![Plan::AnswerLost(Box::new(Plan::Land))]);
    assert!(matches!(
        queue.submit(&place_ref(), &a_submission(), &head, 0),
        Submitted::Refused { .. }
    ));
    let made = queue.submissions("/r", "fix/one").pop().expect("an entry");
    assert!(
        made.id != third && made.state.open(),
        "the lost answer's entry"
    );

    // One that got no answer, made or not.
    queue.plan_submits(vec![
        Plan::NoAnswer("no answer".into()),
        Plan::MadeWithNoAnswer(Box::new(Plan::Land), "no answer".into()),
    ]);
    for made in [0, 1] {
        let before = queue.submissions("/r", "fix/one").len();
        assert_eq!(
            queue.submit(&place_ref(), &a_submission(), &head, 0),
            Submitted::Unanswered {
                reason: "no answer".into()
            }
        );
        let after = queue.submissions("/r", "fix/one").len();
        assert_eq!(after - before, made, "the entries it made");
    }
    assert_eq!(state(&third), Some(SubmissionState::Withdrawn));
}

/// seam-contracts' "Scripted by the fake".
#[test]
fn the_fake_submitter_scripts_a_refusal_and_no_answer() {
    let submitter = FakeSubmitter::default();
    let submit = || {
        submitter.act(&SubmitterAct::Submit {
            place: PlaceId::new("/r/places/fix--one"),
            retried: true,
        })
    };
    submitter.refuse(Some("nothing to submit"));
    assert_eq!(submit(), Err(NotMade::Refused("nothing to submit".into())));
    submitter.leave_unanswered(Some("flume host closed the connection"));
    let unanswered = submit().expect_err("no answer");
    assert_eq!(
        unanswered,
        NotMade::Unanswered("flume host closed the connection".into())
    );
    assert!(unanswered.to_string().contains("not known yet"));
    submitter.leave_unanswered(None);
    assert_eq!(submit(), Ok(()));
}
