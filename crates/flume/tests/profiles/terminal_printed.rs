//! The terminal profile that prints the command: the terminal seam's
//! scenarios against it, its refusals among them, a message left
//! waiting with nothing typed, its saying it hands a running agent no words, the
//! command status gives, the same command printed whatever session its
//! stream names, its watch reading the start's lease, attach refused for
//! either view with nothing run, runs holding no part, in attach's words,
//! with nothing run, and agents in a part not read, in the seam's words,
//! with nothing run.

use crate::common::window::StandIn;
use crate::common::*;
use flume::host::System;
use flume::profiles::store::state_dir::StateDir;
use flume::profiles::terminal::printed::Printed;
use flume::profiles::window::terminal::TerminalApp;
use flume_conformance::engine::world::{launch, launched, World};
use flume_conformance::scenario::pass_all;
use flume_conformance::seams::terminal::{self, TerminalHarness};
use flume_core::{Answer, Engine, StandingFound, StreamListed};
use flume_fakes::FakeTerminalRecords;
use flume_seams::*;
use std::sync::Arc;

struct Harness {
    scratch: Scratch,
    seam: Printed,
}

impl TerminalHarness for Harness {
    type Seam = Printed;

    /// The agent's program exits 0, as `flume ack leased` writes its
    /// lease ended.
    fn end_program(&self, identity: &Identity) {
        write_lease(&self.folder(), identity, &serde_json::json!({"ended": 0}));
    }

    /// The agent's lease renewed, as `flume ack leased` renews it while
    /// its command runs.
    fn comes_up(&self, identity: &Identity) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("the clock")
            .as_secs();
        write_lease(
            &self.folder(),
            identity,
            &serde_json::json!({"renewed": now, "until": now + 60}),
        );
    }

    fn seam(&self) -> &Printed {
        &self.seam
    }

    fn shared(&self) -> Arc<dyn Terminal> {
        Arc::new(self.seam.clone())
    }

    fn place(&self) -> PlaceRef {
        PlaceRef {
            repository: self.scratch.path("repository").to_string_lossy().into(),
            location: self
                .scratch
                .path("repository/places/fix--one")
                .to_string_lossy()
                .into(),
            branch: "fix/one".into(),
            base: "main".into(),
            drive: "local".into(),
        }
    }

    fn folder(&self) -> String {
        self.scratch.path("state/fix--one").to_string_lossy().into()
    }

    fn command(&self) -> AgentCommand {
        AgentCommand {
            program: "agent".into(),
            prompt_args: vec!["begin the stage".into()],
            ..AgentCommand::default()
        }
    }

    fn sends(&self) -> bool {
        false
    }

    fn closes(&self) -> bool {
        false
    }

    fn stubborn(&self, _identity: &Identity) {}

    fn session(&self) -> Option<String> {
        None
    }

    fn shows(&self) -> bool {
        false
    }

    fn leave_typed(&self, _identity: &Identity, _text: &str) {}

    fn submitted(&self, _identity: &Identity) -> Vec<String> {
        vec![]
    }

    /// A person runs the printed command and sees any question it asks:
    /// the terminal reads no start held.
    fn held(&self) -> Option<AgentCommand> {
        None
    }

    fn never_up(&self) -> Option<AgentCommand> {
        None
    }

    fn makes(&self) -> bool {
        false
    }

    fn person_pane(&self, _place: &PlaceRef) {}

    fn move_pane(&self, _identity: &Identity) {}

    fn shows_clues(&self) -> bool {
        false
    }

    /// No session is the printed command's to reach.
    fn recipient(&self) -> Option<String> {
        None
    }

    fn received(&self, _session: &str, _awaited: usize) -> Vec<String> {
        vec![]
    }

    fn no_session(&self) -> String {
        "ops".into()
    }

    /// The printed command holds no session a person can be shown, and
    /// refuses both views.
    fn views(&self) -> Vec<View> {
        vec![]
    }

    fn parts(&self) -> Vec<Option<String>> {
        vec![Some("work".into()), None]
    }

    fn refuse_attach(&self, _view: View) -> bool {
        false
    }

    /// The printed command offers no relay.
    fn relays(&self) -> bool {
        false
    }

    /// The printed command holds no part, `work` or its own.
    fn runs_parts(&self) -> Vec<(Option<String>, SessionRuns)> {
        [Some("work".to_string()), None]
            .into_iter()
            .map(|part| {
                (
                    part,
                    SessionRuns::NoPart {
                        reason: NO_SESSION.into(),
                    },
                )
            })
            .collect()
    }
}

