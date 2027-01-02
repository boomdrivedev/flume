//! The merge-queue profile over sluice, every command, ask and field it
//! reads checked against the sluice the tree pins, 0.129.0.
//!
//! submit is one `submit` ask on sluice host's socket, as `sluice submit
//! <base> --drive <drive> --no-wait --json` in the place asks it: the
//! place's worktree its folder, the base its branch, `<drive>` the place's
//! drive, `local` among them, so sluice keeps the submission in its store
//! of that drive (a-submissions-drive-is-the-one-its-caller-names), and no
//! `caller`, so sluice records the place's worktree as the submitter,
//! pushes into no pane and answers at once; never `--check` to a submit,
//! never `wt submit`
//! (flume-submits-a-landing-place-after-its-last-stage-and-holds-no-wait-on-the-verdict).
//! The profile starts no sluice command to submit, so the process that
//! asks is flume host's, which sluice takes a claimed worktree's
//! submission from alone; sluice's `claimed` refusal of any other, exit 7,
//! is a refusal in sluice's words (a-worktree-names-its-one-submitter).
//! Before each submit, a place's from its worktree and a base place's by
//! name, the profile reads sluice's version from the `version` of sluice
//! host's hello, on the connection the submit is asked on, as
//! weir-resident reads a version. When that names a version before
//! [`least_version`], by SemVer precedence, the first that takes a submission's
//! drive, whose own host process moves its queues as every release from
//! 0.97.0 does, as a build of sluice's main says 0.0.0, or names no
//! version, it asks no `submit` and answers the submit refused, its words
//! naming what sluice host named and the version flume needs
//! (flume-hands-no-work-to-a-merge-queue-too-old-to-merge-it-by-itself).
//! claim-worktree is one `claim` ask on sluice host's socket naming the
//! place's location as its worktree, its branch and the socket flume host
//! serves, which the profile is built with, and release-worktree one
//! `release-claim` ask naming the worktree and that socket: each taken on
//! sluice host's `ok`, and refused in its words on an `error`, or naming
//! the socket where no sluice host answers
//! (a-worktree-names-its-one-submitter).
//! When sluice finds the submission decided as it takes it in, as on a base
//! that takes pull requests, it answers with the entry's record, exiting as
//! the outcome does, so the outcome is read from that answer as the inbox
//! reads one, never as a refusal, with the key of the answer's `delivery`
//! where it is owed, for confirm once flume has acted on it
//! (flume-confirms-an-outcome-only-once-it-acted-on-it). On such a base
//! sluice pushes the place's branch and opens or updates its pull request,
//! and where intake has not taken it in answers `{pull_request, branch,
//! state}` with no entry: the request is held, open and undecided, and an
//! intake on whichever host takes the base's requests in takes it in later
//! (an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it);
//! a request answered `closed` was closed without landing. An entry intake
//! took in names its place `pull/<n>` as its `from.worktree` and the branch
//! the request was opened from as its `from.head`, and sluice delivers its
//! outcome to the request, so read-submission reads it, and the inbox only
//! where it is still pending for the place. inbox is sluice host's `inbox`
//! read on its socket, as `sluice inbox --json` in the place asks it,
//! starting no sluice command
//! (flume-reads-sluices-records-on-sluice-hosts-socket;
//! residents-ask-each-other-by-socket); where sluice host gives no answer,
//! the inbox could not be read, in the socket's words, and the next settle
//! asks again, since the host's service manager starts sluice host and
//! flume starts none (the-service-manager-starts-each-resident). It hands
//! over each outcome owed to it again until it is confirmed, never
//! `--confirm`, which would confirm it before flume acted on it, or confirm
//! one the profile then drops
//! (flume-confirms-an-outcome-only-once-it-acted-on-it): each record with
//! its entry's `id` and the key of its `delivery` where it is owed, landed
//! with its commit, failed or in conflict with sluice's `notice` as its
//! words, a conflict's files from the record's `conflict.paths` and its
//! base revision from its `tested.on`, never parsed from the notice; a
//! record with no notice says its state, and a conflict's files and the
//! entries its `conflict.with` names; one found in conflict before any test
//! names the base's current revision; and a `refused` record, a landing the
//! forge refused that sluice holds, held with its `notice` whole as its
//! words, or what a record with none says
//! (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands). An
//! outcome in a state the profile does not read, or whose outcome it cannot
//! read, is left owed, unconfirmed, and passed over by its branch with
//! words naming it, rather than dropped unsaid. When sluice could not read
//! a branch's records it answers the others' outcomes with that branch in
//! its `unread`, exiting as a failure: the inbox passes that branch over
//! with its words, whose outcomes sluice leaves pending. confirm is one
//! `confirm` ask on sluice host's socket, as `sluice confirm <key> --json`
//! in the place asks it, asked once flume has acted on the outcome and
//! starting no sluice command (residents-ask-each-other-by-socket); sluice
//! host takes it as a change, so each line it sends is waited for within
//! its bound and the whole answer is not
//! (sluice-host-sends-a-line-every-ten-seconds-while-it-makes-a-change);
//! code 0, confirmed now or before, and code 1, nothing owed under the key,
//! are each confirmed, since sluice hands nothing over under it again, and
//! any other answer, or none, sluice unread in its words, the outcome left
//! owed for the next inbox. read-submission asks sluice host's socket,
//! never a sluice command, for the repository's `overview` and for `status
//! <base> --all` of each branch the overview names, once for every branch
//! of the repository asked at once, so a status of every place asks them
//! once for each repository; the records of a base are kept in the process
//! with the `version` the overview gave them, and asked again only once it
//! moved, so flume host asks sluice host only for records that moved
//! ([`ask`]; flume-reads-sluices-records-on-sluice-hosts-socket); for each
//! branch asked, the newest entry submitted from it, by a worktree on it or
//! from a pull request opened from it, a conflict's base revision its
//! `tested.on` where it holds one; a branch whose status sluice refuses, as
//! it refuses one whose policy it no longer reads, is passed over with
//! sluice's words, and every other branch is read still. A `refused`
//! record, a landing the forge refused that sluice holds, reads as held
//! with the record's `refused.words`; one that carries no `refused`, as
//! sluice `44e33d4` prints every record but a waiting submit's report, is
//! held still, with [`HELD_UNSAID`] as its words, never read as not
//! understood, never passed over and never read through `sluice wait` or a
//! submit that waits
//! (the-merge-queue-seam-submits-and-reads-and-holds-no-wait). A waiting
//! entry that a hold on its branch keeps is given that hold, the `check`,
//! the `file` and the `since` of the status's `key_held`, where its `ids`,
//! or its `told`, which sluice gives since 0.143.0, names the entry; and an
//! inbox's record that waits under a key `<id>:held-<start>` is sluice's
//! notice of a hold, its check and file read from the `key_held` of the
//! branch's status that began at `<start>`, never from the notice: left out
//! where the status gives no such hold, since it ended, and passed over
//! where the status could not be read
//! (a-key-the-tree-does-not-bear-out-holds-the-branch). A submit's
//! answer is never `refused`, its landing coming after the rounds a submit
//! with `--no-wait` does not wait on; were one so, it is answered
//! submitted, open and undecided. step is nothing: it runs no sluice
//! command and answers that the base's queue moves on its own, whichever
//! way runs it, sluice's host process, a daemon on this host or another, or
//! a forge's jobs, since sluice keeps one contract with flume for every
//! way; the host's service manager starts sluice's host process, and the
//! profile starts none (the-service-manager-starts-each-resident), so it
//! runs no `sluice step`, `run`, `daemon` or `wait`. The base lives at
//! `<remote>/<base>` where `.config/sluice.toml` lands it on a remote, and
//! at the local base otherwise
//! (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin).
//! The profile says where it lives from the policy as the host's copy
//! holds it, and fetches nothing: an act reads its head there through the
//! host's fetcher
//! (flume-reads-whether-a-host-runs-sluice-from-one-fact); status
//! and a settle read it as the host's copy holds it, with no call to a
//! remote, and read the age of each copy from the `copies` of sluice
//! host's overview, which status reads from the one ask of the overview
//! that its submissions are read from, so it asks the overview once for
//! each repository (sluice-host-alone-fetches-and-only-when-an-act-asks).
//! The profile starts no git. A
//! place is made ready by sluice's equipping of it, `sluice equip <base>
//! --at <revision> --json` run in the place, the revision the place's
//! launch read, so a retry equips it as its launch did: sluice reads
//! `[tests]` of the base's policy at that revision and runs in the place
//! what it runs before its own runs, the toolchain, then its runner's
//! install of what the place pins, its check of its own version and its
//! setup, and answers each step with its outcome and words, which
//! [`equipped`] reads as the readiness's steps
//! (a-place-is-made-ready-only-by-its-merge-queues-equipping). The profile
//! reads no `[tests]` key and no `.prototools` for a place: the readiness,
//! `sluice release` as the teardown and the remote the policy lands the
//! base on are declared for the resolver to hand the place profile. A base
//! place's branch is opened by `sluice branch create <branch> --from <base>
//! --json` and closed by `sluice branch delete <branch> --into <base>
//! --json`, each run in the repository as read-submission is: open answers
//! the revision sluice made the branch at, and any other exit a refusal in
//! sluice's words; close answers removed on exit 0, gone on exit 1 naming
//! the branch itself, and kept in sluice's words otherwise, an `into`
//! sluice cannot find among it, since the branch stands then
//! (a-base-places-branch-is-the-merge-queues-to-make-and-close). A base
//! place's branch is submitted by name, one `submit` ask on sluice host's
//! socket as `sluice submit <base> --head <branch> --drive <drive>
//! --no-wait --json` in the repository asks it, the repository its folder
//! and the branch its head, answered as any submit; sluice records the
//! branch as the entry's `from.head`, so read-submission reads its
//! outcome, and no inbox runs for it
//! (a-submission-by-name-is-the-branchs-own-work). A base place's branch
//! is forecast by one `forecast` ask on sluice host's socket as that
//! command with `--check` in place of `--no-wait` and with no drive in
//! the repository asks it, which forms the candidate sluice forms for a
//! head not yet submitted, behind every entry already submitted, and
//! submits nothing; [`forecast_of`] reads its answer
//! (a-forecast-forms-what-a-submit-would-and-changes-nothing). The forecast
//! starts no program, since `sluice` reads git's state, and where no sluice
//! host answers it could not read, naming the socket, and the next settle
//! asks again (flumes-reads-start-no-git-process). A base place
//! takes its base in by one `submit` ask on sluice host's socket as
//! `sluice submit <branch> --head <base> --drive <drive> --no-wait --json`
//! in the repository asks it, the repository its folder and the base its
//! head, its release read first from sluice host's hello as every submit
//! reads it, answered as any submit, the base its
//! submission's branch and the base place's branch its target: sluice forms
//! the candidate of the base on the branch, runs the branch's checks and
//! lands it or says why not, by its host process. read-taken reads sluice's
//! records of `<branch>` alone, through sluice host's `status` of that one
//! base and the records kept with its version, the newest entry whose
//! `from.head` is `<base>`, a conflict at the entry's `head`, the base's
//! revision taken ([`as_taken`]), and runs no `sluice inbox` for it; a
//! branch the overview names no queue for holds no take. read-take reads
//! one take there by its id the same way, gone only where the records hold
//! a later entry
//! (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
//! withdraw takes a submission out of its branch's queue by its number, one
//! `withdraw` ask on sluice host's socket as `sluice withdraw <id> --branch
//! <base> --as operator --json` in the repository asks it: withdrawn, now or
//! before, or asked, where sluice takes it out once its landing's step ends.
//! sluice's refusal does not say whether the submission landed first, so the
//! profile reads its record after one.
//! A place's checks are `sluice exec <base>`, the place's base its one
//! argument, which runs under sluice's bound the checks the base's policy
//! requires for the projects the worktree's head affects: no `--worktree`,
//! since the agent runs it in its place, and no command after `--`, which
//! would run that command in place of the checks. The profile forms it as
//! text, running no `sluice` command and asking nothing of sluice host
//! (an-agent-checks-its-places-changes-with-the-merge-queues-own-command).

pub mod ask;
pub mod subscription;

use crate::git::Reader;
use crate::line::{Bounds, Until};
use crate::shell;
use crate::version::Version;
use flume_seams::doors;
use flume_seams::limits::EntryId;
use flume_seams::{
    BaseLives, BaseRevision, BranchClosed, BranchHold, BranchOpened, Confirmed, Contester,
    CopiesRead, Forecast, Inbox, LandsOn, LastRead, MergeQueue, Owed, PassedOver, PlaceRef,
    ReadAcross, ReadyStep, RemoteCopy, RepositoryRead, RequestRead, Revision, Seconds, Stepped,
    Submission, SubmissionOf, SubmissionOutcome, SubmissionRead, SubmissionState, SubmitHead,
    Submitted, Withdrawal, WorktreeClaimed, WorktreeReleased,
};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use weir_bounded::Halt;

/// The profile's name in a repository's binding, `merge_queue`.
pub const NAME: &str = "sluice";

/// Where a repository's sluice policy lives in its tree.
pub const POLICY: &str = ".config/sluice.toml";

/// The repository's refresh, with no branch, run in a place's worktree:
/// sluice host, the host's one fetcher of its clone, brings each remote's
/// copy up, every branch an agent meant to fetch with it. The merge queue
/// profile and the sluice fetcher both give it
/// (the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch).
pub const REFRESH: &str = "sluice refresh";

/// The words of a `refused` record that carries none of the forge's, as
/// sluice `44e33d4` prints every record but a waiting submit's report
/// (a-landing-the-forge-refused-is-held-and-neither-fails-nor-lands).
pub const HELD_UNSAID: &str =
    "the forge refused its landing; sluice's record gives none of its words";

/// The first sluice release whose submit takes the submission's drive,
/// `--drive`, which also merges work by itself, as every release from
/// 0.97.0 does with its own host process: flume hands no work to an
/// earlier one, so this one least version stands for both
/// (a-submissions-drive-is-the-one-its-caller-names;
/// flume-hands-no-work-to-a-merge-queue-too-old-to-merge-it-by-itself).
/// It is compared with the `version` of sluice host's hello, read on the
/// connection each submit is asked on. A sluice host before 0.121.0 takes
/// no claim of a worktree, which flume host says it was refused, and is
/// handed work all the same.
pub fn least_version() -> Version {
    Version::new(0, 114, 0)
}

/// Whether the sluice host whose hello named `version` takes a
/// submission's drive and merges work by itself: where it names a version
/// from [`least_version`] on, by SemVer precedence, read as flume reads every
/// version, [`Version::parse`], and otherwise the words a submit is
/// refused with, what sluice host named, or that it named no version, and
/// the version flume needs. A prerelease of 0.114.0 is before it, and
/// 0.0.0, which a build of sluice's main says, is older than every other
/// version (flume-hands-no-work-to-a-merge-queue-too-old-to-merge-it-by-itself).
fn merges_by_itself(version: Option<&str>) -> Result<(), String> {
    let least = least_version();
    let said = match version.map(str::trim).filter(|version| !version.is_empty()) {
        Some(version) => match Version::parse(version) {
            Some(named) if named >= least => return Ok(()),
            Some(_) => format!("sluice {version} is too old to be handed this work"),
            None => format!("sluice host's hello named {version}, which is no version"),
        },
        None => "sluice host's hello named no version".to_string(),
    };
    Err(format!(
        "{said}; flume needs sluice {least} or later, the first release that takes a submission's drive"
    ))
}

/// The variables a multiplexer's session is named by: a submission made
/// with one would be recorded as that session's and its outcome pushed
/// into its pane.
fn a_session(name: &str) -> bool {
    name.starts_with("HERDR_")
        || name.starts_with("REX_")
        || name.starts_with("ZELLIJ")
        || name == "TMUX"
        || name == "TMUX_PANE"
}

/// One call of sluice's: the program, the folder it runs in, its
/// arguments, and each variable set over the command's own environment,
/// or left out where none.
#[derive(Clone, Copy, Debug)]
pub struct SluiceCall<'a> {
    pub program: &'a Path,
    pub dir: &'a Path,
    pub args: &'a [&'a str],
    pub env: &'a [(String, Option<String>)],
}

/// How the profile runs a call of sluice's: as a process of its program
/// for flume's binary ([`Process`]), or as a test's recorded answers; its
/// exit code, none where a signal ended it, its output and its errors, or
/// why it could not run.
pub trait SluiceRuns: Send + Sync + std::fmt::Debug {
    fn run(&self, call: &SluiceCall<'_>) -> Result<(Option<i32>, String, String), String>;
}

/// sluice run as a process of its program in the call's folder, asking
/// for no credential, with the call's variables over the command's own
/// environment and no terminal session's.
#[derive(Clone, Copy, Debug, Default)]
pub struct Process;

impl SluiceRuns for Process {
    fn run(&self, call: &SluiceCall<'_>) -> Result<(Option<i32>, String, String), String> {
        let mut command = Command::new(call.program);
        command
            .args(call.args)
            .current_dir(call.dir)
            .stdin(Stdio::null())
            .env("GIT_TERMINAL_PROMPT", "0");
        for (name, value) in call.env {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        for (name, _) in std::env::vars_os() {
            if a_session(&name.to_string_lossy()) {
                command.env_remove(&name);
            }
        }
        for (name, _) in call.env {
            if a_session(name) {
                command.env_remove(name);
            }
        }
        let output = command
            .output()
            .map_err(|error| format!("sluice could not be run: {error}"))?;
        Ok((
            output.status.code(),
            String::from_utf8_lossy(&output.stdout).into_owned(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ))
    }
}

/// The merge queue through sluice.
#[derive(Clone)]
pub struct Sluice {
    program: PathBuf,
    env: Vec<(String, Option<String>)>,
    runs: std::sync::Arc<dyn SluiceRuns>,
    /// The socket flume host serves, which each claim of a place's
    /// worktree names as its submitter's
    /// (a-worktree-names-its-one-submitter); none where the profile was
    /// built with none, and claims nothing.
    submitter: Option<PathBuf>,
    /// Its process's halt, which ends each ask of sluice host that waits
    /// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
    halt: Halt,
}

impl std::fmt::Debug for Sluice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sluice")
            .field("program", &self.program)
            .field("env", &self.env)
            .field("runs", &self.runs)
            .field("submitter", &self.submitter)
            .finish_non_exhaustive()
    }
}

impl Default for Sluice {
    fn default() -> Sluice {
        Sluice::new()
    }
}

impl Sluice {
    /// sluice as `PATH` finds it. The profile starts no git: it reads
    /// each repository in flume's own process, and the host's fetcher
    /// makes each call to a remote
    /// (flumes-reads-start-no-git-process,
    /// flume-reads-whether-a-host-runs-sluice-from-one-fact).
    pub fn new() -> Sluice {
        Sluice {
            program: "sluice".into(),
            env: vec![],
            runs: std::sync::Arc::new(Process),
            submitter: None,
            halt: Halt::default(),
        }
    }

    /// The profile whose asks of sluice host end once `halt` is set, an ask
    /// that waits where it waits and a later one before it connects, each
    /// as a halted call ([`flume_seams::Halted`]). A profile given none asks
    /// under a halt that nothing sets
    /// (no-wait-on-another-tool-holds-a-resident-past-its-bounds).
    pub fn with_halt(mut self, halt: Halt) -> Sluice {
        self.halt = halt;
        self
    }

    /// What ends a wait of the profile's on sluice host: [`ask::WITHIN`]
    /// for each line, the read's moment `until` where it has one, and the
    /// profile's halt.
    fn bounds(&self, until: Option<Until>) -> Bounds {
        Bounds {
            line: ask::WITHIN,
            until,
            halt: Some(self.halt.clone()),
        }
    }

    /// A connection to sluice host for a change, its hello answered, or why
    /// there is none.
    pub(crate) fn host(&self) -> Result<ask::Host, String> {
        self.socket()
            .and_then(|socket| ask::Host::hello(&socket, self.bounds(None)))
    }

    /// The profile claiming each place's worktree for the submitter that
    /// serves `socket`, flume host's own
    /// (a-worktree-names-its-one-submitter).
    pub fn with_submitter_socket(mut self, socket: &Path) -> Sluice {
        self.submitter = Some(socket.to_path_buf());
        self
    }

    /// Its calls of sluice run by `runs`, in place of a process of its
    /// program.
    pub fn with_runs(mut self, runs: std::sync::Arc<dyn SluiceRuns>) -> Sluice {
        self.runs = runs;
        self
    }

    /// sluice run with `name` set to `value`, or left out where none,
    /// over the command's own environment.
    pub fn with_env(mut self, name: &str, value: Option<&str>) -> Sluice {
        self.env.push((name.to_string(), value.map(str::to_string)));
        self
    }

    /// sluice run in `dir` with `args`: its exit code, none where a
    /// signal ended it, its output and its errors, or why it could not
    /// run.
    fn exited(&self, dir: &Path, args: &[&str]) -> Result<(Option<i32>, String, String), String> {
        self.runs.run(&SluiceCall {
            program: &self.program,
            dir,
            args,
            env: &self.env,
        })
    }

    /// A decided record's outcome: landed with its commit, failed with
    /// its words, or in conflict with the files contested, its words and
    /// the base's revision it was tested on, or where it was found in
    /// conflict before any test, the base where it lives as the host's
    /// copy holds it, with no call to a remote
    /// (sluice-host-alone-fetches-and-only-when-an-act-asks).
    fn outcome(&self, record: &Value, place: &PlaceRef) -> Result<SubmissionOutcome, String> {
        match state(record)? {
            SubmissionState::Landed { commit } => Ok(SubmissionOutcome::Landed { commit }),
            SubmissionState::Failed { words } => Ok(SubmissionOutcome::Failed { words }),
            SubmissionState::Conflict {
                files,
                base: tested,
                words,
                with,
            } => {
                let base = match tested {
                    Some(base) => base,
                    None => match self.base_held(&place.repository, &place.base) {
                        BaseRevision::At { revision } => revision,
                        BaseRevision::Refused { reason } => {
                            return Err(format!(
                                "{words}, and the base's revision is unread: {reason}"
                            ))
                        }
                        BaseRevision::Unlanded => {
                            return Err(format!(
                                "{words}, and the policy lands no base {}",
                                place.base
                            ))
                        }
                    },
                };
                Ok(SubmissionOutcome::Conflict {
                    files,
                    base,
                    words,
                    with,
                })
            }
            other => Err(format!("sluice gave a submission undecided: {other:?}")),
        }
    }

