//! What the sluice profile asks of sluice host on its socket
//! (flume-reads-sluices-records-on-sluice-hosts-socket;
//! residents-ask-each-other-by-socket): one connection for each ask, never
//! a sluice command. flume says its hello ([`crate::version::hello`]), reads
//! sluice host's answer, whose `version` names its release, and asks one
//! thing. A read, `overview`, `status`, `inbox` or `forecast`, names the
//! folder the profile's commands run in, and its `output`'s `stdout` is
//! what the command prints. A `confirm` of an outcome's key names the
//! place's folder as its folder and worktree, as `sluice confirm <key>
//! --json` run there asks it; sluice host takes it as a change, so it
//! answers `stderr` lines while it waits and makes it, one in each ten
//! seconds, then its `output`, read as the command's. A `submit`, a
//! place's from its worktree, a base place's by name or a take, names its
//! folder, its branch, its head where it has one, its drive, `no_wait` and
//! `json`, and no `caller`, and but for a take its `launch`, whose
//! submission it is. A submission given a subject names it as the one line
//! of `subject`, which sluice writes as the landing's first line, a base
//! place's by name as any other, and one given none, as a base place's
//! with no title, and a take name none
//! (a-landing-writes-one-commit-per-entry-naming-its-work-and-its-verdict).
//! sluice host
//! answers `stdout` and `stderr` lines while it runs, then `submitted`,
//! whose `output` is read as a command's. A `claim` of a place's worktree
//! for flume host's socket, and its `release-claim`, are answered `ok`
//! (a-worktree-names-its-one-submitter). A `refresh`, the host's fetcher's
//! head ask, names its folder, its remote, its branch where it reads one,
//! and `json`; sluice host answers `stdout` and `stderr` lines while it
//! fetches, one in each ten seconds, then an `output` whose `stdout` is the
//! refresh's document
//! (the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch,
//! sluice-host-sends-a-line-every-ten-seconds-while-it-makes-a-change).
//! An `error` line, no answer within
//! [`WITHIN`] or no socket gives its words; flume starts no sluice host,
//! which is the host's service manager's to start
//! (the-service-manager-starts-each-resident).
//!
//! The records of each base are kept in the process with the `version`
//! the overview gave for that base: sluice moves `version` at each write
//! of a branch's records, so while it stands a status read answers from
//! the records kept and asks no `status` (one-read-in-flight).
//!
//! Each folder's last overview and its last whole read, an overview with
//! the records of each base it names, are kept in the process with their
//! times ([`last`]). Every read that sluice host answered writes them, a
//! settle's among them, and a read for status that it does not answer in
//! time gives them
//! (a-read-holds-each-change-before-its-ask-and-waits-for-no-pass).
//! Nothing is written to disk.
//!
//! What flume host's subscription hears of a folder is kept here too, each
//! overview whole ([`heard`]), so a settle asks for no overview of a folder
//! that is heard. The subscription and an ask are two connections, so an
//! overview can be older than flume's own act. Each act of flume's that
//! changes a queue so marks its folder as it begins and as it ends
//! ([`mark`]), and a marked folder is not heard until sluice host has
//! answered an overview that flume asked for since. Of two overviews the one
//! whose versions are later stands, since sluice's version of a base only
//! grows
//! (flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription).
//!
//! Each wait ends at [`WITHIN`] for a line, and where the profile gives
//! them, at the read's moment and at its process's halt
//! ([`crate::line`]).

use crate::line::{Bounds, Lines};
use flume_seams::{LaunchedBy, Seconds, SubmissionOf};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// How long flume waits for each line sluice host answers.
pub const WITHIN: Duration = Duration::from_secs(60);

/// sluice host as the words of an ask name it.
const PEER: &str = "sluice host";

/// What sluice host's `output` holds: the command's code, what it printed
/// and what it said on its errors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Output {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// A connection to the sluice host answering on a socket, once flume's
/// hello is answered: the `version` its hello named, none where it named
/// none, and the lines it answers after.
pub struct Host {
    lines: Lines,
    version: Option<String>,
}