/// Why the printed command attaches nothing and holds no part.
const NO_SESSION: &str =
    "the printed command holds no session a person can be shown; its agents run in the commands \
     it printed";

#[test]
fn the_printed_command_passes_the_terminal_scenarios() {
    pass_all("terminal", &terminal::scenarios(), || Harness {
        scratch: Scratch::new("printed"),
        seam: Printed::default(),
    });
}

#[test]
fn the_printed_command_prints_a_run() {
    // A run printed: a command start's run is answered with a line a
    // person runs in the place, which names its environment's file and
    // holds no value of it; the file holds the start's identity and
    // secret; run as printed, it runs the script in the place under that
    // environment; and its state reads unknown.
    let scratch = Scratch::new("printed-run");
    let place = Harness {
        scratch: Scratch::new("printed-run-place"),
        seam: Printed::default(),
    }
    .place();
    let place = PlaceRef {
        location: scratch.path("place").to_string_lossy().into(),
        ..place
    };
    std::fs::create_dir_all(&place.location).expect("the place");
    let folder = scratch.path("state/update--one");
    let script = folder.join("ran/r1/run");
    std::fs::create_dir_all(script.parent().unwrap()).expect("the run's folder");
    let seen = scratch.path("seen");
    std::fs::write(
        &script,
        format!(
            "pwd > '{seen}'\nprintf '%s\\n' \"$FLUME_AGENT\" \"$FLUME_SECRET\" >> '{seen}'\n",
            seen = seen.display()
        ),
    )
    .expect("the script");
    let run = Identity {
        repository: "0123456789ab".into(),
        place: "update--one".into(),
        stage: "main.move#1/1".into(),
        start: 1,
        resume: 0,
    };
    let command = AgentCommand {
        program: "/bin/sh".into(),
        args: vec![script.to_string_lossy().into()],
        env: [
            ("FLUME_AGENT", run.to_string()),
            ("FLUME_SECRET", "s3cret value".to_string()),
            ("FLUME_PLACE", place.location.clone()),
            ("FLUME_STAGE", "main.move#1/1".to_string()),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_string(), value))
        .collect(),
        ..AgentCommand::default()
    };
    let opened = Printed::default().run(
        &place,
        &folder.to_string_lossy(),
        &command,
        &run,
        &OpenIn::Own,
        None,
    );
    let Opened::Opened {
        carried,
        printed: Some(line),
    } = opened
    else {
        panic!("the run was not printed: {opened:?}");
    };
    assert!(!carried, "a run carries no prompt");
    assert!(
        line.starts_with(&format!("cd {} && ", place.location)),
        "{line}"
    );
    assert!(line.contains("/bin/sh"), "{line}");
    assert!(
        line.contains(&script.to_string_lossy().to_string()),
        "{line}"
    );
    assert!(!line.contains("s3cret"), "the line holds a value: {line}");
    let env_file = std::fs::read_dir(folder.join("printed"))
        .expect("the marks")
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .find(|path| path.to_string_lossy().ends_with(".env"))
        .expect("the environment's file");
    assert!(
        line.contains(&env_file.to_string_lossy().to_string()),
        "{line}"
    );
    let env_text = std::fs::read_to_string(&env_file).expect("the environment");
    for name in ["FLUME_AGENT", "FLUME_SECRET"] {
        assert!(env_text.contains(&format!("{name}=")), "{env_text}");
    }
    let ran = std::process::Command::new("/bin/sh")
        .arg("-c")
        .arg(&line)
        .status()
        .expect("the line runs");
    assert!(ran.success(), "{line}");
    let seen = std::fs::read_to_string(&seen).expect("what the script saw");
    assert_eq!(
        seen,
        format!("{}\n{run}\ns3cret value\n", place.location),
        "the script ran in the place under the run's environment"
    );
    assert_eq!(Printed::default().state(&run), AgentState::Unknown);
}