    /// The notice of a hold that a `record` of the inbox of `place` gives,
    /// its check and file those of the hold in its branch's status that
    /// began when its key says; none where the status gives no such hold,
    /// which ended; or why the hold could not be read
    /// (a-key-the-tree-does-not-bear-out-holds-the-branch).
    fn notice_of(
        &self,
        record: &Value,
        place: &PlaceRef,
    ) -> Result<Option<SubmissionOutcome>, String> {
        let branch = text(record, "branch").unwrap_or_default();
        let Some(status) = self.records_of(&place.repository, &branch)? else {
            return Ok(None);
        };
        let began: Option<String> = status
            .get("key_held")
            .and_then(|held| text(held, "since"))
            .map(|since| since.chars().filter(char::is_ascii_alphanumeric).collect());
        if began.is_none() || began != notice_start(record) {
            return Ok(None);
        }
        match key_held(&status) {
            Some(hold) => Ok(Some(SubmissionOutcome::BranchHeld { branch, hold })),
            None => Err(format!(
                "sluice holds {branch}, and its status does not say on which check and file since when"
            )),
        }
    }

    /// The variable `name` as sluice would see it: this profile's own
    /// setting where it gives one, else the process's.
    fn var(&self, name: &str) -> Option<std::ffi::OsString> {
        match self.env.iter().rev().find(|(set, _)| set == name) {
            Some((_, value)) => value.as_ref().map(Into::into),
            None => std::env::var_os(name),
        }
    }

    /// sluice host's JSON answer to `ask`, a read naming the folder `dir`,
    /// asked on its socket and ended by `until` where it has a moment, or
    /// why there is none
    /// (flume-reads-sluices-records-on-sluice-hosts-socket).
    fn host_read(&self, ask: &Value, until: Option<Until>) -> Result<Value, ask::Failed> {
        let read = ask["ask"].as_str().unwrap_or_default().to_string();
        let output = self.host_output(ask, until)?;
        let answer: Option<Value> = serde_json::from_str(output.stdout.trim()).ok();
        match answer {
            Some(answer) if output.code == 0 && answer.get("error").is_none() => Ok(answer),
            _ => Err(ask::Failed::Refused(words(
                &[&read],
                &output.stdout,
                &output.stderr,
            ))),
        }
    }

    /// sluice host's JSON answer to `ask`, a read bounded for each line
    /// alone, or its words where it refused or could not be read.
    fn host_json(&self, ask: &Value) -> Result<Value, String> {
        self.host_read(ask, None).map_err(ask::Failed::words)
    }

    /// sluice host's output for `ask`, a read asked on its socket and ended
    /// by `until` where it has a moment, or why it gave none
    /// (flume-reads-sluices-records-on-sluice-hosts-socket).
    fn host_output(&self, ask: &Value, until: Option<Until>) -> Result<ask::Output, ask::Failed> {
        let read = ask["ask"].as_str().unwrap_or_default();
        self.socket()
            .map_err(ask::Failed::Unanswered)
            .and_then(|socket| ask::ask(&socket, ask, self.bounds(until)))
            .map_err(|failed| failed.of(read))
    }

    /// sluice host's output for `ask`, a change asked on its socket, each
    /// line it sends while it makes the change waited for within its bound
    /// and the whole answer not bounded, or the words saying why it gave
    /// none
    /// (sluice-host-sends-a-line-every-ten-seconds-while-it-makes-a-change).
    fn host_changed(&self, ask: &Value) -> Result<ask::Output, String> {
        let change = ask["ask"].as_str().unwrap_or_default().to_string();
        self.host()
            .and_then(|host| host.changed(ask))
            .map_err(|reason| format!("sluice {change}: {reason}"))
    }

    /// The socket sluice host answers on, as sluice would find it, or why
    /// there is none
    /// (flume-reads-sluices-records-on-sluice-hosts-socket).
    pub(crate) fn socket(&self) -> Result<PathBuf, String> {
        subscription::socket_from(|name| self.var(name))
    }

    /// The claim or its release that `ask` makes for flume host's socket,
    /// asked of sluice host on its own: taken on its `ok`, and refused in
    /// its words on an `error`, or naming the socket where no sluice host
    /// answers (a-worktree-names-its-one-submitter).
    fn to_submitter(&self, ask: impl FnOnce(&Path) -> Value) -> Result<(), String> {
        let submitter = self.submitter.as_deref().ok_or(
            "the sluice profile was built with no socket of flume host's to claim a worktree for",
        )?;
        let ask = ask(submitter);
        self.host().and_then(|host| host.answered(&ask))
    }

    /// sluice host's records of `branch`'s queue in `repository`, its
    /// `status <branch> --all`, kept by the version the overview gives
    /// them, the heard one where the subscription holds it: none where sluice
    /// keeps no queue for the branch, or why they could not be read.
    /// read-taken and read-entry share them.
    fn records_of(&self, repository: &str, branch: &str) -> Result<Option<Value>, String> {
        let folder = folder_of(repository);
        let overview = match ask::heard(&folder) {
            Some(heard) => heard,
            None => {
                let (_, asked) = self.overview(&folder, None).map_err(ask::Failed::words)?;
                std::sync::Arc::new(asked)
            }
        };
        let bases = bases_of(&overview);
        let names: Vec<String> = bases.iter().map(|(name, _)| name.clone()).collect();
        let Some((_, version)) = bases.iter().find(|(name, _)| name == branch) else {
            return Ok(None);
        };
        if let Some(kept) = ask::kept_at(&folder, branch, version) {
            return Ok(Some(kept));
        }
        let status = self
            .host_json(&ask::status(&folder, branch))
            .map_err(|words| format!("{branch}: {words}"))?;
        ask::keep(&folder, &names, branch, version, &status);
        Ok(Some(status))
    }

    /// sluice host's overview of the repository in `folder`, the one ask
    /// that gives both its bases and its copies, ended by `until` where it
    /// has a moment, with when it was read; kept as the folder's last, and
    /// given to what is heard of the folder.
    fn overview(
        &self,
        folder: &str,
        until: Option<Until>,
    ) -> Result<(Seconds, Value), ask::Failed> {
        let marks = ask::marks(folder);
        let overview = self.host_read(&ask::overview(folder), until)?;
        let at = now();
        ask::answered(folder, marks, &overview);
        ask::keep_overview(folder, at, &overview);
        Ok((at, overview))
    }

    /// The records of each base that `overview`, sluice host's overview of
    /// the repository in `folder` read at `at`, names: each base's kept at
    /// the version the overview gives them, else asked by `status <base>
    /// --all`. A base whose status sluice refuses was answered, and is held
    /// with its words. A read that sluice host answered whole is kept as the
    /// folder's last. One it did not is given as far as it was read, each
    /// base not answered with its words, and those of the first beside it; a
    /// read with a moment asks nothing after that one.
    fn records_in(
        &self,
        folder: &str,
        at: Seconds,
        overview: &Value,
        until: Option<Until>,
    ) -> (ask::Records, Option<String>) {
        let bases = bases_of(overview);
        let names: Vec<String> = bases.iter().map(|(name, _)| name.clone()).collect();
        let mut records: ask::Records = vec![];
        let mut unanswered = None;
        for (base, version) in bases {
            let read = match self.base_records(folder, &names, &base, &version, until) {
                Ok(records) => Ok(records),
                Err(ask::Failed::Refused(words)) => Err(words),
                Err(ask::Failed::Unanswered(words)) => {
                    unanswered.get_or_insert_with(|| words.clone());
                    Err(words)
                }
            };
            records.push((base, read));
            if until.is_some() && unanswered.is_some() {
                break;
            }
        }
        if unanswered.is_none() {
            ask::keep_whole(
                folder,
                ask::Whole {
                    at,
                    overview: overview.clone(),
                    records: records.clone(),
                },
            );
        }
        (records, unanswered)
    }

    /// The records of `base`, one of the `names` that an overview of `folder`
    /// gives, kept at `version`, else asked by `status <base> --all` and kept.
    fn base_records(
        &self,
        folder: &str,
        names: &[String],
        base: &str,
        version: &Value,
        until: Option<Until>,
    ) -> Result<Value, ask::Failed> {
        if let Some(kept) = ask::kept_at(folder, base, version) {
            return Ok(kept);
        }
        let status = self.host_read(&ask::status(folder, base), until)?;
        ask::keep(folder, names, base, version, &status);
        Ok(status)
    }

    /// The repository in `folder` as sluice host last answered it whole, or
    /// with no branch asked its last overview, with when and `words`, why
    /// the read now gave nothing; none where this process holds none.
    fn last_read(folder: &str, branches: &[&str], words: &str) -> Option<RepositoryRead> {
        let last = ask::last(folder);
        let (at, submissions, overview) = match branches {
            [] => {
                let (at, overview) = last.overview?;
                (at, vec![], overview)
            }
            branches => {
                let whole = last.whole?;
                let submissions = submissions_of(&whole.records, branches);
                (whole.at, submissions, whole.overview)
            }
        };
        Some(RepositoryRead {
            submissions,
            copies: copies_in(&overview),
            last_read: Some(LastRead {
                at,
                words: words.to_string(),
            }),
        })
    }
}

/// The host's clock, in seconds since the epoch, as the core reads its own.
fn now() -> Seconds {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|since| since.as_secs())
        .unwrap_or_default()
}

/// The newest submission of each of `branches` among `records`, each base's
/// of one repository; a base whose records were not read passed over with
/// its words.
fn submissions_of(records: &ask::Records, branches: &[&str]) -> Vec<ReadAcross> {
    let mut newest: Vec<Option<(u64, &Value, &Value)>> = vec![None; branches.len()];
    let mut passed_over = vec![];
    for (base, read) in records {
        let status = match read {
            Ok(status) => status,
            Err(words) => {
                passed_over.push(PassedOver {
                    branch: base.clone(),
                    words: words.clone(),
                });
                continue;
            }
        };
        for record in entries(status) {
            let number = record.get("id").and_then(Value::as_u64).unwrap_or_default();
            for (branch, newest) in branches.iter().zip(newest.iter_mut()) {
                if submitted_from(record, branch)
                    && newest.as_ref().is_none_or(|(id, ..)| number > *id)
                {
                    *newest = Some((number, record, status));
                }
            }
        }
    }
    branches
        .iter()
        .zip(newest)
        .map(|(branch, newest)| ReadAcross {
            read: match newest {
                Some((_, record, status)) => newest_read(branch, Some(record.clone()), status),
                None => SubmissionRead::None,
            },
            passed_over: passed_over.clone(),
        })
        .collect()
}

/// The folder the profile names a repository by in its asks of sluice
/// host: git's own repository there, or the bare repository it holds.
pub(crate) fn folder_of(repository: &str) -> String {
    Reader::at(repository).path().to_string_lossy().into_owned()
}

/// Each of `branches` read as could not be read, in `reason`, as where
/// sluice host gave no overview.
fn none_read(branches: &[&str], reason: &str) -> Vec<ReadAcross> {
    branches
        .iter()
        .map(|_| {
            SubmissionRead::CouldNotRead {
                reason: reason.to_string(),
            }
            .into()
        })
        .collect()
}

/// Each branch sluice keeps a queue for in the repository, with the
/// version of its records, as sluice host's `overview` gives them.
fn bases_of(overview: &Value) -> Vec<(String, Value)> {
    overview
        .get("branches")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|branch| {
            let name = branch.get("branch").and_then(Value::as_str)?;
            Some((name.to_string(), branch["version"].clone()))
        })
        .collect()
}

/// The `copies` of sluice host's `overview` of a repository: each remote
/// with when its last answered fetch began and ended and the words of a
/// refusal that stands, which sluice host keeps; could not read where the
/// overview has no `copies`, as a sluice host older than its keeping of
/// them gives (sluice-host-alone-fetches-and-only-when-an-act-asks).
fn copies_in(overview: &Value) -> CopiesRead {
    match overview.get("copies").and_then(Value::as_array) {
        Some(copies) => CopiesRead::Read {
            copies: copies.iter().filter_map(remote_copy).collect(),
        },
        None => CopiesRead::CouldNotRead {
            reason: "sluice host's overview gives no copies".into(),
        },
    }
}

/// sluice's answer to a forecast of `<branch>` onto `<base>`, `submit
/// <base> --check --head <branch> --json`, exiting `code`, as the seam's
/// forecast: exit 0 with `conflict` null is clear; exit 2 with
/// `conflict` is in conflict, its `paths` the files and each of its
/// `with[]` an entry ahead it meets, `#<id>` with the branch it came
/// from, none where it meets the base itself; and anything else could not
/// be read, in sluice's words. The head and the base's revision are the
/// answer's `head` and `onto`, and the words sluice's text form, under
/// which the two lines a conflicting submission's words carry name the
/// files contested and the base's revision, so a fix reads either alike
/// (a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with).
fn forecast_of(
    code: Option<i32>,
    stdout: &str,
    stderr: &str,
    args: &[&str],
    base: &str,
) -> Forecast {
    let unread = || Forecast::CouldNotRead {
        reason: words(args, stdout, stderr),
    };
    let Some(answer) = serde_json::from_str::<Value>(stdout.trim())
        .ok()
        .filter(|answer| answer.get("error").is_none())
    else {
        return unread();
    };
    let (Some(head), Some(onto)) = (text(&answer, "head"), text(&answer, "onto")) else {
        return unread();
    };
    let (head, onto) = (Revision::new(head), Revision::new(onto));
    match (code, answer.get("conflict")) {
        (Some(0), Some(Value::Null)) => Forecast::Clear { head, onto },
        (Some(2), Some(conflict @ Value::Object(_))) => {
            let files: Vec<String> = conflict
                .get("paths")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect();
            let entries = match contesters(conflict) {
                Ok(entries) => entries,
                Err(reason) => return Forecast::CouldNotRead { reason },
            };
            let with: Vec<String> = entries.iter().map(Contester::named).collect();
            let met = if with.is_empty() {
                base.to_string()
            } else {
                with.join(", ")
            };
            let contested = files.join(", ");
            let words = format!(
                "would conflict: {contested} with {met}\n\nThe files contested: {contested}.\nThe base's revision the merge queue tested against: {onto}."
            );
            Forecast::Conflict {
                head,
                onto,
                files,
                with,
                words,
                entries,
            }
        }
        _ => unread(),
    }
}

/// A take's record as the seam reads it: the base's revision it was
/// found in conflict at is the entry's `head`, the base's revision sluice
/// took, since a take's candidate is formed on the branch it is taken
/// into, whose revision a `tested.on` would name, and sluice records none
/// for a conflict found as it took the entry in.
fn as_taken(record: Value) -> Value {
    let mut record = record;
    if let Some(head) = record.get("head").cloned() {
        record["tested"] = serde_json::json!({ "on": head });
    }
    record
}

/// The hold `key_held` of a branch's `status`, none where the status has
/// none or a field of it cannot be read.
fn key_held(status: &Value) -> Option<BranchHold> {
    let held = status.get("key_held")?;
    Some(BranchHold {
        check: text(held, "check")?,
        file: text(held, "file")?,
        since: chrono::DateTime::parse_from_rfc3339(&text(held, "since")?)
            .ok()
            .and_then(|at| Seconds::try_from(at.timestamp()).ok())?,
    })
}

/// The hold of a branch's `status` where it keeps the entry `id`: its
/// `ids` names the entries whose combination it refused, and its `told`,
/// absent before sluice 0.143.0, every entry it keeps, those queued after
/// one of them among them
/// (a-key-the-tree-does-not-bear-out-holds-the-branch).
fn hold_of(status: &Value, id: &str) -> Option<BranchHold> {
    let held = status.get("key_held")?;
    ["ids", "told"]
        .into_iter()
        .filter_map(|list| held.get(list).and_then(Value::as_array))
        .flatten()
        .any(|named| named.as_u64().is_some_and(|named| named.to_string() == id))
        .then(|| key_held(status))
        .flatten()
}

/// The start of the hold that a waiting `record` of an inbox is the notice
/// of, by its delivery's key, `<id>:held-<start>`; none for any other
/// record.
fn notice_start(record: &Value) -> Option<String> {
    let key = owed(record)?;
    let (_, outcome) = key.split_once(':')?;
    let start = outcome.strip_prefix("held-")?;
    matches!(state(record), Ok(SubmissionState::Waiting)).then(|| start.to_string())
}

/// The branch's newest submission as sluice records it, or none, with the
/// hold that `status`, the branch's, gives where it waits.
fn newest_read(branch: &str, newest: Option<Value>, status: &Value) -> SubmissionRead {
    let Some(record) = newest else {
        return SubmissionRead::None;
    };
    let found = id(&record);
    if let Some(Err(reason)) = found.as_ref().map(|id| EntryId::id("sluice", id)) {
        return SubmissionRead::CouldNotRead { reason };
    }
    match (found, state(&record)) {
        (Some(id), Ok(state)) => SubmissionRead::Found {
            submission: Submission {
                branch_hold: hold_of(status, &id).filter(|_| state == SubmissionState::Waiting),
                id,
                branch: branch.into(),
                target: text(&record, "branch").unwrap_or_default(),
                state,
                request: request(&record),
                head: head(&record),
                priority: priority(&record),
            },
        },
        (None, _) => SubmissionRead::CouldNotRead {
            reason: format!("sluice gave a submission with no id: {record}"),
        },
        (_, Err(reason)) => SubmissionRead::CouldNotRead { reason },
    }
}

/// sluice's own words for a refusal, naming the command refused.
fn words(args: &[&str], stdout: &str, stderr: &str) -> String {
    format!(
        "sluice {}: {}",
        args.first().copied().unwrap_or_default(),
        refusal(stdout, stderr)
    )
}

/// The kind of sluice's error document that says that a call which sluice
/// made for the ask, as a push of the head, got no answer. sluice 0.141.2
/// states no such kind: it says `internal` for such a push and for one that
/// the forge refused alike, so both are read as refused.
const UNANSWERED: &str = "unanswered";

/// Whether sluice's JSON error states, by its kind, that a call got no
/// answer. Its message is never read for it.
fn unanswered(stdout: &str) -> bool {
    serde_json::from_str::<Value>(stdout.trim())
        .ok()
        .and_then(|answer| text(answer.get("error")?, "kind"))
        .is_some_and(|kind| kind == UNANSWERED)
}

/// What sluice said of a refusal: its JSON error's message where it gave
/// one, its errors otherwise, and what it printed where it gave neither.
fn refusal(stdout: &str, stderr: &str) -> String {
    let message = serde_json::from_str::<Value>(stdout.trim())
        .ok()
        .and_then(|answer| {
            answer
                .get("error")?
                .get("message")?
                .as_str()
                .map(str::to_string)
        });
    message.unwrap_or_else(|| {
        let stderr = stderr.trim();
        if stderr.is_empty() {
            stdout.trim().to_string()
        } else {
            stderr.to_string()
        }
    })
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_string)
}

/// The key of a decided record's `delivery` while its reader has not
/// confirmed it, `owed` or `expired`; none where sluice keeps no delivery
/// for it, as for a submission by name, or it is done, as a pull
/// request's post confirms it
/// (an-outcome-is-owed-to-the-entrys-work-until-its-reader-confirms).
fn owed(record: &Value) -> Option<String> {
    let delivery = record.get("delivery")?;
    match text(delivery, "state").as_deref() {
        Some("owed" | "expired") => text(delivery, "key"),
        _ => None,
    }
}

/// A record's id as flume names a submission.
fn id(record: &Value) -> Option<String> {
    match record.get("id")? {
        Value::Number(number) => Some(number.to_string()),
        Value::String(id) => Some(id.clone()),
        _ => None,
    }
}

/// The pull request an answer or a record names: a submit's
/// `pull_request`, or an entry's submitter `pull/<n>`, as sluice names
/// the place of an entry intake took in from a request.
fn request(record: &Value) -> Option<String> {
    if let Some(number) = record.get("pull_request").and_then(Value::as_u64) {
        return Some(number.to_string());
    }
    let from = record.get("from").and_then(|from| text(from, "worktree"))?;
    let number = from.strip_prefix("pull/")?;
    number.parse::<u64>().ok().map(|number| number.to_string())
}

/// The head a record's submission was made at, none where it gives none.
fn head(record: &Value) -> Option<Revision> {
    text(record, "head").map(Revision::new)
}

/// The priority a record's submission was made with, none where it gives
/// none (a-submission-carries-its-places-priority).
fn priority(record: &Value) -> Option<i64> {
    record.get("priority").and_then(Value::as_i64)
}