impl Host {
    /// A connection to the sluice host answering on `socket`, each of its
    /// waits ended by `bounds`, flume's hello said and its answer read; the
    /// words saying why there is none.
    pub fn hello(socket: &Path, bounds: Bounds) -> Result<Host, String> {
        let lines = Lines::connect(socket, PEER, bounds, |error| {
            format!(
                "sluice host answers on no socket at {} ({error})",
                socket.display()
            )
        })?;
        let mut host = Host {
            lines,
            version: None,
        };
        host.lines.send(&crate::version::hello(), "the hello")?;
        let named = host.lines.line("its hello")?;
        host.version = named
            .get("version")
            .and_then(Value::as_str)
            .map(str::to_string);
        Ok(host)
    }

    /// The version sluice host's hello named, none where it named none.
    pub fn version(&self) -> Option<&str> {
        self.version.as_deref()
    }

    fn send(&mut self, ask: &Value) -> Result<(), String> {
        self.lines.send(ask, "the ask")
    }

    fn next(&mut self) -> Result<Value, String> {
        self.lines.line("its answer")
    }

    /// `ask`, a read, asked on the connection: its `output`.
    pub fn read(mut self, ask: &Value) -> Result<Output, Failed> {
        self.send(ask).map_err(Failed::Unanswered)?;
        let answer = self.next().map_err(Failed::Unanswered)?;
        refused(&answer).map_err(Failed::Refused)?;
        answer
            .get("output")
            .map(output_of)
            .ok_or_else(|| Failed::Unanswered(format!("sluice host gave no output: {answer}")))
    }

    /// `ask`, a `submit`, asked on the connection: each line read until
    /// `submitted` or `error`, the `stdout` and `stderr` lines sluice host
    /// sends while a command runs passed over, and `submitted.output`
    /// given as a command's output was given. An `error` refuses the ask,
    /// and anything else that ends the wait leaves it unanswered.
    pub fn submitted(mut self, ask: &Value) -> Result<Output, Failed> {
        self.send(ask).map_err(Failed::Unanswered)?;
        loop {
            let answer = self.next().map_err(Failed::Unanswered)?;
            refused(&answer).map_err(Failed::Refused)?;
            if answer.get("stdout").is_some() || answer.get("stderr").is_some() {
                continue;
            }
            return answer
                .get("submitted")
                .and_then(|submitted| submitted.get("output"))
                .map(output_of)
                .ok_or_else(|| {
                    Failed::Unanswered(format!("sluice host gave no submitted output: {answer}"))
                });
        }
    }

    /// `ask`, a change sluice host answers with an `output`, a `refresh`
    /// or a `confirm`, asked on the connection: each line read until its
    /// `output` or an `error`, the `stdout` and `stderr` lines sluice host
    /// sends while it makes the change passed over, and its `output` given
    /// as a read's is given. Each line is waited for within [`WITHIN`], and
    /// the whole answer is not bounded
    /// (sluice-host-sends-a-line-every-ten-seconds-while-it-makes-a-change).
    pub fn changed(mut self, ask: &Value) -> Result<Output, String> {
        self.send(ask)?;
        loop {
            let answer = self.next()?;
            refused(&answer)?;
            if let Some(output) = answer.get("output") {
                return Ok(output_of(output));
            }
            if answer.get("stdout").is_some() || answer.get("stderr").is_some() {
                continue;
            }
            return Err(format!("sluice host gave no output: {answer}"));
        }
    }

    /// `ask`, a `claim` or a `release-claim`, asked on the connection:
    /// taken on sluice host's `ok`, and its words on an `error`.
    pub fn answered(mut self, ask: &Value) -> Result<(), String> {
        self.send(ask)?;
        let answer = self.next()?;
        if let Some(words) = answer.get("error") {
            return Err(words
                .as_str()
                .map_or_else(|| words.to_string(), str::to_string));
        }
        match answer.as_str() {
            Some("ok") => Ok(()),
            _ => Err(format!(
                "sluice host answered neither ok nor an error: {answer}"
            )),
        }
    }
}