#[test]
fn relay_under_the_printed_command_is_refused_and_runs_nothing() {
    // It holds no part of a terminal a person can be shown; the agent's
    // command printed first, relay writes nothing beside it.
    let scratch = Scratch::new("printed-relay");
    let harness = Harness {
        scratch,
        seam: Printed::default(),
    };
    let agent = Identity {
        repository: "0123456789ab".into(),
        place: "fix--one".into(),
        stage: "code".into(),
        start: 1,
        resume: 0,
    };
    let opened = Printed::default().open(
        &harness.place(),
        &harness.folder(),
        &harness.command(),
        &agent,
        &OpenIn::Own,
        None,
    );
    assert!(matches!(opened, Opened::Opened { .. }), "{opened:?}");
    let folder = std::path::PathBuf::from(harness.folder());
    let before = files_under(&folder);
    match Printed::default().relay(&agent) {
        Err(refused) => assert_eq!(
            refused,
            "the printed command holds no part of a terminal a person can be shown; its agents run in the commands it printed"
        ),
        Ok(_) => panic!("the printed command relayed"),
    }
    assert_eq!(files_under(&folder), before, "relay wrote into the folder");
}

#[test]
fn the_printed_command_holds_no_agent() {
    // Its agents run where a person ran them, so nothing stands under an
    // exited start's identity for a retry to end or wait on.
    assert!(!Printed::default().holds_agents());
}

#[test]
fn attach_under_the_printed_command_is_refused_for_either_view() {
    // No session a person can be shown, for a window or an app.
    for view in [View::Terminal, View::App] {
        for part in [Some("work"), None] {
            assert_eq!(
                Printed::default().attach(part, view),
                Attached::Refused {
                    reason: NO_SESSION.into()
                },
                "attach {part:?} for {}",
                view.name()
            );
        }
    }
}

/// Every file under `folder`, by its path.
fn files_under(folder: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut found = vec![];
    let mut todo = vec![folder.to_path_buf()];
    while let Some(directory) = todo.pop() {
        for entry in std::fs::read_dir(&directory)
            .into_iter()
            .flatten()
            .flatten()
        {
            let path = entry.path();
            if path.is_dir() {
                todo.push(path);
            } else {
                found.push(path);
            }
        }
    }
    found.sort();
    found
}

#[test]
fn attach_under_the_printed_command_runs_nothing() {
    // `work` under the printed command opened through the core for a
    // window and then for its app, each refused in the printed command's
    // words, and nothing run: Terminal.app's `osascript`, the stream's
    // terminal app, asked for no window, and nothing written where the
    // printed command keeps the commands it prints.
    let scratch = Scratch::new("printed-attach");
    let world = World::new();
    let osascript = StandIn::new(&scratch.path("stand-in"), "osascript");
    world.resolver.with_window(
        "terminal",
        Arc::new(TerminalApp::for_system(System::MacOs).with_program(&osascript.path())),
    );
    world.host.set_stream("work", Some(Stream::default()));
    let engine = printed(&world, &scratch);
    world
        .host
        .set_host_display(Some("printed"), None, Some("terminal"));
    let state = scratch.path("state");
    let before = files_under(&state);
    for view in [View::Terminal, View::App] {
        world.host.set_display("work", None, Some(view), None);
        assert_eq!(
            engine.open_session(Some("work")).refusal(),
            Some(
                "the printed command holds no session a person can be shown; its agents run in \
                 the commands it printed"
            ),
            "the open of work for {}",
            view.name()
        );
    }
    assert!(osascript.runs_settled().is_empty(), "a window program ran");
    assert_eq!(world.window.log.count("show"), 0, "the fake window's shows");
    assert_eq!(files_under(&state), before, "the printed command's marks");
}

