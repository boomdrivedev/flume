//! The terminal seam's answers, what its configuration lacks for flume's
//! plugin, and an agent's state.

use crate::Seconds;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What an agent is doing, as its terminal reads it: its agent state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentState {
    Working,
    Waiting,
    Asking,
    Stopped,
    Unknown,
}

/// open: an agent running in the place under its identity; a start held
/// at a question its program asks before it starts, or a program that
/// did not come up within the terminal's bound, each with what the
/// terminal shows; unanswered, where the terminal gave a call of it no
/// answer in time, so what it made may stand or still come up; or a
/// refusal, from which nothing can come. `carried` says the command it ran
/// carried the prompt, as a terminal that cannot send runs it. `printed`
/// is the command a person runs in the place, when the terminal prints
/// it rather than runs it, which status gives with the agent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Opened {
    Opened {
        carried: bool,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        printed: Option<String>,
    },
    /// Held at a question the program asks before it starts, which
    /// flume does not answer: the start waits on a person while the
    /// terminal reads it asking.
    Held {
        screen: String,
    },
    /// The program did not come up within the terminal's bound.
    NotComeUp {
        screen: String,
    },
    /// The terminal gave a call of the open no answer within its bound,
    /// `why` naming the call and the bound: never a refusal, since what
    /// it was asked may be done late. `state`, `close` and `watch` under
    /// the identity answer from then on for what the open left
    /// (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound).
    Unanswered {
        why: String,
    },
    Refused {
        reason: String,
    },
}

/// answer_trust: what came of the question a start's program shows before
/// its agent says it started
/// (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TrustAnswer {
    /// The terminal shows no question.
    NotAsked,
    /// The question whether the agent may work in the place was answered
    /// yes and is gone.
    Answered,
    /// The terminal shows a question flume does not answer, `screen` why
    /// and what it shows: nothing was typed, and a person answers it.
    Held { screen: String },
}

/// Where the terminal opens an agent: a split beside the pane the
/// settings name; in the terminal's part of the name given, a session
/// under a terminal that keeps sessions; or in the terminal's own
/// (an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place).
/// It names no terminal (code-outside-a-profile-names-no-tool).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "in", rename_all = "snake_case")]
pub enum OpenIn {
    /// A split beside the pane the settings name.
    Beside { pane: String },
    /// The terminal's part of this name.
    Session { name: String },
    /// The terminal's own.
    Own,
}

/// Where the session an agent opens in came from: the launch's
/// settings, its stream's word for its kind's stage, its stream's word
/// for its kind, its stream's `session`, its stream's name, or, for the
/// host's default stream naming none, the terminal's own. For a role's
/// address a standing agent holds, the session it is found in comes from
/// the entry's own `session`, `role`, or else from its stream as a
/// start's does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SessionFrom {
    Launch,
    StreamStage,
    StreamKind,
    Stream,
    StreamName,
    Own,
    Role,
}

/// The session an agent opens in, by its name, none for the terminal's
/// own, and where it came from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionHeld {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub from: SessionFrom,
}

/// send: the text delivered as input, or a refusal; never left typed.
/// Unknown where the terminal gave no answer within its bound once the
/// text was handed to it, so that it may have taken it, in the
/// terminal's words: a sending whose outcome is unknown, never a failed
/// one (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sent {
    Sent,
    Refused { reason: String },
    Unknown { why: String },
}

/// send to a recipient's session by its name: the text delivered as
/// input, no session found by that name, or a refusal; never left
/// typed. Unknown, as a [`Sent`] is, where the terminal gave no answer
/// within its bound once the text was handed to it, so that it may stand
/// in the session, in the terminal's words
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToSession {
    Sent,
    NotFound,
    Refused { reason: String },
    Unknown { why: String },
}

/// close: the agent's end, or a refusal because it did not end.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Closed {
    Closed,
    Refused { reason: String },
}

/// The host's watch as status gives it: a caller settling every place on
/// a bound it states, or none. No terminal settles, so a terminal's
/// answer in status gives its watch none (no-terminal-settles-a-place);
/// the watch a terminal arms on one agent's exit is a [`Watch`], which
/// wakes flume host and settles nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostWatch {
    Bound { seconds: Seconds },
    None,
}

/// tidy: what the terminal made to hold a gone place's agents, and the
/// places of its repository on its base, closed; and each thing kept,
/// named with what the terminal did not make that holds it
/// (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TerminalTidy {
    pub closed: Vec<String>,
    pub kept: Vec<String>,
}

/// The count of the places of a repository on one base, by what they
/// do: running, asking, waiting on their caller, and stalled.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaseCount {
    pub running: u32,
    pub asking: u32,
    pub waiting_on_caller: u32,
    pub stalled: u32,
}

impl std::fmt::Display for BaseCount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} running · {} asking · {} waiting on caller · {} stalled",
            self.running, self.asking, self.waiting_on_caller, self.stalled
        )
    }
}

/// The clues show gives a terminal for a place: its current stage, that
/// stage's state as a word, the agent the stage runs if one is live, the
/// count of the places on its base, and the short form of the place's
/// line, `code 1/2 · run 1 · tasks 2/5 · working`, which a terminal shows
/// beside the agent.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Clues {
    pub stage: String,
    pub state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<crate::Identity>,
    pub base: BaseCount,
    #[serde(default)]
    pub line: String,
}

/// show: the clues shown, the terminal showing none, or a failure, which
/// fails nothing.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Shown {
    Shown,
    ShowsNone,
    Failed { reason: String },
}

