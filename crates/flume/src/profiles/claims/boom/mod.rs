//! The claims profile over boom, every command and field it reads checked
//! against the boom the tree pins, 0.51.0
//! (a-stage-that-proposes-waits-on-the-persons-round-in-boom,
//! flume-reads-a-proposing-stages-round-at-each-settle-through-its-claims-seam).
//!
//! It runs `boom` as `PATH` finds it, a short process each call, its
//! standard input closed, with no terminal session's variables and none
//! of the variables a launcher names boom's repository and drive by, so
//! the folder and `--drive` alone decide them. Every call names the
//! place's drive with the global `--drive`, so it reads the store the
//! stage's agent proposed to (a-places-drive-is-the-one-its-launch-names).
//!
//! - The id of a place's claims is boom's correlation id, which an agent
//!   gets in `BOOM_CORRELATION` and boom writes on each version that it
//!   proposes
//!   (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).
//!   For a boom that takes none, the id makes the origin
//!   `elaboration:<repository>/<id>`, `<repository>` the `repository` of
//!   `boom --drive <drive> query --json`'s `boom-query/3` answer, run in the
//!   repository's folder, so Boom alone maps a folder's remote to its
//!   repository. A process asks that once of each build of boom for each
//!   folder and drive. boom serves a folder where it answers so. Before
//!   a launch asks it, flume reads boom's version from boom's package, the
//!   `boom.version` beside the `boom` it runs, resolved on the call's
//!   `PATH` and through every link
//!   (`a-tool-reads-its-version-from-the-package-that-installed-it`), and
//!   asks boom no `--version` where that names a version; else it reads a
//!   `boom --version` line `boom <version>`, as a boom of a release before
//!   its own versioning by its package gives. Each is read as
//!   weir-resident reads a version, a SemVer version with no build
//!   metadata, a prerelease among them. It refuses a boom older than
//!   [`least_version`] by SemVer precedence, the first that gives `boom
//!   wait`, or one that names no version, naming what it found and the
//!   version it needs.
//! - What names a place's versions is one of two things, and
//!   [`Boom::named_by`] alone decides which, for each call that looks for
//!   them. A boom whose `boom wait --help` names `--correlation` names each
//!   version by the correlation id of its agent's `BOOM_CORRELATION`, and
//!   refuses an elaboration's `--origin` beside it: flume reads by the id,
//!   and by the origin too, for a place that began under an older boom. An
//!   older boom knows no id, and flume reads by the origin alone. The help is
//!   read once for each build of boom, and it writes nothing
//!   (a-version-names-the-intents-it-serves-beside-its-correlation-id).
//! - The round is `boom --drive <drive> wait --origin <origin> --timeout
//!   0s --json`, or the same with `--correlation <id>`, which reads the
//!   store once: exit 0, 3 and 4 with a
//!   `boom-wait/1` answer end the round accepted, sent back and dropped,
//!   with its acts and their notes; exit 5 with `boom-wait/1` waits, on the
//!   versions it gives; any other exit or answer, `boom-not-run/1` with
//!   exit 3 among them, is a read that could not run, in boom's words. Of
//!   two reads, a round goes on while a version of either waits, and else
//!   the last round that ended counts ([`Boom::joined`]).
//! - The round on one version is `boom --drive <drive> wait --timeout 0s
//!   --json -- <version>`, read as the round on an origin is. It gives the act
//!   that decided the version also while others of its origin wait.
//! - Whether a person wrote a note on a version, sent or not, is the `notes`
//!   of its `boom show --json`. An answer without that field counts as noted.
//! - A version is withdrawn by two calls run in no folder
//!   (the-author-of-a-proposal-withdraws-it). `boom --drive <drive> show
//!   --json -- <version>` gives its `status` and its `proposer`. One whose
//!   status is not `proposed` is closed, and one that a person proposed is
//!   theirs, so neither is withdrawn. `boom --drive <drive> withdraw
//!   --reason=<reason> --provenance=<provenance> --json -- <version>` then
//!   withdraws it under the provenance that proposed it. Where boom does
//!   not exit 0, the version is read once more, since a person can answer
//!   it in between.
//! - The sends are `boom --drive <drive> sends --after <after> --json`,
//!   run in no folder, which reads the store once and writes nothing
//!   (a-reader-keeps-its-own-position): exit 0 with a `boom-sends/1`
//!   answer gives its `head` as the last entry and each send and note, a
//!   note's origin the `reference` of its `elaboration`, else its
//!   `correlation`, or none where both are null or missing; any other exit
//!   or answer, `boom-refused/1` and
//!   `boom-not-run/1` among them, is a read that could not run, in boom's
//!   words. It reads no `boom --version`: a host has an origin to read the
//!   sends of only after a launch, which read it.
//! - An intent is read by two calls run in no folder, which write
//!   nothing. `boom --drive <drive> intents --json` lists the store's
//!   intents, `boom-intents/1`: a name it does not list is no intent, told
//!   so with no reading of a refusal's words. `boom --drive <drive> intent
//!   show --json -- <name>` gives the one listed, `boom-intent/1`: its
//!   words are the subject of the version that its `words` name, a blank
//!   line and its body, and its claims those whose `status` is `accepted`.
//!   Any other exit or answer is a read that could not run, in boom's
//!   words, a boom of a release before intents among them. boom keeps no
//!   signals of an intent, so the words are the intent's alone
//!   (an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again).
//! - The kinds of claims are Boom's seven.
//! - The files that move with a drive's store are its log's,
//!   `boom/stores/boom_<drive>/eventlog.db` under `$XDG_DATA_HOME`, else
//!   under `~/.local/share`, and the write-ahead file beside it. An entry
//!   writes the log, and no read of boom's does.
//!
//! It starts its process as every profile of flume's does today, outside
//! weir-resident's child call, and the process ends before the call
//! returns, within 30 seconds (each-process-a-tool-starts-goes-through-weir-residents-child-call).

