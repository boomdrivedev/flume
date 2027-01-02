use crate::{lock, FakeHost, Log};
use flume_seams::{
    AgentCommand, AgentState, AgentsIn, Attached, Closed, Clues, Exit, Heard, Host, Identity,
    KeyName, NamedAgent, OpenIn, Opened, PlaceRef, ProgramProcess, Relay, RelayScreen, ScreenShown,
    Seconds, Sent, SentWatching, SessionRuns, Shown, ShownAt, Terminal, TerminalTidy, ToSession,
    TrustAnswer, Typed, View, ViewCommand, Wake, Watch, NO_PROCESS,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The terminal seam: the agents it runs by identity, each one's state
/// as set or as scheduled by the fake clock, what each shows and holds
/// typed, what was sent to each, and whether it sends and closes; it
/// settles nothing and keeps no watch over the host
/// (no-terminal-settles-a-place). A send clears what the agent holds
/// typed before it types. Each open or run starts a run of its own, and
/// an agent brought back bare is another run. It arms a watch on each
/// identity it is asked, logging each arm `watch <identity>`: armed on no
/// run, or on one brought back bare or already stopped, it hears the run
/// gone at once; otherwise it hears the run's exit once its program ends
/// by a test's kill, its close, a state set or scheduled stopped, or the
/// host forgetting every agent, calling its wake once then, unless a test
/// holds the exit back until it sends it. A test scripts a watch with no
/// sender yet, and puts a watch's sender out of reach, which every watch
/// on that identity hears lost for good, calling its wake once, until it
/// brings the sender back (an-agent-lives-until-its-machine-sends-its-exit).
/// Each open is logged with where it was asked to open, beside a pane,
/// in a session or in the terminal's own. An open not beside a pane
/// makes a tab for its place in a workspace for its repository and base,
/// in the session it names or the terminal's own; a tidy closes the
/// place's tab in every session, and each workspace once no tab of a
/// live place and no person's pane is in it
/// (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
/// What show was given is kept, and a show may be made to fail. It
/// holds recipients' sessions by name, each with a state a test sets,
/// and keeps every text sent to each in order; an agent opened under a
/// session name is that session while it is live. Attach
/// answers a terminal view with a command of its own, `fake-terminal
/// attach <session>` or `attach own`, with no environment, and the app's
/// view shown, or either as scripted, and logs each asking with its view.
/// Runs answers each part as scripted, and otherwise that it does not
/// run, its own named `own` as attach names it, logging each asking as
/// one `runs <part> <part>…` and starting nothing. It holds
/// named agents in parts, each a recipient's session under a key of its
/// own, `fake:<n>@<part>`, which its sends, its state and its notices
/// reach, two of one name in a part among them, which the core reads
/// as no one agent; agents in gives a part's in the order added, or the
/// words a test refused the part with, logging each asking as
/// `agents_in <part>` and starting nothing. It relays an open
/// agent every 250 milliseconds, while it sends: its screen what
/// `set_screen` gives followed, on a line of its own, by what the agent
/// holds typed; text added to what it holds typed with nothing cleared;
/// `enter` submitting what it holds typed, as a send's text is taken;
/// every other key typed and taken as nothing; and an agent closed or
/// killed, or never opened, read gone, while one its schedule alone
/// reads stopped still shows its screen, as a pane outlives its program.
/// It scripts a refusal of relay, the reads a relay gives before its
/// own, unread among them, and the next input refused; and logs each
/// relay as `relay <agent>`, each read as `relay read`, each text as
/// `relay text` and each keys as `relay keys <key> <key>…`, never what
/// was typed (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing).
/// It takes a command stage's run as it takes an open, logged `run` in
/// place of `open`, keeping the run's command for `ran`, reading and
/// closing it by the states a test scripts for its identity, as for an
/// agent. It starts every kind until a test scripts one refused, with
/// words, and lifts it, logging each asking as `starts <kind>` followed
/// by the environment's variables by name alone, never a value. It reads,
/// for each agent a test scripts, the process its program runs in, that
/// nothing runs it or unknown with words, and unknown with [`NO_PROCESS`]
/// for every other, logging each asking as `process <identity>`. Its
/// watched send delivers as its send does and refuses where its send
/// refuses, logging each asking as `send-watching <identity>` and no
/// `send`, and answers that it saw the turn begin unless a test scripted
/// another answer for that agent. A test scripts the next open or run with
/// no answer, and then, for that identity, what it left: what it made with
/// no program in it, its agent in a state, or nothing. Until then it reads
/// unknown, refuses its close and its sends, and has each watch's sender
/// out of reach in the open's words
/// (a-fake-is-proved-by-its-seams-suite-alone).
pub struct FakeTerminal {
    host: Arc<FakeHost>,
    state: Arc<Mutex<TerminalState>>,
    before_open: Mutex<Vec<BeforeOpen>>,
    pub log: Arc<Log>,
}

type BeforeOpen = Box<dyn FnOnce() + Send>;

/// What runs while the next send to a session is in flight, before it is
/// refused.
type DuringSend = Box<dyn FnOnce() + Send>;

struct TerminalState {
    agents: BTreeMap<String, Running>,
    comes_up: AgentState,
    /// Whether an agent opened from now on works once it was sent a text.
    works_once_sent: bool,
    sends: bool,
    /// Whether it holds what it opened at all.
    holds: bool,
    /// The next send to a session refused with these words, once what
    /// runs while it is in flight has run.
    send_refused: Option<(DuringSend, String)>,
    /// Every send to a session of these names refused with its words,
    /// nothing typed, until it is taken again.
    sends_refused_to: BTreeMap<String, String>,
    /// Each session whose sends are delivered and answered unknown, with
    /// the words.
    sends_unanswered_to: BTreeMap<String, String>,
    during_send: Option<DuringSend>,
    /// What happens while the next close of an agent runs.
    during_close: Option<DuringSend>,
    /// The answer of each send to an agent, where a test scripted one.
    send_answers: Option<Sent>,
    open_refusal: Option<String>,
    /// What the terminal answers for its session's hook.
    session_hook: Option<Result<String, String>>,
    /// The next open or run left unanswered with these words.
    open_unanswered: Option<String>,
    /// Each open or run left unanswered, by its identity, until a test
    /// says what it left.
    unanswered: BTreeMap<String, LeftOpen>,
    close_refused: BTreeSet<String>,
    sent: Vec<(String, String)>,
    session: Option<String>,
    /// Why what that session stands for cannot be kept, where it cannot.
    session_refused: Option<String>,
    opens_as: OpensAs,
    /// The tabs made, oldest first, each a place's in one session.
    tabs: Vec<Tab>,
    /// The workspaces made, each by its session and `<repository> <base>`.
    workspaces: BTreeSet<Workspace>,
    /// A person's panes, by the workspace they stand in.
    persons: BTreeMap<Workspace, String>,
    shows_fail: bool,
    shown: Vec<(String, Clues)>,
    /// Recipients' sessions by name, each with its state, a named
    /// agent's by its key among them.
    sessions: BTreeMap<String, AgentState>,
    /// The named agents added, oldest first.
    named: Vec<Named>,
    /// How many named agents were ever added, numbering their keys.
    added: u32,
    /// Each part whose agents are not read, its own named `own`, with
    /// the words it was refused with.
    agents_unread: BTreeMap<String, String>,
    /// The agent each session name an open gave names, by its identity.
    agent_sessions: BTreeMap<String, String>,
    /// Every text sent to a session by its name, in order.
    notices: Vec<(String, String)>,
    /// What every attach for a terminal view answers, and for the app's,
    /// the fake's own answer where none.
    attaches_terminal: Option<Attached>,
    attaches_app: Option<Attached>,
    /// The name it knows a session by, where it is another than the
    /// session's own.
    known_as: BTreeMap<String, String>,
    /// What runs answers for each part, its own named `own`, as
    /// scripted.
    runs: BTreeMap<String, SessionRuns>,
    /// What the terminal's configuration lacks for flume's plugin, as
    /// scripted.
    setup: Vec<String>,
    /// Every relay refused with these words, as scripted.
    relay_refused: Option<String>,
    /// The reads a relay gives before its own, in order, as scripted.
    relay_reads: VecDeque<RelayScreen>,
    /// The next input a relay is given refused with these words.
    typed_refused: Option<String>,
    /// The columns and the rows a relay gives each screen, none until a
    /// test or a relay sets them.
    relay_size: Option<(u32, u32)>,
    /// Every size a relay asks for refused with these words, as scripted.
    size_refused: Option<String>,
    /// Each kind the terminal cannot start, with its words, as scripted.
    kinds_refused: BTreeMap<String, String>,
    /// The process each agent's program runs in, by its identity, as
    /// scripted.
    processes: BTreeMap<String, ProgramProcess>,
    /// What a watched send to each agent answers once it delivered, by
    /// its identity, as scripted; the turn seen where none is.
    watched: BTreeMap<String, SentWatching>,
    /// How many runs were ever started, numbering each.
    run_count: u32,
    /// Each watch armed, by its number.
    armed: Vec<Armed>,
    /// The agents whose exits are held back, by identity, until sent.
    held_exits: BTreeSet<String>,
    /// The agents whose watches have no sender yet, by identity.
    no_sender: BTreeSet<String>,
    /// The agents whose watches' sender is out of reach, by identity.
    lost: BTreeSet<String>,
    /// The exit each run ended with, by its identity and run, where a test
    /// sent one; ended with no code read otherwise.
    exits: BTreeMap<(String, u32), Exit>,
}

/// What the fake says of a watch whose sender is out of reach.
pub const FAKE_LOST: &str = "the fake terminal's sender is out of reach";

impl TerminalState {
    /// What a send delivered to the session `name` is answered: sent, or
    /// unknown where a test scripted it no answer.
    fn delivered_to(&self, name: &str) -> ToSession {
        match self.sends_unanswered_to.get(name) {
            Some(why) => ToSession::Unknown { why: why.clone() },
            None => ToSession::Sent,
        }
    }
}

/// A watch the fake armed: on its agent's run current when it was armed,
/// none where none ran or it was brought back bare, its wake, and what it
/// heard for good once it heard its exit or lost its sender.
struct Armed {
    key: String,
    run: Option<u32>,
    wake: Wake,
    heard: Option<Heard>,
}

/// An open or a run left unanswered: the words it was, and what it was
/// asked, which comes up late as a test says.
struct LeftOpen {
    why: String,
    ran: bool,
    place: PlaceRef,
    name: String,
    folder: String,
    command: AgentCommand,
    at: OpenIn,
    session: Option<String>,
}

/// What each watch not yet done hears now, as [`hear_at`] reads one: the
/// wakes to call.
fn hear(state: &mut TerminalState, now: Seconds) -> Vec<Wake> {
    (0..state.armed.len())
        .filter_map(|at| hear_at(state, at, now))
        .collect()
}

/// What the watch numbered `at` hears now, kept for good, and its wake where
/// it heard its exit or lost its sender just now, which the caller calls with
/// no lock held. It reads that watch and its agent alone.
fn hear_at(state: &mut TerminalState, at: usize, now: Seconds) -> Option<Wake> {
    let armed = &state.armed[at];
    if armed.heard.is_some() {
        return None;
    }
    let key = &armed.key;
    let heard = if state.lost.contains(key) {
        Heard::Lost {
            why: FAKE_LOST.into(),
        }
    } else if let Some(left) = state.unanswered.get(key) {
        Heard::Lost {
            why: left.why.clone(),
        }
    } else {
        let alive = armed.run.is_some_and(|run| {
            state.agents.get(key).is_some_and(|running| {
                running.run == run
                    && (running.no_program || running.read(now) != AgentState::Stopped)
            })
        });
        if alive || state.held_exits.contains(key) {
            return None;
        }
        let exit = armed
            .run
            .and_then(|run| state.exits.get(&(key.clone(), run)).cloned())
            .unwrap_or(Exit::Ended);
        Heard::Exited { exit }
    };
    let armed = &mut state.armed[at];
    armed.heard = Some(heard);
    Some(armed.wake.clone())
}

/// One watch of the fake's, by its number.
struct FakeWatch {
    state: Arc<Mutex<TerminalState>>,
    host: Arc<FakeHost>,
    log: Arc<Log>,
    at: usize,
}

impl Watch for FakeWatch {
    /// What it heard for good; else no sender yet while its run lives
    /// with none scripted, held back while its exit is, and nothing while
    /// its run lives. It reads no other watch. Each read is logged `heard
    /// <identity>`, so a test counts the reads of one act.
    fn heard(&self) -> Heard {
        let now = self.host.now();
        let (heard, wake) = {
            let mut state = lock(&self.state);
            let wake = hear_at(&mut state, self.at, now);
            let armed = &state.armed[self.at];
            self.log.push(format!("heard {}", armed.key));
            let heard = match &armed.heard {
                Some(heard) => heard.clone(),
                None if state.no_sender.contains(&armed.key) => Heard::NotYet,
                None => Heard::Nothing,
            };
            (heard, wake)
        };
        if let Some(wake) = wake {
            wake();
        }
        heard
    }
}

/// A named agent in a part, its own named `own`, by its name and the
/// key its session is held under.
struct Named {
    part: String,
    name: String,
    key: String,
}

/// A part as the fake names it: its name, or `own` for the terminal's
/// own, as attach and runs name it.
fn part_of(session: Option<&str>) -> &str {
    session.unwrap_or("own")
}

/// What the next opens answer.
#[derive(Clone)]
enum OpensAs {
    Running,
    Held(String),
    NotComeUp(String),
}

/// The workspace label of a place's repository and base.
fn workspace(place: &PlaceRef) -> String {
    let repository = place
        .repository
        .rsplit('/')
        .find(|part| !part.is_empty())
        .unwrap_or(&place.repository);
    format!("{repository} {}", place.base)
}

/// A workspace by the session it stands in, none for the terminal's own,
/// and its label.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Workspace {
    session: Option<String>,
    label: String,
}

