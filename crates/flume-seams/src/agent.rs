//! The agent seam's answers, an agent's identity and its start's secret.
//! Every reading of an agent's own record is handed the place's own
//! folder with the identity, where the agent profile keeps its marks.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// The one name flume gives an agent: its repository, its place, its
/// stage, which start of the stage it is, and which resume of that
/// start, none for the start itself. The repository is named by its id,
/// taken from its common git directory. A resume counts no start, so it
/// keeps its start's number and carries its own after it, and no two
/// live agents share an identity
/// (each-agent-carries-an-identity-that-no-other-live-agent-carries).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct Identity {
    /// The repository's id.
    pub repository: String,
    /// The place as `<kind>--<name>`.
    pub place: String,
    pub stage: String,
    pub start: u32,
    /// Which resume of the start this agent is, `0` for the start
    /// itself; left out of the JSON when it is zero.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub resume: u32,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// `flume:<repository>:<place>:<stage>:<start>` for a start, and
/// `flume:<repository>:<place>:<stage>:<start>.<resume>` for a resume of
/// it.
impl fmt::Display for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "flume:{}:{}:{}:{}",
            self.repository, self.place, self.stage, self.start
        )?;
        if self.resume != 0 {
            write!(f, ".{}", self.resume)?;
        }
        Ok(())
    }
}

impl Identity {
    /// The identity that `word` gives, as flume writes one:
    /// `flume:<repository>:<place>:<stage>:<start>` for a start and
    /// `flume:<repository>:<place>:<stage>:<start>.<resume>` for a resume of
    /// it. None where flume writes the identity it gives in another way
    /// (each-agent-carries-an-identity-that-no-other-live-agent-carries).
    pub fn read(word: &str) -> Option<Identity> {
        let (repository, rest) = word.strip_prefix("flume:")?.split_once(':')?;
        let (rest, start) = rest.rsplit_once(':')?;
        let (place, stage) = rest.rsplit_once(':')?;
        let (start, resume) = match start.split_once('.') {
            Some((start, resume)) => (start, resume.parse().ok()?),
            None => (start, 0),
        };
        let identity = Identity {
            repository: repository.into(),
            place: place.into(),
            stage: stage.into(),
            start: start.parse().ok()?,
            resume,
        };
        (identity.to_string() == word).then_some(identity)
    }
}

/// A secret flume gives one start alone, which a stop-short carries
/// (an-agent-stops-short-only-through-flume-with-its-starts-secret).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Secret(pub String);

/// The question the agent program asks before it works in a folder new
/// to it, each form flume answers, and how its choices show and are
/// chosen, which the terminal reads off the screen and answers yes only
/// where the question names one of `folders`
/// (flume-answers-for-an-agent-only-whether-it-may-work-in-the-place).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderTrust {
    /// The forms of the question flume answers. With none, it answers
    /// nothing.
    #[serde(default)]
    pub forms: Vec<TrustForm>,
    /// The paths the question may name: the place, and the repository it
    /// was cut from as the program may name it.
    #[serde(default)]
    pub folders: Vec<String>,
    /// The mark the program shows on the line of the choice in focus.
    pub focus: String,
    /// The key that moves the focus to the next choice.
    pub next: String,
    /// The key that confirms the choice in focus, sent only while the
    /// yes choice has it.
    pub confirm: String,
}

/// One form of the question whether the agent may work in the place, each
/// text a whole line as the program shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustForm {
    /// The line above the path the question names.
    pub title: String,
    /// The yes choice's text.
    pub choice: String,
    /// The words before the second path the question names, the folder the
    /// program was opened in; empty where it names one path alone.
    pub opened: String,
    /// The mark that leads each row of a path too long for the screen;
    /// empty where such a path runs on, unmarked, to the next blank row.
    pub wrapped: String,
}

