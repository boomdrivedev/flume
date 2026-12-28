//! Each stream's agents run in its own terminal
//! (each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened):
//! a start opens in the terminal its stream's multiplexer names as the
//! host's configuration stands then, the host's where the stream names
//! none, and records it; every later call on its agent goes to the
//! terminal it recorded, the host's for a start that records none. A
//! stream whose multiplexer names a terminal profile the resolver does
//! not carry refuses its launches and its starts, naming it, and nothing
//! else. The terminals the host binds are its own and each declared
//! stream's, each once: none decides whether flume runs attended, which
//! the host's watch alone does (no-terminal-settles-a-place), the calling
//! command's session is the first that names one, and a recipient is
//! reached in the first that holds its session. A place's clues go to the
//! terminal of its live start, else its newest, else its stream's, and
//! its tidy to each terminal its starts recorded.

use crate::Engine;
use flume_seams::limits::{Address, List};
use flume_seams::*;
use std::sync::Arc;

/// A terminal the host binds, with the name of the profile a stream takes
/// it by; none for the host's own where no stream takes it.
pub(crate) struct HostTerminal {
    pub profile: Option<String>,
    pub terminal: Arc<dyn Terminal>,
}

/// The terminal that holds a recipient's session, with the session's
/// state.
pub(crate) type HeldIn = (Arc<dyn Terminal>, AgentState);

/// Some terminals, each once.
pub(crate) type Terminals = Vec<Arc<dyn Terminal>>;

/// A terminal a place's tidy runs on, with the name of the profile that
/// gives it; none for the host's own where no profile the resolver
/// carries gives it.
pub(crate) type PlaceTerminal = (Option<String>, Arc<dyn Terminal>);

/// Whether `a` and `b` are one terminal.
fn same(a: &Arc<dyn Terminal>, b: &Arc<dyn Terminal>) -> bool {
    std::ptr::addr_eq(Arc::as_ptr(a), Arc::as_ptr(b))
}

/// `terminal` among `terminals`, added where it is not.
pub(crate) fn add(terminals: &mut Terminals, terminal: Arc<dyn Terminal>) {
    if !terminals.iter().any(|other| same(other, &terminal)) {
        terminals.push(terminal);
    }
}

/// `terminal`, by the name `profile`, among `terminals`, added where it
/// is not, the first name it is added by kept.
fn put(terminals: &mut Vec<PlaceTerminal>, profile: Option<String>, terminal: Arc<dyn Terminal>) {
    if !terminals.iter().any(|(_, other)| same(other, &terminal)) {
        terminals.push((profile, terminal));
    }
}

/// All that one status asks of the terminals, gathered first, so each is
/// read once however many places and bases it shows.
#[derive(Default)]
pub(crate) struct TerminalAsks(Vec<(Arc<dyn Terminal>, StatusAsk)>);

/// Where the answer to one place's ask stands in the terminals' readings:
/// its terminal's, and its own among those the terminal shows.
pub(crate) type ShownIn = (usize, usize);

impl TerminalAsks {
    fn of(&mut self, terminal: &Arc<dyn Terminal>) -> usize {
        match self.0.iter().position(|(other, _)| same(other, terminal)) {
            Some(index) => index,
            None => {
                self.0.push((terminal.clone(), StatusAsk::default()));
                self.0.len() - 1
            }
        }
    }

    /// Asks what `terminal` keeps: which reading gives it.
    pub fn kept(&mut self, terminal: &Arc<dyn Terminal>) -> usize {
        let index = self.of(terminal);
        self.0[index].1.kept = true;
        index
    }

    /// Asks where `terminal` shows `shown`'s clues.
    pub fn shown(&mut self, terminal: &Arc<dyn Terminal>, shown: ShownFor) -> ShownIn {
        let index = self.of(terminal);
        let asked = &mut self.0[index].1.shown;
        asked.push(shown);
        (index, asked.len() - 1)
    }

    /// Each terminal's one reading.
    pub fn read(self) -> Vec<StatusReading> {
        self.0
            .iter()
            .map(|(terminal, ask)| terminal.read_for_status(ask))
            .collect()
    }
}