impl Workspace {
    fn of(place: &PlaceRef, session: Option<&str>) -> Workspace {
        Workspace {
            session: session.map(str::to_string),
            label: workspace(place),
        }
    }

    /// The workspace as the fake names it: its label, and the session it
    /// stands in where that is not the terminal's own.
    fn named(&self) -> String {
        in_session(&self.label, self.session.as_deref())
    }
}

/// `name`, and the session it stands in where that is not the
/// terminal's own.
fn in_session(name: &str, session: Option<&str>) -> String {
    match session {
        Some(session) => format!("{name} in {session}"),
        None => name.to_string(),
    }
}

/// A place's tab in one workspace.
struct Tab {
    location: String,
    name: String,
    workspace: Workspace,
}

/// The session an open made its tab in, none for the terminal's own;
/// none of either beside a pane.
fn session_of(at: &OpenIn) -> Option<Option<&str>> {
    match at {
        OpenIn::Beside { .. } => None,
        OpenIn::Session { name } => Some(Some(name)),
        OpenIn::Own => Some(None),
    }
}

/// The tab an open asked `at` makes for `place`, named `name`, in the
/// workspace of its repository and base; none beside a pane.
fn make_tab(state: &mut TerminalState, place: &PlaceRef, name: &str, at: &OpenIn) {
    let Some(in_session) = session_of(at) else {
        return;
    };
    let made = Workspace::of(place, in_session);
    state
        .tabs
        .retain(|tab| tab.location != place.location || tab.workspace != made);
    state.tabs.push(Tab {
        location: place.location.clone(),
        name: name.to_string(),
        workspace: made.clone(),
    });
    state.workspaces.insert(made);
}

/// Where an open was asked, as the log names it.
fn where_words(at: &OpenIn) -> String {
    match at {
        OpenIn::Beside { pane } => format!("beside {pane}"),
        OpenIn::Session { name } => format!("in session {name}"),
        OpenIn::Own => "in own".into(),
    }
}