/// Where the terminal shows a place's clues, each named in the
/// terminal's own words: what holds the place's agents, the pane of its
/// live agent, and what holds the places of its repository on its base;
/// none when it holds none; and each thing that holds the places of its
/// repository on its base, one for each of the terminal's sessions that
/// has one, none when it holds none.
/// Status gives them. The settle alone shows the clues, and a plugin of
/// the terminal's copies none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShownAt {
    #[serde(default)]
    pub place: Option<String>,
    #[serde(default)]
    pub agent: Option<String>,
    #[serde(default)]
    pub base: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bases: Vec<String>,
}

/// A place whose clues' showing one status asks for, with its live agent
/// where it has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownFor {
    pub place: crate::PlaceRef,
    pub agent: Option<crate::Identity>,
}

/// All that one status asks of one terminal: what it keeps, where that is
/// asked, and where it shows the clues of each place in `shown`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatusAsk {
    pub kept: bool,
    pub shown: Vec<ShownFor>,
}

/// A terminal's answer to a [`StatusAsk`]: what `kept` gives, none where
/// it was not asked, and what `shown_at` gives for each place asked, in
/// the order asked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StatusReading {
    pub kept: Vec<String>,
    pub shown: Vec<ShownAt>,
}

/// The command a person runs to see a part of the terminal: its program
/// by its full path, its arguments, and the variables it needs of its
/// environment with their values, which the window passes on and no
/// answer gives.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewCommand {
    pub program: String,
    pub arguments: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub environment: BTreeMap<String, String>,
}

/// attach: for a window, the command that shows the part, the part
/// started first when it did not run; for the terminal's own app, the
/// app told to show it; or a refusal when the terminal holds no part a
/// person can be shown or offers no such view.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Attached {
    Command { command: ViewCommand },
    Shown,
    Refused { reason: String },
}

/// runs, for each part asked: whether it runs now, with the name the
/// terminal knows it by; or that the terminal holds no part, or could
/// not read it, in its words.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionRuns {
    Runs { name: String },
    NotRunning { name: String },
    NoPart { reason: String },
    Unread { reason: String },
}

/// An agent a part of the terminal holds that carries a name: that name,
/// the session name `send_to` and `session_state` reach it by, and its
/// state as the terminal reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedAgent {
    pub name: String,
    pub at: String,
    pub state: AgentState,
}

/// agents in a part: each agent the part holds that carries a name, none
/// for a part that does not run; or why the part could not be read, in
/// the terminal's words, a terminal that holds no agent a name finds
/// among them. The terminal decides nothing of names: two of one name
/// are both given, and the core counts them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentsIn {
    Read { agents: Vec<NamedAgent> },
    Unread { reason: String },
}

/// What the seam's default `agents_in` answers: the terminal holds no
/// agent a name finds.
pub const NO_NAMED_AGENTS: &str = "the terminal holds no agent a name finds";

/// What the seam's default `relay` answers: the terminal offers no
/// relay.
pub const NO_RELAY: &str = "the terminal offers no relay";

/// What the seam's default `run` answers: the terminal runs no
/// command.
pub const NO_RUN: &str = "the terminal runs no command";

/// send, watching the turn: the text delivered as `send` delivers it,
/// with the terminal's word that it saw the turn the sending began, the
/// agent working or asking, within the bound it was given; that it saw
/// none, in its words; or a refusal, with nothing left typed
/// (flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SentWatching {
    Began,
    NotSeen { why: String },
    Refused { reason: String },
}

/// What the seam's default `send_watching` answers: the terminal reads no
/// turn a sending began.
pub const NO_TURN: &str = "the terminal reads no turn a sending began";

/// program process: the process the terminal reads running an agent's
/// program, by its id; that nothing runs it, where the agent's part holds
/// no such process or is gone; or unknown, in the terminal's words
/// (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProgramProcess {
    Runs { pid: u32 },
    Nothing,
    Unknown { why: String },
}

/// What the seam's default `program_process` answers: the terminal reads
/// no process.
pub const NO_PROCESS: &str = "the terminal reads no process";

/// What a start's watch heard: nothing, its agent living; no sender yet,
/// as a printed start before its first renewal; the agent's exit, with
/// how; or its sender out of reach, with why
/// (an-agent-lives-until-its-machine-sends-its-exit).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "heard", rename_all = "snake_case")]
pub enum Heard {
    Nothing,
    NotYet,
    Exited { exit: crate::Exit },
    Lost { why: String },
}

/// What a watch calls once it hears its agent's exit or loses its
/// sender: a call made for the one start that it watches, which hands
/// flume host that start's [`AgentEnd`]
/// (an-agent-lives-until-its-machine-sends-its-exit).
pub type Wake = std::sync::Arc<dyn Fn() + Send + Sync>;

/// An agent's end as the watch on it hears it, or the loss of that
/// watch's sender: the start whose agent it is and the place that the
/// start is of, so that it goes to the queue of that place alone
/// (flume-host-decides-each-places-events-in-turn).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentEnd {
    pub place: crate::PlaceId,
    pub start: crate::Identity,
}

/// What flume host gives the watches on its agents: it takes each end that
/// one of them hears.
pub type Ends = std::sync::Arc<dyn Fn(AgentEnd) + Send + Sync>;

