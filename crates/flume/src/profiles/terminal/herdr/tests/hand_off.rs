//! A hand-off that herdr answers `agent_not_ready`: nothing typed, so no
//! sending, and made again while the agent runs in its pane, within the
//! start's bound; past it, or once the agent has ended, refused in herdr's
//! words. A prompt herdr gives no answer to within its bound may have been
//! typed, so its sending's outcome is unknown, and the core reads its
//! receipt as a taken one's. The profile's calls over herdr's recorded
//! answers, then a fix's code stage driven through the core with the
//! profile handing its prompt off
//! (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt,
//! the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound).

use super::*;
use flume_conformance::engine::world::{launch, launched, World};
use flume_core::Engine;
use flume_fakes::{FakeAgent, FakeHost, FakeResolver, FakeTerminal};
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

/// No answer from herdr to `call` within its bound, in the words the
/// profile's process gives a call it ended at its bound.
fn late(call: &HerdrCall<'_>) -> Answer {
    Err(NoAnswer::Late(format!(
        "herdr {} did not answer within {} seconds",
        call.args[0],
        call.bound.as_secs_f32()
    )))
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
fn a_prompt_herdr_does_not_answer_within_its_bound_is_unknown_naming_it() {
    // herdr was handed the prompt and gave no answer within the call's
    // bound, so it may have typed it: the send answers unknown and the
    // watched send the turn not seen, each naming the bound, with the
    // prompt made once and never again.
    let (herdr, answers, scratch) = not_ready_for("late-plain", 0, late);
    match herdr.send(&identity(), "go") {
        Sent::Unknown { why } => assert_eq!(why, "herdr agent did not answer within 10 seconds"),
        other => panic!("the send gave {other:?}"),
    }
    assert_eq!(calls_of(&answers, "agent prompt w1:p2 go"), 1);
    let _ = fs::remove_dir_all(scratch);
    let (herdr, answers, scratch) = not_ready_for("late-watched", 0, late);
    match herdr.send_watching(&identity(), "go", Duration::from_secs(60)) {
        SentWatching::NotSeen { why } => {
            assert_eq!(why, "herdr agent did not answer within 70 seconds")
        }
        other => panic!("the watched send gave {other:?}"),
    }
    assert_eq!(calls_of(&answers, "agent prompt w1:p2 go --wait"), 1);
    let _ = fs::remove_dir_all(scratch);
}

#[test]
fn a_hand_off_that_ends_before_its_prompt_is_refused() {
    // A clearing herdr gives no answer to hands off no prompt, and a
    // prompt herdr could not be run for asked nothing of it: each send is
    // refused in its words, as nothing of the prompt was typed.
    let (herdr, answers, scratch) = over_answers("late-clearing", |call| match call.args {
        ["pane", "get", id, ..] => pane_listed(id),
        ["agent", "send-keys", ..] => late(call),
        _ => taken(call),
    });
    assert_eq!(
        herdr.send(&identity(), "go"),
        Sent::Refused {
            reason: "herdr agent did not answer within 10 seconds".into()
        }
    );
    assert_eq!(calls_of(&answers, "agent prompt"), 0, "a prompt was made");
    let _ = fs::remove_dir_all(scratch);
    let (herdr, _, scratch) = not_ready_for("not-run", 0, |_| {
        Err(NoAnswer::NotRun("herdr could not be run: gone".into()))
    });
    assert_eq!(
        herdr.send(&identity(), "go"),
        Sent::Refused {
            reason: "herdr could not be run: gone".into()
        }
    );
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

    fn answer_trust(&self, agent: &Identity) -> TrustAnswer {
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

    fn session(&self) -> Result<Option<String>, String> {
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

    fn watch(&self, agent: &Identity, wake: flume_seams::Wake) -> Box<dyn flume_seams::Watch> {
        self.fake.watch(agent, wake)
    }

    fn starts(&self, kind: &str, env: &BTreeMap<String, String>) -> Result<(), String> {
        self.fake.starts(kind, env)
    }
}

/// The world's resolver, each terminal profile it carries answered by
/// `terminal`.
pub(super) struct Through {
    pub(super) fakes: Arc<FakeResolver>,
    pub(super) terminal: Arc<dyn Terminal>,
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

    fn claims(&self, profile: &str) -> Option<Arc<dyn flume_seams::ClaimStore>> {
        self.fakes.claims(profile)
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
                pid: None,
                started: None,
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
    )
    .with_fetcher(world.fetcher.clone());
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

/// `then` run at the `n`th sleep on `host`'s clock from now, as another
/// process acts while a settle sleeps.
fn at_sleep(host: Arc<FakeHost>, n: usize, then: impl FnOnce() + Send + 'static) {
    if n <= 1 {
        host.at_next_sleep(then);
        return;
    }
    let again = host.clone();
    host.at_next_sleep(move || at_sleep(again, n - 1, then));
}

#[test]
fn a_stage_whose_plain_prompt_herdr_answers_late_begins_on_its_receipt() {
    // As on deneb under load: herdr takes the plain send's prompt but
    // gives no answer within its bound, 47 seconds having passed since
    // the sending was made, and the agent records the prompt 20 seconds
    // after flume stopped waiting on herdr, 67 seconds after the sending
    // was made. The sending's outcome is unknown, never failed: its
    // receipt is read over the 60 seconds from the late answer, and code
    // begins on that one sending, with no never-begun end recorded or
    // delivered and no failure.
    let world = World::new();
    let host = world.host.clone();
    let agent = world.agent.clone();
    let code = World::identity("fix", "one", "code", 1);
    let (herdr, answers, scratch) = over_answers("stage-late", move |call| match call.args {
        ["pane", "get", id, ..] => pane_listed(id),
        ["agent", "prompt", _, text, ..] => {
            host.advance(47);
            let (agent, code, text) = (agent.clone(), code.clone(), text.to_string());
            at_sleep(host.clone(), 4, move || agent.submits(&code, &text));
            late(call)
        }
        _ => taken(call),
    });
    let (engine, id, _) = launched_through(&world, herdr);
    let at = world.host.now();
    engine.settle(Some(&id));
    assert_eq!(world.stage_state(&id, "code"), Some(StageState::Begun));
    assert_eq!(sendings(&world, &id), vec![at + 47], "the sendings held");
    let held = world.held(&id).expect("the place");
    let start = held.stages[0].start.clone().expect("code's start");
    assert_eq!(start.prompt.received_at, Some(at + 67), "the receipt read");
    assert_eq!(held.stages[0].end, None, "an end was recorded");
    assert!(held.failures.is_empty(), "failures: {:?}", held.failures);
    let deliveries = format!("{:?}", world.deliveries());
    assert!(
        !deliveries.contains("never-begun"),
        "a never-begun end was delivered: {deliveries}"
    );
    assert_eq!(
        calls_of(&answers, "agent prompt"),
        1,
        "the prompts herdr was given"
    );
    let _ = fs::remove_dir_all(scratch);
}

#[test]
fn a_stage_whose_plain_prompt_herdr_refuses_is_never_begun() {
    // herdr refuses the plain send's prompt outright: the sending failed,
    // and code is never begun at once, its failure in herdr's words.
    let world = World::new();
    let (herdr, _, scratch) = not_ready_for("stage-refused", 0, |_| {
        refused("agent_pane_busy", "herdr's words")
    });
    let (engine, id, code) = launched_through(&world, herdr);
    engine.settle(Some(&id));
    assert_eq!(world.stage_state(&id, "code"), Some(StageState::NeverBegun));
    let failures = world.held(&id).expect("the place").failures;
    assert_eq!(
        failures,
        vec![format!(
            "the terminal did not send {code} its prompt: herdr refused (agent_pane_busy): herdr's words"
        )]
    );
    let _ = fs::remove_dir_all(scratch);
}

/// How a test's herdr answers one call.
type Answering = fn(&HerdrCall<'_>) -> Answer;

#[test]
fn a_line_herdr_does_not_answer_for_a_session_is_unknown_and_its_clearing_a_refusal() {
    // The end-delivery and terminal-profiles specs' send to a recipient's
    // session: a prompt herdr gave no answer to may have been typed, so it
    // is unknown and made once; a clearing with no answer, a prompt herdr
    // refused and one herdr could not be run for are each refused.
    let session = &Pane {
        id: "w1:p2".into(),
        socket: "/run/h.sock".into(),
    }
    .shown();
    let answering = |name: &str, clearing: Answering, prompt: Answering| {
        over_answers(name, move |call| match call.args {
            ["pane", "get", id, ..] => printed(json!({
                "result": { "pane": { "pane_id": id, "agent": "amp", "agent_status": "idle" } }
            })),
            ["agent", "send-keys", ..] => clearing(call),
            ["agent", "prompt", ..] => prompt(call),
            _ => taken(call),
        })
    };
    let (herdr, answers, scratch) = answering("late-session", taken, late);
    assert_eq!(
        herdr.send_to(session, "go"),
        ToSession::Unknown {
            why: "herdr agent did not answer within 10 seconds".into()
        }
    );
    assert_eq!(calls_of(&answers, "agent prompt"), 1);
    let _ = fs::remove_dir_all(scratch);
    let (herdr, answers, scratch) = answering("late-session-clearing", late, taken);
    assert_eq!(
        herdr.send_to(session, "go"),
        ToSession::Refused {
            reason: "herdr agent did not answer within 10 seconds".into()
        }
    );
    assert_eq!(calls_of(&answers, "agent prompt"), 0);
    let _ = fs::remove_dir_all(scratch);
    let refusing: [(&str, Answering, &str); 2] = [
        (
            "refused-session",
            |_| refused("busy", "the pane is busy"),
            "herdr refused (busy): the pane is busy",
        ),
        (
            "not-run-session",
            |_| Err(NoAnswer::NotRun("herdr could not be run".into())),
            "herdr could not be run",
        ),
    ];
    for (name, prompt, reason) in refusing {
        let (herdr, _, scratch) = answering(name, taken, prompt);
        assert_eq!(
            herdr.send_to(session, "go"),
            ToSession::Refused {
                reason: reason.into()
            }
        );
        let _ = fs::remove_dir_all(scratch);
    }
}