/// Why a read or a submit gave nothing, in its words: sluice host gave no
/// answer, by its bound, on its socket or before it closed the connection,
/// or it answered with a refusal. Only a read not answered is given as last read
/// (a-read-holds-each-change-before-its-ask-and-waits-for-no-pass).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failed {
    Unanswered(String),
    Refused(String),
}

impl Failed {
    /// The words of the failure.
    pub fn words(self) -> String {
        match self {
            Failed::Unanswered(words) | Failed::Refused(words) => words,
        }
    }

    /// The failure of the ask `read`, named before its words.
    pub fn of(self, read: &str) -> Failed {
        match self {
            Failed::Unanswered(words) => Failed::Unanswered(format!("sluice {read}: {words}")),
            Failed::Refused(words) => Failed::Refused(format!("sluice {read}: {words}")),
        }
    }
}

/// The words of an `error` line, sluice host's refusal of the ask.
fn refused(answer: &Value) -> Result<(), String> {
    match answer.get("error") {
        Some(words) => Err(format!(
            "sluice host refused the ask: {}",
            words
                .as_str()
                .map_or_else(|| words.to_string(), str::to_string)
        )),
        None => Ok(()),
    }
}

/// sluice host's `output`: the command's code, what it printed and what
/// it said on its errors.
fn output_of(output: &Value) -> Output {
    Output {
        code: output
            .get("code")
            .and_then(Value::as_i64)
            .and_then(|code| i32::try_from(code).ok())
            .unwrap_or(-1),
        stdout: output
            .get("stdout")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string(),
        stderr: output
            .get("stderr")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join("\n"),
    }
}

/// One read asked of the sluice host answering on `socket`, `ask` its
/// request after the hello, each wait ended by `bounds`; why it gave no
/// output.
pub fn ask(socket: &Path, ask: &Value, bounds: Bounds) -> Result<Output, Failed> {
    let host = Host::hello(socket, bounds).map_err(Failed::Unanswered)?;
    if host.version().is_none() {
        return Err(Failed::Unanswered(
            "sluice host's hello names no version".into(),
        ));
    }
    host.read(ask)
}

/// The `submit` ask of `branch` from `folder`, as `sluice submit <branch>
/// [--head <head>] --drive <drive> --priority <priority> --no-wait --json`
/// run there asks it, with no `caller`, so sluice names the worktree as
/// the submitter and no session. The priority is named whatever it is,
/// zero too (a-submission-carries-its-places-priority).
/// A place's submission names whose it is as `launch`
/// ([`launch`]); a take, which is none of its place, gives none. Its
/// subject, where it has one, is the one line of `subject`, a list with a
/// line for each worktree, as given.
pub fn submit(
    folder: &str,
    branch: &str,
    head: Option<&str>,
    drive: &str,
    priority: i64,
    of: Option<&SubmissionOf>,
) -> Value {
    let mut ask = json!({
        "ask": "submit",
        "folder": folder,
        "branch": branch,
        "drive": drive,
        "priority": priority,
        "no_wait": true,
        "json": true,
    });
    if let Some(head) = head {
        ask["head"] = json!(head);
    }
    if let Some(of) = of {
        ask["launch"] = launch(of);
        if let Some(subject) = &of.subject {
            ask["subject"] = json!([subject]);
        }
    }
    ask
}

/// Whose submission `of` is, as sluice reads it: the place, the launch and
/// its lease, and the submission's number, of which sluice makes the
/// submission's id, so the same one asked again makes no second. A number of
/// a lease never stands without its launch, which sluice refuses.
/// `launch_event_number` is not known here yet.
fn launch(of: &SubmissionOf) -> Value {
    let (launch, lease) = match &of.launch {
        LaunchedBy::Caller { launch } => (launch.as_ref(), None),
        LaunchedBy::Lease { launch, number } => (Some(launch), Some(number)),
    };
    json!({
        "launch_id": launch,
        "place_id": of.place,
        "lease_number": lease,
        "launch_event_number": null,
        "submission_number": of.number,
    })
}