#[test]
fn runs_under_the_printed_command_holds_no_part_and_runs_nothing() {
    // `work` and its own part each answered that it holds no part, in
    // attach's words; and the list over the printed command gives each
    // stream `no session`, its window program asked for nothing and
    // nothing written where the printed command keeps the commands it
    // prints.
    for part in [Some("work"), None] {
        assert_eq!(
            Printed::default().runs(&[part]),
            vec![SessionRuns::NoPart {
                reason: NO_SESSION.into()
            }],
            "runs of {part:?}"
        );
    }
    // Several parts in one call each hold no part, in that order.
    assert_eq!(
        Printed::default().runs(&[Some("work"), Some("work-design"), None]),
        vec![
            SessionRuns::NoPart {
                reason: NO_SESSION.into()
            };
            3
        ],
        "runs of several parts"
    );
    let scratch = Scratch::new("printed-runs");
    let world = World::new();
    let osascript = StandIn::new(&scratch.path("stand-in"), "osascript");
    world.resolver.with_window(
        "terminal",
        Arc::new(TerminalApp::for_system(System::MacOs).with_program(&osascript.path())),
    );
    world.host.set_stream("work", Some(Stream::default()));
    let engine = printed(&world, &scratch);
    world
        .host
        .set_host_display(Some("printed"), None, Some("terminal"));
    let state = scratch.path("state");
    let before = files_under(&state);
    let Answer::List { streams, .. } = engine.list(false) else {
        panic!("the list answered otherwise");
    };
    let lines: Vec<(&str, &str, Option<&SessionRuns>)> = streams
        .iter()
        .map(
            |StreamListed {
                 stream, line, runs, ..
             }| { (stream.as_str(), line.as_str(), runs.as_ref()) },
        )
        .collect();
    let none = SessionRuns::NoPart {
        reason: NO_SESSION.into(),
    };
    assert_eq!(
        lines,
        vec![
            (DEFAULT_STREAM, "default · no session", Some(&none)),
            ("work", "work · no session", Some(&none)),
        ],
        "the streams' lines"
    );
    assert!(osascript.runs_settled().is_empty(), "a window program ran");
    assert_eq!(files_under(&state), before, "the printed command's marks");
}

#[test]
fn agents_under_the_printed_command_are_not_read_and_nothing_is_run() {
    // Agents under the printed command: `madswan` and its own part each
    // answered not read, in the seam's words; and a standing agent in
    // `madswan` found so by status, nothing written where the printed
    // command keeps the commands it prints.
    for part in [Some("madswan"), None] {
        assert_eq!(
            Printed::default().agents_in(part),
            AgentsIn::Unread {
                reason: NO_NAMED_AGENTS.into()
            },
            "the agents of {part:?}"
        );
    }
    let scratch = Scratch::new("printed-agents");
    let world = World::new();
    world.host.set_stream("madswan", Some(Stream::default()));
    world.host.set_standing(
        "madswan/planner",
        Some(StandingAgent {
            source: "acme".into(),
            agent: "madswan-planner".into(),
            session: Some("madswan".into()),
            answers: None,
            answerer: false,
        }),
    );
    let engine = printed(&world, &scratch);
    let state = scratch.path("state");
    let before = files_under(&state);
    let Answer::Status { host, .. } = engine.status(None) else {
        panic!("status answered otherwise");
    };
    let found = host
        .addresses
        .iter()
        .find(|address| address.address == "madswan/planner")
        .and_then(|address| address.standing.as_ref())
        .map(|standing| standing.found.clone());
    assert_eq!(
        found,
        Some(StandingFound::Unread {
            reason: NO_NAMED_AGENTS.into()
        }),
        "the standing agent under the printed command"
    );
    assert_eq!(files_under(&state), before, "the printed command's marks");
}

/// An engine over `world`'s fakes with the printed command for its
/// terminal, the host's multiplexer and the resolver's `printed`, and the
/// store in `scratch`'s state directory, where the printed command keeps
/// its marks
/// (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened).
fn printed(world: &World, scratch: &Scratch) -> Engine {
    let printed: Arc<dyn Terminal> = Arc::new(Printed::default());
    world.resolver.with_terminal("printed", printed.clone());
    world.host.set_host_display(Some("printed"), None, None);
    Engine::new(
        world.resolver.clone(),
        printed,
        Arc::new(StateDir::at(scratch.path("state/flume"))),
        world.drives.clone(),
        world.history.clone(),
        world.host.clone(),
        world.defaults.clone(),
    )
    .with_fetcher(world.fetcher.clone())
}

