//! The merge-queue profile over sluice against the pinned sluice, on
//! scratch repositories gated by a command and, where a base lands on a
//! remote, a local bare remote: nothing reaches a forge, a credential or
//! the host's own sluice state, sluice's checkouts keep their scratch in
//! the test's own folder, and no multiplexer's session reaches sluice.
//! Each test's queues are moved by the host process of its own state
//! folder, which its first submit starts, and no test or settle steps
//! them; a check waits while the test holds it, so a test reads a
//! submission open for as long as it needs
//! (the-merge-queue-seam-submits-and-reads-and-holds-no-wait). The
//! merge-queue seam's scenarios run against it; then a submission from a
//! herdr pane's hook, a failed entry collected once, a queue the settles
//! never step decided by sluice's host process, a conflict's base
//! revision, a conflict sluice answers at the submit itself, through a
//! stand-in for sluice host, and a settle beside that submit, which the
//! inbox gives the same outcome at most, a pull request answered with no
//! entry and the entry taken in from it read to its landing, through the
//! stand-in for sluice host on a base that takes pull requests, a branch
//! that owes the place an outcome and whose records sluice cannot read
//! passed over by the inbox and read-submission while the place's landing
//! is collected, every branch asked at once read from one
//! overview and one status of each base, the sluice fetcher's head of a
//! base as sluice host's refresh answers it, a refresh that fails, and what
//! the policy says of a place, its readiness asked of the pinned sluice's
//! equip and its answer read. A base place's branch is opened and closed
//! by the seam's scenarios, an open of a branch the policy names no table
//! for refused and a close of a branch a submission is queued on kept,
//! each in sluice's words
//! (a-base-places-branch-is-the-merge-queues-to-make-and-close), and
//! submitted by name from the repository; over a stand-in origin, a base
//! place's branch is made there, a fix lands on it, it lands on main by
//! name, its landing read from sluice's status with no inbox run, and it
//! is closed on the origin and the host. A chore submitted with no agent
//! in it lands by sluice's host process and is read and tidied by the
//! settles of a caller keeping watch alone, `flume settle --every 1m`,
//! none of which runs a round of the queue, with no `sluice run` live;
//! and where that host process ended with the chore's check waiting, a
//! settle's read starts another, which lands it.

use super::walk::{finish, stage, unlink_user_scratch, user_scratch, Walk, USER_SCRATCH};
use crate::common::*;
use flume::profiles::fetcher::sluice::SluiceFetcher;
use flume::profiles::merge_queue::sluice::{for_place, Sluice, EQUIP};
use flume::profiles::place::git_worktree::{GitWorktree, Login};
use flume::profiles::place_data;
use flume_conformance::scenario::pass_all;
use flume_conformance::seams::merge_queue::{self, MergeQueueHarness};
use flume_fakes::a_submission;
use flume_seams::*;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// What a place submits from its worktree at `head`.
fn from_worktree(head: &Revision) -> SubmitHead {
    SubmitHead::Worktree { head: head.clone() }
}

/// The submission of `place` alone: sluice takes each launch's submission
/// once, so every place has a launch of its own.
fn submission_of(place: &PlaceRef) -> SubmissionOf {
    SubmissionOf {
        launch: LaunchedBy::Caller {
            launch: Some(format!("the launch of {} on {}", place.branch, place.base)),
        },
        ..a_submission()
    }
}

const POLICY: &str =
    "[tests]\nrunner = \"command\"\ncommand = \"sh check.sh\"\n\n[branches.main]\n";

/// The policy with a table for `bolt/*` beside main's, so sluice lands on
/// `bolt/x` what is cut from main.
const BOLTS: &str = "[tests]\nrunner = \"command\"\ncommand = \"sh check.sh\"\n\n[branches.main]\n\n[branches.\"bolt/*\"]\n";

/// The policy with a table for `train/*` beside main's, so sluice opens,
/// lands on and closes `train/a`.
const TRAINS: &str = "[tests]\nrunner = \"command\"\ncommand = \"sh check.sh\"\n\n[branches.\"train/*\"]\n\n[branches.main]\n";

/// The policy that lands `train/*` and main on the stand-in origin.
const TRAINS_ON_ORIGIN: &str = "[tests]\nrunner = \"command\"\ncommand = \"sh check.sh\"\n\n[branches.\"train/*\"]\nremote = \"origin\"\n\n[branches.main]\nremote = \"origin\"\n";

/// The file in a test's scratch that holds its check while it stands.
const HOLD: &str = "hold";

/// The gate's check: it waits while `hold` stands, looking every 100
/// milliseconds for at most 120 seconds, and then passes, so a test reads
/// a submission open for as long as it holds it.
fn held_check(hold: &Path) -> String {
    format!(
        "i=0\nwhile [ -e '{}' ] && [ \"$i\" -lt 1200 ]; do sleep 0.1; i=$((i + 1)); done\nexit 0\n",
        hold.display()
    )
}

/// A scratch repository gated by sluice, and the place it holds.
struct Harness {
    repository: Repository,
    seam: Sluice,
    home: PathBuf,
    place: PlaceRef,
    locked: RefCell<Vec<PathBuf>>,
    /// The pinned sluice's host process, run as `sluice daemon` as a
    /// host's service manager runs it: the profile's reads ask its socket
    /// and start none (flume-reads-sluices-records-on-sluice-hosts-socket).
    daemon: RefCell<Option<crate::common::resident::Resident>>,
    /// The socket the seam claims each worktree for, served by the test's
    /// own process as flume host serves its own, so sluice host finds the
    /// process that sends a claim serving it
    /// (a-worktree-names-its-one-submitter).
    _submitter: std::os::unix::net::UnixListener,
}

impl Harness {
    fn new() -> Harness {
        Harness::with_policy(POLICY)
    }

    /// A scratch repository whose policy is `policy`, its check held
    /// from the start: written before the place is cut, so the place's
    /// branch carries it, each run of it waits until the test asks a
    /// submission decided, so sluice's host process decides nothing the
    /// test reads open.
    fn with_policy(policy: &str) -> Harness {
        let repository = Repository::new("sluice");
        repository.write(".config/sluice.toml", policy);
        repository.write("check.sh", &held_check(&repository.scratch.path(HOLD)));
        repository.commit("the gate");
        fs::write(repository.scratch.path(HOLD), "").expect("the hold");
        let home = repository.scratch.path("home");
        fs::create_dir_all(&home).expect("the scratch home");
        let mut seam = Sluice::new()
            .with_env("HOME", Some(&home.to_string_lossy()))
            .with_env(
                "XDG_STATE_HOME",
                Some(&home.join("state").to_string_lossy()),
            )
            .with_env(
                "XDG_CONFIG_HOME",
                Some(&home.join("config").to_string_lossy()),
            );
        for (name, _) in std::env::vars() {
            if name.starts_with("SLUICE_") {
                seam = seam.with_env(&name, None);
            }
        }
        // Beside sluice's own folder of the user's scratch, which sluice
        // makes itself, where a socket's path has room.
        let scratch = user_scratch(&repository);
        let socket = scratch.with_file_name("flume.sock");
        let submitter = std::os::unix::net::UnixListener::bind(&socket)
            .unwrap_or_else(|error| panic!("no room for {}: {error}", socket.display()));
        let seam = seam
            .with_env(USER_SCRATCH, Some(&scratch.to_string_lossy()))
            .with_submitter_socket(&socket);
        let place = Harness::worktree(&repository, "fix/one", "fix--one", "work.rs");
        let harness = Harness {
            repository,
            seam,
            home,
            place,
            locked: RefCell::new(vec![]),
            daemon: RefCell::new(None),
            _submitter: submitter,
        };
        harness.daemon();
        harness
    }

    /// sluice run by the test in `dir`, in the scratch home, with no
    /// multiplexer's session.
    fn sluice_command(&self, dir: &Path) -> Command {
        let mut command = Command::new("sluice");
        command.current_dir(dir).stdin(Stdio::null());
        for (name, _) in std::env::vars() {
            if name.starts_with("SLUICE_")
                || name.starts_with("HERDR_")
                || name.starts_with("REX_")
                || name.starts_with("TMUX")
            {
                command.env_remove(name);
            }
        }
        command
            .env("HOME", &self.home)
            .env("XDG_STATE_HOME", self.home.join("state"))
            .env("XDG_CONFIG_HOME", self.home.join("config"))
            .env(USER_SCRATCH, user_scratch(&self.repository));
        command
    }

    /// The pinned sluice's host process, started as `sluice daemon`, and
    /// ready once its socket answers.
    fn daemon(&self) {
        fs::create_dir_all(self.home.join("state/sluice")).expect("sluice's state folder");
        let socket = self.host_socket(&user_scratch(&self.repository));
        let mut command = self.sluice_command(&self.repository.dir);
        command.arg("daemon");
        let log = self.repository.scratch.path("sluice-daemon.log");
        *self.daemon.borrow_mut() = Some(crate::common::resident::Resident::until(
            command,
            log,
            self.home.join("state/sluice/host"),
            move || std::os::unix::net::UnixStream::connect(&socket).is_ok(),
        ));
    }

    /// The seam asking a stand-in for sluice host in place of the pinned
    /// one: `stand_in` is given the socket the seam asks and the pinned
    /// sluice's own, and listens on the first.
    fn through(&self, stand_in: impl FnOnce(&Path, &Path)) -> Sluice {
        let scratch = crate::common::resident::user_scratch();
        fs::set_permissions(&scratch, fs::Permissions::from_mode(0o700)).expect("closed to others");
        stand_in(
            &self.host_socket(&scratch),
            &self.host_socket(&user_scratch(&self.repository)),
        );
        self.seam
            .clone()
            .with_env(USER_SCRATCH, Some(&scratch.to_string_lossy()))
    }

    /// The seam whose first submit, of `place`, is answered decided.
    fn deciding(&self, place: &PlaceRef) -> Sluice {
        let sluice = self.sluice_command(Path::new(&place.location));
        self.through(|socket, pinned| super::walk::deciding_host(socket, pinned, sluice))
    }

    /// The socket of the sluice host of the test's state folder whose user
    /// scratch is `scratch`.
    fn host_socket(&self, scratch: &Path) -> PathBuf {
        flume::profiles::merge_queue::sluice::subscription::socket_from(|name| match name {
            "XDG_STATE_HOME" => Some(self.home.join("state").into()),
            USER_SCRATCH => Some(scratch.into()),
            _ => None,
        })
        .expect("sluice host's socket")
    }

    /// A worktree on `branch` cut from main at `places/<short>`, holding
    /// one commit touching `file`.
    fn worktree(repository: &Repository, branch: &str, short: &str, file: &str) -> PlaceRef {
        let location = repository.dir.join("places").join(short);
        repository.git(&[
            "worktree",
            "add",
            "--quiet",
            "-b",
            branch,
            &location.to_string_lossy(),
            "main",
        ]);
        fs::write(location.join(file), format!("{branch}\n")).expect("the work written");
        git(&location, &["add", file]);
        git(&location, &["commit", "--quiet", "-m", branch]);
        PlaceRef {
            repository: repository.name(),
            location: location.to_string_lossy().into(),
            branch: branch.into(),
            base: "main".into(),
            drive: "local".into(),
        }
    }

    /// A commit on main, past the hook sluice protects it with.
    fn on_main(&self, path: &str, text: &str) -> Revision {
        self.repository.write(path, text);
        self.repository.git(&["add", "--all"]);
        self.repository.git(&[
            "-c",
            "core.hooksPath=/dev/null",
            "commit",
            "--quiet",
            "-m",
            path,
        ]);
        Revision::new(self.repository.git(&["rev-parse", "main"]))
    }

    /// `path` written with `text` and committed on `branch`, through a
    /// worktree of its own removed after: the branch's new head.
    fn on_branch(&self, branch: &str, path: &str, text: &str) -> Revision {
        let dir = self.repository.dir.join("places/on-branch");
        let at = dir.to_string_lossy().into_owned();
        self.repository
            .git(&["worktree", "add", "--quiet", &at, branch]);
        std::fs::write(dir.join(path), text).expect("the branch's file written");
        git(&dir, &["add", "--all"]);
        git(
            &dir,
            &[
                "-c",
                "core.hooksPath=/dev/null",
                "commit",
                "--quiet",
                "-m",
                path,
            ],
        );
        let head = git(&dir, &["rev-parse", "HEAD"]);
        self.repository.git(&["worktree", "remove", "--force", &at]);
        Revision::new(head)
    }

