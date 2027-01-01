//! A caller's keyed answers through the command line over the fakes:
//! `needs --to`, `retry --answers` and `message --answers`. Each command's words are parsed as flume's binary parses
//! them and asked of one core built over the conformance world, whose
//! change `plan` in `east` waits on construct's stop-short naming `ops`.
//! The fakes keep construct's agent open for its answer, which the
//! printed command cannot (an-agent-that-needs-an-answer-is-kept-open-for-a-time).
//! A launch's `--take-up` runs over the same fakes, which stand for the
//! repository of a scratch folder that `--repository` names.

use crate::common;
use flume::commands;
use flume_conformance::engine::caller_acts::asks_ops;
use flume_conformance::engine::role_waking::{configure_at, planner_run};
use flume_conformance::engine::world::{launch, launched, Offer, World};
use flume_core::{Answer, LaunchOrEnd, PlaceStatus};
use flume_seams::*;
use serde_json::Value;

/// The key of construct's first stop-short, as the inbox and status give
/// it.
const KEY: &str = "stage/construct/1/ended-short";

/// What flume printed for `words`, asked of a core built over `world`
/// in an environment that sets no variable, and its exit status.
fn run(world: &World, words: &[&str]) -> (String, u8) {
    run_in(world, &[], words)
}

/// What flume printed for `words` in the environment `env`, asked of a
/// core built over `world`, and its exit status.
fn run_in(world: &World, env: &[(&str, &str)], words: &[&str]) -> (String, u8) {
    let outcome = commands::run(
        std::iter::once("flume").chain(words.iter().copied()),
        &|name| {
            env.iter()
                .find(|(given, _)| *given == name)
                .map(|(_, value)| value.to_string())
        },
        &|| Ok(world.engine()),
        &|| Ok(()),
    );
    (outcome.text, outcome.code)
}

/// The answer `words` printed as its JSON, exiting 0.
fn answered(world: &World, words: &[&str]) -> Answer {
    let (text, code) = run(world, words);
    assert_eq!(code, 0, "{words:?}: {text}");
    serde_json::from_str(text.trim()).unwrap_or_else(|error| panic!("{error}: {text}"))
}

/// The refusal's reason `words` printed in the JSON form, exiting 1.
fn refused(world: &World, words: &[&str]) -> String {
    let (text, code) = run(world, words);
    assert_eq!(code, 1, "{words:?}: {text}");
    let answer: Value = serde_json::from_str(text.trim()).expect("the refusal's JSON");
    answer["refused"]["refusal"]["reason"]
        .as_str()
        .unwrap_or_else(|| panic!("no reason: {text}"))
        .to_string()
}

/// The place's status an act answered with, the act checked.
fn acted(answer: Answer, act: Act) -> PlaceStatus {
    match answer {
        Answer::Acted {
            act: done,
            status: Some(status),
            ..
        } if done == act => status,
        other => panic!("{act:?} answered {other:?}"),
    }
}

/// The answer the end keyed construct's first stop-short holds, as status
/// gives it.
fn answer_on(status: &PlaceStatus) -> Option<AnswerHeld> {
    status
        .ends
        .iter()
        .find(|end| end.key.to_string() == KEY)
        .unwrap_or_else(|| panic!("no end keyed {KEY}: {:?}", status.ends))
        .end
        .answer
        .clone()
}

/// The fake terminal's closes of the change `plan`'s agents.
fn closes(world: &World) -> usize {
    world
        .terminal
        .log
        .calls()
        .into_iter()
        .filter(|call| call.starts_with("close") && call.contains("change--plan"))
        .count()
}

#[test]
fn a_retry_naming_its_key() {
    // The retry answers with the place's status, its answer recorded on the
    // stop-short with its key.
    let world = World::new();
    let (id, _) = asks_ops(&world, None).expect("construct asks ops");
    let retried = acted(
        answered(
            &world,
            &[
                "retry",
                &id.to_string(),
                "--stage",
                "construct",
                "--answers",
                KEY,
                "--words",
                "yes",
                "--json",
            ],
        ),
        Act::Retry,
    );
    let answer = answer_on(&retried).expect("no answer recorded on the stop-short");
    assert_eq!(
        (
            answer.words.as_str(),
            answer.act,
            answer.key.map(|key| key.to_string())
        ),
        ("yes", Act::Retry, Some(KEY.to_string()))
    );
}

