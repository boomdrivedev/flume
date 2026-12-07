//! A hand-off that herdr answers `agent_not_ready`: nothing typed, so no
//! sending, and made again while the agent runs in its pane, within the
//! start's bound; past it, or once the agent has ended, refused in herdr's
//! words. The profile's calls over herdr's recorded answers, then a fix's
//! code stage driven through the core with the profile handing its prompt
//! off (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).

use super::*;
use flume_conformance::engine::world::{launch, launched, World};
use flume_core::Engine;
use flume_fakes::{FakeAgent, FakeResolver, FakeTerminal};
use flume_seams::{
    Agent, Binding, Change, Host, Kinds, MergeQueue, Part, Place, PlaceId, Resolver, Seconds,
    StageState, Window,
};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst};

/// herdr's words with its `agent_not_ready`.
const NOT_READY_WORDS: &str = "agent is not ready for input";

/// herdr's refusal `code`, in its words `words`.
fn refused(code: &str, words: &str) -> Answer {
    printed(json!({ "error": { "code": code, "message": words } }))
}

/// herdr's answer to `pane get <id>`: the pane, its agent listed and read
/// unknown, as herdr lists an agent it does not yet read ready.
fn pane_listed(id: &str) -> Answer {
    printed(json!({
        "result": { "pane": { "pane_id": id, "agent": "amp", "agent_status": "unknown" } }
    }))
}