    /// sluice run by the test in `dir`, in the scratch home, with no
    /// multiplexer's session: its JSON answer.
    fn sluice(&self, dir: &Path, args: &[&str]) -> Value {
        self.sluice_ran(dir, args).1
    }

    /// sluice run by the test in `dir`, in the scratch home, with no
    /// multiplexer's session: whether it succeeded, and its JSON answer.
    fn sluice_ran(&self, dir: &Path, args: &[&str]) -> (bool, Value) {
        let output = self
            .sluice_command(dir)
            .args(args)
            .output()
            .expect("sluice runs");
        let answer = serde_json::from_slice(&output.stdout).unwrap_or_else(|_| {
            panic!(
                "sluice {}: {}{}",
                args.join(" "),
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
        });
        (output.status.success(), answer)
    }

    /// The newest record sluice holds of `branch`'s submissions to main.
    fn record(&self, branch: &str) -> Option<Value> {
        let status = self.sluice(&self.repository.dir, &["status", "main", "--all", "--json"]);
        status["submissions"]
            .as_array()?
            .iter()
            .filter(|record| record["from"]["worktree"] == branch)
            .max_by_key(|record| record["id"].as_u64())
            .cloned()
    }

    /// The check held: each run of it waits until [`Harness::release`].
    fn hold(&self) {
        fs::write(self.repository.scratch.path(HOLD), "").expect("the hold");
    }

    /// The check released, so a run of it waiting ends and passes.
    fn release(&self) {
        let _ = fs::remove_file(self.repository.scratch.path(HOLD));
    }

    /// The check released, and main's status read until `branch`'s
    /// newest submission is decided by sluice's host process, which the
    /// submit started, and its outcome owed ([`Harness::is_owed`]); nothing steps main.
    fn decide(&self, branch: &str) {
        self.release();
        let deadline = Instant::now() + Duration::from_secs(90);
        loop {
            let record = self.record(branch);
            if record
                .as_ref()
                .is_none_or(|record| self.is_owed("main", record))
            {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "{branch}'s submission stayed {record:?}; {}",
                self.host_process()
            );
            std::thread::sleep(Duration::from_millis(300));
        }
    }

    /// The newest record sluice holds of `base` submitted by name into
    /// `branch`, a take.
    fn take_record(&self, branch: &str, base: &str) -> Option<Value> {
        let (_, status) =
            self.sluice_ran(&self.repository.dir, &["status", branch, "--all", "--json"]);
        status["submissions"]
            .as_array()?
            .iter()
            .filter(|record| record["from"]["head"] == base)
            .max_by_key(|record| record["id"].as_u64())
            .cloned()
    }

    /// The check released, and `branch`'s status read until the newest
    /// take of `base` into it is decided by sluice's host process, which
    /// the take's submit started; nothing steps `branch`.
    fn taken_decided(&self, branch: &str, base: &str) {
        self.release();
        let deadline = Instant::now() + Duration::from_secs(90);
        loop {
            let state = self
                .take_record(branch, base)
                .and_then(|record| record["state"].as_str().map(str::to_string));
            if !matches!(state.as_deref(), Some("queued" | "testing" | "landing")) {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "the take of {base} into {branch} stayed {state:?}; {}",
                self.host_process()
            );
            std::thread::sleep(Duration::from_millis(300));
        }
    }

    /// What the test's state folder says of sluice's host process: the
    /// one it records, and the end of its log.
    fn host_process(&self) -> String {
        let host = self.home.join("state/sluice/host");
        let read = |name: &str| fs::read_to_string(host.join(name)).unwrap_or_default();
        let log = read("log");
        let tail: Vec<&str> = log.lines().rev().take(20).collect::<Vec<_>>();
        format!(
            "the host process recorded {}, its log ending:\n{}",
            read("version").trim(),
            tail.into_iter().rev().collect::<Vec<_>>().join("\n")
        )
    }
}

impl Harness {
    /// The seam with a `sluice` first on its `PATH` that writes each
    /// command it is asked, a line each, then runs the pinned sluice; and
    /// where it writes them.
    /// The sluice fetcher asking the pinned sluice host that the seam
    /// asks, through which each base is read for an act
    /// (flume-reads-whether-a-host-runs-sluice-from-one-fact).
    fn fetcher(&self) -> SluiceFetcher {
        SluiceFetcher::over(self.seam.clone())
    }

    fn counting(&self) -> (Sluice, PathBuf) {
        let pinned = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
            .map(|dir| dir.join("sluice"))
            .find(|path| path.is_file())
            .expect("the pinned sluice on PATH");
        let bin = self.repository.scratch.path("counted");
        fs::create_dir_all(&bin).expect("the counting sluice's folder");
        let asked = self.repository.scratch.path("sluice-counted");
        let program = bin.join("sluice");
        fs::write(
            &program,
            format!(
                "#!/bin/sh\necho \"$*\" >>'{}'\nexec '{}' \"$@\"\n",
                asked.display(),
                pinned.display()
            ),
        )
        .expect("the counting sluice");
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).expect("it runs");
        let path = std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        )))
        .expect("a PATH");
        let seam = self
            .seam
            .clone()
            .with_env("PATH", Some(&path.to_string_lossy()));
        (seam, asked)
    }
}

impl Harness {
    /// Whether the submission to `base` that `record` gives is decided, and
    /// its outcome, where it has one, is owed to its work: sluice writes the
    /// decided state in the branch's records first, and then commits the
    /// delivery, which its inbox reads, to its store of the drive, so an
    /// inbox between the two gives nothing
    /// (an-outcome-is-owed-to-the-entrys-work-until-its-reader-confirms).
    fn is_owed(&self, base: &str, record: &Value) -> bool {
        match record["state"].as_str() {
            Some("queued" | "testing" | "landing") => false,
            Some("landed" | "failed" | "conflict") => {
                let id = record["id"].to_string();
                let one = ["status", &id, "--branch", base, "--json"];
                self.sluice(&self.repository.dir, &one)["delivery"]["key"].is_string()
            }
            _ => true,
        }
    }

    /// `bolt/x`, made from main, its policy naming it.
    fn open_another(&self) -> &'static str {
        let other = "bolt/x";
        let at = self.repository.dir.join("places/bolt--x");
        self.repository.git(&[
            "worktree",
            "add",
            "--quiet",
            "-b",
            other,
            &at.to_string_lossy(),
            "main",
        ]);
        fs::write(at.join(".config/sluice.toml"), BOLTS).expect("bolt/x's policy");
        git(&at, &["add", ".config/sluice.toml"]);
        git(
            &at,
            &[
                "-c",
                "core.hooksPath=/dev/null",
                "commit",
                "--quiet",
                "--allow-empty",
                "-m",
                "bolt/x's policy",
            ],
        );
        other
    }

    /// `other`'s records made unreadable, as
    /// [`MergeQueueHarness::refuse_another`] gives them. A sluice that keeps
    /// them in files has them locked: the folder first, so its host process,
    /// which writes a branch's records as a new file in place of the old
    /// one, puts no readable one there after the file is locked. A sluice
    /// that keeps them in its store has `other`'s document there damaged.
    fn lock_records(&self, other: &str) {
        let records = self.repository.dir.join(".git/sluice").join(other);
        let file = records.join("branch.json");
        if file.exists() {
            fs::set_permissions(&records, fs::Permissions::from_mode(0o500))
                .expect("the records' folder locked");
            fs::set_permissions(&file, fs::Permissions::from_mode(0o000))
                .expect("the records locked");
            self.locked.borrow_mut().extend([file, records]);
        } else {
            self.damage_records(other);
        }
        let deadline = Instant::now() + Duration::from_secs(30);
        while self
            .sluice_ran(&self.repository.dir, &["status", other, "--all", "--json"])
            .0
        {
            assert!(
                Instant::now() < deadline,
                "sluice read {other}'s status for 30 seconds after its records were locked"
            );
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// `other`'s document damaged in the tables of sluice's store, while no
    /// host process of sluice's has them open. The table and its columns are
    /// sluice's own, so a sluice that names them otherwise fails here.
    fn damage_records(&self, other: &str) {
        self.daemon.borrow_mut().take();
        let mut damaged = 0;
        let stores = self.home.join("state/sluice/host/stores");
        for store in fs::read_dir(&stores).expect("sluice's stores").flatten() {
            for file in fs::read_dir(store.path()).expect("a store").flatten() {
                let name = file.file_name().to_string_lossy().into_owned();
                if !name.starts_with("state") || !name.ends_with(".db") {
                    continue;
                }
                let tables = rusqlite::Connection::open(file.path()).expect("the store's tables");
                damaged += tables
                    .execute(
                        r#"update "queue_documents" set "body" = 'no document'
                           where "branch" = ? and "name" = 'branch'"#,
                        [other],
                    )
                    .expect("the store's documents");
            }
        }
        assert!(damaged > 0, "no store of sluice's holds {other}'s document");
        self.daemon();
    }

    /// `bolt/x`, whose records sluice cannot read, owing the place an
    /// outcome: the place's own work submitted to it and decided, and then
    /// its records locked. The inbox reads a branch's records for each
    /// outcome that the store holds for the place there, and no others.
    fn refuse_another_owing(&self, place: &PlaceRef) -> String {
        let other = self.open_another();
        let entry = self.sluice(
            Path::new(&place.location),
            &["submit", other, "--no-wait", "--json"],
        );
        let id = entry["id"].as_u64();
        assert!(id.is_some(), "the submission to {other}: {entry}");
        self.release();
        let deadline = Instant::now() + Duration::from_secs(90);
        loop {
            let status = self.sluice(&self.repository.dir, &["status", other, "--all", "--json"]);
            let record = status["submissions"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|record| record["id"].as_u64() == id);
            if record.is_some_and(|record| self.is_owed(other, record)) {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "the submission to {other} stayed {record:?}; {}",
                self.host_process()
            );
            std::thread::sleep(Duration::from_millis(300));
        }
        self.hold();
        self.lock_records(other);
        other.into()
    }
}

/// `branch`'s newest submission to `base`, read through `seam` by
/// read-submission alone until sluice's host process decides it, the
/// profile's step answering once that `base`'s queue moves on its own.
fn read_until_decided(seam: &Sluice, repository: &str, base: &str, branch: &str) -> Submission {
    assert_eq!(
        seam.step(repository, base),
        Stepped::MovesOnItsOwn,
        "a step of {base}"
    );
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        match seam.read_submission(repository, branch).read {
            SubmissionRead::Found { submission } if !submission.state.open() => return submission,
            SubmissionRead::Found { .. } => {}
            other => panic!("read-submission of {branch} gave {other:?}"),
        }
        assert!(
            Instant::now() < deadline,
            "{branch}'s submission to {base} was never decided"
        );
        std::thread::sleep(Duration::from_millis(300));
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        // Released first, so every run ends and the host process of the
        // test's state folder ends with nothing in play.
        self.release();
        self.daemon.borrow_mut().take();
        for path in self.locked.borrow_mut().drain(..).rev() {
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o755));
        }
        unlink_user_scratch(&self.repository);
    }
}

impl MergeQueueHarness for Harness {
    type Seam = Sluice;

    fn seam(&self) -> &Sluice {
        &self.seam
    }

    fn place(&self) -> (PlaceRef, Revision) {
        let head = git(Path::new(&self.place.location), &["rev-parse", "HEAD"]);
        (self.place.clone(), Revision::new(head))
    }

    fn will_fail(&self, words: &str) {
        self.on_main(
            ".config/sluice.toml",
            &POLICY.replace("sh check.sh", &format!("echo '{words}' >&2; exit 1")),
        );
    }

    fn will_conflict(&self, _place: &PlaceRef, file: &str) {
        self.on_main(file, "the base's own\n");
    }

