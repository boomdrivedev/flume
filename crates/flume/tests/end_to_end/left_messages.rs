//! What the hooks and a command's run leave in a place's folder while no
//! flume host runs, end to end: each word of a hook's and the exit that a
//! run's wrapper tells, and flume host taking each of them in once at its
//! start. It is a module of the hooks' tests, whose host and agent it runs.

use super::*;
use crate::common::held::{held_in, stores_of};
use flume_seams::HeldState;

/// The session's name of the run that [`a_run`] starts.
const RUN: &str = "main.move#1/1";

/// A command's run that a launch printed, not yet run.
struct Run {
    place: String,
    /// The line that a person runs.
    line: String,
    /// The run's folder, which keeps its exit.
    folder: PathBuf,
}

/// The place's own folder.
fn folder_of(host: &Host, place: &str) -> PathBuf {
    StateDir::at(host.path("state/flume"))
        .folder(&PlaceId::new(place))
        .into()
}

/// The folder of the messages that stand for the place.
fn messages_of(host: &Host, place: &str) -> PathBuf {
    folder_of(host, place).join(flume::messages::MESSAGES)
}

/// Fails, naming `when`, where a message still stands for the place.
fn none_stands(host: &Host, place: &str, when: &str) {
    let left = files(&messages_of(host, place));
    assert!(left.is_empty(), "what stands after {when}: {left:?}");
}

/// Each file in `dir` with its bytes, in order of name.
fn files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .map(|path| {
            let bytes = std::fs::read(&path).expect("the file's bytes");
            (path, bytes)
        })
        .collect();
    found.sort();
    found
}

/// The state of the place, which a running flume host's stores give.
fn state_of(host: &Host, place: &str) -> HeldState {
    let stores = stores_of(&host.path("state"), &host.user);
    held_in(&host.path("state/flume"), stores, place).expect("the place")
}

/// Launches a place whose one stage runs a program that exits 3, and gives
/// the run that the printed command waits for a person to start.
fn a_run(host: &Host) -> Run {
    let dir = host.path("moving");
    std::fs::create_dir_all(dir.join("bin")).expect("the program's folder");
    let program = dir.join("bin/move");
    std::fs::write(&program, "#!/bin/sh\necho the move ran\nexit 3\n").expect("the program");
    std::fs::set_permissions(
        &program,
        std::os::unix::fs::PermissionsExt::from_mode(0o755),
    )
    .expect("the program made executable");
    let kinds = dir.join("kinds.toml");
    std::fs::write(
        &kinds,
        r#"[kinds.moving]
title = "A move"

[kinds.moving.regions.main]
initial = "move"

[kinds.moving.regions.main.states.move]
machine = "command"
params = { command = ["bin/move", "{{params}}"] }
transitions = [{ when = { final = "passed" }, to = "done" }]

[kinds.moving.regions.main.states.done]
final = true
"#,
    )
    .expect("the declaration");
    let params = dir.join("params.json");
    std::fs::write(&params, "{\"level\": \"patch\"}\n").expect("the parameters");
    let ran = host.flume(
        &[
            "launch",
            "--kind",
            "moving",
            "--name",
            "one",
            "--kinds",
            &kinds.to_string_lossy(),
            "--params-file",
            &params.to_string_lossy(),
            "--recipient",
            "caller",
            "--json",
        ],
        &[],
        "",
    );
    assert_eq!(ran.code, 0, "the launch: {}{}", ran.out, ran.err);
    let place = git_worktree::location(
        &host.repository.name(),
        "moving--one",
        Some(&host.path("data/flume")),
    )
    .expect("the place's location");
    let held = state_of(host, &place);
    let start = held
        .stages
        .iter()
        .find(|stage| stage.name == RUN)
        .and_then(|stage| stage.start.as_ref())
        .unwrap_or_else(|| panic!("no start of {RUN}: {held:?}"));
    let folder = folder_of(host, &place);
    Run {
        line: start.printed.clone().expect("the printed line"),
        folder: flume_core::command::run_folder(&folder.to_string_lossy(), &start.identity).into(),
        place,
    }
}

/// Runs the line of `run` as a person would, in the host's environment, and
/// gives its exit.
fn run_line(host: &Host, run: &Run) -> Option<i32> {
    let mut shell = Command::new("/bin/sh");
    shell
        .current_dir(&host.repository.dir)
        .args(["-c", &run.line])
        .stdin(Stdio::null());
    for (name, value) in host.command(&[]).get_envs() {
        match value {
            Some(value) => shell.env(name, value),
            None => shell.env_remove(name),
        };
    }
    shell.output().expect("the printed line ran").status.code()
}

/// The environment of the agent's hooks, with the place's branch, by which
/// alone a refused command is refused.
fn guarded(agent: &Agent) -> Vec<(String, String)> {
    let mut env = agent.env();
    env.push(("FLUME_BRANCH".into(), "fix/one".into()));
    env
}