struct Running {
    /// Its run's number.
    run: u32,
    /// Whether the terminal brought it back bare, after a restart, rather
    /// than an open or a run starting it.
    bare: bool,
    /// Whether it is a command stage's run, which `run` started, and no
    /// agent.
    ran: bool,
    /// Whether it is what a late open made with no program in it: it
    /// reads stopped, and stands until it is closed.
    no_program: bool,
    state: AgentState,
    schedule: Vec<(Seconds, AgentState)>,
    /// The state it reads once its state was asked once more.
    after_next: Option<AgentState>,
    /// Whether it works once it is sent its first text.
    works_once_sent: bool,
    carried: bool,
    command: AgentCommand,
    at: OpenIn,
    folder: Option<String>,
    screen: Option<String>,
    question: Option<String>,
    typed: String,
    cleared: usize,
    leaves_typed: bool,
}

impl Running {
    fn new(state: AgentState, command: AgentCommand) -> Running {
        Running {
            run: 0,
            bare: false,
            ran: false,
            no_program: false,
            state,
            schedule: vec![],
            after_next: None,
            works_once_sent: false,
            carried: false,
            command,
            at: OpenIn::Own,
            folder: None,
            screen: Some("the agent's screen".into()),
            question: None,
            typed: String::new(),
            cleared: 0,
            leaves_typed: false,
        }
    }

    /// Its state by the clock's `now`: the latest of its schedule due, or
    /// its state as set.
    fn read(&self, now: Seconds) -> AgentState {
        self.schedule
            .iter()
            .filter(|(at, _)| *at <= now)
            .max_by_key(|(at, _)| *at)
            .map(|(_, scheduled)| *scheduled)
            .unwrap_or(self.state)
    }
}

impl FakeTerminal {
    pub fn new(host: Arc<FakeHost>) -> FakeTerminal {
        FakeTerminal {
            host,
            state: Arc::new(Mutex::new(TerminalState {
                agents: BTreeMap::new(),
                comes_up: AgentState::Waiting,
                works_once_sent: false,
                sends: true,
                holds: true,
                send_refused: None,
                sends_refused_to: BTreeMap::new(),
                sends_unanswered_to: BTreeMap::new(),
                during_send: None,
                during_close: None,
                send_answers: None,
                open_refusal: None,
                session_hook: None,
                open_unanswered: None,
                unanswered: BTreeMap::new(),
                close_refused: BTreeSet::new(),
                sent: vec![],
                session: None,
                session_refused: None,
                opens_as: OpensAs::Running,
                tabs: vec![],
                workspaces: BTreeSet::new(),
                persons: BTreeMap::new(),
                shows_fail: false,
                shown: vec![],
                sessions: BTreeMap::new(),
                named: vec![],
                added: 0,
                agents_unread: BTreeMap::new(),
                agent_sessions: BTreeMap::new(),
                notices: vec![],
                attaches_terminal: None,
                attaches_app: None,
                known_as: BTreeMap::new(),
                runs: BTreeMap::new(),
                setup: vec![],
                relay_refused: None,
                relay_reads: VecDeque::new(),
                kinds_refused: BTreeMap::new(),
                processes: BTreeMap::new(),
                watched: BTreeMap::new(),
                typed_refused: None,
                relay_size: None,
                size_refused: None,
                run_count: 0,
                armed: vec![],
                held_exits: BTreeSet::new(),
                no_sender: BTreeSet::new(),
                lost: BTreeSet::new(),
                exits: BTreeMap::new(),
            })),
            before_open: Mutex::default(),
            log: Arc::default(),
        }
    }

    /// `act` runs once, at the start of the next open, as the program the
    /// terminal starts would first see its place.
    pub fn before_next_open(&self, act: impl FnOnce() + Send + 'static) {
        lock(&self.before_open).push(Box::new(act));
    }

    /// The state an agent reads in once opened, until set otherwise.
    pub fn comes_up(&self, state: AgentState) {
        lock(&self.state).comes_up = state;
    }

    /// Each agent opened from now on comes up waiting and works from the first
    /// text that it is sent, as one does that takes its prompt.
    pub fn works_once_sent(&self) {
        let mut state = lock(&self.state);
        state.comes_up = AgentState::Waiting;
        state.works_once_sent = true;
    }

    pub fn set_state(&self, agent: &Identity, state: AgentState) {
        self.changing(|terminal| {
            if let Some(running) = terminal.agents.get_mut(&agent.to_string()) {
                running.state = state;
                running.no_program = false;
                running.schedule.clear();
            }
        });
    }

    /// From the clock's `at`, the agent reads `state`.
    pub fn schedule(&self, agent: &Identity, at: Seconds, state: AgentState) {
        if let Some(running) = lock(&self.state).agents.get_mut(&agent.to_string()) {
            running.schedule.push((at, state));
        }
    }

    /// The agent reads `state` once its state was asked once more, as one
    /// that began to work just after flume read it.
    pub fn after_next_state(&self, agent: &Identity, state: AgentState) {
        if let Some(running) = lock(&self.state).agents.get_mut(&agent.to_string()) {
            running.after_next = Some(state);
        }
    }

    /// The agent's process ends with no word from it.
    pub fn kill(&self, agent: &Identity) {
        self.set_state(agent, AgentState::Stopped);
    }

    /// The host restarted: no agent the terminal ran survives.
    pub fn forget_all(&self) {
        self.changing(|terminal| terminal.agents.clear());
    }

    /// An agent the terminal brought back bare under `agent`'s identity,
    /// waiting: another run than its start's.
    pub fn resume(&self, agent: &Identity) {
        self.changing(|terminal| {
            terminal.run_count += 1;
            let mut running = Running::new(AgentState::Waiting, AgentCommand::default());
            running.run = terminal.run_count;
            running.bare = true;
            terminal.agents.insert(agent.to_string(), running);
        });
    }

    /// The agent's exit is held back: its watch hears nothing of its end,
    /// as a pane read stopped before its program's exit is sent, until
    /// [`FakeTerminal::send_exit`].
    pub fn hold_exit(&self, agent: &Identity) {
        lock(&self.state).held_exits.insert(agent.to_string());
    }

    /// The agent's program exits with `exit`: it reads stopped, and its
    /// watch hears that exit, an exit held back among them, calling its
    /// wake once.
    pub fn send_exit(&self, agent: &Identity, exit: Exit) {
        self.changing(|terminal| {
            let key = agent.to_string();
            terminal.held_exits.remove(&key);
            if let Some(running) = terminal.agents.get_mut(&key) {
                running.state = AgentState::Stopped;
                running.no_program = false;
                running.schedule.clear();
                let run = running.run;
                terminal.exits.insert((key, run), exit);
            }
        });
    }

    /// The agent's watches have no sender yet: each answers no sender
    /// while its run lives.
    pub fn no_sender(&self, agent: &Identity) {
        lock(&self.state).no_sender.insert(agent.to_string());
    }

    /// The agent's watches' sender is out of reach: each watch on it hears
    /// it lost for good, calling its wake once, and each armed while it is
    /// hears it lost at once, until [`FakeTerminal::reach`].
    pub fn lose(&self, agent: &Identity) {
        self.changing(|terminal| {
            terminal.lost.insert(agent.to_string());
        });
    }

    /// The agent's watches' sender is back: a watch armed from now on
    /// hears its agent.
    pub fn reach(&self, agent: &Identity) {
        lock(&self.state).lost.remove(&agent.to_string());
    }

    /// `change` made to the terminal's state, then what each watch hears
    /// now, each wake called once the lock is let go.
    fn changing(&self, change: impl FnOnce(&mut TerminalState)) {
        let now = self.host.now();
        let wakes = {
            let mut state = lock(&self.state);
            change(&mut state);
            hear(&mut state, now)
        };
        for wake in wakes {
            wake();
        }
    }

    /// The next send to a session runs `during`, as what happens while
    /// it is in flight, and is then refused with `reason`, nothing typed,
    /// as a terminal whose call fails before it types.
    pub fn refuse_next_send(&self, reason: &str, during: impl FnOnce() + Send + 'static) {
        lock(&self.state).send_refused = Some((Box::new(during), reason.into()));
    }