/// The profile over herdr's answers, the agent `identity()` kept in the
/// pane `w1:p2`: each `agent prompt` answered `agent_not_ready` its first
/// `refusals` times, then as `then` answers; every other call taken.
fn not_ready_for(
    name: &str,
    refusals: usize,
    then: impl Fn(&HerdrCall<'_>) -> Answer + Send + Sync + 'static,
) -> (Herdr, Arc<Answers>, PathBuf) {
    let prompts = AtomicUsize::new(0);
    over_answers(name, move |call| match call.args {
        ["pane", "get", id, ..] => pane_listed(id),
        ["agent", "prompt", ..] if prompts.fetch_add(1, SeqCst) < refusals => {
            refused(NOT_READY, NOT_READY_WORDS)
        }
        ["agent", "prompt", ..] => then(call),
        _ => printed(json!({ "result": {} })),
    })
}

/// The calls of `answers` that begin with `words`.
fn calls_of(answers: &Answers, words: &str) -> usize {
    answers
        .relay_calls()
        .iter()
        .filter(|call| call.starts_with(words))
        .count()
}

/// herdr's answer to a prompt it took.
fn taken(_: &HerdrCall<'_>) -> Answer {
    printed(json!({ "result": {} }))
}

#[test]
fn a_prompt_herdr_reads_not_ready_once_is_handed_off_again_and_taken() {
    // The watched send and the plain send each make the prompt again
    // after herdr's `agent_not_ready`, and clear the held input once.
    let (herdr, answers, scratch) = not_ready_for("again-watched", 1, taken);
    assert_eq!(
        herdr.send_watching(&identity(), "go", Duration::from_secs(60)),
        SentWatching::Began
    );
    assert_eq!(calls_of(&answers, "agent prompt w1:p2 go --wait"), 2);
    assert_eq!(calls_of(&answers, "agent send-keys w1:p2 ctrl+c"), 1);
    let _ = fs::remove_dir_all(scratch);
    let (herdr, answers, scratch) = not_ready_for("again-plain", 1, taken);
    assert_eq!(herdr.send(&identity(), "go"), Sent::Sent);
    assert_eq!(calls_of(&answers, "agent prompt w1:p2 go"), 2);
    assert_eq!(calls_of(&answers, "agent send-keys w1:p2 ctrl+c"), 1);
    let _ = fs::remove_dir_all(scratch);
}

#[test]
fn a_clearing_herdr_reads_not_ready_is_made_again_before_the_prompt() {
    // herdr's `agent_not_ready` to the ctrl+c, which typed nothing, has
    // it made again, and the prompt follows once herdr took it.
    let clears = AtomicUsize::new(0);
    let (herdr, answers, scratch) = over_answers("clearing", move |call| match call.args {
        ["pane", "get", id, ..] => pane_listed(id),
        ["agent", "send-keys", ..] if clears.fetch_add(1, SeqCst) == 0 => {
            refused(NOT_READY, NOT_READY_WORDS)
        }
        _ => printed(json!({ "result": {} })),
    });
    assert_eq!(herdr.send(&identity(), "go"), Sent::Sent);
    assert_eq!(calls_of(&answers, "agent send-keys w1:p2 ctrl+c"), 2);
    assert_eq!(calls_of(&answers, "agent prompt w1:p2 go"), 1);
    let _ = fs::remove_dir_all(scratch);
}

#[test]
fn a_prompt_herdr_reads_not_ready_past_the_start_bound_is_refused_in_its_words() {
    // herdr answers `agent_not_ready` until the start's bound, cut to 10
    // milliseconds, has passed: each send is refused in herdr's words,
    // naming the bound.
    let (herdr, _, scratch) = not_ready_for("past", usize::MAX, taken);
    let herdr = herdr.with_start_timeout(Duration::from_millis(10));
    let reasons = [
        match herdr.send_watching(&identity(), "go", Duration::from_secs(60)) {
            SentWatching::Refused { reason } => reason,
            other => panic!("the watched send gave {other:?}"),
        },
        match herdr.send(&identity(), "go") {
            Sent::Refused { reason } => reason,
            other => panic!("the send gave {other:?}"),
        },
    ];
    for reason in reasons {
        assert!(
            reason.starts_with(&format!("herdr refused ({NOT_READY}): {NOT_READY_WORDS}")),
            "{reason}"
        );
        assert!(
            reason.ends_with(
                "handed off again for 10ms, the time a start gives its agent to come up"
            ),
            "{reason}"
        );
    }
    let _ = fs::remove_dir_all(scratch);
}

#[test]
fn a_prompt_to_an_agent_that_ended_while_not_ready_is_refused_naming_it() {
    // The agent ends after herdr's `agent_not_ready`: its pane is gone,
    // and the hand-off is refused in herdr's words with no prompt made
    // again.
    let ended = AtomicBool::new(false);
    let (herdr, answers, scratch) = over_answers("ended", move |call| match call.args {
        ["pane", "get", ..] if ended.load(SeqCst) => refused("pane_not_found", "no such pane"),
        ["pane", "get", id, ..] => pane_listed(id),
        ["agent", "get", ..] => refused("agent_not_found", "no such agent"),
        ["agent", "prompt", ..] => {
            ended.store(true, SeqCst);
            refused(NOT_READY, NOT_READY_WORDS)
        }
        _ => printed(json!({ "result": {} })),
    });
    match herdr.send_watching(&identity(), "go", Duration::from_secs(60)) {
        SentWatching::Refused { reason } => assert_eq!(
            reason,
            format!("herdr refused ({NOT_READY}): {NOT_READY_WORDS}; the agent has since ended")
        ),
        other => panic!("the watched send gave {other:?}"),
    }
    assert_eq!(calls_of(&answers, "agent prompt"), 1);
    let _ = fs::remove_dir_all(scratch);
}

#[test]
fn every_other_answer_of_the_hand_off_reads_as_before() {
    // `agent_prompt_stalled` and `timeout` are the turn not seen, and any
    // other refusal refuses at once, each with one prompt made.
    for (code, watched) in [
        (STALLED, "not seen"),
        ("timeout", "not seen"),
        ("agent_pane_busy", "refused"),
    ] {
        let (herdr, answers, scratch) =
            not_ready_for(code, 0, move |_| refused(code, "herdr's words"));
        let answer = herdr.send_watching(&identity(), "go", Duration::from_secs(60));
        let read = match &answer {
            SentWatching::NotSeen { why } => {
                assert_eq!(why, &format!("herdr answered ({code}): herdr's words"));
                "not seen"
            }
            SentWatching::Refused { reason } => {
                assert_eq!(reason, &format!("herdr refused ({code}): herdr's words"));
                "refused"
            }
            SentWatching::Began => "began",
        };
        assert_eq!(read, watched, "{code}");
        assert_eq!(calls_of(&answers, "agent prompt"), 1, "{code}");
        let _ = fs::remove_dir_all(scratch);
    }
}

/// The world's fake terminal, but for the hand-off of a prompt, which
/// goes to the herdr profile: a start's agent as the core drives it in
/// herdr. A text a plain send handed off is submitted to the fake agent,
/// as its program records the prompt it took.
struct Handed {
    fake: Arc<FakeTerminal>,
    herdr: Herdr,
    agent: Arc<FakeAgent>,
}

impl Terminal for Handed {
    fn open(
        &self,
        place: &PlaceRef,
        folder: &str,
        command: &AgentCommand,
        identity: &Identity,
        at: &OpenIn,
        session: Option<&str>,
    ) -> Opened {
        self.fake
            .open(place, folder, command, identity, at, session)
    }

    fn run(
        &self,
        place: &PlaceRef,
        folder: &str,
        command: &AgentCommand,
        identity: &Identity,
        at: &OpenIn,
        session: Option<&str>,
    ) -> Opened {
        self.fake.run(place, folder, command, identity, at, session)
    }

    fn send(&self, agent: &Identity, text: &str) -> Sent {
        let sent = self.herdr.send(agent, text);
        if sent == Sent::Sent {
            self.agent.submits(agent, text);
        }
        sent
    }

    fn sends(&self) -> bool {
        self.fake.sends()
    }

    fn state(&self, agent: &Identity) -> AgentState {
        self.fake.state(agent)
    }

    fn send_to(&self, session: &str, text: &str) -> ToSession {
        self.fake.send_to(session, text)
    }

    fn session_state(&self, session: &str) -> Option<AgentState> {
        self.fake.session_state(session)
    }

    fn agents_in(&self, session: Option<&str>) -> AgentsIn {
        self.fake.agents_in(session)
    }

    fn screen(&self, agent: &Identity) -> Option<String> {
        self.fake.screen(agent)
    }

    fn answer_trust(&self, agent: &Identity) -> bool {
        self.fake.answer_trust(agent)
    }

    fn close(&self, agent: &Identity) -> Closed {
        self.fake.close(agent)
    }

    fn tidy(&self, place: &PlaceRef) -> TerminalTidy {
        self.fake.tidy(place)
    }

    fn kept(&self) -> Vec<String> {
        self.fake.kept()
    }

    fn show(&self, place: &PlaceRef, clues: &Clues) -> Shown {
        self.fake.show(place, clues)
    }

    fn shown_at(&self, place: &PlaceRef, agent: Option<&Identity>) -> ShownAt {
        self.fake.shown_at(place, agent)
    }

    fn setup(&self) -> Vec<String> {
        self.fake.setup()
    }

    fn session(&self) -> Option<String> {
        self.fake.session()
    }

    fn attach(&self, session: Option<&str>, view: View) -> Attached {
        self.fake.attach(session, view)
    }

    fn runs(&self, sessions: &[Option<&str>]) -> Vec<SessionRuns> {
        self.fake.runs(sessions)
    }

    fn relay(&self, agent: &Identity) -> Result<Box<dyn Relay + '_>, String> {
        self.fake.relay(agent)
    }

    fn send_watching(&self, agent: &Identity, text: &str, within: Duration) -> SentWatching {
        self.herdr.send_watching(agent, text, within)
    }

    fn program_process(&self, agent: &Identity) -> ProgramProcess {
        self.fake.program_process(agent)
    }

    fn starts(&self, kind: &str, env: &BTreeMap<String, String>) -> Result<(), String> {
        self.fake.starts(kind, env)
    }
}

