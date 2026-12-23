//! Opens herdr gives a call of no answer, over herdr's recorded answers:
//! unanswered and never refused, nothing asked or closed after the call,
//! and what they left found late by its start's pane, name or secret, or
//! gone only on two looks a bound apart
//! (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound,
//! an-agent-lives-until-its-machine-sends-its-exit).

use super::*;
use crate::host::mark::MARK;
use crate::profiles::terminal::unanswered::standing::Shell;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::process::Command;
use std::sync::Mutex;

/// The secret of each start the tests open.
const SECRET: &str = "the-starts-own-secret";

/// The herdr a test's profile asks: what it lists, and the call it gives
/// no answer.
#[derive(Default)]
struct Stand {
    /// The call given no answer, by its first two words.
    silent: Mutex<Option<[&'static str; 2]>>,
    /// Each pane listed, `<workspace>:p…`, with its shell's process.
    panes: Mutex<Vec<(&'static str, Option<u32>)>>,
    /// The agent herdr lists: its name and its pane.
    agent: Mutex<Option<(String, &'static str)>>,
    /// The start's own folder, whose pane shell marks it once its pane is
    /// waited on.
    start: Mutex<Option<PathBuf>>,
}

impl Stand {
    fn answer(&self, call: &HerdrCall<'_>) -> Answer {
        let verb = [call.args[0], call.args.get(1).copied().unwrap_or_default()];
        if *self.silent.lock().unwrap() == Some(verb) {
            return Err(NoAnswer::Late(format!(
                "herdr {} did not answer within {} seconds",
                verb[0],
                call.bound.as_secs_f32()
            )));
        }
        let absent = |code: &str| printed(json!({ "error": { "code": code, "message": code } }));
        let pane = |id: &str| {
            let workspace = id.split(':').next().unwrap_or_default().to_string();
            json!({ "pane_id": id, "tab_id": format!("{workspace}:t1"), "workspace_id": workspace })
        };
        let panes = self.panes.lock().unwrap().clone();
        let listed = |id: &str| panes.iter().find(|(listed, _)| *listed == id);
        let result = match call.args {
            ["workspace", "list", ..] => json!({ "workspaces": [
                { "workspace_id": "w1", "label": "r main" },
                { "workspace_id": "w2", "label": "r main" },
                { "workspace_id": "w7", "label": "a person's" },
            ] }),
            ["workspace", "create", ..] => json!({
                "workspace": { "workspace_id": "w1" },
                "tab": { "tab_id": "w1:t1" },
                "root_pane": { "pane_id": "w1:p1" },
            }),
            ["tab", "create", ..] => json!({
                "tab": { "tab_id": "w1:t9" },
                "root_pane": { "pane_id": "w1:p9" },
            }),
            ["pane", "split", ..] => json!({ "pane": { "pane_id": "w1:p8" } }),
            ["pane", "wait-output", ..] => {
                if let Some(start) = &*self.start.lock().unwrap() {
                    fs::write(start.join(PANE_SHELL_RAN), "1\n").expect("the shell's mark");
                }
                json!({})
            }
            ["pane", "list", ..] => {
                json!({ "panes": panes.iter().map(|(id, _)| pane(id)).collect::<Vec<_>>() })
            }
            ["pane", "get", id, ..] => match (listed(id), &*self.agent.lock().unwrap()) {
                (_, Some((_, at))) if at == id => {
                    let mut pane = pane(id);
                    pane["agent"] = json!("claude");
                    pane["agent_status"] = json!("working");
                    json!({ "pane": pane })
                }
                (Some(_), _) => json!({ "pane": pane(id) }),
                (None, _) => return absent("pane_not_found"),
            },
            ["pane", "process-info", "--pane", id] => match listed(id) {
                Some((_, shell)) => json!({ "process_info": {
                    "pane_id": id,
                    "shell_pid": shell,
                    "foreground_process_group_id": shell,
                } }),
                None => return absent("pane_not_found"),
            },
            ["pane", "close", id] => {
                self.panes
                    .lock()
                    .unwrap()
                    .retain(|(listed, _)| listed != id);
                let mut agent = self.agent.lock().unwrap();
                if agent.as_ref().is_some_and(|(_, at)| at == id) {
                    *agent = None;
                }
                json!({})
            }
            ["agent", "get", name] => match &*self.agent.lock().unwrap() {
                Some((listed, at)) if listed == name => {
                    let mut agent = pane(at);
                    agent["name"] = json!(name);
                    json!({ "agent": agent })
                }
                _ => return absent("agent_not_found"),
            },
            _ => json!({}),
        };
        printed(json!({ "result": result }))
    }
}

/// A profile over a stand of herdr's, its server's socket answering a
/// watch's subscription.
struct Bench {
    herdr: Herdr,
    stand: Arc<Stand>,
    answers: Arc<Answers>,
    scratch: PathBuf,
    socket: PathBuf,
}

impl Bench {
    fn new(name: &str) -> Bench {
        let scratch = std::env::temp_dir().join(format!("fl-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&scratch);
        fs::create_dir_all(&scratch).expect("a scratch folder");
        let socket = scratch.join("s");
        let listener = UnixListener::bind(&socket).expect("the server's socket");
        std::thread::spawn(move || {
            let mut held = vec![];
            for stream in listener.incoming().map_while(Result::ok) {
                let mut line = String::new();
                let mut stream = BufReader::new(stream);
                if stream.read_line(&mut line).is_ok() {
                    let started = json!({ "result": { "type": "subscription_started" } });
                    let _ = writeln!(stream.get_mut(), "{started}");
                }
                held.push(stream);
            }
        });
        let stand = Arc::new(Stand::default());
        let asked = stand.clone();
        let answers = Arc::new(Answers {
            log: Mutex::default(),
            answer: Box::new(move |call| asked.answer(call)),
        });
        let mut bench = Bench {
            herdr: Herdr::new(Server::Socket(socket.clone()), scratch.join("records")),
            stand,
            answers,
            scratch,
            socket,
        };
        bench.herdr = bench.another();
        bench
    }

    /// The profile made again over the same records and the same herdr.
    fn another(&self) -> Herdr {
        Herdr::new(
            Server::Socket(self.socket.clone()),
            self.scratch.join("records"),
        )
        .with_runs(self.answers.clone())
        .with_login(&[("SHELL".into(), "/bin/zsh".into())])
    }

    fn folder(&self) -> String {
        self.scratch.join("state").to_string_lossy().into_owned()
    }

    /// The start `identity`'s own folder.
    fn start(&self, identity: &Identity) -> PathBuf {
        Path::new(&self.folder())
            .join("herdr")
            .join(digest(&identity.to_string()))
    }

    fn silent(&self, call: Option<[&'static str; 2]>) {
        *self.stand.silent.lock().unwrap() = call;
    }

    /// The open of `who` at `at`; or its run, where `ran`.
    fn open(&self, who: &Identity, at: &OpenIn, ran: bool) -> Opened {
        *self.stand.start.lock().unwrap() = Some(self.start(who));
        let (place, folder, command) = (place(), self.folder(), command());
        if ran {
            Terminal::run(&self.herdr, &place, &folder, &command, who, at, None)
        } else {
            self.herdr.open(&place, &folder, &command, who, at, None)
        }
    }

    /// The open of `identity()`, `call` of it given no answer and every
    /// call after it answered.
    fn unanswered(&self, call: [&'static str; 2]) {
        self.silent(Some(call));
        let opened = self.open(&identity(), &OpenIn::Own, false);
        assert!(matches!(opened, Opened::Unanswered { .. }), "{opened:?}");
        self.silent(None);
    }

    fn calls(&self) -> Vec<String> {
        self.answers.log.lock().expect("the log").clone()
    }

    fn record(&self, who: &Identity) -> Option<Value> {
        read_json(&self.herdr.agent_record(who))
    }

    fn heard(&self) -> Heard {
        self.herdr.watch(&identity(), Arc::new(|| {})).heard()
    }

    /// The first empty look put a bound earlier, as the clock passing it
    /// would.
    fn a_bound_later(&self) {
        let path = self.herdr.agent_record(&identity());
        let mut record = read_json(&path).expect("the record");
        let since = record["nothing_since"].as_u64().expect("a first look");
        let bound = record["bound"].as_u64().expect("the open's bound");
        record["nothing_since"] = json!(since - bound);
        write_json(&path, &record).expect("the record");
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.scratch);
    }
}

fn command() -> AgentCommand {
    AgentCommand {
        program: "/bin/sh".into(),
        kind: Some("claude".into()),
        env: BTreeMap::from([(MARK.to_string(), SECRET.to_string())]),
        ..AgentCommand::default()
    }
}

fn is_lost(heard: &Heard, words: &str) -> bool {
    matches!(heard, Heard::Lost { why } if why.contains(words))
}

const GONE: Heard = Heard::Exited { exit: Exit::Gone };

/// The terminal-profiles spec's scenario "Each call of an open that goes
/// unanswered".
#[test]
fn an_open_herdr_does_not_answer_is_unanswered_and_keeps_its_record() {
    let cases = [
        (["workspace", "create"], false),
        (["tab", "create"], false),
        (["pane", "split"], false),
        (["agent", "start"], false),
        (["tab", "create"], true),
    ];
    for (n, (call, ran)) in cases.into_iter().enumerate() {
        let bench = Bench::new(&format!("each{n}"));
        if call == ["tab", "create"] {
            bench
                .herdr
                .keep_workspace(&place(), "w1", &bench.socket)
                .expect("the base's workspace");
        }
        let at = if call == ["pane", "split"] {
            OpenIn::Beside {
                pane: format!("herdr:w7:p1@{}", bench.socket.display()),
            }
        } else {
            OpenIn::Own
        };
        bench.silent(Some(call));
        let opened = bench.open(&identity(), &at, ran);
        let named = call.join(" ");
        let Opened::Unanswered { why } = &opened else {
            panic!("an open whose {named} went unanswered gave {opened:?}");
        };
        assert!(
            why.starts_with(&format!("herdr {named} did not answer within ")),
            "{why}"
        );
        let calls = bench.calls();
        assert!(
            calls.last().is_some_and(|last| last.starts_with(&named)),
            "herdr was asked again after {named}: {calls:#?}"
        );
        let record = bench.record(&identity()).expect("the start's record");
        assert_eq!(record["unanswered"].as_str(), Some(why.as_str()));
        assert_eq!(
            record["socket"].as_str(),
            bench.socket.to_str(),
            "the record's server"
        );
        assert!(bench.start(&identity()).join("shell").exists());
    }
}

/// The terminal-profiles spec's scenario "herdr could not be run".
#[test]
fn an_open_that_never_ran_herdr_is_refused() {
    let bench = Bench::new("notrun");
    let herdr = bench
        .another()
        .with_runs(Arc::new(Process))
        .with_program(bench.scratch.join("no-herdr"));
    let folder = bench.folder();
    let opened = herdr.open(
        &place(),
        &folder,
        &command(),
        &identity(),
        &OpenIn::Own,
        None,
    );
    let ran = Terminal::run(
        &herdr,
        &place(),
        &folder,
        &command(),
        &identity(),
        &OpenIn::Own,
        None,
    );
    for answer in [opened, ran] {
        assert!(
            matches!(&answer, Opened::Refused { reason } if reason.contains("herdr could not be run")),
            "{answer:?}"
        );
        assert_eq!(bench.record(&identity()), None, "a record stands");
    }
}

/// The terminal-profiles spec's scenario "A workspace that came up late".
#[test]
fn a_workspace_that_came_up_late_is_found_by_its_starts_secret() {
    let bench = Bench::new("late");
    bench.unanswered(["workspace", "create"]);
    let (own, other) = (Shell::carrying(SECRET), Shell::carrying("another's"));
    *bench.stand.panes.lock().unwrap() = vec![("w2:p1", other.pid()), ("w1:p1", own.pid())];
    assert_eq!(bench.herdr.state(&identity()), AgentState::Stopped);
    assert_eq!(bench.heard(), Heard::Nothing);
    let on = |id: &str| Some((id.to_string(), bench.socket.clone()));
    assert_eq!(
        bench.herdr.pane(&identity()).map(|pane| pane.id),
        Some("w1:p1".to_string())
    );
    assert_eq!(bench.herdr.tab(&place()), on("w1:t1"));
    assert_eq!(bench.herdr.workspace(&place()), on("w1"));
    assert_eq!(bench.herdr.close(&identity()), Closed::Closed);
    let closes: Vec<String> = bench
        .calls()
        .into_iter()
        .filter(|call| call.contains(" close "))
        .collect();
    assert!(
        closes.len() == 1 && closes[0].starts_with("pane close w1:p1 "),
        "{closes:#?}"
    );
    assert_eq!(bench.record(&identity()), None, "the record once closed");
    assert_eq!(bench.heard(), GONE);
    let second = Identity {
        start: 2,
        ..identity()
    };
    let _ = bench.open(&second, &OpenIn::Own, false);
    let made = |words: &str| {
        bench
            .calls()
            .iter()
            .filter(|call| call.starts_with(words))
            .count()
    };
    assert_eq!(
        (made("workspace create"), made("tab create --workspace w1")),
        (1, 1),
        "the next open in the base"
    );
}

/// The terminal-profiles spec's scenario "A pane whose shell's environment
/// the system hides", as macOS hides that
/// of its own shells, is the start's by the mark that shell made of its
/// own process in the start's folder.
#[test]
fn a_shell_whose_environment_is_hidden_is_told_by_its_mark() {
    let bench = Bench::new("hidden");
    bench.unanswered(["workspace", "create"]);
    let mark = bench.start(&identity()).join(PANE_SHELL_RAN);
    let shell = Shell::of(
        Command::new("/bin/sh")
            .args([
                "-c",
                "echo $$ > \"$0.new\"; mv \"$0.new\" \"$0\"; read held",
            ])
            .arg(&mark)
            .env(MARK, SECRET),
    );
    while !mark.exists() {
        std::thread::sleep(Duration::from_millis(5));
    }
    *bench.stand.panes.lock().unwrap() = vec![("w1:p1", shell.pid())];
    assert_eq!(bench.heard(), Heard::Nothing);
    assert_eq!(
        bench.herdr.pane(&identity()).map(|pane| pane.id),
        Some("w1:p1".to_string())
    );
}

/// The terminal-profiles spec's scenario "An agent that started late".
#[test]
fn an_agent_that_started_late_is_found_by_its_name() {
    let bench = Bench::new("agent");
    bench.unanswered(["agent", "start"]);
    // herdr moved its pane meanwhile, so its name alone finds it.
    *bench.stand.agent.lock().unwrap() = Some((herdr_name(&identity()), "w3:p4"));
    assert_eq!(bench.herdr.state(&identity()), AgentState::Working);
    assert_eq!(bench.heard(), Heard::Nothing);
    assert_eq!(bench.herdr.close(&identity()), Closed::Closed);
    assert!(
        bench
            .calls()
            .iter()
            .any(|call| call.starts_with("pane close w3:p4 ")),
        "its pane was not closed"
    );
}

/// The terminal-profiles spec's scenario "A record read by another flume
/// host".
#[test]
fn an_unanswered_opens_record_is_found_by_another_profile() {
    let bench = Bench::new("another");
    bench.unanswered(["workspace", "create"]);
    let own = Shell::carrying(SECRET);
    *bench.stand.panes.lock().unwrap() = vec![("w1:p1", own.pid())];
    let second = bench.another();
    assert_eq!(
        second.watch(&identity(), Arc::new(|| {})).heard(),
        Heard::Nothing
    );
    assert_eq!(
        second.pane(&identity()).map(|pane| pane.id),
        Some("w1:p1".to_string())
    );
    let mut folders = vec![bench.scratch.join("records")];
    let mut read = 0;
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).expect("the records").flatten() {
            if entry.path().is_dir() {
                folders.push(entry.path());
                continue;
            }
            let text = fs::read_to_string(entry.path()).expect("a record");
            assert!(
                !text.contains(SECRET),
                "{} holds it",
                entry.path().display()
            );
            read += 1;
        }
    }
    assert!(
        read >= 3,
        "the start's, its tab's and its workspace's: {read}"
    );
}

/// The terminal-profiles spec's scenarios "Nothing found, then nothing
/// again" and "A pane that comes up between the reads".
#[test]
fn nothing_left_is_heard_only_on_two_reads_a_bound_apart() {
    let bench = Bench::new("nothing");
    bench.unanswered(["workspace", "create"]);
    // A person's pane whose process cannot be read says nothing of it.
    *bench.stand.panes.lock().unwrap() = vec![("w7:p1", None)];
    for at in ["the first look", "a look at once after it"] {
        let heard = bench.heard();
        assert!(
            is_lost(&heard, "listed nothing of it once"),
            "{at}: {heard:?}"
        );
    }
    bench.a_bound_later();
    assert_eq!(bench.heard(), GONE);
    assert_eq!(bench.record(&identity()), None, "the record once gone");

    let bench = Bench::new("between");
    bench.unanswered(["workspace", "create"]);
    assert!(is_lost(&bench.heard(), "listed nothing of it once"));
    bench.a_bound_later();
    let own = Shell::carrying(SECRET);
    *bench.stand.panes.lock().unwrap() = vec![("w1:p1", own.pid())];
    assert_eq!(bench.heard(), Heard::Nothing);
    assert_eq!(
        bench.herdr.pane(&identity()).map(|pane| pane.id),
        Some("w1:p1".to_string())
    );
}

/// The terminal-profiles spec's scenario "A read with no answer".
#[test]
fn an_unread_pane_or_an_unanswered_read_is_never_nothing_left() {
    let bench = Bench::new("unread");
    bench.unanswered(["workspace", "create"]);
    assert!(is_lost(&bench.heard(), "listed nothing of it once"));
    bench.a_bound_later();
    bench.silent(Some(["pane", "list"]));
    let heard = bench.heard();
    assert!(is_lost(&heard, "herdr pane did not answer"), "{heard:?}");
    bench.silent(None);
    *bench.stand.panes.lock().unwrap() = vec![("w1:p1", None)];
    for _ in 0..2 {
        let heard = bench.heard();
        assert!(
            is_lost(&heard, "the process of the pane w1:p1"),
            "{heard:?}"
        );
    }
    let record = bench.record(&identity()).expect("the record stands");
    assert!(
        record["nothing_since"].is_null(),
        "the first empty look still counts: {record}"
    );
}