    /// Every send to the session `name` refused with `reason`, nothing
    /// typed, where a reason is given, and taken again as it would be
    /// where none is.
    pub fn refuse_sends_to(&self, name: &str, reason: Option<&str>) {
        let mut state = lock(&self.state);
        match reason {
            Some(reason) => state.sends_refused_to.insert(name.into(), reason.into()),
            None => state.sends_refused_to.remove(name),
        };
    }

    /// Every send to the session `name` answered unknown with `why`, once
    /// the text is delivered, as a terminal that typed the line and gave no
    /// answer within its bound, where words are given, and as it would be
    /// where none are.
    pub fn unanswer_sends_to(&self, name: &str, why: Option<&str>) {
        let mut state = lock(&self.state);
        match why {
            Some(why) => state.sends_unanswered_to.insert(name.into(), why.into()),
            None => state.sends_unanswered_to.remove(name),
        };
    }

    /// The next send to a session runs `during`, as what happens while it
    /// is in flight, and then goes on as it would.
    pub fn during_next_send(&self, during: impl FnOnce() + Send + 'static) {
        lock(&self.state).during_send = Some(Box::new(during));
    }

    /// `during` happens while the next close of an agent runs, before the
    /// agent ends.
    pub fn during_next_close(&self, during: impl FnOnce() + Send + 'static) {
        lock(&self.state).during_close = Some(Box::new(during));
    }

    /// Each send to an agent answers `answer`, where one is given, and as
    /// it would where none is: a refusal with nothing typed, and any other
    /// once the text is delivered, as a terminal that typed the line and
    /// gave no answer within its bound.
    pub fn answer_sends(&self, answer: Option<Sent>) {
        lock(&self.state).send_answers = answer;
    }

    /// The terminal cannot send to a running agent: it says it sends
    /// nothing, every send is refused, and every open runs a command
    /// carrying its prompt.
    pub fn cannot_send(&self) {
        lock(&self.state).sends = false;
    }

    /// The terminal holds no agent, as one that prints each command for a
    /// person to run: it says so, reads every state unknown and refuses
    /// every close, while each watch still hears its agent's exit.
    pub fn holds_nothing(&self) {
        lock(&self.state).holds = false;
    }

    /// Every open from now holds its start at a question the program
    /// asks before it starts, the agent left at it showing `screen` and
    /// read asking, as a terminal reads a program held at its question.
    pub fn hold_opens(&self, screen: &str) {
        lock(&self.state).opens_as = OpensAs::Held(screen.into());
    }

    /// Every open from now finds its program did not come up within the
    /// terminal's bound, the terminal showing `screen`.
    pub fn opens_never_come_up(&self, screen: &str) {
        lock(&self.state).opens_as = OpensAs::NotComeUp(screen.into());
    }

    /// A person opens a pane of their own in the workspace of `place`'s
    /// repository and base, in the terminal's own session.
    pub fn person_pane(&self, place: &PlaceRef, pane: &str) {
        self.person_pane_in(None, place, pane);
    }

    /// A person opens a pane of their own in the workspace of `place`'s
    /// repository and base in the session `session`, none for the
    /// terminal's own.
    pub fn person_pane_in(&self, session: Option<&str>, place: &PlaceRef, pane: &str) {
        lock(&self.state)
            .persons
            .insert(Workspace::of(place, session), pane.into());
    }

    /// The person's pane in `place`'s workspace is closed.
    pub fn close_person_pane(&self, place: &PlaceRef) {
        lock(&self.state)
            .persons
            .remove(&Workspace::of(place, None));
    }

    /// The tabs standing, by place location, oldest first, and the
    /// workspaces, each named with its session where that is not the
    /// terminal's own.
    pub fn made(&self) -> (Vec<String>, Vec<String>) {
        let state = lock(&self.state);
        (
            state.tabs.iter().map(|tab| tab.location.clone()).collect(),
            state.workspaces.iter().map(Workspace::named).collect(),
        )
    }

    /// The sessions `place`'s tabs stand in, oldest first, none for the
    /// terminal's own.
    pub fn tabs_of(&self, place: &PlaceRef) -> Vec<Option<String>> {
        lock(&self.state)
            .tabs
            .iter()
            .filter(|tab| tab.location == place.location)
            .map(|tab| tab.workspace.session.clone())
            .collect()
    }

    /// Every show fails, or none does.
    pub fn shows_fail(&self, fail: bool) {
        lock(&self.state).shows_fail = fail;
    }

    /// The clues each show was given, by place location, in order.
    pub fn shown(&self) -> Vec<(String, Clues)> {
        lock(&self.state).shown.clone()
    }

    /// A recipient's session named `name`, reading `state`, as one the
    /// terminal holds; standing already, its state is set.
    pub fn add_session(&self, name: &str, state: AgentState) {
        lock(&self.state).sessions.insert(name.into(), state);
    }

    /// The recipient's session named `name` is gone, as a session that
    /// exited or restarted under another name.
    pub fn remove_session(&self, name: &str) {
        lock(&self.state).sessions.remove(name);
    }

    /// The recipient's session named `name` reads `state`.
    pub fn set_session_state(&self, name: &str, state: AgentState) {
        if let Some(standing) = lock(&self.state).sessions.get_mut(name) {
            *standing = state;
        }
    }

    /// An agent named `name` in the part `session`, the terminal's own
    /// where none, reading `state`: a recipient's session held under a
    /// key of its own, which is answered, and listed in its part by its
    /// name. A second of one name in a part is added beside the first.
    pub fn add_agent(&self, session: Option<&str>, name: &str, state: AgentState) -> String {
        let mut held = lock(&self.state);
        held.added += 1;
        let part = part_of(session);
        let key = format!("fake:{}@{part}", held.added);
        held.sessions.insert(key.clone(), state);
        held.named.push(Named {
            part: part.into(),
            name: name.into(),
            key: key.clone(),
        });
        key
    }

    /// The named agent under `key` is gone, from its part and as a
    /// session, as an agent whose pane closed.
    pub fn remove_agent(&self, key: &str) {
        let mut held = lock(&self.state);
        held.sessions.remove(key);
        held.named.retain(|named| named.key != key);
    }

    /// The part `session`, the terminal's own where none, cannot be read
    /// from now: agents in answers not read, in `reason`.
    pub fn refuse_agents_in(&self, session: Option<&str>, reason: &str) {
        lock(&self.state)
            .agents_unread
            .insert(part_of(session).into(), reason.into());
    }

    /// Every text sent to the session named `name`, in order.
    pub fn notices(&self, name: &str) -> Vec<String> {
        lock(&self.state)
            .notices
            .iter()
            .filter(|(to, _)| to == name)
            .map(|(_, text)| text.clone())
            .collect()
    }

    /// Every text sent to any session by its name, with the name, in
    /// order.
    pub fn every_notice(&self) -> Vec<(String, String)> {
        lock(&self.state).notices.clone()
    }

    /// Every attach for `view` from now answers `answer`, a refusal
    /// among them, or the fake's own answer for the view where none.
    pub fn attaches_as(&self, view: View, answer: Option<Attached>) {
        let mut state = lock(&self.state);
        match view {
            View::Terminal => state.attaches_terminal = answer,
            View::App => state.attaches_app = answer,
        }
    }

    /// The terminal knows the session `session` by `name` from now, as one
    /// does that does not take every name.
    pub fn knows_as(&self, session: &str, name: &str) {
        lock(&self.state)
            .known_as
            .insert(session.into(), name.into());
    }

    /// Every runs of `part`, its own named `own`, from now answers
    /// `answer`.
    pub fn runs_as(&self, part: &str, answer: SessionRuns) {
        lock(&self.state).runs.insert(part.into(), answer);
    }

    /// The hook that tells the terminal its agent's state, from now, or why
    /// it cannot be given; none until a test calls it.
    pub fn hook_is(&self, hook: Result<&str, &str>) {
        lock(&self.state).session_hook = Some(match hook {
            Ok(command) => Ok(command.into()),
            Err(words) => Err(words.into()),
        });
    }

    pub fn refuse_opens(&self, reason: &str) {
        lock(&self.state).open_refusal = Some(reason.into());
    }