/// The ask where the pull request of the worktree at `folder` into
/// `branch` stands, as `sluice submit <branch> --status --json` run there
/// asks it. It submits nothing.
pub fn request_status(folder: &str, branch: &str) -> Value {
    json!({ "ask": "submit", "folder": folder, "branch": branch, "status": true, "json": true })
}

/// The claim of the worktree at `worktree`, on `branch`, for the
/// submitter serving `socket` (a-worktree-names-its-one-submitter).
pub fn claim(worktree: &str, branch: &str, socket: &Path) -> Value {
    json!({ "ask": "claim", "worktree": worktree, "branch": branch, "socket": socket })
}

/// The end of the claim of the worktree at `worktree` for `socket`.
pub fn release_claim(worktree: &str, socket: &Path) -> Value {
    json!({ "ask": "release-claim", "worktree": worktree, "socket": socket })
}

/// The ask of the inbox of the place at `folder`, as `sluice inbox
/// --json` run there asks it: its worktree the folder itself, confirming
/// nothing, and `agent`, the `SLUICE_AGENT` the command would carry, as
/// its caller where one is set.
pub fn inbox(folder: &str, agent: Option<&str>) -> Value {
    let mut ask = json!({ "ask": "inbox", "folder": folder, "worktree": folder, "json": true });
    if let Some(agent) = agent {
        ask["caller"] = json!({ "SLUICE_AGENT": agent });
    }
    ask
}

/// The ask that confirms the outcome under `key` for the place at
/// `folder`, as `sluice confirm <key> --json` run there asks it: its
/// worktree the folder itself, and `agent`, the `SLUICE_AGENT` the
/// command would carry, as its caller where one is set.
pub fn confirm(folder: &str, key: &str, agent: Option<&str>) -> Value {
    let mut ask = json!({
        "ask": "confirm",
        "folder": folder,
        "worktree": folder,
        "keys": [key],
        "json": true,
    });
    if let Some(agent) = agent {
        ask["caller"] = json!({ "SLUICE_AGENT": agent });
    }
    ask
}

/// The ask that withdraws the submission `id` of `base` in the repository
/// at `folder`, as `sluice withdraw <id> --branch <base> --as operator
/// --json` run there asks it. sluice lets `operator` withdraw any
/// submission, and the one that made a base place's is its repository, which
/// is no session, so the ask names no caller.
pub fn withdraw(folder: &str, base: &str, id: u64) -> Value {
    json!({
        "ask": "withdraw",
        "folder": folder,
        "id": id,
        "branch": base,
        "by": "operator",
        "json": true,
    })
}

/// The ask of a forecast of `head`, a branch, onto `base` in the
/// repository at `folder`, as `sluice submit <base> --check --head <head>
/// --json` run there asks it: the repository its folder and its worktree.
/// It submits nothing (a-forecast-forms-what-a-submit-would-and-changes-nothing).
pub fn forecast(folder: &str, base: &str, head: &str) -> Value {
    json!({
        "ask": "forecast",
        "folder": folder,
        "branch": base,
        "worktree": folder,
        "head": head,
        "json": true,
    })
}

/// The `refresh` ask of `branch` on `remote` in the repository at
/// `folder`, as `sluice refresh <branch> --remote <remote> --json` run
/// there asks it; with no branch, the refresh of the remote alone, at which
/// sluice host sets `<remote>/HEAD` where it is unset
/// (the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch).
pub fn refresh(folder: &str, remote: &str, branch: Option<&str>) -> Value {
    let mut ask = json!({ "ask": "refresh", "folder": folder, "remote": remote, "json": true });
    if let Some(branch) = branch {
        ask["branch"] = json!(branch);
    }
    ask
}

/// The ask of a folder's overview.
pub fn overview(folder: &str) -> Value {
    json!({ "ask": "overview", "folder": folder, "json": true })
}

