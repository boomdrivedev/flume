//! The agent kept open for its answer, through the built binary under the
//! pinned herdr (an-agent-that-needs-an-answer-is-kept-open-for-a-time):
//! each walkthrough a fix on a host under herdr, its code agents the
//! stand-in for Claude Code in panes of flume's own herdr session, each
//! start acting its own script, and the test settling as a caller would.
//! An answer within the hour, by a retry and then by a message, reaches
//! the same session, each recorded, code started once and the place
//! landed; an agent's time passing lets it go and ends it, its room taken
//! by the place waiting, a message that names the stop-short then refused
//! naming the retry, any other message recorded and answering nothing, and
//! the late retry's fresh agent carries the question, the answer and that
//! message; and an
//! agent whose session ended, and one whose account was spent, within the
//! hour, are each let go and answered by a retry whose fresh agent
//! carries the question and the answer.

use super::walk::*;
use serde_json::{json, Value};
use std::time::Duration;

/// The question the code agent stops short on first.
const WHICH: &str = "Which file?";

/// The key of the stop-short of code's first start.
const STOP_SHORT: &str = "stage/code/1/ended-short";

/// A message that comes once the asking agent was let go.
const LATE: &str = "Keep the notes short.";

/// What a start's agent takes in its session for the question `question`
/// and the answer `answer`, as a retry's words give them.
fn asked(question: &str, answer: &str) -> String {
    format!("The question: {question}\n\nThe answer: {answer}")
}

/// The act of stopping short needing an answer, `question`.
fn needs(question: &str) -> Value {
    json!({ "bash": format!("flume needs '{question}'") })
}

/// The acts of a code stage that writes `notes.md` and commits it.
fn commits(text: &str) -> Value {
    json!([
        { "write": { "path": "notes.md", "text": text } },
        { "bash": "git add -A && git commit --quiet -m 'write notes.md'" },
    ])
}

/// Whether the place waits on an answer to code's question `question`.
fn waits_on(status: &Value, question: &str) -> bool {
    let waiting = &status["waiting_on"];
    waiting["act"] == "retry"
        && waiting["stage"] == "code"
        && waiting["why"] == "answer"
        && waiting["words"] == question
}

/// Settles the place until it is tidied, its work landed.
fn until_landed(host: &UnderHerdr, place: &str) {
    host.until(place, "landed and tidied", Value::is_null);
}

