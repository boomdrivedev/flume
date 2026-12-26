//! Opens Rex gives a call of no answer, over Rex's recorded answers:
//! unanswered and never refused, nothing asked or closed after the call,
//! and what they left found late by its block's label, or gone only on two
//! looks a bound apart
//! (rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is).

use super::*;
use crate::host::mark::MARK;
use crate::profiles::terminal::unanswered::standing::Shell;
use std::sync::Mutex;

const SECRET: &str = "the-starts-own-secret";

const GONE: Heard = Heard::Exited { exit: Exit::Gone };

/// A block Rex lists: its Rex session, its window, its id, its label and
/// its child.
type Listed = (
    &'static str,
    &'static str,
    &'static str,
    String,
    Option<u32>,
);

/// The Rex a test's profile asks: what its server lists, and the call it
/// gives no answer.
#[derive(Default)]
struct Stand {
    silent: Mutex<Option<&'static str>>,
    /// Whether no server listens at the socket.
    down: Mutex<bool>,
    blocks: Mutex<Vec<Listed>>,
}

impl Stand {
    fn answer(&self, call: &RexCall<'_>) -> Answer {
        let refused = |words: String| {
            Ok(RexRan {
                success: false,
                status: "exit status: 1".into(),
                stderr: format!("Error: {words}"),
                ..RexRan::default()
            })
        };
        if let Some(silent) = *self.silent.lock().unwrap() {
            if call.args.contains(&silent) {
                return Err(NoAnswer::Late(format!(
                    "rex {} did not answer within {} seconds",
                    words(call.args),
                    call.bound.as_secs_f32()
                )));
            }
        }
        if *self.down.lock().unwrap() {
            return refused(format!("{NO_SERVER} {}", call.socket.display()));
        }
        let blocks = self.blocks.lock().unwrap().clone();
        let child = |id: &str| {
            blocks
                .iter()
                .find(|block| block.2 == id)
                .map(|block| block.4)
        };
        let answer = match call.args {
            ["api", "call", "server.status"] => {
                json!({ "api_revision": API_REVISION, "rex_version": "1.0.1" })
            }
            ["api", "call", "session.list"] => {
                let sessions: BTreeSet<&str> = blocks.iter().map(|block| block.0).collect();
                let sessions: Vec<Value> = sessions
                    .iter()
                    .map(|session| json!({ "session_id": session }))
                    .collect();
                json!({ "sessions": sessions })
            }
            ["api", "call", "-s", session, "session.view"] => {
                let windows: Vec<Value> = blocks
                    .iter()
                    .filter(|block| block.0 == *session)
                    .map(|(_, window, id, label, _)| {
                        json!({
                            "window_id": window,
                            "layers": [{ "blocks": [{ "block_id": id, "label": label }] }],
                        })
                    })
                    .collect();
                json!({ "windows": windows })
            }
            ["block", "call", "-s", _, "-b", id, method] => match (child(id), *method) {
                (None, _) => return refused(format!("block target \"{id}\" not found")),
                (Some(pid), "process") => json!({
                    "child": pid.map(|pid| json!({ "pid": pid })),
                    "last_exit": null,
                }),
                (Some(pid), _) => json!({ "records": [
                    { "owner": { "pid": pid }, "state": "working" },
                ] }),
            },
            ["block", "close", "-s", _, id] => {
                self.blocks.lock().unwrap().retain(|block| block.2 != *id);
                Value::Null
            }
            _ => json!({}),
        };
        printed(answer.to_string())
    }
}

/// A profile over a stand of Rex's.
struct Bench {
    rex: Rex,
    stand: Arc<Stand>,
    answers: Arc<RexAnswers>,
    scratch: PathBuf,
}