/// One watch on one agent's exit, armed by its terminal's profile: it
/// hears the exit when it happens, by what the terminal's own machine
/// sends, and calls its wake once then, or once its sender is lost; it
/// wakes flume host and settles nothing, and keeps no watch over the
/// host (an-agent-lives-until-its-machine-sends-its-exit,
/// no-terminal-settles-a-place). Dropping it ends whatever thread or child
/// it holds.
pub trait Watch: Send + Sync {
    /// What it heard, read now, which asks the agent nothing.
    fn heard(&self) -> Heard;
}

/// What the seam's default `watch` answers: the terminal keeps no watch.
pub const NO_WATCH: &str = "the terminal keeps no watch";

/// The seam's default watch, its sender always out of reach, whose wake
/// is never called.
struct NoWatch;

impl Watch for NoWatch {
    fn heard(&self) -> Heard {
        Heard::Lost {
            why: NO_WATCH.into(),
        }
    }
}

/// A key flume names, as a person's input gives it to a relay: a key by
/// flume's own name, never a terminal's, so no caller names a
/// multiplexer's keys and a profile maps it to its terminal's own
/// (code-outside-a-profile-names-no-tool). It is read from and written as
/// its name: any of `ctrl+`, `alt+` and `shift+`, in that order, before
/// the key's own name.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Key {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub name: KeyName,
}

/// A key's own name, without its leading `ctrl+`, `alt+` and `shift+`:
/// one flume names, a function key by its number, or one printable
/// character.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeyName {
    Enter,
    Tab,
    Esc,
    Backspace,
    Delete,
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
    Up,
    Down,
    Left,
    Right,
    Space,
    /// `f1` to `f12`.
    F(u8),
    /// One printable character, neither a control nor a space.
    Char(char),
}

/// flume's key names, as a refusal of any other gives them.
pub const KEY_NAMES: &str = "enter, tab, esc, backspace, delete, insert, home, end, pageup, pagedown, up, down, left, right, space, f1 to f12, or any one printable character, each led by any of ctrl+, alt+ and shift+ in that order";

impl KeyName {
    const NAMED: [(KeyName, &'static str); 15] = [
        (KeyName::Enter, "enter"),
        (KeyName::Tab, "tab"),
        (KeyName::Esc, "esc"),
        (KeyName::Backspace, "backspace"),
        (KeyName::Delete, "delete"),
        (KeyName::Insert, "insert"),
        (KeyName::Home, "home"),
        (KeyName::End, "end"),
        (KeyName::PageUp, "pageup"),
        (KeyName::PageDown, "pagedown"),
        (KeyName::Up, "up"),
        (KeyName::Down, "down"),
        (KeyName::Left, "left"),
        (KeyName::Right, "right"),
        (KeyName::Space, "space"),
    ];

    /// Every key name flume gives, bare: the named keys, then `f1` to
    /// `f12`; a printable character is any one.
    pub fn named() -> Vec<KeyName> {
        let mut named: Vec<KeyName> = Self::NAMED.iter().map(|(name, _)| *name).collect();
        named.extend((1..=12).map(KeyName::F));
        named
    }

    fn read(given: &str) -> Option<KeyName> {
        if let Some((name, _)) = Self::NAMED.iter().find(|(_, word)| *word == given) {
            return Some(*name);
        }
        if let Some(number) = given
            .strip_prefix('f')
            .and_then(|number| number.parse::<u8>().ok())
            .filter(|number| (1..=12).contains(number) && format!("f{number}") == given)
        {
            return Some(KeyName::F(number));
        }
        let mut chars = given.chars();
        match (chars.next(), chars.next()) {
            (Some(one), None) if !one.is_control() && !one.is_whitespace() => {
                Some(KeyName::Char(one))
            }
            _ => None,
        }
    }
}

impl std::fmt::Display for KeyName {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            KeyName::F(number) => write!(f, "f{number}"),
            KeyName::Char(one) => write!(f, "{one}"),
            named => {
                let word = Self::NAMED
                    .iter()
                    .find(|(name, _)| name == named)
                    .map(|(_, word)| *word)
                    .unwrap_or_default();
                f.write_str(word)
            }
        }
    }
}

impl Key {
    /// A key by its own name alone, led by no `ctrl+`, `alt+` or `shift+`.
    pub fn bare(name: KeyName) -> Key {
        Key {
            ctrl: false,
            alt: false,
            shift: false,
            name,
        }
    }
}

impl std::fmt::Display for Key {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.ctrl {
            f.write_str("ctrl+")?;
        }
        if self.alt {
            f.write_str("alt+")?;
        }
        if self.shift {
            f.write_str("shift+")?;
        }
        write!(f, "{}", self.name)
    }
}

impl std::str::FromStr for Key {
    type Err = String;

    /// Reads a key from flume's name for it, and refuses any other
    /// name, naming it and flume's names.
    fn from_str(given: &str) -> Result<Key, String> {
        let mut rest = given;
        let mut lead = |word: &str| match rest.strip_prefix(word) {
            Some(after) if !after.is_empty() => {
                rest = after;
                true
            }
            _ => false,
        };
        let ctrl = lead("ctrl+");
        let alt = lead("alt+");
        let shift = lead("shift+");
        KeyName::read(rest)
            .map(|name| Key {
                ctrl,
                alt,
                shift,
                name,
            })
            .ok_or_else(|| format!("{given} is no key flume names: flume names {KEY_NAMES}"))
    }
}

impl TryFrom<String> for Key {
    type Error = String;

    fn try_from(given: String) -> Result<Key, String> {
        given.parse()
    }
}