/// The world's resolver, each terminal profile it carries answered by
/// `terminal`.
struct Through {
    fakes: Arc<FakeResolver>,
    terminal: Arc<dyn Terminal>,
}

impl Resolver for Through {
    fn kinds(&self) -> Arc<dyn Kinds> {
        self.fakes.kinds()
    }

    fn place_profiles(&self) -> Vec<String> {
        self.fakes.place_profiles()
    }

    fn place(&self, repository: &str, binding: &Binding) -> Option<Arc<dyn Place>> {
        self.fakes.place(repository, binding)
    }

    fn change(&self, profile: &str) -> Option<Arc<dyn Change>> {
        self.fakes.change(profile)
    }

    fn merge_queue(&self, profile: &str) -> Option<Arc<dyn MergeQueue>> {
        self.fakes.merge_queue(profile)
    }

    fn agent(&self, program: &str) -> Option<Arc<dyn Agent>> {
        self.fakes.agent(program)
    }

    fn terminal(&self, profile: &str) -> Option<Arc<dyn Terminal>> {
        self.fakes.terminal(profile).map(|_| self.terminal.clone())
    }

    fn terminal_profiles(&self) -> Vec<String> {
        self.fakes.terminal_profiles()
    }

    fn window(&self, profile: &str) -> Option<Arc<dyn Window>> {
        self.fakes.window(profile)
    }

    fn window_profiles(&self) -> Vec<String> {
        self.fakes.window_profiles()
    }
}