    /// Opens and runs are taken again, as before a [`FakeTerminal::refuse_opens`].
    pub fn allow_opens(&self) {
        lock(&self.state).open_refusal = None;
    }

    /// The next open or run answers unanswered with `why`, making nothing
    /// yet: its identity reads unknown and its watches' sender is out of
    /// reach, in those words, until a test says what it left, by
    /// [`FakeTerminal::left_no_program`], [`FakeTerminal::came_up`] or
    /// [`FakeTerminal::left_nothing`].
    pub fn leave_next_unanswered(&self, why: &str) {
        lock(&self.state).open_unanswered = Some(why.into());
    }

    /// What the unanswered open of `agent` made comes up with no program
    /// in it: it reads stopped, and its watch hears no exit until it is
    /// closed.
    pub fn left_no_program(&self, agent: &Identity) {
        self.came_up_as(agent, AgentState::Stopped, true);
    }

    /// The agent, or the run, of the unanswered open of `agent` comes up
    /// late, reading `state`.
    pub fn came_up(&self, agent: &Identity, state: AgentState) {
        self.came_up_as(agent, state, false);
    }

    /// The terminal answers that nothing of the unanswered open of
    /// `agent` runs: a watch armed from now on hears it gone.
    pub fn left_nothing(&self, agent: &Identity) {
        lock(&self.state).unanswered.remove(&agent.to_string());
    }

    fn came_up_as(&self, agent: &Identity, state: AgentState, no_program: bool) {
        let key = agent.to_string();
        let mut held = lock(&self.state);
        let Some(left) = held.unanswered.remove(&key) else {
            return;
        };
        make_tab(&mut held, &left.place, &left.name, &left.at);
        let mut running = Running::new(state, left.command);
        held.run_count += 1;
        running.run = held.run_count;
        running.ran = left.ran;
        running.no_program = no_program;
        running.at = left.at;
        running.folder = Some(left.folder);
        if let Some(session) = left.session {
            held.agent_sessions.insert(session, key.clone());
        }
        held.agents.insert(key, running);
    }

    /// The agent does not end when closed.
    pub fn refuse_close(&self, agent: &Identity) {
        lock(&self.state).close_refused.insert(agent.to_string());
    }

    pub fn allow_close(&self, agent: &Identity) {
        lock(&self.state).close_refused.remove(&agent.to_string());
    }

    /// What the terminal's configuration lacks for flume's plugin, each
    /// in its words, until set otherwise.
    pub fn set_setup(&self, setup: &[&str]) {
        lock(&self.state).setup = setup.iter().map(|words| words.to_string()).collect();
    }

    /// The session the calling command runs in, as the terminal names it.
    pub fn set_session(&self, session: Option<&str>) {
        lock(&self.state).session = session.map(str::to_string);
    }

    /// The terminal cannot keep what the calling command's session stands
    /// for, for `why`, or can again.
    pub fn refuse_session(&self, why: Option<&str>) {
        lock(&self.state).session_refused = why.map(str::to_string);
    }

    /// What the terminal shows of the agent, or that it shows nothing.
    pub fn set_screen(&self, agent: &Identity, screen: Option<&str>) {
        if let Some(running) = lock(&self.state).agents.get_mut(&agent.to_string()) {
            running.screen = screen.map(str::to_string);
        }
    }

    /// The question flume does not answer that the terminal reads on the
    /// agent's screen at each settle, whatever state it reads the agent
    /// in, or none.
    pub fn hold_at_question(&self, agent: &Identity, screen: Option<&str>) {
        if let Some(running) = lock(&self.state).agents.get_mut(&agent.to_string()) {
            running.question = screen.map(str::to_string);
        }
    }

    /// Text left typed in the agent's input, never submitted, as a
    /// sending the agent did not receive leaves it.
    pub fn leave_typed(&self, agent: &Identity, text: &str) {
        if let Some(running) = lock(&self.state).agents.get_mut(&agent.to_string()) {
            running.typed.push_str(text);
        }
    }

    /// The next send types its text and never submits it, as a prompt
    /// left typed in the pane.
    pub fn leaves_next_typed(&self, agent: &Identity) {
        if let Some(running) = lock(&self.state).agents.get_mut(&agent.to_string()) {
            running.leaves_typed = true;
        }
    }

    /// What the agent holds typed, and how many times a send cleared it.
    pub fn typed(&self, agent: &Identity) -> Option<(String, usize)> {
        lock(&self.state)
            .agents
            .get(&agent.to_string())
            .map(|running| (running.typed.clone(), running.cleared))
    }

    /// The folder the agent's start was opened with.
    pub fn folder(&self, agent: &Identity) -> Option<String> {
        lock(&self.state)
            .agents
            .get(&agent.to_string())
            .and_then(|running| running.folder.clone())
    }

    /// The texts sent to the agent, in order.
    pub fn sent_to(&self, agent: &Identity) -> Vec<String> {
        let key = agent.to_string();
        lock(&self.state)
            .sent
            .iter()
            .filter(|(to, _)| *to == key)
            .map(|(_, text)| text.clone())
            .collect()
    }

    /// The command the agent was opened with, and whether it carried its
    /// prompt.
    pub fn opened(&self, agent: &Identity) -> Option<(AgentCommand, bool)> {
        lock(&self.state)
            .agents
            .get(&agent.to_string())
            .map(|running| (running.command.clone(), running.carried))
    }

    pub fn beside(&self, agent: &Identity) -> Option<String> {
        self.opened_at(agent).and_then(|at| match at {
            OpenIn::Beside { pane } => Some(pane),
            _ => None,
        })
    }

    /// The command a run was started with, under its identity; none for an
    /// agent `open` started, and for an identity nothing ran under.
    pub fn ran(&self, run: &Identity) -> Option<AgentCommand> {
        lock(&self.state)
            .agents
            .get(&run.to_string())
            .filter(|running| running.ran)
            .map(|running| running.command.clone())
    }

    /// Where the agent was asked to open.
    pub fn opened_at(&self, agent: &Identity) -> Option<OpenIn> {
        lock(&self.state)
            .agents
            .get(&agent.to_string())
            .map(|running| running.at.clone())
    }

    /// Every relay from now is refused with `reason`, or, with none,
    /// answered.
    pub fn refuse_relay(&self, reason: Option<&str>) {
        lock(&self.state).relay_refused = reason.map(str::to_string);
    }

    /// The next reads of a relay give `screens`, in turn, before what the
    /// agent shows.
    pub fn relay_screens(&self, screens: &[&str]) {
        lock(&self.state)
            .relay_reads
            .extend(screens.iter().map(|screen| RelayScreen::shows(*screen)));
    }

    /// The next read of a relay, after those scripted before it, is
    /// unread with `reason`.
    pub fn relay_unread(&self, reason: &str) {
        lock(&self.state)
            .relay_reads
            .push_back(RelayScreen::Unread {
                reason: reason.into(),
            });
    }

    /// Every asking whether the terminal starts `kind` refused with
    /// `words` until [`FakeTerminal::start_kind`] lifts it.
    pub fn refuse_kind(&self, kind: &str, words: &str) {
        lock(&self.state)
            .kinds_refused
            .insert(kind.into(), words.into());
    }

    /// `kind` started again, its refusal lifted.
    pub fn start_kind(&self, kind: &str) {
        lock(&self.state).kinds_refused.remove(kind);
    }

    /// Each watched send to `agent` answers `watched` from now on where it
    /// would answer that it saw the turn begin: a turn not seen with words
    /// once it delivered, or a refusal with words and nothing delivered.
    pub fn watch_as(&self, agent: &Identity, watched: SentWatching) {
        lock(&self.state).watched.insert(agent.to_string(), watched);
    }