    /// `bolt/ahead`, cut from main, changing `file`, submitted to main
    /// from a worktree of its own and held under test, and the place's
    /// branch changing `file` too, so the place's submission forms behind
    /// it in conflict with it alone
    /// (a-conflict-names-what-is-contested-and-every-entry-it-is-contested-with).
    fn will_conflict_with_entry_ahead(&self, place: &PlaceRef, file: &str) -> Submission {
        self.hold();
        let ahead = Harness::worktree(&self.repository, "bolt/ahead", "bolt--ahead", file);
        let entry = self.sluice(
            Path::new(&ahead.location),
            &["submit", "main", "--no-wait", "--json"],
        );
        assert!(entry["id"].is_u64(), "bolt/ahead's submission: {entry}");
        let location = Path::new(&place.location);
        fs::write(location.join(file), format!("{}\n", place.branch)).expect("the work written");
        git(location, &["add", file]);
        git(location, &["commit", "--quiet", "-m", file]);
        Submission {
            id: entry["id"].to_string(),
            branch: ahead.branch,
            target: "main".into(),
            state: SubmissionState::Waiting,
            request: None,
            head: None,
            priority: None,
            branch_hold: None,
        }
    }

    fn will_hold(&self) {
        self.hold();
    }

    fn until_decided(&self, place: &PlaceRef) {
        self.decide(&place.branch);
    }

    fn withdraw(&self, place: &PlaceRef) {
        let id = self.record(&place.branch).expect("a submission")["id"].to_string();
        self.sluice(&self.repository.dir, &["withdraw", &id, "--json"]);
        self.release();
    }

    fn land_elsewhere(&self, place: &PlaceRef) {
        let other = self.repository.dir.join("places/other");
        self.repository.git(&[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "other",
            &other.to_string_lossy(),
            &place.branch,
        ]);
        self.sluice(&other, &["submit", "main", "--no-wait", "--json"]);
        self.decide("other");
        assert_eq!(
            self.record("other").expect("the other submission")["state"],
            "landed",
            "the other branch's landing"
        );
    }

    fn open_submission(&self, place: &PlaceRef) -> Submission {
        self.hold();
        let entry = self.sluice(
            Path::new(&place.location),
            &["submit", "main", "--no-wait", "--json"],
        );
        Submission {
            id: entry["id"].to_string(),
            branch: place.branch.clone(),
            target: "main".into(),
            state: SubmissionState::Waiting,
            request: None,
            head: None,
            priority: None,
            branch_hold: None,
        }
    }

    fn base_elsewhere(&self, _repository: &str, base: &str) -> Revision {
        let remote = self.repository.bare_remote();
        self.repository
            .git(&["remote", "add", "origin", &remote.to_string_lossy()]);
        self.on_main(
            ".config/sluice.toml",
            &format!("{POLICY}remote = \"origin\"\n"),
        );
        self.repository.git(&["push", "--quiet", "origin", base]);
        let elsewhere = self.repository.scratch.path("elsewhere");
        git(
            &self.repository.scratch.root,
            &[
                "clone",
                "--quiet",
                &remote.to_string_lossy(),
                &elsewhere.to_string_lossy(),
            ],
        );
        fs::write(elsewhere.join("remote.rs"), "remote\n").expect("the remote's work");
        git(&elsewhere, &["add", "remote.rs"]);
        git(&elsewhere, &["commit", "--quiet", "-m", "on the remote"]);
        git(&elsewhere, &["push", "--quiet", "origin", base]);
        // The host's copy brought up as a launch's head brings it, by
        // sluice host's refresh.
        let head = self
            .fetcher()
            .head(&self.repository.name(), "origin", base, HeadFor::Launch);
        assert!(
            matches!(head, RemoteHead::At { .. }),
            "sluice host's refresh of {base}: {head:?}"
        );
        Revision::new(git(&elsewhere, &["rev-parse", "HEAD"]))
    }

    /// `trial`, made from main, whose policy names a table for main
    /// alone, so sluice lands nothing on it.
    fn base_unlanded(&self, _repository: &str) -> String {
        self.repository.git(&["branch", "trial", "main"]);
        "trial".into()
    }

    /// Each folder the pinned sluice host lists to answer the profile's
    /// reads, locked: the stores of the drives it serves,
    /// `$XDG_STATE_HOME/sluice/host/stores/`, whose listing the inbox
    /// reads to collect what is owed, and the repository's records,
    /// `<common>/sluice/`, whose listing the overview reads to name each
    /// branch read-submission asks the status of. Each listing that is
    /// refused fails its read whole, so the inbox and read-submission each
    /// say they could not read.
    fn unreadable(&self) {
        let stores = self.home.join("state/sluice/host/stores");
        let records = self.repository.dir.join(".git/sluice");
        for folder in [stores, records] {
            fs::create_dir_all(&folder).expect("sluice's folder");
            fs::set_permissions(&folder, fs::Permissions::from_mode(0o000))
                .expect("sluice's folder locked");
            self.locked.borrow_mut().push(folder);
        }
    }

    /// `bolt/x`, its policy naming it, given a submission from `unit/x`,
    /// whose records sluice then cannot read, as [`Harness::lock_records`]
    /// makes them. The branch is given once
    /// `sluice status bolt/x` refuses it, read until it does within 30
    /// seconds; it and the inbox refuse the branch from then on, as sluice
    /// refused one whose policy it could no longer read on deneb on
    /// 2026-11-04.
    fn refuse_another(&self, _place: &PlaceRef) -> String {
        let other = self.open_another();
        let unit = self.repository.dir.join("places/unit--x");
        self.repository.git(&[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "unit/x",
            &unit.to_string_lossy(),
            other,
        ]);
        fs::write(unit.join("x.rs"), "unit/x\n").expect("the work written");
        git(&unit, &["add", "x.rs"]);
        git(&unit, &["commit", "--quiet", "-m", "unit/x"]);
        let entry = self.sluice(&unit, &["submit", other, "--no-wait", "--json"]);
        assert!(entry["id"].is_u64(), "bolt/x's submission: {entry}");
        self.lock_records(other);
        other.into()
    }

    fn branch_head(&self, _repository: &str, branch: &str) -> Option<Revision> {
        let head = self
            .repository
            .git(&["branch", "--list", branch, "--format=%(objectname)"]);
        (!head.is_empty()).then(|| Revision::new(head))
    }

    fn change_on(&self, _repository: &str, branch: &str, file: &str) -> Revision {
        self.on_branch(branch, file, "the branch's own\n")
    }

    fn move_base_against(
        &self,
        _repository: &str,
        _base: &str,
        _branch: &str,
        file: &str,
    ) -> Revision {
        self.on_main(file, "the base's own\n")
    }

    fn move_base(&self, _repository: &str, _base: &str, file: &str) -> Revision {
        self.on_main(file, "the base's own\n")
    }

    fn until_taken(&self, _repository: &str, branch: &str, base: &str) {
        self.taken_decided(branch, base);
    }

    /// The branch of the claim sluice records of the place's worktree, as
    /// `sluice protect --list --json` run in it names its `submitter`.
    fn worktree_claim(&self, place: &PlaceRef) -> Option<String> {
        let listed = self.sluice(Path::new(&place.location), &["protect", "--list", "--json"]);
        listed["submitter"]["branch"].as_str().map(str::to_string)
    }
}

#[test]
fn the_sluice_profile_passes_the_merge_queue_scenarios() {
    pass_all("merge queue", &merge_queue::scenarios(), Harness::new);
}

/// The seam's claim scenarios over the pinned sluice: the harness serves
/// the socket it builds the profile with from the test's own process, as
/// flume host serves its own, so sluice host takes the claim, its release
/// and the submit after it from the process that serves it
/// (a-worktree-names-its-one-submitter).
#[test]
fn the_sluice_profile_passes_the_claim_scenarios() {
    pass_all(
        "merge queue's claims",
        &merge_queue::claim_scenarios(),
        Harness::new,
    );
}

#[test]
fn the_sluice_profile_passes_the_base_place_scenarios() {
    // The seam's base-place scenarios, over a policy that names
    // `train/*`: a branch opened and closed, and submitted by name from
    // the repository
    // (a-base-places-branch-is-the-merge-queues-to-make-and-close).
    pass_all(
        "merge queue's base place",
        &merge_queue::base_place_scenarios(),
        || Harness::with_policy(TRAINS),
    );
}

#[test]
fn a_base_places_branch_over_a_scratch_repository() {
    // A base place's branch through the profile alone, on a scratch
    // repository whose policy lands `train/*` and main on a stand-in
    // origin: sluice makes `train/a` there, a fix cut from it lands on it
    // by sluice's host process, which its submit started, the base
    // place's submission of `train/a` by name from the repository lands
    // on main the same way, no settle stepping either queue, its landing
    // read from sluice's status with no inbox run, and its close removes
    // it on the origin and the host. The profile runs sluice and a fetch
    // alone, so nothing of flume's pushes or moves a branch
    // (flume-never-commits-merges-rebases-or-lands).
    let harness = Harness::with_policy(TRAINS_ON_ORIGIN);
    // Nothing here is read open, so every check passes as it runs.
    harness.release();
    let repository = harness.repository.name();
    let remote = harness.repository.bare_remote();
    harness
        .repository
        .git(&["remote", "add", "origin", &remote.to_string_lossy()]);
    harness.repository.fetch("origin", &[]);
    let on_origin = |branch: &str| on_remote(&harness.repository.dir, &remote, branch);
    let main = on_origin("main").expect("main on the origin");

    let BranchOpened::Made { revision } = harness.seam.open(&repository, "train/a", "main") else {
        panic!("train/a was not opened");
    };
    assert_eq!(revision.0, main, "train/a made at main's revision");
    assert_eq!(
        on_origin("train/a").as_deref(),
        Some(main.as_str()),
        "train/a on the origin"
    );

    harness.repository.fetch("origin", &["train/a"]);
    let fix = harness.repository.dir.join("places/fix--a");
    harness.repository.git(&[
        "worktree",
        "add",
        "--quiet",
        "-b",
        "fix/a",
        &fix.to_string_lossy(),
        "origin/train/a",
    ]);
    fs::write(fix.join("a.rs"), "fix/a\n").expect("the fix's work");
    git(&fix, &["add", "a.rs"]);
    git(&fix, &["commit", "--quiet", "-m", "fix/a"]);
    let fix_place = PlaceRef {
        repository: repository.clone(),
        location: fix.to_string_lossy().into(),
        branch: "fix/a".into(),
        base: "train/a".into(),
        drive: "local".into(),
    };
    let head = Revision::new(git(&fix, &["rev-parse", "HEAD"]));
    let Submitted::Submitted { .. } = harness.seam.submit(
        &fix_place,
        &submission_of(&fix_place),
        &from_worktree(&head),
        0,
    ) else {
        panic!("the fix's submit to train/a was refused");
    };
    let landed = read_until_decided(&harness.seam, &repository, "train/a", "fix/a");
    assert!(
        matches!(landed.state, SubmissionState::Landed { .. }),
        "the fix came to {landed:?}"
    );
    let train = on_origin("train/a").expect("train/a on the origin");
    assert_eq!(
        git(
            &harness.repository.dir,
            &[
                "--git-dir",
                &remote.to_string_lossy(),
                "show",
                &format!("{train}:a.rs")
            ],
        ),
        "fix/a",
        "the fix on train/a"
    );

    let (seam, asked) = harness.counting();
    let base_place = PlaceRef {
        repository: repository.clone(),
        location: harness
            .repository
            .dir
            .join("places/train--a")
            .to_string_lossy()
            .into(),
        branch: "train/a".into(),
        base: "main".into(),
        drive: "local".into(),
    };
    let subject = "chore(bolt): people sign in with a passkey";
    let submission = match seam.submit(
        &base_place,
        &SubmissionOf {
            subject: Some(subject.into()),
            ..submission_of(&base_place)
        },
        &SubmitHead::Branch {
            branch: "train/a".into(),
            revision: Revision::new(train.clone()),
        },
        0,
    ) {
        Submitted::Submitted { submission } => submission,
        other => panic!("train/a's submit by name answered {other:?}"),
    };
    assert_eq!(
        (submission.branch.as_str(), submission.target.as_str()),
        ("train/a", "main"),
        "the submission by name"
    );
    let landed = read_until_decided(&seam, &repository, "main", "train/a");
    assert_eq!(landed.id, submission.id, "the landing read by its branch");
    let SubmissionState::Landed { commit } = &landed.state else {
        panic!("train/a came to {landed:?}");
    };
    let main = on_origin("main").expect("main on the origin");
    let line = git(
        &harness.repository.dir,
        &[
            "--git-dir",
            &remote.to_string_lossy(),
            "log",
            "-1",
            "--format=%s",
            &commit.0,
        ],
    );
    assert!(line.contains(subject), "the landing's first line: {line}");
    assert_eq!(
        git(
            &harness.repository.dir,
            &[
                "--git-dir",
                &remote.to_string_lossy(),
                "show",
                &format!("{main}:a.rs")
            ],
        ),
        "fix/a",
        "train/a's work on main"
    );
    // The pinned sluice is handed the work by sluice host: its release is
    // read from sluice host's hello and the submit by name asked on its
    // socket, so the `sluice` program logs no `--version` and no submit
    // (flume-hands-no-work-to-a-merge-queue-too-old-to-merge-it-by-itself,
    // a-worktree-names-its-one-submitter).
    let asked = fs::read_to_string(&asked).unwrap_or_default();
    assert!(
        !asked
            .lines()
            .any(|line| line == "--version" || line.starts_with("submit")),
        "a sluice command for the submit by name: {asked}"
    );
    assert!(
        !asked.lines().any(|line| line.starts_with("inbox")),
        "an inbox ran for a submission by name: {asked}"
    );
    let worktrees = harness.repository.git(&["worktree", "list", "--porcelain"]);
    assert!(
        !worktrees.contains("branch refs/heads/train/a"),
        "a worktree on train/a: {worktrees}"
    );
    assert!(
        !Path::new(&base_place.location).exists(),
        "something stands at the base place's location"
    );

    assert_eq!(
        harness.seam.close(&repository, "train/a", "main"),
        BranchClosed::Removed,
        "train/a's close into main"
    );
    assert_eq!(on_origin("train/a"), None, "train/a on the origin");
    assert_eq!(
        harness.branch_head(&repository, "train/a"),
        None,
        "train/a on the host"
    );
}