impl From<Key> for String {
    fn from(key: Key) -> String {
        key.to_string()
    }
}

/// A person's input to a relay, as the person typed it: text, or keys by
/// flume's names typed in order. It is written `{"text": …}` or
/// `{"keys": [ … ]}`, the lines a relay's caller writes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Typed {
    Text(String),
    Keys(Vec<Key>),
}

/// A relay's read: what the terminal shows of the agent now, as a
/// person's view of it would show it; that the terminal holds the agent
/// no more; or the terminal's words when it did not answer.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelayScreen {
    Shows(ScreenShown),
    Gone,
    Unread { reason: String },
}

impl RelayScreen {
    /// The read that shows `screen` alone, its size and cursor not given.
    pub fn shows(screen: impl Into<String>) -> RelayScreen {
        RelayScreen::Shows(ScreenShown::from(screen.into()))
    }
}

/// What a terminal shows of an agent: its text with its colours as ANSI
/// escapes and, each only where the terminal gives it, the terminal's own
/// columns and rows and where its cursor stands.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenShown {
    pub screen: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub columns: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<CursorAt>,
}

/// Where a terminal's cursor stands, its column and its row each from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CursorAt {
    pub column: u32,
    pub row: u32,
}

impl From<String> for ScreenShown {
    fn from(screen: String) -> ScreenShown {
        ScreenShown {
            screen,
            ..ScreenShown::default()
        }
    }
}

impl From<&str> for ScreenShown {
    fn from(screen: &str) -> ScreenShown {
        screen.to_string().into()
    }
}

/// A terminal's relay of one agent, the handle `Terminal::relay` gives.
/// It holds what the profile found at the ask, so each read is one call.
/// It makes and keeps nothing in the terminal, and dropping it ends
/// nothing there but what it held to give the terminal a size: the agent's
/// terminal stays, at the size it had last
/// (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing,
/// a-page-asks-for-a-terminals-size-and-its-computer-decides).
pub trait Relay: Send {
    /// The bound the profile states within which a change of what the
    /// terminal shows is given again: the least time between two
    /// reads.
    fn every(&self) -> std::time::Duration;

    /// What the terminal shows of the agent now, as a person's view of it
    /// would; gone when the terminal holds the agent no more; or the
    /// terminal's words when it did not answer.
    fn screen(&mut self) -> RelayScreen;

    /// The person's input given to the agent as the person typed it:
    /// nothing typed cleared first and no receipt read, which no send of
    /// flume's is; or the terminal's refusal in its words. A key the
    /// terminal cannot type is refused, named, with nothing typed for it,
    /// and the keys after it are still typed.
    fn typed(&mut self, input: &Typed) -> Result<(), String>;

    /// The agent's terminal given `columns` and `rows`, only where nobody
    /// has it open at the computer; or why it keeps the size it has. Of two
    /// relays of one terminal the last to ask gets its size. The next
    /// `screen` gives the size that holds. The default refuses with
    /// `NO_SIZE`, so a profile sets a size only by building it
    /// (a-page-asks-for-a-terminals-size-and-its-computer-decides).
    fn size(&mut self, _columns: u32, _rows: u32) -> Result<(), String> {
        Err(NO_SIZE.into())
    }
}

/// The refusal of a relay whose terminal gives no way to set a size.
pub const NO_SIZE: &str = "the terminal offers no way to set its size";

/// The terminal seam, kept once for the host. Open never runs a second
/// agent under an identity already live, and close never reports an end
/// that did not happen
/// (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound).
/// It offers no operation that settles, keeps watch over the host or
/// answers a bound: whether flume runs attended is read from the host's
/// watch alone (no-terminal-settles-a-place).
pub trait Terminal: Send + Sync {
    /// An agent running `command` in the place under `identity`, where
    /// `at` says, and carrying the session name `session`, a role run's
    /// address, when one is given, so a send or a state read by that name
    /// reaches it; refused when a live agent carries that name already.
    /// What the terminal keeps of the start it keeps in the place's own
    /// `folder`. Unanswered at the first call the terminal gives no answer
    /// within its bound, nothing more asked and nothing closed then;
    /// refused where no call that makes anything was ever run.
    fn open(
        &self,
        place: &crate::PlaceRef,
        folder: &str,
        command: &crate::AgentCommand,
        identity: &crate::Identity,
        at: &OpenIn,
        session: Option<&str>,
    ) -> Opened;

    /// A command stage's run: `command`'s program run in the place under
    /// `identity`, where `at` says, as a program of a pane or a block and
    /// never as an agent of the terminal, no agent kind checked; refused
    /// when a live run or agent carries that identity already. `state`,
    /// `screen`, `close` and `tidy` reach a run by its identity as they
    /// reach an agent, and a run reads stopped once its program no longer
    /// runs. It answers unanswered as an open does. What the terminal
    /// keeps of the run it keeps in the place's own `folder`
    /// (a-command-stage-runs-one-declared-command-in-place-of-an-agent).
    /// The default refuses with `NO_RUN`, so a profile runs a command only
    /// by building it.
    fn run(
        &self,
        _place: &crate::PlaceRef,
        _folder: &str,
        _command: &crate::AgentCommand,
        _identity: &crate::Identity,
        _at: &OpenIn,
        _session: Option<&str>,
    ) -> Opened {
        Opened::Refused {
            reason: NO_RUN.into(),
        }
    }