/// A stream's setting that names a profile, and the seam whose profiles
/// it names.
#[derive(Clone, Copy)]
pub(crate) enum Setting {
    /// Its multiplexer, a terminal profile.
    Multiplexer,
    /// Its terminal app, a window profile.
    TerminalApp,
}

impl Setting {
    fn words(self) -> (&'static str, &'static str) {
        match self {
            Setting::Multiplexer => ("multiplexer", "terminal"),
            Setting::TerminalApp => ("terminal app", "window"),
        }
    }
}

/// Why the stream `stream` cannot use its `setting`, `named`, which names
/// a profile none of `carried` is.
pub(crate) fn uncarried(
    stream: &str,
    setting: Setting,
    named: &ProfileHeld,
    carried: &[String],
) -> String {
    let (key, seam) = setting.words();
    let profile = &named.profile;
    let names = match named.from {
        NamedBy::Stream => format!("the stream {stream} names the {key} {profile}"),
        NamedBy::Host => format!("the stream {stream} takes the host's {key} {profile}"),
        NamedBy::Neither => format!("the stream {stream} takes the {key} {profile}"),
    };
    let there = match carried {
        [] => format!("no {seam} profile is carried"),
        _ => format!("the {seam} profiles there are: {}", carried.join(", ")),
    };
    format!("{names}, and no {seam} profile is named {profile}; {there}")
}

/// A start's agent on the terminal it opened in, or why no profile
/// answers for that terminal now: its state is then unknown, and every
/// call on it is refused naming the profile. It carries the engine, whose
/// host ends the start's hold at its close, by the start's secret, and
/// whose settle keeps the terminal's answer.
pub(crate) struct AgentOn<'a> {
    engine: &'a Engine,
    start: &'a StartHeld,
    identity: &'a Identity,
    terminal: Result<Arc<dyn Terminal>, String>,
}

impl AgentOn<'_> {
    pub fn send(&self, text: &str) -> Sent {
        self.engine.asked.forget(self.start);
        match &self.terminal {
            Ok(terminal) => terminal.send(self.identity, text),
            Err(reason) => Sent::Refused {
                reason: reason.clone(),
            },
        }
    }

    /// `text` sent as `send` sends it, watching the turn it began within
    /// `within`; refused where no profile answers for its terminal.
    pub fn send_watching(&self, text: &str, within: std::time::Duration) -> SentWatching {
        self.engine.asked.forget(self.start);
        match &self.terminal {
            Ok(terminal) => terminal.send_watching(self.identity, text, within),
            Err(reason) => SentWatching::Refused {
                reason: reason.clone(),
            },
        }
    }

    /// The agent's state as its terminal gives it: the one place where the
    /// core asks it. While a settle of the agent's own place runs, the
    /// terminal is asked once, and again only after an act on the agent.
    /// Each answer is what flume host last knows of the agent, but asking,
    /// which the agent's own mark has still to bear out.
    pub fn state(&self) -> AgentState {
        let Ok(terminal) = &self.terminal else {
            return AgentState::Unknown;
        };
        if let Some(state) = self.engine.asked.answer(self.start) {
            return state;
        }
        let state = terminal.state(self.identity);
        self.engine.asked.keep(self.start, state);
        if state != AgentState::Asking {
            self.engine.watches.note(self.start, state);
        }
        state
    }

    /// Whether the agent is as this settle read it, or quiet, as its
    /// terminal gives it now: read anew before an act that ends it, so an
    /// agent that began to work since is not ended. True where no settle of
    /// its place read it, since the act then follows its own reading
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced).
    pub fn still_ends(&self) -> bool {
        let Some(before) = self.engine.asked.forget(self.start) else {
            return true;
        };
        let now = self.state();
        now == before || matches!(now, AgentState::Waiting | AgentState::Stopped)
    }

    pub fn screen(&self) -> Option<String> {
        self.terminal.as_ref().ok()?.screen(self.identity)
    }

    pub fn answer_trust(&self) -> TrustAnswer {
        let answer = match &self.terminal {
            Ok(terminal) => terminal.answer_trust(self.identity),
            Err(_) => TrustAnswer::NotAsked,
        };
        if answer == TrustAnswer::Answered {
            self.engine.asked.forget(self.start);
        }
        answer
    }

    /// The agent closed in its terminal. Once the terminal answers it
    /// closed, the host is asked at once to end the start's hold, every
    /// process the agent started; a close the terminal refuses ends no
    /// hold, since the agent did not end
    /// (flume-never-ends-an-agent-that-is-not-quiet-unless-forced,
    /// every-process-of-a-stages-agent-ends-with-the-agent). What the end
    /// left is the settle's to name, which ends the hold again while the
    /// place records it not ended.
    pub fn close(&self) -> Closed {
        self.engine.asked.forget(self.start);
        let closed = match &self.terminal {
            Ok(terminal) => terminal.close(self.identity),
            Err(reason) => Closed::Refused {
                reason: reason.clone(),
            },
        };
        if closed == Closed::Closed {
            let _ = self.engine.host.end_hold(&self.start.secret);
        }
        closed
    }

    /// One watch on the agent's exit, armed by its terminal; its sender
    /// out of reach, naming why, where no profile answers for its terminal
    /// (an-agent-lives-until-its-machine-sends-its-exit).
    pub fn watch(&self, wake: Wake) -> Box<dyn Watch> {
        match &self.terminal {
            Ok(terminal) => terminal.watch(self.identity, wake),
            Err(reason) => Box::new(crate::observe::Unreached(reason.clone())),
        }
    }

    /// The process the terminal reads running the agent's program, unknown
    /// where no profile answers for its terminal.
    pub fn program_process(&self) -> ProgramProcess {
        match &self.terminal {
            Ok(terminal) => terminal.program_process(self.identity),
            Err(reason) => ProgramProcess::Unknown {
                why: reason.clone(),
            },
        }
    }
}