#[test]
fn a_base_places_branch_forecast_over_a_scratch_repository() {
    // A base place's branch forecast over a scratch repository: sluice
    // lands main and `train/*` on a stand-in origin; flume opens `train/a`,
    // a fix lands a change to README.md on it, and the forecast of
    // `train/a` onto main is clear at main's revision; a change to
    // README.md lands on main, and the next is in conflict on README.md at
    // main's new revision, meeting main itself. Neither leaves an entry of
    // `train/a` in main's records
    // (a-forecast-forms-what-a-submit-would-and-changes-nothing). Each
    // landing is sluice's host process's, which its submit started, no
    // settle stepping its queue.
    let harness = Harness::with_policy(TRAINS_ON_ORIGIN);
    // Nothing here is read open, so every check passes as it runs.
    harness.release();
    let repository = harness.repository.name();
    let remote = harness.repository.bare_remote();
    harness
        .repository
        .git(&["remote", "add", "origin", &remote.to_string_lossy()]);
    harness.repository.fetch("origin", &[]);
    let on_origin =
        |branch: &str| on_remote(&harness.repository.dir, &remote, branch).map(Revision::new);
    let BranchOpened::Made { .. } = harness.seam.open(&repository, "train/a", "main") else {
        panic!("train/a was not opened");
    };
    // A place on `from`, cut where the origin holds it, landing a change
    // to README.md written `text` on it.
    let lands = |name: &str, from: &str, text: &str| {
        harness.repository.fetch("origin", &[from]);
        let location = harness.repository.dir.join("places").join(name);
        harness.repository.git(&[
            "worktree",
            "add",
            "--quiet",
            "-b",
            name,
            &location.to_string_lossy(),
            &format!("origin/{from}"),
        ]);
        fs::write(location.join("README.md"), text).expect("the work written");
        git(&location, &["add", "README.md"]);
        git(&location, &["commit", "--quiet", "-m", name]);
        let place = PlaceRef {
            repository: repository.clone(),
            location: location.to_string_lossy().into(),
            branch: name.into(),
            base: from.into(),
            drive: "local".into(),
        };
        let head = Revision::new(git(&location, &["rev-parse", "HEAD"]));
        let Submitted::Submitted { .. } =
            harness
                .seam
                .submit(&place, &submission_of(&place), &from_worktree(&head), 0)
        else {
            panic!("{name}'s submit to {from} was refused");
        };
        let landed = read_until_decided(&harness.seam, &repository, from, name);
        assert!(
            matches!(landed.state, SubmissionState::Landed { .. }),
            "{name} came to {landed:?}"
        );
    };
    let no_entry = || {
        let status = harness.sluice(
            &harness.repository.dir,
            &["status", "main", "--all", "--json"],
        );
        let entries: Vec<&Value> = status["submissions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|record| {
                record["from"]["head"] == "train/a" || record["from"]["worktree"] == "train/a"
            })
            .collect();
        assert!(entries.is_empty(), "train/a's entries on main: {entries:?}");
    };

    lands("fix-a", "train/a", "the branch's own\n");
    let head = on_origin("train/a").expect("train/a on the origin");
    let main = on_origin("main").expect("main on the origin");
    assert_eq!(
        harness.seam.forecast(&repository, "train/a", "main"),
        Forecast::Clear {
            head: head.clone(),
            onto: main,
        },
        "the forecast while the two merge"
    );
    no_entry();

    lands("other", "main", "the base's own\n");
    let main = on_origin("main").expect("main on the origin");
    match harness.seam.forecast(&repository, "train/a", "main") {
        Forecast::Conflict {
            head: at,
            onto,
            files,
            with,
            words,
            ..
        } => {
            assert_eq!(at, head, "the head forecast");
            assert_eq!(onto, main, "main's new revision");
            assert_eq!(files, vec!["README.md".to_string()], "the files contested");
            assert!(with.is_empty(), "a conflict with main met {with:?}");
            assert!(
                words.contains("README.md") && words.contains(&main.0),
                "the words: {words}"
            );
        }
        other => panic!("the forecast once main moved: {other:?}"),
    }
    no_entry();
}

/// The take of `base` into `branch` read through `seam` by read-taken
/// alone until sluice's host process decides it, nothing stepping
/// `branch`'s queue.
fn read_until_taken(seam: &Sluice, repository: &str, branch: &str, base: &str) -> Submission {
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        match seam.read_taken(repository, branch, base).read {
            SubmissionRead::Found { submission } if !submission.state.open() => return submission,
            SubmissionRead::Found { .. } | SubmissionRead::None => {}
            SubmissionRead::CouldNotRead { reason } => {
                panic!("read-taken of {branch} from {base} could not read: {reason}")
            }
        }
        assert!(
            Instant::now() < deadline,
            "the take of {base} into {branch} was never decided"
        );
        std::thread::sleep(Duration::from_millis(300));
    }
}

/// A scratch repository whose policy lands `train/*` and main on a
/// stand-in origin, with every check passing as it runs, `train/a`
/// opened from main by the profile: the harness and the origin.
fn train_on_origin() -> (Harness, PathBuf) {
    let harness = Harness::with_policy(TRAINS_ON_ORIGIN);
    harness.release();
    let remote = harness.repository.bare_remote();
    harness
        .repository
        .git(&["remote", "add", "origin", &remote.to_string_lossy()]);
    harness.repository.fetch("origin", &[]);
    let BranchOpened::Made { .. } =
        harness
            .seam
            .open(&harness.repository.name(), "train/a", "main")
    else {
        panic!("train/a was not opened");
    };
    (harness, remote)
}

/// Where the origin `remote` holds `branch`, none where it holds no such
/// branch.
fn on_origin(harness: &Harness, remote: &Path, branch: &str) -> Option<Revision> {
    on_remote(&harness.repository.dir, remote, branch).map(Revision::new)
}

/// `file` of `revision` as the origin `remote` holds it.
fn shown(harness: &Harness, remote: &Path, revision: &Revision, file: &str) -> String {
    git(
        &harness.repository.dir,
        &[
            "--git-dir",
            &remote.to_string_lossy(),
            "show",
            &format!("{revision}:{file}"),
        ],
    )
}

/// A place `name` cut from `from` where the origin holds it, landing a
/// change to `file` written `text` on it by sluice's host process.
fn lands(harness: &Harness, name: &str, from: &str, file: &str, text: &str) {
    let repository = harness.repository.name();
    harness.repository.fetch("origin", &[from]);
    let location = harness.repository.dir.join("places").join(name);
    harness.repository.git(&[
        "worktree",
        "add",
        "--quiet",
        "-b",
        name,
        &location.to_string_lossy(),
        &format!("origin/{from}"),
    ]);
    fs::write(location.join(file), text).expect("the work written");
    git(&location, &["add", file]);
    git(&location, &["commit", "--quiet", "-m", name]);
    let place = PlaceRef {
        repository: repository.clone(),
        location: location.to_string_lossy().into(),
        branch: name.into(),
        base: from.into(),
        drive: "local".into(),
    };
    let head = Revision::new(git(&location, &["rev-parse", "HEAD"]));
    let Submitted::Submitted { .. } =
        harness
            .seam
            .submit(&place, &submission_of(&place), &from_worktree(&head), 0)
    else {
        panic!("{name}'s submit to {from} was refused");
    };
    let landed = read_until_decided(&harness.seam, &repository, from, name);
    assert!(
        matches!(landed.state, SubmissionState::Landed { .. }),
        "{name} came to {landed:?}"
    );
}

/// The base place on `train/a` of the harness's repository.
fn train_a(harness: &Harness) -> PlaceRef {
    PlaceRef {
        repository: harness.repository.name(),
        location: harness
            .repository
            .dir
            .join("places/train--a")
            .to_string_lossy()
            .into(),
        branch: "train/a".into(),
        base: "main".into(),
        drive: "local".into(),
    }
}

#[test]
fn a_base_taken_into_a_base_places_branch_over_a_scratch_repository() {
    // A base taken into a base place's branch over a scratch repository:
    // the pinned sluice lands main and `train/*` on a stand-in origin;
    // flume opens `train/a` from main, a change lands on main, and flume
    // takes main into `train/a` and reads it until it is decided, no sluice
    // command of the test's or flume's stepping the queue. sluice's host
    // process lands the take on `train/a` with no worktree on it anywhere,
    // `train/a` on the origin holds main's new revision, flume reads the
    // landing from sluice's records of `train/a` with no `sluice inbox` run
    // for it, and read-submission of `train/a` gives no submission
    // (a-base-place-takes-its-base-in-through-the-merge-queue-at-its-callers-ask).
    let (harness, remote) = train_on_origin();
    let repository = harness.repository.name();
    lands(&harness, "fix-m", "main", "m.rs", "fix-m\n");
    let main = on_origin(&harness, &remote, "main").expect("main on the origin");
    let RemoteHead::At { revision } =
        harness
            .fetcher()
            .head(&repository, "origin", "main", HeadFor::Take)
    else {
        panic!("main's revision unread");
    };
    assert_eq!(revision, main, "main's revision where it lives");

    let (seam, asked) = harness.counting();
    let bolt = train_a(&harness);
    let take = match seam.take(&bolt, &revision, 0) {
        Submitted::Submitted { submission } | Submitted::Decided { submission, .. } => submission,
        other => panic!("the take of main into train/a answered {other:?}"),
    };
    assert_eq!(
        (take.branch.as_str(), take.target.as_str()),
        ("main", "train/a"),
        "the take"
    );
    let landed = read_until_taken(&seam, &repository, "train/a", "main");
    assert_eq!(landed.id, take.id, "the take read from train/a's records");
    let train = on_origin(&harness, &remote, "train/a").expect("train/a on the origin");
    assert_eq!(
        landed.state,
        SubmissionState::Landed {
            commit: train.clone()
        },
        "the take came to {landed:?}"
    );
    assert_eq!(
        shown(&harness, &remote, &train, "m.rs"),
        "fix-m",
        "main's new revision on train/a"
    );
    assert!(
        git(
            &harness.repository.dir,
            &[
                "--git-dir",
                &remote.to_string_lossy(),
                "rev-list",
                &format!("{train}..{main}"),
            ],
        )
        .is_empty(),
        "train/a lacks main's revision {main}"
    );
    // The take is sluice host's submit, asked on its socket after its
    // hello named its release: the `sluice` program logs no `--version`
    // and no submit for it, and sluice host recorded main taken into
    // train/a (a-worktree-names-its-one-submitter).
    let asked = fs::read_to_string(&asked).unwrap_or_default();
    assert!(
        !asked
            .lines()
            .any(|line| line == "--version" || line.starts_with("submit")),
        "a sluice command for the take: {asked}"
    );
    assert!(
        harness.take_record("train/a", "main").is_some(),
        "sluice host recorded no take of main into train/a"
    );
    assert!(
        !asked.lines().any(|line| line.starts_with("inbox")),
        "an inbox ran for a take: {asked}"
    );
    let worktrees = harness.repository.git(&["worktree", "list", "--porcelain"]);
    assert!(
        !worktrees.contains("branch refs/heads/train/a"),
        "a worktree on train/a: {worktrees}"
    );
    assert!(
        !Path::new(&bolt.location).exists(),
        "something stands at the base place's location"
    );
    assert_eq!(
        seam.read_submission(&repository, "train/a").read,
        SubmissionRead::None,
        "read-submission of train/a"
    );
}