/// Has a hook of `agent` leave each word that a hook says, with no flume
/// host, in an order that ends with a dialog that nobody answered. Each hook
/// exits 0, names flume host's socket, and leaves one message. The words as
/// they stand then.
fn leave_each_word(host: &Host, agent: &Agent) -> Vec<Value> {
    let env = guarded(agent);
    let question =
        json!({ "tool_name": "AskUserQuestion", "tool_input": {}, "tool_use_id": "toolu_q" });
    let permission = json!({ "tool_name": "Bash", "tool_input": { "command": "rm -rf build" } });
    let push = json!({ "tool_name": "Bash", "tool_input": { "command": "git push origin HEAD" } });
    let report = json!({ "rateLimits": [{ "kind": "five_hour", "percentUsed": 7 }] });
    let events = [
        ("session-start", json!({ "source": "startup" })),
        ("user-prompt-submit", json!({ "prompt": agent.prompt })),
        ("pre-tool-use", question.clone()),
        ("post-tool-use", question),
        ("permission-request", permission.clone()),
        ("post-tool-use", permission.clone()),
        ("pre-tool-use", push),
        ("stop-failure", json!({ "error": "server_error" })),
        ("usage", report),
        ("session-end", json!({ "reason": "other" })),
        ("permission-request", permission),
    ];
    for (n, (event, input)) in events.into_iter().enumerate() {
        let refuses = input["tool_input"]["command"] == "git push origin HEAD";
        let ran = host.hook_in(agent, event, input, &env);
        assert!(ran.err.contains(".sock"), "{event}: {}", ran.err);
        assert_eq!(
            files(&messages_of(host, &agent.place)).len(),
            n + 1,
            "the messages after {event}"
        );
        if refuses {
            let answer = decision(&ran).expect("the refusal");
            let decided = &answer["hookSpecificOutput"]["permissionDecision"];
            assert_eq!(decided, "deny", "{answer}");
        }
    }
    left_words(host, agent)
}

/// Command-line's "Each message with no flume host", one case for each word
/// of a hook and one for the wrapper of a command's run.
mod a_hook_leaves_its_message_with_no_flume_host {
    use super::*;

    #[test]
    fn for_each_word_of_a_hook() {
        let host = Host::new("each-word");
        let agent = host.launch("fix");
        host.hold_lease(&agent);
        host.end_flume_host();
        let words = leave_each_word(&host, &agent);
        let named: Vec<&str> = words
            .iter()
            .map(|word| word["word"].as_str().expect("the word's name"))
            .collect();
        assert_eq!(
            named,
            [
                "started", "received", "asking", "answered", "asking", "answered", "refused",
                "failed", "windows", "ended", "asking"
            ]
        );
        assert_eq!(words[0]["started"]["source"], "startup");
        assert!(words[1]["digest"].is_string(), "{}", words[1]);
        assert_eq!(words[2]["asking"]["tool_use_id"], "toolu_q");
        assert_eq!(words[4]["asking"]["tool_name"], "Bash");
        let act = words[6]["act"].as_str().expect("the refused act");
        assert!(act.contains("git push origin HEAD"), "{act}");
        assert_eq!(words[7]["failure"]["error"], "server_error");
        assert_eq!(words[8]["windows"]["windows"][0]["name"], "five_hour");
        assert_eq!(words[9]["reason"], "other");
    }

    #[test]
    fn for_the_wrapper_of_a_commands_run() {
        let host = Host::new("wrapper");
        let run = a_run(&host);
        host.end_flume_host();
        assert_eq!(run_line(&host, &run), Some(3), "the printed line's exit");
        let left = files(&messages_of(&host, &run.place));
        assert_eq!(left.len(), 1, "{left:?}");
        let message: Value = serde_json::from_slice(&left[0].1).expect("a message");
        assert_eq!(message["said"], json!({ "exited": 3 }), "{message}");
        assert!(
            !run.folder.join("exit.json").exists(),
            "the wrapper wrote the run's exit itself"
        );
    }
}