impl Engine {
    /// The terminal the start's agent opened in: the profile it recorded
    /// through the resolver, the host's own where it records none; or why
    /// none answers for it, a profile the resolver no longer carries.
    pub(crate) fn terminal_of(&self, start: &StartHeld) -> Result<Arc<dyn Terminal>, String> {
        let Some(held) = &start.terminal else {
            return Ok(self.terminal.clone());
        };
        self.resolver.terminal(&held.profile).ok_or_else(|| {
            format!(
                "the agent {} opened in the terminal {}, and no terminal profile is named {} now; the terminal profiles there are: {}",
                start.identity,
                held.profile,
                held.profile,
                self.resolver.terminal_profiles().join(", ")
            )
        })
    }

    /// The start's agent on the terminal it opened in.
    pub(crate) fn agent_on<'a>(&'a self, start: &'a StartHeld) -> AgentOn<'a> {
        AgentOn {
            engine: self,
            start,
            identity: &start.identity,
            terminal: self.terminal_of(start),
        }
    }

    /// What stands under the identity of `start`, a start of the place
    /// `id`, as its terminal reads it: stopped where nothing does, and
    /// unknown, which is something standing, where it cannot say. A
    /// terminal that holds no agent holds nothing once the start's
    /// observation is exited, whatever state it answers
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    pub(crate) fn stands(&self, id: &PlaceId, start: &StartHeld) -> AgentState {
        let holds_none = self
            .terminal_of(start)
            .is_ok_and(|terminal| !terminal.holds_agents());
        if holds_none && self.observe(id, start, crate::Look::Life).exited() {
            return AgentState::Stopped;
        }
        self.agent_on(start).state()
    }

    /// The terminal the stream `stream`'s agents open in as the host's
    /// configuration stands now, with where its name came from; or why
    /// none does, its multiplexer naming a profile the resolver does not
    /// carry.
    pub(crate) fn stream_terminal(
        &self,
        stream: &str,
    ) -> Result<(Arc<dyn Terminal>, ProfileHeld), String> {
        let named = self.host.display_for(stream).multiplexer;
        match self.resolver.terminal(&named.profile) {
            Some(terminal) => Ok((terminal, named)),
            None => Err(uncarried(
                stream,
                Setting::Multiplexer,
                &named,
                &self.resolver.terminal_profiles(),
            )),
        }
    }