    /// `text` delivered as input the agent receives, any text it holds
    /// typed cleared first, so no answer leaves text typed. Unknown where
    /// the terminal gave no answer within its bound once it was handed
    /// the text, which it may then have taken.
    fn send(&self, agent: &crate::Identity, text: &str) -> Sent;

    /// Whether the terminal delivers text to a running agent at all, as a
    /// tell's send does. When it does not, every send is refused with
    /// nothing typed, and no agent is kept open for an answer.
    fn sends(&self) -> bool;

    /// The agent's state: stopped only when its program no longer runs,
    /// unknown for anything the terminal cannot classify; asking when
    /// it reads the program waiting on a person, which, before the agent
    /// takes its prompt, is a dialog its program shows. After an open
    /// left unanswered it is unknown until the terminal answers for what
    /// the open left, then that agent's state, stopped where what was
    /// found runs no program.
    fn state(&self, agent: &crate::Identity) -> AgentState;

    /// Whether the terminal holds what it opened at all, so something may
    /// stand under an identity once its agent exited, as a pane a
    /// terminal's restore fills. One that does not, whose agents run where
    /// a person ran them, holds nothing under an exited start's identity,
    /// whatever state it answers, and closes nothing there. True by
    /// default. It asks the terminal nothing
    /// (flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
    fn holds_agents(&self) -> bool {
        true
    }

    /// `text` delivered as input to the recipient's session named
    /// `session`, as the terminal names sessions or as an agent's open
    /// named it, any text it holds typed cleared first; not found when
    /// the terminal holds no such session, never guessed.
    fn send_to(&self, session: &str, text: &str) -> ToSession;

    /// The state of the recipient's session named `session`, read as an
    /// agent's is; none when the terminal holds no such session.
    fn session_state(&self, session: &str) -> Option<AgentState>;

    /// The agents the part `session` holds, the terminal's own when
    /// none, each that carries a name, by that name, with the session
    /// name `send_to` and `session_state` reach it by and its state as
    /// the terminal reads it; or why the part could not be read. A part
    /// that does not run holds none, and nothing is started. Nothing is
    /// kept of what was read. The default answers not read: the terminal
    /// holds no agent a name finds.
    fn agents_in(&self, _session: Option<&str>) -> AgentsIn {
        AgentsIn::Unread {
            reason: NO_NAMED_AGENTS.into(),
        }
    }

    /// What the terminal shows of the agent, for status and a prompt
    /// never begun; none when it shows nothing.
    fn screen(&self, agent: &crate::Identity) -> Option<String>;

    /// For a start whose agent has not said it started: the folder-trust
    /// question its open was given, answered as open answers it when the
    /// terminal shows it now, since the program may ask it after open has
    /// returned; or any other question the terminal shows, answered
    /// nothing. A terminal that reads no screen reads none asked.
    fn answer_trust(&self, _agent: &crate::Identity) -> TrustAnswer {
        TrustAnswer::NotAsked
    }

    /// The agent's end. After an open left unanswered it ends what the
    /// open left, once that is found, a pane that runs no program among
    /// it, and is refused while the terminal does not answer for it.
    fn close(&self, agent: &crate::Identity) -> Closed;

    /// What the terminal made to hold the agents of `place`, now gone,
    /// closed, and what it made for the places of its repository on its
    /// base once it holds nothing of a live place; never anything it did
    /// not make
    /// (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there).
    fn tidy(&self, place: &crate::PlaceRef) -> TerminalTidy;

    /// Each thing the terminal made and keeps for what it did not make,
    /// named with what holds it, for status: what the terminal's tidies
    /// recorded, in the words of each tidy's `kept`, read from those
    /// records alone, so it asks the terminal's program nothing. A record
    /// goes once the terminal answers its thing gone, so nothing asks
    /// about it again
    /// (when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there,
    /// an-agent-lives-until-its-machine-sends-its-exit).
    fn kept(&self) -> Vec<String>;

    /// Clues beside the place's agents, display only: nothing flume
    /// decides reads them back.
    fn show(&self, place: &crate::PlaceRef, clues: &Clues) -> Shown;

    /// Where the terminal shows the place's clues, the agent's by
    /// `agent` when one is live, as it last recorded them, asking
    /// nothing of the terminal's program; none of each when it shows
    /// none.
    fn shown_at(&self, place: &crate::PlaceRef, agent: Option<&crate::Identity>) -> ShownAt;

    /// All that one status asks of the terminal, in one reading, which
    /// the terminal keeps for no other ask
    /// (status-reads-each-fact-where-it-lives-and-changes-nothing). By
    /// default each part is read by its own call; a terminal whose records
    /// or program each call would read again builds it to read them once.
    fn read_for_status(&self, ask: &StatusAsk) -> StatusReading {
        StatusReading {
            kept: if ask.kept { self.kept() } else { vec![] },
            shown: ask
                .shown
                .iter()
                .map(|shown| self.shown_at(&shown.place, shown.agent.as_ref()))
                .collect(),
        }
    }

    /// What the terminal's own configuration lacks for flume's plugin
    /// there, each in words a person acts on, which status gives when
    /// asked and flume says to no person by itself
    /// (flume-tells-no-person-anything-by-itself). None when it lacks
    /// nothing, and none by default, for a terminal with no plugin of
    /// flume's.
    fn setup(&self) -> Vec<String> {
        vec![]
    }

    /// The session the calling command runs in, as the terminal names
    /// it, a launch's default recipient; none when it names none. Or why
    /// the terminal could not keep what that name stands for.
    fn session(&self) -> Result<Option<String>, String>;