use crate::host::process::{run_bounded_read, Bounded};
use crate::version::Version;
use flume_seams::doors;
use flume_seams::{
    ClaimStore, IntentRead, IntentWords, NotesSent, RoundAct, RoundEnd, RoundNote, RoundRead,
    SelectedWords, SendsRead, SentNote, VersionWithdrawal,
};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

/// Whether each build of boom that this process asked takes a correlation
/// id, by [`BoomRuns::build`]. A profile is made for each use of it, so the
/// answer is the process's.
static TAKES_CORRELATION: Mutex<BTreeMap<String, bool>> = Mutex::new(BTreeMap::new());

/// The repository that a build of boom found for a folder on a drive, asked
/// once by this process, since each read of a round needs its origin.
static REPOSITORIES: Mutex<BTreeMap<(String, String, String), String>> =
    Mutex::new(BTreeMap::new());

/// The profile's name in a repository's binding, `claims`.
pub const NAME: &str = "boom";

/// The first boom version that gives `boom wait`.
pub fn least_version() -> Version {
    Version::new(0, 38, 0)
}

/// The kinds of claims Boom keeps.
pub const KINDS: [&str; 7] = [
    "invariant",
    "decision",
    "assumption",
    "term",
    "context",
    "narrative",
    "outline",
];

/// The variables boom reads a launcher's repository, drive and correlation
/// id from, which would take the place of the folder's repository and of
/// `--drive`, and would name the caller's own work.
const LAUNCHERS: [&str; 3] = ["BOOM_REPOSITORY", "BOOM_DRIVE", CORRELATION_VARIABLE];

/// The variable boom reads the correlation id of each version that it
/// proposes from
/// (a-version-carries-the-correlation-id-of-the-place-that-proposed-it).
pub const CORRELATION_VARIABLE: &str = "BOOM_CORRELATION";

/// The variables a multiplexer's session is named by.
fn a_session(name: &str) -> bool {
    name.starts_with("HERDR_")
        || name.starts_with("REX_")
        || name.starts_with("ZELLIJ")
        || name == "TMUX"
        || name == "TMUX_PANE"
}

/// One call of boom's: the program, the folder it runs in where it needs
/// one, its arguments, and each variable set over the command's own
/// environment, or left out where none.
#[derive(Clone, Copy, Debug)]
pub struct BoomCall<'a> {
    pub program: &'a Path,
    pub dir: Option<&'a Path>,
    pub args: &'a [&'a str],
    pub env: &'a [(String, Option<String>)],
}