/// command: how to start an agent so it works in its place under its
/// identity. `prompt_args` carry the prompt as the command's own
/// arguments, for a terminal that cannot send to a running agent.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentCommand {
    pub program: String,
    pub args: Vec<String>,
    pub env: BTreeMap<String, String>,
    pub prompt_args: Vec<String>,
    /// The program's folder-trust question and its answer, if it asks
    /// one.
    #[serde(default)]
    pub folder_trust: Option<FolderTrust>,
    /// The program's kind, by which a terminal that starts a known agent
    /// program names it; none when the profile names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    /// Each file the agent is started with, by its absolute path under
    /// the place's own folder the command was given, with its text, which
    /// the core writes before the terminal opens the agent; none when the
    /// command needs none.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub files: BTreeMap<String, String>,
    /// What the session holds beside those files.
    #[serde(default, skip_serializing_if = "SessionFiles::is_empty")]
    pub session: SessionFiles,
    /// The variables of `env` whose values go into no file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unwritten: Option<Unwritten>,
    /// The words that run the program through flume's launcher, its
    /// program by its absolute path and then its arguments, after which a
    /// terminal puts the program and its arguments; none where the core
    /// starts the program itself
    /// (flume-runs-every-program-its-terminal-can-start-under-a-profile).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub launcher: Vec<String>,
    /// The words of the start's hold, which a terminal puts before the
    /// launcher's words and the program, so what holds the start's
    /// processes holds the program from its first instruction; none
    /// where the host has no scope
    /// (every-process-of-a-stages-agent-ends-with-the-agent).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hold: Vec<String>,
}

/// The files and the links of what an agent's session holds, each by its
/// absolute path under the place's own folder, which the core writes with
/// the command's own files: a file with its text, a link with the absolute
/// path that it leads to
/// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionFiles {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub files: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub links: BTreeMap<String, String>,
}

impl SessionFiles {
    pub fn is_empty(&self) -> bool {
        self.files.is_empty() && self.links.is_empty()
    }
}

/// The variables of a command's environment whose values go into no file. A
/// terminal that writes the environment to a file leaves them out of it, and
/// puts `giver`, words that give them to the program and become it, right
/// before the program.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unwritten {
    pub names: BTreeSet<String>,
    pub giver: Vec<String>,
}

impl Unwritten {
    /// `env` as a terminal may write it to a file.
    pub fn written(&self, env: &BTreeMap<String, String>) -> BTreeMap<String, String> {
        env.iter()
            .filter(|(name, _)| !self.names.contains(*name))
            .map(|(name, value)| (name.clone(), value.clone()))
            .collect()
    }
}

/// A key of its program's settings that another of flume's settings or
/// the account owns, by its path, a nested key's as
/// `permissions.defaultMode`, with its owner's words: refused when a
/// table of a layer gives it, and left out of a named file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reserved {
    pub key: String,
    pub owner: String,
}

/// What a profile that keeps the agent seam's default says of its
/// program's own settings given it, which it refuses.
pub const NO_OWN: &str = "its agent profile passes no settings of its program's own";

/// What a profile that keeps the agent seam's default says of the effort
/// `word` asked of it, which it refuses, since it names no way to give
/// its program an effort.
pub fn no_effort(word: &str) -> String {
    format!("its agent profile names no way to give an effort, `{word}` among them")
}

/// What a profile that keeps the agent seam's default says of the model
/// `name` asked of it, which it refuses, since it names no way to give
/// its program a model.
pub fn no_model(name: &str) -> String {
    format!("its agent profile names no way to give a model, `{name}` among them")
}

/// A task of an agent's own work that runs, as its profile names it from
/// its program's own record: the task's `id`, its `description` where the
/// record gives one, and `since`, when it began by the host's clock, where
/// the record gives that. Each that is none is left out of the JSON
/// (flume-runs-every-program-its-terminal-can-start-under-a-profile).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnTask {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<crate::Seconds>,
}

impl OwnTask {
    /// The task as a person reads it: `the task <id> (<description>)`, the
    /// description left out where there is none.
    pub fn words(&self) -> String {
        match &self.description {
            Some(description) => format!("the task {} ({description})", self.id),
            None => format!("the task {}", self.id),
        }
    }
}

/// A yes or no the agent's own record may not give
/// (the-agent-seam-answers-from-the-programs-own-record-or-says-unknown).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reading {
    Yes,
    No,
    Unknown,
}

/// received: whether the agent received a text as a prompt, read from
/// its own record, which the answer names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Received {
    Received { record: String },
    NotReceived { record: String },
    Unknown,
}

/// spent: whether the agent's own record shows its account reached a
/// usage limit, with the reset the record names by the host's clock, none
/// when it names none, and the words it gave; unknown when the record
/// cannot say.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Spent {
    Yes {
        until: Option<crate::Seconds>,
        words: String,
    },
    No,
    Unknown,
}

/// turn: how the agent's latest turn stands in its own record: ended by the
/// agent itself; broken off, by a call that failed or a usage limit; under
/// way, with no end written; or unknown when the record cannot say.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnRead {
    Ended,
    BrokenOff,
    UnderWay,
    Unknown,
}