    /// The terminals the host binds, in order: its own, then each stream
    /// it declares whose multiplexer a profile carries, by the stream's
    /// name, each once.
    pub(crate) fn host_terminals(&self) -> Vec<HostTerminal> {
        let mut bound = vec![HostTerminal {
            profile: None,
            terminal: self.terminal.clone(),
        }];
        for stream in self.host_streams().keys() {
            let Ok((terminal, named)) = self.stream_terminal(stream) else {
                continue;
            };
            match bound
                .iter_mut()
                .find(|bound| same(&bound.terminal, &terminal))
            {
                Some(bound) => {
                    bound.profile.get_or_insert(named.profile);
                }
                None => bound.push(HostTerminal {
                    profile: Some(named.profile),
                    terminal,
                }),
            }
        }
        bound
    }

    /// Why the stream `stream`, whose labels are at `fault` and whose
    /// display is `display`, refuses: its labels' fault, its multiplexer
    /// naming a terminal profile the resolver does not carry, and, for a
    /// terminal view, its terminal app naming a window profile it does
    /// not carry, each in turn; none where none holds.
    pub(crate) fn stream_refused(
        &self,
        stream: &str,
        fault: Option<&String>,
        display: &StreamDisplay,
    ) -> Option<String> {
        let mut refused: Vec<String> = fault.cloned().into_iter().collect();
        if self
            .resolver
            .terminal(&display.multiplexer.profile)
            .is_none()
        {
            refused.push(uncarried(
                stream,
                Setting::Multiplexer,
                &display.multiplexer,
                &self.resolver.terminal_profiles(),
            ));
        }
        refused.extend(self.view_refused(stream, display));
        (!refused.is_empty()).then(|| refused.join("; "))
    }

    /// Why the stream `stream`, whose display is `display`, opens no view
    /// where its multiplexer can: for a terminal view, its terminal app
    /// naming a window profile the resolver does not carry; none
    /// otherwise. It refuses the stream's open alone, never its stages.
    pub(crate) fn view_refused(&self, stream: &str, display: &StreamDisplay) -> Option<String> {
        (display.view.view == View::Terminal
            && self
                .resolver
                .window(&display.terminal_app.profile)
                .is_none())
        .then(|| {
            uncarried(
                stream,
                Setting::TerminalApp,
                &display.terminal_app,
                &self.resolver.window_profiles(),
            )
        })
    }

    /// The terminals `bound`, those the host binds, as status gives them,
    /// each with what it keeps as `kept` read it: the host's own named by
    /// the profile the resolver gives it by where no stream takes it, each
    /// with its watch none, since no terminal keeps one or settles
    /// (no-terminal-settles-a-place).
    pub(crate) fn terminals_status(
        &self,
        bound: Vec<HostTerminal>,
        kept: Vec<Vec<String>>,
    ) -> Vec<crate::TerminalStatus> {
        bound
            .into_iter()
            .zip(kept)
            .map(|(bound, kept)| crate::TerminalStatus {
                profile: bound.profile.or_else(|| self.profile_of(&bound.terminal)),
                kept,
                watch: HostWatch::None,
            })
            .collect()
    }

    /// The name of the first profile the resolver gives `terminal` by;
    /// none where it gives it by none.
    fn profile_of(&self, terminal: &Arc<dyn Terminal>) -> Option<String> {
        self.resolver.terminal_profiles().into_iter().find(|name| {
            self.resolver
                .terminal(name)
                .is_some_and(|other| same(&other, terminal))
        })
    }

    /// The calling command's session, as the first terminal the host
    /// binds that names one names it. Or why what it stands for could not
    /// be kept.
    pub fn caller_session(&self) -> Result<Option<String>, String> {
        for bound in self.host_terminals() {
            if let Some(session) = bound.terminal.session()? {
                return Ok(Some(session));
            }
        }
        Ok(None)
    }

    /// `named`, a session as a person types it or a setting gives it, by
    /// the one address that flume keeps, compares and delivers to, as the
    /// first terminal that knows its form gives it; `named` itself where
    /// none does. Or why what the address stands for could not be kept.
    pub fn addressed(&self, named: &str) -> Result<String, String> {
        for profile in self.resolver.terminal_profiles() {
            let Some(terminal) = self.resolver.terminal(&profile) else {
                continue;
            };
            if let Some(address) = terminal.address(named)? {
                return Ok(address);
            }
        }
        Ok(named.to_string())
    }