/// The terminal-profiles spec's scenario "The launcher's line".
#[test]
fn the_printed_command_prints_the_launchers_line() {
    let scratch = Scratch::new("printed-launcher");
    let records = Arc::new(FakeTerminalRecords::default());
    let harness = Harness {
        scratch,
        seam: Printed::new("/opt/flume/bin/flume", records),
    };
    let place = harness.place();
    let identity = Identity {
        repository: "r1".into(),
        place: "fix--one".into(),
        stage: "code".into(),
        start: 1,
        resume: 0,
    };
    let command = AgentCommand {
        program: "amp".into(),
        kind: Some("amp".into()),
        env: std::collections::BTreeMap::from([("AMP_HOME".into(), "/scratch/amp-1".into())]),
        launcher: vec![
            "/opt/flume/bin/flume".into(),
            "ack".into(),
            "launched".into(),
            "--".into(),
        ],
        ..AgentCommand::default()
    };
    let opened = harness.seam.open(
        &place,
        &harness.folder(),
        &command,
        &identity,
        &OpenIn::Own,
        None,
    );
    let Opened::Opened {
        printed: Some(line),
        ..
    } = opened
    else {
        panic!("the printed command printed nothing: {opened:?}");
    };
    assert!(
        line.starts_with(&format!("cd {} && sh -c ", place.location)),
        "the line runs elsewhere than the place, or under no environment file: {line}"
    );
    assert!(
        line.ends_with(
            " /opt/flume/bin/flume ack leased -- /opt/flume/bin/flume ack launched -- amp"
        ),
        "the line does not run amp under its lease and through the launcher: {line}"
    );
    assert!(
        !line.contains("/scratch/amp-1"),
        "the line holds a value of the environment: {line}"
    );
}

/// The terminal-profiles spec's scenario "A line led by its hold".
#[test]
fn the_printed_command_prints_the_holds_words_first() {
    let scratch = Scratch::new("printed-hold");
    let harness = Harness {
        scratch,
        seam: Printed::default(),
    };
    let place = harness.place();
    let hold: Vec<String> = ["/usr/bin/systemd-run", "--user", "--scope", "--"]
        .map(String::from)
        .to_vec();
    let identity = |stage: &str| Identity {
        repository: "r1".into(),
        place: "fix--one".into(),
        stage: stage.into(),
        start: 1,
        resume: 0,
    };
    let printed = |opened: Opened| match opened {
        Opened::Opened {
            printed: Some(line),
            ..
        } => line,
        other => panic!("the printed command printed nothing: {other:?}"),
    };
    let agent = AgentCommand {
        program: "amp".into(),
        kind: Some("amp".into()),
        launcher: ["/opt/flume/bin/flume", "ack", "launched", "--"]
            .map(String::from)
            .to_vec(),
        hold: hold.clone(),
        ..AgentCommand::default()
    };
    let line = printed(harness.seam.open(
        &place,
        &harness.folder(),
        &agent,
        &identity("code"),
        &OpenIn::Own,
        None,
    ));
    assert!(
        line.starts_with(&format!("cd {} && ", place.location)),
        "the line runs elsewhere than the place: {line}"
    );
    assert!(
        line.ends_with(
            " /usr/bin/systemd-run --user --scope -- /opt/flume/bin/flume ack launched -- amp"
        ),
        "the line does not run the hold's words before the launcher and amp: {line}"
    );
    let run = AgentCommand {
        program: "/bin/sh".into(),
        args: vec!["/state/ran/r1/run".into()],
        hold,
        ..AgentCommand::default()
    };
    let line = printed(harness.seam.run(
        &place,
        &harness.folder(),
        &run,
        &identity("main.move#1/1"),
        &OpenIn::Own,
        None,
    ));
    assert!(
        line.ends_with(" /usr/bin/systemd-run --user --scope -- /bin/sh /state/ran/r1/run"),
        "the run's line does not run the hold's words before its program: {line}"
    );
}

#[test]
fn the_command_status_gives_carries_the_prompt() {
    let scratch = Scratch::new("printed-status");
    let world = World::new();
    let answer = printed(&world, &scratch).launch(&launch("fix", "one", Some("bump the pin")));
    let place = launched(&answer).expect("the launch");
    let agent = place.agent.expect("an agent in the launch's answer");
    let command = agent.printed.expect("no command printed");
    assert!(
        command.starts_with(&format!("cd {} && ", World::id("fix", "one").0)),
        "the command runs elsewhere than the place: {command}"
    );
    assert!(
        command.contains("bump the pin"),
        "the command carries not the prompt: {command}"
    );
    assert_eq!(agent.state, AgentState::Unknown, "the agent's state");
    assert_eq!(agent.screen, None, "the screen");
}