/// The fix `one` launched over `world` with `herdr` handing its code
/// stage's prompt off, its agent kept in the pane `w1:p2` and read
/// unknown until the launch is over, then waiting: the engine, the place
/// and code's start.
fn launched_through(world: &World, herdr: Herdr) -> (Engine, PlaceId, Identity) {
    let code = World::identity("fix", "one", "code", 1);
    herdr
        .keep(
            &code,
            &Kept {
                pane: Pane {
                    id: "w1:p2".into(),
                    socket: "/run/h.sock".into(),
                },
                name: herdr_name(&code),
                place: None,
                trust: None,
                ran: false,
                program: None,
            },
        )
        .expect("code's pane kept");
    let terminal: Arc<dyn Terminal> = Arc::new(Handed {
        fake: world.terminal.clone(),
        herdr,
        agent: world.agent.clone(),
    });
    let engine = Engine::new(
        Arc::new(Through {
            fakes: world.resolver.clone(),
            terminal: terminal.clone(),
        }),
        terminal,
        world.store.clone(),
        world.drives.clone(),
        world.history.clone(),
        world.host.clone(),
        world.defaults.clone(),
    );
    world.terminal.comes_up(AgentState::Unknown);
    launched(&engine.launch(&launch("fix", "one", Some("mend it")))).expect("the fix launched");
    world.terminal.set_state(&code, AgentState::Waiting);
    (engine, World::id("fix", "one"), code)
}

/// The sendings code's start holds.
fn sendings(world: &World, id: &PlaceId) -> Vec<Seconds> {
    world
        .held(id)
        .and_then(|held| held.stages[0].start.clone())
        .expect("code's start")
        .prompt
        .sendings
}

#[test]
fn a_stage_whose_prompt_herdr_reads_not_ready_once_begins() {
    // herdr refuses the watched send's prompt `agent_not_ready` once,
    // then takes it and sees its turn: code begins on one sending.
    let world = World::new();
    world
        .agent
        .reads_from_its_terminal(&[Part::Received, Part::Asking]);
    let (herdr, answers, scratch) = not_ready_for("stage-begins", 1, taken);
    let (engine, id, _) = launched_through(&world, herdr);
    let at = world.host.now();
    engine.settle(Some(&id));
    assert_eq!(world.stage_state(&id, "code"), Some(StageState::Begun));
    assert_eq!(sendings(&world, &id), vec![at], "the sendings held");
    assert_eq!(
        calls_of(&answers, "agent prompt"),
        2,
        "the prompts herdr was given"
    );
    let _ = fs::remove_dir_all(scratch);
}

#[test]
fn a_stage_whose_plain_prompt_herdr_reads_not_ready_once_begins_from_its_taking() {
    // herdr refuses the plain send's prompt `agent_not_ready` once, 90
    // seconds passing, then takes it: code begins on one sending, held at
    // the time herdr took it.
    let world = World::new();
    let host = world.host.clone();
    let prompts = AtomicUsize::new(0);
    let (herdr, answers, scratch) = over_answers("stage-plain", move |call| match call.args {
        ["pane", "get", id, ..] => pane_listed(id),
        ["agent", "prompt", ..] if prompts.fetch_add(1, SeqCst) == 0 => {
            host.advance(90);
            refused(NOT_READY, NOT_READY_WORDS)
        }
        _ => printed(json!({ "result": {} })),
    });
    let (engine, id, _) = launched_through(&world, herdr);
    let at = world.host.now();
    engine.settle(Some(&id));
    assert_eq!(world.stage_state(&id, "code"), Some(StageState::Begun));
    assert_eq!(sendings(&world, &id), vec![at + 90], "the sendings held");
    assert_eq!(
        calls_of(&answers, "agent prompt"),
        2,
        "the prompts herdr was given"
    );
    let _ = fs::remove_dir_all(scratch);
}

#[test]
fn a_stage_whose_prompt_herdr_reads_not_ready_past_the_start_bound_is_never_begun() {
    // herdr refuses the watched send's prompt `agent_not_ready` until the
    // start's bound, cut to 10 milliseconds, has passed: code is never
    // begun, its failure in herdr's words.
    let world = World::new();
    world
        .agent
        .reads_from_its_terminal(&[Part::Received, Part::Asking]);
    let (herdr, _, scratch) = not_ready_for("stage-never", usize::MAX, taken);
    let herdr = herdr.with_start_timeout(Duration::from_millis(10));
    let (engine, id, code) = launched_through(&world, herdr);
    engine.settle(Some(&id));
    assert_eq!(world.stage_state(&id, "code"), Some(StageState::NeverBegun));
    let failures = world.held(&id).expect("the place").failures;
    let words = format!(
        "the terminal did not send {code} its prompt: herdr refused ({NOT_READY}): {NOT_READY_WORDS}"
    );
    assert!(
        failures.iter().any(|failure| failure.starts_with(&words)),
        "no failure names herdr's words: {failures:?}"
    );
    assert!(
        world.terminal.sent_to(&code).is_empty(),
        "something was typed"
    );
    let _ = fs::remove_dir_all(scratch);
}