#[test]
fn a_take_in_conflict_over_a_scratch_repository() {
    // A take in conflict over a scratch repository: a fix lands a change to README.md on `train/a`,
    // another change to README.md lands on main, and flume takes main
    // into `train/a` and reads it until it is decided: read-taken gives it
    // in conflict on README.md at main's revision, the entry's head, with
    // sluice's words, and `train/a` stands where it stood.
    let (harness, remote) = train_on_origin();
    let repository = harness.repository.name();
    lands(
        &harness,
        "fix-a",
        "train/a",
        "README.md",
        "the branch's own\n",
    );
    lands(&harness, "other", "main", "README.md", "the base's own\n");
    let train = on_origin(&harness, &remote, "train/a").expect("train/a on the origin");
    let main = on_origin(&harness, &remote, "main").expect("main on the origin");
    let take = match harness.seam.take(&train_a(&harness), &main, 0) {
        Submitted::Submitted { submission } | Submitted::Decided { submission, .. } => submission,
        other => panic!("the take of main into train/a answered {other:?}"),
    };
    let decided = read_until_taken(&harness.seam, &repository, "train/a", "main");
    assert_eq!(decided.id, take.id, "the take read from train/a's records");
    match decided.state {
        SubmissionState::Conflict {
            files, base, words, ..
        } => {
            assert_eq!(files, vec!["README.md".to_string()], "the files contested");
            assert_eq!(
                base,
                Some(main.clone()),
                "main's revision, the entry's head"
            );
            assert!(
                words.contains("README.md"),
                "sluice's words name no README.md: {words}"
            );
        }
        other => panic!("the take came to {other:?}"),
    }
    assert_eq!(
        on_origin(&harness, &remote, "train/a"),
        Some(train),
        "train/a moved"
    );
}

#[test]
fn an_open_of_a_branch_the_policy_names_no_table_for_is_refused_in_sluices_words() {
    let harness = Harness::new();
    let repository = harness.repository.name();
    match harness.seam.open(&repository, "other/a", "main") {
        BranchOpened::Refused { reason } => assert!(
            reason.starts_with("sluice branch create: ")
                && reason.contains("no [branches] table")
                && reason.contains("other/a"),
            "the refusal is not sluice's words: {reason}"
        ),
        other => panic!("an open the policy names no table for answered {other:?}"),
    }
    assert_eq!(
        harness.branch_head(&repository, "other/a"),
        None,
        "a branch made"
    );
}

#[test]
fn a_close_sluice_refuses_keeps_the_branch_in_its_words() {
    let harness = Harness::with_policy(TRAINS);
    let repository = harness.repository.name();
    let BranchOpened::Made { revision } = harness.seam.open(&repository, "train/a", "main") else {
        panic!("train/a was not opened");
    };
    let fix = harness.repository.dir.join("places/fix--a");
    harness.repository.git(&[
        "worktree",
        "add",
        "--quiet",
        "-b",
        "fix/a",
        &fix.to_string_lossy(),
        "train/a",
    ]);
    fs::write(fix.join("a.rs"), "fix/a\n").expect("the fix's work");
    git(&fix, &["add", "a.rs"]);
    git(&fix, &["commit", "--quiet", "-m", "fix/a"]);
    let entry = harness.sluice(&fix, &["submit", "train/a", "--no-wait", "--json"]);
    assert!(entry["id"].is_u64(), "the fix's submission: {entry}");
    // While sluice's host process passes train/a, sluice refuses a close
    // as a step holding the branch and says to ask again, which the test
    // does until it answers for the submission held open on it.
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        match harness.seam.close(&repository, "train/a", "main") {
            BranchClosed::Kept { reason } if reason.contains("a step holds train/a") => {
                assert!(Instant::now() < deadline, "a step held train/a: {reason}");
                std::thread::sleep(Duration::from_millis(100));
            }
            BranchClosed::Kept { reason } => {
                assert!(
                    reason.starts_with("sluice branch delete: ")
                        && reason.contains("queued on train/a"),
                    "the refusal is not sluice's words: {reason}"
                );
                break;
            }
            other => panic!("a close with a submission queued answered {other:?}"),
        }
    }
    assert_eq!(
        harness.branch_head(&repository, "train/a"),
        Some(revision),
        "the branch a close was refused"
    );
}

/// That the `sluice` program the counting seam runs, logging to `asked`,
/// ran no command for a submit: the submit is asked of sluice host on its
/// socket, with no caller's environment
/// (a-worktree-names-its-one-submitter).
fn no_sluice_command_for_the_submit(asked: &Path) {
    let asked = fs::read_to_string(asked).unwrap_or_default();
    assert!(
        !asked
            .lines()
            .any(|line| line == "--version" || line.starts_with("submit")),
        "a sluice command ran for the submit: {asked}"
    );
}

#[test]
fn a_submission_from_a_herdr_panes_hook_names_the_place_and_no_session() {
    // A submission from a process whose environment carries HERDR_* words,
    // as a hook's in a herdr pane does, names the place's worktree as its
    // submitter and no session, and answers before any verdict; the
    // submit is sluice host's, asked with no caller, so no sluice command
    // runs for it and no session reaches sluice
    // (a-worktree-names-its-one-submitter).
    let harness = Harness::new();
    let (place, head) = harness.place();
    let (counted, asked) = harness.counting();
    let seam = counted
        .with_env("HERDR_PANE_ID", Some("w1:p1"))
        .with_env("HERDR_SOCKET_PATH", Some("/nowhere/herdr.sock"))
        .with_env("HERDR_ENV", Some("1"))
        .with_env("TMUX", Some("/nowhere/tmux,1,0"))
        .with_env("TMUX_PANE", Some("%1"));
    let Submitted::Submitted { submission } =
        seam.submit(&place, &a_submission(), &from_worktree(&head), 0)
    else {
        panic!("the submit was refused");
    };
    assert_eq!(submission.state, SubmissionState::Waiting, "the answer");
    let record = harness.record("fix/one").expect("sluice's entry");
    assert_eq!(
        record["from"]["path"].as_str(),
        Some(place.location.as_str()),
        "the entry's submitter"
    );
    assert!(
        record["from"].get("session").is_none(),
        "the entry names a session: {record}"
    );
    assert_eq!(
        record["drive"].as_str(),
        Some("local"),
        "the entry's drive, the place's: {record}"
    );
    assert!(
        matches!(record["state"].as_str(), Some("queued" | "testing")),
        "the entry before any verdict: {record}"
    );
    no_sluice_command_for_the_submit(&asked);
}

#[test]
fn a_submission_from_a_rex_block_names_no_session() {
    // A submission from a process whose environment carries REX_SERVER,
    // REX_SESSION and REX_BLOCK, as a hook's in a Rex block does, names
    // the place's worktree as its submitter and no session, and answers
    // before any verdict
    // (the-merge-queue-seam-submits-and-reads-and-holds-no-wait); the
    // submit is sluice host's, asked with no caller, so no sluice command
    // runs for it (a-worktree-names-its-one-submitter).
    let harness = Harness::new();
    let (place, head) = harness.place();
    let (counted, asked) = harness.counting();
    let seam = counted
        .with_env("REX_SERVER", Some("unix:///nowhere/rex.sock"))
        .with_env(
            "REX_SESSION",
            Some("session:01a1d7f4-c985-7f17-ade1-a7707e974087"),
        )
        .with_env(
            "REX_BLOCK",
            Some("block:01a1d7f4-c986-716b-904e-a3b017e8d18f"),
        );
    let Submitted::Submitted { submission } =
        seam.submit(&place, &a_submission(), &from_worktree(&head), 0)
    else {
        panic!("the submit was refused");
    };
    assert_eq!(submission.state, SubmissionState::Waiting, "the answer");
    let record = harness.record("fix/one").expect("sluice's entry");
    assert_eq!(
        record["from"]["path"].as_str(),
        Some(place.location.as_str()),
        "the entry's submitter"
    );
    assert!(
        record["from"].get("session").is_none(),
        "the entry names a session: {record}"
    );
    assert_eq!(
        record["drive"].as_str(),
        Some("local"),
        "the entry's drive, the place's: {record}"
    );
    assert!(
        matches!(record["state"].as_str(), Some("queued" | "testing")),
        "the entry before any verdict: {record}"
    );
    no_sluice_command_for_the_submit(&asked);
}

#[test]
fn a_failed_entry_is_given_with_sluices_notice_until_it_is_confirmed() {
    // sluice hands an outcome over at every inbox until its reader
    // confirms it
    // (an-outcome-is-owed-to-the-entrys-work-until-its-reader-confirms).
    // flume confirms it by its key once it has acted on it
    // (flume-confirms-an-outcome-only-once-it-acted-on-it), and a second
    // confirm of the key is taken as the first.
    let harness = Harness::new();
    let (place, head) = harness.place();
    harness.will_fail("test x failed");
    harness
        .seam
        .submit(&place, &a_submission(), &from_worktree(&head), 0);
    harness.decide("fix/one");
    let record = harness.record("fix/one").expect("sluice's entry");
    let Inbox::Outcomes { outcomes, .. } = harness.seam.inbox(&place) else {
        panic!("the inbox could not be read");
    };
    let key = match outcomes.as_slice() {
        [Owed {
            submission,
            outcome: SubmissionOutcome::Failed { words },
            key: Some(key),
        }] => {
            assert!(
                words.starts_with("[sluice] ") && words.contains("test x failed"),
                "the words are not sluice's notice: {words}"
            );
            assert_eq!(*submission, record["id"].to_string(), "the entry");
            assert_eq!(*key, format!("{}:failed", record["id"]), "the key");
            key.clone()
        }
        other => panic!("the first collect gave {other:?}"),
    };
    let Inbox::Outcomes {
        outcomes: again, ..
    } = harness.seam.inbox(&place)
    else {
        panic!("the second inbox could not be read");
    };
    assert_eq!(again, outcomes, "the second collect, unconfirmed");
    assert_eq!(harness.seam.confirm(&place, &key), Confirmed::Confirmed);
    assert_eq!(
        harness.seam.inbox(&place),
        Inbox::Outcomes {
            outcomes: vec![],
            passed_over: vec![]
        },
        "the collect after the confirm"
    );
    assert_eq!(
        harness.seam.confirm(&place, &key),
        Confirmed::Confirmed,
        "a second confirm"
    );
}