/// The ask of every submission of `base`, as `status <base> --all`.
pub fn status(folder: &str, base: &str) -> Value {
    json!({ "ask": "status", "folder": folder, "target": base, "all": true, "json": true })
}

/// The records kept of each base, by its folder and its name: the
/// version the overview gave them, and the records.
type Kept = BTreeMap<(String, String), (Value, Value)>;

/// The records of each base kept in this process.
fn kept() -> &'static Mutex<Kept> {
    static KEPT: OnceLock<Mutex<Kept>> = OnceLock::new();
    KEPT.get_or_init(Default::default)
}

/// The records of `base` in `folder` kept at `version`, where they are.
pub fn kept_at(folder: &str, base: &str, version: &Value) -> Option<Value> {
    if version.is_null() {
        return None;
    }
    let kept = kept()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    kept.get(&(folder.to_string(), base.to_string()))
        .filter(|(at, _)| at == version)
        .map(|(_, records)| records.clone())
}

/// Which of `bases`, each with its version, `names` picks by the records of
/// `folder` kept at that version, none given for a base whose records are not
/// kept there.
pub fn picked(
    folder: &str,
    bases: &[(String, Value)],
    names: impl Fn(&str, Option<&Value>) -> bool,
) -> Vec<(String, Value)> {
    let kept = kept()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let mut key = (folder.to_string(), String::new());
    bases
        .iter()
        .filter(|(base, version)| {
            key.1.clone_from(base);
            let records = kept
                .get(&key)
                .filter(|(at, _)| !version.is_null() && at == version)
                .map(|(_, records)| records);
            names(base, records)
        })
        .cloned()
        .collect()
}

/// Keeps the records of `base` in `folder` read at `version`, and lets go
/// of the bases of `folder` that `bases` no longer names.
pub fn keep(folder: &str, bases: &[String], base: &str, version: &Value, records: &Value) {
    let mut kept = kept()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    kept.retain(|(at, name), _| at != folder || bases.contains(name));
    if !version.is_null() {
        kept.insert(
            (folder.to_string(), base.to_string()),
            (version.clone(), records.clone()),
        );
    }
}

/// The records of each base an overview names, by the base's name, or the
/// words that sluice refused them with.
pub type Records = Vec<(String, Result<Value, String>)>;

/// One read of a folder that sluice host answered whole: when, its
/// overview and the records of every base the overview names.
#[derive(Clone, Debug, PartialEq)]
pub struct Whole {
    pub at: Seconds,
    pub overview: Value,
    pub records: Records,
}

/// What a folder was last read as: its last overview with its time, and
/// its last whole read. The two are apart, so a read never gives a part of
/// one beside a part of the other.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Last {
    pub overview: Option<(Seconds, Value)>,
    pub whole: Option<Whole>,
}

/// Each folder's last reads, kept in this process.
fn lasts() -> std::sync::MutexGuard<'static, BTreeMap<String, Last>> {
    static LAST: OnceLock<Mutex<BTreeMap<String, Last>>> = OnceLock::new();
    LAST.get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// What `folder` was last read as; nothing where this process read none.
pub fn last(folder: &str) -> Last {
    lasts().get(folder).cloned().unwrap_or_default()
}

/// Keeps `overview`, which sluice host answered at `at`, as the last of
/// `folder`, unless a later one is kept.
pub fn keep_overview(folder: &str, at: Seconds, overview: &Value) {
    let mut lasts = lasts();
    let last = lasts.entry(folder.to_string()).or_default();
    if last.overview.as_ref().is_none_or(|(kept, _)| *kept <= at) {
        last.overview = Some((at, overview.clone()));
    }
}

/// Keeps `whole` as the last whole read of `folder`, unless a later one is
/// kept.
pub fn keep_whole(folder: &str, whole: Whole) {
    let mut lasts = lasts();
    let last = lasts.entry(folder.to_string()).or_default();
    if last.whole.as_ref().is_none_or(|kept| kept.at <= whole.at) {
        last.whole = Some(whole);
    }
}