#[test]
fn a_session_names_nothing_in_the_printed_command() {
    // The command printed for an agent of a stream naming its session is
    // the one printed for the default stream's, and status still gives the
    // session as resolved.
    let commands: Vec<(String, Option<SessionHeld>)> = [None, Some("office")]
        .into_iter()
        .map(|session| {
            let scratch = Scratch::new("printed-session");
            let world = World::new();
            if let Some(session) = session {
                world.host.set_stream_session(DEFAULT_STREAM, Some(session));
            }
            let place = launched(&printed(&world, &scratch).launch(&launch(
                "fix",
                "one",
                Some("bump the pin"),
            )))
            .expect("the launch");
            let agent = place.agent.expect("an agent in the launch's answer");
            let printed = agent.printed.expect("no command printed");
            (
                printed.replace(&scratch.root.display().to_string(), "<scratch>"),
                agent.session,
            )
        })
        .collect();
    assert_eq!(commands[0].0, commands[1].0, "the commands printed");
    assert_eq!(
        commands[1].1,
        Some(SessionHeld {
            name: Some("office".into()),
            from: SessionFrom::Stream,
        }),
        "the agent's session"
    );
}

#[test]
fn the_printed_command_hands_a_running_agent_no_words() {
    // The printed command says it sends nothing, and its send to an agent
    // it printed a command for is refused with nothing typed and nothing
    // written.
    let scratch = Scratch::new("printed-sends");
    let harness = Harness {
        scratch,
        seam: Printed::default(),
    };
    assert!(!Printed::default().sends());
    let who = Identity {
        repository: "0123456789ab".into(),
        place: "fix--one".into(),
        stage: "code".into(),
        start: 1,
        resume: 0,
    };
    assert!(matches!(
        Printed::default().open(
            &harness.place(),
            &harness.folder(),
            &harness.command(),
            &who,
            &OpenIn::Own,
            None,
        ),
        Opened::Opened { .. }
    ));
    let state = harness.scratch.path("state");
    let before = files_under(&state);
    assert_eq!(
        Printed::default().send(&who, "notes.md"),
        Sent::Refused {
            reason: "the printed command sends nothing to a running agent; nothing was typed"
                .into()
        }
    );
    assert_eq!(files_under(&state), before, "the printed command's marks");
}

#[test]
fn a_message_under_the_printed_command_waits_with_nothing_typed() {
    // The message is recorded at the address of the place's agent. The
    // printed command types no notice of it, so it waits there, handed to
    // no one.
    let scratch = Scratch::new("printed-message");
    let world = World::new();
    let id = World::id("fix", "one");
    let code = World::identity("fix", "one", "code", 1);
    world.agent.set_started(&code, Reading::Yes);
    launched(&printed(&world, &scratch).launch(&launch("fix", "one", Some("x"))))
        .expect("the launch");
    let told = printed(&world, &scratch).message(&id, "go on");
    assert!(told.refusal().is_none(), "the message: {told:?}");
    let owing = world.owing();
    let messages: Vec<_> = owing
        .in_order()
        .filter(|delivery| delivery.key.starts_with("message/place/fix--one/"))
        .collect();
    assert_eq!(messages.len(), 1, "the message recorded: {messages:?}");
    assert!(
        messages[0].handovers.is_empty(),
        "the message was handed over: {messages:?}"
    );
    assert!(world.terminal.sent_to(&code).is_empty(), "words were typed");
}