/// windows: the usage windows the agent's program last reported for the
/// account it runs under, with when flume's own part of the program took
/// them, by the host's clock, and the session they came from when the
/// agent's record names one; none yet, when the record is readable and
/// holds no report; or unknown, when the record cannot be read or the
/// profile builds no such part.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Windows {
    Reported {
        taken_at: crate::Seconds,
        windows: Vec<crate::UsageWindow>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        session: Option<String>,
    },
    NoneYet,
    Unknown,
}

/// carry: whether the agent program can carry the conversation of the
/// start whose agent stopped at its account's usage limit, or of a
/// conversation's start reported lost, to the account chosen for the next
/// start, with the session that start resumes; why not, naming a variable
/// and never its value; or that the program gives no way to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Carry {
    Yes { session: String },
    No { why: String },
    NotOffered,
}

/// live: whether a process of the host runs the conversation of a start,
/// each by its id and when it started; none when none does, or when the
/// start names no conversation; or unknown, with what could not be read,
/// naming a variable or the host's processes and never a path.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Live {
    Runs(Vec<crate::LiveProcess>),
    None,
    Unknown { what: String },
}

/// What [`Agent::live`] answers by default, for a profile that reads no
/// running session.
pub const READS_NO_SESSION: &str = "its agent profile reads no running session";

/// started_without: how the agent began otherwise than its start
/// recorded, as its own word that it started shows it, or, for its mode,
/// its word at its start's first prompt: each variable the start's record
/// names that its environment lacks, each it holds with another value,
/// both by name alone, whether it runs another program, whether it came
/// up in another conversation than the one its start resumes, and the
/// mode it began in when it is not the one its start asked, and whether
/// its program runs in another process than the one its start's launcher
/// became
/// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word,
/// flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unsettled {
    #[serde(default)]
    pub missing: Vec<String>,
    #[serde(default)]
    pub different: Vec<String>,
    #[serde(default)]
    pub program: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub session: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<ModeBegan>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub process: bool,
}

/// The mode a start asked, as its profile passed it, and the one the
/// agent's word says it began in, none when its word names none.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModeBegan {
    pub asked: String,
    pub began: Option<String>,
}

impl Unsettled {
    /// How the agent began otherwise, naming each variable and never a
    /// value, no session, both modes when it began in another, and no
    /// process's id where it runs in another.
    pub fn words(&self) -> String {
        let mut words = vec![];
        if !self.missing.is_empty() {
            words.push(format!("without {}", self.missing.join(", ")));
        }
        if !self.different.is_empty() {
            words.push(format!("with another {}", self.different.join(", ")));
        }
        if self.program {
            words.push("under another program".to_string());
        }
        if self.session {
            words.push("in another conversation than the one its start resumes".to_string());
        }
        if let Some(ModeBegan { asked, began }) = &self.mode {
            words.push(match began {
                Some(began) => format!("in the mode `{began}`, where its start asked `{asked}`"),
                None => format!("in a mode its word did not name, where its start asked `{asked}`"),
            });
        }
        if self.process {
            words.push("in another process than the one its start's launcher became".to_string());
        }
        if words.is_empty() {
            return "otherwise than its start recorded".to_string();
        }
        words.join(", ")
    }
}

/// Whether the agent program offers an operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Offered {
    Offered,
    NotOffered,
}

/// A part of the agent seam a profile may build for its program from the
/// program's own record, or degrade, flume then reading it a lesser way,
/// each written as its word and any other word refused naming it
/// (flume-runs-every-program-its-terminal-can-start-under-a-profile).
/// Started, received, asking, own work and last words, where the profile
/// does not build them, the core reads from flume's launcher and the
/// agent's terminal, asking the profile nothing of them. No part says
/// whether the agent's session ended: every agent's exit is its
/// terminal's watch's (one-observation-says-whether-a-starts-agent-lives).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    Started,
    Received,
    Asking,
    OwnWork,
    LastWords,
    Spent,
    Windows,
    SendBack,
    Guard,
    OnQuiet,
    Notice,
    Mode,
    Instructions,
    Carry,
    OwnSettings,
}