    /// `text` delivered to `agent` as a send delivers it, any text it holds
    /// typed cleared first, or refused with nothing typed.
    fn deliver(&self, agent: &Identity, text: &str) -> Sent {
        let key = agent.to_string();
        let live = self.read(&key) != AgentState::Stopped;
        let mut state = lock(&self.state);
        if !state.sends {
            return Sent::Refused {
                reason: "this terminal cannot send to a running agent".into(),
            };
        }
        if !live || state.unanswered.contains_key(&key) {
            return Sent::Refused {
                reason: format!("no agent runs under {key}"),
            };
        }
        let mut works = false;
        if let Some(running) = state.agents.get_mut(&key) {
            if !running.typed.is_empty() {
                running.typed.clear();
                running.cleared += 1;
            }
            if std::mem::take(&mut running.leaves_typed) {
                running.typed.push_str(text);
            }
            works = std::mem::take(&mut running.works_once_sent);
        }
        state.sent.push((key, text.into()));
        drop(state);
        if works {
            self.set_state(agent, AgentState::Working);
        }
        Sent::Sent
    }

    /// The terminal reads `agent`'s program as `process` from now on, as
    /// `program_process` answers it.
    pub fn process_of(&self, agent: &Identity, process: ProgramProcess) {
        lock(&self.state)
            .processes
            .insert(agent.to_string(), process);
    }

    /// The next input a relay is given is refused with `reason`, nothing
    /// typed.
    pub fn refuse_next_typed(&self, reason: &str) {
        lock(&self.state).typed_refused = Some(reason.into());
    }

    /// Every terminal has `columns` and `rows` from now on.
    pub fn sized(&self, columns: u32, rows: u32) {
        lock(&self.state).relay_size = Some((columns, rows));
    }

    /// Every size that a relay asks for is refused with `reason`, as where
    /// somebody has the terminal open at the computer, or, with none, taken.
    pub fn refuse_size(&self, reason: Option<&str>) {
        lock(&self.state).size_refused = reason.map(str::to_string);
    }

    fn read(&self, key: &str) -> AgentState {
        let now = self.host.now();
        let state = lock(&self.state);
        if state.unanswered.contains_key(key) {
            return AgentState::Unknown;
        }
        let Some(running) = state.agents.get(key) else {
            return AgentState::Stopped;
        };
        running.read(now)
    }
}

/// The fake's relay of one agent, by its identity.
struct FakeRelay<'a> {
    terminal: &'a FakeTerminal,
    key: String,
}

impl Relay for FakeRelay<'_> {
    fn every(&self) -> Duration {
        Duration::from_millis(250)
    }

    /// Gone where the agent was closed or killed, or never opened; else
    /// the next read scripted; else its screen and, on a line of its own,
    /// what it holds typed.
    fn screen(&mut self) -> RelayScreen {
        self.terminal.log.push("relay read");
        let mut state = lock(&self.terminal.state);
        let Some(running) = state
            .agents
            .get(&self.key)
            .filter(|running| running.state != AgentState::Stopped)
        else {
            return RelayScreen::Gone;
        };
        let shown = running.screen.clone().unwrap_or_default();
        let screen = match (shown.is_empty(), running.typed.is_empty()) {
            (_, true) => shown,
            (true, false) => running.typed.clone(),
            (false, false) => format!("{shown}\n{}", running.typed),
        };
        let size = state.relay_size;
        state
            .relay_reads
            .pop_front()
            .unwrap_or(RelayScreen::Shows(ScreenShown {
                columns: size.map(|(columns, _)| columns),
                rows: size.map(|(_, rows)| rows),
                ..ScreenShown::from(screen)
            }))
    }

    fn size(&mut self, columns: u32, rows: u32) -> Result<(), String> {
        self.terminal
            .log
            .push(format!("relay size {columns} by {rows}"));
        let mut state = lock(&self.terminal.state);
        if let Some(reason) = &state.size_refused {
            return Err(reason.clone());
        }
        state.relay_size = Some((columns, rows));
        Ok(())
    }

    fn typed(&mut self, input: &Typed) -> Result<(), String> {
        self.terminal.log.push(match input {
            Typed::Text(_) => "relay text".to_string(),
            Typed::Keys(keys) => format!(
                "relay keys {}",
                keys.iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
        });
        let mut state = lock(&self.terminal.state);
        if let Some(reason) = state.typed_refused.take() {
            return Err(reason);
        }
        let Some(running) = state
            .agents
            .get_mut(&self.key)
            .filter(|running| running.state != AgentState::Stopped)
        else {
            return Err(format!("no agent runs under {}", self.key));
        };
        let mut submitted = vec![];
        match input {
            Typed::Text(text) => running.typed.push_str(text),
            Typed::Keys(keys) => {
                for key in keys {
                    if key.name == KeyName::Enter && !key.ctrl && !key.alt && !key.shift {
                        submitted.push(std::mem::take(&mut running.typed));
                    }
                }
            }
        }
        let key = self.key.clone();
        state
            .sent
            .extend(submitted.into_iter().map(|text| (key.clone(), text)));
        Ok(())
    }
}

impl FakeTerminal {
    /// An agent's open, or with `ran` a command stage's run, logged by
    /// its verb: a run comes up working, as a program that runs does,
    /// and shows no question before it starts.
    #[allow(clippy::too_many_arguments)]
    fn start(
        &self,
        ran: bool,
        place: &PlaceRef,
        folder: &str,
        command: &AgentCommand,
        identity: &Identity,
        at: &OpenIn,
        session: Option<&str>,
    ) -> Opened {
        let acts: Vec<BeforeOpen> = std::mem::take(&mut *lock(&self.before_open));
        for act in acts {
            act();
        }
        let verb = if ran { "run" } else { "open" };
        self.log
            .push(format!("{verb} {identity} {}", place.location));
        self.log.push(format!("at {identity} {}", where_words(at)));
        let key = identity.to_string();
        if self.read(&key) != AgentState::Stopped {
            return Opened::Refused {
                reason: format!("an agent is live under {key}"),
            };
        }
        if let Some(name) = session {
            let holder = lock(&self.state).agent_sessions.get(name).cloned();
            if let Some(holder) = holder.filter(|holder| self.read(holder) != AgentState::Stopped) {
                return Opened::Refused {
                    reason: format!("the live agent {holder} carries the session name {name}"),
                };
            }
        }
        let mut state = lock(&self.state);
        if let Some(reason) = &state.open_refusal {
            return Opened::Refused {
                reason: reason.clone(),
            };
        }
        if let Some(why) = state.open_unanswered.take() {
            state.unanswered.insert(
                key,
                LeftOpen {
                    why: why.clone(),
                    ran,
                    place: place.clone(),
                    name: identity.place.clone(),
                    folder: folder.to_string(),
                    command: command.clone(),
                    at: at.clone(),
                    session: session.map(str::to_string),
                },
            );
            return Opened::Unanswered { why };
        }
        make_tab(&mut state, place, &identity.place, at);
        let carried = !state.sends && !ran;
        let (comes_up, answer) = match state.opens_as.clone() {
            OpensAs::Running => (
                if ran {
                    AgentState::Working
                } else {
                    state.comes_up
                },
                Opened::Opened {
                    carried,
                    printed: None,
                },
            ),
            OpensAs::Held(_) if ran => (
                AgentState::Working,
                Opened::Opened {
                    carried,
                    printed: None,
                },
            ),
            OpensAs::Held(screen) => (AgentState::Asking, Opened::Held { screen }),
            OpensAs::NotComeUp(screen) => return Opened::NotComeUp { screen },
        };
        let mut running = Running::new(comes_up, command.clone());
        state.run_count += 1;
        running.run = state.run_count;
        running.ran = ran;
        running.carried = carried;
        running.works_once_sent = state.works_once_sent && !ran;
        running.at = at.clone();
        running.folder = Some(folder.to_string());
        if let Opened::Held { screen } = &answer {
            running.screen = Some(screen.clone());
        }
        if let Some(name) = session {
            state.agent_sessions.insert(name.into(), key.clone());
        }
        state.agents.insert(key, running);
        answer
    }
}

impl Terminal for FakeTerminal {
    /// Every kind but one scripted refused, which answers its words, each
    /// asking logged `starts <kind>` with the environment's variables by
    /// name alone.
    fn starts(&self, kind: &str, env: &BTreeMap<String, String>) -> Result<(), String> {
        self.log.push(
            std::iter::once(format!("starts {kind}"))
                .chain(env.keys().cloned())
                .collect::<Vec<_>>()
                .join(" "),
        );
        match lock(&self.state).kinds_refused.get(kind) {
            Some(words) => Err(words.clone()),
            None => Ok(()),
        }
    }