#[test]
fn an_agents_environment_is_kept_where_the_hosts_user_alone_reads_it() {
    // A token the agent's account gives it is in no word of the printed
    // command, which names the environment's file, and that file, which
    // the host's user alone may read, holds it.
    use std::os::unix::fs::PermissionsExt;
    let token = "sk-the-accounts-own-token";
    let harness = Harness {
        scratch: Scratch::new("printed-environment"),
        seam: Printed::default(),
    };
    let mut command = harness.command();
    command
        .env
        .insert("CLAUDE_CODE_OAUTH_TOKEN".into(), token.into());
    let identity = World::identity("fix", "one", "code", 1);
    let opened = harness.seam.open(
        &harness.place(),
        &harness.folder(),
        &command,
        &identity,
        &OpenIn::Own,
        None,
    );
    let Opened::Opened {
        printed: Some(printed),
        ..
    } = opened
    else {
        panic!("not opened: {opened:?}");
    };
    assert!(
        !printed.contains(token),
        "the command holds the token: {printed}"
    );
    let env: Vec<_> = files_under(std::path::Path::new(&harness.folder()))
        .into_iter()
        .filter(|path| path.extension().is_some_and(|ext| ext == "env"))
        .collect();
    assert_eq!(env.len(), 1, "the environment's files: {env:?}");
    assert!(
        printed.contains(&env[0].display().to_string()),
        "the command names not {}: {printed}",
        env[0].display()
    );
    let mode = std::fs::metadata(&env[0])
        .expect("the environment's file")
        .permissions()
        .mode();
    assert_eq!(
        mode & 0o077,
        0,
        "{} is readable by others",
        env[0].display()
    );
    let text = std::fs::read_to_string(&env[0]).expect("the environment");
    assert!(
        text.contains(token),
        "the environment lacks the token: {text}"
    );
}

/// Writes the lease of the start under `identity` in the place's own
/// `folder`, as `flume ack leased` writes it.
fn write_lease(folder: &str, identity: &Identity, lease: &serde_json::Value) {
    let path = std::path::Path::new(folder)
        .join("printed")
        .join(format!("{}.lease", identity.to_string().replace('/', "%")));
    std::fs::create_dir_all(path.parent().expect("a folder")).expect("the lease's folder");
    std::fs::write(&path, lease.to_string()).expect("the lease");
}

/// The terminal-profiles spec's scenario "The lease's answers": a start
/// with no lease has no sender yet, one renewed is heard living, one whose
/// time passed unrenewed lapsed, its wake called once at the lapse, and one
/// ended its exit with its code.
#[test]
fn the_printed_commands_watch_reads_its_lease() {
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
    let scratch = Scratch::new("printed-lease");
    let clock = Arc::new(AtomicU64::new(1_000));
    let reading = clock.clone();
    let records = Arc::new(FakeTerminalRecords::default());
    let harness = Harness {
        scratch,
        seam: Printed::new("/opt/flume/bin/flume", records)
            .with_clock(Arc::new(move || reading.load(Ordering::SeqCst))),
    };
    let opened = |start: u32| {
        let who = Identity {
            repository: "r1".into(),
            place: "fix--one".into(),
            stage: "code".into(),
            start,
            resume: 0,
        };
        assert!(matches!(
            harness.seam.open(
                &harness.place(),
                &harness.folder(),
                &harness.command(),
                &who,
                &OpenIn::Own,
                None,
            ),
            Opened::Opened { .. }
        ));
        who
    };
    let first = opened(1);
    let woken = Arc::new(AtomicUsize::new(0));
    let counted = woken.clone();
    let watch = harness.seam.watch(
        &first,
        Arc::new(move || {
            counted.fetch_add(1, Ordering::SeqCst);
        }),
    );
    assert_eq!(watch.heard(), Heard::NotYet, "a start with no lease");
    write_lease(
        &harness.folder(),
        &first,
        &serde_json::json!({"renewed": 1_000, "until": 1_060}),
    );
    assert_eq!(watch.heard(), Heard::Nothing, "a start whose lease runs");
    clock.store(1_061, Ordering::SeqCst);
    assert_eq!(
        watch.heard(),
        Heard::Exited { exit: Exit::Lapsed },
        "a lease whose time passed unrenewed"
    );
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while woken.load(Ordering::SeqCst) == 0 && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    std::thread::sleep(std::time::Duration::from_millis(600));
    assert_eq!(woken.load(Ordering::SeqCst), 1, "the wake at the lapse");
    let second = opened(2);
    write_lease(&harness.folder(), &second, &serde_json::json!({"ended": 0}));
    assert_eq!(
        harness.seam.watch(&second, Arc::new(|| {})).heard(),
        Heard::Exited {
            exit: Exit::Code { code: 0 }
        },
        "a lease ended with code 0"
    );
    let never = Identity {
        start: 3,
        ..second.clone()
    };
    assert_eq!(
        harness.seam.watch(&never, Arc::new(|| {})).heard(),
        Heard::Exited { exit: Exit::Gone },
        "an identity never printed"
    );
}
