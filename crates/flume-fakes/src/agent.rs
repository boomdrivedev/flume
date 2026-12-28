use crate::{lock, FakeTerminal, Log};
use flume_seams::{
    no_effort, no_model, Agent, AgentCommand, Carry, Contents, FolderTrust, Guarded, Held,
    Identity, Layer, Live, LiveProcess, Memories, MemoriesWay, Missing, Mode, ModeBegan, ModeEntry,
    Named, OwnTask, Part, Parts, PerProgram, PlaceRef, PluginHeld, Posted, PromptBy, PromptHeld,
    Reading, Received, Reserved, Seconds, Secret, Settings, Spent, TrustForm, TurnRead, Unsettled,
    UsageWindow, What, Why, Windows, NO_CHANNEL, NO_OWN, READS_NO_SESSION,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

/// The agent seam: each agent's own record by identity. An agent says
/// it started once the fake terminal it opened in has opened it, unless
/// set otherwise, and receives a prompt once that terminal has sent it,
/// or opened it carried, as many times as it is set to need, and says
/// nothing of its start where it is set to have begun without its
/// settings; every other answer is set, unknowns among them. A record
/// kept in a place's folder is read there alone: a reading handed
/// another folder is unknown
/// (the-agent-seam-answers-from-the-programs-own-record-or-says-unknown).
/// It maps no mode until its map is scripted, and reads none back until
/// set to, in its word that it started or at its start's first prompt;
/// its command passes the value mapped as `--mode <value>`. It carries
/// no conversation until its carry is scripted, by each account's
/// [`FakeAgent::HOME`]; its command passes the session a start resumes as
/// `--resume <session>`, and a start's word that it started names the
/// session it resumes unless scripted otherwise. Its live answers, by
/// the session a start's word names, the processes or the words scripted
/// for that session, and none otherwise, unless set to read no running
/// session. Its agents open in the terminal it is made over, or in any
/// other it is told of. It reserves no key of its settings and takes no
/// own settings until scripted to; once it takes them, its command lists
/// them as one JSON object in a file under the place's own folder,
/// [`FakeAgent::own_file`], and names it by `--own <file>`, and every
/// command given own settings logs their keys. It takes no effort until
/// the words it takes are scripted, refusing every word in the seam's
/// default words, and names no variable read over the effort until
/// scripted to; its command passes the effort its settings give as
/// `--effort <word>`, and each effort asked of it is logged. An agent
/// scripted to end its session after a stop-short has its program killed
/// in its terminal once a test says it stopped short, so its terminal's
/// watch hears its exit. Its program reports the
/// windows a test scripts for a start, read in the folder the start's
/// record is kept in with the session its word names, the later of two
/// reports standing, each read logged `windows`, until it is scripted to
/// report none, after which its profile builds no windows. Its parts
/// follow its scripts: started, instructions, received, asking, own work,
/// last words, send-back, guard, on-quiet and windows built unless
/// a script degrades them, spent always, and the notice, the mode, carry and
/// own settings once scripted; the seam reads whether it offers
/// send-back and on-quiet, reports windows and reads its mode
/// back from them. It takes every model until scripted to take none, then
/// refusing every name in the seam's default words; its command passes
/// the model its settings give as `--model <name>`, each model asked of
/// it is logged, and its program's kind is `agent`. Scripted to start
/// through flume's launcher, it degrades started, which then answers
/// unknown; scripted to read any of received, asking, own work and last
/// words from its terminal, it degrades each, which then answers the
/// seam's lesser way, unknown or none for last words, its read logged as
/// any other. It finds each name that a start's session is to hold, unless
/// scripted to lack it, and each plugin where the host or the account
/// scripted gives its folder, and keeps what each command was given.
pub struct FakeAgent {
    terminal: Arc<FakeTerminal>,
    /// The other terminals its agents may open in, a stream's.
    others: Mutex<Vec<Arc<FakeTerminal>>>,
    state: Mutex<AgentModel>,
    pub log: Log,
}

#[derive(Default)]
struct AgentModel {
    agents: BTreeMap<String, Record>,
    no_send_back: bool,
    no_on_quiet: bool,
    no_guard: bool,
    withheld: Vec<String>,
    /// The value each of flume's four maps to, as scripted.
    modes: BTreeMap<Mode, String>,
    /// The own values the program names, each passed as written.
    own_modes: Vec<String>,
    mode_read_back: bool,
    /// The mode is named at the start's first prompt, never in the word
    /// that it started.
    mode_at_prompt: bool,
    /// The answer of carry to each account, by its [`FakeAgent::HOME`].
    carries: BTreeMap<String, Carry>,
    /// Each start whose command resumes a session ends before its word
    /// that it started.
    carried_starts_end: bool,
    /// What live answers for each session, as scripted.
    lives: BTreeMap<String, Live>,
    /// Live answers the seam's default, as a profile that reads no
    /// running session.
    live_not_read: bool,
    /// The program takes its own settings, by a file its command names.
    takes_own: bool,
    /// The keys of its settings the program reserves, each with its
    /// owner, a nested key by its path.
    reserved: Vec<Reserved>,
    /// The file its command lists its own settings in where scripted
    /// apart from its own under the place's folder.
    own_at: Option<String>,
    /// The words the program takes as its effort, as scripted.
    efforts: Vec<String>,
    /// The variable the program reads over its effort, as scripted.
    effort_variable: Option<&'static str>,
    /// The variable of an account's environment whose value is the
    /// program's configuration home, as scripted.
    home_variable: Option<&'static str>,
    /// The program gives a channel, as scripted.
    channel: bool,
    /// The profile builds no windows, as scripted.
    no_windows: bool,
    /// The profile passes no instructions, as scripted.
    no_instructions: bool,
    /// The program takes no model, as a profile that names no way to give
    /// one, as scripted.
    no_model: bool,
    /// The profile does not build started, so the core starts its program
    /// through flume's launcher, as scripted.
    launches: bool,
    /// The parts of the four the core reads from the terminal, which the
    /// profile does not build, as scripted.
    from_terminal: BTreeSet<Part>,
    /// The names of skills, sub-agents and servers that its places lack, as
    /// scripted.
    lacking: Vec<String>,
    /// The repository gives a server of the name of flume's own, as
    /// scripted.
    drops_server: bool,
    /// The folder of each plugin that its account gives, as scripted.
    account_plugins: BTreeMap<String, String>,
    /// What the profile answers of its program's own notes, as scripted.
    memories: Option<MemoriesWay>,
    /// What each agent's command was given of `memories`.
    remembers: BTreeMap<String, Option<Memories>>,
    /// Why every start is refused, as scripted.
    holds_refused: Option<String>,
    /// What each agent's command was given that its session holds.
    given: BTreeMap<String, flume_seams::Held>,
    /// The way to stop short the profile gives in place of its fixed
    /// words, as scripted.
    stop_short: Option<String>,
}

#[derive(Clone)]
struct Record {
    asking: Reading,
    own_work: Reading,
    /// Each task of its own work that runs, as scripted.
    own_tasks: Vec<OwnTask>,
    record: Option<String>,
    receives_at: Option<usize>,
    received_unknown: bool,
    refused: Vec<String>,
    folder: Option<String>,
    started: Option<Reading>,
    last_words: Option<String>,
    spent: Spent,
    turn: TurnRead,
    started_without: Option<Unsettled>,
    /// The mode the agent's word says it began in, as scripted.
    began_in: Option<String>,
    /// The session the agent's word that it started names, as scripted.
    session: Option<String>,
    /// Its session ends once it stops short, as scripted.
    ends_after_stop_short: bool,
    /// Each text its program took from a terminal other than the fake's,
    /// each counted as a sending.
    submitted: Vec<String>,
    /// The name of the channel its session last reported, as scripted; else
    /// the empty name, its first.
    channel: String,
    /// Why its channel is not reached, as scripted.
    not_reached: Option<String>,
    /// Each line posted to it, with the name of the channel that took it.
    posted: Vec<(String, String)>,
    /// Its session takes no line posted to it, as scripted.
    posts_untaken: bool,
    /// Each prompt its session holds, as scripted.
    prompts: Vec<PromptHeld>,
    /// The windows its program last reported, with when they were taken,
    /// as scripted.
    windows: Option<(Seconds, Vec<UsageWindow>)>,
    /// The conversation it runs, as the seam reads it for a start's span,
    /// as scripted; else the session its word that it started names.
    conversation: Option<String>,
}

impl Default for Record {
    fn default() -> Self {
        Record {
            asking: Reading::No,
            own_work: Reading::No,
            own_tasks: vec![],
            record: None,
            receives_at: Some(1),
            received_unknown: false,
            refused: vec![],
            folder: None,
            started: None,
            last_words: None,
            spent: Spent::No,
            turn: TurnRead::Ended,
            started_without: None,
            began_in: None,
            session: None,
            ends_after_stop_short: false,
            submitted: vec![],
            channel: String::new(),
            not_reached: None,
            posted: vec![],
            posts_untaken: false,
            prompts: vec![],
            windows: None,
            conversation: None,
        }
    }
}

impl FakeAgent {
    /// The variable of an account's environment by which the fake knows
    /// the account, as a program knows its configuration home.
    pub const HOME: &'static str = "AGENT_HOME";

    /// What [`FakeAgent::carry_to`] scripts for an environment that names
    /// no [`FakeAgent::HOME`], the login environment's under no pool, as a
    /// program reads its own configuration home there.
    pub const LOGIN: &'static str = "no home";

    pub fn new(terminal: Arc<FakeTerminal>) -> FakeAgent {
        FakeAgent {
            terminal,
            others: Mutex::default(),
            state: Mutex::default(),
            log: Log::default(),
        }
    }

    /// Its agents may open in `terminal` too, each read in the terminal
    /// that opened it.
    pub fn also_on(&self, terminal: Arc<FakeTerminal>) {
        lock(&self.others).push(terminal);
    }

    /// The terminal `agent` opened in: the one it is made over, else the
    /// first other that opened it, else the one it is made over.
    fn on(&self, agent: &Identity) -> Arc<FakeTerminal> {
        if self.terminal.opened(agent).is_some() {
            return self.terminal.clone();
        }
        lock(&self.others)
            .iter()
            .find(|terminal| terminal.opened(agent).is_some())
            .cloned()
            .unwrap_or_else(|| self.terminal.clone())
    }

    fn with(&self, agent: &Identity, change: impl FnOnce(&mut Record)) {
        let mut state = lock(&self.state);
        change(state.agents.entry(agent.to_string()).or_default());
    }

    /// No place holds the skill or the sub-agent `name`.
    pub fn lacks(&self, name: &str) {
        lock(&self.state).lacking.push(name.to_string());
    }

    /// The repository gives a server of the name of flume's own, which is
    /// dropped for it.
    pub fn drops_the_repositorys_server(&self) {
        lock(&self.state).drops_server = true;
    }

    /// The account's own list of plugins gives `name` at `folder`.
    pub fn account_gives_plugin(&self, name: &str, folder: &str) {
        lock(&self.state)
            .account_plugins
            .insert(name.to_string(), folder.to_string());
    }

    /// Every start is refused for `why` before it opens, or none is again.
    pub fn refuse_starts(&self, why: Option<&str>) {
        lock(&self.state).holds_refused = why.map(str::to_string);
    }

    /// The profile answers `way` of its program's own notes, which it
    /// switches until a test says otherwise.
    pub fn memories_are(&self, way: MemoriesWay) {
        lock(&self.state).memories = Some(way);
    }

    /// What the command of `agent` was given of `memories`.
    pub fn remembers(&self, agent: &Identity) -> Option<Memories> {
        lock(&self.state)
            .remembers
            .get(&agent.to_string())
            .copied()
            .flatten()
    }

    /// What the command of `agent` was given that its session holds.
    pub fn given(&self, agent: &Identity) -> Option<flume_seams::Held> {
        lock(&self.state).given.get(&agent.to_string()).cloned()
    }

    pub fn set_asking(&self, agent: &Identity, reading: Reading) {
        self.with(agent, |record| record.asking = reading);
    }

    pub fn set_own_work(&self, agent: &Identity, reading: Reading) {
        self.with(agent, |record| record.own_work = reading);
    }

    /// The tasks of the agent's own work its record names, as a profile
    /// that reads own work from its program's record names them.
    pub fn set_own_tasks(&self, agent: &Identity, tasks: Vec<OwnTask>) {
        self.with(agent, |record| record.own_tasks = tasks);
    }

    /// The record the agent keeps, as one a terminal resumed may differ.
    pub fn set_record(&self, agent: &Identity, record: &str) {
        let record = record.to_string();
        self.with(agent, |model| model.record = Some(record));
    }

    /// The agent's program takes `text`, handed to it by a terminal other
    /// than the fake's: a sending it may read received.
    pub fn submits(&self, agent: &Identity, text: &str) {
        let text = text.to_string();
        self.with(agent, |record| record.submitted.push(text));
    }

    /// The program gives each of its agents a channel: its profile builds
    /// the notice part.
    pub fn give_channel(&self) {
        lock(&self.state).channel = true;
    }

    /// The agent's session reports the channel `name`, in place of the one
    /// it reported before.
    pub fn report_channel(&self, agent: &Identity, name: &str) {
        self.with(agent, |record| record.channel = name.to_string());
    }

    /// The agent's channel is not reached, saying `why`; reached again
    /// where it says none.
    pub fn channel_not_reached(&self, agent: &Identity, why: Option<&str>) {
        self.with(agent, |record| record.not_reached = why.map(Into::into));
    }

    /// The agent's session holds one more prompt, `words` from `by`, sent
    /// at `at`: its key.
    pub fn holds_prompt(&self, agent: &Identity, by: PromptBy, words: &str, at: Seconds) -> String {
        let key = key_of(words);
        let prompt = PromptHeld {
            key: key.clone(),
            by,
            at: Some(at),
            words: words.to_string(),
        };
        self.with(agent, |record| record.prompts.push(prompt));
        key
    }

    /// Its session takes no line posted to it from now on, as one whose
    /// policy holds them.
    pub fn takes_no_post(&self, agent: &Identity) {
        self.with(agent, |record| record.posts_untaken = true);
    }

    /// Each line posted to its session turns up there now, also one that it
    /// did not take when it was posted.
    pub fn takes_its_posts(&self, agent: &Identity) {
        self.with(agent, |record| record.posts_untaken = false);
    }

    /// Each line posted to the agent, in order.
    pub fn posted(&self, agent: &Identity) -> Vec<String> {
        let posted = self.record(agent).posted;
        posted.into_iter().map(|(_, line)| line).collect()
    }

    /// Each line the agent's channel `name` took, in order.
    pub fn posted_at(&self, agent: &Identity, name: &str) -> Vec<String> {
        let posted = self.record(agent).posted;
        posted
            .into_iter()
            .filter(|(channel, _)| channel == name)
            .map(|(_, line)| line)
            .collect()
    }

    /// The agent receives a prompt at its `sending`th sending, or never.
    pub fn receives_at(&self, agent: &Identity, sending: Option<usize>) {
        self.with(agent, |record| record.receives_at = sending);
    }

    pub fn received_unknown(&self, agent: &Identity) {
        self.with(agent, |record| record.received_unknown = true);
    }

    /// The guard refused an act the agent tried.
    pub fn refuse_act(&self, agent: &Identity, act: &str) {
        let act = act.to_string();
        self.with(agent, |record| record.refused.push(act));
    }

    /// The agent's session ends once it stops short, as a program's does
    /// that runs nothing after its stop-short, or whose host restarted
    /// while it waited for its answer: from [`FakeAgent::stopped_short`]
    /// on, its terminal reads it stopped and its watch hears its exit.
    pub fn ends_after_stop_short(&self, agent: &Identity) {
        self.with(agent, |record| record.ends_after_stop_short = true);
    }

    /// The agent stopped short, as a test says once flume took its words:
    /// where it is scripted to end its session after, its program is
    /// killed in its terminal, which reads it stopped and sends its exit,
    /// logged `session ended <agent>`; otherwise nothing changes.
    pub fn stopped_short(&self, agent: &Identity) {
        if !self.record(agent).ends_after_stop_short {
            return;
        }
        self.log.push(format!("session ended {agent}"));
        self.on(agent).kill(agent);
    }

    /// Whether the agent says it started, in place of its word once opened.
    pub fn set_started(&self, agent: &Identity, reading: Reading) {
        self.with(agent, |record| record.started = Some(reading));
    }

    /// The agent's last words as its record holds them.
    pub fn set_last_words(&self, agent: &Identity, words: &str) {
        let words = words.to_string();
        self.with(agent, |record| record.last_words = Some(words));
    }

    /// Whether the agent's record shows its account reached a usage
    /// limit, and the reset it names: a usage limit scripted with words a
    /// test writes.
    pub fn set_spent(&self, agent: &Identity, spent: Spent) {
        self.with(agent, |record| record.spent = spent);
    }

    /// How the agent's record shows its latest turn, ended until a test
    /// says otherwise; one that a usage limit stopped is broken off.
    pub fn set_turn(&self, agent: &Identity, turn: TurnRead) {
        self.with(agent, |record| record.turn = turn);
    }

    /// The agent began without the settings its start recorded, as its
    /// own word shows, which then says it started nothing.
    pub fn set_started_without(&self, agent: &Identity, unsettled: Unsettled) {
        self.with(agent, |record| record.started_without = Some(unsettled));
    }

    /// The agent's word that it started names `mode` as the mode it began
    /// in, which is read where the fake reads the mode back and its
    /// command passed another.
    pub fn set_began_in(&self, agent: &Identity, mode: &str) {
        let mode = mode.to_string();
        self.with(agent, |record| record.began_in = Some(mode));
    }

    /// The agent's word that it started names `session`, which is
    /// compared with the session its command resumes, where it resumes
    /// one.
    pub fn set_session(&self, agent: &Identity, session: &str) {
        let session = session.to_string();
        self.with(agent, |record| record.session = Some(session));
    }

    /// The agent's program reported `windows` for its account, taken at
    /// `taken_at`, kept with its record, in the folder its start recorded;
    /// a report taken before the one kept leaves it standing. Logged
    /// `reported windows <agent> at <taken_at>`, which no read of the
    /// windows is.
    pub fn report_windows(&self, agent: &Identity, taken_at: Seconds, windows: &[UsageWindow]) {
        self.log
            .push(format!("reported windows {agent} at {taken_at}"));
        let windows = windows.to_vec();
        self.with(agent, |record| {
            if record
                .windows
                .as_ref()
                .is_none_or(|(kept, _)| *kept <= taken_at)
            {
                record.windows = Some((taken_at, windows));
            }
        });
    }

    /// The program's profile builds no windows: `reports_windows` answers
    /// not offered and `windows` unknown for every start.
    pub fn reports_no_windows(&self) {
        lock(&self.state).no_windows = true;
    }

    /// The conversation the seam reads `agent` running, for its start's
    /// span, none where `conversation` is none.
    pub fn set_conversation(&self, agent: &Identity, conversation: Option<&str>) {
        let conversation = conversation.map(str::to_string);
        self.with(agent, |record| record.conversation = conversation);
    }

    /// The program carries a stopped or lost start's conversation to the
    /// account whose [`FakeAgent::HOME`] is `home`, or to the login
    /// environment's where `home` is [`FakeAgent::LOGIN`], as `carry`
    /// says: yes with the session it resumes, or no with the words.
    pub fn carry_to(&self, home: &str, carry: Carry) {
        lock(&self.state).carries.insert(home.to_string(), carry);
    }

    /// The terminal brought `agent` back bare, as a terminal's restore
    /// does: its pane holds an agent again, waiting, whose word that it
    /// started reads no, logged `bring back bare <agent>`. The
    /// test scripts its state after, by the terminal's `set_state`.
    pub fn bring_back_bare(&self, agent: &Identity) {
        self.log.push(format!("bring back bare {agent}"));
        self.on(agent).resume(agent);
        self.set_started(agent, Reading::No);
    }

    /// Processes `processes` run the conversation `session`, logged.
    pub fn live_runs(&self, session: &str, processes: &[LiveProcess]) {
        self.log
            .push(format!("live_runs {session}: {}", pids(processes)));
        lock(&self.state)
            .lives
            .insert(session.to_string(), Live::Runs(processes.to_vec()));
    }

    /// Whether a process runs the conversation `session` cannot be read,
    /// for `what`, logged.
    pub fn live_unknown(&self, session: &str, what: &str) {
        self.log.push(format!("live_unknown {session}: {what}"));
        lock(&self.state).lives.insert(
            session.to_string(),
            Live::Unknown {
                what: what.to_string(),
            },
        );
    }

    /// No process runs the conversation `session` any longer, logged.
    pub fn live_ended(&self, session: &str) {
        self.log.push(format!("live_ended {session}"));
        lock(&self.state).lives.remove(session);
    }

    /// Live answers the seam's default, as a profile that reads no
    /// running session.
    pub fn live_not_read(&self) {
        lock(&self.state).live_not_read = true;
    }

    /// Each start whose command resumes a session finds no such
    /// conversation and ends before its word that it started, as a program
    /// does whose account cannot reach it.
    pub fn carried_starts_end(&self) {
        lock(&self.state).carried_starts_end = true;
    }

    /// The agent's record is kept in `folder`, as the agent's program
    /// records its session in the place's own folder.
    pub fn keep_record_in(&self, agent: &Identity, folder: &str) {
        let folder = folder.to_string();
        self.with(agent, |record| record.folder = Some(folder));
    }

    pub fn no_send_back(&self) {
        lock(&self.state).no_send_back = true;
    }

    pub fn no_on_quiet(&self) {
        lock(&self.state).no_on_quiet = true;
    }

    pub fn no_guard(&self) {
        lock(&self.state).no_guard = true;
    }

    /// The four parts a profile may leave the core to read from its
    /// terminal.
    pub const FROM_TERMINAL: [Part; 4] =
        [Part::Received, Part::Asking, Part::OwnWork, Part::LastWords];

    /// The program's profile builds none of `parts` among received,
    /// asking, own work and last words, so the core reads each from
    /// its terminal: its parts name none of them, and each answers the
    /// seam's lesser way where it is asked. Any other part given is left
    /// as it was.
    pub fn reads_from_its_terminal(&self, parts: &[Part]) {
        lock(&self.state).from_terminal.extend(
            parts
                .iter()
                .copied()
                .filter(|part| FakeAgent::FROM_TERMINAL.contains(part)),
        );
    }

    /// Whether the profile leaves `part` to be read from the terminal.
    fn leaves_to_terminal(&self, part: Part) -> bool {
        lock(&self.state).from_terminal.contains(&part)
    }

    /// The profile does not build started: the core runs its program
    /// through flume's launcher and reads its start from the launcher's
    /// word, and `started` answers unknown.
    pub fn start_through_the_launcher(&self) {
        lock(&self.state).launches = true;
    }

    /// The profile names no way to give its program the settings'
    /// instructions: its parts degrade instructions, so the core refuses
    /// instructions given for it.
    pub fn pass_no_instructions(&self) {
        lock(&self.state).no_instructions = true;
    }

    /// The program's setting `value` means `mode`, which the fake maps to
    /// it.
    pub fn map_mode(&self, mode: Mode, value: &str) {
        lock(&self.state).modes.insert(mode, value.to_string());
    }

    /// The program names `value` among its own modes, passed as written.
    pub fn own_mode(&self, value: &str) {
        lock(&self.state).own_modes.push(value.to_string());
    }

    /// The program's word that it started names the mode it began in.
    pub fn read_mode_back(&self) {
        lock(&self.state).mode_read_back = true;
    }

    /// The program names the mode it began in only at its start's first
    /// prompt: its word that it started names none, and where it began in
    /// another, its word names the mode once a prompt reached it, which it
    /// does not receive.
    pub fn read_mode_at_prompt(&self) {
        let mut state = lock(&self.state);
        state.mode_read_back = true;
        state.mode_at_prompt = true;
    }

    /// The program takes its own settings, by a file under the place's
    /// own folder its command lists and names by `--own <file>`.
    pub fn take_own(&self) {
        lock(&self.state).takes_own = true;
    }

    /// The program's setting `key`, a nested key by its path as
    /// `permissions.default`, is `owner`'s, so the fake reserves it.
    pub fn reserve(&self, key: &str, owner: &str) {
        lock(&self.state).reserved.push(Reserved {
            key: key.to_string(),
            owner: owner.to_string(),
        });
    }

    /// The program's own settings go to the file at `path`, wherever it
    /// lies, as a profile that lists a file outside the place's folder
    /// would.
    pub fn own_file_at(&self, path: &str) {
        lock(&self.state).own_at = Some(path.to_string());
    }

    /// The file under the place's own `folder` that a command for `agent`
    /// lists its own settings in.
    pub fn own_file(folder: &str, agent: &Identity) -> String {
        format!(
            "{folder}/agent/{}/own.json",
            agent.to_string().replace('/', "%")
        )
    }

    /// The program takes `words` as its effort, each passed as written,
    /// and refuses any other naming it and them.
    pub fn take_efforts(&self, words: &[&str]) {
        lock(&self.state).efforts = words.iter().map(|word| word.to_string()).collect();
    }

    /// The program takes no model, refusing every name in the seam's
    /// default words, as a profile that names no way to give one.
    pub fn take_no_model(&self) {
        lock(&self.state).no_model = true;
    }

    /// The profile gives `words` as its way to stop short in place of its
    /// fixed words, the same for every start, so two fake programs give
    /// two ways.
    pub fn stop_short_as(&self, words: &str) {
        lock(&self.state).stop_short = Some(words.to_string());
    }

    /// The program reads the variable `name` of its environment over the
    /// effort its command passes.
    pub fn read_effort_over(&self, name: &'static str) {
        lock(&self.state).effort_variable = Some(name);
    }

    /// The program reads its configuration home from the variable `name`
    /// of an account's environment, which status gives each account read
    /// against the login environment.
    pub fn read_home_from(&self, name: &'static str) {
        lock(&self.state).home_variable = Some(name);
    }

    /// The program keeps `names` from every process it starts.
    pub fn withhold(&self, names: &[&str]) {
        lock(&self.state).withheld = names.iter().map(|name| name.to_string()).collect();
    }

    fn record(&self, agent: &Identity) -> Record {
        lock(&self.state)
            .agents
            .get(&agent.to_string())
            .cloned()
            .unwrap_or_default()
    }

    /// How the agent began otherwise than its start, as scripted: the
    /// variables set, another session than its command resumes, and its
    /// mode where it began in another, once a prompt reached it where it
    /// names its mode only then.
    fn unsettled(&self, agent: &Identity, record: &Record) -> Option<Unsettled> {
        let at_prompt = lock(&self.state).mode_at_prompt;
        let mode = self
            .began_otherwise(agent, record)
            .filter(|_| !at_prompt || self.prompted(agent));
        let mut unsettled = match (record.started_without.clone(), mode) {
            (scripted, None) => scripted,
            (scripted, Some(mode)) => Some(Unsettled {
                mode: Some(mode),
                ..scripted.unwrap_or_default()
            }),
        };
        if self.in_another_session(agent, record) {
            unsettled.get_or_insert_with(Unsettled::default).session = true;
        }
        unsettled
    }

    /// Whether its word that it started shows it began otherwise: the
    /// variables set, another session than its command resumes, or its
    /// mode where that word names it.
    fn unsettled_at_start(&self, agent: &Identity, record: &Record) -> bool {
        let at_prompt = lock(&self.state).mode_at_prompt;
        record.started_without.is_some()
            || self.in_another_session(agent, record)
            || (!at_prompt && self.began_otherwise(agent, record).is_some())
    }

    /// The session the agent's command resumes, none where it resumes
    /// none.
    fn resumed(&self, agent: &Identity) -> Option<String> {
        let (command, _) = self.on(agent).opened(agent)?;
        command
            .args
            .iter()
            .skip_while(|arg| *arg != "--resume")
            .nth(1)
            .cloned()
    }

    /// Whether its word that it started names another session than the
    /// one its command resumes; none is compared where it resumes none.
    fn in_another_session(&self, agent: &Identity, record: &Record) -> bool {
        match (self.resumed(agent), &record.session) {
            (Some(resumed), Some(session)) => resumed != *session,
            _ => false,
        }
    }

    /// Whether the agent resumes a session where carried starts are
    /// scripted to end before their word that they started.
    fn ends_unfound(&self, agent: &Identity) -> bool {
        let end = lock(&self.state).carried_starts_end;
        end && self.resumed(agent).is_some()
    }

    /// Whether its start's first prompt was held back, its program naming
    /// another mode than its command passed only then.
    fn held_back(&self, agent: &Identity, record: &Record) -> bool {
        let at_prompt = lock(&self.state).mode_at_prompt;
        at_prompt && self.began_otherwise(agent, record).is_some()
    }

    /// Whether a prompt reached the agent: sent by the terminal, or
    /// carried by the command it was opened with.
    fn prompted(&self, agent: &Identity) -> bool {
        !self.on(agent).sent_to(agent).is_empty()
            || self
                .on(agent)
                .opened(agent)
                .is_some_and(|(command, carried)| carried && !command.prompt_args.is_empty())
    }

    /// The mode the agent began in and the one its command passed, where
    /// the fake reads the mode back and they differ; none where its
    /// command passed none, since the start then compares none.
    fn began_otherwise(&self, agent: &Identity, record: &Record) -> Option<ModeBegan> {
        if !lock(&self.state).mode_read_back {
            return None;
        }
        let began = record.began_in.clone()?;
        let (command, _) = self.on(agent).opened(agent)?;
        let asked = command
            .args
            .iter()
            .skip_while(|arg| *arg != "--mode")
            .nth(1)?
            .clone();
        (asked != began).then_some(ModeBegan {
            asked,
            began: Some(began),
        })
    }

    /// The agent's record as read in `folder`: none where it is kept in
    /// another. A start scripted to end before its word has ended by the
    /// first reading, its terminal reading it stopped.
    fn read_in(&self, operation: &str, folder: &str, agent: &Identity) -> Option<Record> {
        self.log.push(format!("{operation} {agent} in {folder}"));
        if self.ends_unfound(agent) {
            self.on(agent).kill(agent);
        }
        let record = self.record(agent);
        match &record.folder {
            Some(kept) if kept != folder => None,
            _ => Some(record),
        }
    }
}

impl Agent for FakeAgent {
    fn command(
        &self,
        folder: &str,
        settings: &Settings,
        standing: Option<&str>,
        mode: Option<&str>,
        own: &BTreeMap<String, serde_json::Value>,
        holds: &flume_seams::Held,
        resume: Option<&str>,
        env: &BTreeMap<String, String>,
        place: &PlaceRef,
        identity: &Identity,
        secret: &Secret,
        prompt: &str,
    ) -> AgentCommand {
        self.log.push(match resume {
            Some(session) => format!("command {identity} --resume {session}"),
            None => format!("command {identity}"),
        });
        {
            let mut state = lock(&self.state);
            state.given.insert(identity.to_string(), holds.clone());
            state
                .remembers
                .insert(identity.to_string(), settings.memories);
        }
        let mut args = vec![];
        if let Some(model) = settings.model.as_ref().and_then(PerProgram::one) {
            args.extend(["--model".to_string(), model.to_string()]);
        }
        if let Some(effort) = settings.effort.as_ref().and_then(PerProgram::one) {
            args.extend(["--effort".to_string(), effort.to_string()]);
        }
        if let Some(mode) = mode {
            args.extend(["--mode".to_string(), mode.to_string()]);
        }
        let mut files = BTreeMap::new();
        if !own.is_empty() {
            let keys: Vec<&str> = own.keys().map(String::as_str).collect();
            self.log
                .push(format!("own {identity}: {}", keys.join(", ")));
            let (takes, at) = {
                let state = lock(&self.state);
                (state.takes_own, state.own_at.clone())
            };
            if takes {
                let file = at.unwrap_or_else(|| Self::own_file(folder, identity));
                args.extend(["--own".to_string(), file.clone()]);
                files.insert(
                    file,
                    serde_json::to_string(own).expect("JSON values are written as JSON"),
                );
            }
        }
        if let Some(session) = resume {
            args.extend(["--resume".to_string(), session.to_string()]);
        }
        if let Some(instructions) = standing {
            args.extend(["--instructions".to_string(), instructions.to_string()]);
        }
        let mut env = env.clone();
        env.insert("AGENT_IDENTITY".into(), identity.to_string());
        env.insert("AGENT_SECRET".into(), secret.0.clone());
        env.insert("AGENT_PLACE".into(), place.location.clone());
        env.insert("AGENT_STAGE".into(), identity.stage.clone());
        AgentCommand {
            session: Default::default(),
            unwritten: None,
            program: settings.program.clone().unwrap_or_else(|| "agent".into()),
            args,
            env,
            prompt_args: vec![prompt.to_string()],
            folder_trust: Some(FolderTrust {
                forms: vec![TrustForm {
                    title: "Trust this folder?".into(),
                    choice: "Yes, I trust this folder".into(),
                    ..TrustForm::default()
                }],
                folders: vec![place.location.clone()],
                focus: ">".into(),
                next: "down".into(),
                confirm: "enter".into(),
            }),
            kind: self.kind().map(str::to_string),
            files,
            launcher: vec![],
            hold: vec![],
        }
    }

    fn memories(&self) -> MemoriesWay {
        lock(&self.state).memories.unwrap_or(MemoriesWay::Switched)
    }

    /// Each name found but those scripted as lacking, each plugin at the
    /// folder that the host gives it, else the account's, and the start
    /// refused where neither does or where a test says so.
    fn holds(
        &self,
        _place: &PlaceRef,
        _env: &BTreeMap<String, String>,
        contents: &Contents,
    ) -> Result<Held, String> {
        self.log.push("holds");
        let state = lock(&self.state);
        if let Some(why) = &state.holds_refused {
            return Err(why.clone());
        }
        let mut held = Held {
            from: contents.servers,
            tools: contents.tools.clone(),
            session_hook: contents.session_hook.clone(),
            ..Held::default()
        };
        for named in &contents.plugins {
            let folder = contents
                .folders
                .get(&named.name)
                .or_else(|| state.account_plugins.get(&named.name))
                .ok_or_else(|| flume_seams::no_plugin(&named.name))?;
            held.plugins.push(PluginHeld {
                named: named.clone(),
                folder: folder.clone(),
            });
        }
        if state.drops_server {
            held.servers.push(Named::new("own", Layer::Default));
            held.missing.push(Missing {
                what: What::Server,
                named: Named::new("own", Layer::Repository),
                why: Why::Dropped,
            });
        }
        let mut find = |what, names: &[Named]| {
            let (lacking, found): (Vec<Named>, Vec<Named>) = names
                .iter()
                .cloned()
                .partition(|named| state.lacking.contains(&named.name));
            held.missing
                .extend(lacking.into_iter().map(|named| Missing {
                    what,
                    named,
                    why: Why::NotFound {
                        looked_in: vec!["the repository".into()],
                    },
                }));
            found
        };
        let skills = find(What::Skill, &contents.skills);
        let subagents = find(What::Subagent, &contents.subagents);
        Ok(Held {
            skills,
            subagents,
            ..held
        })
    }

    fn started(&self, folder: &str, agent: &Identity) -> Reading {
        let Some(model) = self.read_in("started", folder, agent) else {
            return Reading::Unknown;
        };
        if lock(&self.state).launches {
            return Reading::Unknown;
        }
        if self.ends_unfound(agent) {
            return Reading::No;
        }
        if model.started.is_none() && self.unsettled_at_start(agent, &model) {
            return Reading::No;
        }
        model
            .started
            .unwrap_or(if self.on(agent).opened(agent).is_some() {
                Reading::Yes
            } else {
                Reading::No
            })
    }

    fn received(&self, folder: &str, agent: &Identity, text: &str) -> Received {
        let Some(model) = self.read_in("received", folder, agent) else {
            return Received::Unknown;
        };
        if self.leaves_to_terminal(Part::Received) {
            return Received::Unknown;
        }
        let Some((command, carried)) = self.on(agent).opened(agent) else {
            return Received::Unknown;
        };
        if model.received_unknown {
            return Received::Unknown;
        }
        let record = model
            .record
            .clone()
            .unwrap_or_else(|| format!("/records/{agent}"));
        if self.held_back(agent, &model) {
            return Received::NotReceived { record };
        }
        let mut sendings = self
            .on(agent)
            .sent_to(agent)
            .iter()
            .filter(|sent| *sent == text)
            .count();
        if carried && command.prompt_args.iter().any(|arg| arg == text) {
            sendings += 1;
        }
        sendings += model.submitted.iter().filter(|sent| *sent == text).count();
        if model.receives_at.is_some_and(|needed| sendings >= needed) {
            Received::Received { record }
        } else {
            Received::NotReceived { record }
        }
    }

    fn asking(&self, folder: &str, agent: &Identity) -> Reading {
        self.read_in("asking", folder, agent)
            .filter(|_| !self.leaves_to_terminal(Part::Asking))
            .map_or(Reading::Unknown, |record| record.asking)
    }

    fn own_work(&self, folder: &str, agent: &Identity) -> Reading {
        self.read_in("own_work", folder, agent)
            .filter(|_| !self.leaves_to_terminal(Part::OwnWork))
            .map_or(Reading::Unknown, |record| record.own_work)
    }

    fn own_tasks(&self, folder: &str, agent: &Identity) -> Vec<OwnTask> {
        self.read_in("own_tasks", folder, agent)
            .filter(|_| !self.leaves_to_terminal(Part::OwnWork))
            .map_or_else(Vec::new, |record| record.own_tasks)
    }

    fn last_words(&self, folder: &str, agent: &Identity) -> Option<String> {
        self.read_in("last_words", folder, agent)
            .filter(|_| !self.leaves_to_terminal(Part::LastWords))
            .and_then(|record| record.last_words)
    }

    fn spent(&self, folder: &str, agent: &Identity) -> Spent {
        self.read_in("spent", folder, agent)
            .map_or(Spent::Unknown, |record| record.spent)
    }

    fn turn(&self, folder: &str, agent: &Identity) -> TurnRead {
        match self.read_in("turn", folder, agent) {
            None => TurnRead::Unknown,
            Some(record) if matches!(record.spent, Spent::Yes { .. }) => TurnRead::BrokenOff,
            Some(record) => record.turn,
        }
    }

    /// The windows scripted for the start, with the session its word
    /// names, read in the folder its record is kept in; none yet where none
    /// is scripted, unknown in another folder or where its profile is
    /// scripted to build none.
    fn windows(&self, folder: &str, agent: &Identity) -> Windows {
        let record = self.read_in("windows", folder, agent);
        if lock(&self.state).no_windows {
            return Windows::Unknown;
        }
        match record {
            None => Windows::Unknown,
            Some(Record {
                windows: Some((taken_at, windows)),
                session,
                ..
            }) => Windows::Reported {
                taken_at,
                windows,
                session,
            },
            Some(_) => Windows::NoneYet,
        }
    }

    /// Each part its scripts give it, every other degraded.
    fn parts(&self) -> Parts {
        let state = lock(&self.state);
        let built: Vec<Part> = [
            (Part::Started, !state.launches),
            (
                Part::Received,
                !state.from_terminal.contains(&Part::Received),
            ),
            (Part::Asking, !state.from_terminal.contains(&Part::Asking)),
            (Part::OwnWork, !state.from_terminal.contains(&Part::OwnWork)),
            (
                Part::LastWords,
                !state.from_terminal.contains(&Part::LastWords),
            ),
            (Part::Spent, true),
            (Part::Windows, !state.no_windows),
            (Part::SendBack, !state.no_send_back),
            (Part::Guard, !state.no_guard),
            (Part::OnQuiet, !state.no_on_quiet),
            (Part::Notice, state.channel),
            (Part::Mode, state.mode_read_back),
            (Part::Instructions, !state.no_instructions),
            (Part::Carry, !state.carries.is_empty()),
            (
                Part::OwnSettings,
                state.takes_own || !state.reserved.is_empty(),
            ),
        ]
        .into_iter()
        .filter_map(|(part, built)| built.then_some(part))
        .collect();
        Parts::of(&built)
    }

    fn started_without(&self, folder: &str, agent: &Identity) -> Option<Unsettled> {
        self.read_in("started_without", folder, agent)
            .and_then(|record| self.unsettled(agent, &record))
    }

    /// The conversation scripted, else the session its word that it
    /// started names; logged by no line, so a settle's calls read as
    /// before.
    fn conversation(&self, folder: &str, agent: &Identity) -> Option<String> {
        let record = self.record(agent);
        if record.folder.as_deref().is_some_and(|kept| kept != folder) {
            return None;
        }
        record.conversation.or(record.session)
    }

    /// The answer scripted for the account by its [`FakeAgent::HOME`],
    /// each logged with its answer: not offered where no account's is
    /// scripted, as the seam's default; otherwise no, naming the variable,
    /// to an account none is scripted for, or for a stopped start whose
    /// record is kept in another folder.
    fn carry(&self, folder: &str, earlier: &Identity, env: &BTreeMap<String, String>) -> Carry {
        let home = env.get(Self::HOME);
        let known = self
            .record(earlier)
            .folder
            .is_none_or(|kept| kept == folder);
        let answer = {
            let state = lock(&self.state);
            if state.carries.is_empty() {
                Carry::NotOffered
            } else if !known {
                Carry::No {
                    why: "the agent that stopped is not known in this place, so its \
                          conversation is not known"
                        .into(),
                }
            } else {
                state
                    .carries
                    .get(home.map_or(Self::LOGIN, String::as_str))
                    .cloned()
                    .unwrap_or_else(|| Carry::No {
                        why: format!(
                            "the account's {} reaches no conversation of the fake agent's",
                            Self::HOME
                        ),
                    })
            }
        };
        self.log.push(format!(
            "carry {earlier} in {folder} to {}: {}",
            home.map_or(Self::LOGIN, String::as_str),
            match &answer {
                Carry::Yes { session } => format!("yes {session}"),
                Carry::No { .. } => "no".to_string(),
                Carry::NotOffered => "not offered".to_string(),
            }
        ));
        answer
    }

    /// The answer scripted for the session `start`'s word names, as
    /// scripted or as its command resumes it, each logged with its answer:
    /// none where no session is scripted live, where the start names none,
    /// or where its record is kept in another folder, so its word is not
    /// read there; the seam's default where set to read none.
    fn live(&self, folder: &str, start: &Identity, envs: &[BTreeMap<String, String>]) -> Live {
        let record = self.record(start);
        let session = record
            .session
            .clone()
            .or_else(|| self.resumed(start))
            .filter(|_| record.folder.as_ref().is_none_or(|kept| kept == folder));
        let answer = {
            let state = lock(&self.state);
            if state.live_not_read {
                Live::Unknown {
                    what: READS_NO_SESSION.to_string(),
                }
            } else {
                session
                    .as_ref()
                    .and_then(|session| state.lives.get(session))
                    .cloned()
                    .unwrap_or(Live::None)
            }
        };
        let homes: Vec<&str> = envs
            .iter()
            .map(|env| env.get(Self::HOME).map_or("no home", String::as_str))
            .collect();
        self.log.push(format!(
            "live {start} in {folder} under {}: {}",
            if homes.is_empty() {
                "no account".to_string()
            } else {
                homes.join(", ")
            },
            match &answer {
                Live::Runs(processes) => format!("runs {}", pids(processes)),
                Live::None => "none".to_string(),
                Live::Unknown { .. } => "unknown".to_string(),
            }
        ));
        answer
    }

    /// The value scripted for `entry`, or words naming it, each mapping
    /// logged.
    fn mode(&self, entry: &ModeEntry) -> Result<String, String> {
        self.log.push(format!("mode {entry}"));
        let state = lock(&self.state);
        match entry {
            ModeEntry::Flume(mode) => state
                .modes
                .get(mode)
                .cloned()
                .ok_or_else(|| format!("the fake agent has no setting that means `{mode}`")),
            ModeEntry::Own(value) if state.own_modes.contains(value) => Ok(value.clone()),
            ModeEntry::Own(value) => Err(format!(
                "`{value}` is none of the fake agent's own modes, which are {}",
                if state.own_modes.is_empty() {
                    "none".to_string()
                } else {
                    state.own_modes.join(", ")
                }
            )),
        }
    }

    /// Every name taken, or every name refused in the seam's default words
    /// once scripted to take none, each asking logged.
    fn model(&self, name: &str) -> Result<(), String> {
        self.log.push(format!("model {name}"));
        if lock(&self.state).no_model {
            Err(no_model(name))
        } else {
            Ok(())
        }
    }

    /// `agent`, by which the fake terminal names it.
    fn kind(&self) -> Option<&str> {
        Some("agent")
    }

    /// Each word scripted taken, any other refused naming it and the
    /// words taken, and every word refused in the seam's default words
    /// where none is scripted, each asking logged.
    fn effort(&self, word: &str) -> Result<(), String> {
        self.log.push(format!("effort {word}"));
        let state = lock(&self.state);
        if state.efforts.is_empty() {
            Err(no_effort(word))
        } else if state.efforts.iter().any(|taken| taken == word) {
            Ok(())
        } else {
            Err(format!(
                "`{word}` is no effort the fake agent takes, which are {}",
                state.efforts.join(", ")
            ))
        }
    }

    fn effort_variable(&self) -> Option<&'static str> {
        lock(&self.state).effort_variable
    }

    fn home_variable(&self) -> Option<&'static str> {
        lock(&self.state).home_variable
    }

    fn withheld(&self) -> Vec<String> {
        lock(&self.state).withheld.clone()
    }

    fn reserved(&self) -> Vec<Reserved> {
        lock(&self.state).reserved.clone()
    }

    /// Every entry where the fake is scripted to take own settings; a
    /// non-empty one refused in the seam's default words otherwise.
    fn own(&self, given: &BTreeMap<String, serde_json::Value>) -> Result<(), String> {
        if given.is_empty() || lock(&self.state).takes_own {
            Ok(())
        } else {
            Err(NO_OWN.into())
        }
    }

    /// Both ways to stop short, a found being work a stage before this
    /// one must do again, the same for every start, or the words scripted
    /// in their place
    /// (each-prompt-gives-its-agent-the-one-way-to-stop-short).
    fn stop_short(&self, _agent: &Identity) -> String {
        lock(&self.state).stop_short.clone().unwrap_or_else(|| {
            "to stop short needing an answer, run `flume needs \"<what you need>\"`; having found work a stage before this one must do again, run `flume needs --found \"<the work you found>\"`".into()
        })
    }

    fn stop_short_to(&self) -> String {
        "add `--to <name>` to `flume needs`".into()
    }

    fn guard(&self, folder: &str, agent: &Identity) -> Guarded {
        let record = self.read_in("guard", folder, agent);
        if lock(&self.state).no_guard {
            return Guarded::NotOffered;
        }
        Guarded::Refused {
            acts: record.map(|record| record.refused).unwrap_or_default(),
        }
    }

    fn post(&self, folder: &str, agent: &Identity, line: &str) -> Posted {
        self.log.push(format!("post {agent} {line}"));
        if !lock(&self.state).channel {
            return Posted::NotReached {
                why: NO_CHANNEL.into(),
            };
        }
        let record = self.record(agent);
        if record.folder.as_deref().is_some_and(|kept| kept != folder) {
            return Posted::NotReached {
                why: "its session reported no channel".into(),
            };
        }
        if let Some(why) = record.not_reached {
            return Posted::NotReached { why };
        }
        self.with(agent, |record| {
            let channel = record.channel.clone();
            record.posted.push((channel, line.to_string()));
        });
        Posted::Posted
    }

    fn posts(&self, folder: &str, agent: &Identity) -> bool {
        let kept = self.record(agent).folder;
        lock(&self.state).channel && kept.is_none_or(|kept| kept == folder)
    }

    fn took(&self, _folder: &str, agent: &Identity, text: &str, _since: Seconds) -> Received {
        let record = self.record(agent);
        let held = record.posted.iter().any(|(_, line)| line == text);
        let named = "the fake's channel".to_string();
        match held && !record.posts_untaken {
            true => Received::Received { record: named },
            false => Received::NotReceived { record: named },
        }
    }

    fn prompt_key(&self, text: &str) -> Option<String> {
        Some(key_of(text))
    }

    fn prompts(&self, _folder: &str, agent: &Identity) -> Option<Vec<PromptHeld>> {
        Some(self.record(agent).prompts)
    }
}

/// The key of a prompt of `words`: the same for the same words.
fn key_of(words: &str) -> String {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(words, &mut hasher);
    format!("{:016x}", std::hash::Hasher::finish(&hasher))
}

/// Each process's id, joined by commas.
fn pids(processes: &[LiveProcess]) -> String {
    processes
        .iter()
        .map(|process| process.pid.to_string())
        .collect::<Vec<_>>()
        .join(", ")
}