/// Where the pull request `asked` stands, from what sluice printed of it:
/// not held where it is closed or decided, a draft, which sluice takes in
/// no more, another pull request's or none at all, by the kind of sluice's
/// error; held in any other state; and any other answer could not be read.
fn request_of(asked: &str, stdout: &str, stderr: &str) -> RequestRead {
    let unread = || RequestRead::CouldNotRead {
        reason: format!(
            "pull request #{asked} could not be read: {}",
            refusal(stdout, stderr)
        ),
    };
    let not_held = |words: String| RequestRead::NotHeld { words };
    let Ok(answer) = serde_json::from_str::<Value>(stdout.trim()) else {
        return unread();
    };
    if let Some(error) = answer.get("error") {
        return match text(error, "kind").as_deref() {
            Some("not_found") => not_held(format!(
                "sluice holds no pull request #{asked}: {}",
                refusal(stdout, stderr)
            )),
            _ => unread(),
        };
    }
    let (Some(number), Some(state)) = (request(&answer), text(&answer, "state")) else {
        return unread();
    };
    if number != asked {
        return not_held(format!(
            "sluice holds pull request #{number}, not pull request #{asked}"
        ));
    }
    if ["closed", "landed", "failed", "conflict"].contains(&state.as_str()) {
        return not_held(format!("pull request #{asked} is {state}"));
    }
    match answer.get("draft").and_then(Value::as_bool) {
        Some(true) => not_held(format!("pull request #{asked} is a draft")),
        _ => RequestRead::Held,
    }
}

/// The records of the submissions that a base's status or its part of an
/// overview gives.
fn entries(of: &Value) -> impl Iterator<Item = &Value> {
    of.get("submissions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

/// The branch that each submission of a base's latest lines came from, as an
/// overview gives it: its worktree's, or `pull/<n>` for a pull request's.
fn recent_from(view: &Value) -> impl Iterator<Item = &str> {
    view.get("recent_from")
        .and_then(Value::as_object)
        .into_iter()
        .flat_map(|from| from.values())
        .filter_map(Value::as_str)
}

/// Whether `view`, a base's part of an overview, names `branch` as what one
/// of its entries or its latest lines came from.
fn names(view: &Value, branch: &str) -> bool {
    entries(view).any(|record| submitted_from(record, branch))
        || recent_from(view).any(|from| from == branch)
}

/// Whether `view`, a base's part of an overview, can hold a branch that it
/// does not name: its latest lines name a pull request by its number alone,
/// and one that sluice could not read names nothing.
fn may_name(view: &Value) -> bool {
    view.get("unread").is_some_and(|unread| !unread.is_null())
        || recent_from(view).any(|from| from.starts_with("pull/"))
}

/// Whether a record was submitted from `branch`: by a worktree on it, or
/// by intake from a pull request opened from it, which sluice records as
/// `from.head`.
fn submitted_from(record: &Value, branch: &str) -> bool {
    let from = record.get("from");
    let by = |key| from.and_then(|from| text(from, key));
    by("worktree").as_deref() == Some(branch) || by("head").as_deref() == Some(branch)
}

/// Each branch an answer of sluice's names in its `unread`, as `sluice
/// inbox --json` names a branch whose records it could not read, with
/// sluice's words.
fn unread(answer: &Value) -> Vec<PassedOver> {
    answer
        .get("unread")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|unread| {
            Some(PassedOver {
                branch: text(unread, "branch")?,
                words: format!("sluice inbox: {}", text(unread, "error")?),
            })
        })
        .collect()
}

/// The files a conflict record contests.
fn contested(record: &Value) -> Vec<String> {
    record
        .get("conflict")
        .and_then(|conflict| conflict.get("paths"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .map(str::to_string)
        .collect()
}

/// The entries a conflict, a record's `conflict` or a forecast's, names
/// in its `with[]`: each by its `id` and what submitted it, the branch its
/// `from.head` names, else its `from.worktree`; none where it met the base
/// itself. A record, a forecast and a submit's decided answer read them
/// alike
/// (a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with).
/// They are all of them or none is read: an id that no event could hold, or
/// more entries than one holds, is why the conflict was not read.
fn contesters(conflict: &Value) -> Result<Vec<Contester>, String> {
    const CALL: &str = "sluice's conflict";
    let with = conflict.get("with").and_then(Value::as_array);
    let mut entries = vec![];
    for entry in with.into_iter().flatten() {
        let Some(id) = id(entry) else { continue };
        let from = entry
            .get("from")
            .and_then(|from| text(from, "head").or_else(|| text(from, "worktree")));
        entries.push(doors::entry(CALL, &id, from.as_deref())?);
    }
    doors::entries(CALL, entries)
}

/// The entries a conflict record conflicts with, each by its id and
/// what submitted it, as sluice's forecast names them.
fn contested_with(record: &Value) -> Vec<String> {
    record
        .get("conflict")
        .and_then(|conflict| conflict.get("with"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let from = entry.get("from");
            let by = |key| from.and_then(|from| text(from, key)).unwrap_or_default();
            Some(format!(
                "#{} ({}, {})",
                id(entry)?,
                by("agent"),
                by("worktree")
            ))
        })
        .collect()
}

/// A decided record's words: sluice's notice, or where a record holds
/// none, its state and the checks that failed, or the files contested
/// and the entries it conflicts with.
fn said(record: &Value) -> String {
    text(record, "notice").unwrap_or_else(|| {
        let state = text(record, "state").unwrap_or_default();
        let named = match state.as_str() {
            "conflict" => {
                let with = contested_with(record);
                let files = contested(record).join(", ");
                match with.is_empty() {
                    true => files,
                    false => format!("{files} with {}", with.join(", ")),
                }
            }
            _ => record
                .get("failed")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|check| text(check, "task"))
                .collect::<Vec<String>>()
                .join(", "),
        };
        let branch = text(record, "branch").unwrap_or_default();
        match named.is_empty() {
            true => format!("{state} on {branch}"),
            false => format!("{state} on {branch}: {named}"),
        }
    })
}

/// A record's state as the seam names it, or the state sluice gave that
/// the seam has no name for.
fn state(record: &Value) -> Result<SubmissionState, String> {
    let name = text(record, "state").unwrap_or_default();
    Ok(match name.as_str() {
        "queued" | "waiting" => SubmissionState::Waiting,
        // Tested and passed, or landing: under the merge queue's hand
        // still, undecided until it lands (sluice 0.110.0's states).
        "testing" | "passed" | "landing" => SubmissionState::UnderTest,
        "landed" => SubmissionState::Landed {
            commit: Revision::new(text(record, "landed_as").ok_or("a landing names no commit")?),
        },
        "failed" => SubmissionState::Failed {
            words: said(record),
        },
        "conflict" => SubmissionState::Conflict {
            files: contested(record),
            base: record
                .get("tested")
                .and_then(|tested| text(tested, "on"))
                .map(Revision::new),
            words: said(record),
            with: record
                .get("conflict")
                .map(contesters)
                .transpose()?
                .unwrap_or_default(),
        },
        "withdrawn" => SubmissionState::Withdrawn,
        // 152: held, the forge having refused its landing.
        "refused" => SubmissionState::Held {
            words: record
                .get("refused")
                .and_then(|refused| text(refused, "words"))
                .unwrap_or_else(|| HELD_UNSAID.into()),
        },
        other => return Err(format!("sluice gave a submission in the state {other:?}")),
    })
}

/// A branch's settings in the policy: its own table, or the first pattern
/// with one `*` that names it.
fn branch_table<'a>(policy: &'a toml::Table, base: &str) -> Option<&'a toml::Table> {
    let branches = policy.get("branches")?.as_table()?;
    if let Some(table) = branches.get(base).and_then(toml::Value::as_table) {
        return Some(table);
    }
    branches.iter().find_map(|(pattern, table)| {
        let (before, after) = pattern.split_once('*')?;
        (base.len() >= before.len() + after.len()
            && base.starts_with(before)
            && base.ends_with(after))
        .then(|| table.as_table())
        .flatten()
    })
}

/// The policy at the base's revision: the local base's, else a remote's
/// tracking copy's; none where neither holds one, and refused where one of
/// them stands and cannot be read. Read in flume's own
/// process, with no git process (flumes-reads-start-no-git-process).
fn policy(repository: &str, base: &str) -> Result<Option<toml::Table>, String> {
    let reader = Reader::at(repository);
    let mut revisions = vec![format!("refs/heads/{base}")];
    revisions.extend(
        reader
            .remotes()?
            .into_iter()
            .map(|remote| format!("refs/remotes/{remote}/{base}")),
    );
    for revision in revisions {
        if reader.reference(&revision)?.is_none() {
            continue;
        }
        if let Some(text) = reader.file(&revision, POLICY)? {
            return text
                .parse::<toml::Table>()
                .map(Some)
                .map_err(|error| format!("{POLICY} at {revision}: {error}"));
        }
    }
    Ok(None)
}

/// Where the policy lands a base
/// (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Lands {
    /// On the remote the base's table names.
    On(String),
    /// On the local branch, the base's table naming no remote.
    Locally,
    /// Nowhere: the policy names no table for the base, or no revision of
    /// it holds a policy, so sluice lands no such base.
    Not,
}

/// Where the policy at the base's revision lands `base`.
fn lands(repository: &str, base: &str) -> Result<Lands, String> {
    policy(repository, base).map(|policy| lands_by(&policy, base))
}

/// Where `policy` lands `branch`.
fn lands_by(policy: &Option<toml::Table>, branch: &str) -> Lands {
    let table = policy
        .as_ref()
        .and_then(|policy| branch_table(policy, branch));
    match table.map(|table| table.get("remote").and_then(toml::Value::as_str)) {
        Some(Some(remote)) => Lands::On(remote.to_string()),
        Some(None) => Lands::Locally,
        None => Lands::Not,
    }
}

/// What the policy says of where a branch lands, as the seam gives it.
fn lives(read: Result<Lands, String>) -> BaseLives {
    match read {
        Ok(Lands::On(remote)) => BaseLives::Remote { remote },
        Ok(Lands::Locally) => BaseLives::Local,
        Ok(Lands::Not) => BaseLives::Unlanded,
        Err(reason) => BaseLives::Refused { reason },
    }
}

/// The remote the policy lands `base` on, none where it lands it locally
/// or not at all.
pub fn base_remote(repository: &str, base: &str) -> Result<Option<String>, String> {
    Ok(match lands(repository, base)? {
        Lands::On(remote) => Some(remote),
        Lands::Locally | Lands::Not => None,
    })
}

/// The step a place's readiness names where sluice's equip answered no
/// step it could read.
pub const EQUIP: &str = "sluice equip";

/// What sluice says of a place, for the resolver to hand the place
/// profile, which no profile calls
/// (a-profile-implements-its-seams-interface-and-nothing-of-the-core): its
/// readiness, sluice's equipping of it, whose answer [`equipped`] reads;
/// `sluice release`, its teardown, and `sluice release --accept-failure`,
/// which lets go of a place that was never equipped; and the remote the base
/// lands on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ForPlace {
    /// The readiness, as a shell line: `sluice equip <base> --at
    /// <revision> --json`, the revision the place's launch read; none
    /// where no revision was given, as for a teardown.
    pub equip: Option<String>,
    /// The teardown, as a shell line.
    pub teardown: String,
    /// What ends the runs that sluice holds for the place and frees its
    /// ports, and runs neither the toolchain nor the release command of the
    /// policy, as a shell line.
    pub lets_go: String,
    pub base_remote: Option<String>,
}

/// What sluice says of a place on `base` in `repository`, its readiness
/// asked at `revision`, the revision its launch read, where one is given.
/// Only where the base lives is read of the policy here: what equips the
/// place is sluice's to read, at that revision.
pub fn for_place(
    repository: &str,
    base: &str,
    revision: Option<&Revision>,
) -> Result<ForPlace, String> {
    Ok(ForPlace {
        equip: revision
            .map(|revision| shell::words(["sluice", "equip", base, "--at", &revision.0, "--json"])),
        teardown: "sluice release".into(),
        lets_go: "sluice release --accept-failure".into(),
        base_remote: base_remote(repository, base)?,
    })
}

/// The readiness's steps from what `sluice equip --json` printed, whether
/// it passed, on its output and on its errors: each of its `steps[]`, in
/// order, with its outcome and its words cut as any step's are. Where it
/// answered no step it could read, a refusal, an answer that is not its
/// form or a sluice that could not run, they are one failed step,
/// [`EQUIP`], with sluice's message, else its errors, else what it
/// printed; where it failed with every step it answered passed, that step
/// follows them.
pub fn equipped(passed: bool, printed: &str, errors: &str) -> Vec<ReadyStep> {
    let answer = serde_json::from_str::<Value>(printed.trim()).ok();
    let steps = answer
        .as_ref()
        .filter(|answer| answer.get("error").is_none())
        .and_then(|answer| answer.get("steps")?.as_array())
        .and_then(|steps| {
            steps
                .iter()
                .map(|step| {
                    Some(ReadyStep {
                        step: text(step, "step")?,
                        passed: step.get("passed")?.as_bool()?,
                        words: shell::tail(step.get("words")?.as_str()?),
                    })
                })
                .collect::<Option<Vec<ReadyStep>>>()
        });
    let refused = || ReadyStep {
        step: EQUIP.into(),
        passed: false,
        words: shell::tail(&refusal(printed, errors)),
    };
    match steps {
        Some(steps) if passed || steps.iter().any(|step| !step.passed) => steps,
        Some(mut steps) => {
            steps.push(refused());
            steps
        }
        None => vec![refused()],
    }
}

impl Sluice {
    /// A submit of `branch` to `target`, `ask` asked of sluice host on its
    /// socket, answered: refused where the sluice host there is too old to
    /// merge it by itself, as its hello names it, or refuses it, its
    /// `claimed` refusal among them, in sluice's words; a request held, the
    /// entry it took in, or the entry with the outcome sluice decided as it
    /// took it in; a take's entry, which has no `asked` head, read as
    /// [`as_taken`] reads it. An entry of another commit than `asked` is
    /// answered as another. Where sluice host gives no answer, or its error
    /// is of the kind [`UNANSWERED`], the submit is unanswered. It starts
    /// no sluice command (a-worktree-names-its-one-submitter).
    fn submitted(
        &self,
        place: &PlaceRef,
        ask: &Value,
        branch: &str,
        target: &str,
        asked: Option<&Revision>,
    ) -> Submitted {
        let args = ["submit"];
        let _marked = ask::mark(&folder_of(&place.repository));
        let host = match self.host() {
            Ok(host) => host,
            Err(reason) => {
                return Submitted::Unanswered {
                    reason: format!("sluice submit: {reason}"),
                }
            }
        };
        // No work is handed to a sluice too old to merge it by itself, its
        // release read from sluice host's hello on the connection the
        // submit is asked on
        // (flume-hands-no-work-to-a-merge-queue-too-old-to-merge-it-by-itself).
        if let Err(reason) = merges_by_itself(host.version()) {
            return Submitted::Refused { reason };
        }
        let (success, stdout, stderr) = match host.submitted(ask) {
            Ok(output) => (output.code == 0, output.stdout, output.stderr),
            Err(failed) => {
                return match failed.of("submit") {
                    ask::Failed::Unanswered(reason) => Submitted::Unanswered { reason },
                    ask::Failed::Refused(reason) => Submitted::Refused { reason },
                }
            }
        };
        // A submission sluice found decided as it took it in is answered
        // with its record, exiting as the outcome does, and confirmed for
        // the place below.
        let entry = serde_json::from_str::<Value>(stdout.trim())
            .ok()
            .filter(|entry| entry.get("error").is_none())
            .filter(|entry| success || entry.get("state").is_some());
        let Some(entry) = entry else {
            let reason = words(&args, &stdout, &stderr);
            return match unanswered(&stdout) {
                true => Submitted::Unanswered { reason },
                false => Submitted::Refused { reason },
            };
        };
        let entry = match asked {
            None => as_taken(entry),
            Some(_) => entry,
        };
        // On a base that takes pull requests, sluice answers the request
        // it opened or updated and no entry where intake has not taken it
        // in, which a later intake does; and a request closed without
        // landing, exiting as a failure does.
        let Some(id) = id(&entry) else {
            return match (request(&entry), success) {
                (Some(request), true) => Submitted::Requested { request },
                (Some(request), false) => Submitted::Refused {
                    reason: format!(
                        "sluice submit: pull request #{request} is {}",
                        text(&entry, "state").unwrap_or_default()
                    ),
                },
                (None, _) => Submitted::Refused {
                    reason: format!("sluice submit answered no entry: {entry}"),
                },
            };
        };
        // sluice may have taken the work in under it, and nothing can ask
        // after it, so the caller hears that it is not known.
        if let Err(why) = EntryId::id("sluice submit", &id) {
            return Submitted::Refused {
                reason: format!("what came of the submit is not known: {why}"),
            };
        }
        let state = match entry.get("state") {
            Some(_) => match state(&entry) {
                Ok(state) => state,
                Err(reason) => return Submitted::Refused { reason },
            },
            None => SubmissionState::Waiting,
        };
        // The commit that the submission sluice names has, which is another
        // than the one asked for where the submission's number was used
        // before. An earlier sluice says none.
        let holds = text(&entry, "head_revision").map(Revision::new);
        let another = asked.is_some_and(|asked| holds.as_ref().is_some_and(|of| of != asked));
        // The entry's id is sluice's, whichever entry it gives back.
        let submission = Submission {
            id,
            branch: branch.into(),
            target: target.into(),
            state,
            request: request(&entry),
            head: holds.or_else(|| head(&entry)),
            priority: priority(&entry),
            branch_hold: None,
        };
        if another {
            return Submitted::Another { submission };
        }
        if !matches!(
            submission.state,
            SubmissionState::Landed { .. }
                | SubmissionState::Failed { .. }
                | SubmissionState::Conflict { .. }
        ) {
            return Submitted::Submitted { submission };
        }
        // sluice hands a decided answer over by the submit and keeps it
        // owed until its reader confirms it, which flume does by its key
        // once it has acted on it; until then an inbox may hand it over
        // too (flume-confirms-an-outcome-only-once-it-acted-on-it).
        match self.outcome(&entry, place) {
            Ok(outcome) => Submitted::Decided {
                submission,
                outcome,
                key: owed(&entry),
            },
            Err(reason) => Submitted::Refused { reason },
        }
    }
}

impl MergeQueue for Sluice {
    fn plugin(&self) -> Option<&str> {
        Some("sluice")
    }

    fn submit(
        &self,
        place: &PlaceRef,
        of: &SubmissionOf,
        head: &SubmitHead,
        priority: i64,
    ) -> Submitted {
        // A base place's branch is submitted by name from the repository,
        // which holds no worktree of it, and every other place from its
        // worktree (a-submission-by-name-is-the-branchs-own-work).
        // Each submission names the place's drive, `local` among them, so
        // sluice keeps it in its store of that drive
        // (a-submissions-drive-is-the-one-its-caller-names), and no caller,
        // so sluice names the worktree as its submitter and no session.
        let (folder, named, asked) = match head {
            SubmitHead::Branch { branch, revision } => {
                let reader = Reader::at(&place.repository);
                let folder = reader.path().to_string_lossy().into_owned();
                (folder, Some(branch.as_str()), revision)
            }
            SubmitHead::Worktree { head } => (place.location.clone(), None, head),
        };
        // sluice takes no commit with the ask: it reads the head itself as it
        // takes it, which can be a later one. `asked` is what this ask would
        // name, and until it does the answer is held against it.
        let ask = ask::submit(
            &folder,
            &place.base,
            named,
            &place.drive,
            priority,
            Some(of),
        );
        self.submitted(place, &ask, &place.branch, &place.base, Some(asked))
    }

    fn checks(&self, place: &PlaceRef) -> String {
        format!("sluice exec {}", place.base)
    }

    fn refresh(&self, _place: &PlaceRef) -> Option<String> {
        Some(REFRESH.into())
    }

    fn take(&self, place: &PlaceRef, _revision: &Revision, priority: i64) -> Submitted {
        // The base by name into the base place's branch, from the
        // repository, which holds no worktree of either; sluice takes the
        // base's head as it stands, which flume read as the revision.
        let ask = ask::submit(
            &Reader::at(&place.repository).path().to_string_lossy(),
            &place.branch,
            Some(&place.base),
            &place.drive,
            priority,
            None,
        );
        self.submitted(place, &ask, &place.base, &place.branch, None)
    }

    fn claim_worktree(&self, place: &PlaceRef) -> WorktreeClaimed {
        // flume host's own socket names the submitter, so sluice takes the
        // claim only from the process serving it, flume host
        // (a-worktree-names-its-one-submitter).
        match self.to_submitter(|socket| ask::claim(&place.location, &place.branch, socket)) {
            Ok(()) => WorktreeClaimed::Taken,
            Err(reason) => WorktreeClaimed::Refused { reason },
        }
    }

    fn release_worktree(&self, place: &PlaceRef) -> WorktreeReleased {
        match self.to_submitter(|socket| ask::release_claim(&place.location, socket)) {
            Ok(()) => WorktreeReleased::Released,
            Err(reason) => WorktreeReleased::Refused { reason },
        }
    }