/// Settles every place, as a caller keeping watch over the host does,
/// and reads the place's status until `holds` holds of it, with no
/// bound on the time it waits (a-gate-test-asserts-no-real-time-bound);
/// that status. `what` names the state awaited, for the reader.
fn watching(host: &UnderHerdr, place: &str, _what: &str, holds: impl Fn(&Value) -> bool) -> Value {
    loop {
        host.flume(&["settle"]);
        let status = host.status(place);
        if holds(&status) {
            return status;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}

/// flume's answer to `words`, refused, and its refusal's words.
fn refused(host: &UnderHerdr, words: &[&str]) -> String {
    let (answer, refused) = host.flume_ran(words);
    assert!(refused, "flume {} was taken: {answer}", words.join(" "));
    answer.to_string()
}

#[test]
fn s4_an_answer_within_the_hour_by_a_retry_and_a_message_reaches_the_same_session() {
    // Code's first start stops short needing an answer; status gives the
    // move as a retry of code, its agent kept open until an hour after the
    // stop-short, and `keep_open` from flume's own default. A retry with
    // the words `notes.md` reaches the same session, which takes the
    // question and the answer by its inbox and stops short again, an
    // end of its own; a message reaches the same session too, and its last
    // run commits. Code started once, status gave both answers with their
    // questions and acts, nothing was typed into its terminal, and the
    // place lands (an-agent-that-needs-an-answer-is-kept-open-for-a-time,
    // a-message-reaches-its-agent-or-waits-and-never-answers-its-question).
    let host = Walk::under_herdr("open-s4");
    host.script(
        "code",
        1,
        json!([
            [needs(WHICH)],
            [needs("And its text?")],
            commits("Hello.\n"),
        ]),
    );
    let place = host.launch("fix", "one", &["--brief", "write the notes"]);
    let status = host.until(&place, "code waiting on its answer", |status| {
        waits_on(status, WHICH)
    });
    let waiting = &status["waiting_on"];
    let since = waiting["since"].as_u64().expect("since when");
    let open_until = waiting["open_until"]
        .as_u64()
        .unwrap_or_else(|| panic!("its agent not kept open: {status}"));
    assert!(
        (3595..=3600).contains(&(open_until - since)),
        "kept open until {open_until}, the stop-short at {since}: {status}"
    );
    assert!(waiting["closed"].is_null(), "{status}");
    assert_eq!(
        status["agent"]["settings"]["from"]["keep_open"],
        json!({ "layer": "default", "value": "1h" }),
        "{status}"
    );
    assert_eq!(stage(&status, "code")["state"], "ended_short", "{status}");

    host.flume(&["retry", "fix--one", "--words", "notes.md"]);
    let status = host.until(&place, "code waiting on its second answer", |status| {
        waits_on(status, "And its text?")
    });
    assert_eq!(stage(&status, "code")["starts"], 1, "{status}");
    let questions: Vec<&Value> = status["ends"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|end| &end["of"])
        .collect();
    assert_eq!(questions.len(), 2, "two ends of their own: {status}");

    // The gate's check is held while flume reads the answers the session
    // took, since sluice's host process, which the submission after the
    // message's commit starts, decides it and lands the place at once
    // otherwise.
    host.hold();
    host.flume(&["message", "fix--one", "Hello."]);
    let status = host.status(&place);
    let answers = &stage(&status, "code")["answers"];
    assert_eq!(
        answers
            .as_array()
            .into_iter()
            .flatten()
            .map(|answer| (&answer["question"], &answer["words"], &answer["act"]))
            .collect::<Vec<_>>(),
        [
            (&json!(WHICH), &json!("notes.md"), &json!("retry")),
            (&json!("And its text?"), &json!("Hello."), &json!("message")),
        ],
        "{status}"
    );
    for answer in answers.as_array().into_iter().flatten() {
        assert!(
            answer["session"]["received_at"].is_u64(),
            "an answer not received in its session: {status}"
        );
    }
    host.release();
    until_landed(&host, &place);
    assert_eq!(host.on_remote("notes.md").as_deref(), Some("Hello.\n"));
    let prompts = host.prompts("code", 1);
    assert_eq!(prompts.len(), 1, "an answer typed: {prompts:?}");
    // The brief stands in the session's standing prompt
    // (an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order).
    let standing = host.standing("code", 1);
    assert!(standing.contains("write the notes"), "{standing}");
    assert_eq!(
        host.notices("code", 1),
        [asked(WHICH, "notes.md"), asked("And its text?", "Hello.")],
        "the answers the same session took"
    );
    assert_eq!(host.log("code", 2), "", "a second start of code");
}

/// The place's agent's pane, as status gives where it shows the agent.
fn agent_pane(status: &Value) -> String {
    status["clues"]["shown_at"]["agent"]
        .as_str()
        .and_then(|shown| shown.strip_prefix("herdr:"))
        .and_then(|shown| shown.split_once('@'))
        .map(|(pane, _)| pane.to_string())
        .unwrap_or_else(|| panic!("no pane shows the agent: {status}"))
}

/// Whether code's agent kept open was let go `by`, and ended.
fn let_go(status: &Value, by: &str) -> bool {
    let closed = &status["waiting_on"]["closed"];
    closed["by"] == by && closed["ended_at"].is_u64()
}

#[test]
fn s104_the_time_passing_lets_the_agent_go_and_a_late_answer_starts_a_fresh_one() {
    // The host keeps an asking agent open five seconds and runs one agent
    // at once. While code works, a second fix waits for room; code then
    // stops short. Once five seconds have passed, a settle records the
    // agent let go by its time and ends it, its pane closed; status says
    // the place waits on an answer, its agent ended, and the second fix's
    // code starts in the room it freed. A message that names the stop-short
    // it answers is refused, naming the retry. Any other is recorded at the
    // agent's address, answers nothing and starts nothing: the place still
    // waits on the retry
    // (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice,
    // a-message-reaches-its-agent-or-waits-and-never-answers-its-question).
    // A retry with the answer starts code's second start, whose prompt
    // carries the question then the answer, and the message with its key;
    // its agent reads the message whole and confirms it, commits, and the
    // place lands.
    let host = Walk::under_herdr("open-s104");
    host.configure("max_agents = 1\n", "[agents]\nkeep_open = \"5s\"\n");
    // Code stops short once the test says go, so its five seconds kept
    // open start only after the test read its agent and launched the
    // second fix, however slowly a loaded host runs the test.
    let go = host.signal("go");
    host.script("code", 1, json!([[{ "wait_for": go }, needs(WHICH)], []]));
    let place = host.launch("fix", "one", &["--brief", "write the notes"]);
    let status = host.until(&place, "code's agent at work", |status| {
        status["agent"].is_object() && stage(status, "code")["state"] == "begun"
    });
    assert_eq!(
        status["agent"]["settings"]["from"]["keep_open"],
        json!({ "layer": "host", "value": "5s" }),
        "{status}"
    );
    let pane = agent_pane(&status);
    let second = host.launch("fix", "two", &["--brief", "write the readme"]);
    assert_eq!(
        stage(&host.status(&second), "code")["starts"],
        0,
        "the second fix's code started with no room"
    );
    std::fs::write(&go, "").expect("the signal");

    let status = watching(&host, &place, "its agent let go by its time", |status| {
        let_go(status, "time")
    });
    assert!(waits_on(&status, WHICH), "{status}");
    assert!(status["waiting_on"]["open_until"].is_null(), "{status}");
    let ended_short = status["ends"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|end| end["state"] == "ended_short")
        .unwrap_or_else(|| panic!("no end of code's stop-short: {status}"));
    assert_eq!(
        ended_short["open_until"]
            .as_u64()
            .map(|until| until - ended_short["read_at"].as_u64().unwrap_or_default()),
        Some(5),
        "kept open five seconds from the stop-short: {status}"
    );
    assert!(
        status["agent"].is_null(),
        "an agent of one's stands: {status}"
    );
    assert!(
        !host
            .panes()
            .iter()
            .any(|listed| listed["pane_id"] == pane.as_str()),
        "the asking agent's pane {pane} stands: {:?}",
        host.panes()
    );
    watching(&host, &second, "the second fix's code started", |status| {
        stage(status, "code")["starts"] == 1
    });

    let refusal = refused(
        &host,
        &["message", "fix--one", "--answers", STOP_SHORT, "notes.md"],
    );
    assert!(
        refusal.contains("no longer kept open")
            && refusal.contains(&format!("flume retry {place} --words")),
        "{refusal}"
    );
    let messaged = host.flume(&["message", "fix--one", LATE]);
    let key = messaged["acted"]["key"]
        .as_str()
        .unwrap_or_else(|| panic!("no message's key: {messaged}"))
        .to_string();
    host.flume(&["settle"]);
    let status = host.status(&place);
    assert_eq!(
        status["messages"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|message| (
                &message["key"],
                &message["line"],
                &message["state"],
                &message["waits"]
            ))
            .collect::<Vec<_>>(),
        [(
            &json!(key),
            &json!(LATE),
            &json!("waiting"),
            &json!("answer")
        )],
        "the late message, recorded once and waiting: {status}"
    );
    assert!(
        waits_on(&status, WHICH) && let_go(&status, "time"),
        "the late message answered the question: {status}"
    );
    assert_eq!(
        (
            &stage(&status, "code")["state"],
            &stage(&status, "code")["starts"],
            &status["agent"]
        ),
        (&json!("ended_short"), &json!(1), &Value::Null),
        "the late message moved the stage: {status}"
    );
    // The fresh agent names its address, since the herdr session that the
    // test's launch started gives its panes the launch's `$FLUME_RECIPIENT`.
    let address = status["agent_address"].as_str().expect("its address");
    let read = host.signal("inbox.json");
    host.script(
        "code",
        2,
        json!([
            { "bash": format!(
                "flume inbox --recipient {address} --confirm --json > '{}'",
                read.display()
            ) },
            { "write": { "path": "notes.md", "text": "notes.md\n" } },
            { "bash": "git add -A && git commit --quiet -m 'write notes.md'" },
        ]),
    );
    // The second fix's code stops short too, its agent holding the room
    // until its own five seconds pass and a settle lets it go.
    host.flume(&["retry", "fix--one", "--words", "notes.md"]);
    watching(&host, &place, "landed and tidied", Value::is_null);
    assert_eq!(host.on_remote("notes.md").as_deref(), Some("notes.md\n"));
    let prompts = host.prompts("code", 2);
    assert_eq!(prompts.len(), 1, "{prompts:?}");
    assert!(
        prompts[0].contains(&asked(WHICH, "notes.md")),
        "the question then the answer: {prompts:?}"
    );
    assert!(
        prompts[0].contains(LATE) && prompts[0].contains(&key),
        "the late message and its key: {prompts:?}"
    );
    let given = std::fs::read_to_string(&read).expect("the inbox the fresh agent read");
    let given: Value = serde_json::from_str(&given).expect("the inbox as JSON");
    assert_eq!(
        given["inbox"]["messages"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|message| (&message["key"], &message["words"]))
            .collect::<Vec<_>>(),
        [(&json!(key), &json!(LATE))],
        "the late message, read whole: {given}"
    );
}

#[test]
fn s105_the_agents_session_ended_within_the_hour_and_a_retry_answers() {
    // Code stops short and its script holds no later run, so its session
    // ends. The next settle records the agent let go, ended. A retry with
    // the answer starts a fresh agent with the question and the answer, and
    // the place lands.
    let host = Walk::under_herdr("open-s105-ended");
    host.script("code", 1, json!([[needs(WHICH)]]));
    host.script("code", 2, commits("notes.md\n"));
    let place = host.launch("fix", "one", &["--brief", "write the notes"]);
    let status = host.until(&place, "its agent let go, ended", |status| {
        waits_on(status, WHICH) && let_go(status, "agent_ended")
    });
    assert!(status["agent"].is_null(), "{status}");
    assert!(
        host.log("code", 1).contains("session ended"),
        "{}",
        host.log("code", 1)
    );
    host.flume(&["retry", "fix--one", "--words", "notes.md"]);
    until_landed(&host, &place);
    assert_eq!(host.on_remote("notes.md").as_deref(), Some("notes.md\n"));
    let prompts = host.prompts("code", 2);
    assert_eq!(prompts.len(), 1, "{prompts:?}");
    assert!(
        prompts[0].contains(&asked(WHICH, "notes.md")),
        "the question then the answer: {prompts:?}"
    );
}

#[test]
fn s105_the_agents_account_spent_within_the_hour_and_a_retry_answers() {
    // On a pool of two accounts, code's first start stops short under the
    // first, and another place's agent then reaches that account's limit.
    // The settle records the agent let go by its account and ends it. A retry with the
    // answer starts code on the pool's second account with the question and
    // the answer, and the place lands
    // (a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another).
    // Code's second start waits on a signal before it commits, so the test
    // reads its agent's account while the agent is live: run straight
    // through, it delivers and the place lands between two of the test's
    // reads.
    let host = Walk::under_herdr("open-s105-spent");
    let second = host.account_folder("account-2");
    host.configure_whole(&format!(
        "[host]\nmultiplexer = \"herdr\"\n\n[streams.default]\npool = \"stand-in\"\n\n\
         [pools.stand-in]\nstrategy = \"fill-first\"\naccounts = [{}, {}]\n",
        host.stand_in_account("stand-in-1", host.account()),
        host.stand_in_account("stand-in-2", &second),
    ));
    host.script("code", 1, json!([[needs(WHICH)], []]));
    let go = host.signal("go");
    let mut acts = vec![json!({ "wait_for": go })];
    acts.extend(commits("notes.md\n").as_array().cloned().expect("the acts"));
    let place = host.launch("fix", "one", &["--brief", "write the notes"]);
    let status = host.until(&place, "code waiting on its answer", |status| {
        waits_on(status, WHICH) && status["waiting_on"]["open_until"].is_u64()
    });
    assert_eq!(status["agent"]["account"]["name"], "stand-in-1", "{status}");

    // Another place's code runs on the same account and reaches its limit,
    // so it goes on under the second one, and is dropped once it has.
    host.script(
        "code",
        1,
        json!([{ "fail": {
            "error": "rate_limit",
            "words": "You've hit your session limit",
        } }]),
    );
    host.script("code", 2, json!([{ "wait_for": host.signal("never") }]));
    let other = host.launch("fix", "two", &["--brief", "write other notes"]);
    let status = host.until(&other, "the other's second start", |status| {
        stage(status, "code")["starts"] == 2 && !status["agent"].is_null()
    });
    assert_eq!(status["agent"]["account"]["name"], "stand-in-2", "{status}");
    host.flume(&["drop", "fix--two", "--force"]);
    host.script("code", 2, Value::Array(acts));
    let status = host.until(&place, "its agent let go by its account", |status| {
        let_go(status, "account_spent")
    });
    assert!(waits_on(&status, WHICH), "{status}");

    host.flume(&["retry", "fix--one", "--words", "notes.md"]);
    let status = host.until(&place, "code's second start", |status| {
        stage(status, "code")["starts"] == 2 && !status["agent"].is_null()
    });
    assert_eq!(status["agent"]["account"]["name"], "stand-in-2", "{status}");
    std::fs::write(&go, "").expect("the signal");
    until_landed(&host, &place);
    assert_eq!(host.on_remote("notes.md").as_deref(), Some("notes.md\n"));
    let prompts = host.prompts("code", 2);
    let answered = prompts
        .iter()
        .filter(|prompt| prompt.contains(&asked(WHICH, "notes.md")));
    assert_eq!(
        answered.count(),
        1,
        "the question then the answer: {prompts:?}"
    );
}