    /// Why no event could hold what the stream `name`, declared as `stream`, is
    /// named by, the host's pool among it where it gives none of its own.
    pub(crate) fn stream_unfit(&self, name: &str, stream: &Stream) -> Option<String> {
        let pool = self.host.pool_for(name).map(|pool| pool.name);
        crate::room::unfit_of(name, stream, pool.as_deref())
    }

    /// The recipients `named`, as a launch's caller gives them, each by its
    /// address and once. Or why an event could not hold one, or them all.
    pub(crate) fn recipients_named(&self, named: &[String]) -> Result<Vec<String>, String> {
        const FIELD: &str = "--recipient";
        let mut addresses: Vec<String> = vec![];
        for recipient in named {
            let address = Address::asked(FIELD, &self.addressed(recipient)?)?.to_string();
            // One session may be named by its address and by its socket.
            if !addresses.contains(&address) {
                addresses.push(address);
            }
        }
        List::whole(FIELD, addresses).map(List::into_vec)
    }

    /// The recipient that the command's environment names, by its address;
    /// none where it names none. Or why an event could not hold it.
    pub(crate) fn recipient_set(&self) -> Result<Option<String>, String> {
        let Some(named) = self.host.recipient() else {
            return Ok(None);
        };
        let address = Address::asked("$FLUME_RECIPIENT", &self.addressed(&named)?)?;
        Ok(Some(address.to_string()))
    }

    /// The terminal that holds the recipient's session named `recipient`,
    /// the first the host binds that holds it, with the session's state;
    /// none where none holds it.
    pub(crate) fn recipient_terminal(&self, recipient: &str) -> Option<HeldIn> {
        self.host_terminals().into_iter().find_map(|bound| {
            bound
                .terminal
                .session_state(recipient)
                .map(|state| (bound.terminal, state))
        })
    }

    /// The terminal a place's clues go to: its live start's, else its
    /// newest start's, else its stream's as the host's configuration
    /// stands; or why none answers for it.
    pub(crate) fn place_terminal(&self, held: &HeldState) -> Result<Arc<dyn Terminal>, String> {
        let starts = || held.stages.iter().filter_map(|stage| stage.start.as_ref());
        match starts()
            .find(|start| !start.exited())
            .or_else(|| starts().max_by_key(|start| start.started_at))
        {
            Some(start) => self.terminal_of(start),
            None => self
                .stream_terminal(&held.place.stream.name)
                .map(|(terminal, _)| terminal),
        }
    }

    /// The terminals a place's tidy asks, each once: each a start of the
    /// place's opened its agent in, each its stages' starts record, the
    /// host's for a start that records none, and its stream's as the
    /// host's configuration stands where it has no start; and why each
    /// the tidy cannot reach does not answer; each by the name of the
    /// profile it was recorded or named by, the host's own by the one the
    /// resolver gives it by
    /// (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
    pub(crate) fn tidy_terminals(&self, held: &HeldState) -> (Vec<PlaceTerminal>, Vec<String>) {
        let mut terminals = vec![];
        let mut unreached = vec![];
        for opened in &held.terminals {
            match self.resolver.terminal(&opened.profile) {
                Some(terminal) => put(&mut terminals, Some(opened.profile.clone()), terminal),
                None => unreached.push(format!(
                    "the place {} opened an agent in the terminal {}, and no terminal profile is named {} now",
                    held.place.id, opened.profile, opened.profile
                )),
            }
        }
        let mut started = false;
        for start in held.stages.iter().filter_map(|stage| stage.start.as_ref()) {
            started = true;
            match self.terminal_of(start) {
                Ok(terminal) => {
                    let profile = match &start.terminal {
                        Some(recorded) => Some(recorded.profile.clone()),
                        None => self.profile_of(&terminal),
                    };
                    put(&mut terminals, profile, terminal)
                }
                Err(reason) => unreached.push(reason),
            }
        }
        if !started {
            match self.stream_terminal(&held.place.stream.name) {
                Ok((terminal, named)) => put(&mut terminals, Some(named.profile), terminal),
                Err(reason) => unreached.push(reason),
            }
        }
        (terminals, unreached)
    }
}