    fn read_taken(&self, repository: &str, branch: &str, base: &str) -> ReadAcross {
        let status = match self.records_of(repository, branch) {
            Ok(Some(status)) => status,
            Ok(None) => return SubmissionRead::None.into(),
            Err(reason) => return SubmissionRead::CouldNotRead { reason }.into(),
        };
        let newest = status
            .get("submissions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|record| {
                record
                    .get("from")
                    .and_then(|from| text(from, "head"))
                    .as_deref()
                    == Some(base)
            })
            .max_by_key(|record| record.get("id").and_then(Value::as_u64).unwrap_or_default())
            .cloned()
            .map(as_taken);
        newest_read(base, newest, &status).into()
    }

    /// The take `id` in sluice's records of `branch`, read as
    /// [`as_taken`] reads the newest one, a conflict at the entry's `head`.
    /// sluice keeps every entry, so records that lack one it answered are
    /// most often older than it: its fetch of a branch's records can put
    /// back those from before the entry's own write, and a branch it could
    /// not read is named at version 0, whose records kept may be old. So the
    /// entry is gone only where the records hold a later number, as after
    /// a move of the queue's home; otherwise it could not be read
    /// (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask,
    /// flume-reads-sluices-records-on-sluice-hosts-socket).
    fn read_take(&self, repository: &str, branch: &str, base: &str, id: &str) -> SubmissionRead {
        let status = match self.records_of(repository, branch) {
            Ok(status) => status.unwrap_or_default(),
            Err(reason) => return SubmissionRead::CouldNotRead { reason },
        };
        let records = || {
            status
                .get("submissions")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
        };
        if let Some(record) = records().find(|record| self::id(record).as_deref() == Some(id)) {
            return newest_read(base, Some(as_taken(record.clone())), &status);
        }
        let later = id.parse::<u64>().is_ok_and(|id| {
            records().any(|record| {
                record
                    .get("id")
                    .and_then(Value::as_u64)
                    .is_some_and(|number| number > id)
            })
        });
        match later {
            true => SubmissionRead::None,
            false => SubmissionRead::CouldNotRead {
                reason: format!(
                    "sluice's records of {branch} hold neither #{id} nor a later entry, so they may be older than it"
                ),
            },
        }
    }

    /// The record of the entry `id` in sluice's records of `branch`, read
    /// from sluice host's status of the branch, kept by its version as
    /// read-taken keeps it: the entry with its state, its branch what
    /// submitted it, the branch its `from.head` names, else its
    /// `from.worktree`; none where the records hold no such entry or sluice
    /// keeps no queue for `branch`. It starts no sluice command and makes
    /// no call to a remote
    /// (a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with,
    /// flume-reads-sluices-records-on-sluice-hosts-socket).
    fn read_entry(&self, repository: &str, branch: &str, id: &str) -> SubmissionRead {
        let status = match self.records_of(repository, branch) {
            Ok(Some(status)) => status,
            Ok(None) => return SubmissionRead::None,
            Err(reason) => return SubmissionRead::CouldNotRead { reason },
        };
        let record = status
            .get("submissions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .find(|record| self::id(record).as_deref() == Some(id))
            .cloned();
        let from = record
            .as_ref()
            .and_then(|record| record.get("from"))
            .and_then(|from| text(from, "head").or_else(|| text(from, "worktree")))
            .unwrap_or_default();
        newest_read(&from, record, &status)
    }

    /// The submission `id` of `base` taken out of its queue, asked of sluice
    /// host as a change is, which starts no sluice command
    /// (sluice-host-sends-a-line-every-ten-seconds-while-it-makes-a-change).
    /// Where sluice refuses, the submission is read by its number: one that
    /// left the queue is decided, and any other answer is refused, in
    /// sluice's words of the withdraw.
    fn withdraw(&self, repository: &str, base: &str, id: &str) -> Withdrawal {
        let Ok(number) = id.parse::<u64>() else {
            return Withdrawal::Refused {
                reason: format!("sluice withdraw: {id} is no submission's number"),
            };
        };
        let folder = folder_of(repository);
        let _marked = ask::mark(&folder);
        let ask = ask::withdraw(&folder, base, number);
        let output = match self.host_changed(&ask) {
            Ok(output) => output,
            Err(reason) => return Withdrawal::Refused { reason },
        };
        let refused = || Withdrawal::Refused {
            reason: words(&["withdraw"], &output.stdout, &output.stderr),
        };
        if output.code == 0 {
            let answer: Value = serde_json::from_str(output.stdout.trim()).unwrap_or_default();
            return match text(&answer, "state").as_deref() {
                _ if answer["asked"] == true => Withdrawal::Asked,
                Some("withdrawn") => Withdrawal::Withdrawn,
                _ => refused(),
            };
        }
        match self.read_entry(repository, base, id) {
            SubmissionRead::Found { submission } => match submission.state {
                SubmissionState::Landed { .. }
                | SubmissionState::Failed { .. }
                | SubmissionState::Conflict { .. }
                | SubmissionState::Withdrawn => Withdrawal::Decided,
                SubmissionState::Waiting
                | SubmissionState::UnderTest
                | SubmissionState::Held { .. } => refused(),
            },
            _ => refused(),
        }
    }

    /// Where the pull request of the place's worktree stands, asked of
    /// sluice host in one `submit` ask with `status`, which submits
    /// nothing: no other read of sluice's gives a request that it has not
    /// taken in. sluice reads one of a worktree alone, so a place with none,
    /// a base place, could not be read.
    fn read_request(&self, place: &PlaceRef, request: &str) -> RequestRead {
        if !Path::new(&place.location).is_dir() {
            return RequestRead::CouldNotRead {
                reason: format!(
                    "sluice reads a pull request from its worktree, and {} has none, so pull request #{request} is unread",
                    place.branch
                ),
            };
        }
        let ask = ask::request_status(&place.location, &place.base);
        match self
            .host()
            .and_then(|host| host.submitted(&ask).map_err(ask::Failed::words))
        {
            Ok(output) => request_of(request, &output.stdout, &output.stderr),
            Err(reason) => RequestRead::CouldNotRead {
                reason: format!("pull request #{request} could not be read: {reason}"),
            },
        }
    }

    fn inbox(&self, place: &PlaceRef) -> Inbox {
        // Each outcome owed is handed over again until flume confirms it
        // once it has acted on it, so one a settle could not act on comes
        // to the next; never `--confirm`, which would confirm on receipt
        // one the profile then drops
        // (flume-confirms-an-outcome-only-once-it-acted-on-it). It is asked
        // of sluice host on its socket, as `sluice inbox --json` in the
        // place asks it, and never as a sluice command
        // (flume-reads-sluices-records-on-sluice-hosts-socket;
        // residents-ask-each-other-by-socket). When sluice host gives no
        // answer, the inbox could not be read, in the socket's words, and
        // the next settle asks again; the host's service manager starts
        // sluice host, and flume starts none
        // (the-service-manager-starts-each-resident).
        let args = ["inbox", "--json"];
        let agent = self.var("SLUICE_AGENT");
        let ask = ask::inbox(&place.location, agent.as_deref().and_then(|a| a.to_str()));
        let (success, stdout, stderr) =
            match self.host_output(&ask, None).map_err(ask::Failed::words) {
                Ok(output) => (output.code == 0, output.stdout, output.stderr),
                Err(reason) => return Inbox::CouldNotRead { reason },
            };
        let answer = serde_json::from_str::<Value>(stdout.trim()).ok();
        let records = answer
            .as_ref()
            .and_then(|answer| answer.get("outcomes").and_then(Value::as_array).cloned());
        let mut passed_over = answer.as_ref().map(unread).unwrap_or_default();
        // sluice exits as a failure where it passed a branch over, having
        // answered every other branch's outcomes.
        let Some(records) =
            records.filter(|records| success || !records.is_empty() || !passed_over.is_empty())
        else {
            return Inbox::CouldNotRead {
                reason: words(&args, &stdout, &stderr),
            };
        };
        let mut outcomes = vec![];
        for record in &records {
            let reading = match text(record, "state").as_deref() {
                _ if notice_start(record).is_some() => match self.notice_of(record, place) {
                    Ok(Some(notice)) => Ok(notice),
                    // The hold ended, and sluice gives its notice no more.
                    Ok(None) => continue,
                    Err(reason) => Err(reason),
                },
                Some("landed" | "failed" | "conflict") => self.outcome(record, place),
                // A landing the forge refused, held, with the notice whole
                // as its words.
                Some("refused") => Ok(SubmissionOutcome::Held {
                    words: said(record),
                }),
                state => Err(format!(
                    "sluice gave an outcome in the state {:?}",
                    state.unwrap_or_default()
                )),
            };
            let handed = match id(record) {
                Some(submission) => {
                    EntryId::id("sluice", &submission)
                        .and(reading)
                        .map(|outcome| Owed {
                            submission,
                            outcome,
                            key: owed(record),
                        })
                }
                None => Err(format!("sluice gave an outcome with no id: {record}")),
            };
            match handed {
                Ok(handed) => outcomes.push(handed),
                // Left owed, unconfirmed, and passed over by its branch, so
                // status names it and a later inbox hands it over again.
                Err(reason) => passed_over.push(PassedOver {
                    branch: text(record, "branch").unwrap_or_default(),
                    words: match id(record) {
                        Some(id) => format!("#{id}: {reason}"),
                        None => reason,
                    },
                }),
            }
        }
        Inbox::Outcomes {
            outcomes,
            passed_over,
        }
    }

    /// One `confirm` ask on sluice host's socket, as `sluice confirm
    /// <key> --json` in the place asks it, and never a sluice command
    /// (residents-ask-each-other-by-socket). sluice host takes it as a
    /// change, so each line it sends is waited for within its bound and
    /// the whole answer is not
    /// (sluice-host-sends-a-line-every-ten-seconds-while-it-makes-a-change).
    /// Code 0, confirmed now or before, and code 1, nothing owed under the
    /// key, are each confirmed; any other answer, and no answer, leave the
    /// outcome owed for the next inbox in their words.
    fn confirm(&self, place: &PlaceRef, key: &str) -> Confirmed {
        let args = ["confirm", key, "--json"];
        let agent = self.var("SLUICE_AGENT");
        let ask = ask::confirm(
            &place.location,
            key,
            agent.as_deref().and_then(|a| a.to_str()),
        );
        match self.host_changed(&ask) {
            Ok(output) if matches!(output.code, 0 | 1) => Confirmed::Confirmed,
            Ok(output) => Confirmed::CouldNotRead {
                reason: words(&args, &output.stdout, &output.stderr),
            },
            Err(reason) => Confirmed::CouldNotRead { reason },
        }
    }

    fn read_submissions(&self, repository: &str, branches: &[&str]) -> Vec<ReadAcross> {
        let folder = folder_of(repository);
        match self.overview(&folder, None) {
            Ok((at, overview)) => {
                let (records, _) = self.records_in(&folder, at, &overview, None);
                submissions_of(&records, branches)
            }
            Err(failed) => none_read(branches, &failed.words()),
        }
    }

    /// The branch's newest submission by the overview that the subscription
    /// heard last. Where no base of it can name the branch, sluice host is
    /// asked nothing. Else the place's base and each base that names it are
    /// read, each base's records kept at the version the overview gives them,
    /// or asked by one `status <base> --all`. The records of a base kept at
    /// that version say whether it names the branch, before the overview
    /// does, which holds the live entries and the latest few decided ones.
    fn heard(&self, repository: &str, base: &str, branch: &str) -> Option<ReadAcross> {
        let folder = folder_of(repository);
        let overview = ask::heard(&folder)?;
        let bases = bases_of(&overview);
        let named: std::collections::BTreeSet<&str> = overview
            .get("branches")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|view| {
                let own = view["branch"] == base;
                names(view, branch) || (own && may_name(view))
            })
            .filter_map(|view| view["branch"].as_str())
            .collect();
        let mut picked = ask::picked(&folder, &bases, |base, records| match records {
            Some(records) => entries(records).any(|record| submitted_from(record, branch)),
            None => named.contains(base),
        });
        if picked.is_empty() {
            return Some(SubmissionRead::None.into());
        }
        if !picked.iter().any(|(name, _)| name == base) {
            picked.extend(bases.iter().find(|(name, _)| name == base).cloned());
        }
        let names: Vec<String> = bases.into_iter().map(|(name, _)| name).collect();
        let records: ask::Records = picked
            .into_iter()
            .map(|(base, version)| {
                let read = self.base_records(&folder, &names, &base, &version, None);
                (base, read.map_err(ask::Failed::words))
            })
            .collect();
        submissions_of(&records, &[branch]).pop()
    }

    /// Nothing: sluice's queue moves on its own once submitted, whichever
    /// way runs it, and the settles' reads start sluice's host process
    /// where work waits and none runs, so no sluice command is run.
    fn step(&self, _repository: &str, _base: &str) -> Stepped {
        Stepped::MovesOnItsOwn
    }

    /// Where `.config/sluice.toml`, as the host's copy holds it, lands
    /// the base: on the remote its table names, in the host's own branch
    /// where it names none, and nowhere where the policy names no table
    /// for the base, which the core reads at origin; or why the policy
    /// could not be read
    /// (a-places-base-is-read-where-its-merge-queue-lands-it-else-at-origin).
    /// Read in flume's own process, with no git process, no call to a
    /// remote and no sluice command: the host's fetcher reads the head
    /// there for an act
    /// (sluice-host-alone-fetches-and-only-when-an-act-asks,
    /// flume-reads-whether-a-host-runs-sluice-from-one-fact).
    fn base_lives(&self, repository: &str, base: &str) -> BaseLives {
        lives(lands(repository, base))
    }

    /// Where the policy lands the branch, read at the branch where the copy
    /// holds a ref of it, else at `base`, whose policy `sluice branch
    /// create` opens it by; nowhere where that names no table for it.
    fn branch_lives(&self, repository: &str, branch: &str, base: &str) -> BaseLives {
        let read = match lands(repository, branch) {
            Ok(Lands::Not) => policy(repository, base).map(|policy| lands_by(&policy, branch)),
            read => read,
        };
        lives(read)
    }

    /// The base where its table lands it, as the host's copy holds it,
    /// with no call to a remote: `refs/remotes/<remote>/<base>` where the
    /// table names a remote, refused naming that ref where the copy lacks
    /// it; the local base where it names none; and none where the policy
    /// names no table for the base
    /// (sluice-host-alone-fetches-and-only-when-an-act-asks). Read in
    /// flume's own process, with no git process
    /// (flumes-reads-start-no-git-process).
    fn base_held(&self, repository: &str, base: &str) -> BaseRevision {
        let at = match lands(repository, base) {
            Ok(Lands::On(remote)) => format!("refs/remotes/{remote}/{base}"),
            Ok(Lands::Locally) => format!("refs/heads/{base}"),
            Ok(Lands::Not) => return BaseRevision::Unlanded,
            Err(reason) => return BaseRevision::Refused { reason },
        };
        match Reader::at(repository).commit(&at) {
            Ok(revision) => BaseRevision::At {
                revision: Revision::new(revision),
            },
            Err(_) => BaseRevision::Refused {
                reason: format!("the host's copy of {repository} holds no {at}"),
            },
        }
    }

    /// The `copies` of sluice host's overview of the repository, as
    /// [`copies_in`] reads them; could not read where sluice host does not
    /// answer (sluice-host-alone-fetches-and-only-when-an-act-asks).
    fn copies(&self, repository: &str) -> CopiesRead {
        match self.overview(&folder_of(repository), None) {
            Ok((_, overview)) => copies_in(&overview),
            Err(failed) => CopiesRead::CouldNotRead {
                reason: failed.words(),
            },
        }
    }

    /// The submissions and the copies from one ask of sluice host's
    /// overview of the repository, so a status asks it once for each
    /// repository; with no branch, no base's records are asked. The read
    /// ends by `until`, whatever number of asks it takes. Where sluice host
    /// does not answer it whole by then, on its bound, on no socket or on a
    /// connection it closed, the last whole read is given, or with no branch
    /// the last overview, with its time and why. Where this process holds
    /// none, what was not answered could not be read, in the failure's
    /// words. A refusal in sluice's own words is its answer, and is given so
    /// (a-read-holds-each-change-before-its-ask-and-waits-for-no-pass).
    fn read_repository(
        &self,
        repository: &str,
        branches: &[&str],
        until: std::time::Instant,
    ) -> RepositoryRead {
        let folder = folder_of(repository);
        let until = Some(Until::new(until));
        let (at, overview) = match self.overview(&folder, until) {
            Ok(read) => read,
            Err(failed) => {
                let last = match &failed {
                    ask::Failed::Unanswered(words) => Sluice::last_read(&folder, branches, words),
                    ask::Failed::Refused(_) => None,
                };
                let reason = failed.words();
                return last.unwrap_or_else(|| RepositoryRead {
                    submissions: none_read(branches, &reason),
                    copies: CopiesRead::CouldNotRead { reason },
                    last_read: None,
                });
            }
        };
        let submissions = match branches {
            [] => vec![],
            branches => {
                let (records, unanswered) = self.records_in(&folder, at, &overview, until);
                match unanswered {
                    None => submissions_of(&records, branches),
                    Some(words) => match Sluice::last_read(&folder, branches, &words) {
                        Some(last) => return last,
                        None => none_read(branches, &words),
                    },
                }
            }
        };
        RepositoryRead {
            submissions,
            copies: copies_in(&overview),
            last_read: None,
        }
    }

    /// Whether the policy, as the repository holds `base` and each
    /// remote's copy of it, names a table for `base`: read with no fetch
    /// and nothing run, so it moves nothing.
    fn lands_on(&self, repository: &str, base: &str) -> LandsOn {
        match policy(repository, base) {
            Ok(None) => LandsOn::Not {
                reason: format!("no {POLICY} at {base} or a remote's {base}"),
            },
            Ok(Some(policy)) if branch_table(&policy, base).is_none() => LandsOn::Not {
                reason: format!("{POLICY} names no table for {base} under [branches]"),
            },
            Ok(Some(_)) => LandsOn::Lands,
            Err(reason) => LandsOn::CouldNotRead { reason },
        }
    }

    /// `sluice branch create <branch> --from <base> --json` in the
    /// repository: the revision sluice made the branch at, on the remote
    /// the policy names or locally; any other answer, a policy that names
    /// no table for the branch, a branch present or a base sluice cannot
    /// find among it, a refusal in sluice's words
    /// (sluice-makes-a-branch-only-from-a-branch-it-lands-on).
    fn open(&self, repository: &str, branch: &str, base: &str) -> BranchOpened {
        let args = ["branch", "create", branch, "--from", base, "--json"];
        let _marked = ask::mark(&folder_of(repository));
        let (code, stdout, stderr) = match self.exited(Reader::at(repository).path(), &args) {
            Ok(output) => output,
            Err(reason) => return BranchOpened::Refused { reason },
        };
        let made = serde_json::from_str::<Value>(stdout.trim())
            .ok()
            .filter(|answer| code == Some(0) && answer.get("error").is_none())
            .and_then(|answer| text(&answer, "created"));
        match made {
            Some(revision) => BranchOpened::Made {
                revision: Revision::new(revision),
            },
            None => BranchOpened::Refused {
                reason: branch_words("create", &stdout, &stderr),
            },
        }
    }

    /// `sluice branch delete <branch> --into <into> --json` in the
    /// repository: removed on exit 0; gone on exit 1 where sluice says it
    /// finds no such branch; kept in sluice's words otherwise, a
    /// submission still queued on it, work of it `into` lacks, a step
    /// holding it or an `into` sluice cannot find among it, and a sluice
    /// that could not run, since the branch stands then
    /// (sluice-removes-a-branch-only-once-its-work-landed-elsewhere).
    fn close(&self, repository: &str, branch: &str, into: &str) -> BranchClosed {
        let args = ["branch", "delete", branch, "--into", into, "--json"];
        let _marked = ask::mark(&folder_of(repository));
        let (code, stdout, stderr) = match self.exited(Reader::at(repository).path(), &args) {
            Ok(output) => output,
            Err(reason) => return BranchClosed::Kept { reason },
        };
        match code {
            Some(0) => BranchClosed::Removed,
            Some(1) if gone(branch, &stdout, &stderr) => BranchClosed::Gone,
            _ => BranchClosed::Kept {
                reason: branch_words("delete", &stdout, &stderr),
            },
        }
    }

    /// sluice host's `forecast` of `branch` onto `base`, asked on its
    /// socket as `sluice submit <base> --check --head <branch> --json` in
    /// the repository asks it, its code, output and errors read as that
    /// command's; could not read, naming the socket, where no sluice host
    /// answers there. It starts no program
    /// (flumes-reads-start-no-git-process).
    fn forecast(&self, repository: &str, branch: &str, base: &str) -> Forecast {
        let folder = Reader::at(repository).path().to_string_lossy().into_owned();
        let args = ["submit", base, "--check", "--head", branch, "--json"];
        match self.host_output(&ask::forecast(&folder, base, branch), None) {
            Ok(output) => forecast_of(
                Some(output.code),
                &output.stdout,
                &output.stderr,
                &args,
                base,
            ),
            Err(failed) => Forecast::CouldNotRead {
                reason: failed.words(),
            },
        }
    }
}

/// One copy of sluice host's overview's `copies`: its `remote`, `began`,
/// `ended` and `refused`, each but the remote none where it is null or
/// missing; none for an entry that names no remote.
fn remote_copy(copy: &Value) -> Option<RemoteCopy> {
    let field = |name: &str| copy.get(name).and_then(Value::as_str).map(str::to_string);
    Some(RemoteCopy {
        remote: field("remote")?,
        began: field("began"),
        ended: field("ended"),
        refused: field("refused"),
    })
}

/// sluice's words for a refusal of `sluice branch <command>`.
fn branch_words(command: &str, stdout: &str, stderr: &str) -> String {
    format!("sluice branch {command}: {}", refusal(stdout, stderr))
}