/// How the profile runs a call of boom's: as a process of its program for
/// flume's binary ([`Process`]), or as a test's recorded answers; its exit
/// code, none where a signal ended it, its output and its errors, or why
/// it could not run. It also gives the version of the boom a call would
/// run, as boom's package names it beside boom, none where it names none
/// (`a-tool-reads-its-version-from-the-package-that-installed-it`).
pub trait BoomRuns: Send + Sync + std::fmt::Debug {
    fn run(&self, call: &BoomCall<'_>) -> Result<(Option<i32>, String, String), String>;
    fn version(&self, call: &BoomCall<'_>) -> Option<String>;

    /// What tells the build of the boom that a call would run from every
    /// other, one put in its place among them; none where nothing does.
    fn build(&self, _call: &BoomCall<'_>) -> Option<String> {
        None
    }
}

/// The program that `call` runs: as named where it names a folder, else the
/// first executable of its name on the call's `PATH`, which the call's
/// variables set over the command's own as its process finds it.
fn program_of(call: &BoomCall<'_>) -> Option<PathBuf> {
    if call.program.components().count() > 1 {
        return Some(match call.dir {
            Some(dir) => dir.join(call.program),
            None => call.program.to_path_buf(),
        });
    }
    let path = match call.env.iter().rev().find(|(name, _)| name == "PATH") {
        Some((_, value)) => value.clone().map(std::ffi::OsString::from)?,
        None => std::env::var_os("PATH")?,
    };
    std::env::split_paths(&path)
        .map(|folder| folder.join(call.program))
        .find(|candidate| {
            use std::os::unix::fs::PermissionsExt;
            std::fs::metadata(candidate)
                .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        })
}

/// boom run as a process of its program, its standard input closed, with
/// the call's variables over the command's own environment, and neither a
/// terminal session's variables nor a launcher's.
///
/// boom asks its host, which can take the connection and stay silent. So each
/// run ends within `bound`, with its process group
/// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
#[derive(Clone, Copy, Debug)]
pub struct Process {
    pub bound: Duration,
}

impl Default for Process {
    fn default() -> Process {
        Process { bound: RUN_BOUND }
    }
}

/// How long one run of boom has, as a command of a stage's context has.
const RUN_BOUND: Duration = Duration::from_secs(30);

impl BoomRuns for Process {
    fn run(&self, call: &BoomCall<'_>) -> Result<(Option<i32>, String, String), String> {
        let mut command = Command::new(call.program);
        command.args(call.args);
        if let Some(dir) = call.dir {
            command.current_dir(dir);
        }
        for (name, value) in call.env {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        let given = call.env.iter().map(|(name, _)| name.clone());
        for name in std::env::vars_os()
            .map(|(name, _)| name.to_string_lossy().into_owned())
            .chain(given)
        {
            if a_session(&name) || LAUNCHERS.contains(&name.as_str()) {
                command.env_remove(&name);
            }
        }
        let ran = run_bounded_read(command, self.bound)
            .map_err(|error| format!("boom could not be run: {error}"))?;
        match ran {
            (Bounded::Exited { code, errors, .. }, output) => {
                Ok((code, output.unwrap_or_default(), errors))
            }
            (Bounded::Unanswered, _) => Err(format!(
                "boom did not answer within {} s, and flume ended it",
                self.bound.as_secs()
            )),
        }
    }

    /// The `boom.version` beside the program the call runs, resolved through
    /// every link ([`crate::version::beside`]).
    fn version(&self, call: &BoomCall<'_>) -> Option<String> {
        crate::version::beside(&program_of(call)?, "boom")
    }

    /// The program's file, resolved through every link, with its length and
    /// when it was written.
    fn build(&self, call: &BoomCall<'_>) -> Option<String> {
        let program = std::fs::canonicalize(program_of(call)?).ok()?;
        let meta = std::fs::metadata(&program).ok()?;
        let written = meta.modified().ok()?;
        Some(format!("{} {} {written:?}", program.display(), meta.len()))
    }
}

/// The claim store through boom.
#[derive(Clone, Debug)]
pub struct Boom {
    program: PathBuf,
    env: Vec<(String, Option<String>)>,
    runs: Arc<dyn BoomRuns>,
}

impl Default for Boom {
    fn default() -> Self {
        Boom::new()
    }
}

impl Boom {
    /// boom as `PATH` finds it.
    pub fn new() -> Boom {
        Boom {
            program: "boom".into(),
            env: vec![],
            runs: Arc::new(Process::default()),
        }
    }

    /// Its calls of boom run by `runs`, in place of a process of its
    /// program.
    pub fn with_runs(mut self, runs: Arc<dyn BoomRuns>) -> Boom {
        self.runs = runs;
        self
    }

    /// boom run with `name` set to `value`, or left out where none, over
    /// the command's own environment.
    pub fn with_env(mut self, name: &str, value: Option<&str>) -> Boom {
        self.env.push((name.to_string(), value.map(str::to_string)));
        self
    }

    /// boom run in `dir`, where given, with `args`: its exit code, its
    /// output and its errors, or why it could not run.
    fn run(
        &self,
        dir: Option<&Path>,
        args: &[&str],
    ) -> Result<(Option<i32>, String, String), String> {
        self.runs.run(&BoomCall {
            program: &self.program,
            dir,
            args,
            env: &self.env,
        })
    }

    /// None where the boom run in `dir` is [`least_version`] or later, by
    /// SemVer precedence, else the words a refusal gives, naming what it
    /// found and the version flume needs. boom's version is its package's
    /// where that names a version, and boom is asked no `--version` then;
    /// else it is the version a `boom --version` line names; else boom
    /// names none, each read by [`Version::parse`]
    /// (`a-tool-reads-its-version-from-the-package-that-installed-it`).
    fn too_old(&self, dir: &Path) -> Option<String> {
        let least = least_version();
        let needed =
            format!("flume needs boom {least} or later, the first release that gives boom wait");
        let packaged = self.runs.version(&BoomCall {
            program: &self.program,
            dir: Some(dir),
            args: &[],
            env: &self.env,
        });
        if let Some(version) = packaged {
            if let Some(named) = Version::parse(version.trim()) {
                return (named < least)
                    .then(|| format!("boom {version} gives no boom wait; {needed}"));
            }
        }
        let found = match self.run(Some(dir), &["--version"]) {
            Err(why) => return Some(format!("{why}; {needed}")),
            Ok((Some(0), stdout, _)) => {
                stdout.lines().next().unwrap_or_default().trim().to_string()
            }
            Ok((code, stdout, stderr)) => {
                return Some(format!(
                    "boom --version {}: {}; {needed}",
                    exited(code),
                    words_of(&stdout, &stderr)
                ))
            }
        };
        match version_of(&found) {
            Some(named) if named >= least => None,
            Some(named) => Some(format!("boom {named} gives no boom wait; {needed}")),
            None => Some(format!(
                "boom names no version: no boom.version is beside it, and boom --version names no version: {found:?}; {needed}"
            )),
        }
    }
}

/// The version a `boom --version` line names: exactly `boom` and one word
/// that [`Version::parse`] takes.
fn version_of(line: &str) -> Option<Version> {
    let mut words = line.split_whitespace();
    let (Some("boom"), Some(version), None) = (words.next(), words.next(), words.next()) else {
        return None;
    };
    Version::parse(version)
}

/// Whether `name` is of the form an elaboration's name takes: lowercase
/// letters, digits and hyphens, beginning and ending with a letter or a
/// digit.
fn an_elaborations_name(name: &str) -> bool {
    let edge = |byte: Option<&u8>| {
        byte.is_some_and(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
    };
    edge(name.as_bytes().first())
        && edge(name.as_bytes().last())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// How a process ended, in words.
fn exited(code: Option<i32>) -> String {
    match code {
        Some(code) => format!("exited {code}"),
        None => "was ended by a signal".into(),
    }
}

/// The words boom gave: a `boom-refused/1` or `boom-not-run/1` answer's
/// reason where it printed one, else its errors, else its output.
fn words_of(stdout: &str, stderr: &str) -> String {
    reason_of(stdout)
        .or_else(|| {
            Some(stderr.trim())
                .filter(|said| !said.is_empty())
                .map(str::to_string)
        })
        .unwrap_or_else(|| stdout.trim().to_string())
}

/// The reason of a `boom-refused/1` or `boom-not-run/1` answer, where
/// `stdout` is one.
fn reason_of(stdout: &str) -> Option<String> {
    let answer = serde_json::from_str::<serde_json::Value>(stdout.trim()).ok()?;
    ["refused", "not_run"].iter().find_map(|key| {
        answer
            .get(key)
            .and_then(|said| said.get("reason"))
            .and_then(serde_json::Value::as_str)
            .map(str::to_string)
    })
}

/// `boom-query/3`, the one field the profile reads.
#[derive(Deserialize)]
struct Queried {
    format: String,
    repository: String,
}

/// `boom-wait/1`, the fields the profile reads.
#[derive(Deserialize)]
struct Waited {
    format: String,
    ended: Option<String>,
    #[serde(default)]
    acts: Vec<Act>,
    #[serde(default)]
    waiting: Vec<String>,
}

#[derive(Deserialize)]
struct Act {
    act: String,
    entry: u64,
    person: Option<String>,
    at: u64,
    reason: Option<String>,
    #[serde(default)]
    versions: Vec<String>,
    #[serde(default)]
    notes: Vec<Note>,
}

#[derive(Deserialize)]
struct Note {
    note: String,
    claim: String,
    version: String,
    paragraph: u64,
    words: String,
    selected: Option<Selected>,
}

#[derive(Deserialize)]
struct Selected {
    words: String,
    before: String,
    after: String,
}

impl From<Selected> for SelectedWords {
    fn from(selected: Selected) -> SelectedWords {
        SelectedWords {
            words: selected.words,
            before: selected.before,
            after: selected.after,
        }
    }
}

/// `boom-sends/1`, the fields the profile reads.
#[derive(Deserialize)]
struct SendsAnswer {
    format: String,
    head: u64,
    sends: Vec<SendAnswer>,
}

#[derive(Deserialize)]
struct SendAnswer {
    entry: u64,
    person: String,
    at: u64,
    notes: Vec<SentNoteAnswer>,
}

#[derive(Deserialize)]
struct SentNoteAnswer {
    note: String,
    claim: String,
    version: String,
    paragraph: u64,
    selected: Option<Selected>,
    words: String,
    person: String,
    elaboration: Option<Elaboration>,
    /// The correlation id of the note's version, which an older boom gives
    /// no field of.
    #[serde(default)]
    correlation: Option<String>,
}

/// The elaboration a sent note's version came from: the one field the
/// profile reads, its reference, which is the origin as the profile names
/// it.
#[derive(Deserialize)]
struct Elaboration {
    reference: String,
}

impl From<SendAnswer> for NotesSent {
    fn from(send: SendAnswer) -> NotesSent {
        NotesSent {
            entry: send.entry,
            person: doors::person(&send.person),
            at: send.at,
            notes: send
                .notes
                .into_iter()
                .map(|note| SentNote {
                    name: note.note,
                    claim: note.claim,
                    version: note.version,
                    paragraph: note.paragraph,
                    words: note.words,
                    person: doors::person(&note.person),
                    selected: note.selected.map(SelectedWords::from),
                    origin: note
                        .elaboration
                        .map(|elaboration| elaboration.reference)
                        .or(note.correlation),
                })
                .collect(),
        }
    }
}

/// The sends a `boom sends` that exited `code` with `stdout` gives: each
/// send and the last entry on exit 0 with a `boom-sends/1` answer, and
/// else a read that could not run, in boom's words.
fn sends_of(code: Option<i32>, stdout: &str, stderr: &str) -> SendsRead {
    let answer = serde_json::from_str::<SendsAnswer>(stdout.trim())
        .ok()
        .filter(|answer| answer.format == "boom-sends/1");
    match (code, answer) {
        (Some(0), Some(answer)) => SendsRead::Read {
            last: answer.head,
            sends: answer.sends.into_iter().map(NotesSent::from).collect(),
        },
        _ => SendsRead::CouldNotRead {
            reason: reason_of(stdout).unwrap_or_else(|| {
                format!("boom sends {}: {}", exited(code), words_of(stdout, stderr))
            }),
        },
    }
}

/// `boom-intents/1`, the one field the profile reads of each intent.
#[derive(Deserialize)]
struct IntentsAnswer {
    format: String,
    intents: Vec<IntentListed>,
}

#[derive(Deserialize)]
struct IntentListed {
    name: String,
}

/// `boom-intent/1`, the fields the profile reads: the version that is the
/// intent's words, none where none is accepted, each version, and each
/// claim version that names the intent.
#[derive(Deserialize)]
struct IntentAnswer {
    format: String,
    words: Option<IntentNamed>,
    versions: Vec<IntentVersion>,
    claims: Vec<IntentClaim>,
}

#[derive(Deserialize)]
struct IntentNamed {
    version: String,
}

#[derive(Deserialize)]
struct IntentVersion {
    version: String,
    subject: String,
    body: Option<String>,
}

#[derive(Deserialize)]
struct IntentClaim {
    claim: String,
    version: String,
    status: String,
}

impl From<IntentAnswer> for IntentRead {
    fn from(answer: IntentAnswer) -> IntentRead {
        let words = answer.words.and_then(|words| {
            let accepted = answer
                .versions
                .into_iter()
                .find(|version| version.version == words.version)?;
            Some(IntentWords {
                text: match accepted.body {
                    Some(body) => format!("{}\n\n{body}", accepted.subject),
                    None => accepted.subject,
                },
                version: accepted.version,
            })
        });
        let accepted = |claim: &IntentClaim| claim.status == "accepted";
        IntentRead::Read {
            words,
            claims: answer
                .claims
                .into_iter()
                .filter(accepted)
                .map(|claim| format!("{}@{}", claim.claim, claim.version))
                .collect(),
        }
    }
}

/// `boom-show/3`, the one field the profile reads of a version: the entry
/// that proposed it.
#[derive(Deserialize)]
struct ShowAnswer {
    format: String,
    proposed_in: u64,
}

/// `boom-show/3`, the fields the profile reads of a version that it
/// withdraws: its status and who proposed it.
#[derive(Deserialize)]
struct Proposed {
    format: String,
    status: String,
    proposer: Proposer,
}

/// `boom-show/3`, the notes that persons wrote on a version, sent or not;
/// none where a boom's answer has no such field.
#[derive(Deserialize)]
struct Noted {
    format: String,
    notes: Option<Vec<serde::de::IgnoredAny>>,
}

/// Who proposed a version: an agent, by its provenance, or a person.
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Proposer {
    Agent { provenance: String },
    Person(serde::de::IgnoredAny),
}

/// The answer of `boom <what>` that exited `code`: `stdout` as `T` where
/// it exited 0 and `reads` takes it, and else why the read could not run,
/// in boom's words.
fn answer_of<T: for<'a> Deserialize<'a>>(
    what: &str,
    (code, stdout, stderr): (Option<i32>, String, String),
    reads: impl Fn(&T) -> bool,
) -> Result<T, String> {
    serde_json::from_str::<T>(stdout.trim())
        .ok()
        .filter(|answer| code == Some(0) && reads(answer))
        .ok_or_else(|| {
            reason_of(&stdout).unwrap_or_else(|| {
                format!(
                    "boom {what} {}: {}",
                    exited(code),
                    words_of(&stdout, &stderr)
                )
            })
        })
}

impl From<Act> for RoundAct {
    fn from(act: Act) -> RoundAct {
        RoundAct {
            act: act.act,
            entry: act.entry,
            person: act.person,
            at: act.at,
            reason: act.reason,
            versions: act.versions,
            notes: act
                .notes
                .into_iter()
                .map(|note| RoundNote {
                    name: note.note,
                    claim: note.claim,
                    version: note.version,
                    paragraph: note.paragraph,
                    words: note.words,
                    selected: note.selected.map(SelectedWords::from),
                })
                .collect(),
        }
    }
}

/// The round a `boom wait` that exited `code` with `stdout` gives: an end
/// where its exit and its `boom-wait/1` answer agree on one, the versions
/// that wait on exit 5, and else a read that could not run.
fn round_of(code: Option<i32>, stdout: &str, stderr: &str) -> RoundRead {
    let could_not = |why: String| RoundRead::CouldNotRead { reason: why };
    let waited = serde_json::from_str::<Waited>(stdout.trim())
        .ok()
        .filter(|waited| waited.format == "boom-wait/1");
    let Some(waited) = waited else {
        return could_not(reason_of(stdout).unwrap_or_else(|| {
            format!("boom wait {}: {}", exited(code), words_of(stdout, stderr))
        }));
    };
    let end = match (code, waited.ended.as_deref()) {
        (Some(5), None) => {
            return RoundRead::Waiting {
                versions: waited.waiting,
            }
        }
        (Some(0), Some("accepted")) => RoundEnd::Accepted,
        (Some(3), Some("sent_back")) => RoundEnd::SentBack,
        (Some(4), Some("dropped")) => RoundEnd::Dropped,
        (code, ended) => {
            return could_not(format!(
                "boom wait {} with a round ended {}",
                exited(code),
                ended.unwrap_or("nowhere")
            ))
        }
    };
    RoundRead::Ended {
        end,
        acts: waited.acts.into_iter().map(RoundAct::from).collect(),
    }
}

impl Boom {
    /// The variable `name` as a process of boom's has it: as set over the
    /// command's own environment, else the command's own; none where empty.
    fn var(&self, name: &str) -> Option<std::ffi::OsString> {
        let set = self.env.iter().rev().find(|(of, _)| of == name);
        let value = match set {
            Some((_, value)) => value.clone().map(std::ffi::OsString::from),
            None => std::env::var_os(name),
        };
        value.filter(|value| !value.is_empty())
    }

    /// What tells the build of the boom that flume runs from every other.
    fn build(&self) -> Option<String> {
        self.runs.build(&BoomCall {
            program: &self.program,
            dir: None,
            args: &[],
            env: &self.env,
        })
    }

    /// The repository that boom finds for the folder `repository` on the drive
    /// `drive`, or its words where it serves none. Or why boom could not say,
    /// as a boom that could not run, or that could not open its store, says by
    /// `boom-not-run/1` or by no answer of its own.
    fn repository_of(
        &self,
        repository: &str,
        drive: &str,
    ) -> Result<Result<String, String>, String> {
        let dir = Path::new(repository);
        match self.run(Some(dir), &["--drive", drive, "query", "--json"])? {
            (Some(0), stdout, stderr) => match serde_json::from_str::<Queried>(stdout.trim()) {
                Ok(queried) if queried.format == "boom-query/3" => Ok(Ok(queried.repository)),
                _ => Err(format!(
                    "boom query gave no boom-query/3 answer: {}",
                    words_of(&stdout, &stderr)
                )),
            },
            (code, stdout, stderr) => {
                let words = words_of(&stdout, &stderr);
                match code {
                    Some(2) => Ok(Err(words)),
                    _ => Err(words),
                }
            }
        }
    }

    /// Whether the boom that flume runs takes a correlation id, as the help
    /// of `boom wait` says, asked once of each build of boom; or why it
    /// could not be asked, which is asked again.
    fn by_correlation(&self) -> Result<bool, String> {
        let args = ["wait", "--help"];
        let build = self.build();
        let asked = || {
            TAKES_CORRELATION
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
        };
        if let Some(takes) = build.as_ref().and_then(|build| asked().get(build).copied()) {
            return Ok(takes);
        }
        let (code, stdout, stderr) = self.run(None, &args)?;
        if code != Some(0) {
            return Err(format!(
                "boom wait --help {}: {}",
                exited(code),
                words_of(&stdout, &stderr)
            ));
        }
        let takes = stdout
            .split_whitespace()
            .any(|word| word == "--correlation");
        if let Some(build) = build {
            asked().insert(build, takes);
        }
        Ok(takes)
    }

    /// The option, with its value, of each call of boom that looks for the
    /// versions of the place of `origin` and `correlation`: the one place
    /// that decides it. An `origin` that is the id itself names none, so an
    /// older boom is asked nothing of it.
    fn named_by<'a>(
        &self,
        origin: &'a str,
        correlation: Option<&'a str>,
    ) -> Result<Vec<[&'a str; 2]>, String> {
        let by_origin = (correlation != Some(origin)).then_some(["--origin", origin]);
        let by_id = match correlation {
            Some(id) if self.by_correlation()? => Some(["--correlation", id]),
            _ => None,
        };
        Ok(by_id.into_iter().chain(by_origin).collect())
    }

    /// The round of one place whose versions two reads give, each its own
    /// part. It goes on while a version of either waits. Where both ended,
    /// it is the one that ended last, with the acts of the other where that
    /// went on into it: where its newest act came after the first of the last
    /// one's versions was proposed.
    fn joined(&self, one: RoundRead, other: RoundRead, drive: &str) -> RoundRead {
        let (one, other) = match (one, other) {
            (RoundRead::CouldNotRead { reason }, _) | (_, RoundRead::CouldNotRead { reason }) => {
                return RoundRead::CouldNotRead { reason }
            }
            (RoundRead::Waiting { mut versions }, RoundRead::Waiting { versions: more }) => {
                versions.extend(more);
                return RoundRead::Waiting { versions };
            }
            (RoundRead::Waiting { versions }, ended) | (ended, RoundRead::Waiting { versions }) => {
                return match versions.is_empty() {
                    true => ended,
                    false => RoundRead::Waiting { versions },
                };
            }
            (
                RoundRead::Ended { end, acts },
                RoundRead::Ended {
                    end: of,
                    acts: more,
                },
            ) => ((end, acts), (of, more)),
        };
        let newest = |acts: &[RoundAct]| acts.iter().map(|act| act.entry).max();
        let (last, before) = match newest(&one.1) >= newest(&other.1) {
            true => (one, other),
            false => (other, one),
        };
        let mut began = None;
        for version in last.1.iter().flat_map(|act| &act.versions) {
            match self.proposed_in(version, drive) {
                Ok(entry) => began = Some(began.map_or(entry, |began: u64| began.min(entry))),
                Err(reason) => return RoundRead::CouldNotRead { reason },
            }
        }
        let (end, mut acts) = last;
        if began.is_none_or(|began| newest(&before.1) < Some(began)) {
            return RoundRead::Ended { end, acts };
        }
        for act in before.1 {
            match acts.iter_mut().find(|same| same.entry == act.entry) {
                Some(same) => {
                    same.versions.extend(act.versions);
                    same.notes.extend(act.notes);
                }
                None => acts.push(act),
            }
        }
        acts.sort_by_key(|act| act.entry);
        let ends = [end, before.0];
        let end = [RoundEnd::SentBack, RoundEnd::Accepted]
            .into_iter()
            .find(|end| ends.contains(end))
            .unwrap_or(RoundEnd::Dropped);
        RoundRead::Ended { end, acts }
    }

    /// The round that the `boom wait` of `args` gives.
    fn waited(&self, args: &[&str]) -> RoundRead {
        match self.run(None, args) {
            Err(why) => RoundRead::CouldNotRead { reason: why },
            Ok((code, stdout, stderr)) => doors::round(round_of(code, &stdout, &stderr)),
        }
    }

    /// The provenance of the agent that proposed `version`, which waits on
    /// `drive`; or what keeps the version from being withdrawn.
    fn agent_of(&self, version: &str, drive: &str) -> Result<String, VersionWithdrawal> {
        let args = ["--drive", drive, "show", "--json", "--", version];
        let shown = self.run(None, &args).and_then(|ran| {
            answer_of("show", ran, |answer: &Proposed| {
                answer.format.starts_with("boom-show/")
            })
        });
        match shown {
            Err(reason) => Err(VersionWithdrawal::CouldNot { reason }),
            Ok(shown) if shown.status != "proposed" => Err(VersionWithdrawal::Closed),
            Ok(shown) => match shown.proposer {
                Proposer::Agent { provenance } => Ok(provenance),
                Proposer::Person(_) => Err(VersionWithdrawal::APersons),
            },
        }
    }
}

impl ClaimStore for Boom {
    fn files(&self, drive: &str) -> Vec<PathBuf> {
        let data = self.var("XDG_DATA_HOME").map(PathBuf::from).or_else(|| {
            self.var("HOME")
                .map(|home| Path::new(&home).join(".local/share"))
        });
        let Some(data) = data else { return vec![] };
        let store = data.join("boom/stores").join(format!("boom_{drive}"));
        ["eventlog.db", "eventlog.db-wal"]
            .map(|file| store.join(file))
            .to_vec()
    }

    fn plugin(&self) -> Option<&str> {
        Some("boom")
    }

    fn serves(&self, repository: &str, drive: &str) -> Result<(), String> {
        match self.too_old(Path::new(repository)) {
            Some(why) => Err(why),
            None => self.repository_of(repository, drive)?.map(|_| ()),
        }
    }

    /// None where boom cannot be asked too: its agent is told the origin
    /// then, which each boom takes.
    fn variables(&self, id: &str) -> BTreeMap<String, String> {
        match self.by_correlation() {
            Ok(true) => BTreeMap::from([(CORRELATION_VARIABLE.to_string(), id.to_string())]),
            _ => BTreeMap::new(),
        }
    }

    fn origin(&self, repository: &str, drive: &str, id: &str) -> Result<Option<String>, String> {
        if !an_elaborations_name(id) {
            return Err(format!(
                "the id {id} makes no origin: an elaboration's name is lowercase letters, digits and hyphens, beginning and ending with a letter or a digit"
            ));
        }
        let build = self.build();
        let asked = || REPOSITORIES.lock().unwrap_or_else(PoisonError::into_inner);
        let key = build.map(|build| (build, repository.to_string(), drive.to_string()));
        let known = key.as_ref().and_then(|key| asked().get(key).cloned());
        let named = match known {
            Some(named) => named,
            None => {
                let Ok(named) = self.repository_of(repository, drive)? else {
                    return Ok(None);
                };
                if let Some(key) = key {
                    asked().insert(key, named.clone());
                }
                named
            }
        };
        Ok(Some(format!("elaboration:{named}/{id}")))
    }

    fn round(&self, origin: &str, correlation: Option<&str>, drive: &str) -> RoundRead {
        let named_by = match self.named_by(origin, correlation) {
            Ok(named_by) => named_by,
            Err(reason) => return RoundRead::CouldNotRead { reason },
        };
        named_by
            .into_iter()
            .map(|[option, value]| {
                self.waited(&[
                    "--drive",
                    drive,
                    "wait",
                    option,
                    value,
                    "--timeout",
                    "0s",
                    "--json",
                ])
            })
            .reduce(|one, other| self.joined(one, other, drive))
            .unwrap_or(RoundRead::Waiting { versions: vec![] })
    }

    fn round_on(&self, version: &str, drive: &str) -> RoundRead {
        self.waited(&[
            "--drive",
            drive,
            "wait",
            "--timeout",
            "0s",
            "--json",
            "--",
            version,
        ])
    }

    fn proposed_in(&self, version: &str, drive: &str) -> Result<u64, String> {
        let args = ["--drive", drive, "show", "--json", "--", version];
        let shown = answer_of("show", self.run(None, &args)?, |answer: &ShowAnswer| {
            answer.format.starts_with("boom-show/")
        })?;
        Ok(shown.proposed_in)
    }

    fn withdraw(&self, version: &str, drive: &str, reason: &str) -> VersionWithdrawal {
        let provenance = match self.agent_of(version, drive) {
            Ok(provenance) => format!("--provenance={provenance}"),
            Err(kept) => return kept,
        };
        let reason = format!("--reason={reason}");
        let args = [
            "--drive",
            drive,
            "withdraw",
            &reason,
            &provenance,
            "--json",
            "--",
            version,
        ];
        let why = match self.run(None, &args) {
            Ok((Some(0), ..)) => return VersionWithdrawal::Withdrawn,
            Ok((code, stdout, stderr)) => reason_of(&stdout).unwrap_or_else(|| {
                format!(
                    "boom withdraw {}: {}",
                    exited(code),
                    words_of(&stdout, &stderr)
                )
            }),
            Err(why) => why,
        };
        match self.agent_of(version, drive) {
            Err(VersionWithdrawal::Closed) => VersionWithdrawal::Closed,
            _ => VersionWithdrawal::CouldNot { reason: why },
        }
    }

    fn noted(&self, version: &str, drive: &str) -> Result<bool, String> {
        let args = ["--drive", drive, "show", "--json", "--", version];
        let shown = answer_of("show", self.run(None, &args)?, |answer: &Noted| {
            answer.format.starts_with("boom-show/")
        })?;
        Ok(shown.notes.is_none_or(|notes| !notes.is_empty()))
    }

    fn sends(&self, drive: &str, after: u64) -> SendsRead {
        let after = after.to_string();
        let args = ["--drive", drive, "sends", "--after", &after, "--json"];
        match self.run(None, &args) {
            Err(why) => SendsRead::CouldNotRead { reason: why },
            Ok((code, stdout, stderr)) => sends_of(code, &stdout, &stderr),
        }
    }

    fn intent(&self, name: &str, drive: &str) -> IntentRead {
        let read = || {
            let listed = self.run(None, &["--drive", drive, "intents", "--json"])?;
            let listed = answer_of("intents", listed, |answer: &IntentsAnswer| {
                answer.format == "boom-intents/1"
            })?;
            if !listed.intents.iter().any(|intent| intent.name == name) {
                return Ok(IntentRead::Unknown);
            }
            let args = ["--drive", drive, "intent", "show", "--json", "--", name];
            let shown = answer_of(
                "intent show",
                self.run(None, &args)?,
                |answer: &IntentAnswer| answer.format == "boom-intent/1",
            )?;
            Ok(IntentRead::from(shown))
        };
        read().unwrap_or_else(|reason| IntentRead::CouldNotRead { reason })
    }

    fn kinds(&self) -> Vec<String> {
        KINDS.iter().map(|kind| kind.to_string()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_elaborations_name_is_lowercase_digits_and_hyphens() {
        for name in [
            "study--cache",
            "a",
            "fix--1",
            "change--a-stage-that-proposes",
        ] {
            assert!(an_elaborations_name(name), "{name}");
        }
        for name in ["", "-a", "a-", "study--cache_1", "Study", "a b", "a.b"] {
            assert!(!an_elaborations_name(name), "{name}");
        }
    }

    /// The claims-profile spec's scenario "The files of a drive's store".
    #[test]
    fn the_files_of_a_store_are_its_log_under_the_data_folder() {
        let boom = Boom::new().with_env("HOME", Some("/home/ada"));
        let under = |boom: &Boom| boom.files("d1").first().cloned();
        let log = |data: &str| Some(PathBuf::from(data).join("boom/stores/boom_d1/eventlog.db"));
        let named = boom.clone().with_env("XDG_DATA_HOME", Some("/data"));
        assert_eq!(under(&named), log("/data"));
        let unnamed = boom.with_env("XDG_DATA_HOME", None);
        assert_eq!(under(&unnamed), log("/home/ada/.local/share"));
    }

    /// A test's boom: the version its package names, and each call's
    /// arguments, each answered `boom <answered>` at `--version`.
    #[derive(Debug, Default)]
    struct Recorded {
        packaged: Option<String>,
        answered: String,
        asked: std::sync::Mutex<Vec<String>>,
    }

    impl BoomRuns for Recorded {
        fn run(&self, call: &BoomCall<'_>) -> Result<(Option<i32>, String, String), String> {
            self.asked.lock().unwrap().push(call.args.join(" "));
            Ok((Some(0), format!("{}\n", self.answered), String::new()))
        }
        fn version(&self, _: &BoomCall<'_>) -> Option<String> {
            self.packaged.clone()
        }
    }

    #[test]
    fn booms_package_names_its_version_before_boom_version() {
        // A version boom's package names is taken, and boom is asked no
        // `--version`; one it does not name leaves boom's own line, and a
        // line that names a revision is a boom of no version. Each is read
        // as weir-resident reads a version, and compared with 0.38.0 by
        // SemVer precedence, a prerelease below its release
        // (a-tool-reads-its-version-from-the-package-that-installed-it;
        // the claims-profile spec's "A boom of a prerelease").
        let revision = "boom revision 0123456789abcdef0123456789abcdef01234567, built by rustc 1.91.0 for aarch64-apple-darwin";
        let cases = [
            (Some("0.40.0"), revision, None, 0),
            (Some("0.40.0-pre.1"), revision, None, 0),
            (
                Some("0.37.0"),
                revision,
                Some("boom 0.37.0 gives no boom wait"),
                0,
            ),
            (
                Some("0.38.0-pre.1"),
                revision,
                Some("boom 0.38.0-pre.1 gives no boom wait"),
                0,
            ),
            (
                Some("0.0.0"),
                "boom 0.38.0",
                Some("boom 0.0.0 gives no boom wait"),
                0,
            ),
            (Some("dev"), "boom 0.38.0", None, 1),
            (None, "boom 0.38.0", None, 1),
            (
                None,
                "boom 0.38.0-rc.1",
                Some("boom 0.38.0-rc.1 gives no boom wait"),
                1,
            ),
            (None, revision, Some("boom names no version"), 1),
        ];
        for (packaged, answered, refused, asked) in cases {
            let runs = Arc::new(Recorded {
                packaged: packaged.map(str::to_string),
                answered: answered.to_string(),
                ..Recorded::default()
            });
            let boom = Boom::new().with_runs(runs.clone());
            let words = boom.too_old(Path::new("/nowhere"));
            match refused {
                None => assert_eq!(words, None, "{packaged:?} {answered}"),
                Some(refused) => {
                    let words = words.expect("a refusal");
                    assert!(
                        words.starts_with(refused) && words.contains("0.38.0"),
                        "{words}"
                    );
                }
            }
            assert_eq!(
                runs.asked.lock().unwrap().len(),
                asked,
                "{packaged:?}: boom --version asked"
            );
        }
    }

    #[test]
    fn a_version_is_read_from_booms_line() {
        // `boom` and one word that weir-resident reads as a version, a
        // prerelease among them; any other line names none.
        for (line, version) in [
            ("boom 0.38.0", "0.38.0"),
            ("boom 1.2.10", "1.2.10"),
            ("boom 0.38.0-rc.1", "0.38.0-rc.1"),
        ] {
            assert_eq!(version_of(line), Version::parse(version), "{line}");
            assert!(version_of(line).is_some(), "{line}");
        }
        for line in ["boom 0.38", "sluice 0.38.0", "boom", "boom 0.38.0 x", ""] {
            assert_eq!(version_of(line), None, "{line}");
        }
        assert!(version_of("boom 0.38.0-rc.1") < Some(least_version()));
        assert!(version_of("boom 0.37.9") < Some(least_version()));
        assert!(version_of("boom 0.38.1") > Some(least_version()));
    }
}