#[test]
fn every_branch_asked_at_once_is_read_from_sluice_hosts_socket_with_no_sluice_command() {
    // flume-reads-sluices-records-on-sluice-hosts-socket: read-submission
    // asks the pinned sluice's host process on its socket, and runs no
    // sluice command; the documents' tests count its asks.
    let harness = Harness::new();
    let (one, head) = harness.place();
    let two = Harness::worktree(&harness.repository, "fix/two", "fix--two", "two.rs");
    let two_head = Revision::new(git(Path::new(&two.location), &["rev-parse", "HEAD"]));
    let submitted = |place: &PlaceRef, head: &Revision| match harness.seam.submit(
        place,
        &submission_of(place),
        &from_worktree(head),
        0,
    ) {
        Submitted::Submitted { submission } => submission.id,
        other => panic!("the submit gave {other:?}"),
    };
    let ids = [submitted(&one, &head), submitted(&two, &two_head)];
    let real = Command::new("sh")
        .args(["-c", "command -v sluice"])
        .output()
        .expect("sh runs");
    let real = String::from_utf8_lossy(&real.stdout).trim().to_string();
    let bin = harness.repository.scratch.path("counting");
    fs::create_dir_all(&bin).expect("the counting sluice's folder");
    let ran = harness.repository.scratch.path("sluice-ran");
    let counting = bin.join("sluice");
    fs::write(
        &counting,
        format!(
            "#!/bin/sh\necho \"$1\" >>'{}'\nexec '{real}' \"$@\"\n",
            ran.display()
        ),
    )
    .expect("the counting sluice");
    fs::set_permissions(&counting, fs::Permissions::from_mode(0o755)).expect("it runs");
    let path = std::env::join_paths(std::iter::once(bin).chain(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    )))
    .expect("a PATH");
    let seam = harness
        .seam
        .clone()
        .with_env("PATH", Some(&path.to_string_lossy()));
    let read = seam.read_submissions(&one.repository, &["fix/one", "fix/two", "fix/none"]);
    let found: Vec<Option<(String, String)>> = read
        .iter()
        .map(|across| match &across.read {
            SubmissionRead::Found { submission } => {
                Some((submission.id.clone(), submission.branch.clone()))
            }
            SubmissionRead::None => None,
            other => panic!("read-submission gave {other:?}"),
        })
        .collect();
    assert_eq!(
        found,
        vec![
            Some((ids[0].clone(), "fix/one".to_string())),
            Some((ids[1].clone(), "fix/two".to_string())),
            None
        ],
        "each branch's own submission"
    );
    assert_eq!(
        fs::read_to_string(&ran).unwrap_or_default(),
        "",
        "the read ran a sluice command"
    );
}

#[test]
fn a_queue_the_settles_never_step_is_decided_by_sluices_host_process() {
    // A queue the settles never step, which nothing drives: with sluice's
    // host process run as `sluice daemon` and no `sluice run` live, the place's entry, its
    // check held, is read open; once the hold goes, the profile's step,
    // read-submission and inbox, asked as a settle asks them, find it
    // landed by sluice's host process, each step answering that main's
    // queue moves on its own, and the profile running no sluice command,
    // read-submission and the inbox asking sluice host's socket
    // (flumes-one-process-is-its-resident-and-no-other-command-waits-on-the-merge-queue,
    // residents-ask-each-other-by-socket).
    let harness = Harness::new();
    let (place, head) = harness.place();
    let (seam, asked) = harness.counting();
    harness.hold();
    let Submitted::Submitted { .. } =
        seam.submit(&place, &a_submission(), &from_worktree(&head), 0)
    else {
        panic!("the submit was refused");
    };
    match seam.read_submission(&place.repository, &place.branch).read {
        SubmissionRead::Found { submission } => assert!(
            submission.state.open(),
            "the held entry read {submission:?}"
        ),
        other => panic!("read-submission of the held entry gave {other:?}"),
    }
    harness.release();
    let deadline = Instant::now() + Duration::from_secs(90);
    let decided = loop {
        assert_eq!(
            seam.step(&place.repository, &place.base),
            Stepped::MovesOnItsOwn,
            "a settle's step"
        );
        let read = seam.read_submission(&place.repository, &place.branch).read;
        assert!(
            matches!(seam.inbox(&place), Inbox::Outcomes { .. }),
            "the inbox could not be read"
        );
        match read {
            SubmissionRead::Found { submission } if !submission.state.open() => break submission,
            SubmissionRead::Found { .. } => {}
            other => panic!("read-submission gave {other:?}"),
        }
        assert!(
            Instant::now() < deadline,
            "the entry was never decided; {}",
            harness.host_process()
        );
        std::thread::sleep(Duration::from_millis(300));
    };
    assert!(
        matches!(decided.state, SubmissionState::Landed { .. }),
        "the entry came to {decided:?}"
    );
    // The submit is sluice host's, asked on its socket once its hello
    // named its release, and the inbox is asked there too, so the `sluice`
    // program ran no `--version`, no submit and no inbox
    // (flume-hands-no-work-to-a-merge-queue-too-old-to-merge-it-by-itself,
    // a-worktree-names-its-one-submitter, residents-ask-each-other-by-socket).
    assert_eq!(
        fs::read_to_string(&asked).unwrap_or_default(),
        "",
        "the sluice commands the profile ran"
    );
}

/// merge-queue-profile's "The landing's line in the pinned sluice": a
/// sluice of before 23 December 2026 writes the subject after
/// `chore(land): #<n> `, so the line is held to hold it, not to be it
/// (a-landing-writes-one-commit-per-entry-naming-its-work-and-its-verdict).
#[test]
fn a_landing_names_its_places_subject() {
    let subject = "feat: a place keeps its launch";
    let harness = Harness::new();
    let (place, head) = harness.place();
    let of = SubmissionOf {
        subject: Some(subject.into()),
        ..submission_of(&place)
    };
    harness.release();
    let Submitted::Submitted { .. } = harness.seam.submit(&place, &of, &from_worktree(&head), 0)
    else {
        panic!("the submit was refused");
    };
    let landed = read_until_decided(&harness.seam, &place.repository, "main", &place.branch);
    let SubmissionState::Landed { commit } = &landed.state else {
        panic!("the entry came to {landed:?}");
    };
    let line = harness
        .repository
        .git(&["log", "-1", "--format=%s", &commit.0]);
    assert!(line.contains(subject), "the landing's first line: {line}");
}

#[test]
fn a_conflicts_base_revision_and_words_are_sluices() {
    let harness = Harness::new();
    let (place, head) = harness.place();
    let base = harness.on_main("work.rs", "the base's own\n");
    harness
        .seam
        .submit(&place, &a_submission(), &from_worktree(&head), 0);
    harness.decide("fix/one");
    let record = harness.record("fix/one").expect("sluice's entry");
    let Inbox::Outcomes { outcomes, .. } = harness.seam.inbox(&place) else {
        panic!("the inbox could not be read");
    };
    match outcomes.as_slice() {
        [Owed {
            outcome:
                SubmissionOutcome::Conflict {
                    files,
                    base: tested,
                    words,
                    ..
                },
            ..
        }] => {
            let expected = record["tested"]["on"]
                .as_str()
                .map_or(base.clone(), Revision::new);
            assert_eq!(tested, &expected, "the base revision");
            assert_eq!(files, &vec!["work.rs".to_string()], "the files contested");
            assert!(
                words.starts_with("[sluice] ") && words.contains("work.rs"),
                "the words are not sluice's notice: {words}"
            );
        }
        other => panic!("a conflicting entry came to {other:?}"),
    }
}

#[test]
fn a_conflict_sluice_answers_at_the_submit_is_its_outcome_never_a_refusal() {
    // sluice answers the submit with the entry's record, in conflict with
    // the one queued ahead of it, exiting as a conflict does: submit
    // answers the outcome with its delivery's key, the inbox gives it
    // too until flume confirms it by that key, and nothing after
    // (an-outcome-is-owed-to-the-entrys-work-until-its-reader-confirms).
    let harness = Harness::new();
    let (place, head) = harness.place();
    let other = Harness::worktree(&harness.repository, "other", "other", "work.rs");
    harness.sluice(
        Path::new(&other.location),
        &["submit", "main", "--no-wait", "--json"],
    );
    let seam = harness.deciding(&place);
    let answer = seam.submit(&place, &a_submission(), &from_worktree(&head), 0);
    let record = harness.record("fix/one").expect("sluice's entry");
    assert_eq!(record["state"], "conflict", "{record}");
    let Submitted::Decided {
        submission,
        outcome: SubmissionOutcome::Conflict {
            files, base, words, ..
        },
        key: Some(key),
    } = answer
    else {
        panic!("a conflict at the submit was answered {answer:?}");
    };
    assert_eq!(key, format!("{}:conflict", record["id"]), "the key");
    assert_eq!(submission.id, record["id"].to_string(), "the entry");
    assert!(
        matches!(submission.state, SubmissionState::Conflict { .. }),
        "{submission:?}"
    );
    assert_eq!(files, vec!["work.rs".to_string()], "the files contested");
    let ahead = harness.record("other").expect("the entry ahead")["id"].to_string();
    assert!(
        words.starts_with("[sluice] ")
            && words.contains(&format!("conflicts on main with #{ahead} in work.rs")),
        "the words are not sluice's notice: {words}"
    );
    let expected = record["tested"]["on"].as_str().map_or_else(
        || Revision::new(harness.repository.git(&["rev-parse", "main"])),
        Revision::new,
    );
    assert_eq!(base, expected, "the base revision");
    let Inbox::Outcomes { outcomes, .. } = harness.seam.inbox(&place) else {
        panic!("the inbox could not be read");
    };
    assert_eq!(
        outcomes
            .iter()
            .map(|owed| (owed.submission.as_str(), owed.key.as_deref()))
            .collect::<Vec<_>>(),
        vec![(submission.id.as_str(), Some(key.as_str()))],
        "the inbox, before the outcome is confirmed"
    );
    assert_eq!(harness.seam.confirm(&place, &key), Confirmed::Confirmed);
    assert_eq!(
        harness.seam.inbox(&place),
        Inbox::Outcomes {
            outcomes: vec![],
            passed_over: vec![]
        },
        "the inbox, once the outcome is confirmed"
    );
}