/// Whether `sluice branch delete` said it finds no `branch`: it exits 1
/// both for the branch gone and for an `into` it cannot find, and says
/// `no branch <name>` naming which, so only its words naming the branch
/// itself read gone.
fn gone(branch: &str, stdout: &str, stderr: &str) -> bool {
    refusal(stdout, stderr) == format!("no branch {branch}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_fakes::a_submission;
    use flume_seams::LaunchedBy;

    /// merge-queue-profile's "Where each base lives, with no call": in a
    /// clone whose `origin` counts each `upload-pack`, with the profile's
    /// `sluice` no program, `main` lives on `origin`, `local` in the host's
    /// own branch, and sluice lands no `trial`; `origin` answers no call
    /// and no program runs (sluice-host-alone-fetches-and-only-when-an-act-asks).
    #[test]
    fn where_a_base_lives_is_read_with_no_call() {
        use crate::git::tests::{cloned, git, Scratch};
        let scratch = Scratch::new("base-lives");
        let counter = scratch.path("counted");
        let (clone, _) = cloned(&scratch, &format!("echo call >>'{}'", counter.display()));
        let at = Path::new(&clone);
        std::fs::create_dir_all(at.join(".config")).expect("the policy's folder");
        std::fs::write(
            at.join(POLICY),
            "[branches.main]\nremote = \"origin\"\n\n[branches.\"train/*\"]\nremote = \"origin\"\n\n[branches.local]\n",
        )
        .expect("the policy");
        git(at, &["add", POLICY]);
        git(at, &["commit", "--quiet", "-m", "the policy"]);
        git(at, &["branch", "local"]);
        git(at, &["branch", "trial"]);
        let (seam, answers) = stand_in("", 0);
        let seam = Sluice {
            program: scratch.path("no-sluice"),
            ..seam
        };
        assert_eq!(
            seam.base_lives(&clone, "main"),
            BaseLives::Remote {
                remote: "origin".into()
            }
        );
        assert_eq!(seam.base_lives(&clone, "local"), BaseLives::Local);
        assert_eq!(seam.base_lives(&clone, "trial"), BaseLives::Unlanded);
        assert_eq!(
            seam.base_lives(&clone, "gone"),
            BaseLives::Unlanded,
            "a base with no ref left"
        );
        let torn = at.join(".git/refs/heads/torn");
        std::fs::write(torn, format!("{}\n", "1".repeat(40))).expect("a torn ref");
        assert!(
            matches!(seam.base_lives(&clone, "torn"), BaseLives::Refused { .. }),
            "a base whose ref stands and cannot be read"
        );
        // A branch that the copy holds no ref of lives where its base's
        // policy opens it, and nowhere where that names no table for it.
        for (branch, base, at) in [
            (
                "train/spring",
                "main",
                BaseLives::Remote {
                    remote: "origin".into(),
                },
            ),
            ("local", "main", BaseLives::Local),
            ("gone", "main", BaseLives::Unlanded),
        ] {
            assert_eq!(seam.branch_lives(&clone, branch, base), at, "{branch}");
        }
        assert!(!counter.exists(), "origin answered a call");
        assert_eq!(
            answers.ran.lock().expect("the calls").clone(),
            Vec::<String>::new(),
            "no program ran"
        );
    }

    #[test]
    fn a_record_in_flight_is_read_undecided_in_each_state_sluice_names() {
        for (name, read) in [
            ("queued", SubmissionState::Waiting),
            ("waiting", SubmissionState::Waiting),
            ("testing", SubmissionState::UnderTest),
            ("passed", SubmissionState::UnderTest),
            ("landing", SubmissionState::UnderTest),
        ] {
            assert_eq!(
                state(&serde_json::json!({ "state": name })),
                Ok(read),
                "{name}"
            );
        }
    }

    /// sluice's recorded answers: `--version` with the line `says`,
    /// nothing where it is empty, exiting `code`; a submit with the entry
    /// 7; anything else refused, exiting 1; each call logged as its words.
    #[derive(Debug, Default)]
    struct Answers {
        says: String,
        code: i32,
        ran: std::sync::Mutex<Vec<String>>,
    }

    impl SluiceRuns for Answers {
        fn run(&self, call: &SluiceCall<'_>) -> Result<(Option<i32>, String, String), String> {
            self.ran.lock().expect("the log").push(call.args.join(" "));
            if call.args.first() == Some(&"--version") {
                let line = match self.says.is_empty() {
                    true => String::new(),
                    false => format!("{}\n", self.says),
                };
                return Ok((Some(self.code), line, String::new()));
            }
            if call.args.first() == Some(&"submit") {
                return Ok((
                    Some(0),
                    "{\"id\":7,\"branch\":\"main\",\"ahead\":[]}\n".into(),
                    String::new(),
                ));
            }
            Ok((Some(1), String::new(), String::new()))
        }
    }

    #[test]
    fn a_step_runs_no_sluice_and_says_the_queue_moves_on_its_own() {
        // step is nothing, and no call of sluice's is made.
        let (seam, ran) = stand_in("sluice 0.115.1", 0);
        assert_eq!(seam.step("/r", "main"), Stepped::MovesOnItsOwn);
        assert!(ran_lines(&ran).is_empty(), "a sluice command was run");
    }

    /// The seam over sluice's recorded answers, answering `--version`
    /// with the line `says` exiting `code`, and those answers.
    fn stand_in(says: &str, code: i32) -> (Sluice, std::sync::Arc<Answers>) {
        let answers = std::sync::Arc::new(Answers {
            says: says.into(),
            code,
            ..Answers::default()
        });
        let seam = Sluice::new().with_runs(answers.clone());
        (seam, answers)
    }

    /// The place `fix/one` onto main, its repository and its worktree
    /// `scratch`.
    fn a_place(scratch: &Path) -> PlaceRef {
        let at = scratch.to_string_lossy().into_owned();
        PlaceRef {
            repository: at.clone(),
            location: at,
            branch: "fix/one".into(),
            base: "main".into(),
            drive: "local".into(),
        }
    }

    /// The commands sluice was asked, in order.
    fn ran_lines(ran: &Answers) -> Vec<String> {
        ran.ran.lock().expect("the log").clone()
    }

    /// A place's head from its worktree.
    fn from_its_worktree() -> SubmitHead {
        SubmitHead::Worktree {
            head: Revision::new("aaa111"),
        }
    }

    /// A stand-in sluice host on a socket of the test's own, under a
    /// scratch folder: its hello names `version`, or no version where
    /// none, and it logs each ask after the hello and answers it with the
    /// lines `answer` gives, in order, closing the connection after. The
    /// seam over it reads sluice host's socket from the scratch folder,
    /// claims for [`FLUME_HOST`], and runs each sluice command by
    /// [`Answers`], which logs it, its program none at all.
    struct StandInHost {
        dir: PathBuf,
        asks: std::sync::Arc<std::sync::Mutex<Vec<Value>>>,
        /// How many connections it took.
        taken: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    }

    /// How a stand-in answers an ask: its lines, after which it closes the
    /// connection, or none, where it keeps the connection and says nothing.
    type Answering = std::sync::Arc<dyn Fn(&Value) -> Option<Vec<Value>> + Send + Sync>;

    /// The socket the stand-in's seam claims each worktree for.
    const FLUME_HOST: &str = "/tmp/flume-test/host-0a1b2c3d4e.sock";

    /// The entry a stand-in answers a submit with, as sluice prints it.
    const ENTRY: &str = "{\"id\":7,\"branch\":\"main\",\"ahead\":[]}\n";

    /// A submit answered with `stdout` exiting `code`, after a line on
    /// each of sluice host's streams, which the profile passes over.
    fn submitted_lines(stdout: &str, code: i32) -> Vec<Value> {
        vec![
            serde_json::json!({ "stdout": "queued\n" }),
            serde_json::json!({ "stderr": "taking it in" }),
            serde_json::json!({ "submitted": { "output": { "stdout": stdout, "code": code } } }),
        ]
    }

    /// Each submit answered with [`ENTRY`], each claim and release `ok`.
    fn answers_each(ask: &Value) -> Vec<Value> {
        match ask["ask"].as_str() {
            Some("submit") => submitted_lines(ENTRY, 0),
            _ => vec![serde_json::json!("ok")],
        }
    }

    impl StandInHost {
        fn new(
            version: Option<&str>,
            answer: fn(&Value) -> Vec<Value>,
        ) -> (Sluice, StandInHost, std::sync::Arc<Answers>) {
            StandInHost::answering(
                version,
                std::sync::Arc::new(move |ask: &Value| Some(answer(ask))),
            )
        }

        fn answering(
            version: Option<&str>,
            answer: Answering,
        ) -> (Sluice, StandInHost, std::sync::Arc<Answers>) {
            use std::io::{BufRead, BufReader, Write};
            use std::sync::atomic::{AtomicUsize, Ordering};
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let dir = std::env::temp_dir().join(format!(
                "fsl-h{}-{}",
                NEXT.fetch_add(1, Ordering::Relaxed),
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            let state = dir.join("state");
            std::fs::create_dir_all(state.join("sluice")).expect("sluice's state folder");
            let socket = subscription::socket_from(|name| match name {
                "XDG_STATE_HOME" => Some(state.clone().into()),
                subscription::USER_SCRATCH => Some(dir.clone().into()),
                _ => None,
            })
            .expect("the stand-in's socket");
            let listener = std::os::unix::net::UnixListener::bind(&socket)
                .unwrap_or_else(|error| panic!("no room for {}: {error}", socket.display()));
            let hello = match version {
                Some(version) => {
                    serde_json::json!({ "version": version, "pid": 1, "since": "now" })
                }
                None => serde_json::json!({ "pid": 1, "since": "now" }),
            };
            let asks = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
            let logged = asks.clone();
            let taken = std::sync::Arc::new(AtomicUsize::new(0));
            let counted = taken.clone();
            std::thread::spawn(move || {
                let mut kept = vec![];
                for stream in listener.incoming() {
                    let Ok(stream) = stream else { return };
                    counted.fetch_add(1, Ordering::SeqCst);
                    let mut writer = stream.try_clone().expect("the connection");
                    let mut lines = BufReader::new(stream).lines();
                    let _hello = lines.next();
                    let _ = writeln!(writer, "{hello}");
                    let Some(Ok(line)) = lines.next() else {
                        continue;
                    };
                    let ask: Value = serde_json::from_str(&line).expect("an ask");
                    let answered = answer(&ask);
                    logged.lock().expect("the asks").push(ask);
                    let Some(answered) = answered else {
                        kept.push(writer);
                        continue;
                    };
                    for line in answered {
                        let _ = writeln!(writer, "{line}");
                    }
                }
            });
            let ran = std::sync::Arc::new(Answers::default());
            let seam = Sluice {
                program: dir.join("no-sluice"),
                ..Sluice::new()
            }
            .with_runs(ran.clone())
            .with_env("XDG_STATE_HOME", Some(&state.to_string_lossy()))
            .with_env(subscription::USER_SCRATCH, Some(&dir.to_string_lossy()))
            .with_submitter_socket(Path::new(FLUME_HOST));
            (seam, StandInHost { dir, asks, taken }, ran)
        }

        /// Each ask logged after a hello, in order.
        fn asks(&self) -> Vec<Value> {
            self.asks.lock().expect("the asks").clone()
        }

        /// The place `fix/one` onto main, its worktree under the scratch
        /// folder.
        fn place(&self) -> PlaceRef {
            a_place(&self.dir.join("places/fix--one"))
        }
    }

    impl Drop for StandInHost {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    /// The `submit` ask a place of `drive` makes from its worktree at
    /// `location`, as sluice host is asked it.
    fn submit_ask(location: &str, drive: &str) -> Value {
        serde_json::json!({
            "ask": "submit",
            "folder": location,
            "branch": "main",
            "drive": drive,
            "priority": 0,
            "no_wait": true,
            "json": true,
            "launch": {
                "launch_id": null,
                "place_id": a_submission().place,
                "lease_number": null,
                "launch_event_number": null,
                "submission_number": 1,
            },
        })
    }

    /// merge-queue-profile's "By hand, under a lease, and a take".
    #[test]
    fn a_submit_names_whose_submission_it_is_and_a_take_none() {
        let (seam, host, _) = StandInHost::new(Some("0.122.0"), answers_each);
        let place = host.place();
        let by_name = SubmitHead::Branch {
            branch: "train/a".into(),
            revision: Revision::new("aaa111"),
        };
        let of = |launch, number| SubmissionOf {
            launch,
            number,
            ..a_submission()
        };
        let caller = |launch: Option<&str>| LaunchedBy::Caller {
            launch: launch.map(String::from),
        };
        let lease = LaunchedBy::Lease {
            launch: "launch-a".into(),
            number: 3,
        };
        seam.submit(&place, &of(caller(None), 1), &from_its_worktree(), 0);
        seam.submit(
            &place,
            &of(caller(Some("unit-7")), 2),
            &from_its_worktree(),
            0,
        );
        seam.submit(&place, &of(lease, 4), &by_name, 0);
        seam.take(&place, &Revision::new("bbb222"), 0);
        let named = |launch: Option<&str>, lease: Option<i64>, number: u32| {
            Some(serde_json::json!({
                "launch_id": launch,
                "place_id": a_submission().place,
                "lease_number": lease,
                "launch_event_number": null,
                "submission_number": number,
            }))
        };
        let asked: Vec<Option<Value>> = host
            .asks()
            .iter()
            .map(|ask| ask.get("launch").cloned())
            .collect();
        assert_eq!(
            asked,
            [
                named(None, None, 1),
                named(Some("unit-7"), None, 2),
                named(Some("launch-a"), Some(3), 4),
                None,
            ]
        );
    }

    /// merge-queue-profile's "A subject, and none".
    #[test]
    fn a_submit_names_its_subject_and_a_take_none() {
        let (seam, host, _) = StandInHost::new(Some("0.122.0"), answers_each);
        let place = host.place();
        let titled = SubmissionOf {
            subject: Some("feat: a place keeps its launch".into()),
            ..a_submission()
        };
        let by_name = SubmitHead::Branch {
            branch: "train/a".into(),
            revision: Revision::new("aaa111"),
        };
        let base_place = SubmissionOf {
            subject: Some("chore(bolt): people sign in with a passkey".into()),
            ..a_submission()
        };
        seam.submit(&place, &titled, &from_its_worktree(), 0);
        seam.submit(&place, &base_place, &by_name, 0);
        seam.submit(&place, &a_submission(), &by_name, 0);
        seam.take(&place, &Revision::new("bbb222"), 0);
        let asked: Vec<Option<Value>> = host
            .asks()
            .iter()
            .map(|ask| ask.get("subject").cloned())
            .collect();
        let subject = serde_json::json!(["feat: a place keeps its launch"]);
        let of_a_bolt = serde_json::json!(["chore(bolt): people sign in with a passkey"]);
        assert_eq!(asked, [Some(subject), Some(of_a_bolt), None, None]);
    }

    /// merge-queue-profile's "The entry that the answer names".
    #[test]
    fn a_submit_follows_the_entry_that_the_answer_names() {
        const EARLIER: &str = r#"{"id":4,"submission_id":"s-earlier","head_revision":"aaa111","branch":"main","ahead":[],"already_submitted":true}"#;
        const ANOTHER: &str = r#"{"id":4,"submission_id":"s-earlier","head_revision":"bbb222","branch":"main","ahead":[]}"#;
        const NEITHER: &str = r#"{"id":4,"branch":"main","ahead":[]}"#;
        for (entry, head, other) in [
            (EARLIER, Some("aaa111"), false),
            (ANOTHER, Some("bbb222"), true),
            (NEITHER, None, false),
        ] {
            let (seam, host, _) = StandInHost::answering(
                Some("0.122.0"),
                std::sync::Arc::new(move |_: &Value| Some(submitted_lines(entry, 0))),
            );
            let place = host.place();
            let (submission, another) =
                match seam.submit(&place, &a_submission(), &from_its_worktree(), 0) {
                    Submitted::Submitted { submission } => (submission, false),
                    Submitted::Another { submission } => (submission, true),
                    answered => panic!("the submit was answered {answered:?}"),
                };
            assert_eq!(submission.id, "4", "the entry followed");
            assert_eq!(submission.head, head.map(Revision::new));
            assert_eq!(another, other, "whether it has another commit");
            // A take asks for no number, so none was used before.
            assert!(matches!(
                seam.take(&place, &Revision::new("ccc333"), 0),
                Submitted::Submitted { submission } if submission.id == "4"
            ));
        }
    }

    /// merge-queue-profile's "Three submits".
    #[test]
    fn a_submit_names_its_places_priority() {
        let (seam, host, _) = StandInHost::new(Some("0.122.0"), answers_each);
        let place = host.place();
        let by_name = SubmitHead::Branch {
            branch: "train/a".into(),
            revision: Revision::new("aaa111"),
        };
        seam.submit(&place, &a_submission(), &from_its_worktree(), 5);
        seam.submit(&place, &a_submission(), &by_name, 0);
        seam.take(&place, &Revision::new("bbb222"), -3);
        let named: Vec<Value> = host
            .asks()
            .iter()
            .map(|ask| ask["priority"].clone())
            .collect();
        assert_eq!(
            named,
            [5, 0, -3].map(|priority| serde_json::json!(priority)),
            "{:?}",
            host.asks()
        );
    }

    /// merge-queue-profile's "A record with both, and an old one".
    #[test]
    fn a_record_gives_its_head_and_priority() {
        let read = |record: Value| match newest_read("fix/one", Some(record), &Value::Null) {
            SubmissionRead::Found { submission } => (submission.head, submission.priority),
            other => panic!("the record read {other:?}"),
        };
        let old = serde_json::json!({ "id": 7, "branch": "main", "state": "waiting" });
        assert_eq!(read(old.clone()), (None, None), "an old record");
        let mut both = old;
        both["head"] = serde_json::json!("aaa111");
        both["priority"] = serde_json::json!(4);
        assert_eq!(read(both), (Some(Revision::new("aaa111")), Some(4)));
    }

    /// merge-queue-profile's "Each answer" and "Another pull request".
    #[test]
    fn a_request_is_read_by_sluices_status_of_it() {
        let request = |answer: Value, code: i32| {
            let (seam, host, ran) = StandInHost::answering(
                Some("0.122.0"),
                std::sync::Arc::new(move |_: &Value| {
                    Some(submitted_lines(&format!("{answer}\n"), code))
                }),
            );
            let place = host.place();
            std::fs::create_dir_all(&place.location).expect("the worktree");
            let read = seam.read_request(&place, "56");
            assert_eq!(
                host.asks(),
                vec![serde_json::json!({
                    "ask": "submit",
                    "folder": place.location,
                    "branch": "main",
                    "status": true,
                    "json": true,
                })]
            );
            assert_eq!(ran_lines(&ran), Vec::<String>::new());
            read
        };
        let stands = |number: u64, state: &str, draft: bool| {
            serde_json::json!({
                "pull_request": number, "branch": "main", "state": state,
                "head": "aaa111", "draft": draft,
            })
        };
        let error = |kind: &str| serde_json::json!({ "error": { "kind": kind, "message": "nothing submitted" } });
        assert_eq!(
            request(stands(56, "waiting for its checks", false), 0),
            RequestRead::Held
        );
        let closed = serde_json::json!({ "pull_request": 56, "branch": "main", "state": "closed" });
        for (answer, code, why) in [
            (stands(56, "waiting for its checks", true), 0, "draft"),
            (closed, 1, "closed"),
            (error("not_found"), 1, "nothing submitted"),
            (stands(57, "waiting", false), 0, "#57"),
        ] {
            match request(answer, code) {
                RequestRead::NotHeld { words } => {
                    assert!(words.contains("#56") && words.contains(why), "{words}")
                }
                other => panic!("{why} read {other:?}"),
            }
        }
        assert!(matches!(
            request(error("internal"), 1),
            RequestRead::CouldNotRead { reason } if reason.contains("#56")
        ));
    }

    #[test]
    fn a_places_checks_are_sluice_exec_its_base() {
        // The checks are formed as text, the place's base their one
        // argument, with no `--worktree` and nothing after it, asking
        // nothing of sluice host and running no sluice command
        // (an-agent-checks-its-places-changes-with-the-merge-queues-own-command).
        let (seam, host, ran) = StandInHost::new(Some("0.122.0"), answers_each);
        let place = PlaceRef {
            base: "bolt/a-piece".into(),
            ..host.place()
        };
        assert_eq!(seam.checks(&place), "sluice exec bolt/a-piece");
        assert_eq!(host.asks(), Vec::<Value>::new(), "the asks");
        assert_eq!(ran_lines(&ran), Vec::<String>::new(), "the sluice commands");
    }

    #[test]
    fn a_places_refresh_is_sluice_refresh() {
        // The refresh is formed as text, as the checks are, asking nothing
        // of sluice host and running no sluice command
        // (the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch,
        // an-agent-in-a-place-calls-no-git-remote-where-sluice-runs).
        let (seam, host, ran) = StandInHost::new(Some("0.122.0"), answers_each);
        let place = PlaceRef {
            base: "bolt/a-piece".into(),
            ..host.place()
        };
        assert_eq!(seam.refresh(&place), Some("sluice refresh".to_string()));
        assert_eq!(host.asks(), Vec::<Value>::new(), "the asks");
        assert_eq!(ran_lines(&ran), Vec::<String>::new(), "the sluice commands");
    }

    #[test]
    fn a_sluice_before_its_host_process_is_handed_no_work() {
        // A sluice before 0.97.0 has no host process to move its queues,
        // and takes no drive, so neither a place's submit nor a base
        // place's by name is handed to it, its version read from sluice
        // host's hello
        // (flume-hands-no-work-to-a-merge-queue-too-old-to-merge-it-by-itself).
        let (seam, host, ran) = StandInHost::new(Some("0.95.1"), answers_each);
        let place = host.place();
        let by_name = SubmitHead::Branch {
            branch: "train/a".into(),
            revision: Revision::new("aaa111"),
        };
        for head in [from_its_worktree(), by_name] {
            assert_eq!(
                seam.submit(&place, &a_submission(), &head, 0),
                Submitted::Refused {
                    reason: "sluice 0.95.1 is too old to be handed this work; flume needs sluice 0.114.0 or later, the first release that takes a submission's drive".into(),
                },
                "{head:?}"
            );
        }
        assert_eq!(host.asks(), Vec::<Value>::new(), "the asks after the hello");
        assert_eq!(ran_lines(&ran), Vec::<String>::new(), "the sluice commands");
    }

    /// merge-queue-profile's "A sluice that names no release": a word, a
    /// version with build metadata, an empty version or none is no
    /// version, read as weir-resident reads a version.
    #[test]
    fn a_sluice_that_names_no_version_is_handed_no_work() {
        let named = [
            (Some("dev"), "dev"),
            (Some("0.114.0+build.1"), "0.114.0+build.1"),
            (Some(""), "no version"),
            (None, "no version"),
        ];
        for (version, said) in named {
            let (seam, host, ran) = StandInHost::new(version, answers_each);
            let Submitted::Refused { reason } =
                seam.submit(&host.place(), &a_submission(), &from_its_worktree(), 0)
            else {
                panic!("{version:?} was handed the work");
            };
            assert!(
                reason.contains(said) && reason.contains("0.114.0"),
                "{version:?}: {reason}"
            );
            assert_eq!(host.asks(), Vec::<Value>::new(), "{version:?}'s asks");
            assert_eq!(ran_lines(&ran), Vec::<String>::new(), "{version:?}");
        }
    }

    /// merge-queue-profile's "A sluice that takes no drive": a sluice
    /// before 0.114.0 by SemVer precedence is handed no work, one that
    /// merges by itself and takes no drive, from 0.97.0 on, a build of
    /// sluice's main, which says 0.0.0, and a prerelease of 0.114.0 among
    /// them.
    #[test]
    fn a_sluice_that_takes_no_drive_is_handed_no_work() {
        for version in ["0.97.0", "0.113.0", "0.0.0", "0.114.0-rc.1"] {
            let (seam, host, ran) = StandInHost::new(Some(version), answers_each);
            let Submitted::Refused { reason } =
                seam.submit(&host.place(), &a_submission(), &from_its_worktree(), 0)
            else {
                panic!("{version} was handed the work");
            };
            assert!(
                reason.contains(&format!("sluice {version}")) && reason.contains("0.114.0"),
                "{version}: {reason}"
            );
            assert_eq!(host.asks(), Vec::<Value>::new(), "{version}'s asks");
            assert_eq!(ran_lines(&ran), Vec::<String>::new(), "{version}");
        }
    }

    #[test]
    fn a_sluice_with_its_host_process_is_handed_the_work() {
        // A version is compared by SemVer precedence, so 0.122.0, a
        // prerelease of it and 1.0.0 are each later than 0.114.0; the
        // submit is asked of sluice host on the connection whose hello
        // named its version, and no sluice command runs
        // (a-worktree-names-its-one-submitter).
        for version in ["0.114.0", "0.122.0", "0.122.0-bolt.a-bolt.1", "1.0.0"] {
            let (seam, host, ran) = StandInHost::new(Some(version), answers_each);
            let place = host.place();
            let Submitted::Submitted { submission } =
                seam.submit(&place, &a_submission(), &from_its_worktree(), 0)
            else {
                panic!("{version} was handed no work");
            };
            assert_eq!(submission.id, "7", "{version}");
            assert_eq!(
                host.asks(),
                vec![submit_ask(&place.location, "local")],
                "{version}"
            );
            assert_eq!(ran_lines(&ran), Vec::<String>::new(), "{version}");
        }
    }

    /// merge-queue-profile's "A submission names its place's drive": a
    /// place of `drv-a`, then one of `local`, each submit asking sluice
    /// host with its drive and no caller.
    #[test]
    fn a_submission_names_its_places_drive() {
        let (seam, host, ran) = StandInHost::new(Some("0.122.0"), answers_each);
        let attached = PlaceRef {
            drive: "drv-a".into(),
            ..host.place()
        };
        for place in [attached, host.place()] {
            assert!(
                matches!(
                    seam.submit(&place, &a_submission(), &from_its_worktree(), 0),
                    Submitted::Submitted { .. }
                ),
                "{place:?}"
            );
        }
        let location = host.place().location;
        assert_eq!(
            host.asks(),
            vec![
                submit_ask(&location, "drv-a"),
                submit_ask(&location, "local"),
            ]
        );
        assert!(
            host.asks().iter().all(|ask| ask.get("caller").is_none()),
            "a caller named"
        );
        assert_eq!(ran_lines(&ran), Vec::<String>::new(), "the sluice commands");
    }

    /// merge-queue-profile's "A claimed refusal": sluice refuses a submit
    /// from a worktree flume host claimed that flume host did not send,
    /// with code 7 and its `claimed` document, and the submit is refused
    /// in sluice's message (a-worktree-names-its-one-submitter).
    #[test]
    fn a_submit_sluice_refuses_as_claimed_is_refused_in_its_words() {
        fn claimed(_: &Value) -> Vec<Value> {
            let message = "only the submitter at /tmp/flume-501/host-0a1b2c3d4e.sock submits fix/one, from /w/places/fix--one; nothing was submitted";
            let document = serde_json::json!({
                "error": {
                    "kind": "claimed",
                    "message": message,
                    "next": [],
                    "submitter": {
                        "socket": "/tmp/flume-501/host-0a1b2c3d4e.sock",
                        "worktree": "/w/places/fix--one",
                        "branch": "fix/one",
                    },
                },
            });
            submitted_lines(&format!("{document}\n"), 7)
        }
        let (seam, host, _) = StandInHost::new(Some("0.122.0"), claimed);
        let Submitted::Refused { reason } =
            seam.submit(&host.place(), &a_submission(), &from_its_worktree(), 0)
        else {
            panic!("a claimed submit was taken");
        };
        assert!(
            reason.ends_with("only the submitter at /tmp/flume-501/host-0a1b2c3d4e.sock submits fix/one, from /w/places/fix--one; nothing was submitted"),
            "the words: {reason}"
        );
    }

    /// merge-queue-profile's "A submit with no answer": sluice host closes
    /// the connection once it has the submit, no sluice host answers on the
    /// socket, or sluice's error is of the kind `unanswered`.
    #[test]
    fn a_submit_with_no_answer_is_unanswered_in_its_words() {
        fn closes(_: &Value) -> Vec<Value> {
            vec![]
        }
        fn states_it(_: &Value) -> Vec<Value> {
            let document = serde_json::json!({
                "error": { "kind": "unanswered", "message": "the push got no answer", "next": [] },
            });
            submitted_lines(&format!("{document}\n"), 3)
        }
        for (answer, said) in [
            (
                closes as fn(&Value) -> Vec<Value>,
                "sluice submit: sluice host closed the connection before its answer",
            ),
            (states_it, "the push got no answer"),
        ] {
            let (seam, host, ran) = StandInHost::new(Some("0.129.0"), answer);
            let answered = seam.submit(&host.place(), &a_submission(), &from_its_worktree(), 0);
            let Submitted::Unanswered { reason } = answered else {
                panic!("a submit with no answer was read as {answered:?}");
            };
            assert!(reason.ends_with(said), "the words: {reason}");
            assert_eq!(host.asks().len(), 1, "the asks");
            assert_eq!(ran_lines(&ran), Vec::<String>::new(), "the sluice commands");
        }

        let (seam, place, _, dir) = with_no_host("no-host-submit");
        let answered = seam.submit(&place, &a_submission(), &from_its_worktree(), 0);
        let Submitted::Unanswered { reason } = answered else {
            panic!("a submit no sluice host took was read as {answered:?}");
        };
        assert!(
            reason.starts_with("sluice submit: sluice host answers on no socket at "),
            "the words: {reason}"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    /// merge-queue-profile's "A submit refused is told by its kind": an
    /// error of another kind, whatever its message says, and an `error` line
    /// of sluice host's are refusals.
    #[test]
    fn a_submit_refused_is_never_read_as_unanswered() {
        const SAID: &str = "the push went unanswered, and origin has nothing";
        fn internal(_: &Value) -> Vec<Value> {
            let document = serde_json::json!({
                "error": { "kind": "internal", "message": SAID, "next": [] },
            });
            submitted_lines(&format!("{document}\n"), 3)
        }
        fn error_line(_: &Value) -> Vec<Value> {
            vec![serde_json::json!({ "error": SAID })]
        }
        for answer in [internal as fn(&Value) -> Vec<Value>, error_line] {
            let (seam, host, _) = StandInHost::new(Some("0.129.0"), answer);
            let answered = seam.submit(&host.place(), &a_submission(), &from_its_worktree(), 0);
            let Submitted::Refused { reason } = answered else {
                panic!("a refusal was read as {answered:?}");
            };
            assert!(reason.contains(SAID), "the words: {reason}");
        }
    }

    /// merge-queue-profile's "A claim and its release name flume host's
    /// socket": the claim of a place's worktree on `fix/one`, then its
    /// release, each asked of sluice host naming the socket the profile
    /// was built with, and each answered `ok`.
    #[test]
    fn a_claim_and_its_release_name_flume_hosts_socket() {
        let (seam, host, ran) = StandInHost::new(Some("0.122.0"), answers_each);
        let place = host.place();
        assert_eq!(seam.claim_worktree(&place), WorktreeClaimed::Taken);
        assert_eq!(seam.release_worktree(&place), WorktreeReleased::Released);
        assert_eq!(
            host.asks(),
            vec![
                serde_json::json!({
                    "ask": "claim",
                    "worktree": place.location,
                    "branch": "fix/one",
                    "socket": FLUME_HOST,
                }),
                serde_json::json!({
                    "ask": "release-claim",
                    "worktree": place.location,
                    "socket": FLUME_HOST,
                }),
            ]
        );
        assert_eq!(ran_lines(&ran), Vec::<String>::new(), "the sluice commands");
    }

    /// merge-queue-profile's "A claim refused in sluice host's words": a
    /// stand-in that answers each ask with an `error`, then a socket no
    /// sluice host serves.
    #[test]
    fn a_claim_sluice_host_refuses_is_refused_in_its_words() {
        const WORDS: &str =
            "sluice host takes no claim of /w/places/fix--one: it is claimed for /tmp/other.sock";
        fn refuses(_: &Value) -> Vec<Value> {
            vec![serde_json::json!({ "error": WORDS })]
        }
        let (seam, host, _) = StandInHost::new(Some("0.122.0"), refuses);
        assert_eq!(
            seam.claim_worktree(&host.place()),
            WorktreeClaimed::Refused {
                reason: WORDS.into()
            }
        );
        let (state, none) = (host.dir.join("state"), host.dir.join("none"));
        let socket = subscription::socket_from(|name| match name {
            "XDG_STATE_HOME" => Some(state.clone().into()),
            subscription::USER_SCRATCH => Some(none.clone().into()),
            _ => None,
        })
        .expect("the socket no sluice host serves");
        let unserved = seam
            .clone()
            .with_env(subscription::USER_SCRATCH, Some(&none.to_string_lossy()));
        let WorktreeClaimed::Refused { reason } = unserved.claim_worktree(&host.place()) else {
            panic!("a claim taken with no sluice host");
        };
        assert!(
            reason.contains(&*socket.to_string_lossy()),
            "the words name no socket: {reason}"
        );
    }

    /// The steps a reading gave, each with whether it passed.
    fn outcomes(steps: &[ReadyStep]) -> Vec<(&str, bool)> {
        steps
            .iter()
            .map(|step| (step.step.as_str(), step.passed))
            .collect()
    }

    #[test]
    fn the_steps_sluice_equipped_with() {
        let long = format!("{}moon setup: the toolchain is unknown", "x".repeat(5000));
        let answer = serde_json::json!({
            "branch": "main",
            "revision": "2eb676c",
            "steps": [
                {"step": "toolchain", "passed": true, "words": "  activated\n"},
                {"step": "proto install", "passed": true, "words": "installed moon 2.6.1"},
                {"step": "moon --version", "passed": true, "words": "moon 2.6.1"},
                {"step": "moon setup", "passed": false, "words": long},
            ],
        });
        let steps = equipped(false, &answer.to_string(), "");
        assert_eq!(
            outcomes(&steps),
            vec![
                ("toolchain", true),
                ("proto install", true),
                ("moon --version", true),
                ("moon setup", false),
            ]
        );
        assert_eq!(steps[0].words, "activated");
        assert_eq!(steps[3].words, shell::tail(&long));
        assert!(steps[3].words.len() < long.len(), "the words were not cut");
        assert!(steps[3].words.ends_with("the toolchain is unknown"));
    }

    #[test]
    fn a_close_reads_gone_only_where_sluice_names_the_branch_itself() {
        let not_found = |name: &str| {
            serde_json::json!({"error": {"kind": "not_found", "message": format!("no branch {name}"), "next": []}})
                .to_string()
        };
        assert!(gone("train/a", &not_found("train/a"), ""));
        assert!(
            !gone("train/a", &not_found("main"), ""),
            "an into not found"
        );
        assert!(!gone("train/a", "", "sluice: could not read the policy"));
    }

    /// The arguments a forecast of `train/a` onto main runs sluice with.
    const FORECAST: [&str; 6] = ["submit", "main", "--check", "--head", "train/a", "--json"];

    /// sluice's forecast of `train/a` onto main as the profile reads it,
    /// exiting `code` with `answer`.
    fn forecast_read(code: i32, answer: &serde_json::Value) -> Forecast {
        forecast_of(Some(code), &answer.to_string(), "", &FORECAST, "main")
    }

    #[test]
    fn a_clear_forecast() {
        let answer = serde_json::json!({
            "conflict": null, "head": "aaa111", "onto": "c0ffee", "ahead": [3],
        });
        assert_eq!(
            forecast_read(0, &answer),
            Forecast::Clear {
                head: Revision::new("aaa111"),
                onto: Revision::new("c0ffee"),
            }
        );
    }

    #[test]
    fn a_conflicts_words() {
        // A conflict with the base itself: its words name README.md and
        // c0ffee in the lines a conflicting submission's words carry.
        let answer = serde_json::json!({
            "conflict": {"paths": ["README.md"], "with": []},
            "head": "aaa111", "onto": "c0ffee", "ahead": [],
        });
        assert_eq!(
            forecast_read(2, &answer),
            Forecast::Conflict {
                head: Revision::new("aaa111"),
                onto: Revision::new("c0ffee"),
                files: vec!["README.md".into()],
                with: vec![],
                words: "would conflict: README.md with main\n\nThe files contested: README.md.\nThe base's revision the merge queue tested against: c0ffee.".into(),
                entries: vec![],
            }
        );
    }

    /// A forecast in conflict on README.md, as sluice host answers it.
    fn forecast_in_conflict(ask: &Value) -> Vec<Value> {
        match ask["ask"].as_str() {
            Some("forecast") => {
                let answer = serde_json::json!({
                    "conflict": {"paths": ["README.md"], "with": []},
                    "head": "aaa111", "onto": "c0ffee", "ahead": [],
                });
                vec![serde_json::json!({
                    "output": { "stdout": answer.to_string(), "code": 2, "stderr": [] }
                })]
            }
            _ => vec![serde_json::json!({ "error": "not asked here" })],
        }
    }

    #[test]
    fn the_forecast_is_asked_of_sluice_host_on_its_socket_and_starts_no_sluice() {
        // merge-queue-profile's scenario (flumes-reads-start-no-git-process):
        // the seam's `sluice` is no program and its calls are logged, so a
        // forecast that started one would show; a stand-in sluice host on
        // its socket answers the forecast in conflict, then is gone.
        let (seam, host, ran) = StandInHost::new(Some("0.122.0"), forecast_in_conflict);
        let repository = host.dir.join("repository");
        std::fs::create_dir_all(&repository).expect("the repository's folder");
        let folder = repository.to_string_lossy().into_owned();
        let Forecast::Conflict {
            head, onto, files, ..
        } = seam.forecast(&folder, "train/a", "main")
        else {
            panic!("no conflict forecast");
        };
        assert_eq!(
            (head, onto, files),
            (
                Revision::new("aaa111"),
                Revision::new("c0ffee"),
                vec!["README.md".to_string()]
            ),
            "the answer's head and base"
        );
        assert_eq!(
            host.asks(),
            vec![serde_json::json!({
                "ask": "forecast",
                "folder": folder,
                "branch": "main",
                "worktree": folder,
                "head": "train/a",
                "json": true,
            })],
            "the ask the forecast command in the repository makes"
        );
        // The stand-in gone: nothing answers on its socket.
        let socket = subscription::socket_from(|name| seam.var(name)).expect("the socket");
        std::fs::remove_file(&socket).expect("the stand-in's socket removed");
        match seam.forecast(&folder, "train/a", "main") {
            Forecast::CouldNotRead { reason } => assert!(
                reason.contains(&socket.display().to_string()),
                "the socket is named: {reason}"
            ),
            other => panic!("a forecast with no sluice host read {other:?}"),
        }
        assert_eq!(
            ran.ran.lock().expect("the log").clone(),
            Vec::<String>::new(),
            "no sluice ran"
        );
    }

    #[test]
    fn a_conflict_with_entries_ahead() {
        let answer = serde_json::json!({
            "conflict": {
                "paths": ["README.md", "src/lib.rs"],
                "with": [
                    {"id": 7, "from": {"agent": "a", "worktree": "unit/x", "path": "/w/x"}},
                    {"id": 9, "from": {"agent": "", "worktree": "pull/4", "head": "unit/y"}},
                ],
            },
            "head": "aaa111", "onto": "c0ffee", "ahead": [7, 9],
        });
        let Forecast::Conflict {
            files,
            with,
            words,
            entries,
            ..
        } = forecast_read(2, &answer)
        else {
            panic!("no conflict read");
        };
        assert_eq!(files, vec!["README.md", "src/lib.rs"]);
        assert_eq!(with, vec!["#7 (unit/x)", "#9 (unit/y)"]);
        assert_eq!(
            entries,
            vec![
                Contester {
                    id: "7".into(),
                    from: "unit/x".into()
                },
                Contester {
                    id: "9".into(),
                    from: "unit/y".into()
                },
            ],
            "the entries typed beside the words"
        );
        assert!(
            words.starts_with(
                "would conflict: README.md, src/lib.rs with #7 (unit/x), #9 (unit/y)\n\n"
            ),
            "{words}"
        );
    }

    /// The entries of a conflict decide, so they are read all of them or not
    /// at all, and an id that no event holds is no entry's.
    #[test]
    fn a_conflicts_entries_are_read_whole_or_not_at_all() {
        let entry = |id: Value| serde_json::json!({"id": id, "from": {"head": "unit/x"}});
        let with = |entries: Vec<Value>| serde_json::json!({ "with": entries });
        let many = |count: u32| with((0..count).map(|id| entry(id.into())).collect());
        assert_eq!(contesters(&many(500)).map(|with| with.len()), Ok(500));
        let unread = contesters(&many(501)).expect_err("too many");
        assert!(unread.contains("not read"), "{unread}");
        for id in ["e".repeat(65), "/start".into(), String::new()] {
            let unread = contesters(&with(vec![entry(1.into()), entry(id.into())]));
            assert!(unread.is_err_and(|why| why.contains("an id")));
        }
        let record = serde_json::json!({
            "id": "e".repeat(65), "state": "waiting", "branch": "main",
        });
        let read = newest_read("unit/x", Some(record), &Value::Null);
        assert!(
            matches!(read, SubmissionRead::CouldNotRead { .. }),
            "{read:?}"
        );
    }

    #[test]
    fn a_conflict_records_entries_are_read_with_what_submitted_each() {
        // merge-queue-profile's "A record contested by entries ahead".
        let record = |with: Value| {
            serde_json::json!({
                "id": 12, "state": "conflict", "branch": "main",
                "tested": {"on": "c0ffee"},
                "conflict": {"paths": ["README.md"], "with": with},
            })
        };
        let contested = record(serde_json::json!([
            {"id": 7, "from": {"agent": "a", "worktree": "unit/x"}},
            {"id": 9, "from": {"agent": "", "worktree": "pull/4", "head": "unit/y"}},
        ]));
        let Ok(SubmissionState::Conflict {
            files,
            base,
            words,
            with,
        }) = state(&contested)
        else {
            panic!("no conflict read of {contested}");
        };
        assert_eq!(files, vec!["README.md".to_string()]);
        assert_eq!(base, Some(Revision::new("c0ffee")));
        assert_eq!(
            with,
            vec![
                Contester {
                    id: "7".into(),
                    from: "unit/x".into()
                },
                Contester {
                    id: "9".into(),
                    from: "unit/y".into()
                },
            ]
        );
        assert!(
            words.contains("#7") && words.contains("#9"),
            "the words name both entries: {words}"
        );
        let Ok(SubmissionState::Conflict { with, .. }) = state(&record(serde_json::json!([])))
        else {
            panic!("no conflict read");
        };
        assert!(
            with.is_empty(),
            "a conflict with the base itself names none"
        );
    }

    /// sluice host's overview of `main` at version 1, and its status of
    /// `main` holding entry 7 landed as e5e5 from the head `bolt/x`.
    fn main_holds_entry_7(ask: &Value) -> Vec<Value> {
        let stdout = match ask["ask"].as_str() {
            Some("overview") => serde_json::json!({
                "branches": [{"branch": "main", "version": 1}],
                "copies": [],
            }),
            Some("status") => serde_json::json!({
                "submissions": [{
                    "id": 7, "state": "landed", "landed_as": "e5e5",
                    "branch": "main", "from": {"head": "bolt/x"},
                }],
            }),
            _ => return vec![serde_json::json!({ "error": "not asked here" })],
        };
        vec![serde_json::json!({
            "output": { "stdout": stdout.to_string(), "code": 0, "stderr": [] }
        })]
    }

    #[test]
    fn an_entry_is_read_by_its_id_from_sluice_hosts_status() {
        // merge-queue-profile's "An entry read by its id from sluice
        // host's status": the seam's `sluice` is no program and its calls
        // are logged, so a read that started one would show.
        let (seam, host, ran) = StandInHost::new(Some("0.122.0"), main_holds_entry_7);
        let repository = host.dir.join("repository");
        std::fs::create_dir_all(&repository).expect("the repository's folder");
        let folder = repository.to_string_lossy().into_owned();
        assert_eq!(
            seam.read_entry(&folder, "main", "7"),
            SubmissionRead::Found {
                submission: Submission {
                    id: "7".into(),
                    branch: "bolt/x".into(),
                    target: "main".into(),
                    state: SubmissionState::Landed {
                        commit: Revision::new("e5e5")
                    },
                    request: None,
                    head: None,
                    priority: None,
                    branch_hold: None,
                }
            }
        );
        assert_eq!(seam.read_entry(&folder, "main", "8"), SubmissionRead::None);
        assert_eq!(
            seam.read_entry(&folder, "train/a", "7"),
            SubmissionRead::None,
            "a branch sluice keeps no queue for"
        );
        assert!(
            host.asks()
                .iter()
                .all(|ask| matches!(ask["ask"].as_str(), Some("overview" | "status"))),
            "the asks: {:?}",
            host.asks()
        );
        assert_eq!(
            ran.ran.lock().expect("the log").clone(),
            Vec::<String>::new(),
            "no sluice ran"
        );
    }

    /// An `output` of sluice host's: `stdout` exiting `code`.
    fn exited(stdout: &Value, code: i32) -> Vec<Value> {
        vec![serde_json::json!({
            "output": { "stdout": stdout.to_string(), "code": code, "stderr": [] }
        })]
    }

    #[test]
    fn a_withdraw_is_asked_of_sluice_host_on_its_socket() {
        // merge-queue-profile's "The ask and its answers".
        let answers = std::sync::Mutex::new(vec![
            serde_json::json!({ "id": 7, "state": "landing", "asked": true }),
            serde_json::json!({ "id": 7, "state": "withdrawn", "already": true }),
            serde_json::json!({ "id": 7, "state": "withdrawn" }),
        ]);
        let (seam, host, ran) = StandInHost::answering(
            Some("0.129.0"),
            std::sync::Arc::new(move |_: &Value| {
                let next = answers.lock().expect("the answers").pop();
                Some(exited(&next.expect("an answer"), 0))
            }),
        );
        let repository = host.dir.join("repository");
        std::fs::create_dir_all(&repository).expect("the repository's folder");
        let folder = repository.to_string_lossy().into_owned();
        for withdrawal in [
            Withdrawal::Withdrawn,
            Withdrawal::Withdrawn,
            Withdrawal::Asked,
        ] {
            assert_eq!(seam.withdraw(&folder, "main", "7"), withdrawal);
        }
        let ask = serde_json::json!({
            "ask": "withdraw",
            "folder": folder_of(&folder),
            "id": 7,
            "branch": "main",
            "by": "operator",
            "json": true,
        });
        assert_eq!(host.asks(), vec![ask; 3]);
        assert_eq!(ran_lines(&ran), Vec::<String>::new(), "no sluice ran");
    }

    #[test]
    fn a_withdraw_sluice_refuses_is_read_from_its_record() {
        // merge-queue-profile's "Refusals".
        const REFUSAL: &str = "7 left the queue of main";
        for (state, landed) in [("landed", true), ("waiting", false)] {
            let (seam, host, ran) = StandInHost::answering(
                Some("0.129.0"),
                std::sync::Arc::new(move |ask: &Value| {
                    if ask["ask"] == "withdraw" {
                        let refusal = serde_json::json!({ "error": { "message": REFUSAL } });
                        return Some(exited(&refusal, 2));
                    }
                    let mut read = main_holds_entry_7(ask);
                    if ask["ask"] == "status" && !landed {
                        read = exited(
                            &serde_json::json!({ "submissions": [{
                                "id": 7, "state": state,
                                "branch": "main", "from": { "head": "train/x" },
                            }]}),
                            0,
                        );
                    }
                    Some(read)
                }),
            );
            let repository = host.dir.join("repository");
            std::fs::create_dir_all(&repository).expect("the repository's folder");
            let expected = if landed {
                Withdrawal::Decided
            } else {
                Withdrawal::Refused {
                    reason: format!("sluice withdraw: {REFUSAL}"),
                }
            };
            assert_eq!(
                seam.withdraw(&repository.to_string_lossy(), "main", "7"),
                expected,
                "an entry {state}"
            );
            assert_eq!(ran_lines(&ran), Vec::<String>::new(), "no sluice ran");
        }
        let (seam, place, _, dir) = with_no_host("no-host-withdraw");
        let Withdrawal::Refused { reason } = seam.withdraw(&place.location, "main", "7") else {
            panic!("a withdraw with no sluice host");
        };
        assert!(
            reason.starts_with("sluice withdraw: sluice host answers on no socket at "),
            "the withdraw's words: {reason}"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    /// sluice host's status of `train/x` holding the merge queue's own take
    /// 443, found in conflict as sluice took it in, which records no
    /// `tested`; and `train/y`'s, named at version 0.
    fn train_x_holds_take_443(ask: &Value) -> Vec<Value> {
        let stdout = match (ask["ask"].as_str(), ask["target"].as_str()) {
            (Some("overview"), _) => serde_json::json!({
                "branches": [
                    {"branch": "train/x", "version": 1},
                    {"branch": "train/y", "version": 0},
                ],
                "copies": [],
            }),
            (Some("status"), Some("train/x")) => serde_json::json!({
                "submissions": [{
                    "id": 443, "state": "conflict",
                    "from": {"head": "main", "worktree": "main"},
                    "branch": "train/x", "head": "d00d",
                    "conflict": {"paths": ["README.md"], "with": []},
                }],
            }),
            (Some("status"), Some("train/y")) => serde_json::json!({ "submissions": [] }),
            _ => return vec![serde_json::json!({ "error": "not asked here" })],
        };
        vec![serde_json::json!({
            "output": { "stdout": stdout.to_string(), "code": 0, "stderr": [] }
        })]
    }

    #[test]
    fn a_take_is_read_by_its_id_as_the_newest_is_and_gone_only_past_a_later_entry() {
        let (seam, host, _) = StandInHost::new(Some("0.129.0"), train_x_holds_take_443);
        let repository = host.dir.join("repository");
        std::fs::create_dir_all(&repository).expect("the repository's folder");
        let folder = repository.to_string_lossy().into_owned();
        let by_id = seam.read_take(&folder, "train/x", "main", "443");
        assert_eq!(by_id, seam.read_taken(&folder, "train/x", "main").read);
        let revision_of = |read| match read {
            SubmissionRead::Found { submission } => match submission.state {
                SubmissionState::Conflict { base, .. } => base,
                other => panic!("the entry's state {other:?}"),
            },
            other => panic!("the entry read {other:?}"),
        };
        assert_eq!(revision_of(by_id), Some(Revision::new("d00d")));
        assert_eq!(
            revision_of(seam.read_entry(&folder, "train/x", "443")),
            None,
            "an entry a wait names keeps its own reading"
        );
        assert_eq!(
            seam.read_take(&folder, "train/x", "main", "442"),
            SubmissionRead::None,
            "a later entry stands"
        );
        for (branch, why) in [
            ("train/x", "records that end before the entry"),
            ("train/y", "a branch named at version 0, with no entry"),
            ("train/z", "a branch the overview does not name"),
        ] {
            let read = seam.read_take(&folder, branch, "main", "444");
            assert!(
                matches!(&read, SubmissionRead::CouldNotRead { reason } if reason.contains("#444")),
                "{why}: {read:?}"
            );
        }
    }

    #[test]
    fn a_forecast_refused() {
        let refused = serde_json::json!({
            "error": {"kind": "refused", "message": "no branch train/a to forecast", "next": ["sluice overview"]},
        });
        assert_eq!(
            forecast_read(2, &refused),
            Forecast::CouldNotRead {
                reason: "sluice submit: no branch train/a to forecast".into(),
            }
        );
        assert_eq!(
            forecast_of(
                Some(1),
                "",
                "the reader's document is torn",
                &FORECAST,
                "main"
            ),
            Forecast::CouldNotRead {
                reason: "sluice submit: the reader's document is torn".into(),
            }
        );
        let clear_but_failed = serde_json::json!({
            "conflict": null, "head": "aaa111", "onto": "c0ffee", "ahead": [],
        });
        assert!(matches!(
            forecast_read(2, &clear_but_failed),
            Forecast::CouldNotRead { .. }
        ));
    }

    #[test]
    fn nothing_to_equip_is_no_step() {
        let answer = r#"{"branch": "main", "revision": "2eb676c", "steps": []}"#;
        assert_eq!(equipped(true, answer, ""), vec![]);
    }

    #[test]
    fn an_answer_with_no_steps() {
        let refused = r#"{"error": {"kind": "refused", "message": "no .config/sluice.toml at 2eb676c", "next": []}}"#;
        let unread = "equipping /r/places/fix--one for main at 2eb676c";
        let readings = [
            (
                equipped(false, refused, "a warning"),
                "no .config/sluice.toml at 2eb676c",
            ),
            (equipped(false, unread, "unexpected"), "unexpected"),
            (equipped(true, unread, ""), unread),
            (
                equipped(false, "", "bash: line 1: sluice: command not found"),
                "bash: line 1: sluice: command not found",
            ),
        ];
        for (steps, words) in readings {
            assert_eq!(outcomes(&steps), vec![(EQUIP, false)], "{steps:?}");
            assert_eq!(steps[0].words, words);
        }
    }

    #[test]
    fn a_failure_after_every_step_passed_is_sluices() {
        let answer = r#"{"steps": [{"step": "toolchain", "passed": true, "words": ""}]}"#;
        let steps = equipped(
            false,
            answer,
            "sluice: the run directory could not be removed",
        );
        assert_eq!(outcomes(&steps), vec![("toolchain", true), (EQUIP, false)]);
        assert_eq!(
            steps[1].words,
            "sluice: the run directory could not be removed"
        );
    }

    #[test]
    fn the_inbox_is_asked_of_sluice_host_on_its_socket_and_starts_no_sluice() {
        // flume-reads-sluices-records-on-sluice-hosts-socket: a stand-in
        // sluice host on a socket of the test's own answers the inbox, and
        // the seam's `sluice` is no program at all, so a command started
        // for the inbox would leave it unread.
        use std::io::{BufRead, BufReader, Write};
        let dir = std::env::temp_dir().join(format!("fsl-inbox-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let state = dir.join("state");
        std::fs::create_dir_all(state.join("sluice")).expect("sluice's state folder");
        let socket = subscription::socket_from(|name| match name {
            "XDG_STATE_HOME" => Some(state.clone().into()),
            subscription::USER_SCRATCH => Some(dir.clone().into()),
            _ => None,
        })
        .expect("the stand-in's socket");
        let listener = std::os::unix::net::UnixListener::bind(&socket)
            .unwrap_or_else(|error| panic!("no room for {}: {error}", socket.display()));
        let record = serde_json::json!({
            "id": 6,
            "branch": "main",
            "state": "landed",
            "landed_as": "1a2b3c4d1a2b3c4d1a2b3c4d1a2b3c4d1a2b3c4d",
            "delivery": {"key": "6:landed", "state": "owed"},
        });
        let answer = serde_json::json!({ "outcomes": [record] }).to_string();
        let host = std::thread::spawn(move || {
            let (stream, _) = listener.accept().expect("a connection");
            let mut writer = stream.try_clone().expect("the connection");
            let mut lines = BufReader::new(stream).lines();
            let _hello = lines.next();
            writeln!(writer, r#"{{"version":"0.110.0","pid":1,"since":"now"}}"#).unwrap();
            let ask: Value = serde_json::from_str(&lines.next().unwrap().unwrap()).unwrap();
            let output = serde_json::json!({"output": {"stdout": answer, "code": 0}});
            writeln!(writer, "{output}").unwrap();
            ask
        });
        let seam = Sluice {
            program: dir.join("no-sluice"),
            ..Sluice::new()
        }
        .with_env("XDG_STATE_HOME", Some(&state.to_string_lossy()))
        .with_env(subscription::USER_SCRATCH, Some(&dir.to_string_lossy()))
        .with_env("SLUICE_AGENT", Some("fix--one"));
        let location = dir.join("places/fix--one").to_string_lossy().into_owned();
        let place = PlaceRef {
            repository: dir.join("repository").to_string_lossy().into_owned(),
            location: location.clone(),
            branch: "fix/one".into(),
            base: "main".into(),
            drive: "local".into(),
        };
        assert_eq!(
            seam.inbox(&place),
            Inbox::Outcomes {
                outcomes: vec![Owed {
                    submission: "6".into(),
                    outcome: SubmissionOutcome::Landed {
                        commit: Revision::new("1a2b3c4d1a2b3c4d1a2b3c4d1a2b3c4d1a2b3c4d"),
                    },
                    key: Some("6:landed".into()),
                }],
                passed_over: vec![],
            }
        );
        assert_eq!(
            host.join().expect("the stand-in host"),
            serde_json::json!({
                "ask": "inbox",
                "folder": location,
                "worktree": location,
                "json": true,
                "caller": {"SLUICE_AGENT": "fix--one"},
            }),
            "the ask `sluice inbox --json` in the place makes, confirming nothing"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The seam over a socket no sluice host answers on, under a scratch
    /// folder of its own named for `test`, its `sluice` no program at all
    /// and each sluice command it starts logged by [`Answers`]; the place
    /// `fix/one` onto main under that folder, and the folder.
    fn with_no_host(test: &str) -> (Sluice, PlaceRef, std::sync::Arc<Answers>, PathBuf) {
        let dir = std::env::temp_dir().join(format!("fsl-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let state = dir.join("state");
        std::fs::create_dir_all(state.join("sluice")).expect("sluice's state folder");
        let ran = std::sync::Arc::new(Answers::default());
        let seam = Sluice {
            program: dir.join("no-sluice"),
            ..Sluice::new()
        }
        .with_runs(ran.clone())
        .with_env("XDG_STATE_HOME", Some(&state.to_string_lossy()))
        .with_env(subscription::USER_SCRATCH, Some(&dir.to_string_lossy()));
        let place = a_place(&dir.join("places/fix--one"));
        (seam, place, ran, dir)
    }

    #[test]
    fn an_inbox_no_sluice_host_answers_could_not_be_read_and_starts_no_sluice() {
        // residents-ask-each-other-by-socket: with no sluice host on its
        // socket, the inbox could not be read, in the socket's words, and
        // the next settle asks again; flume starts no sluice command, and
        // so no sluice host, which is the service manager's to start
        // (the-service-manager-starts-each-resident).
        let (seam, place, ran, dir) = with_no_host("no-host-inbox");
        let Inbox::CouldNotRead { reason } = seam.inbox(&place) else {
            panic!("an inbox read with no sluice host");
        };
        assert!(
            reason.starts_with("sluice inbox: sluice host answers on no socket at "),
            "the inbox's words: {reason}"
        );
        assert_eq!(ran_lines(&ran), Vec::<String>::new(), "the sluice commands");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn an_inbox_sluice_host_leaves_unanswered_could_not_be_read_and_starts_no_sluice() {
        // A sluice host that takes the ask and closes the connection with
        // no answer: the inbox could not be read, in those words, and no
        // sluice command is started for it.
        fn unanswered(_: &Value) -> Vec<Value> {
            vec![]
        }
        let (seam, host, ran) = StandInHost::new(Some("0.129.0"), unanswered);
        let Inbox::CouldNotRead { reason } = seam.inbox(&host.place()) else {
            panic!("an inbox sluice host did not answer");
        };
        assert_eq!(
            reason,
            "sluice inbox: sluice host closed the connection before its answer"
        );
        assert_eq!(host.asks().len(), 1, "the asks: {:?}", host.asks());
        assert_eq!(ran_lines(&ran), Vec::<String>::new(), "the sluice commands");
    }

    /// The hold a stand-in's status of `main` gives, as sluice 0.146.3
    /// prints it.
    fn a_key_held() -> Value {
        serde_json::json!({
            "check": "root:format",
            "file": "src/lib.rs",
            "why": "root:format's key names src/lib.rs",
            "at": "c0ffee",
            "ids": [5],
            "since": "2026-12-22T10:15:00Z",
            "told": [5, 6],
        })
    }

    /// [`a_key_held`] as the seam gives it.
    fn the_hold() -> BranchHold {
        BranchHold {
            check: "root:format".into(),
            file: "src/lib.rs".into(),
            since: 1797934500,
        }
    }

    /// A stand-in's output of `document`, exiting 0.
    fn output(document: &Value) -> Vec<Value> {
        vec![serde_json::json!({
            "output": { "stdout": document.to_string(), "code": 0, "stderr": [] }
        })]
    }

    /// sluice host's answers over `main` at version 1, its status holding
    /// #5, #6 and #7, each waiting from a branch of its own, with
    /// `key_held` where one is given; the status refused where `refused`;
    /// and the inbox's `outcomes`.
    fn main_held(key_held: Option<Value>, refused: bool, outcomes: Value) -> Answering {
        std::sync::Arc::new(move |ask: &Value| {
            Some(match ask["ask"].as_str() {
                Some("overview") => output(&serde_json::json!({
                    "branches": [{"branch": "main", "version": 1}],
                    "copies": [],
                })),
                Some("status") if refused => {
                    vec![serde_json::json!({ "error": "main's records cannot be read" })]
                }
                Some("status") => {
                    let entries: Vec<Value> = [5, 6, 7]
                        .into_iter()
                        .map(|id| {
                            serde_json::json!({
                                "id": id, "state": "waiting", "branch": "main",
                                "from": {"worktree": format!("fix/{id}")},
                            })
                        })
                        .collect();
                    let mut status = serde_json::json!({ "submissions": entries });
                    if let Some(held) = &key_held {
                        status["key_held"] = held.clone();
                    }
                    output(&status)
                }
                Some("inbox") => output(&serde_json::json!({ "outcomes": outcomes })),
                Some("confirm") => output(&serde_json::json!({ "confirmed": [] })),
                _ => vec![serde_json::json!({ "error": "not asked here" })],
            })
        })
    }

    /// sluice's notice of the hold to #6, as its inbox gives it.
    fn a_notice() -> Value {
        serde_json::json!({
            "id": 6, "branch": "main", "state": "waiting",
            "notice": "#6 on main waits: main is held on another check, of other.rs",
            "delivery": {"key": "6:held-20261222T101500Z", "state": "owed"},
        })
    }

    /// The hold of each of #5, #6 and #7, every one of them waiting, read
    /// as its branch's newest, by its id and as one of several.
    fn holds_read(key_held: Option<Value>) -> [Option<BranchHold>; 3] {
        let (seam, host, _) = StandInHost::answering(
            Some("0.146.3"),
            main_held(key_held, false, serde_json::json!([])),
        );
        let repository = host.place().repository;
        std::fs::create_dir_all(&repository).expect("the repository's folder");
        let held = |read: SubmissionRead| match read {
            SubmissionRead::Found { submission } => {
                assert_eq!(submission.state, SubmissionState::Waiting);
                submission.branch_hold
            }
            other => panic!("the entry read {other:?}"),
        };
        [5, 6, 7].map(|id| {
            let branch = format!("fix/{id}");
            let by_id = held(seam.read_entry(&repository, "main", &id.to_string()));
            let newest = held(seam.read_submission(&repository, &branch).read);
            assert_eq!(by_id, newest, "#{id}");
            by_id
        })
    }

    /// merge-queue-profile's "Each entry of a held branch" and "An older
    /// or a broken status".
    #[test]
    fn a_held_branchs_entries_give_its_check_and_file() {
        let hold = Some(the_hold());
        assert_eq!(
            holds_read(Some(a_key_held())),
            [hold.clone(), hold.clone(), None]
        );
        let without = |field: &str| {
            let mut held = a_key_held();
            held.as_object_mut().expect("a hold").remove(field);
            Some(held)
        };
        assert_eq!(
            holds_read(without("told")),
            [hold, None, None],
            "a sluice before `told`"
        );
        for broken in [None, Some(Value::Null), without("file")] {
            assert_eq!(holds_read(broken.clone()), [None, None, None], "{broken:?}");
        }
    }

    /// merge-queue-profile's "A notice and a landing".
    #[test]
    fn a_holds_notice_is_given_with_its_check_and_file() {
        let landed = serde_json::json!({
            "id": 5, "branch": "main", "state": "landed", "landed_as": "e5e5",
            "delivery": {"key": "5:landed", "state": "owed"},
        });
        let (seam, host, _) = StandInHost::answering(
            Some("0.146.3"),
            main_held(
                Some(a_key_held()),
                false,
                serde_json::json!([landed, a_notice()]),
            ),
        );
        let place = host.place();
        std::fs::create_dir_all(&place.repository).expect("the repository's folder");
        let key = "6:held-20261222T101500Z";
        assert_eq!(
            seam.inbox(&place),
            Inbox::Outcomes {
                outcomes: vec![
                    Owed {
                        submission: "5".into(),
                        outcome: SubmissionOutcome::Landed {
                            commit: Revision::new("e5e5")
                        },
                        key: Some("5:landed".into()),
                    },
                    Owed {
                        submission: "6".into(),
                        outcome: SubmissionOutcome::BranchHeld {
                            branch: "main".into(),
                            hold: the_hold(),
                        },
                        key: Some(key.into()),
                    },
                ],
                passed_over: vec![],
            }
        );
        assert_eq!(seam.confirm(&place, key), Confirmed::Confirmed);
        let last = host.asks().pop().expect("an ask");
        assert_eq!(
            (&last["ask"], &last["keys"]),
            (&serde_json::json!("confirm"), &serde_json::json!([key]))
        );
    }

    /// merge-queue-profile's "Ended, and unread".
    #[test]
    fn a_notice_whose_hold_ended_is_left_out() {
        let mut later = a_key_held();
        later["since"] = serde_json::json!("2026-12-22T11:00:00Z");
        for (key_held, refused) in [(None, false), (Some(later), false), (None, true)] {
            let (seam, host, _) = StandInHost::answering(
                Some("0.146.3"),
                main_held(key_held, refused, serde_json::json!([a_notice()])),
            );
            let place = host.place();
            std::fs::create_dir_all(&place.repository).expect("the repository's folder");
            let Inbox::Outcomes {
                outcomes,
                passed_over,
            } = seam.inbox(&place)
            else {
                panic!("the inbox could not be read");
            };
            assert_eq!(outcomes, vec![]);
            match refused {
                false => assert_eq!(passed_over, vec![], "the hold is over"),
                true => assert!(
                    matches!(
                        passed_over.as_slice(),
                        [over] if over.branch == "main"
                            && over.words.contains("#6")
                            && over.words.contains("main's records cannot be read")
                    ),
                    "{passed_over:?}"
                ),
            }
            assert!(
                host.asks().iter().all(|ask| ask["ask"] != "confirm"),
                "a notice confirmed: {:?}",
                host.asks()
            );
        }
    }

    /// The `confirm` ask of `key` that `sluice confirm <key> --json` in
    /// the place at `location` makes, its caller `SLUICE_AGENT=fix--one`.
    fn confirm_ask(location: &str, key: &str) -> Value {
        serde_json::json!({
            "ask": "confirm",
            "folder": location,
            "worktree": location,
            "keys": [key],
            "json": true,
            "caller": {"SLUICE_AGENT": "fix--one"},
        })
    }

    /// A confirm answered as sluice host answers a change once it waited:
    /// a line saying where it stands, then its `output`, code 0, the
    /// document `sluice confirm --json` prints.
    fn confirmed_after_a_line(ask: &Value) -> Vec<Value> {
        match ask["ask"].as_str() {
            Some("confirm") => vec![
                serde_json::json!({ "stderr": "waiting: sluice host makes the confirmation once the pass in flight and the changes asked before it on this repository end (10s since it was asked)" }),
                serde_json::json!({ "output": {
                    "stdout": "{\"confirmed\":[{\"key\":\"6:landed\",\"branch\":\"main\",\"first\":true}]}\n",
                    "code": 0,
                } }),
            ],
            _ => vec![serde_json::json!({ "error": "the stand-in answers no other ask" })],
        }
    }

    #[test]
    fn a_confirm_is_asked_of_sluice_host_on_its_socket_and_starts_no_sluice() {
        // residents-ask-each-other-by-socket: an outcome flume acted on is
        // confirmed by one `confirm` ask on sluice host's socket, as
        // `sluice confirm <key> --json` in the place asks it, never by a
        // sluice command. sluice host takes it as a change, and the line it
        // sends while it waits is passed over
        // (sluice-host-sends-a-line-every-ten-seconds-while-it-makes-a-change).
        let (seam, host, ran) = StandInHost::new(Some("0.129.0"), confirmed_after_a_line);
        let seam = seam.with_env("SLUICE_AGENT", Some("fix--one"));
        let place = host.place();
        assert_eq!(seam.confirm(&place, "6:landed"), Confirmed::Confirmed);
        assert_eq!(
            host.asks(),
            vec![confirm_ask(&place.location, "6:landed")],
            "the asks"
        );
        assert_eq!(ran_lines(&ran), Vec::<String>::new(), "the sluice commands");
    }

    #[test]
    fn a_confirm_reads_nothing_owed_as_confirmed_and_a_refusal_in_sluices_words() {
        // Code 1, nothing owed under the key, is confirmed, since sluice
        // hands nothing over under it again; any other code leaves the
        // outcome owed in sluice's words, and no sluice command runs.
        fn nothing_owed(_: &Value) -> Vec<Value> {
            vec![serde_json::json!({ "output": {
                "stdout": "{\"error\":{\"kind\":\"not-found\",\"message\":\"nothing is owed under 6:landed\",\"next\":[]}}\n",
                "code": 1,
            } })]
        }
        fn on_no_branch(_: &Value) -> Vec<Value> {
            vec![serde_json::json!({ "output": {
                "stdout": "{\"error\":{\"kind\":\"refused\",\"message\":\"this folder is on no branch, so it is owed nothing to confirm\",\"next\":[]}}\n",
                "code": 2,
            } })]
        }
        let (seam, host, ran) = StandInHost::new(Some("0.129.0"), nothing_owed);
        assert_eq!(
            seam.confirm(&host.place(), "6:landed"),
            Confirmed::Confirmed
        );
        assert_eq!(ran_lines(&ran), Vec::<String>::new(), "the sluice commands");
        let (seam, host, ran) = StandInHost::new(Some("0.129.0"), on_no_branch);
        assert_eq!(
            seam.confirm(&host.place(), "6:landed"),
            Confirmed::CouldNotRead {
                reason:
                    "sluice confirm: this folder is on no branch, so it is owed nothing to confirm"
                        .into(),
            }
        );
        assert_eq!(ran_lines(&ran), Vec::<String>::new(), "the sluice commands");
    }

    #[test]
    fn a_confirm_no_sluice_host_answers_leaves_the_outcome_owed_and_starts_no_sluice() {
        // With no sluice host on its socket, the confirm could not be
        // made, in the socket's words, so the outcome stays owed for the
        // next inbox (flume-confirms-an-outcome-only-once-it-acted-on-it),
        // and no sluice command is started for it.
        let (seam, place, ran, dir) = with_no_host("no-host-confirm");
        let Confirmed::CouldNotRead { reason } = seam.confirm(&place, "6:landed") else {
            panic!("a confirm with no sluice host");
        };
        assert!(
            reason.starts_with("sluice confirm: sluice host answers on no socket at "),
            "the confirm's words: {reason}"
        );
        assert_eq!(ran_lines(&ran), Vec::<String>::new(), "the sluice commands");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The words `call` ended halted with, once the halt it waits under is
    /// set by `halt` when the stand-in holds its ask; it ends within a
    /// second of that.
    fn halted_words<T: Send + 'static>(
        call: impl FnOnce() -> T + Send + 'static,
        halt: impl FnOnce(),
    ) -> String {
        let call = std::thread::spawn(call);
        halt();
        let set = std::time::Instant::now();
        let ended = call.join();
        let took = set.elapsed();
        assert!(
            took < std::time::Duration::from_secs(1),
            "it ended {took:?} after the halt"
        );
        match ended {
            Ok(_) => panic!("a halted call answered"),
            Err(payload) => {
                payload
                    .downcast::<flume_seams::Halted>()
                    .expect("a halted call's payload")
                    .words
            }
        }
    }

    /// merge-queue-profile's "Each ask halted".
    #[test]
    fn a_halt_ends_each_ask_of_sluice_host() {
        type Call = fn(&Sluice, &PlaceRef);
        let calls: [(&str, Call); 5] = [
            ("overview", |seam, place| {
                seam.read_submissions(&place.repository, &["fix/one"]);
            }),
            ("submit", |seam, place| {
                seam.submit(place, &a_submission(), &from_its_worktree(), 0);
            }),
            ("claim", |seam, place| {
                seam.claim_worktree(place);
            }),
            ("confirm", |seam, place| {
                seam.confirm(place, "6:landed");
            }),
            ("forecast", |seam, place| {
                seam.forecast(&place.repository, "fix/one", "main");
            }),
        ];
        for (named, call) in calls {
            let (seam, host, _) =
                StandInHost::answering(Some("0.129.0"), std::sync::Arc::new(|_| None));
            let halt = Halt::default();
            let seam = seam.with_halt(halt.clone());
            let place = host.place();
            let (asking, at) = (seam.clone(), place.clone());
            let words = halted_words(
                move || call(&asking, &at),
                || {
                    while host.asks().is_empty() {
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                    halt.halt();
                },
            );
            assert!(words.contains("sluice host"), "{named}: {words}");
            assert_eq!(host.asks()[0]["ask"], named, "the ask that waited");
            let taken = host.taken.load(std::sync::atomic::Ordering::SeqCst);
            let after = halted_words(
                move || seam.read_submissions(&place.repository, &["fix/one"]),
                || {},
            );
            assert!(after.contains("sluice host"), "{named}: {after}");
            assert_eq!(
                host.taken.load(std::sync::atomic::Ordering::SeqCst),
                taken,
                "{named}: a connection made after the halt"
            );
        }
    }

    /// A read's `output` holding `document`, exiting 0.
    fn printed(document: Value) -> Vec<Value> {
        vec![serde_json::json!({ "output": { "stdout": document.to_string(), "code": 0 } })]
    }

    /// An overview of main, its records at `version` and its one copy
    /// begun at `began`.
    fn overview_of_main(version: u64, began: &str) -> Vec<Value> {
        printed(serde_json::json!({
            "branches": [{ "branch": "main", "version": version }],
            "copies": [{ "remote": "origin", "began": began, "ended": began }],
        }))
    }

    /// The moment 300 milliseconds from now.
    fn soon() -> std::time::Instant {
        std::time::Instant::now() + std::time::Duration::from_millis(300)
    }

    /// `repository`'s read for status with fix/one asked, its bound 300
    /// milliseconds away, which ends within a second.
    fn read_soon(seam: &Sluice, repository: &str) -> RepositoryRead {
        let began = std::time::Instant::now();
        let read = seam.read_repository(repository, &["fix/one"], soon());
        let took = began.elapsed();
        assert!(
            took < std::time::Duration::from_secs(1),
            "the read took {took:?}"
        );
        read
    }

    /// merge-queue-profile's "An overview not answered".
    #[test]
    fn a_repositorys_read_ends_at_its_bound() {
        let answers: [Answering; 2] = [
            std::sync::Arc::new(|_| None),
            std::sync::Arc::new(|ask| match ask["ask"].as_str() {
                Some("overview") => Some(overview_of_main(1, "2026-12-12T10:00:00Z")),
                _ => None,
            }),
        ];
        for answer in answers {
            let (seam, host, _) = StandInHost::answering(Some("0.129.0"), answer);
            let read = read_soon(&seam, &host.place().repository);
            let SubmissionRead::CouldNotRead { reason } = &read.submissions[0].read else {
                panic!("a submission read of a silent sluice host: {read:?}");
            };
            assert!(
                reason.contains("sluice host did not give its answer within 300ms"),
                "sluice host and the bound: {reason}"
            );
            assert_eq!(read.last_read, None, "this process read none before");
        }

        // A listener that takes no connection, its backlog filled. Linux
        // holds a connect there, and macOS refuses it at once.
        let (seam, place, _, dir) = with_no_host("full");
        let socket = seam.socket().expect("the socket's path");
        let _listener = std::os::unix::net::UnixListener::bind(&socket).expect("a listener");
        let bounds = Bounds {
            until: Some(Until::new(soon())),
            ..Bounds::each(ask::WITHIN)
        };
        let mut waiting = vec![];
        while let Ok(lines) =
            crate::line::Lines::connect(&socket, "sluice host", bounds.clone(), |error| {
                error.to_string()
            })
        {
            waiting.push(lines);
        }
        let read = read_soon(&seam, &place.repository);
        let CopiesRead::CouldNotRead { reason } = &read.copies else {
            panic!("copies read of a full listener: {read:?}");
        };
        let named = match cfg!(target_os = "linux") {
            true => "sluice host did not take the connection within 300ms",
            false => "sluice host answers on no socket at ",
        };
        assert!(reason.contains(named), "{reason}");
        let _ = std::fs::remove_dir_all(dir);
    }

    /// merge-queue-profile's "Last read by a settle, then silence".
    #[test]
    fn a_repository_is_given_as_last_read_whole() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        // 0: everything answered; 1: a new overview, and no status of it;
        // 2: everything answered anew.
        let stage = std::sync::Arc::new(AtomicUsize::new(0));
        let now_at = stage.clone();
        let (seam, host, _) = StandInHost::answering(
            Some("0.129.0"),
            std::sync::Arc::new(move |ask| {
                let stage = now_at.load(Ordering::SeqCst);
                let status = |id: u64| {
                    printed(serde_json::json!({ "submissions": [
                        { "id": id, "branch": "main", "state": "waiting", "from": { "head": "fix/one" } },
                    ] }))
                };
                match (ask["ask"].as_str(), stage) {
                    (Some("overview"), 0) => Some(overview_of_main(1, "2026-12-12T10:00:00Z")),
                    (Some("overview"), _) => Some(overview_of_main(2, "2026-12-12T11:00:00Z")),
                    (_, 0) => Some(status(6)),
                    (_, 1) => None,
                    _ => Some(status(7)),
                }
            }),
        );
        let repository = host.place().repository;
        let began = now();
        let settled = seam.read_submissions(&repository, &["fix/one"]);
        let ended = now();
        let id_of = |read: &ReadAcross| match &read.read {
            SubmissionRead::Found { submission } => submission.id.clone(),
            other => panic!("no submission found: {other:?}"),
        };
        assert_eq!(id_of(&settled[0]), "6");

        stage.store(1, Ordering::SeqCst);
        let read = read_soon(&seam, &repository);
        assert_eq!(read.submissions, settled, "the first read's submission");
        let begun = |read: &RepositoryRead| match &read.copies {
            CopiesRead::Read { copies } => copies[0].began.clone(),
            other => panic!("no copies: {other:?}"),
        };
        assert_eq!(
            begun(&read).as_deref(),
            Some("2026-12-12T10:00:00Z"),
            "and its copies, never the newer overview's"
        );
        let last = read.last_read.expect("given as last read");
        assert!(
            (began..=ended).contains(&last.at),
            "the first read's time: {last:?}"
        );
        assert!(
            last.words
                .contains("sluice status: sluice host did not give"),
            "the ask not answered: {last:?}"
        );
        // The copies alone are the last overview's, which was answered.
        let copies = seam.read_repository(&repository, &[], soon());
        assert_eq!(begun(&copies).as_deref(), Some("2026-12-12T11:00:00Z"));
        assert_eq!(copies.last_read, None);

        stage.store(2, Ordering::SeqCst);
        let read = read_soon(&seam, &repository);
        assert_eq!(id_of(&read.submissions[0]), "7", "the new read");
        assert_eq!(begun(&read).as_deref(), Some("2026-12-12T11:00:00Z"));
        assert_eq!(read.last_read, None);
    }

    /// The subscription of flume host to a stand-in sluice host of its own,
    /// which follows `repositories`.
    struct Hearing {
        dir: PathBuf,
        send: tokio::sync::mpsc::UnboundedSender<Value>,
        heard: std::sync::Arc<crate::resident::Heard>,
        holding: tokio::task::JoinHandle<String>,
        // Dropped, it would end the hold.
        _follow: tokio::sync::watch::Sender<std::collections::BTreeSet<String>>,
        _received: tokio::sync::mpsc::UnboundedReceiver<Value>,
    }

    impl Hearing {
        async fn of(test: &str, repositories: &[&str]) -> Hearing {
            use crate::resident::Subscribes;
            let dir = subscription::tests::scratch(test);
            let socket = dir.join("h.sock");
            let (send, _received, _) = subscription::tests::stand_in(&socket).await;
            let set = repositories.iter().map(|name| name.to_string()).collect();
            let (_follow, following) = tokio::sync::watch::channel(set);
            let heard = std::sync::Arc::new(crate::resident::Heard::default());
            let hears = heard.clone();
            let holding = tokio::spawn(async move {
                subscription::Subscription::at(socket)
                    .hold(following, hears, Default::default())
                    .await
            });
            Hearing {
                dir,
                send,
                heard,
                holding,
                _follow,
                _received,
            }
        }

        fn sends(&self, repository: &str, overview: &Value) {
            let document = serde_json::json!({
                "document": { "folder": folder_of(repository), "overview": overview }
            });
            self.send.send(document).expect("the stand-in");
        }

        /// `overview` sent as the first of `repository`, once it is heard.
        async fn first(&self, repository: &str, overview: &Value) {
            self.sends(repository, overview);
            let folder = folder_of(repository);
            for _ in 0..500 {
                if ask::heard(&folder).is_some() {
                    // Its word is taken here, so the next change waits for
                    // its own.
                    return self.told().await;
                }
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
            }
            panic!("nothing heard of {repository}");
        }

        /// `overview` sent as a change of `repository`, once it is told.
        async fn change(&self, repository: &str, overview: &Value) {
            self.sends(repository, overview);
            self.told().await;
        }

        /// Takes the word of one overview that was heard.
        async fn told(&self) {
            tokio::time::timeout(std::time::Duration::from_secs(5), self.heard.notified())
                .await
                .expect("the change heard");
            self.heard.take();
        }

        /// The stand-in closes the subscription, which ends.
        async fn ends(self) {
            drop(self.send);
            let words = self.holding.await.expect("the hold");
            assert!(words.contains("closed the subscription"), "{words}");
            let _ = std::fs::remove_dir_all(self.dir);
        }
    }

    /// The entry 7 of fix/one, queued on main.
    fn entry_7() -> Value {
        serde_json::json!({
            "id": 7, "branch": "main", "state": "waiting", "from": { "head": "fix/one" },
        })
    }

    /// The id of the submission that a read gives.
    fn id_read(read: Option<ReadAcross>) -> String {
        match read.map(|across| across.read) {
            Some(SubmissionRead::Found { submission }) => submission.id,
            other => panic!("no submission found: {other:?}"),
        }
    }

    /// What the stand-in was asked, each with the base it named.
    fn asked(host: &StandInHost) -> Vec<String> {
        host.asks()
            .iter()
            .map(|ask| {
                let word = |key: &str| ask[key].as_str().unwrap_or_default().to_string();
                format!("{} {}", word("ask"), word("target"))
                    .trim()
                    .to_string()
            })
            .collect()
    }

    /// merge-queue-profile's "Heard, moved and ended".
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn a_heard_overview_answers_a_settle() {
        let (seam, host, _) = StandInHost::answering(
            Some("0.129.0"),
            std::sync::Arc::new(|ask| {
                Some(match ask["ask"].as_str() {
                    Some("status") => printed(serde_json::json!({ "submissions": [entry_7()] })),
                    _ => overview_of_main(9, "2026-12-12T10:00:00Z"),
                })
            }),
        );
        let repository = host.place().repository;
        let overview = |version: u64| {
            let mut branches = vec![serde_json::json!({
                "branch": "main", "version": version, "submissions": [entry_7()],
            })];
            branches.extend((1..700).map(|number| {
                serde_json::json!({
                    "branch": format!("train/{number}"),
                    "version": 1,
                    "submissions": [],
                    "recent_from": { "3": format!("fix/of-{number}") },
                })
            }));
            serde_json::json!({ "branches": branches })
        };
        let heard = |branch: &str| seam.heard(&repository, "main", branch);
        assert_eq!(heard("fix/one"), None, "with no subscription");

        let hearing = Hearing::of("heard", &[&repository]).await;
        hearing.first(&repository, &overview(1)).await;
        assert_eq!(id_read(heard("fix/one")), "7");
        assert_eq!(id_read(heard("fix/one")), "7", "asked twice");
        assert_eq!(heard("fix/none"), Some(SubmissionRead::None.into()));
        assert_eq!(asked(&host), vec!["status main"], "at one version");

        hearing.change(&repository, &overview(2)).await;
        assert_eq!(id_read(heard("fix/one")), "7", "once main moved");
        assert!(
            matches!(
                seam.read_entry(&repository, "main", "7"),
                SubmissionRead::Found { .. }
            ),
            "the entry by its id"
        );
        assert_eq!(asked(&host), vec!["status main"; 2], "at two versions");

        hearing.ends().await;
        assert_eq!(heard("fix/one"), None, "once the subscription ended");
    }

    /// merge-queue-profile's "A late overview after a submit".
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn an_overview_from_before_a_submit_is_not_heard() {
        use std::sync::atomic::{AtomicBool, Ordering};
        /// The overview with main's records and train/x's at these versions,
        /// main's holding `entries`.
        fn overview(main: u64, train: u64, entries: &[Value]) -> Value {
            serde_json::json!({ "branches": [
                { "branch": "main", "version": main, "submissions": entries },
                { "branch": "train/x", "version": train, "submissions": [] },
            ] })
        }
        let submitted = std::sync::Arc::new(AtomicBool::new(false));
        let made = submitted.clone();
        let (seam, host, _) = StandInHost::answering(
            Some("0.129.0"),
            std::sync::Arc::new(move |ask| {
                let entries = match made.load(Ordering::SeqCst) {
                    true => vec![entry_7()],
                    false => vec![],
                };
                Some(match (ask["ask"].as_str(), ask["target"].as_str()) {
                    (Some("submit"), _) => {
                        made.store(true, Ordering::SeqCst);
                        submitted_lines(ENTRY, 0)
                    }
                    (Some("overview"), _) => {
                        printed(overview(1 + entries.len() as u64, 2, &entries))
                    }
                    (_, Some("main")) => printed(serde_json::json!({ "submissions": entries })),
                    _ => printed(serde_json::json!({ "submissions": [] })),
                })
            }),
        );
        let place = host.place();
        let repository = place.repository.clone();
        let other = format!("{repository}-other");
        let heard = || seam.heard(&repository, "main", "fix/one");
        let hearing = Hearing::of("before", &[&repository, &other]).await;
        hearing.first(&repository, &overview(1, 1, &[])).await;
        assert_eq!(heard(), Some(SubmissionRead::None.into()));

        let answer = seam.submit(&place, &a_submission(), &from_its_worktree(), 0);
        assert!(
            matches!(answer, Submitted::Submitted { .. }),
            "the submit: {answer:?}"
        );
        let before = overview(1, 2, &[]);
        hearing.change(&repository, &before).await;
        assert_eq!(heard(), None, "an overview from before the submit");
        let read = seam.read_submission(&repository, "fix/one");
        assert_eq!(id_read(Some(read)), "7", "read anew");
        let count = |of: &str| asked(&host).iter().filter(|ask| *ask == of).count();
        assert_eq!(count("overview"), 1, "the overviews asked");

        hearing.sends(&repository, &before);
        // Lines are heard in order, so the one sent before is heard too.
        hearing.first(&other, &before).await;
        let asks = asked(&host);
        assert_eq!(id_read(heard()), "7", "past the overview sent again");
        assert_eq!(asked(&host), asks, "asked for what was heard");
        hearing.ends().await;
    }
}