    /// The session `named`, as a person types it or a setting gives it, by
    /// the one address that flume keeps, compares and delivers to, which
    /// holds no path; none when `named` is no address of this terminal's.
    /// Or why the terminal could not keep what the address stands for.
    fn address(&self, named: &str) -> Result<Option<String>, String> {
        let _ = named;
        Ok(None)
    }

    /// The name that the terminal knows the part named `session` by. Every
    /// call that names a part takes flume's name for it, and a profile whose
    /// terminal does not take every name makes one from it here: always the
    /// same for one name, and another for each other name. By default it is
    /// `session` itself.
    fn session_name(&self, session: &str) -> String {
        session.to_string()
    }

    /// The part named `session`, the terminal's own when none, shown to
    /// a person in `view`: a terminal view answers a command or a
    /// refusal, and the app's view shown or a refusal.
    fn attach(&self, session: Option<&str>, view: crate::View) -> Attached;

    /// Whether each part of `sessions`, each named or the terminal's own
    /// when none, runs now, read together in one reading of the
    /// terminal, one answer for each in the order asked, starting
    /// nothing, within a bound the profile states.
    fn runs(&self, sessions: &[Option<&str>]) -> Vec<SessionRuns>;

    /// A relay of `agent`: a handle that reads what the terminal shows of
    /// it, as a person's view would, within the bound the handle states,
    /// and types a person's input into it with nothing cleared first and
    /// no wait for receipt; or a refusal in the terminal's words when it
    /// holds no such agent or offers no relay. The default refuses with
    /// `NO_RELAY`, so a profile offers a relay only by building one. The
    /// handle makes nothing in the terminal, and dropping it ends nothing
    /// there (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing).
    fn relay(&self, _agent: &crate::Identity) -> Result<Box<dyn Relay + '_>, String> {
        Err(NO_RELAY.into())
    }

    /// `text` delivered as `send` delivers it, any text the agent holds
    /// typed cleared first, with the terminal's word whether it saw the
    /// turn the sending began, the agent working or asking, within
    /// `within`: the send the core reads a prompt or a message received by
    /// where the agent's profile does not build received. Refused by
    /// default with [`NO_TURN`], nothing typed, so a terminal that reads no
    /// turn sends nothing by it.
    fn send_watching(
        &self,
        _agent: &crate::Identity,
        _text: &str,
        _within: std::time::Duration,
    ) -> SentWatching {
        SentWatching::Refused {
            reason: NO_TURN.into(),
        }
    }

    /// The process the terminal reads running `agent`'s program, by its
    /// id, so the core takes a start through flume's launcher only once
    /// its program runs in the process the launcher's word names; nothing
    /// where the agent's part holds no such process or is gone; or unknown
    /// in the terminal's words. Unknown by default, saying the terminal
    /// reads no process, [`NO_PROCESS`]. It reads only, so it is safe to
    /// ask at every settle (every-act-of-flume-is-safe-to-repeat).
    fn program_process(&self, _agent: &crate::Identity) -> ProgramProcess {
        ProgramProcess::Unknown {
            why: NO_PROCESS.into(),
        }
    }

    /// Whether the terminal can start a program of `kind` now, under the
    /// login environment with `env` over it, or why not in its tool's
    /// words; every kind by default, which `open` refuses as it does now
    /// where it cannot (flume-refuses-a-launch-that-asks-for-more-than-it-runs).
    /// It reads only, so it is safe to ask at every launch and start
    /// (every-act-of-flume-is-safe-to-repeat).
    fn starts(&self, _kind: &str, _env: &BTreeMap<String, String>) -> Result<(), String> {
        Ok(())
    }

    /// The command that a program of `kind` runs at its session's start to
    /// tell the terminal its state, under the login environment with `env`
    /// over it, none by default for a terminal that needs none; or why
    /// there is none where the terminal needs one, so the start is refused
    /// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    fn session_hook(
        &self,
        _kind: &str,
        _env: &BTreeMap<String, String>,
    ) -> Result<Option<String>, String> {
        Ok(None)
    }

    /// One watch on the exit of the agent or run under `agent`, armed by
    /// one read within the terminal's bound, so an agent already gone, or
    /// one the terminal never opened, is heard exited at its first answer;
    /// it calls `wake` once, when it hears the exit or loses its sender,
    /// and settles nothing (an-agent-lives-until-its-machine-sends-its-exit,
    /// no-terminal-settles-a-place). The default keeps none: its sender is
    /// out of reach, saying [`NO_WATCH`], and it never calls its wake, so
    /// a start under it is observed unknown and holds room
    /// (one-observation-says-whether-a-starts-agent-lives). On an identity
    /// whose open went unanswered its sender is out of reach, in the
    /// terminal's words, until the terminal answers: with what the open
    /// left, whose exit it then hears, or that nothing of it runs, heard
    /// gone. A call with no answer is never heard as an exit.
    fn watch(&self, _agent: &crate::Identity, _wake: Wake) -> Box<dyn Watch> {
        Box::new(NoWatch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each key flume names is read from and written as its name, by serde
    /// as by `FromStr`, and any other name is refused, naming flume's
    /// names.
    #[test]
    fn key_names_are_read_and_written_as_flume_names_them() {
        for (given, written) in [
            ("ctrl+c", "ctrl+c"),
            ("shift+tab", "shift+tab"),
            ("esc", "esc"),
            ("f12", "f12"),
            ("ctrl+alt+x", "ctrl+alt+x"),
            ("é", "é"),
            ("space", "space"),
        ] {
            let key: Key = given.parse().unwrap_or_else(|refused| panic!("{refused}"));
            assert_eq!(key.to_string(), written, "{given}");
            assert_eq!(
                serde_json::to_string(&key).unwrap(),
                format!("\"{written}\""),
                "serde writes {given} by its name"
            );
            let read: Key = serde_json::from_str(&format!("\"{given}\"")).unwrap();
            assert_eq!(read, key, "serde reads {given} as FromStr does");
        }
        for given in ["escape", "alt+ctrl+x", "f13", "hyper+x"] {
            let refused = given.parse::<Key>().expect_err(given);
            assert!(refused.starts_with(given), "{refused}");
            for name in [
                "enter",
                "esc",
                "pagedown",
                "f1 to f12",
                "printable",
                "ctrl+, alt+ and shift+",
            ] {
                assert!(refused.contains(name), "{given}: {refused} names {name}");
            }
            assert!(
                serde_json::from_str::<Key>(&format!("\"{given}\"")).is_err(),
                "serde refuses {given}"
            );
        }
        for named in KeyName::named() {
            let key = Key::bare(named);
            assert_eq!(key.to_string().parse::<Key>(), Ok(key.clone()), "{key}");
        }
        for refused in ["", "ctrl+", "f0", "f01", " ", "\t", "ab", "Enter"] {
            assert!(refused.parse::<Key>().is_err(), "{refused:?}");
        }
        assert_eq!(
            "ctrl++".parse::<Key>().map(|key| key.to_string()),
            Ok("ctrl++".into()),
            "a printable `+` led by ctrl+"
        );
    }

    /// A terminal of the test's own that builds every operation of the
    /// seam but relay and run, and counts its opens.
    #[derive(Default)]
    struct NoRelay {
        opened: std::sync::atomic::AtomicUsize,
    }

    impl Terminal for NoRelay {
        fn open(
            &self,
            _: &crate::PlaceRef,
            _: &str,
            _: &crate::AgentCommand,
            _: &crate::Identity,
            _: &OpenIn,
            _: Option<&str>,
        ) -> Opened {
            self.opened
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Opened::Opened {
                carried: false,
                printed: None,
            }
        }
        fn send(&self, _: &crate::Identity, _: &str) -> Sent {
            Sent::Sent
        }
        fn sends(&self) -> bool {
            true
        }
        fn state(&self, _: &crate::Identity) -> AgentState {
            AgentState::Waiting
        }
        fn send_to(&self, _: &str, _: &str) -> ToSession {
            ToSession::Sent
        }
        fn session_state(&self, _: &str) -> Option<AgentState> {
            Some(AgentState::Waiting)
        }
        fn agents_in(&self, _: Option<&str>) -> AgentsIn {
            AgentsIn::Read { agents: vec![] }
        }
        fn screen(&self, _: &crate::Identity) -> Option<String> {
            Some("ready".into())
        }
        fn answer_trust(&self, _: &crate::Identity) -> TrustAnswer {
            TrustAnswer::Answered
        }
        fn close(&self, _: &crate::Identity) -> Closed {
            Closed::Closed
        }
        fn tidy(&self, _: &crate::PlaceRef) -> TerminalTidy {
            TerminalTidy::default()
        }
        fn kept(&self) -> Vec<String> {
            vec![]
        }
        fn show(&self, _: &crate::PlaceRef, _: &Clues) -> Shown {
            Shown::Shown
        }
        fn shown_at(&self, _: &crate::PlaceRef, _: Option<&crate::Identity>) -> ShownAt {
            ShownAt::default()
        }
        fn setup(&self) -> Vec<String> {
            vec![]
        }
        fn session(&self) -> Result<Option<String>, String> {
            Ok(None)
        }
        fn attach(&self, _: Option<&str>, _: crate::View) -> Attached {
            Attached::Shown
        }
        fn runs(&self, sessions: &[Option<&str>]) -> Vec<SessionRuns> {
            sessions
                .iter()
                .map(|_| SessionRuns::Runs { name: "own".into() })
                .collect()
        }
    }

    /// A terminal that builds no relay refuses one in `NO_RELAY`'s
    /// words.
    #[test]
    fn a_terminal_that_builds_no_relay_refuses_it() {
        let agent = crate::Identity {
            repository: "r1".into(),
            place: "fix--one".into(),
            stage: "code".into(),
            start: 1,
            resume: 0,
        };
        match NoRelay::default().relay(&agent) {
            Err(refused) => assert_eq!(refused, "the terminal offers no relay"),
            Ok(_) => panic!("a terminal that builds no relay relayed"),
        }
        assert_eq!(NO_RELAY, "the terminal offers no relay");
    }

    /// A relay that builds no size refuses one in `NO_SIZE`'s words.
    #[test]
    fn a_relay_that_sets_no_size_says_so() {
        struct Unsized;
        impl Relay for Unsized {
            fn every(&self) -> std::time::Duration {
                std::time::Duration::from_millis(100)
            }

            fn screen(&mut self) -> RelayScreen {
                RelayScreen::Gone
            }

            fn typed(&mut self, _: &Typed) -> Result<(), String> {
                Ok(())
            }
        }
        assert_eq!(
            Unsized.size(120, 40),
            Err("the terminal offers no way to set its size".into())
        );
    }

    /// A terminal that keeps the seam's default `watch` answers each
    /// watch's sender out of reach, saying it keeps no watch, and never
    /// calls its wake (one-observation-says-whether-a-starts-agent-lives).
    #[test]
    fn a_terminal_that_keeps_the_seams_default_keeps_no_watch() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use std::sync::Arc;
        let terminal = NoRelay::default();
        let agent = crate::Identity {
            repository: "r1".into(),
            place: "fix--one".into(),
            stage: "code#1".into(),
            start: 1,
            resume: 0,
        };
        let woken = Arc::new(AtomicUsize::new(0));
        let wake: Wake = {
            let woken = woken.clone();
            Arc::new(move || {
                woken.fetch_add(1, Ordering::SeqCst);
            })
        };
        let watch = terminal.watch(&agent, wake);
        for _ in 0..2 {
            assert_eq!(
                watch.heard(),
                Heard::Lost {
                    why: "the terminal keeps no watch".into()
                }
            );
        }
        drop(watch);
        assert_eq!(woken.load(Ordering::SeqCst), 0, "its wake is never called");
        assert_eq!(NO_WATCH, "the terminal keeps no watch");
    }

    /// The seam-contracts scenario "A terminal that keeps the seam's
    /// default holds its agents".
    #[test]
    fn a_terminal_that_keeps_the_seams_default_holds_its_agents() {
        assert!(NoRelay::default().holds_agents());
    }

    /// A terminal that keeps the seam's default `run` refuses a command
    /// stage's run in `NO_RUN`'s words, and opens nothing.
    #[test]
    fn a_terminal_that_keeps_the_seams_default_runs_no_command() {
        let terminal = NoRelay::default();
        let place = crate::PlaceRef {
            repository: "/r".into(),
            location: "/r/places/update--one".into(),
            branch: "update/one".into(),
            base: "main".into(),
            drive: crate::local_drive(),
        };
        let run = crate::Identity {
            repository: "r1".into(),
            place: "update--one".into(),
            stage: "main.move#1/1".into(),
            start: 1,
            resume: 0,
        };
        let command = crate::AgentCommand {
            program: "/bin/sh".into(),
            args: vec!["/r/places/update--one/.flume/ran/run".into()],
            ..crate::AgentCommand::default()
        };
        let ran = terminal.run(
            &place,
            "/r/places/update--one/.flume",
            &command,
            &run,
            &OpenIn::Own,
            None,
        );
        assert_eq!(
            ran,
            Opened::Refused {
                reason: "the terminal runs no command".into()
            }
        );
        assert_eq!(NO_RUN, "the terminal runs no command");
        assert_eq!(
            terminal.opened.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "nothing is opened"
        );
    }

    /// The seam-contracts scenario "A terminal that keeps the seam's
    /// default".
    #[test]
    fn a_terminal_that_keeps_the_seams_default_starts_every_kind() {
        let env = BTreeMap::from([("AGENT_HOME".to_string(), "/scratch/work-2".to_string())]);
        for kind in ["agent", "amp"] {
            assert_eq!(
                NoRelay::default().starts(kind, &BTreeMap::new()),
                Ok(()),
                "{kind}"
            );
            assert_eq!(NoRelay::default().starts(kind, &env), Ok(()), "{kind}");
        }
    }

    /// The seam-contracts scenario "A terminal that keeps the seam's
    /// default reads no process".
    #[test]
    fn a_terminal_that_keeps_the_seams_default_reads_no_process() {
        let agent = crate::Identity {
            repository: "r1".into(),
            place: "fix--one".into(),
            stage: "code".into(),
            start: 1,
            resume: 0,
        };
        assert_eq!(
            NoRelay::default().program_process(&agent),
            ProgramProcess::Unknown {
                why: "the terminal reads no process".into()
            }
        );
        assert_eq!(NO_PROCESS, "the terminal reads no process");
    }

    /// The seam-contracts scenario "The process's answers in JSON".
    #[test]
    fn a_programs_process_reads_back() {
        for process in [
            ProgramProcess::Runs { pid: 41 },
            ProgramProcess::Nothing,
            ProgramProcess::Unknown {
                why: "the pane is gone".into(),
            },
        ] {
            let json = serde_json::to_string(&process).expect("written");
            let back: ProgramProcess = serde_json::from_str(&json).expect("read back");
            assert_eq!(back, process, "{json}");
        }
    }

    /// The seam-contracts scenario "A terminal that keeps the seam's
    /// default reads no turn".
    #[test]
    fn a_terminal_that_keeps_the_seams_default_reads_no_turn() {
        let agent = crate::Identity {
            repository: "r1".into(),
            place: "fix--one".into(),
            stage: "code".into(),
            start: 1,
            resume: 0,
        };
        assert_eq!(
            NoRelay::default().send_watching(&agent, "go", std::time::Duration::from_secs(60)),
            SentWatching::Refused {
                reason: "the terminal reads no turn a sending began".into()
            }
        );
        assert_eq!(NO_TURN, "the terminal reads no turn a sending began");
    }

    /// The seam-contracts scenario "A watched send's answers in JSON".
    #[test]
    fn a_watched_sends_answers_read_back() {
        for watched in [
            SentWatching::Began,
            SentWatching::NotSeen {
                why: "agent_prompt_stalled".into(),
            },
            SentWatching::Refused {
                reason: "the pane is gone".into(),
            },
        ] {
            let json = serde_json::to_string(&watched).expect("written");
            let back: SentWatching = serde_json::from_str(&json).expect("read back");
            assert_eq!(back, watched, "{json}");
        }
    }
}