/// Place-decisions' "Messages left while flume host was stopped" and "A
/// message that does not read": each kind of message is taken in at flume
/// host's start, a second start changes nothing, and a file that is no
/// message stays as it is and is named with why.
#[test]
fn a_message_left_while_flume_host_was_stopped_is_committed_at_its_start() {
    let host = Host::new("left-stopped");
    let agent = host.launch("fix");
    host.hold_lease(&agent);
    let run = a_run(&host);
    host.end_flume_host();
    leave_each_word(&host, &agent);
    assert_eq!(run_line(&host, &run), Some(3), "the printed line's exit");
    let messages = messages_of(&host, &agent.place);
    let half = "00000000-0000-7000-8000-000000000000.json";
    std::fs::write(messages.join(half), "{\"agent\":").expect("half a message");
    std::fs::write(messages.join("notes.txt"), "no message\n").expect("a file of another's");
    let no_messages = vec![
        (messages.join(half), b"{\"agent\":".to_vec()),
        (messages.join("notes.txt"), b"no message\n".to_vec()),
    ];

    // Each file that is no message is named by its path, with why, in what
    // `words` holds.
    let folder = folder_of(&host, &agent.place);
    let folder = folder.file_name().expect("a name").to_string_lossy();
    let names_each = |words: &str| {
        for (file, why) in [(half, "EOF"), ("notes.txt", "its name is no message's")] {
            let path = format!("{folder}/{}/{file}: ", flume::messages::MESSAGES);
            let named = words
                .lines()
                .any(|line| line.contains(&path) && line.contains(why));
            assert!(named, "{file} is not named with why: {words}");
        }
    };
    let said = || {
        let flume_host = host.flume_host.borrow();
        flume_host.as_ref().expect("the host's flume host").said()
    };

    host.serves.set(true);
    let status = host.status(&agent.place);
    names_each(&said());
    let cannot_read = status["places"][0]["cannot_read"]
        .as_array()
        .expect("what status cannot read")
        .iter()
        .filter_map(Value::as_str)
        .collect::<Vec<_>>()
        .join("\n");
    names_each(&cannot_read);
    assert_eq!(files(&messages), no_messages, "what stands after the start");
    none_stands(&host, &run.place, "the start");

    // What each hook said is in the agent's record.
    let record = record_of(&host, &agent);
    assert_eq!(record.started().expect("the started ack").source, "startup");
    assert!(record.received_any(), "no received ack");
    let failure = record.failure().expect("the failed turn");
    assert_eq!(failure.error, "server_error");
    let ended = std::fs::read_to_string(record.dir().join("ended")).expect("the session's end");
    assert_eq!(ended.trim(), "other");
    let refused = record.refused();
    assert!(
        refused.len() == 1 && refused[0].contains("git push origin HEAD"),
        "{refused:?}"
    );
    let windows = record.windows().expect("the windows read");
    assert_eq!(windows.expect("the windows").windows[0].name, "five_hour");
    let asking = record.asking().expect("the dialog that nobody answered");
    assert_eq!(asking.tool_name, "Bash");

    // The run's exit is in its folder, and its stage ends by it.
    let exit = || std::fs::read_to_string(run.folder.join("exit.json")).expect("the run's exit");
    let word: Value = serde_json::from_str(&exit()).expect("the exit's JSON");
    assert_eq!(word, json!({ "exit": 3 }));
    let settled = host.flume(&["settle", &run.place], &[], "");
    assert_eq!(
        settled.code, 0,
        "the settle: {}{}",
        settled.out, settled.err
    );
    let until = std::time::Instant::now() + Duration::from_secs(30);
    loop {
        let held = state_of(&host, &run.place);
        let ended = held
            .stages
            .iter()
            .find(|stage| stage.name == RUN)
            .and_then(|stage| stage.end.as_ref())
            .and_then(|end| end.ran.as_ref())
            .and_then(|ran| ran.exit);
        if ended == Some(3) {
            break;
        }
        assert!(
            std::time::Instant::now() < until,
            "the run did not end by its exit: {held:?}"
        );
        std::thread::sleep(Duration::from_millis(100));
    }

    // A second start finds nothing to take in.
    host.end_flume_host();
    let before = (files(record.dir()), exit());
    host.serves.set(true);
    host.status(&agent.place);
    host.status(&run.place);
    assert!(
        (files(record.dir()), exit()) == before,
        "the second start wrote what the messages said again"
    );
    assert_eq!(files(&messages), no_messages, "what stands after two");
    let said = said();
    assert!(!said.contains("refused and removed"), "{said}");
}

/// A stop after a message's words are written and before its file goes has
/// flume host take the message in again at its next start, under the same
/// id, which changes nothing.
#[test]
fn a_message_taken_in_again_after_a_stop_changes_nothing() {
    let host = Host::new("taken-again");
    let agent = host.launch("fix");
    host.hold_lease(&agent);
    host.end_flume_host();
    leave_each_word(&host, &agent);
    let messages = messages_of(&host, &agent.place);
    let left = files(&messages);
    host.serves.set(true);
    host.status(&agent.place);
    none_stands(&host, &agent.place, "the start");
    host.end_flume_host();

    let record = record_of(&host, &agent);
    let texts = || -> Vec<(PathBuf, String)> {
        files(record.dir())
            .into_iter()
            .map(|(path, bytes)| (path, String::from_utf8_lossy(&bytes).into_owned()))
            .collect()
    };
    let before = texts();
    for (path, bytes) in &left {
        std::fs::write(path, bytes).expect("the message put back");
    }
    host.serves.set(true);
    host.status(&agent.place);
    none_stands(&host, &agent.place, "the second start");
    assert_eq!(texts(), before, "what the messages said, written again");
}