#[test]
fn a_settle_beside_the_stand_ins_submit_collects_at_most_the_outcome_its_answer_gives() {
    // While the stand-in's first submit waits on sluice's host process,
    // which decides it, a settle beside it collects the place's inbox, as
    // the agent's Stop hook and a caller's settle do, stepping nothing.
    // The conflict reaches flume in the submit's answer with its own
    // words. sluice keeps it owed until flume confirms it once it has
    // acted on it (flume-confirms-an-outcome-only-once-it-acted-on-it),
    // so an inbox in between may hand it over too, as the same entry's
    // conflict under the same key; the core acts on it once whichever
    // gives it first. Once it is confirmed, the inbox gives nothing.
    let harness = Harness::new();
    let (place, head) = harness.place();
    harness.on_main("work.rs", "the base's own\n");
    let seam = harness.deciding(&place);
    let (answer, collected) = std::thread::scope(|scope| {
        let submit = scope.spawn(|| seam.submit(&place, &a_submission(), &from_worktree(&head), 0));
        let mut collected = vec![];
        while !submit.is_finished() {
            if let Inbox::Outcomes { outcomes, .. } = seam.inbox(&place) {
                collected.extend(outcomes);
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        (submit.join().expect("the submit"), collected)
    });
    let Submitted::Decided {
        submission,
        outcome: SubmissionOutcome::Conflict { files, words, .. },
        key: Some(key),
    } = answer
    else {
        panic!("the submit was answered {answer:?}");
    };
    assert!(
        collected.iter().all(|owed| owed.submission == submission.id
            && owed.key.as_deref() == Some(key.as_str())
            && matches!(
                &owed.outcome,
                SubmissionOutcome::Conflict { files: beside, .. } if beside == &files
            )),
        "the inbox beside the submit gave other than the answer's outcome: {collected:?}"
    );
    assert_eq!(files, vec!["work.rs".to_string()], "the files contested");
    assert!(
        words.starts_with("[sluice] ") && words.contains("conflicts on main in work.rs"),
        "the record's own words, sluice's notice: {words}"
    );
    assert_eq!(harness.seam.confirm(&place, &key), Confirmed::Confirmed);
    assert_eq!(
        harness.seam.inbox(&place),
        Inbox::Outcomes {
            outcomes: vec![],
            passed_over: vec![]
        },
        "the inbox, once the outcome is confirmed"
    );
}

#[test]
fn a_pull_request_with_no_entry_is_held_and_the_entry_taken_in_from_it_is_read_to_its_landing() {
    // On a base that takes pull requests, sluice answers the submit with
    // the request and no entry: submit answers it held, never refused.
    // Once an intake takes it in, read-submission finds the entry sluice
    // records from `pull/<n>`, the place's branch its `from.head`, and
    // reads it to its landing; the inbox gives nothing, the outcome
    // having gone to the request.
    let harness = Harness::new();
    let (place, head) = harness.place();
    let bin = harness.repository.scratch.path("stand-in");
    super::walk::stand_in_pull_requests(&bin, &user_scratch(&harness.repository));
    let path = std::env::join_paths(std::iter::once(bin.clone()).chain(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    )))
    .expect("a PATH");
    // The profile asks the stand-in for sluice host, which answers its
    // submit with the request and gives the entry as taken in from it.
    let state = bin.join(".sluice-request");
    let seam = harness.through(|socket, pinned| {
        super::walk::pull_request_host(socket, pinned, &state);
    });
    let request = super::walk::PULL_REQUEST.to_string();
    assert_eq!(
        seam.submit(&place, &a_submission(), &from_worktree(&head), 0),
        Submitted::Requested {
            request: request.clone()
        }
    );
    assert_eq!(
        seam.read_submission(&place.repository, &place.branch),
        SubmissionRead::None.into(),
        "before it is taken in"
    );
    let mut take_in = Command::new(bin.join("sluice"));
    for (name, _) in std::env::vars() {
        if name.starts_with("SLUICE_")
            || name.starts_with("HERDR_")
            || name.starts_with("REX_")
            || name.starts_with("TMUX")
        {
            take_in.env_remove(name);
        }
    }
    let took = take_in
        .arg("take-in")
        .current_dir(&harness.repository.dir)
        .env("PATH", &path)
        .env("HOME", &harness.home)
        .env("XDG_STATE_HOME", harness.home.join("state"))
        .env("XDG_CONFIG_HOME", harness.home.join("config"))
        .env(USER_SCRATCH, user_scratch(&harness.repository))
        .stdin(Stdio::null())
        .output()
        .expect("the stand-in takes the request in");
    assert!(took.status.success(), "{took:?}");
    let entry = harness.record("fix/one").expect("the entry taken in");
    let SubmissionRead::Found { submission } =
        seam.read_submission(&place.repository, &place.branch).read
    else {
        panic!("the entry taken in is not read");
    };
    assert_eq!(submission.id, entry["id"].to_string(), "the entry");
    assert_eq!(submission.request.as_deref(), Some(request.as_str()));
    assert_eq!(submission.target, "main");
    assert!(submission.state.open(), "{submission:?}");
    harness.decide("fix/one");
    let landed = harness.record("fix/one").expect("the entry decided");
    assert_eq!(landed["state"], "landed", "{landed}");
    assert_eq!(
        seam.read_submission(&place.repository, &place.branch).read,
        SubmissionRead::Found {
            submission: Submission {
                state: SubmissionState::Landed {
                    commit: Revision::new(landed["landed_as"].as_str().expect("its commit")),
                },
                ..submission
            }
        },
        "the landing"
    );
    assert_eq!(
        seam.inbox(&place),
        Inbox::Outcomes {
            outcomes: vec![],
            passed_over: vec![]
        },
        "the inbox, the outcome delivered to the request"
    );
}

#[test]
fn a_branch_whose_records_sluice_cannot_read_is_passed_over_and_the_landing_collected() {
    // sluice's store owes the place an outcome on a branch whose records
    // sluice cannot read. It answers the inbox with every other branch's
    // outcomes and that branch in its `unread`, exiting as a failure: the
    // inbox passes the branch over with sluice's words, and the place's
    // landing on main is collected until it is confirmed
    // (a-branch-that-cannot-be-read-is-refused-alone).
    let harness = Harness::with_policy(BOLTS);
    let (place, head) = harness.place();
    let other = harness.refuse_another_owing(&place);
    harness
        .seam
        .submit(&place, &a_submission(), &from_worktree(&head), 0);
    harness.decide("fix/one");
    let landed = harness.record("fix/one").expect("the entry decided");
    assert_eq!(landed["state"], "landed", "{landed}");
    let commit = Revision::new(landed["landed_as"].as_str().expect("its commit"));
    let Inbox::Outcomes {
        outcomes,
        passed_over,
    } = harness.seam.inbox(&place)
    else {
        panic!("the inbox past {other} could not be read");
    };
    assert_eq!(
        outcomes
            .iter()
            .map(|owed| owed.outcome.clone())
            .collect::<Vec<_>>(),
        vec![SubmissionOutcome::Landed {
            commit: commit.clone()
        }],
        "the landing collected past {other}"
    );
    let key = outcomes[0].key.clone().expect("the landing's key");
    assert_eq!(harness.seam.confirm(&place, &key), Confirmed::Confirmed);
    let branches: Vec<&str> = passed_over
        .iter()
        .map(|over| over.branch.as_str())
        .collect();
    assert_eq!(branches, vec![other.as_str()], "{passed_over:?}");
    assert!(
        passed_over[0].words.starts_with("sluice inbox: "),
        "{passed_over:?}"
    );
    let Inbox::Outcomes { outcomes, .. } = harness.seam.inbox(&place) else {
        panic!("the second inbox past {other} could not be read");
    };
    assert_eq!(outcomes, vec![], "the second collect");
    let across = harness
        .seam
        .read_submission(&place.repository, &place.branch);
    assert_eq!(
        across
            .passed_over
            .iter()
            .map(|over| over.branch.as_str())
            .collect::<Vec<_>>(),
        vec![other.as_str()],
        "{across:?}"
    );
    assert!(
        matches!(
            across.read,
            SubmissionRead::Found {
                submission: Submission {
                    state: SubmissionState::Landed { .. },
                    ..
                }
            }
        ),
        "{across:?}"
    );
}

/// fetcher-profile's "Each exit of the refresh" against the pinned
/// sluice host: the sluice fetcher's head of `main` for a launch is
/// `origin`'s `main`, which another clone pushed and the host's copy had
/// not fetched, as sluice host's refresh answers it, and the copy then
/// holds it (the-head-of-a-branch-is-asked-as-sluices-refresh-of-the-branch).
#[test]
fn the_sluice_fetchers_head_is_sluice_hosts_refresh() {
    let harness = Harness::new();
    let repository = harness.repository.name();
    let remote = harness.repository.bare_remote();
    harness
        .repository
        .git(&["remote", "add", "origin", &remote.to_string_lossy()]);
    harness.repository.fetch("origin", &[]);
    let elsewhere = harness.repository.scratch.path("pushed");
    git(
        &harness.repository.scratch.root,
        &[
            "clone",
            "--quiet",
            &remote.to_string_lossy(),
            &elsewhere.to_string_lossy(),
        ],
    );
    fs::write(elsewhere.join("pushed.rs"), "pushed\n").expect("the push's work");
    git(&elsewhere, &["add", "pushed.rs"]);
    git(
        &elsewhere,
        &["commit", "--quiet", "-m", "pushed from elsewhere"],
    );
    git(&elsewhere, &["push", "--quiet", "origin", "main"]);
    let pushed = Revision::new(git(&elsewhere, &["rev-parse", "HEAD"]));
    assert_ne!(
        harness
            .repository
            .git(&["rev-parse", "refs/remotes/origin/main"]),
        pushed.0,
        "the copy holds the push before the head"
    );
    assert_eq!(
        harness
            .fetcher()
            .head(&repository, "origin", "main", HeadFor::Launch),
        RemoteHead::At {
            revision: pushed.clone()
        },
        "origin's main as sluice host's refresh answers it"
    );
    assert_eq!(
        harness
            .repository
            .git(&["rev-parse", "refs/remotes/origin/main"]),
        pushed.0,
        "the copy as the refresh left it"
    );
    assert_eq!(
        harness
            .fetcher()
            .head(&repository, "origin", "trial", HeadFor::Launch),
        RemoteHead::Lacks,
        "a branch origin lacks"
    );
}

/// A refresh of a base whose remote is out of reach, asked with no
/// refresh of it in sluice host's floor before, is refused in sluice
/// host's words, naming the remote.
#[test]
fn a_refresh_that_fails_is_answered_with_its_words() {
    let harness = Harness::new();
    let (place, _) = harness.place();
    let remote = harness.repository.bare_remote();
    harness
        .repository
        .git(&["remote", "add", "origin", &remote.to_string_lossy()]);
    harness.repository.fetch("origin", &[]);
    let gone = harness.repository.scratch.path("gone.git");
    harness
        .repository
        .git(&["remote", "set-url", "origin", &gone.to_string_lossy()]);
    match harness
        .fetcher()
        .head(&place.repository, "origin", "main", HeadFor::Launch)
    {
        RemoteHead::Refused { reason } => assert!(
            reason.contains("refresh") && reason.contains("origin"),
            "the refusal names not the refresh: {reason}"
        ),
        other => panic!("a failed refresh gave {other:?}"),
    }
}

#[test]
fn what_the_policy_says_of_a_place() {
    let harness = Harness::new();
    let repository = harness.repository.name();
    let launched = harness.on_main(
        ".config/sluice.toml",
        "[tests]\nrunner = \"moon\"\ntoolchain = [\"devenv\", \"print-dev-env\"]\n\n[branches.main]\nremote = \"origin\"\n",
    );
    let equip = format!("sluice equip main --at {} --json", launched.0);
    let place = for_place(&repository, "main", Some(&launched)).expect("the policy");
    assert_eq!(place.equip.as_deref(), Some(equip.as_str()));
    assert_eq!(place.teardown, "sluice release");
    assert_eq!(place.base_remote.as_deref(), Some("origin"));
    let data =
        place_data(&repository, Some("sluice"), "main", Some(&launched)).expect("the place's data");
    let readiness: Vec<(&str, &str, bool)> = data
        .readiness
        .iter()
        .map(|step| {
            (
                step.name.as_str(),
                step.command.as_str(),
                step.reading.is_some(),
            )
        })
        .collect();
    assert_eq!(
        readiness,
        vec![(EQUIP, equip.as_str(), true)],
        "a readiness of more than sluice's equip, read"
    );
    let teardown: Vec<&str> = data
        .teardown
        .iter()
        .map(|step| step.command.as_str())
        .collect();
    assert_eq!(teardown, vec!["sluice release"]);
    let lets_go: Vec<&str> = data
        .lets_go
        .iter()
        .map(|step| step.command.as_str())
        .collect();
    assert_eq!(lets_go, vec!["sluice release --accept-failure"]);
    assert_eq!(data.base_remote.as_deref(), Some("origin"));

    // The pinned sluice equips the place as the step asks it, at the
    // revision named, and its answer is read as the readiness's steps.
    let equipping = harness.on_main(
        ".config/sluice.toml",
        "[tests]\nrunner = \"command\"\ncommand = \"sh check.sh\"\ntoolchain = [\"printf\", \"export READY=1\\\\n\"]\n\n[branches.main]\n",
    );
    let data = place_data(&repository, Some("sluice"), "main", Some(&equipping))
        .expect("the place's data");
    // The login environment gives the harness's state folder and user
    // scratch, as a walk's login shell's sluice does, so the step's sluice
    // reaches the harness's host process, its socket in the test's scratch
    // (a-check-finds-room-in-its-places-scratch-or-fails-naming-what-lacked-it).
    let path = std::env::var("PATH").unwrap_or_default();
    let profile = GitWorktree::with_login(
        data,
        Login::given(&[
            ("HOME", &harness.home.to_string_lossy()),
            ("PATH", &path),
            ("LANG", "C"),
            (
                "XDG_STATE_HOME",
                &harness.home.join("state").to_string_lossy(),
            ),
            (
                USER_SCRATCH,
                &user_scratch(&harness.repository).to_string_lossy(),
            ),
        ]),
        &calls(),
    );
    let readiness = profile.ready(&harness.place, &equipping);
    let steps: Vec<(&str, bool)> = readiness
        .steps
        .iter()
        .map(|step| (step.step.as_str(), step.passed))
        .collect();
    assert_eq!(steps, vec![("toolchain", true)], "{readiness:?}");
}

/// A `sluice` first on the walk's `PATH` that writes each command it is
/// asked, a line each after the process that asked it, then runs the
/// pinned sluice as the walk's own `sluice` does.
fn counting_sluice(walk: &Walk) -> PathBuf {
    let asked = walk.repository.scratch.path("sluice-asked");
    super::walk::sluice_script(
        &walk.repository.scratch.path("bin"),
        &user_scratch(&walk.repository),
        &format!(
            "echo \"$PPID $*\" >>'{}'\nexec \"$pinned\" \"$@\"\n",
            asked.display()
        ),
    );
    asked
}

/// The commands the counting sluice was asked, in order, each with the
/// process that asked it.
fn asked(at: &Path) -> Vec<(i32, String)> {
    fs::read_to_string(at)
        .unwrap_or_default()
        .lines()
        .filter_map(|line| {
            let (by, command) = line.split_once(' ')?;
            Some((by.parse().ok()?, command.to_string()))
        })
        .collect()
}

/// Waits until flume host, which the agent's Stop hook asked to settle
/// the place once its agent was quiet, has recorded the merge
/// queue's answer to its submit of main, with no bound on the time it
/// waits; so nothing but the test's own commands submits the place after
/// it (a-session-in-a-herdr-pane-is-herdrs-child-and-flume-owns-its-place).
fn until_the_quiet_settle_submitted(walk: &Walk, place: &str, log: &Path) {
    loop {
        let status = walk.status(place);
        let submission = &status["submission"];
        if submission["submits"] == 1 && submission["submitting"].is_null() {
            // flume host asks sluice host on its socket to submit, so the
            // `sluice` program runs no submit, and sluice holds the entry
            // (a-worktree-names-its-one-submitter).
            assert!(
                !asked(log)
                    .iter()
                    .any(|(_, command)| command.starts_with("submit")),
                "a sluice command submitted the place: {status}"
            );
            assert!(
                !walk.submissions().is_empty(),
                "sluice holds no submission of flume host's: {status}"
            );
            return;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
}

#[test]
fn s109_a_submitted_chore_with_no_agent_lands_by_a_watchs_settles_alone() {
    // A chore's agent commits and ends, and the settle its quiet asks of
    // flume host submits it; from then on the test runs nothing but a
    // caller's watch, `flume settle --every 1m`, and no `sluice run` or
    // `sluice daemon` is live. The chore's check is held until the
    // watch's first settle has read its submission open; sluice's host
    // process, which the submit started, then lands it, no settle running
    // a round of the queue, with no agent started after its code stage,
    // and the settle that reads the landing tidies it
    // (flumes-one-process-is-its-resident-and-no-other-command-waits-on-the-merge-queue).
    let walk = Walk::new("watch-chore");
    let log = counting_sluice(&walk);
    walk.hold();
    let place = walk.launch("chore", "one", &["--brief", "tidy the parser"]);
    walk.agent(
        &place,
        json!([
            { "write": { "path": "parser.rs", "text": "fn parse() {}\n" } },
            { "bash": "git add -A && git commit --quiet -m 'tidy the parser'" },
        ]),
    );
    until_the_quiet_settle_submitted(&walk, &place, &log);
    let submitted = walk.status(&place);
    assert_eq!(submitted["submission"]["submits"], 1, "{submitted}");
    let open = |when: &str| {
        let entry = walk.submissions();
        assert_eq!(entry.len(), 1, "{entry:?}");
        assert!(
            matches!(
                entry[0]["state"].as_str(),
                Some("queued" | "testing" | "landing")
            ),
            "the chore was decided {when}: {entry:?}"
        );
    };
    open("before the watch");
    let watched = asked(&log).len();
    let mut settles = 0;
    loop {
        walk.flume(&["settle", "--every", "1m"]);
        settles += 1;
        let status = walk.status(&place);
        if settles == 1 {
            assert!(!status.is_null(), "the chore was tidied while held");
            open("at the watch's first settle");
            walk.release();
        }
        if status.is_null() {
            break;
        }
        assert_eq!(stage(&status, "code")["starts"], 1, "{status}");
        assert!(status["agent"].is_null(), "an agent of the chore: {status}");
        assert_eq!(
            walk.host()["watch"],
            json!({"bound": {"seconds": 60}}),
            "the host's watch"
        );
        std::thread::sleep(Duration::from_millis(300));
    }

    // No settle, flume host's or the watch's, ran a round of sluice's
    // queue or waited on it, and the watch submitted nothing.
    let asked = asked(&log);
    let moving: Vec<&(i32, String)> = asked
        .iter()
        .filter(|(_, command)| {
            matches!(
                command.split_whitespace().next(),
                Some("step" | "run" | "daemon" | "wait")
            )
        })
        .collect();
    assert!(
        moving.is_empty(),
        "a sluice command that moves a queue: {moving:?}"
    );
    assert!(
        !asked[watched..]
            .iter()
            .any(|(_, command)| command.starts_with("submit")),
        "a submit under the watch: {asked:?}"
    );

    // sluice landed flume's one submission of the chore on the remote, and
    // the settle that read it tidied the place and its branch.
    let submissions = walk.submissions();
    assert_eq!(submissions.len(), 1, "{submissions:?}");
    assert_eq!(submissions[0]["state"], "landed", "{submissions:?}");
    assert_eq!(
        walk.on_remote("parser.rs").as_deref(),
        Some("fn parse() {}\n")
    );
    assert!(!Path::new(&place).exists(), "the place is left");
    assert!(!walk.has_branch("chore/one"), "the place's branch is left");
}

/// place-submitter's "A script's submit refused, flume host's taken":
/// with flume host and the pinned sluice host running, a fix launched in a
/// scratch repository is claimed by flume host at its launch; while its
/// agent works, a script run in its worktree, whose words no guard reads,
/// runs `sluice submit main --no-wait`, which sluice refuses, exiting 7
/// and saying that only flume host's socket submits `fix/one`, and queues
/// nothing; the fix's submission, which flume host makes once code
/// delivers, is queued and lands (a-worktree-names-its-one-submitter).
#[test]
fn a_place_is_submitted_only_by_flume_host() {
    let walk = Walk::new("only-flume-host");
    let place = walk.launch("fix", "one", &["--brief", "fix the parser"]);
    let (committed, tried) = (walk.signal("committed"), walk.signal("tried"));
    let agent = walk.start_agent(
        &place,
        json!([
            { "write": { "path": "parser.rs", "text": "fn parse() {}\n" } },
            { "bash": "git add -A && git commit --quiet -m 'fix the parser'" },
            { "bash": format!("touch '{}'", committed.display()) },
            { "wait_for": tried },
        ]),
    );
    while !committed.exists() {
        std::thread::sleep(Duration::from_millis(100));
    }
    let listed = walk
        .command("sluice", Path::new(&place))
        .args(["protect", "--list", "--json"])
        .output()
        .expect("sluice runs");
    let listed: Value = serde_json::from_slice(&listed.stdout).unwrap_or(Value::Null);
    assert_eq!(
        listed["submitter"]["branch"], "fix/one",
        "the claim flume host took at the launch: {listed}"
    );
    let script = walk.repository.scratch.path("submit.sh");
    fs::write(&script, "sluice submit main --no-wait\n").expect("the script");
    let ran = walk
        .command("sh", Path::new(&place))
        .arg(&script)
        .output()
        .expect("the script runs");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr)
    );
    assert_eq!(ran.status.code(), Some(7), "the script's exit: {said}");
    assert!(
        said.contains("only the submitter") && said.contains("fix/one"),
        "the script's refusal: {said}"
    );
    assert_eq!(
        walk.submissions(),
        Vec::<Value>::new(),
        "queued by the script"
    );
    fs::write(&tried, "").expect("the stand-in let go");
    let ran = finish(agent);
    assert_eq!(ran.code, 0, "the stand-in: {}", ran.out);
    walk.until(&place, "landed and tidied", Value::is_null);
    let submissions = walk.submissions();
    assert_eq!(submissions.len(), 1, "{submissions:?}");
    assert_eq!(submissions[0]["state"], "landed", "{submissions:?}");
    assert_eq!(
        submissions[0]["from"]["path"],
        place.as_str(),
        "{submissions:?}"
    );
    assert_eq!(
        walk.on_remote("parser.rs").as_deref(),
        Some("fn parse() {}\n")
    );
}

/// The pid of the host process the walk's state folder records, as the
/// pinned sluice writes it in `host/version`.
fn host_pid(walk: &Walk) -> Option<i32> {
    let version = fs::read_to_string(walk.home().join("state/sluice/host/version")).ok()?;
    let named: Value = serde_json::from_str(&version).ok()?;
    i32::try_from(named["pid"].as_u64()?).ok()
}

#[test]
fn s109_a_host_process_ended_with_work_in_play_lands_once_its_service_manager_starts_it_again() {
    // The chore's check is held, and sluice's host process is ended while
    // the check waits, its run outliving it. The hold then goes, and the
    // watch's first settle finds no sluice host on its socket: its inbox
    // could not be read, the place stays submitted, and flume runs no
    // sluice command and starts no host process
    // (residents-ask-each-other-by-socket;
    // the-service-manager-starts-each-resident). The walk then starts
    // sluice host again, as the host's service manager does; that host
    // process lands the chore, and a settle reads the landing and tidies
    // it, no settle running a round of the queue.
    let walk = Walk::new("watch-restart");
    let log = counting_sluice(&walk);
    walk.hold();
    let place = walk.launch("chore", "one", &["--brief", "tidy the parser"]);
    walk.agent(
        &place,
        json!([
            { "write": { "path": "parser.rs", "text": "fn parse() {}\n" } },
            { "bash": "git add -A && git commit --quiet -m 'tidy the parser'" },
        ]),
    );
    until_the_quiet_settle_submitted(&walk, &place, &log);
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let entry = walk.submissions();
        assert_eq!(entry.len(), 1, "{entry:?}");
        if entry[0]["state"] == "testing" {
            break;
        }
        assert!(
            Instant::now() < deadline && entry[0]["state"] == "queued",
            "the chore's held check never ran: {entry:?}"
        );
        std::thread::sleep(Duration::from_millis(200));
    }
    // Once its round has recorded the run started, as sluice's own test
    // of a host process killed under a run waits.
    std::thread::sleep(Duration::from_secs(1));
    let ended = host_pid(&walk).expect("the host process the state folder records");
    assert_eq!(
        walk.sluice_daemon_killed(),
        ended,
        "the host process is the walk's own"
    );
    walk.release();

    let watched = asked(&log).len();
    walk.flume(&["settle", "--every", "1m"]);
    let unread = walk.status(&place);
    assert!(
        unread["submission"]["submits"] == 1
            && unread
                .to_string()
                .contains("sluice host answers on no socket"),
        "the settle read sluice with no sluice host: {unread}"
    );
    assert_eq!(
        asked(&log)[watched..].to_vec(),
        Vec::<(i32, String)>::new(),
        "the settle with no sluice host ran a sluice command"
    );
    let started = walk.sluice_daemon_started_again();
    assert_ne!(started, ended, "the host process started again");
    loop {
        let status = walk.status(&place);
        if status.is_null() {
            break;
        }
        assert_eq!(stage(&status, "code")["starts"], 1, "{status}");
        std::thread::sleep(Duration::from_millis(300));
        walk.flume(&["settle", "--every", "1m"]);
    }

    let asked = asked(&log);
    assert!(
        !asked
            .iter()
            .any(|(_, command)| command.split_whitespace().next() == Some("step")),
        "a settle stepped the queue: {asked:?}"
    );
    // The watch asked sluice host for the inbox and each confirm on its
    // socket, and submitted nothing; the tidy's teardown is the place's.
    let asking: Vec<&(i32, String)> = asked[watched..]
        .iter()
        .filter(|(_, command)| {
            matches!(
                command.split_whitespace().next(),
                Some("inbox" | "confirm" | "submit")
            )
        })
        .collect();
    assert!(
        asking.is_empty(),
        "a sluice command under the watch: {asking:?}"
    );
    let submissions = walk.submissions();
    assert_eq!(submissions.len(), 1, "{submissions:?}");
    assert_eq!(submissions[0]["state"], "landed", "{submissions:?}");
    assert_eq!(
        walk.on_remote("parser.rs").as_deref(),
        Some("fn parse() {}\n")
    );
    assert!(!Path::new(&place).exists(), "the place is left");
    assert!(!walk.has_branch("chore/one"), "the place's branch is left");
}