impl Part {
    /// The fifteen, in their order.
    pub const ALL: [Part; 15] = [
        Part::Started,
        Part::Received,
        Part::Asking,
        Part::OwnWork,
        Part::LastWords,
        Part::Spent,
        Part::Windows,
        Part::SendBack,
        Part::Guard,
        Part::OnQuiet,
        Part::Notice,
        Part::Mode,
        Part::Instructions,
        Part::Carry,
        Part::OwnSettings,
    ];

    /// The part's name as status writes it.
    pub fn name(self) -> &'static str {
        match self {
            Part::Started => "started",
            Part::Received => "received",
            Part::Asking => "asking",
            Part::OwnWork => "own work",
            Part::LastWords => "last words",
            Part::Spent => "spent",
            Part::Windows => "windows",
            Part::SendBack => "send-back",
            Part::Guard => "guard",
            Part::OnQuiet => "on-quiet",
            Part::Notice => "notice",
            Part::Mode => "mode",
            Part::Instructions => "instructions",
            Part::Carry => "carry",
            Part::OwnSettings => "own settings",
        }
    }

    /// How flume reads the part where its profile does not build it, the
    /// same for every profile, naming no program and no terminal
    /// (code-outside-a-profile-names-no-tool).
    pub fn read(self) -> &'static str {
        match self {
            Part::Started => {
                "read from flume's launcher, started once the terminal reads the program running in the process its word names, waiting"
            }
            Part::Received => {
                "read from the terminal, received once it sees the turn the sending began, the agent working or asking, within 60 seconds"
            }
            Part::Asking => {
                "read from the terminal, asking while it reads the agent waiting on a question"
            }
            Part::OwnWork => {
                "read from the terminal, none once two settles a minute or more apart read the agent waiting, and running until then"
            }
            Part::LastWords => "read from the terminal, what it shows of the agent",
            Part::Spent => "unknown, so the account it runs under is never recorded spent",
            Part::Windows => "unknown, so the account it runs under has no reading",
            Part::SendBack => "not offered, so it may go quiet with its deliverable missing",
            Part::Guard => {
                "not offered, so nothing refuses its submitting, merging or pushing its place's branch"
            }
            Part::OnQuiet => {
                "not offered, so the host's watch, or a command where none keeps watch, settles its place"
            }
            Part::Notice => "typed by the terminal once the agent waits",
            Part::Mode => "recorded and not compared with the mode it began in",
            Part::Instructions => {
                "not passed, so instructions given for its program are refused"
            }
            Part::Carry => {
                "not offered, so a stage whose agent stopped at its account's usage limit starts afresh"
            }
            Part::OwnSettings => {
                "none reserved and none taken, so own settings given for its program are refused"
            }
        }
    }
}

/// The parts a profile builds for its program; every other part is
/// degraded.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parts(std::collections::BTreeSet<Part>);

impl Parts {
    /// No part built, every part degraded: the seam's default.
    pub fn none() -> Parts {
        Parts::default()
    }

    /// Every part built.
    pub fn all() -> Parts {
        Parts::of(&Part::ALL)
    }

    /// The parts `built`, each named once or more.
    pub fn of(built: &[Part]) -> Parts {
        Parts(built.iter().copied().collect())
    }

    /// The same parts with `part` degraded.
    pub fn without(mut self, part: Part) -> Parts {
        self.0.remove(&part);
        self
    }

    /// Whether the profile builds `part`.
    pub fn builds(&self, part: Part) -> bool {
        self.0.contains(&part)
    }

    /// The parts the profile does not build, in their order.
    pub fn degraded(&self) -> Vec<Part> {
        Part::ALL
            .into_iter()
            .filter(|part| !self.builds(*part))
            .collect()
    }

    /// Whether the profile offers `part`, which it does where it builds it.
    pub fn offered(&self, part: Part) -> Offered {
        if self.builds(part) {
            Offered::Offered
        } else {
            Offered::NotOffered
        }
    }
}

/// Why a post reaches no agent of a program that gives no channel.
pub const NO_CHANNEL: &str = "its program gives no channel";

/// post: the program's channel took the line, or it was not reached, with
/// why, naming no path and no secret
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Posted {
    Posted,
    NotReached { why: String },
}

/// A prompt that an agent's session holds, as its program's own record has
/// it (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
/// Its words are a person's, so it is written out with none of them.
#[derive(Clone, PartialEq, Eq)]
pub struct PromptHeld {
    /// Its key, the same for the same words whoever sent them.
    pub key: String,
    pub by: PromptBy,
    /// When it was sent to the agent; none where the record does not say.
    pub at: Option<crate::Seconds>,
    /// Its words, whole.
    pub words: String,
}