    /// The hook scripted, or why it cannot be given; none otherwise.
    fn session_hook(
        &self,
        _: &str,
        _: &BTreeMap<String, String>,
    ) -> Result<Option<String>, String> {
        lock(&self.state).session_hook.clone().transpose()
    }

    /// A watch on `agent`'s run current now, logged `watch <identity>`,
    /// each read of it logged `heard <identity>`:
    /// gone at once where no run is, or the run was brought back bare or
    /// already stopped with its exit not held back; its sender lost at
    /// once while it is out of reach.
    fn watch(&self, agent: &Identity, wake: Wake) -> Box<dyn Watch> {
        self.log.push(format!("watch {agent}"));
        let key = agent.to_string();
        let now = self.host.now();
        let mut state = lock(&self.state);
        let current = state.agents.get(&key);
        let gone = match current {
            None => true,
            Some(running) => {
                running.bare
                    || (running.read(now) == AgentState::Stopped
                        && !running.no_program
                        && !state.held_exits.contains(&key))
            }
        };
        let run = current
            .filter(|running| !running.bare)
            .map(|running| running.run);
        let heard = if state.lost.contains(&key) {
            Some(Heard::Lost {
                why: FAKE_LOST.into(),
            })
        } else if let Some(left) = state.unanswered.get(&key) {
            Some(Heard::Lost {
                why: left.why.clone(),
            })
        } else if gone {
            Some(Heard::Exited { exit: Exit::Gone })
        } else {
            None
        };
        state.armed.push(Armed {
            key,
            run,
            wake,
            heard,
        });
        let at = state.armed.len() - 1;
        drop(state);
        Box::new(FakeWatch {
            state: self.state.clone(),
            host: self.host.clone(),
            log: self.log.clone(),
            at,
        })
    }

    /// As scripted, unknown with [`NO_PROCESS`] where nothing is, each
    /// asking logged `process <identity>`.
    fn program_process(&self, agent: &Identity) -> ProgramProcess {
        self.log.push(format!("process {agent}"));
        lock(&self.state)
            .processes
            .get(&agent.to_string())
            .cloned()
            .unwrap_or_else(|| ProgramProcess::Unknown {
                why: NO_PROCESS.into(),
            })
    }

    fn open(
        &self,
        place: &PlaceRef,
        folder: &str,
        command: &AgentCommand,
        identity: &Identity,
        at: &OpenIn,
        session: Option<&str>,
    ) -> Opened {
        self.start(false, place, folder, command, identity, at, session)
    }

    /// A run taken as an open is, logged `run` in place of `open` and its
    /// command kept for `ran`; refused while a run or an agent is live
    /// under its identity.
    fn run(
        &self,
        place: &PlaceRef,
        folder: &str,
        command: &AgentCommand,
        identity: &Identity,
        at: &OpenIn,
        session: Option<&str>,
    ) -> Opened {
        self.start(true, place, folder, command, identity, at, session)
    }

    fn send(&self, agent: &Identity, text: &str) -> Sent {
        self.log.push(format!("send {agent}"));
        let scripted = lock(&self.state).send_answers.clone();
        if let Some(refused @ Sent::Refused { .. }) = scripted {
            return refused;
        }
        match self.deliver(agent, text) {
            Sent::Sent => scripted.unwrap_or(Sent::Sent),
            answer => answer,
        }
    }

    /// Delivered and refused as `send` is, logged `send-watching
    /// <identity>`, answering as [`FakeTerminal::watch_as`] scripted for
    /// the agent once delivered, a refusal scripted with nothing delivered,
    /// and the turn seen where nothing was.
    fn send_watching(&self, agent: &Identity, text: &str, _within: Duration) -> SentWatching {
        self.log.push(format!("send-watching {agent}"));
        let scripted = lock(&self.state).watched.get(&agent.to_string()).cloned();
        if let Some(refused @ SentWatching::Refused { .. }) = scripted {
            return refused;
        }
        match self.deliver(agent, text) {
            Sent::Refused { reason } => SentWatching::Refused { reason },
            Sent::Unknown { why } => SentWatching::NotSeen { why },
            Sent::Sent => scripted.unwrap_or(SentWatching::Began),
        }
    }

    /// Whether it sends, as scripted: true until [`FakeTerminal::cannot_send`],
    /// asking nothing, so nothing is logged.
    fn sends(&self) -> bool {
        lock(&self.state).sends
    }

    fn state(&self, agent: &Identity) -> AgentState {
        self.log.push(format!("state {agent}"));
        if !self.holds_agents() {
            return AgentState::Unknown;
        }
        let state = self.read(&agent.to_string());
        let next = lock(&self.state)
            .agents
            .get_mut(&agent.to_string())
            .and_then(|running| running.after_next.take());
        if let Some(next) = next {
            self.set_state(agent, next);
        }
        state
    }

    /// Whether it holds its agents, as scripted: true until
    /// [`FakeTerminal::holds_nothing`], asking nothing, so nothing is
    /// logged.
    fn holds_agents(&self) -> bool {
        lock(&self.state).holds
    }

    fn send_to(&self, session: &str, text: &str) -> ToSession {
        self.log.push(format!("send_to {session}"));
        let refused = lock(&self.state).send_refused.take();
        if let Some((during, reason)) = refused {
            during();
            return ToSession::Refused { reason };
        }
        if let Some(reason) = lock(&self.state).sends_refused_to.get(session).cloned() {
            return ToSession::Refused { reason };
        }
        let during = lock(&self.state).during_send.take();
        if let Some(during) = during {
            during();
        }
        let agent = lock(&self.state).agent_sessions.get(session).cloned();
        if let Some(key) = agent.filter(|key| self.read(key) != AgentState::Stopped) {
            // A session at work is typed nothing, so two tasks never
            // interleave in one turn
            // (a-message-reaches-a-waiting-agent-or-nothing-at-all).
            if self.read(&key) == AgentState::Working {
                return ToSession::Refused {
                    reason: format!("the session {session} works; nothing was typed"),
                };
            }
            let mut state = lock(&self.state);
            if !state.sends {
                return ToSession::Refused {
                    reason: "this terminal cannot send to a running agent".into(),
                };
            }
            if let Some(running) = state.agents.get_mut(&key) {
                if !running.typed.is_empty() {
                    running.typed.clear();
                    running.cleared += 1;
                }
            }
            state.sent.push((key, text.into()));
            state.notices.push((session.into(), text.into()));
            return state.delivered_to(session);
        }
        let mut state = lock(&self.state);
        let Some(read) = state.sessions.get(session).copied() else {
            return ToSession::NotFound;
        };
        if !state.sends {
            return ToSession::Refused {
                reason: "this terminal cannot send to a session".into(),
            };
        }
        if read == AgentState::Working {
            return ToSession::Refused {
                reason: format!("the session {session} works; nothing was typed"),
            };
        }
        state.notices.push((session.into(), text.into()));
        state.delivered_to(session)
    }

    fn session_state(&self, session: &str) -> Option<AgentState> {
        self.log.push(format!("session_state {session}"));
        let agent = lock(&self.state).agent_sessions.get(session).cloned();
        if let Some(read) = agent
            .map(|key| self.read(&key))
            .filter(|read| *read != AgentState::Stopped)
        {
            return Some(read);
        }
        lock(&self.state).sessions.get(session).copied()
    }

    /// The part's named agents in the order added, each by its key and
    /// with its session's state, one whose session was removed left out;
    /// or the words the part was refused with; logged, and nothing
    /// started.
    fn agents_in(&self, session: Option<&str>) -> AgentsIn {
        let part = part_of(session);
        self.log.push(format!("agents_in {part}"));
        let state = lock(&self.state);
        if let Some(reason) = state.agents_unread.get(part) {
            return AgentsIn::Unread {
                reason: reason.clone(),
            };
        }
        AgentsIn::Read {
            agents: state
                .named
                .iter()
                .filter(|named| named.part == part)
                .filter_map(|named| {
                    state.sessions.get(&named.key).map(|read| NamedAgent {
                        name: named.name.clone(),
                        at: named.key.clone(),
                        state: *read,
                    })
                })
                .collect(),
        }
    }