/// What the subscription holds of one folder, and whether flume's own acts
/// let it be heard.
#[derive(Default)]
struct Hearing {
    /// The subscription follows the folder.
    followed: bool,
    /// The subscription sent an overview since it follows the folder.
    sent: bool,
    /// How often an act of flume's marked the folder.
    marks: u64,
    /// No overview that flume asked for was answered since the last mark.
    marked: bool,
    overview: Option<Arc<Value>>,
    /// Whether that overview answered an ask of flume's, and did not come by
    /// the subscription.
    asked: bool,
}

impl Hearing {
    fn mark(&mut self) {
        self.marks += 1;
        self.marked = true;
    }
}

/// What is heard of each folder, kept in this process.
fn hearings() -> std::sync::MutexGuard<'static, BTreeMap<String, Hearing>> {
    static HEARINGS: OnceLock<Mutex<BTreeMap<String, Hearing>>> = OnceLock::new();
    HEARINGS
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// How the versions of one overview's bases stand to another's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stands {
    Later,
    Earlier,
    Same,
    /// Neither is later: some versions grew and others fell, or the versions
    /// are the same and the bases are not.
    Unclear,
}

/// How `one` stands to `other`, by the version of each base that both name;
/// a base with no version, or one that sluice could not read, says nothing.
fn stands(one: &Value, other: &Value) -> Stands {
    let versions = |overview: &Value| -> BTreeMap<String, u64> {
        let branches = overview.get("branches").and_then(Value::as_array);
        branches
            .into_iter()
            .flatten()
            .filter_map(|branch| {
                let name = branch.get("branch")?.as_str()?;
                Some((name.to_string(), branch["version"].as_u64().unwrap_or(0)))
            })
            .collect()
    };
    let (one, other) = (versions(one), versions(other));
    let both = one.iter().filter_map(|(name, at)| {
        let was = other.get(name)?;
        (*at > 0 && *was > 0).then_some((at, was))
    });
    let (mut grew, mut fell) = (false, false);
    for (at, was) in both {
        grew |= at > was;
        fell |= at < was;
    }
    match (grew, fell) {
        (true, false) => Stands::Later,
        (false, true) => Stands::Earlier,
        (false, false) if one.keys().eq(other.keys()) => Stands::Same,
        _ => Stands::Unclear,
    }
}

/// The subscription follows `folder` from now on.
pub fn follow(folder: &str) {
    let mut hearings = hearings();
    let hearing = hearings.entry(folder.to_string()).or_default();
    hearing.followed = true;
    hearing.sent = false;
    hearing.overview = None;
}

/// The subscription follows `folder` no more, so nothing is heard of it. Its
/// mark stays.
pub fn unfollow(folder: &str) {
    if let Some(hearing) = hearings().get_mut(folder) {
        hearing.followed = false;
        hearing.sent = false;
        hearing.overview = None;
    }
}

/// Keeps `overview`, which the subscription sent of `folder`, unless one that
/// flume asked for is later. Where neither is later, the folder is marked,
/// so the next read asks.
pub fn hear(folder: &str, overview: &Value) {
    let mut hearings = hearings();
    let Some(hearing) = hearings.get_mut(folder).filter(|one| one.followed) else {
        return;
    };
    hearing.sent = true;
    // The subscription sends its overviews in the order that they were made.
    let stands = match &hearing.overview {
        Some(kept) if hearing.asked => stands(overview, kept),
        _ => Stands::Later,
    };
    match stands {
        Stands::Later | Stands::Same => {
            hearing.overview = Some(Arc::new(overview.clone()));
            hearing.asked = stands == Stands::Same;
        }
        Stands::Earlier => {}
        Stands::Unclear => hearing.mark(),
    }
}

/// How often `folder` was marked, read before an overview of it is asked for.
pub fn marks(folder: &str) -> u64 {
    hearings().get(folder).map_or(0, |hearing| hearing.marks)
}