impl fmt::Debug for PromptHeld {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PromptHeld")
            .field("key", &self.key)
            .field("by", &self.by)
            .field("at", &self.at)
            .finish_non_exhaustive()
    }
}

/// What sent an agent a prompt, as its program's own record says. A prompt
/// that flume typed reads as the keyboard's too, so flume knows its own by
/// their keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PromptBy {
    /// It was typed at the agent's own terminal.
    Keyboard,
    /// Another agent, a task or a plugin of the program sent it.
    Other,
}

/// guard: each act the agent would have taken that submits, merges or
/// pushes its place's branch, refused and reported, or that the program
/// gives no way to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Guarded {
    Refused { acts: Vec<String> },
    NotOffered,
}

/// What a stop-short says of the stage: it cannot go on without an
/// answer, or it found work a stage before its own must do again, which
/// sends the place back only when the kind's fix round is such a stage
/// and otherwise waits on an answer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopKind {
    #[default]
    NeedsAnswer,
    FoundWork,
}

/// An agent's word that its stage cannot deliver without something, with
/// its start's identity and secret, and whether it needs an answer or
/// found work a stage before its own must do again
/// (an-agent-stops-short-only-through-flume-with-its-starts-secret).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StopShort {
    pub identity: String,
    pub secret: Secret,
    pub words: String,
    #[serde(default)]
    pub kind: StopKind,
}

/// The agent seam. Each answer is what the agent's own record shows, and
/// an answer the record does not give is unknown, never guessed from the
/// terminal
/// (the-agent-seam-answers-from-the-programs-own-record-or-says-unknown).
/// A part the profile does not build is read by the core as
/// [`Part::read`] says, and the profile is asked nothing of it.
pub trait Agent: Send + Sync {
    /// How to start the agent with its settings and `env`, its account's
    /// variables read against the login environment, in the place under
    /// its identity and secret, the prompt in `prompt_args`
    /// (an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment).
    /// `folder` is the place's own folder, under which each file the
    /// command lists lies. `mode` is the value [`Agent::mode`] mapped,
    /// passed as its program's setting, and nothing is passed when it is
    /// none. `settings.model` is the agent's entry, a name [`Agent::model`]
    /// took, given whole, passed as its profile gives its program a model,
    /// and nothing is passed when it is none. `settings.effort` is the
    /// agent's entry, a word [`Agent::effort`] took, given whole, passed as
    /// its profile gives its program an effort, and nothing is passed when
    /// it is none. `standing` is the start's standing prompt, its layers
    /// joined by the core, the settings' instructions its last, so a
    /// profile that builds [`Part::Instructions`] passes it whole by its
    /// program's own way and `settings.instructions` in no other, and
    /// nothing is passed when it is none. One that does not build the part
    /// is given none
    /// (an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order).
    /// `own` is its program's own settings as the layers
    /// resolved them, its program's alone and taken by [`Agent::own`],
    /// passed its program's way, and nothing is passed when they are
    /// empty. `holds` is what [`Agent::holds`] found for the start. `resume` is the session the start resumes, which
    /// [`Agent::carry`] answered yes with, so a profile that answers no
    /// yes is never given one. What the start carries by a file, such as
    /// a standing prompt no terminal can type as an argument, is written
    /// beside its record in `folder`.
    #[allow(clippy::too_many_arguments)]
    fn command(
        &self,
        folder: &str,
        settings: &crate::Settings,
        standing: Option<&str>,
        mode: Option<&str>,
        own: &BTreeMap<String, serde_json::Value>,
        holds: &crate::Held,
        resume: Option<&str>,
        env: &BTreeMap<String, String>,
        place: &crate::PlaceRef,
        identity: &Identity,
        secret: &Secret,
        prompt: &str,
    ) -> AgentCommand;