impl Bench {
    fn new(name: &str) -> Bench {
        let scratch = std::env::temp_dir().join(format!("frl-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&scratch);
        fs::create_dir_all(&scratch).expect("a scratch folder");
        let stand = Arc::new(Stand::default());
        let asked = stand.clone();
        let answers = RexAnswers::new(move |call, _| asked.answer(call));
        let rex = rex_at(&scratch)
            .with_program(scratch.join("no-rex"))
            .with_runs(answers.clone())
            .with_login(&[]);
        Bench {
            rex,
            stand,
            answers,
            scratch,
        }
    }

    fn socket(&self) -> PathBuf {
        self.rex.socket(None).expect("flume's own session's socket")
    }

    fn silent(&self, call: Option<&'static str>) {
        *self.stand.silent.lock().unwrap() = call;
    }

    /// The open of `identity()`, or its run where `ran`.
    fn open(&self, ran: bool) -> Opened {
        let folder = self.scratch.join("state").to_string_lossy().into_owned();
        let command = AgentCommand {
            env: BTreeMap::from([(MARK.to_string(), SECRET.to_string())]),
            ..command("claude")
        };
        let (place, who) = (place(), identity());
        if ran {
            Terminal::run(
                &self.rex,
                &place,
                &folder,
                &command,
                &who,
                &OpenIn::Own,
                None,
            )
        } else {
            self.rex
                .open(&place, &folder, &command, &who, &OpenIn::Own, None)
        }
    }

    /// The open of `identity()`, its `session.create` given no answer and
    /// every call after it answered.
    fn unanswered(&self) {
        self.silent(Some("session.create"));
        let opened = self.open(false);
        assert!(matches!(opened, Opened::Unanswered { .. }), "{opened:?}");
        self.silent(None);
    }

    fn lists(&self, blocks: &[(&'static str, &'static str, &'static str, &str, Option<u32>)]) {
        *self.stand.blocks.lock().unwrap() = blocks
            .iter()
            .map(|(session, window, id, label, child)| {
                (*session, *window, *id, (*label).to_string(), *child)
            })
            .collect();
    }

    fn record(&self) -> Option<Value> {
        self.rex.agent_record(&identity()).expect("the records")
    }

    fn heard(&self) -> Heard {
        self.rex.watch(&identity(), Arc::new(|| {})).heard()
    }

    fn is_lost(&self, words: &str) {
        let heard = self.heard();
        assert!(
            matches!(&heard, Heard::Lost { why } if why.contains(words)),
            "{heard:?} says nothing of {words}"
        );
    }

    /// The first empty look put a bound earlier, as the clock passing it
    /// would.
    fn a_bound_later(&self) {
        let mut record = self.record().expect("the record");
        let since = record["nothing_since"].as_u64().expect("a first look");
        let bound = record["bound"].as_u64().expect("the open's bound");
        record["nothing_since"] = json!(since - bound);
        let key = self.rex.agent_key(&identity());
        write_record(&*self.rex.records, &key, &record).expect("the record");
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.scratch);
    }
}

/// The terminal-profiles spec's scenario "Each call of a Rex open that
/// goes unanswered".
#[test]
fn an_open_rex_does_not_answer_is_unanswered_and_keeps_its_record() {
    let cases = [
        ("session.create", false),
        ("session.new_window", false),
        ("session.new_split", false),
        ("session.new_window", true),
    ];
    for (n, (call, ran)) in cases.into_iter().enumerate() {
        let bench = Bench::new(&format!("each{n}"));
        let socket = bench.socket();
        if call != "session.create" {
            bench.lists(&[("s1", "w1", "b1", "another's", None)]);
            bench
                .rex
                .keep_session(&place(), "s1", &socket)
                .expect("the base's Rex session");
        }
        if call == "session.new_split" {
            bench
                .rex
                .keep_window(&place(), "w1", "s1", &socket, "fix--one")
                .expect("the place's window");
        }
        bench.silent(Some(call));
        let opened = bench.open(ran);
        let Opened::Unanswered { why } = &opened else {
            panic!("an open whose {call} went unanswered gave {opened:?}");
        };
        assert!(
            why.contains(call) && why.contains("did not answer within 10 seconds"),
            "{why}"
        );
        let calls = bench.answers.calls(&socket);
        assert!(
            calls.last().is_some_and(|last| last.contains(call)),
            "Rex was asked again after {call}: {calls:#?}"
        );
        let record = bench.record().expect("the start's record");
        assert_eq!(record["unanswered"].as_str(), Some(why.as_str()));
        assert_eq!(record["socket"].as_str(), socket.to_str());
        assert!(!record.to_string().contains(SECRET), "{record}");
        let start = PathBuf::from(record["start"].as_str().expect("the start's folder"));
        assert!(start.join("start").exists(), "its start script went");
    }
}

/// The terminal-profiles spec's scenario "Rex could not be run".
#[test]
fn an_open_that_never_ran_rex_is_refused() {
    let mut bench = Bench::new("notrun");
    bench.rex = bench.rex.clone().with_runs(Arc::new(Process));
    let call = bench.rex.ask(&bench.socket(), &["api", "call"]);
    assert!(
        matches!(&call, Call::Unanswered(NoAnswer::NotRun(_))),
        "{call:?}"
    );
    for ran in [false, true] {
        let opened = bench.open(ran);
        assert!(
            matches!(&opened, Opened::Refused { reason } if reason.contains("rex could not be run")),
            "{opened:?}"
        );
        assert_eq!(bench.record(), None, "a record stands");
    }
}

/// The terminal-profiles spec's scenario "A block that came up late".
#[test]
fn a_block_that_came_up_late_is_found_by_its_label() {
    let bench = Bench::new("late");
    bench.unanswered();
    let (own, other) = (Shell::carrying(SECRET), Shell::carrying("another's"));
    let name = rex_name(&identity());
    bench.lists(&[
        ("s1", "w1", "b1", "a person's", None),
        ("s2", "w2", "b2", &name, other.pid()),
        ("s3", "w3", "b3", &name, own.pid()),
    ]);
    assert_eq!(bench.rex.state(&identity()), AgentState::Working);
    let socket = bench.socket();
    assert_eq!(
        bench.rex.block(&identity()),
        Some(Block {
            id: "b3".into(),
            socket: socket.clone()
        })
    );
    assert_eq!(
        bench.rex.window(&place()),
        Some(("w3".to_string(), socket.clone()))
    );
    assert_eq!(
        bench.rex.base_session(&place()),
        Some(("s3".to_string(), socket.clone()))
    );
    assert_eq!(bench.rex.close(&identity()), Closed::Closed);
    let calls = bench.answers.calls(&socket);
    let closes: Vec<&String> = calls.iter().filter(|call| call.contains("close")).collect();
    assert_eq!(closes, ["block close -s s3 b3"]);
    assert_eq!(bench.record(), None, "the record once closed");
}

/// The terminal-profiles spec's scenario "No block of the start". An
/// unanswered look between the two has the first forgotten, and a server
/// that no longer listens says it at once.
#[test]
fn rex_hears_nothing_left_only_on_two_reads_a_bound_apart() {
    let bench = Bench::new("nothing");
    bench.unanswered();
    bench.lists(&[("s1", "w1", "b1", "a person's", None)]);
    bench.is_lost("listed nothing of it once");
    bench.is_lost("listed nothing of it once");
    bench.a_bound_later();
    bench.silent(Some("session.view"));
    bench.is_lost("session.view did not answer");
    bench.silent(None);
    bench.is_lost("listed nothing of it once");
    bench.a_bound_later();
    assert_eq!(bench.heard(), GONE);
    assert_eq!(bench.record(), None, "the record once gone");

    let bench = Bench::new("down");
    bench.unanswered();
    *bench.stand.down.lock().unwrap() = true;
    assert_eq!(bench.heard(), GONE);
    assert_eq!(bench.record(), None, "the record of a server that is gone");
}