    fn screen(&self, agent: &Identity) -> Option<String> {
        self.log.push(format!("screen {agent}"));
        let state = lock(&self.state);
        if !state.sends {
            return None;
        }
        state
            .agents
            .get(&agent.to_string())
            .and_then(|running| running.screen.clone())
    }

    fn answer_trust(&self, agent: &Identity) -> TrustAnswer {
        lock(&self.state)
            .agents
            .get(&agent.to_string())
            .and_then(|running| running.question.clone())
            .map_or(TrustAnswer::NotAsked, |screen| TrustAnswer::Held { screen })
    }

    fn close(&self, agent: &Identity) -> Closed {
        self.log.push(format!("close {agent}"));
        let during = lock(&self.state).during_close.take();
        if let Some(during) = during {
            during();
        }
        let key = agent.to_string();
        let mut state = lock(&self.state);
        if !state.holds || state.close_refused.contains(&key) {
            return Closed::Refused {
                reason: format!("the agent under {key} did not end"),
            };
        }
        if let Some(left) = state.unanswered.get(&key) {
            return Closed::Refused {
                reason: left.why.clone(),
            };
        }
        if let Some(running) = state.agents.get_mut(&key) {
            running.state = AgentState::Stopped;
            running.no_program = false;
            running.schedule.clear();
        }
        let wakes = hear(&mut state, self.host.now());
        drop(state);
        for wake in wakes {
            wake();
        }
        Closed::Closed
    }

    fn tidy(&self, place: &PlaceRef) -> TerminalTidy {
        self.log.push(format!("tidy {}", place.location));
        let mut state = lock(&self.state);
        let mut tidy = TerminalTidy::default();
        let label = workspace(place);
        let (gone, kept): (Vec<Tab>, Vec<Tab>) = std::mem::take(&mut state.tabs)
            .into_iter()
            .partition(|tab| tab.location == place.location);
        state.tabs = kept;
        for tab in gone {
            tidy.closed.push(format!(
                "the tab {}",
                in_session(&tab.name, tab.workspace.session.as_deref())
            ));
        }
        let bases: Vec<Workspace> = state
            .workspaces
            .iter()
            .filter(|made| made.label == label)
            .filter(|made| !state.tabs.iter().any(|tab| tab.workspace == **made))
            .cloned()
            .collect();
        for made in bases {
            let named = made.named();
            match state.persons.get(&made) {
                Some(pane) => tidy
                    .kept
                    .push(format!("the workspace {named}, held by the pane {pane}")),
                None => {
                    state.workspaces.remove(&made);
                    tidy.closed.push(format!("the workspace {named}"));
                }
            }
        }
        tidy
    }

    fn kept(&self) -> Vec<String> {
        let state = lock(&self.state);
        state
            .workspaces
            .iter()
            .filter(|made| !state.tabs.iter().any(|tab| tab.workspace == **made))
            .filter_map(|made| {
                state
                    .persons
                    .get(made)
                    .map(|pane| format!("the workspace {}, held by the pane {pane}", made.named()))
            })
            .collect()
    }

    fn show(&self, place: &PlaceRef, clues: &Clues) -> Shown {
        self.log.push(format!(
            "show {} {} · {}; {}; {}",
            place.location, clues.stage, clues.state, clues.line, clues.base
        ));
        let mut state = lock(&self.state);
        if state.shows_fail {
            return Shown::Failed {
                reason: "the terminal refused the clues".into(),
            };
        }
        state.shown.push((place.location.clone(), clues.clone()));
        Shown::Shown
    }

    /// The place's tab in the session its live agent opened in, else its
    /// newest; the agent while it runs; the workspace of its repository
    /// and base in that tab's session, or the terminal's own where it has
    /// no tab, while it stands; and each workspace of its repository and
    /// base in any session; each by the name the fake gives it, with its
    /// session where that is not the terminal's own; nothing logged,
    /// since it asks nothing.
    fn shown_at(&self, place: &PlaceRef, agent: Option<&Identity>) -> ShownAt {
        let state = lock(&self.state);
        let running = agent.and_then(|agent| state.agents.get(&agent.to_string()));
        let tabs: Vec<&Tab> = state
            .tabs
            .iter()
            .filter(|tab| tab.location == place.location)
            .collect();
        let tab = running
            .and_then(|running| session_of(&running.at))
            .and_then(|session| {
                tabs.iter()
                    .find(|tab| tab.workspace.session.as_deref() == session)
            })
            .or(tabs.last());
        let base = tab.map_or_else(|| Workspace::of(place, None), |tab| tab.workspace.clone());
        let label = workspace(place);
        ShownAt {
            place: tab.map(|tab| {
                format!(
                    "tab {}",
                    in_session(&tab.name, tab.workspace.session.as_deref())
                )
            }),
            agent: agent
                .filter(|_| running.is_some())
                .map(|agent| format!("pane {agent}")),
            base: state
                .workspaces
                .contains(&base)
                .then(|| format!("workspace {}", base.named())),
            bases: state
                .workspaces
                .iter()
                .filter(|made| made.label == label)
                .map(|made| format!("workspace {}", made.named()))
                .collect(),
        }
    }

    /// What was scripted, logged so a reading that asks none is seen to.
    fn setup(&self) -> Vec<String> {
        self.log.push("setup");
        lock(&self.state).setup.clone()
    }

    fn session(&self) -> Result<Option<String>, String> {
        self.log.push("session");
        let state = lock(&self.state);
        match &state.session_refused {
            Some(why) => Err(why.clone()),
            None => Ok(state.session.clone()),
        }
    }

    fn session_name(&self, session: &str) -> String {
        let state = lock(&self.state);
        let known = state.known_as.get(session);
        known.map_or_else(|| session.to_string(), String::clone)
    }

    fn attach(&self, session: Option<&str>, view: View) -> Attached {
        let part = session.unwrap_or("own");
        self.log.push(format!("attach {part} for {}", view.name()));
        let state = lock(&self.state);
        let scripted = match view {
            View::Terminal => &state.attaches_terminal,
            View::App => &state.attaches_app,
        };
        scripted.clone().unwrap_or_else(|| match view {
            View::Terminal => Attached::Command {
                command: ViewCommand {
                    program: "fake-terminal".into(),
                    arguments: vec!["attach".into(), part.into()],
                    environment: Default::default(),
                },
            },
            View::App => Attached::Shown,
        })
    }

    /// Each part as scripted, else not running, its own named `own` as
    /// attach names it; logged once for the call, the parts in the order
    /// asked, and nothing started.
    fn runs(&self, sessions: &[Option<&str>]) -> Vec<SessionRuns> {
        let parts: Vec<&str> = sessions
            .iter()
            .map(|session| session.unwrap_or("own"))
            .collect();
        self.log.push(format!("runs {}", parts.join(" ")));
        let state = lock(&self.state);
        parts
            .into_iter()
            .map(|part| {
                state
                    .runs
                    .get(part)
                    .cloned()
                    .unwrap_or_else(|| SessionRuns::NotRunning { name: part.into() })
            })
            .collect()
    }

    /// A relay of an open agent, logged as `relay <agent>`; refused as
    /// scripted, where the terminal cannot send, as the printed command
    /// cannot, or where no agent runs under the identity.
    fn relay(&self, agent: &Identity) -> Result<Box<dyn Relay + '_>, String> {
        self.log.push(format!("relay {agent}"));
        let key = agent.to_string();
        let live = self.read(&key) != AgentState::Stopped;
        let state = lock(&self.state);
        if let Some(reason) = &state.relay_refused {
            return Err(reason.clone());
        }
        if !state.sends {
            return Err("this terminal holds no agent a person can be shown".into());
        }
        if !live {
            return Err(format!("no agent runs under {key}"));
        }
        Ok(Box::new(FakeRelay {
            terminal: self,
            key,
        }))
    }
}