/// Takes `overview`, which sluice host answered flume's ask of `folder` with.
/// `marks` is the count of its marks from before the ask: where none was made
/// since, the folder is heard again.
pub fn answered(folder: &str, marks: u64, overview: &Value) {
    let mut hearings = hearings();
    let Some(hearing) = hearings.get_mut(folder).filter(|one| one.marks == marks) else {
        return;
    };
    let was_marked = std::mem::take(&mut hearing.marked);
    if !hearing.followed {
        return;
    }
    let stands = match &hearing.overview {
        None => Stands::Later,
        Some(kept) => match stands(overview, kept) {
            // With no act of flume's to wait for, what is heard goes on, and
            // the subscription sends what the answer holds beyond it. Else
            // the folder stays marked, and the next read asks again.
            Stands::Unclear if !was_marked => Stands::Earlier,
            stands => stands,
        },
    };
    match stands {
        Stands::Later => {
            hearing.overview = Some(Arc::new(overview.clone()));
            hearing.asked = true;
        }
        // What stands holds all that the answer holds, so an overview from
        // before the answer never replaces it.
        Stands::Same | Stands::Earlier => hearing.asked = true,
        Stands::Unclear => {
            hearing.overview = None;
            hearing.marked = true;
        }
    }
}

/// The overview that is heard of `folder`: none where the subscription does
/// not follow it or sent nothing of it yet, or an act of flume's marked it.
pub fn heard(folder: &str) -> Option<Arc<Value>> {
    hearings()
        .get(folder)
        .filter(|hearing| hearing.followed && hearing.sent && !hearing.marked)
        .and_then(|hearing| hearing.overview.clone())
        .filter(|overview| overview["gone"] != true)
}

/// An act of flume's that changes a queue of `folder`: the folder is marked
/// now, and once more when this drops, whatever the act came to.
#[must_use = "the folder is marked again when the act ends"]
pub struct Marked(String);

/// Marks `folder` for an act that begins now.
pub fn mark(folder: &str) -> Marked {
    let mut hearings = hearings();
    hearings.entry(folder.to_string()).or_default().mark();
    Marked(folder.to_string())
}

impl Drop for Marked {
    fn drop(&mut self) {
        hearings().entry(self.0.clone()).or_default().mark();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn overview(bases: &[(&str, u64)]) -> Value {
        let branches: Vec<Value> = bases
            .iter()
            .map(|(name, version)| json!({ "branch": name, "version": version }))
            .collect();
        json!({ "branches": branches })
    }

    #[test]
    fn of_two_overviews_the_one_with_the_later_versions_stands() {
        let was = overview(&[("main", 4), ("train/x", 2), ("unread", 0)]);
        for (now, stand) in [
            (
                overview(&[("main", 5), ("train/x", 2), ("unread", 0)]),
                Stands::Later,
            ),
            (
                overview(&[("main", 4), ("train/x", 1), ("unread", 9)]),
                Stands::Earlier,
            ),
            (was.clone(), Stands::Same),
            (overview(&[("main", 5), ("train/x", 1)]), Stands::Unclear),
            (overview(&[("main", 4)]), Stands::Unclear),
        ] {
            assert_eq!(stands(&now, &was), stand, "{now}");
        }
    }

    #[test]
    fn a_mark_made_while_an_overview_is_asked_stands() {
        let folder = "/a-mark-made-while-an-overview-is-asked-stands";
        let of_main = overview(&[("main", 1)]);
        follow(folder);
        assert_eq!(heard(folder), None, "before the subscription sent one");
        hear(folder, &of_main);
        assert!(heard(folder).is_some(), "once it sent one");
        let act = mark(folder);
        assert_eq!(heard(folder), None, "while the act runs");
        let before = marks(folder);
        drop(act);
        answered(folder, before, &of_main);
        assert_eq!(heard(folder), None, "asked for before the act ended");
        answered(folder, marks(folder), &of_main);
        assert!(heard(folder).is_some(), "asked for since");
        unfollow(folder);
        assert_eq!(heard(folder), None, "followed no more");
    }
}