#[test]
fn no_command_takes_a_hold() {
    // Work has no hold: the command, the launch's options, the MCP tool's
    // arguments and an offer that asks for one are each refused, and
    // nothing is launched (each-wait-names-whom-or-what-it-waits-on).
    let world = World::new();
    let launching = [
        "launch", "--kind", "fix", "--name", "one", "--base", "main", "--brief", "x",
    ];
    let with = |more: &[&'static str]| [&launching[..], more].concat();
    for (words, unknown) in [
        (vec!["hold", "fix--one", "--submission", "x"], "'hold'"),
        (with(&["--hold", "code"]), "'--hold'"),
        (with(&["--hold-submission"]), "'--hold-submission'"),
    ] {
        let (text, code) = run(&world, &words);
        assert_eq!(code, 2, "{words:?}: {text}");
        assert!(text.contains(unknown), "{words:?}: {text}");
    }
    for (argument, given) in [
        ("hold", serde_json::json!(["code"])),
        ("hold_submission", serde_json::json!(true)),
    ] {
        let mut arguments = serde_json::json!({ "kind": "fix", "name": "one", "brief": "x" });
        arguments[argument] = given;
        let (answer, error) = over_mcp(&world, "launch", arguments);
        assert!(error, "{argument}: {answer}");
        let reason = answer["refused"]["refusal"]["reason"].to_string();
        assert!(
            reason.contains(&format!("takes no argument {argument}")),
            "{reason}"
        );
    }
    world.offers_drive().speak(flume_events::VERSIONS);
    world.keep_clone();
    let mut offer = Offer::new("launch-a", 1, world.host.now() + 30 * 60);
    offer.hold_submission = true;
    world.bring_offer(&offer);
    world.decide_offers().expect("the offers decided");
    let declines = world.declines();
    assert_eq!(declines.len(), 1, "the declines: {declines:?}");
    assert!(declines[0].4.contains("work has no hold"), "{declines:?}");
    assert_eq!(world.place.log.count("make"), 0, "places made");
}
/// A keyed answer by `verb`, `message` or its alias `tell`: construct's
/// agent kept open takes it as its answer, recorded by a message with the
/// key; a second naming the key is refused, naming the answer taken.
fn answers_naming_its_key(verb: &str) {
    let world = World::new();
    let (id, _) = asks_ops(&world, Some("1h")).expect("construct asks ops");
    let place = &id.to_string();
    let told = acted(
        answered(&world, &[verb, place, "--answers", KEY, "yes", "--json"]),
        Act::Message,
    );
    let answer = answer_on(&told).expect("no answer recorded on the stop-short");
    assert_eq!(
        (
            answer.words.as_str(),
            answer.act,
            answer.key.map(|key| key.to_string()),
            answer.session.is_some()
        ),
        ("yes", Act::Message, Some(KEY.to_string()), true)
    );
    let again = refused(&world, &[verb, place, "--answers", KEY, "no", "--json"]);
    assert!(
        again.contains(KEY) && again.contains("yes") && again.contains("taken once"),
        "{again}"
    );
}

#[test]
fn a_tell_naming_its_key() {
    // `tell`, message's alias, answers as `flume message` does, its act
    // `message`.
    answers_naming_its_key("tell");
}

#[test]
fn a_message_naming_its_key() {
    // A message naming the key: its act `message`, the message delivered
    // as the answer to that stop-short.
    answers_naming_its_key("message");
}

#[test]
fn a_command_that_does_not_reach_flume_host_acts_on_nothing() {
    // A command reaches flume host before it acts
    // (each-command-of-flume-asks-flume-host): where the reach is
    // refused, the message is refused with its words, the core is never
    // built and the agent receives nothing.
    let world = World::new();
    let id = world
        .begun("build", Some(Deliverable::Commits), "one")
        .expect("build begun");
    let place = id.to_string();
    let work = World::identity("build", "one", "work", 1);
    let before = world.terminal.sent_to(&work);
    let built = std::cell::Cell::new(false);
    let outcome = commands::run(
        ["flume", "message", &place, "go on", "--json"],
        &|_| None,
        &|| {
            built.set(true);
            Ok(world.engine())
        },
        &|| Err("flume host answers on no socket at /nowhere/host.sock".into()),
    );
    assert_eq!(outcome.code, 1, "{}", outcome.text);
    assert!(
        outcome.text.contains("/nowhere/host.sock"),
        "{}",
        outcome.text
    );
    assert!(!built.get(), "the core was built");
    assert_eq!(
        world.terminal.sent_to(&work),
        before,
        "the agent received words"
    );
}

/// The command-line spec's scenario "The option refused".
#[test]
fn message_takes_no_bound() {
    // A message waits as long as its agent takes to read it, so `flume
    // message` knows no `--within`: it exits with a usage error naming the
    // option and records nothing, and its help names `flume inbox` and no
    // bound.
    let world = World::new();
    let id = world
        .begun("build", Some(Deliverable::Commits), "one")
        .expect("build begun");
    let place = &id.to_string();
    let (text, code) = run(&world, &["message", place, "words", "--within", "1m"]);
    assert_eq!(code, 2, "{text}");
    assert!(text.contains("--within"), "{text}");
    // The next message is the only one its address holds.
    let messaged = acted(
        answered(&world, &["message", place, "go on", "--json"]),
        Act::Message,
    );
    assert_eq!(messaged.messages.len(), 1, "{:?}", messaged.messages);
    let words = help(&world, "message");
    assert!(words.contains("`flume inbox`"), "{words}");
    assert!(!words.contains("--within"), "{words}");
}

#[test]
fn tell_runs_as_message() {
    // For a caller not yet moved to `message`, `flume tell` runs as
    // `flume message`: the words wait at the address of the place's agent,
    // the answer is the one `flume message` gives, its act `message`, but
    // for the message each records, and the help lists `message` alone.
    let world = World::new();
    let id = world
        .begun("build", Some(Deliverable::Commits), "one")
        .expect("build begun");
    let place = &id.to_string();
    let told = acted(
        answered(&world, &["tell", place, "go on", "--json"]),
        Act::Message,
    );
    let lines = |status: &flume_core::PlaceStatus| {
        status
            .messages
            .iter()
            .map(|message| message.line.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(lines(&told), ["go on"]);
    let messaged = acted(
        answered(&world, &["message", place, "go on", "--json"]),
        Act::Message,
    );
    assert_eq!(lines(&messaged), ["go on", "go on"]);
    assert_eq!(told.agent_address, messaged.agent_address);
    let (help, code) = run(&world, &["--help"]);
    assert_eq!(code, 0, "{help}");
    let commands: Vec<&str> = help
        .lines()
        .filter_map(|line| line.strip_prefix("  ")?.split_whitespace().next())
        .collect();
    assert!(commands.contains(&"message"), "{help}");
    assert!(!commands.contains(&"tell"), "{help}");
}

#[test]
fn a_bound_and_a_key_in_a_wrong_form() {
    // A stall's bound in a wrong form and a key in a wrong form are each
    // refused naming the forms, nothing launched and no agent ended.
    let world = World::new();
    let (id, _) = asks_ops(&world, None).expect("construct asks ops");
    let place = &id.to_string();
    let made = world.place.log.count("make");
    let reason = refused(
        &world,
        &[
            "launch",
            "--kind",
            "fix",
            "--name",
            "one",
            "--base",
            "main",
            "--brief",
            "x",
            "--stall-after",
            "soon",
            "--json",
        ],
    );
    assert_eq!(reason, "soon is no time: it is <n>, <n>s, <n>m or <n>h");
    assert_eq!(world.place.log.count("make"), made, "places made");

    let closed = closes(&world);
    let reason = refused(
        &world,
        &["retry", place, "--answers", "construct", "--json"],
    );
    assert_eq!(
        reason,
        format!("`construct` is no end's key: a key is {END_KEY_FORMS}")
    );
    assert_eq!(closes(&world), closed, "an agent was ended");
    assert_eq!(
        world.stage_state(&id, "construct"),
        Some(StageState::EndedShort)
    );
}

#[test]
fn a_retry_names_a_lost_stages_question_once() {
    // The question of a lost code stage, named by its key: the first retry
    // starts code again, and the second is refused as answered.
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x")))).expect("a fix");
    let id = World::id("fix", "one");
    world.settle(&id);
    world.host.reboot();
    world.restart();
    world.terminal.forget_all();
    world.settle(&id);
    let on = world.status(&id).expect("its status").waiting_on;
    let on = on.expect("it waits on its caller");
    assert_eq!(
        serde_json::to_value(&on).expect("it writes")["cut_off_by"],
        "computer_stopped"
    );
    let key = flume_core::drive::wait_key(&on).expect("its question's key");
    let retry = ["retry", id.0.as_str(), "--answers", &key, "--json"];
    answered(&world, &retry);
    let opened = world.terminal.log.count("open");
    let why = refused(&world, &retry);
    assert!(why.contains("was answered"), "{why}");
    assert_eq!(world.terminal.log.count("open"), opened);
}

#[test]
fn settle_on_quiet_starts_a_conversations_quiet_again() {
    // A research place's talk, read quiet at t, takes a turn no settle reads
    // and is quiet again at t plus 50 minutes, when its own quiet runs `flume
    // settle <place> --on-quiet`; a settle at t plus 70 minutes does not
    // hibernate it, its quiet running from the on-quiet settle.
    let world = World::new();
    let id = world
        .researching(launch("research", "one", Some("weigh it")))
        .expect("talk begun");
    let talk = World::identity("research", "one", "talk", 1);
    world.settle(&id);
    let t = world.host.now();
    world.terminal.set_state(&talk, AgentState::Working);
    world.host.advance(50 * 60);
    world.terminal.set_state(&talk, AgentState::Waiting);
    let place = &id.to_string();
    match answered(&world, &["settle", place, "--on-quiet", "--json"]) {
        Answer::Settled { .. } => {}
        other => panic!("the settle answered {other:?}"),
    }
    let first_quiet = |world: &World| {
        world.held(&id).expect("held").stages[0]
            .start
            .as_ref()
            .and_then(|start| start.first_quiet)
    };
    assert_eq!(first_quiet(&world), Some(t + 50 * 60));
    world.host.advance(20 * 60);
    world.settle(&id);
    assert_eq!(world.stage_state(&id, "talk"), Some(StageState::Begun));
    assert_eq!(
        world
            .terminal
            .log
            .calls()
            .into_iter()
            .filter(|call| call.starts_with("close"))
            .count(),
        0,
        "talk's agent closed"
    );
    world.host.advance(40 * 60);
    world.settle(&id);
    assert_eq!(
        world.stage_state(&id, "talk"),
        Some(StageState::Hibernating)
    );
}

/// The planner's address, which acme declares with a run.
const PLANNER: &str = "east/planner";

/// The deliveries the stores hold keyed as a message's.
fn message_keys(world: &World) -> Vec<String> {
    world
        .owing()
        .deliveries
        .into_keys()
        .filter(|key| key.starts_with("message/"))
        .collect()
}

#[test]
fn a_message_to_an_address_answers_with_its_key() {
    // Through the binary, with the address's run live and working, the
    // JSON gives the key `message/east/planner/<token>`, the address and
    // its run live, and the exit is 0; the person's form gives the key
    // under the address.
    let world = World::new();
    configure_at(
        &world,
        PLANNER,
        "Read what is pending for you.",
        planner_run(None, None),
    );
    assert!(world.engine.wake(PLANNER).refusal().is_none());
    let planner = World::id("turn", "east-planner");
    world.settle(&planner);
    let agent = World::identity("turn", "east-planner", "plan", 1);
    world.terminal.set_state(&agent, AgentState::Working);
    let (text, code) = run(
        &world,
        &["message", PLANNER, "look at the nightly job", "--json"],
    );
    assert_eq!(code, 0, "{text}");
    let answer: Value = serde_json::from_str(text.trim()).expect("the answer's JSON");
    let messaged = &answer["messaged"];
    let key = messaged["key"].as_str().expect("a key");
    let token = key
        .strip_prefix("message/east/planner/")
        .unwrap_or_else(|| panic!("the key {key}"));
    assert!(
        token.len() == 8 && token.chars().all(|c| c.is_ascii_hexdigit()),
        "{key}"
    );
    assert_eq!(
        (&messaged["address"], &messaged["found"], &messaged["run"]),
        (
            &Value::from(PLANNER),
            &Value::from("live"),
            &Value::from(planner.0.as_str())
        ),
        "{answer}"
    );
    let (text, code) = run(&world, &["message", PLANNER, "and the weekly one"]);
    assert_eq!(code, 0, "{text}");
    assert!(
        text.starts_with("messaged east/planner: message/east/planner/")
            && text.contains("is live, and takes it at its next wait"),
        "{text}"
    );
    assert_eq!(message_keys(&world).len(), 2);
}

#[test]
fn a_target_names_an_address_or_a_place() {
    // The caller-acts scenario "An address and a place": an address is a
    // delivery at it; a place, named here by the location the fakes' world
    // holds it at, is a delivery at the address of its agent, which is
    // typed the notice of it and none of its words; and `./east/planner`
    // is a place's location, never the address.
    let world = World::new();
    configure_at(
        &world,
        PLANNER,
        "Read what is pending for you.",
        planner_run(None, None),
    );
    answered(&world, &["message", PLANNER, "words", "--json"]);
    assert_eq!(message_keys(&world).len(), 1, "the delivery at the address");
    let id = world
        .begun("fix", Some(Deliverable::Commits), "one")
        .expect("fix begun");
    let work = World::identity("fix", "one", "work", 1);
    let place = &id.to_string();
    acted(
        answered(&world, &["message", place, "words", "--json"]),
        Act::Message,
    );
    let address = world.address(&id).expect("the address of its agent");
    let recorded: Vec<String> = message_keys(&world)
        .into_iter()
        .filter(|key| key.starts_with(&format!("message/{address}/")))
        .collect();
    assert_eq!(recorded.len(), 1, "the delivery at {address}: {recorded:?}");
    assert_eq!(
        world.terminal.sent_to(&work).last(),
        Some(
            &world
                .notice(&address, &[&recorded[0]])
                .expect("the notice of the message")
        )
    );
    let refusal = refused(&world, &["message", "./east/planner", "words", "--json"]);
    assert!(
        refusal.contains("no place") && refusal.contains("/east/planner"),
        "{refusal}"
    );
    assert_eq!(
        message_keys(&world).len(),
        2,
        "a delivery at ./east/planner"
    );
}

/// The child call of a command over the fakes: the kit's scripted call,
/// which answers no git, since a place named by its location runs none.
fn no_git() -> Result<flume::git::ChildCall, String> {
    Ok(flume::git::ChildCall::of(std::sync::Arc::new(
        weir_resident::kit::Scripted::default(),
    )))
}

/// What `flume relay` wrote, line by line as JSON, serving the place
/// `place` over `world` with `input`, and its exit.
fn relay(world: &World, place: &str, input: &str) -> (Vec<Value>, u8) {
    let mut output = vec![];
    let code = commands::relay::serve(
        place,
        std::io::Cursor::new(input.as_bytes().to_vec()),
        &mut output,
        &|| Ok(world.engine()),
        None,
    );
    let text = String::from_utf8(output).expect("the relay writes text");
    let lines = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap_or_else(|error| panic!("{error}: {line}")))
        .collect();
    (lines, code)
}

/// A fix named one launched over `world`, its code agent live and
/// showing `ready`; its place's location.
fn a_live_fix(world: &World) -> String {
    let answer = world
        .engine
        .launch(&flume_conformance::engine::world::launch(
            "fix",
            "one",
            Some("x"),
        ));
    assert!(matches!(answer, Answer::Launched { .. }), "{answer:?}");
    world
        .terminal
        .set_screen(&World::identity("fix", "one", "code", 1), Some("ready"));
    World::id("fix", "one").to_string()
}

#[test]
fn relay_writes_screens_and_types_each_line_of_input() {
    // Lines out and in: the agent's screen first, the text and the keys
    // typed through the fake's relay, and the relayed answer last, ended
    // by the caller.
    let world = World::new();
    let place = a_live_fix(&world);
    world.terminal.log.clear();
    let events = world.drive.events();
    let (lines, code) = relay(
        &world,
        &place,
        "{\"text\":\"yes\"}\n{\"keys\":[\"ctrl+c\",\"enter\"]}\n",
    );
    assert_eq!(code, 0, "{lines:?}");
    assert_eq!(world.drive.events(), events, "a relay writes no event");
    assert_eq!(lines.first(), Some(&serde_json::json!({"screen": "ready"})));
    let agent = World::identity("fix", "one", "code", 1).to_string();
    assert_eq!(
        lines.last(),
        Some(&serde_json::json!({"relayed": {
            "place": place,
            "agent": agent,
            "ended": "caller",
        }})),
        "{lines:?}"
    );
    let typed: Vec<String> = world
        .terminal
        .log
        .of("relay")
        .into_iter()
        .filter(|call| call.starts_with("relay text") || call.starts_with("relay keys"))
        .collect();
    assert_eq!(typed, vec!["relay text", "relay keys ctrl+c enter"]);
    assert_eq!(
        world
            .terminal
            .sent_to(&World::identity("fix", "one", "code", 1))
            .last()
            .map(String::as_str),
        Some("yes"),
        "enter submitted what was typed"
    );
}

#[test]
fn relay_gives_back_what_it_cannot_type_and_a_refusal_alone() {
    // Input flume cannot read: an untyped line for each line flume cannot
    // read, the key's naming it and flume's names, nothing for an empty
    // line, and the text after typed.
    let world = World::new();
    let place = a_live_fix(&world);
    let (lines, code) = relay(
        &world,
        &place,
        "hello\n{\"keys\":[\"hyper+x\"]}\n\n{\"text\":\"ok\"}\n",
    );
    assert_eq!(code, 0, "{lines:?}");
    let untyped: Vec<&str> = lines
        .iter()
        .filter_map(|line| line["untyped"].as_str())
        .collect();
    assert_eq!(untyped.len(), 2, "{lines:?}");
    assert!(!untyped[0].contains("hello"), "{}", untyped[0]);
    assert!(
        untyped[1].contains("hyper+x") && untyped[1].contains("pageup, pagedown"),
        "{}",
        untyped[1]
    );
    assert_eq!(
        world
            .terminal
            .typed(&World::identity("fix", "one", "code", 1))
            .map(|(typed, _)| typed),
        Some("ok".to_string())
    );
    // A refusal is the only line: a place whose first stage waits for
    // room.
    let world = World::new();
    world.host.set_bound(Some(1));
    a_live_fix(&world);
    let answer = world
        .engine
        .launch(&flume_conformance::engine::world::launch(
            "fix",
            "two",
            Some("x"),
        ));
    assert!(matches!(answer, Answer::Launched { .. }), "{answer:?}");
    let two = World::id("fix", "two").to_string();
    let (lines, code) = relay(&world, &two, "{\"text\":\"never\"}\n");
    assert_eq!(code, 1, "{lines:?}");
    assert_eq!(lines.len(), 1, "{lines:?}");
    let reason = lines[0]["refused"]["refusal"]["reason"]
        .as_str()
        .unwrap_or_else(|| panic!("no refusal: {lines:?}"));
    assert!(
        reason.contains(&two) && reason.contains("no live agent"),
        "{reason}"
    );
}

#[test]
fn relays_help_names_its_lines_and_no_caller() {
    // The relay's help names its lines and no caller
    // (flumes-pages-and-help-speak-to-any-hosts-operator).
    let world = World::new();
    let (text, code) = run(&world, &["relay", "--help"]);
    assert_eq!(code, 0, "{text}");
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    for named in [
        "a person's screen and keys",
        "JSON line",
        "{\"text\":",
        "{\"keys\":",
        "ends when its input closes",
        "the agent's terminal goes",
    ] {
        assert!(words.contains(named), "the help names no {named}: {text}");
    }
    // A terminal's name in the help's source is the no-tool check's to
    // find (conformance:test), so this test names no terminal
    // (code-outside-a-profile-names-no-tool).
    for caller in ["Boomdrive", "boomdrive", "runner", "crew"] {
        assert!(!words.contains(caller), "the help names {caller}: {text}");
    }
}

/// What `<command> --help` prints, its whitespace made single spaces.
fn help(world: &World, command: &str) -> String {
    let (text, code) = run(world, &[command, "--help"]);
    assert_eq!(code, 0, "{command} --help: {text}");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn each_commands_help_says_its_words() {
    // Each command's help says its words: needs --to's says a role alone is
    // the place's own stream's, hold's names the waiting move and its bound,
    // retry's and message's the key an answer names, launch --recipient's a
    // role's address of any stream, a name no pane holds collecting its ends
    // and the answerer behind the place's stream, inbox's the place it may be
    // given, `--confirm` and `--after`, that an end it gives stays owed until
    // its recipient confirms it or a later delivery, that `--after` reads
    // past a reader's own position in a drive's store recording nothing, and
    // `--drive`, confirm's the keys and
    // `--recipient`, wait's `--confirm`, each of confirm's and wait's that a
    // hand-over delivers nothing and a confirm delivers each delivery up to
    // the key's, list's that status gives a place's every fact, wake's that an
    // address is a role a source declares for a stream the host declares,
    // take's that the base place takes its base in through the merge queue
    // with its checks and no agent, only a conflict or a failure launching its
    // fix, and host's that it holds a socket to the cloud of each account the
    // host is attached to and a host attached to none opens none, citing no
    // claim and naming no hosting, and clone's that it gives the folder of
    // the host's clone of a repository and when it was last fetched and
    // fetches nothing, and merge's its options and that the same number asked
    // again is the same request; none names a word of ours, launch's names
    // no `--caller`, and needs' never says "cannot deliver past"
    // (flumes-pages-and-help-speak-to-any-hosts-operator).
    let world = World::new();
    for (command, said) in [
        ("merge", "--number <NUMBER>"),
        ("merge", "--head <COMMIT>"),
        ("merge", "--cancel"),
        ("merge", "--drive <DRIVE>"),
        ("merge", "The same number asked again is the same request"),
        ("needs", "--to <ROLE OR ADDRESS>"),
        ("needs", "a role alone, `<role>`, is the place's own stream's, and an address, `<stream>/<role>`, any stream's"),
        ("needs", "in place of the place's recipients"),
        ("needs", "--found The stage found work a stage before its own must do again"),
        ("retry", "--answers <KEY>"),
        ("retry", "taken only while the place waits on that stop-short and only once"),
        ("message", "--answers <KEY>"),
        ("message", "its agent kept open for its answer"),
        ("message", "a role's address, `<stream>/<role>`"),
        ("message", "the words wait at the agent's address"),
        ("message", "a notice of one line tells it"),
        ("message", "reads them whole by `flume inbox`"),
        ("launch", "a role's address, `<stream>/<role>`, of any stream"),
        ("launch", "the answerer behind the place's stream"),
        ("launch", "A name no pane holds is sent no notice"),
        ("launch", "until it collects them by `flume inbox` or `flume wait` as that name"),
        ("inbox", "[PLACE]"),
        ("inbox", "--confirm"),
        ("inbox", "--after <NUMBER>"),
        ("inbox", "an inbox naming a place collects that place's ends alone"),
        ("inbox", "an end the inbox gives stays owed until its recipient confirms it or a later delivery"),
        ("inbox", "`--after` reads past a reader's own position in a drive's store, recording nothing"),
        ("inbox", "--drive <DRIVE>"),
        ("inbox", "once it was tidied, those kept for it, each as `<place>@<at>`, which names that one alone"),
        ("confirm", "<KEY>..."),
        ("confirm", "--recipient <RECIPIENT>"),
        ("confirm", "a hand-over delivers nothing until its recipient confirms it"),
        ("confirm", "A confirm delivers each delivery up to the key's"),
        ("wait", "--confirm"),
        ("wait", "A hand-over delivers nothing until its recipient confirms it"),
        ("wait", "a confirm delivers each delivery up to the key's"),
        ("list", "A line for each place on the host and each stream it declares"),
        ("list", "reading only what flume keeps"),
        ("list", "a place that landed or was dropped left out unless `--all` is given"),
        ("list", "`flume status <place>` gives a place's every fact"),
        ("list", "--all Every place, those that landed or were dropped among them"),
        ("wake", "Wake a role's address, `<stream>/<role>`: a role a source of the host declares in its roles file, for a stream the host declares"),
        ("wake", "launched in the address's stream where none stands"),
        ("wake", "An address carried to another host, declared by no source or by two, or whose stream the host does not declare is refused, saying why"),
        ("wake", "<ADDRESS> The role's address, `<stream>/<role>`"),
        ("take", "The base place takes its base in through the merge queue"),
        ("take", "with the base place's checks and no agent"),
        ("take", "only a conflict or a failure launches its fix"),
        ("host", "It holds a socket to the cloud of each account the host is attached to"),
        ("host", "a host attached to no account opens none"),
        ("clone", "<REPOSITORY>"),
        ("clone", "The folder of the host's clone of the repository at the address `<owner>/<name>`"),
        ("clone", "when that clone was last fetched, read from the clone and the fetcher's record"),
        ("clone", "It fetches nothing"),
    ] {
        let words = help(&world, command);
        assert!(
            words.contains(said),
            "{command}'s help says not {said:?}: {words}"
        );
    }
    for (command, unsaid) in [
        ("needs", "partition"),
        ("needs", "cannot deliver past"),
        ("retry", "partition"),
        ("message", "partition"),
        ("message", "--within"),
        ("launch", "partition"),
        ("launch", "--caller"),
        ("inbox", "partition"),
        ("wake", "partition"),
        ("wake", "[roles]"),
        ("host", "hosting"),
        ("host", "a-host-has-no-runner"),
    ] {
        let words = help(&world, command);
        assert!(
            !words.contains(unsaid),
            "{command}'s help says {unsaid:?}: {words}"
        );
    }
}

#[test]
fn a_key_no_end_is_under_is_refused_naming_it() {
    // A key no end is under is refused naming it, in the JSON form,
    // exiting 1.
    let world = World::new();
    let reason = refused(
        &world,
        &[
            "confirm",
            "no/such/key",
            "--recipient",
            "boomdrive",
            "--json",
        ],
    );
    assert!(reason.contains("no/such/key"), "{reason}");
    assert!(reason.contains("`key`"), "{reason}");
}

#[test]
fn a_refused_act_exits_1_in_either_form() {
    // Done of a fix, a hibernate of a fix, forced or not, and a resume of
    // a fix that hibernates nothing are each refused naming the place,
    // exiting 1, the person's form beginning `refused: `; the core's
    // refusals are the scenarios' own.
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x")))).expect("the fix");
    world.settle(&World::id("fix", "one"));
    let place = World::id("fix", "one").to_string();
    for words in [
        &["done", &place][..],
        &["hibernate", &place],
        &["hibernate", &place, "--force"],
        &["resume", &place],
    ] {
        let json: Vec<&str> = words.iter().copied().chain(["--json"]).collect();
        let reason = refused(&world, &json);
        assert!(reason.contains(&place), "{words:?}: {reason}");
        let (text, code) = run(&world, words);
        assert_eq!(code, 1, "{words:?}: {text}");
        assert!(text.starts_with("refused: "), "{words:?}: {text}");
    }
    let reason = refused(&world, &["hibernate", &place, "--json"]);
    assert!(reason.contains("does not hibernate"), "{reason}");
}

#[test]
fn a_take_of_a_change_is_refused_through_the_command_line() {
    // `flume take <place> --json` naming a change place is a refusal
    // naming the place and that only a base place takes its base in,
    // exiting 1, and the merge queue is asked no take.
    let world = World::new();
    launched(
        &world
            .engine
            .launch(&launch("change", "plain", Some("plan it"))),
    )
    .expect("the change");
    let place = World::id("change", "plain").to_string();
    let reason = refused(&world, &["take", &place, "--json"]);
    assert!(
        reason.contains(&place) && reason.contains("only a base place takes its base in"),
        "{reason}"
    );
    assert!(world.queue.log.of("take").is_empty(), "a take was asked");
}

#[test]
fn a_watch_with_a_place_named_or_no_bound_is_refused_settling_nothing() {
    // A watch with a place named is refused naming `--every`, the places
    // it settles and the place, nothing settled and no watch recorded; a
    // bound that is no positive duration is refused the same.
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x")))).expect("the fix");
    let id = World::id("fix", "one");
    let before = world.held(&id).expect("the fix");
    assert_eq!(
        refused(&world, &["settle", &id.0, "--every", "2m", "--json"]),
        format!("--every settles the places where something is pending as a caller's watch over the host, and takes no place: {} was named", id.0)
    );
    for bound in ["0", "0m", "soon"] {
        let reason = refused(&world, &["settle", "--every", bound, "--json"]);
        assert!(reason.contains(bound), "--every {bound}: {reason}");
    }
    assert_eq!(world.held(&id), Some(before), "the fix after the refusals");
    assert!(
        world.store.read_host(&HostKey::Watch).is_none(),
        "a watch recorded by a refused settle"
    );
}

#[test]
fn the_recipient_an_inbox_defaults_to() {
    // An inbox naming no recipient where none is read is refused naming
    // each way to name one; $FLUME_PLACE naming a role's run collects as
    // its address; and the recipient the host reads from the command's
    // environment, $FLUME_RECIPIENT, before it.
    // Which recipient the core reads is the role-waking scenarios' own.
    let world = World::new();
    configure_at(
        &world,
        PLANNER,
        "Read what is pending for you.",
        planner_run(None, None),
    );
    assert!(world.engine.wake(PLANNER).refusal().is_none());
    let planner = World::id("turn", "east-planner");
    world.settle(&planner);
    world.host.set_recipient(None);

    let reason = refused(&world, &["inbox", "--json"]);
    for way in [
        "--recipient",
        "$FLUME_RECIPIENT",
        "a terminal's session",
        "a role's run",
        "a standing agent's pane",
    ] {
        assert!(reason.contains(way), "the refusal names no {way}: {reason}");
    }
    let recipient = |env: &[(&str, &str)]| {
        let (text, code) = run_in(&world, env, &["inbox", "--json"]);
        assert_eq!(code, 0, "{text}");
        let answer: Value = serde_json::from_str(text.trim()).expect("the answer's JSON");
        answer["inbox"]["recipient"].clone()
    };
    assert_eq!(recipient(&[("FLUME_PLACE", &planner.0)]), PLANNER);
    world.host.set_recipient(Some("ops"));
    assert_eq!(recipient(&[("FLUME_PLACE", &planner.0)]), "ops");
    let (text, code) = run(&world, &["inbox", "--recipient", "ops"]);
    assert_eq!(code, 0, "{text}");
    assert_eq!(text.trim(), "nothing pending for ops");
}

/// The replies of flume's MCP server to `requests`, each given an id in
/// turn, served over a core built over `world` in the environment `env`.
fn mcp(world: &World, env: &[(&str, &str)], requests: &[Value]) -> Vec<Value> {
    let input: String = requests
        .iter()
        .enumerate()
        .map(|(id, request)| {
            let mut request = request.clone();
            request["jsonrpc"] = "2.0".into();
            request["id"] = id.into();
            format!("{request}\n")
        })
        .collect();
    let mut output = Vec::new();
    commands::mcp::serve(
        input.as_bytes(),
        &mut output,
        &|name| {
            env.iter()
                .find(|(given, _)| *given == name)
                .map(|(_, value)| value.to_string())
        },
        &|| Ok(world.engine()),
        &no_git,
        None,
        // The server and the host each of one release, so no call is
        // refused for its release
        // (an-older-flume-mcp-server-refuses-each-call).
        Some("0.47.0"),
        &|| Ok("0.47.0".to_string()),
    );
    String::from_utf8(output)
        .expect("the replies")
        .lines()
        .map(|line| serde_json::from_str(line).expect("a reply's JSON"))
        .collect()
}

/// A tool's result as its JSON answer, and whether it is marked an error.
fn over_mcp(world: &World, tool: &str, arguments: Value) -> (Value, bool) {
    let replies = mcp(
        world,
        &[],
        &[serde_json::json!({
            "method": "tools/call",
            "params": { "name": tool, "arguments": arguments },
        })],
    );
    let result = &replies[0]["result"];
    let text = result["content"][0]["text"]
        .as_str()
        .expect("the result's text");
    (
        serde_json::from_str(text).expect("the result's JSON"),
        result["isError"] == true,
    )
}

#[test]
fn the_mcp_tools_listed() {
    // The MCP tools listed: status, message, launch, wake, hibernate and
    // resume, each with its input schema, status alone read-only.
    let replies = mcp(
        &World::new(),
        &[],
        &[serde_json::json!({"method": "tools/list"})],
    );
    let tools = replies[0]["result"]["tools"].as_array().expect("the tools");
    let names: Vec<&str> = tools
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert_eq!(
        names,
        ["status", "message", "launch", "wake", "hibernate", "resume"]
    );
    for tool in tools {
        assert_eq!(tool["inputSchema"]["type"], "object", "{tool}");
        assert_eq!(
            tool["annotations"]["readOnlyHint"],
            tool["name"] == "status",
            "{tool}"
        );
    }
    let required = |name: &str| {
        tools
            .iter()
            .find(|tool| tool["name"] == name)
            .map(|tool| tool["inputSchema"]["required"].clone())
            .unwrap_or_default()
    };
    assert_eq!(required("message"), serde_json::json!(["target", "words"]));
    assert_eq!(required("launch"), serde_json::json!(["kind", "name"]));
    assert_eq!(required("wake"), serde_json::json!(["address"]));
    assert_eq!(required("hibernate"), serde_json::json!(["place"]));
    assert_eq!(required("resume"), serde_json::json!(["place"]));
}

#[test]
fn an_act_over_mcp_answers_as_the_command_line_answers() {
    // A hibernate refused, a resume of nothing hibernating and a message,
    // each over MCP: each tool's result is the JSON the command line gives
    // for the same words, a refusal marked an error, and a refused resume
    // starts nothing
    // (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).
    let world = World::new();
    launched(&world.engine.launch(&launch("fix", "one", Some("x")))).expect("the fix");
    let id = World::id("fix", "one");
    world.settle(&id);
    let starts = |world: &World| world.held(&id).expect("the fix").stages[0].starts;
    let before = starts(&world);
    for (tool, arguments, words) in [
        (
            "hibernate",
            serde_json::json!({"place": id.0, "force": true}),
            vec!["hibernate", "--force", "--json", "--", &id.0],
        ),
        (
            "resume",
            serde_json::json!({"place": id.0}),
            vec!["resume", "--json", "--", &id.0],
        ),
    ] {
        let (answer, error) = over_mcp(&world, tool, arguments);
        assert!(error, "{tool}: {answer}");
        let (text, code) = run(&world, &words);
        assert_eq!(code, 1, "{text}");
        let by_hand: Value = serde_json::from_str(text.trim()).expect("the JSON");
        assert_eq!(answer, by_hand, "{tool}");
        let reason = answer["refused"]["refusal"]["reason"]
            .as_str()
            .unwrap_or_default();
        assert!(reason.contains(&id.0), "{tool}: {reason}");
    }
    assert_eq!(starts(&world), before, "a refused act started a stage");

    configure_at(
        &world,
        PLANNER,
        "Read what is pending for you.",
        planner_run(None, None),
    );
    let (answer, error) = over_mcp(
        &world,
        "message",
        serde_json::json!({"target": PLANNER, "words": "--look at the nightly job"}),
    );
    assert!(!error, "{answer}");
    let (text, code) = run(
        &world,
        &["message", PLANNER, "and the weekly one", "--json"],
    );
    assert_eq!(code, 0, "{text}");
    let by_hand: Value = serde_json::from_str(text.trim()).expect("the JSON");
    for answer in [&answer, &by_hand] {
        let messaged = &answer["messaged"];
        assert_eq!(messaged["address"], PLANNER, "{answer}");
        assert!(
            messaged["key"]
                .as_str()
                .is_some_and(|key| key.starts_with("message/east/planner/")),
            "{answer}"
        );
    }
    assert_eq!(
        answer
            .as_object()
            .map(|answer| answer.keys().collect::<Vec<_>>()),
        by_hand
            .as_object()
            .map(|answer| answer.keys().collect::<Vec<_>>()),
    );
}

#[test]
fn flume_host_reads_a_repositorys_binding_beside_the_places_and_no_line() {
    // The status flume host serves gives each repository asked by its folder
    // beside the places, its binding read; one asked with no repository gives
    // none; and a status of lines naming one is refused. What the binding
    // gives is the core's repository report's own tests'.
    use flume::served::{read_core, Asked};
    use flume_conformance::engine::world::REPOSITORY;
    let world = World::new();
    let build = || Ok(world.engine());
    let read = |asked: Asked| -> Value {
        serde_json::from_str(&read_core(&build, &asked)).expect("the answer's JSON")
    };
    let binding = read(Asked {
        repositories: vec![REPOSITORY.into()],
        ..Asked::default()
    });
    let repositories = binding["status"]["repositories"]
        .as_array()
        .unwrap_or_else(|| panic!("no repositories: {binding}"));
    assert_eq!(repositories.len(), 1, "{binding}");
    assert_eq!(repositories[0]["repository"], REPOSITORY, "{binding}");
    assert!(repositories[0]["binding"].is_object(), "{binding}");
    let plain = read(Asked::default());
    assert!(plain["status"].get("repositories").is_none(), "{plain}");
    let lines = read(Asked {
        line: true,
        repositories: vec![REPOSITORY.into()],
        ..Asked::default()
    });
    assert!(
        lines["refused"]["refusal"]["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("names no repository")),
        "{lines}"
    );
}

/// command-line's "A kept branch refused and then taken up": a fix
/// launched through the command line, a commit made on its branch, and the fix dropped and tidied, its
/// branch kept and printed; then a launch of the same fix naming no head,
/// refused naming the branch and its head with nothing made, and one
/// naming that head with `--take-up`, which answers the place on the
/// branch at that head. The conformance world's fakes stand for the
/// repository a scratch folder holds, which `--repository` names
/// (one-live-place-for-each-repository-kind-and-name).
#[test]
fn a_launch_takes_up_the_branch_flume_kept_by_its_head() {
    let scratch = common::Repository::new("take-up");
    let folder = scratch.name();
    let repository = commands::place::repository(Some(&scratch.dir)).expect("the repository");
    let world = World::new();
    world.git.init(&repository, "main");
    world.kinds.set_binding(
        &repository,
        Binding {
            place: Some("trees".into()),
            change: Some("plans".into()),
            merge_queue: Some("queue".into()),
            claims: None,
        },
    );
    world.stands_unready(&repository, "fix");
    let launch = |more: &[&str]| -> Vec<String> {
        [
            "--repository",
            &folder,
            "launch",
            "--kind",
            "fix",
            "--name",
            "one",
            "--base",
            "main",
            "--brief",
            "x",
        ]
        .iter()
        .chain(more)
        .map(|word| word.to_string())
        .collect()
    };
    let first = match answered(&world, &words(&launch(&["--json"]))) {
        Answer::Launched { place } => place,
        other => panic!("the first launch answered {other:?}"),
    };
    let id = PlaceId::new(first.place.0.clone());
    let head = world.git.commit(&repository, "fix/one", &["fixed.rs"]);

    let (tidied, code) = run(&world, &["drop", &id.0, "--force"]);
    assert_eq!(code, 0, "the drop: {tidied}");
    assert!(
        tidied.contains(&format!("kept the branch fix/one of {id}")),
        "the drop's tidy printed no kept branch: {tidied}"
    );
    assert!(world.held(&id).is_none(), "the dropped place is held");

    let (refusal, code) = run(&world, &words(&launch(&[])));
    assert_ne!(code, 0, "the launch naming no head: {refusal}");
    assert!(
        refusal.contains("fix/one") && refusal.contains(&head.0),
        "the refusal names not the branch and its head: {refusal}"
    );
    assert!(
        world.held(&id).is_none(),
        "a refused launch holds the place"
    );
    assert!(
        !world.place.exists(&id.0),
        "a refused launch made a worktree"
    );
    assert_eq!(world.place.log.count("make"), 1, "makes");

    let taken = match answered(&world, &words(&launch(&["--take-up", &head.0, "--json"]))) {
        Answer::Launched { place } => place,
        other => panic!("the take-up answered {other:?}"),
    };
    assert_eq!(
        (taken.place, taken.branch.as_str()),
        (id.clone(), "fix/one")
    );
    assert_eq!(
        world.place.log.of("take_up"),
        vec![format!("take_up {repository} fix/one {head} {id}")],
        "the take-ups"
    );
    assert_eq!(
        world.git.branch_head(&repository, "fix/one"),
        Some(head),
        "the branch's head"
    );
    assert_eq!(world.place.log.count("make"), 1, "makes");
}

/// A launch of the fix `one` under an id of the caller's own, asked twice
/// through the command line over a scratch repository: the second answers
/// with the place of the first, in its JSON and in the words that a person
/// reads, exits 0 and makes nothing. `flume launches` then gives the id with
/// the launch and, once a commit is made and the fix is dropped, the id, the
/// reason and the head of the branch that flume keeps with the end
/// (every-act-of-flume-is-safe-to-repeat).
#[test]
fn a_launch_by_its_id_is_answered_once_made_and_read_to_its_end() {
    let scratch = common::Repository::new("launch-id");
    let folder = scratch.name();
    let repository = commands::place::repository(Some(&scratch.dir)).expect("the repository");
    let world = World::new();
    world.git.init(&repository, "main");
    world.kinds.set_binding(
        &repository,
        Binding {
            place: Some("trees".into()),
            change: Some("plans".into()),
            merge_queue: Some("queue".into()),
            claims: None,
        },
    );
    world.stands_unready(&repository, "fix");
    let ask = [
        "--repository",
        &folder,
        "launch",
        "--kind",
        "fix",
        "--name",
        "one",
        "--base",
        "main",
        "--brief",
        "x",
        "--id",
        "try-1",
    ];
    let first = match answered(&world, &[&ask[..], &["--json"]].concat()) {
        Answer::Launched { place } => place,
        other => panic!("the first ask answered {other:?}"),
    };
    assert_eq!(first.launch_id.as_deref(), Some("try-1"));
    let stands = match answered(&world, &[&ask[..], &["--json"]].concat()) {
        Answer::AlreadyLaunched {
            launch_id,
            place,
            end: None,
            ..
        } => {
            assert_eq!(launch_id, "try-1");
            place
        }
        other => panic!("the second ask answered {other:?}"),
    };
    assert_eq!(first.store_id.as_ref(), Some(&stands));
    let (said, code) = run(&world, &ask);
    assert_eq!(code, 0, "{said}");
    assert!(
        said.contains("the launch try-1 started already") && said.contains("nothing was started"),
        "{said}"
    );
    assert_eq!(world.place.log.count("make"), 1, "makes");

    let head = world.git.commit(&repository, "fix/one", &["fixed.rs"]);
    let (dropped, code) = run(&world, &["drop", &first.place.0, "--force"]);
    assert_eq!(code, 0, "the drop: {dropped}");
    let read = match answered(&world, &["launches", "--after", "0", "--json"]) {
        Answer::Launches { launches, .. } => launches,
        other => panic!("launches answered {other:?}"),
    };
    let ids: Vec<Option<&str>> = read
        .iter()
        .map(|read| match &read.facts {
            LaunchOrEnd::Launch(launch) => launch.launch_id.as_deref(),
            LaunchOrEnd::End(end) => end.launch_id.as_deref(),
        })
        .collect();
    assert_eq!(ids, vec![Some("try-1"); 2], "{read:?}");
    let end = match &read[1].facts {
        LaunchOrEnd::End(end) => end,
        other => panic!("the second line is {other:?}"),
    };
    assert_eq!(end.reason.as_deref(), Some("its caller dropped it"));
    assert_eq!(end.head.as_ref(), Some(&head.0));
    let (said, _) = run(&world, &["launches", "--after", "0"]);
    assert!(
        said.contains("(launch try-1)")
            && said.contains("its caller dropped it")
            && said.contains(&format!("its branch kept at {head}")),
        "{said}"
    );
}

/// `words` as the command's words.
fn words(words: &[String]) -> Vec<&str> {
    words.iter().map(String::as_str).collect()
}