    /// What a session started in `place` under `env` holds of `contents`,
    /// asked before anything opens, or why the start is refused: each thing
    /// that was named with its layer, and what was not found, and no value
    /// of a variable. By default each named thing is not passed, for a
    /// program that flume gives no list. It reads only, so it is safe to ask
    /// at every claim (every-act-of-flume-is-safe-to-repeat,
    /// a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    fn holds(
        &self,
        _place: &crate::PlaceRef,
        _env: &BTreeMap<String, String>,
        contents: &crate::Contents,
    ) -> Result<crate::Held, String> {
        Ok(crate::Held::not_passed(contents))
    }

    /// What its program does with the notes that it saves by itself, and
    /// whether `command` starts it as the settings' `memories` says. By
    /// default flume knows no way
    /// (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
    fn memories(&self) -> crate::MemoriesWay {
        crate::MemoriesWay::NotPassed
    }

    /// Whether the agent under `agent` has said it started under its
    /// start's identity, with flume's guard and stop check in force, read
    /// from its record in the place's own `folder`
    /// (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it).
    fn started(&self, folder: &str, agent: &Identity) -> Reading;

    /// Whether the agent under `agent` received `text` as a prompt, read
    /// from its record in the place's own `folder`.
    fn received(&self, folder: &str, agent: &Identity, text: &str) -> Received;

    /// Whether it waits on a question it put to a person.
    fn asking(&self, folder: &str, agent: &Identity) -> Reading;

    /// Whether own work it started still runs.
    fn own_work(&self, folder: &str, agent: &Identity) -> Reading;

    /// Each task of the own work it started that still runs, as its own
    /// record names it; none by default, so a profile that names no task,
    /// or reads own work from the terminal, gives none. The core asks only
    /// where the profile builds own work and reads it running
    /// (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said).
    fn own_tasks(&self, _folder: &str, _agent: &Identity) -> Vec<OwnTask> {
        vec![]
    }

    /// The agent's last words as its own record holds them, which a stuck,
    /// lost or never-begun end carries; none when the record holds none
    /// or cannot be read.
    fn last_words(&self, folder: &str, agent: &Identity) -> Option<String>;

    /// The parts of the seam the profile builds for its program from the
    /// program's own record, every other degraded and read as
    /// [`Part::read`] says; none by default, so a profile that declares
    /// nothing shows every part degraded and none is read as built
    /// (flume-runs-every-program-its-terminal-can-start-under-a-profile).
    /// Whether it offers send-back, on-quiet and deliver, reports windows
    /// and reads its mode back is read from them, and each answer of a
    /// part it does not build is the lesser one where it is asked.
    fn parts(&self) -> Parts {
        Parts::none()
    }

    /// Whether the agent's own record shows that its latest turn stopped
    /// at its account's usage limit, and the reset it names, read in the
    /// place's own `folder`; a turn that a later prompt began reads no.
    /// Unknown by default, for a program whose record says nothing of
    /// one. flume asks no program or its maker whether a limit has reset.
    fn spent(&self, _folder: &str, _agent: &Identity) -> Spent {
        Spent::Unknown
    }

    /// How the agent's latest turn stands in its own record, read in the
    /// place's own `folder`. Unknown by default, for a program whose record
    /// says nothing of its turns
    /// (the-agent-seam-answers-from-the-programs-own-record-or-says-unknown).
    fn turn(&self, _folder: &str, _agent: &Identity) -> TurnRead {
        TurnRead::Unknown
    }

    /// The usage windows the agent's program last reported for the
    /// account it runs under, read in the place's own `folder` as `spent`
    /// is, with when flume's own part of the program took them and the
    /// session they came from; none yet, or unknown
    /// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
    /// Unknown by default, for a program whose profile builds no such
    /// part, which is degraded there: its accounts have no reading. flume
    /// asks no program or its maker, reads no sign-in and fetches nothing.
    fn windows(&self, _folder: &str, _agent: &Identity) -> Windows {
        Windows::Unknown
    }

    /// Whether the profile builds the windows' part, so its accounts can
    /// have a reading, read from its [`Agent::parts`].
    fn reports_windows(&self) -> Offered {
        self.parts().offered(Part::Windows)
    }

    /// Whether its program can carry the conversation of `earlier`, the
    /// start whose agent stopped at its account's usage limit or a
    /// conversation's start reported lost, read in the place's own
    /// `folder`, to the account whose environment is `env`, an empty one
    /// when the stage's stream has no pool, so the login environment's,
    /// each value read against the login environment, with the session the
    /// next start resumes, or why not, naming a variable and never its
    /// value. Not offered by default, for a program that carries none. It
    /// reads only, so it is safe to ask at every claim
    /// (every-act-of-flume-is-safe-to-repeat).
    fn carry(&self, _folder: &str, _earlier: &Identity, _env: &BTreeMap<String, String>) -> Carry {
        Carry::NotOffered
    }

    /// Whether a process of the host runs the conversation of `start`, the
    /// start whose conversation a start would carry or a lost
    /// conversation's start, read in the place's own `folder`, under each
    /// of `envs`, the environments of the accounts the host's configuration
    /// declares for its program, the login environment's among them as an
    /// empty one, and under whatever environment a process runs it: each
    /// process by its id and when it started, none, or unknown with what
    /// could not be read, naming a variable and never its value or a
    /// path. Unknown by default, saying its profile reads no running
    /// session, so a program whose profile cannot read one never carries a
    /// conversation beside a process that runs it. It reads only, so it is
    /// safe to ask at every settle (every-act-of-flume-is-safe-to-repeat).
    fn live(&self, _folder: &str, _start: &Identity, _envs: &[BTreeMap<String, String>]) -> Live {
        Live::Unknown {
            what: READS_NO_SESSION.to_string(),
        }
    }

    /// How the agent under `agent` began otherwise than its start
    /// recorded, as its own record in the place's own `folder` holds its
    /// word, its word that it started or, when its program names its mode
    /// only with a prompt, its word at its start's first prompt. None when
    /// it began as recorded, has said nothing yet, or the program checks
    /// nothing at its start.
    fn started_without(&self, _folder: &str, _agent: &Identity) -> Option<Unsettled> {
        None
    }

    /// The conversation the agent under `agent` runs, by its program's own
    /// id, as its word that it started names it in its own record in the
    /// place's own `folder`: none when it has said nothing yet, or its
    /// profile reads none, so a start's span names none. None by
    /// default.
    fn conversation(&self, _folder: &str, _agent: &Identity) -> Option<String> {
        None
    }

    /// The value of its program's own that `entry` maps to, which its
    /// command passes, or words naming the mode when its program has no
    /// setting that means it, never read wider or narrower
    /// (an-agents-mode-is-one-of-flumes-four-or-its-programs-own-mapped-exactly).
    /// Every entry is refused by default, since a profile that maps no
    /// mode refuses one.
    fn mode(&self, entry: &crate::ModeEntry) -> Result<String, String> {
        Err(format!(
            "its agent profile maps no mode, `{entry}` among them"
        ))
    }

    /// Whether the agent's program takes `name` as its model, which its
    /// command passes as written; words naming the program where its
    /// profile names no way to give one
    /// (a-model-and-an-effort-are-the-programs-own-words-passed-as-written).
    /// Every name is refused by default, in [`no_model`]'s words, since a
    /// profile that names no way to give a model refuses one.
    fn model(&self, name: &str) -> Result<(), String> {
        Err(no_model(name))
    }

    /// The terminal's kind for the agent's program, by which a terminal
    /// that starts a known agent program names it and is asked whether it
    /// starts it; none by default, so nothing is asked.
    fn kind(&self) -> Option<&str> {
        None
    }

    /// Whether the agent's program takes `word` as its effort, which its
    /// command passes as written; words naming the effort, the program
    /// and the words it takes when it does not
    /// (a-model-and-an-effort-are-the-programs-own-words-passed-as-written).
    /// Every word is refused by default, in [`no_effort`]'s words, since a
    /// profile that names no way to give an effort refuses one.
    fn effort(&self, word: &str) -> Result<(), String> {
        Err(no_effort(word))
    }

    /// The variable of the agent's environment its program reads over the
    /// effort its command passes, which status names when an account's
    /// environment sets it, never its value; none by default.
    fn effort_variable(&self) -> Option<&'static str> {
        None
    }

    /// The variable of an account's environment whose value is its
    /// program's configuration home, the folder the program keeps its
    /// settings in under that account, which status gives with the
    /// account's variables read against the host user's login environment
    /// as a start reads them, and no other value of them
    /// (status-names-each-accounts-configuration-home). None by default,
    /// so a profile that names none gives its accounts no home.
    fn home_variable(&self) -> Option<&'static str> {
        None
    }

    /// Whether the program's word at its start, its word that it started
    /// or at its start's first prompt, names the mode it began in, so its
    /// start is compared with the mode it asked, read from its
    /// [`Agent::parts`].
    fn mode_read_back(&self) -> Offered {
        self.parts().offered(Part::Mode)
    }

    /// Each key of its program's settings that another of flume's
    /// settings or the account owns, with its owner, which the core
    /// refuses when a table gives it and leaves out of a named file; none
    /// by default.
    fn reserved(&self) -> Vec<Reserved> {
        vec![]
    }

    /// What to write in the place of the reserved `key`, given as `value`,
    /// where another key of flume's says the same: one line and its table.
    fn instead(&self, _key: &str, _value: &serde_json::Value) -> Option<String> {
        None
    }

    /// Whether the profile passes `given`, its program's own settings as
    /// the layers resolved them, or words saying its program gives no way
    /// (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key).
    /// An empty entry is always taken, and every other is refused by
    /// default, in [`NO_OWN`]'s words, as a profile that maps no mode
    /// refuses one.
    fn own(&self, given: &BTreeMap<String, serde_json::Value>) -> Result<(), String> {
        if given.is_empty() {
            Ok(())
        } else {
            Err(NO_OWN.into())
        }
    }

    /// The variables the agent program keeps from every process it
    /// starts, its hooks among them, whatever gives them: its word that it
    /// started cannot show them, so no start's record names them; none by
    /// default.
    fn withheld(&self) -> Vec<String> {
        vec![]
    }

    /// What the agent's own record says of its start that no reading
    /// answers and status reports with the agent, such as the agent
    /// program's part of flume being of another version than the one
    /// that started it; none by default.
    fn notes(&self, _folder: &str, _agent: &Identity) -> Vec<String> {
        vec![]
    }

    /// The one way the agent tells flume it stops short, filled in for
    /// its place and stage, as its prompt gives it
    /// (each-prompt-gives-its-agent-the-one-way-to-stop-short). It is the
    /// same for every start of the stage, naming nothing of `agent` that
    /// differs between starts, so a repetition's prompt matches the one
    /// before it up to its group
    /// (a-repetitions-prompt-differs-from-the-others-only-in-its-last-parts).
    fn stop_short(&self, agent: &Identity) -> String;

    /// How the way to stop short names the role its words are for, one
    /// of the names its prompt lists after these words, a role of the
    /// place's own stream by the role alone and any other stream's by its
    /// address: the same for every start.
    fn stop_short_to(&self) -> String;

    /// Whether the program lets flume keep an agent about to go quiet at
    /// work, with words naming its deliverable
    /// (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said),
    /// read from its [`Agent::parts`].
    fn send_back(&self) -> Offered {
        self.parts().offered(Part::SendBack)
    }

    /// Each act the agent would have taken that submits, merges or pushes
    /// its place's branch, refused and reported
    /// (an-agent-never-submits-merges-or-pushes-and-flume-refuses-each-try).
    fn guard(&self, folder: &str, agent: &Identity) -> Guarded;

    /// Whether the program tells flume at once each time the agent goes
    /// quiet, so that flume settles its place, read from its
    /// [`Agent::parts`].
    fn on_quiet(&self) -> Offered {
        self.parts().offered(Part::OnQuiet)
    }

    /// Posts `line`, one line of text, to the live agent `agent` through
    /// the channel its program gives, read from the program's own record in
    /// the place's own `folder`: posted once the channel took it, or not
    /// reached, with why, within a bound of the profile's own. It types
    /// nothing into the agent's terminal, and says nothing of whether the
    /// agent read the line. By default the program gives no channel
    /// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
    fn post(&self, _folder: &str, _agent: &Identity, _line: &str) -> Posted {
        Posted::NotReached {
            why: NO_CHANNEL.into(),
        }
    }

    /// Whether the session of the live agent `agent` has told of the channel
    /// that its program gives, by its record in the place's own `folder`, so
    /// that [`Agent::post`] can reach it. Not by default.
    fn posts(&self, _folder: &str, _agent: &Identity) -> bool {
        false
    }

    /// Whether the agent under `agent` took `text`, which [`Agent::post`]
    /// gave its channel at `since` or later, read from the program's own
    /// record. By default nothing reads it.
    fn took(
        &self,
        _folder: &str,
        _agent: &Identity,
        _text: &str,
        _since: crate::Seconds,
    ) -> Received {
        Received::Unknown
    }

    /// The key that `text` has as a prompt of the agent, typed by whomever,
    /// as [`PromptHeld::key`] gives it; none for a program whose prompts
    /// flume does not read
    /// (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
    fn prompt_key(&self, _text: &str) -> Option<String> {
        None
    }

    /// Each prompt that the session of `agent` took, in the order in which
    /// the program's own record holds them, those from before a resume among
    /// them; none where the record cannot be read, or the profile reads none
    /// (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
    fn prompts(&self, _folder: &str, _agent: &Identity) -> Option<Vec<PromptHeld>> {
        None
    }
}
