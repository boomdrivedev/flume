//! The place profile over plain git worktree: the place seam's scenarios
//! against it on scratch repositories; a branch kept while it holds a
//! change its base lacks, an untracked file and a failed teardown that
//! each keep their place, and a readiness that fails at its toolchain; a
//! repository that binds no merge queue, a make that runs no hook, every
//! place under flume's own data directory, for the bare repository beside
//! its worktrees as for a clone
//! (a-place-is-a-git-worktree-under-flumes-own-data-directory), a place
//! an earlier flume made inside a clone's main worktree or beside a bare
//! repository's worktrees read and removed where it stands, a place
//! readied at the revision its launch read through the resolver over a
//! stand-in for sluice, nothing of a readiness kept in the place's git
//! directory, nothing left at a removed place's location or in its empty
//! group folder whatever git could not delete or a process wrote there,
//! what a failed removal left taken at the next remove
//! (the-place-seam-makes-and-removes-a-worktree-all-or-nothing), and a
//! base place launched and tidied through the core with only its location
//! asked of the profile. No sluice runs here: the pinned one equips a
//! place in the tools layer.

use crate::common::engine::{base_at, PLACE_PROFILE};
use crate::common::*;
use flume::host::history::GitHistory;
use flume::profiles::merge_queue::sluice::{equipped, EQUIP};
use flume::profiles::place::git_worktree::{GitWorktree, Login, PlaceData, Step};
use flume::profiles::{place_data, BuiltIn};
use flume_conformance::engine::world::{
    kind, launch, launched, Offer, World, HOST_ID, OFFERED_DRIVE,
};
use flume_conformance::scenario::pass_all;
use flume_conformance::seams::place::{self, Pinned, PlaceHarness};
use flume_seams::*;
use std::collections::{BTreeMap, BTreeSet};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The login environment the profile's steps run with here: nothing of
/// the host user's, a home of the scratch's own.
fn login(scratch: &Scratch) -> Login {
    let path = std::env::var("PATH").unwrap_or_default();
    let home = scratch.path("home");
    std::fs::create_dir_all(&home).expect("a scratch home");
    Login::given(&[
        ("HOME", &home.to_string_lossy()),
        ("PATH", &path),
        ("LANG", "C"),
    ])
}

/// A stand-in for sluice, first on the `PATH` it gives: it records each
/// command it is asked in `asked`, a line each, and answers `answer`,
/// exiting `exit`. The `PATH`, and where it records.
pub(crate) fn stand_in_sluice(scratch: &Scratch, answer: &str, exit: u8) -> (String, PathBuf) {
    let bin = scratch.path("stand-in/bin");
    std::fs::create_dir_all(&bin).expect("the stand-in's directory");
    let asked = scratch.path("stand-in/asked");
    let answers = scratch.path("stand-in/answer");
    std::fs::write(&answers, format!("{answer}\n")).expect("the stand-in's answer");
    let program = bin.join("sluice");
    std::fs::write(
        &program,
        format!(
            "#!/bin/sh\necho \"$*\" >> '{}'\ncat '{}'\nexit {exit}\n",
            asked.display(),
            answers.display()
        ),
    )
    .expect("the stand-in for sluice");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
        .expect("the stand-in for sluice made executable");
    let path = format!(
        "{}:{}",
        bin.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    (path, asked)
}

/// What `sluice equip --json` answers with every step of `steps` run, each
/// with whether it passed.
pub(crate) fn equip_answer(steps: &[(&str, bool)]) -> String {
    let steps: Vec<serde_json::Value> = steps
        .iter()
        .map(|(step, passed)| {
            serde_json::json!({"step": step, "passed": passed, "words": format!("{step} said so")})
        })
        .collect();
    serde_json::json!({"branch": "main", "revision": "0000000", "steps": steps}).to_string()
}

/// flume's own data directory on the scratch's host.
fn own(scratch: &Scratch) -> PathBuf {
    scratch.path("data/flume")
}

/// The profile bound with `data`, its steps run in the scratch's login
/// environment, and flume's own data directory the scratch's.
fn profile(data: PlaceData, scratch: &Scratch) -> GitWorktree {
    GitWorktree::with_login(data, login(scratch), &calls()).with_own(&own(scratch))
}

/// The profile bound with data a scenario changes as it goes, as the
/// resolver binds it anew for each command.
struct Bound {
    data: Mutex<PlaceData>,
    path: String,
    home: String,
    own: PathBuf,
}

impl Bound {
    fn new(scratch: &Scratch) -> Bound {
        let home = scratch.path("home");
        std::fs::create_dir_all(&home).expect("a scratch home");
        Bound {
            data: Mutex::default(),
            path: std::env::var("PATH").unwrap_or_default(),
            home: home.to_string_lossy().into_owned(),
            own: own(scratch),
        }
    }

    fn profile(&self) -> GitWorktree {
        GitWorktree::with_login(
            self.data.lock().unwrap().clone(),
            Login::given(&[("HOME", &self.home), ("PATH", &self.path), ("LANG", "C")]),
            &calls(),
        )
        .with_own(&self.own)
    }
}

impl Place for Bound {
    fn stands(&self, location: &str) -> bool {
        self.profile().stands(location)
    }

    fn location(&self, repository: &str, place: &str) -> Result<String, String> {
        self.profile().location(repository, place)
    }

    fn make(
        &self,
        repository: &str,
        revision: &Revision,
        branch: &str,
        location: &str,
    ) -> MakeOutcome {
        self.profile().make(repository, revision, branch, location)
    }

    fn take_up(&self, repository: &str, branch: &str, head: &Revision, location: &str) -> TakenUp {
        self.profile().take_up(repository, branch, head, location)
    }

    fn set_aside(&self, repository: &str, branch: &str, to: &str) -> Result<Revision, String> {
        self.profile().set_aside(repository, branch, to)
    }

    fn ready(&self, place: &PlaceRef, revision: &Revision) -> Readiness {
        self.profile().ready(place, revision)
    }

    fn answer(
        &self,
        place: &PlaceRef,
        words: &[String],
        input: &str,
        env: &BTreeMap<String, String>,
    ) -> Answered {
        self.profile().answer(place, words, input, env)
    }

    fn read(&self, place: &PlaceRef) -> PlaceRead {
        self.profile().read(place)
    }

    fn remove(&self, place: &PlaceRef) -> Removed {
        self.profile().remove(place)
    }

    fn let_go(&self, place: &PlaceRef) -> Removed {
        self.profile().let_go(place)
    }

    fn remove_branch(
        &self,
        repository: &str,
        branch: &str,
        base: &str,
        ended_at: Option<&Revision>,
    ) -> BranchRemoved {
        self.profile()
            .remove_branch(repository, branch, base, ended_at)
    }

    fn unmerged_head(&self, repository: &str, branch: &str, base: &str) -> Option<Revision> {
        self.profile().unmerged_head(repository, branch, base)
    }

    fn make_checkouts(&self, location: &str, checkouts: &[Checkout]) -> MakeOutcome {
        self.profile().make_checkouts(location, checkouts)
    }

    fn move_checkout(&self, checkout: &PlaceRef, revision: &Revision) -> Moved {
        self.profile().move_checkout(checkout, revision)
    }

    fn remove_checkouts(&self, location: &str, checkouts: &[Checkout]) -> Removed {
        self.profile().remove_checkouts(location, checkouts)
    }
}

struct Harness {
    repository: Repository,
    /// A second repository, for a standing role's checkouts.
    second: Repository,
    seam: Bound,
}

impl Harness {
    fn new() -> Harness {
        let repository = Repository::new("place");
        let second = Repository::new("place-second");
        let seam = Bound::new(&repository.scratch);
        Harness {
            repository,
            second,
            seam,
        }
    }

    /// Where a teardown step's failure for a place is marked.
    fn failing(&self, location: &str, step: &str) -> String {
        let name = Path::new(location)
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        self.repository
            .scratch
            .path(&format!("failing/{step}/{name}"))
            .to_string_lossy()
            .into_owned()
    }
}

impl PlaceHarness for Harness {
    type Seam = Bound;

    fn seam(&self) -> &Bound {
        &self.seam
    }

    fn repository(&self) -> (String, String, Revision) {
        (
            self.repository.name(),
            "main".into(),
            Revision::new(self.repository.head()),
        )
    }

    fn branch(&self, repository: &str, branch: &str) -> Revision {
        let dir = Path::new(repository);
        let commit = git(
            dir,
            &["commit-tree", "HEAD^{tree}", "-p", "HEAD", "-m", "by hand"],
        );
        git(dir, &["branch", branch, &commit]);
        Revision::new(commit)
    }

    fn commit(&self, place: &PlaceRef) -> Revision {
        let dir = Path::new(&place.location);
        // Each commit adds to the file, so a second holds a change too.
        let mut work = std::fs::read_to_string(dir.join("work.rs")).unwrap_or_default();
        work.push_str("fn work() {}\n");
        std::fs::write(dir.join("work.rs"), work).expect("the work written");
        git(dir, &["add", "work.rs"]);
        git(dir, &["commit", "--quiet", "-m", "the work"]);
        Revision::new(git(dir, &["rev-parse", "HEAD"]))
    }

    fn head(&self, repository: &str, branch: &str) -> Option<Revision> {
        flume::git::Reader::at(repository)
            .commit(&format!("refs/heads/{branch}"))
            .ok()
            .map(Revision::new)
    }

    fn occupy(&self, location: &str) {
        std::fs::create_dir_all(location).expect("the location occupied");
        std::fs::write(Path::new(location).join("by-hand.txt"), "here\n").expect("a file");
    }

    fn readiness(&self, _repository: &str, steps: &[(&str, bool)]) {
        self.seam.data.lock().unwrap().readiness = steps
            .iter()
            .map(|(name, passed)| {
                Step::run(
                    name,
                    if *passed {
                        "echo ready"
                    } else {
                        "echo not ready; exit 1"
                    },
                )
            })
            .collect();
    }

    /// None here, where no sluice runs: whether to install is sluice's
    /// (a-place-is-made-ready-only-by-its-merge-queues-equipping), and the
    /// tools layer holds it under the pinned sluice.
    fn pinned(&self, _repository: &str) -> Option<Pinned> {
        None
    }

    fn untracked(&self, place: &PlaceRef, file: &str) {
        std::fs::write(Path::new(&place.location).join(file), "notes\n").expect("a file");
    }

    fn fail_teardown(&self, place: &PlaceRef, step: &str) {
        let marker = self.failing(&place.location, step);
        std::fs::create_dir_all(Path::new(&marker).parent().unwrap()).expect("the marks");
        std::fs::write(&marker, "").expect("the mark");
        let mut data = self.seam.data.lock().unwrap();
        if !data.teardown.iter().any(|held| held.name == step) {
            let marks = Path::new(&marker)
                .parent()
                .unwrap()
                .to_string_lossy()
                .into_owned();
            data.teardown.push(Step::run(
                step,
                &format!("test ! -e '{marks}'/\"$(basename \"$PWD\")\""),
            ));
        }
    }

    fn apply_to_base(&self, repository: &str, _base: &str, commit: &Revision) {
        let dir = Path::new(repository);
        git(
            dir,
            &[
                "commit",
                "--quiet",
                "--allow-empty",
                "-m",
                "the base moves on",
            ],
        );
        git(dir, &["cherry-pick", &commit.0]);
    }

    fn second_repository(&self) -> (String, String, Revision) {
        (
            self.second.name(),
            "main".into(),
            Revision::new(self.second.head()),
        )
    }

    /// The checkout's README changed, uncommitted, and its repository's
    /// `main` changing README by a commit of its own.
    fn in_the_way(&self, checkout: &PlaceRef) -> Revision {
        std::fs::write(Path::new(&checkout.location).join("README"), "mine\n")
            .expect("the change in the checkout");
        let dir = Path::new(&checkout.repository);
        std::fs::write(dir.join("README"), "the base's\n").expect("the base's change");
        git(
            dir,
            &["commit", "--quiet", "-am", "the base changes README"],
        );
        Revision::new(git(dir, &["rev-parse", "HEAD"]))
    }

    fn stands(&self, location: &str) -> bool {
        Path::new(location).symlink_metadata().is_ok()
    }
}

#[test]
fn the_place_profile_passes_the_place_scenarios() {
    pass_all("place", &place::scenarios(), Harness::new);
}

/// A place made by the profile on `fix/<name>` at the base's head, where
/// the profile says.
fn made(seam: &dyn Place, repository: &Repository, name: &str) -> PlaceRef {
    let place = PlaceRef {
        repository: repository.name(),
        location: seam
            .location(&repository.name(), &format!("fix--{name}"))
            .expect("the place's location"),
        branch: format!("fix/{name}"),
        base: "main".into(),
        drive: "local".into(),
    };
    let outcome = seam.make(
        &place.repository,
        &Revision::new(repository.head()),
        &place.branch,
        &place.location,
    );
    assert_eq!(outcome, MakeOutcome::Made, "make {name}");
    place
}

/// A commit in the place, of `file`.
fn work(place: &PlaceRef, file: &str) -> String {
    let dir = Path::new(&place.location);
    std::fs::write(dir.join(file), "work\n").expect("the work");
    git(dir, &["add", file]);
    git(dir, &["commit", "--quiet", "-m", file]);
    git(dir, &["rev-parse", "HEAD"])
}

/// What `git status --porcelain=v2 --branch --untracked-files=all -z`
/// gives in `location`, run by the test: its branch, its head, and the
/// uncommitted and untracked paths it names.
fn git_status(location: &str) -> (String, String, Vec<String>, Vec<String>) {
    let text = git(
        Path::new(location),
        &[
            "status",
            "--porcelain=v2",
            "--branch",
            "--untracked-files=all",
            "-z",
        ],
    );
    let (mut branch, mut head) = (String::new(), String::new());
    let (mut uncommitted, mut untracked) = (vec![], vec![]);
    let mut fields = text.split('\0');
    while let Some(field) = fields.next() {
        if let Some(oid) = field.strip_prefix("# branch.oid ") {
            head = oid.to_string();
        } else if let Some(name) = field.strip_prefix("# branch.head ") {
            branch = name.to_string();
        } else if let Some(path) = field.strip_prefix("? ") {
            untracked.push(path.to_string());
        } else if field.starts_with("1 ") {
            uncommitted.extend(field.splitn(9, ' ').nth(8).map(str::to_string));
        } else if field.starts_with("2 ") {
            uncommitted.extend(field.splitn(10, ' ').nth(9).map(str::to_string));
            fields.next();
        } else if field.starts_with("u ") {
            uncommitted.extend(field.splitn(11, ' ').nth(10).map(str::to_string));
        }
    }
    (branch, head, uncommitted, untracked)
}

/// place-profile's scenario: each place of a table, its branch, head,
/// uncommitted and untracked paths read as `git status` names them in
/// it, run by the test, never the ignored file, and its lock's words
/// (flumes-reads-start-no-git-process; wrong-input-is-one-table-of-cases-for-each-input).
#[test]
fn a_places_work_is_what_git_status_names() {
    let repository = Repository::new("status");
    repository.write("tracked.txt", "tracked\n");
    repository.write("gone.txt", "gone\n");
    repository.commit("the tracked files");
    let profile = profile(PlaceData::default(), &repository.scratch);
    type Shape = fn(&Path, &str);
    let cases: Vec<(&str, Shape, Option<&str>)> = vec![
        (
            "staged",
            |dir, _| {
                std::fs::write(dir.join("staged.txt"), "staged\n").unwrap();
                git(dir, &["add", "staged.txt"]);
            },
            None,
        ),
        (
            "changed",
            |dir, _| std::fs::write(dir.join("tracked.txt"), "changed\n").unwrap(),
            None,
        ),
        (
            "renamed",
            |dir, _| {
                git(dir, &["mv", "tracked.txt", "moved.txt"]);
            },
            None,
        ),
        (
            "deleted",
            |dir, _| std::fs::remove_file(dir.join("gone.txt")).unwrap(),
            None,
        ),
        (
            "conflict",
            |dir, name| {
                let other = format!("other/{name}");
                git(dir, &["branch", &other]);
                std::fs::write(dir.join("tracked.txt"), "ours\n").unwrap();
                git(dir, &["commit", "--quiet", "-am", "ours"]);
                git(dir, &["checkout", "--quiet", &other]);
                std::fs::write(dir.join("tracked.txt"), "theirs\n").unwrap();
                git(dir, &["commit", "--quiet", "-am", "theirs"]);
                git(dir, &["checkout", "--quiet", "-"]);
                let merged = std::process::Command::new("git")
                    .arg("-C")
                    .arg(dir)
                    .args(["merge", "--quiet", &other])
                    .output()
                    .expect("git runs");
                assert!(!merged.status.success(), "the merge conflicts");
            },
            None,
        ),
        (
            "untracked",
            |dir, _| {
                std::fs::create_dir_all(dir.join("new/folder")).unwrap();
                std::fs::write(dir.join("new/folder/notes.txt"), "mine\n").unwrap();
                std::fs::write(dir.join(".gitignore"), "*.flume-ignored\n").unwrap();
                std::fs::write(dir.join("build.flume-ignored"), "ignored\n").unwrap();
            },
            None,
        ),
        (
            "detached",
            |dir, _| {
                git(dir, &["checkout", "--quiet", "--detach", "HEAD"]);
            },
            None,
        ),
        (
            "locked-with-words",
            |dir, _| {
                git(
                    dir,
                    &["worktree", "lock", "--reason", "a long job runs here", "."],
                );
            },
            Some("a long job runs here"),
        ),
        (
            "locked",
            |dir, _| {
                git(dir, &["worktree", "lock", "."]);
            },
            Some("locked"),
        ),
    ];
    let mut wrong = vec![];
    for (name, shape, lock) in cases {
        let place = made(&profile, &repository, name);
        let dir = Path::new(&place.location);
        shape(dir, name);
        let (branch, head, uncommitted, untracked) = git_status(&place.location);
        let given = PlaceRead::Live {
            branch,
            head: Revision::new(head),
            holds: Holds {
                uncommitted,
                untracked,
                lock: lock.map(str::to_string),
            },
        };
        let read = profile.read(&place);
        if read != given {
            wrong.push(format!("{name}: the profile read {read:?}, git {given:?}"));
        }
        if let PlaceRead::Live { holds, .. } = &read {
            if holds
                .untracked
                .iter()
                .chain(&holds.uncommitted)
                .any(|path| path.ends_with(".flume-ignored"))
            {
                wrong.push(format!("{name}: the ignored file is read"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A teardown that hangs is ended at its bound with every process that it
/// began, so its place's settle goes on, and the place is kept.
#[test]
fn a_teardown_that_hangs_is_ended_at_its_bound() {
    let repository = Repository::new("hangs");
    let child = repository.scratch.path("child");
    let hangs = format!("sleep 300 & echo $! > '{}'; wait", child.display());
    let data = PlaceData {
        teardown: vec![Step::run("pre-remove", &hangs)],
        ..PlaceData::default()
    };
    let profile =
        profile(data, &repository.scratch).with_steps_bound(std::time::Duration::from_secs(1));
    let place = made(&profile, &repository, "hangs");
    match profile.remove(&place) {
        Removed::Refused { step, words } => {
            assert_eq!(step, "pre-remove");
            assert!(words.contains("flume ended it"), "{words}");
        }
        other => panic!("a place whose teardown hangs was {other:?}"),
    }
    let child = std::fs::read_to_string(&child).expect("the child's id");
    let stands = std::process::Command::new("kill")
        .args(["-0", child.trim()])
        .output()
        .expect("kill runs");
    assert!(!stands.status.success(), "the child {child} still runs");
    assert!(matches!(profile.read(&place), PlaceRead::Live { .. }));
}

/// A stand-in at `<folder>/<name>` that runs `lines` under `sh`: its path.
fn stand_in(folder: &Path, name: &str, lines: &str) -> String {
    let program = folder.join(name);
    std::fs::write(&program, format!("#!/bin/sh\n{lines}\n")).expect("the stand-in");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
        .expect("the stand-in made executable");
    program.to_string_lossy().into_owned()
}

/// place-profile's "What it printed" and "No text".
#[test]
fn a_command_of_the_repository_answers_in_its_place() {
    let repository = Repository::new("answers");
    let scratch = &repository.scratch;
    let profile = profile(PlaceData::default(), scratch);
    let place = made(&profile, &repository, "one");
    let core = BTreeMap::from([("RULES_DRIVE".to_string(), "acme".to_string())]);
    const INPUT: &str = r#"{"entry":"boom","rules":[]}"#;
    let answer = |profile: &GitWorktree, words: &[&str]| {
        let words: Vec<String> = words.iter().map(|word| word.to_string()).collect();
        profile.answer(&place, &words, INPUT, &core)
    };

    // Cargo gives each test this variable, and the login here lacks it.
    assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some());
    let long = "x".repeat(300_000);
    let file = scratch.path("long");
    std::fs::write(&file, &long).expect("the long text");
    let prints = stand_in(
        &scratch.root,
        "prints",
        &format!(
            "pwd -P\necho \"$1\"\necho \"$RULES_DRIVE\"\necho \"[$CARGO_MANIFEST_DIR]\"\ncat '{}'",
            file.display()
        ),
    );
    let folder = std::fs::canonicalize(&place.location).expect("the place's folder");
    let word = "two words and $HOME";
    assert_eq!(
        answer(&profile, &[&prints, word]),
        Answered::Printed {
            text: format!("{}\n{word}\nacme\n[]\n{long}", folder.display()),
        }
    );

    // It reads what it is given to the end, and one that reads none of a
    // long input has not failed.
    let reads = stand_in(&scratch.root, "reads", "cat");
    let read = Answered::Printed { text: INPUT.into() };
    assert_eq!(answer(&profile, &[&reads]), read);
    let deaf = stand_in(&scratch.root, "deaf", "echo done");
    assert_eq!(
        profile.answer(&place, &[deaf], &long, &core),
        Answered::Printed {
            text: "done\n".into()
        }
    );

    let why = |profile: &GitWorktree, words: &[&str]| match answer(profile, words) {
        Answered::Not { why } => why,
        Answered::Printed { text } => panic!("{words:?} answered {text:?}"),
    };
    let fails = "echo half a text\necho no claim has that name >&2\nexit 2";
    let failing = stand_in(&scratch.root, "fails", fails);
    let said = why(&profile, &[&failing]);
    assert!(said.contains("exited 2"), "{said}");
    assert!(said.contains("no claim has that name"), "{said}");
    // One named by its name alone is said by the file that the name finds.
    let folder = scratch.root.to_string_lossy().into_owned();
    let named = BTreeMap::from([("PATH".to_string(), format!("{folder}:/usr/bin:/bin"))]);
    match profile.answer(&place, &["fails".to_string()], INPUT, &named) {
        Answered::Not { why } => assert!(why.starts_with(&format!("{failing}: ")), "{why}"),
        Answered::Printed { text } => panic!("it answered {text:?}"),
    }
    let bytes = stand_in(&scratch.root, "bytes", r"printf 'a\377b'");
    let said = why(&profile, &[&bytes]);
    assert!(said.contains("UTF-8"), "{said}");
    let said = why(&profile, &["a-program-that-no-folder-holds"]);
    assert!(said.contains("could not run"), "{said}");
    assert!(
        said.contains("no folder of the login environment's PATH"),
        "{said}"
    );

    let child = scratch.path("child");
    let id = || std::fs::read_to_string(&child).expect("the child's id");
    let begins = format!("sleep 300 & echo $! > '{}'", child.display());
    let said = why(&profile, &[&stand_in(&scratch.root, "leaves", &begins)]);
    let _ = std::process::Command::new("kill").arg(id().trim()).output();
    assert!(said.contains("to its end"), "{said}");

    let hangs = format!("echo waits for the drive >&2\n{begins}\nwait");
    let hangs = stand_in(&scratch.root, "hangs", &hangs);
    let bounded = profile.with_answer_bound(std::time::Duration::from_secs(1));
    let said = why(&bounded, &[&hangs]);
    assert!(said.contains("flume ended it"), "{said}");
    assert!(said.contains("waits for the drive"), "{said}");
    let stands = std::process::Command::new("kill")
        .args(["-0", id().trim()])
        .output()
        .expect("kill runs");
    assert!(!stands.status.success(), "a process of it still runs");
}

/// What a setup left running, as a stop of flume host leaves it, ends before
/// the setup of its place is repeated, and what another place's setup left
/// runs on.
#[test]
fn a_repeated_setup_ends_what_the_last_one_of_its_place_left_running() {
    let repository = Repository::new("repeated");
    let sleep = std::process::Command::new("sh")
        .args(["-c", "command -v sleep"])
        .output()
        .expect("the sleep of the tests' path");
    let sleep = String::from_utf8_lossy(&sleep.stdout).trim().to_string();
    // The first setup of a place leaves a process that holds no pipe of it.
    let leaves = format!("[ -e child ] || {{ {sleep} 300 >/dev/null 2>&1 & echo $! > child; }}");
    let data = PlaceData {
        readiness: vec![Step::run("toolchain", &leaves)],
        ..PlaceData::default()
    };
    let profile = profile(data, &repository.scratch);
    let places = ["one", "two"].map(|name| made(&profile, &repository, name));
    let head = Revision::new(repository.head());
    let children = places.each_ref().map(|place| {
        let readiness = profile.ready(place, &head);
        assert!(readiness.failed().is_none(), "{readiness:?}");
        let child = std::fs::read_to_string(Path::new(&place.location).join("child"));
        child.expect("the child's id").trim().to_string()
    });
    let runs = |child: &String| {
        let kill = std::process::Command::new("kill")
            .args(["-0", child])
            .output();
        kill.expect("kill runs").status.success()
    };
    let before = children.each_ref().map(runs);
    let readiness = profile.ready(&places[0], &head);
    let after = children.each_ref().map(runs);
    for child in &children {
        let _ = std::process::Command::new("kill").arg(child).output();
    }
    assert!(readiness.failed().is_none(), "{readiness:?}");
    assert_eq!(before, [true, true], "what each first setup left");
    assert_eq!(after, [false, true], "what runs once one was repeated");
}

#[test]
fn s10_an_untracked_file_and_a_failed_teardown_keep_their_places() {
    let repository = Repository::new("s10");
    let marks = repository.scratch.path("failing");
    std::fs::create_dir_all(&marks).unwrap();
    std::fs::write(marks.join("fix--teardown"), "").unwrap();
    let profile = profile(
        PlaceData {
            teardown: vec![Step::run(
                "pre-remove",
                &format!(
                    "test ! -e '{}'/\"$(basename \"$PWD\")\" || {{ echo the stack is still up >&2; exit 1; }}",
                    marks.display()
                ),
            )],
            ..PlaceData::default()
        },
        &repository.scratch,
    );
    let holding = made(&profile, &repository, "holding");
    std::fs::write(Path::new(&holding.location).join("notes.txt"), "mine\n").unwrap();
    let teardown = made(&profile, &repository, "teardown");

    match profile.remove(&holding) {
        Removed::Refused { words, .. } => {
            assert!(
                words.contains("notes.txt"),
                "the file is not named: {words}"
            )
        }
        other => panic!("a place holding an untracked file was {other:?}"),
    }
    match profile.remove(&teardown) {
        Removed::Refused { step, words } => {
            assert_eq!(step, "pre-remove");
            assert!(words.contains("the stack is still up"), "{words}");
        }
        other => panic!("a place whose teardown failed was {other:?}"),
    }
    for place in [&holding, &teardown] {
        assert!(
            matches!(profile.read(place), PlaceRead::Live { .. }),
            "{} was not kept",
            place.location
        );
    }
    assert!(Path::new(&holding.location).join("notes.txt").is_file());
}

#[test]
fn a_branch_is_judged_against_the_base_where_it_lands() {
    let origin = Repository::new("landing");
    let remote = origin.bare_remote();
    let repository = Repository::clone_of(&remote, Scratch::new("landing-clone"));
    let local = profile(PlaceData::default(), &repository.scratch);
    let landing = profile(
        PlaceData {
            base_remote: Some("origin".into()),
            ..PlaceData::default()
        },
        &repository.scratch,
    );
    let place = made(&local, &repository, "landed");
    let commit = work(&place, "landed.rs");
    assert_eq!(local.remove(&place), Removed::Removed);
    repository.git(&["cherry-pick", &commit]);
    repository.git(&["push", "--quiet", "origin", "main"]);
    repository.git(&["reset", "--quiet", "--hard", "HEAD~1"]);
    repository.fetch("origin", &[]);

    assert!(matches!(
        local.remove_branch(&repository.name(), "fix/landed", "main", None),
        BranchRemoved::Kept { .. }
    ));
    assert_eq!(
        landing.remove_branch(&repository.name(), "fix/landed", "main", None),
        BranchRemoved::Removed
    );
}

/// place-profile's "A branch reads kept where its removal keeps it": the
/// base is judged where it lands, and a base that cannot be read keeps the
/// branch in both.
#[test]
fn a_branch_reads_kept_where_its_removal_keeps_it() {
    let origin = Repository::new("reading");
    let remote = origin.bare_remote();
    let repository = Repository::clone_of(&remote, Scratch::new("reading-clone"));
    let local = profile(PlaceData::default(), &repository.scratch);
    let landing = profile(
        PlaceData {
            base_remote: Some("origin".into()),
            ..PlaceData::default()
        },
        &repository.scratch,
    );
    let name = repository.name();
    let place = made(&local, &repository, "read");
    let commit = work(&place, "read.rs");
    assert_eq!(local.remove(&place), Removed::Removed);
    let head = Some(Revision::new(commit.clone()));
    for read in [&local, &landing] {
        assert_eq!(read.unmerged_head(&name, "fix/read", "main"), head);
        assert_eq!(read.unmerged_head(&name, "fix/read", "no-such-base"), head);
        assert_eq!(read.unmerged_head(&name, "fix/no-such", "main"), None);
    }
    assert_eq!(
        repository.git(&["rev-parse", "fix/read"]),
        commit,
        "a reading moved the branch"
    );

    // The change lands at the remote alone.
    repository.git(&["cherry-pick", &commit]);
    repository.git(&["push", "--quiet", "origin", "main"]);
    repository.git(&["reset", "--quiet", "--hard", "HEAD~1"]);
    repository.fetch("origin", &[]);
    assert_eq!(local.unmerged_head(&name, "fix/read", "main"), head);
    assert!(matches!(
        local.remove_branch(&name, "fix/read", "main", None),
        BranchRemoved::Kept { .. }
    ));
    assert_eq!(landing.unmerged_head(&name, "fix/read", "main"), None);
    assert_eq!(
        landing.remove_branch(&name, "fix/read", "main", None),
        BranchRemoved::Removed
    );
}

/// A change that stands only in a merge, as the solving of a conflict does,
/// keeps its branch where each other commit of it landed; a merge that changes
/// nothing itself keeps none.
#[test]
fn a_change_that_a_merge_alone_holds_keeps_the_branch() {
    let repository = Repository::new("merges");
    let profile = profile(PlaceData::default(), &repository.scratch);
    let (plain, solved) = (
        made(&profile, &repository, "plain"),
        made(&profile, &repository, "solved"),
    );
    let commits = [work(&plain, "plain.rs"), work(&solved, "solved.rs")];
    repository.write("of-main", "main went on\n");
    repository.commit("main goes on");
    for (place, solves) in [(&plain, false), (&solved, true)] {
        let dir = Path::new(&place.location);
        git(dir, &["merge", "--quiet", "--no-commit", "--no-ff", "main"]);
        if solves {
            std::fs::write(dir.join("of-main"), "solved\n").expect("the solving");
            git(dir, &["add", "of-main"]);
        }
        git(dir, &["commit", "--quiet", "-m", "main taken in"]);
    }
    let merge = git(Path::new(&solved.location), &["rev-parse", "HEAD"]);
    for commit in &commits {
        repository.git(&["cherry-pick", commit]);
    }
    let removed = |place: &PlaceRef| {
        assert_eq!(profile.remove(place), Removed::Removed);
        profile.remove_branch(&place.repository, &place.branch, &place.base, None)
    };
    assert_eq!(removed(&plain), BranchRemoved::Removed);
    assert_eq!(
        removed(&solved),
        BranchRemoved::Kept {
            commits: vec![Revision::new(merge)]
        }
    );
}

/// place-profile's "The branch made again from the commit": the branch of
/// ended work, holding a commit its base lacks, goes at that commit, and
/// `git branch` makes it again from it
/// (a-branch-goes-only-when-its-base-holds-each-change-of-it).
#[test]
fn a_branch_of_ended_work_is_made_again_from_its_commit() {
    let repository = Repository::new("ended");
    let profile = profile(PlaceData::default(), &repository.scratch);
    let place = made(&profile, &repository, "ended");
    let at = work(&place, "ended.rs");
    assert_eq!(profile.remove(&place), Removed::Removed);
    let branches = || repository.git(&["branch", "--list", &place.branch]);
    assert_eq!(
        profile.remove_branch(
            &place.repository,
            &place.branch,
            &place.base,
            Some(&Revision::new(at.clone())),
        ),
        BranchRemoved::Removed
    );
    assert_eq!(branches(), "", "the branch stands");

    repository.git(&["branch", &place.branch, &at]);
    assert_eq!(repository.git(&["rev-parse", &place.branch]), at);
    assert_eq!(
        repository.git(&["ls-tree", "--name-only", &place.branch, "ended.rs"]),
        "ended.rs"
    );
}

/// place-profile's "A branch checked out elsewhere": git refuses to delete
/// a branch that another worktree has checked out, so it stays though its
/// head is the commit its work ended at
/// (a-branch-goes-only-when-its-base-holds-each-change-of-it).
#[test]
fn a_branch_of_ended_work_checked_out_elsewhere_is_kept() {
    let repository = Repository::new("ended-elsewhere");
    let profile = profile(PlaceData::default(), &repository.scratch);
    let place = made(&profile, &repository, "ended");
    let at = work(&place, "ended.rs");
    assert_eq!(profile.remove(&place), Removed::Removed);
    let elsewhere = repository.scratch.path("elsewhere");
    repository.git(&[
        "worktree",
        "add",
        "--quiet",
        &elsewhere.to_string_lossy(),
        &place.branch,
    ]);
    let refused = profile.remove_branch(
        &place.repository,
        &place.branch,
        &place.base,
        Some(&Revision::new(at.clone())),
    );
    let BranchRemoved::Refused { reason } = refused else {
        panic!("answered {refused:?}");
    };
    assert!(
        reason.contains(&place.branch) && reason.contains("elsewhere"),
        "not git's words: {reason}"
    );
    assert_eq!(repository.git(&["rev-parse", &place.branch]), at);
}

/// place-profile's "A branch kept by remove-branch taken up at its head":
/// a place's branch, kept holding a commit its base lacks, taken up by a
/// plain `git worktree add` at its head, the file the commit holds in the
/// worktree, nothing uncommitted and no hook run; and a take-up at the
/// head's parent refused naming the head, the branch still there and
/// nothing at its location (78, 83;
/// one-live-place-for-each-repository-kind-and-name).
#[test]
fn a_kept_branch_is_taken_up_at_its_head() {
    let repository = Repository::new("kept");
    let profile = profile(PlaceData::default(), &repository.scratch);
    let place = made(&profile, &repository, "kept");
    let head = Revision::new(work(&place, "kept.rs"));
    assert_eq!(profile.remove(&place), Removed::Removed);
    assert!(matches!(
        profile.remove_branch(&place.repository, &place.branch, &place.base, None),
        BranchRemoved::Kept { .. }
    ));
    let ran = repository.scratch.path("hook-ran");
    hooked(&repository.dir.join(".git"), &ran);

    assert_eq!(
        profile.take_up(&place.repository, &place.branch, &head, &place.location),
        TakenUp::Made
    );
    let (branch, at, uncommitted, untracked) = git_status(&place.location);
    assert_eq!(
        (branch.as_str(), at.as_str()),
        ("fix/kept", head.0.as_str())
    );
    assert!(
        uncommitted.is_empty() && untracked.is_empty(),
        "the taken-up worktree holds {uncommitted:?} {untracked:?}"
    );
    assert!(
        Path::new(&place.location).join("kept.rs").is_file(),
        "the kept commit's file is not in the worktree"
    );
    assert!(!ran.exists(), "a hook ran at take-up");

    let parent = Revision::new(git(Path::new(&place.location), &["rev-parse", "HEAD~1"]));
    let elsewhere = profile
        .location(&place.repository, "fix--elsewhere")
        .expect("a second location");
    assert_eq!(
        profile.take_up(&place.repository, &place.branch, &parent, &elsewhere),
        TakenUp::NotAt {
            head: Some(head.clone())
        }
    );
    assert_eq!(
        git(&repository.dir, &["rev-parse", "refs/heads/fix/kept"]),
        head.0,
        "the branch's head after a refused take-up"
    );
    assert!(
        Path::new(&elsewhere).symlink_metadata().is_err(),
        "something stands at a refused take-up's location"
    );
}

/// The names of the variables a step's `env` wrote, one per line.
fn names(env: &str) -> BTreeSet<String> {
    env.lines()
        .filter_map(|line| line.split_once('=').map(|(name, _)| name.to_string()))
        .filter(|name| {
            !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
        .collect()
}

#[test]
fn s16_readiness_that_fails_at_its_toolchain() {
    let repository = Repository::new("s16");
    let seen = repository.scratch.path("seen-env");
    let after = repository.scratch.path("after-ran");
    let answer = serde_json::json!({"steps": [
        {"step": "toolchain", "passed": false, "words": "the toolchain cannot be built"},
    ]});
    let profile = profile(
        PlaceData {
            readiness: vec![
                Step::read(
                    EQUIP,
                    &format!(
                        "env > '{}'; printf '%s\\n' '{answer}'; exit 1",
                        seen.display()
                    ),
                    equipped,
                ),
                Step::run("after", &format!("touch '{}'", after.display())),
            ],
            ..PlaceData::default()
        },
        &repository.scratch,
    );
    let place = made(&profile, &repository, "unready");
    let readiness = profile.ready(&place, &Revision::new(repository.head()));

    assert_eq!(
        steps(&readiness),
        vec![("toolchain", false)],
        "{readiness:?}"
    );
    let failed = readiness.failed().expect("a failed step");
    assert_eq!(failed.words, "the toolchain cannot be built");
    assert!(!after.exists(), "a step after the failed one ran");

    let env = std::fs::read_to_string(&seen).expect("the step's environment");
    let shells = ["PWD", "SHLVL", "OLDPWD", "_", "BASH_EXECUTION_STRING"];
    // The mark of the place's setup is flume's own.
    let given = ["HOME", "PATH", "LANG", flume::host::mark::SETUP];
    let mark = format!("{}={}", flume::host::mark::SETUP, place.location);
    assert!(env.lines().any(|line| line == mark), "no mark: {env}");
    for name in names(&env) {
        assert!(
            given.contains(&name.as_str()) || shells.contains(&name.as_str()),
            "{name} of the caller's environment reached the step"
        );
    }
    assert!(
        std::env::var_os("GIT_CONFIG_GLOBAL").is_some() && !env.contains("GIT_CONFIG_GLOBAL"),
        "the caller's git environment reached the step"
    );
}

/// The steps a readiness ran, each with whether it passed.
fn steps(readiness: &Readiness) -> Vec<(&str, bool)> {
    readiness
        .steps
        .iter()
        .map(|step| (step.step.as_str(), step.passed))
        .collect()
}

/// The resolver, a place's steps run in a scratch home with `path` for
/// their `PATH`.
fn resolver(scratch: &Scratch, path: &str) -> BuiltIn {
    let home = scratch.path("home");
    std::fs::create_dir_all(&home).expect("a scratch home");
    BuiltIn::with_login(
        calls(),
        &[
            ("HOME", &home.to_string_lossy()),
            ("PATH", path),
            ("LANG", "C"),
        ],
    )
}

/// A binding naming `merge_queue`, the place left to git worktree.
fn binding(merge_queue: Option<&str>) -> Binding {
    Binding {
        merge_queue: merge_queue.map(str::to_string),
        ..Binding::default()
    }
}

#[test]
fn a_place_is_readied_at_the_revision_its_launch_read() {
    let repository = Repository::new("relaunched");
    repository.write(
        ".config/sluice.toml",
        "[tests]\nrunner = \"command\"\ncommand = \"true\"\n\n[branches.main]\n",
    );
    let launched = Revision::new(repository.commit("the gate"));
    let (path, asked) = stand_in_sluice(
        &repository.scratch,
        &equip_answer(&[("toolchain", true)]),
        0,
    );
    let bound = resolver(&repository.scratch, &path)
        .place(&repository.name(), &binding(Some("sluice")))
        .expect("the place bound with sluice's data");
    let place = made(bound.as_ref(), &repository, "relaunched");
    let at_launch = bound.ready(&place, &launched);
    repository.write("moved.txt", "main moves on\n");
    let moved = repository.commit("main moves on");
    let at_retry = bound.ready(&place, &launched);

    for readiness in [&at_launch, &at_retry] {
        assert_eq!(steps(readiness), vec![("toolchain", true)], "{readiness:?}");
        assert_eq!(readiness.steps[0].words, "toolchain said so");
    }
    let asked = std::fs::read_to_string(&asked).expect("what sluice was asked");
    let equip = format!("equip main --at {} --json", launched.0);
    assert_eq!(asked.lines().collect::<Vec<_>>(), vec![equip.as_str(); 2]);
    assert!(!asked.contains(&moved), "readied at main as it moved on");
}

#[test]
fn nothing_is_kept_in_the_places_git_directory() {
    let repository = Repository::new("unkept");
    let launched = Revision::new(repository.head());
    let (path, asked) = stand_in_sluice(
        &repository.scratch,
        &equip_answer(&[("toolchain", true), ("moon setup", true)]),
        0,
    );
    let data = place_data(&repository.name(), Some("sluice"), "main", Some(&launched))
        .expect("the place's data");
    let profile = GitWorktree::with_login(
        data,
        Login::given(&[
            ("HOME", &repository.scratch.path("home").to_string_lossy()),
            ("PATH", &path),
            ("LANG", "C"),
        ]),
        &calls(),
    )
    .with_own(&own(&repository.scratch));
    let place = made(&profile, &repository, "unkept");
    let readiness = profile.ready(&place, &launched);
    assert_eq!(
        steps(&readiness),
        vec![("toolchain", true), ("moon setup", true)],
        "{readiness:?}"
    );

    let git_dir = git(
        Path::new(&place.location),
        &["rev-parse", "--absolute-git-dir"],
    );
    assert!(
        !Path::new(&git_dir).join("flume").exists(),
        "the readiness kept {}/flume",
        git_dir
    );
    assert!(
        matches!(profile.read(&place), PlaceRead::Live { ref holds, .. } if !holds.any()),
        "the readiness left something in the place"
    );
    assert_eq!(profile.remove(&place), Removed::Removed);
    let asked = std::fs::read_to_string(&asked).expect("what sluice was asked");
    assert_eq!(
        asked.lines().collect::<Vec<_>>(),
        vec![
            format!("equip main --at {} --json", launched.0),
            "release".to_string()
        ]
    );
}

/// place-profile's "A place let go of": the merge queue is asked to let go of
/// what it holds, and the repository's teardown is not run.
#[test]
fn a_place_let_go_of_runs_no_teardown() {
    let repository = Repository::new("let-go");
    let (path, asked) = stand_in_sluice(&repository.scratch, "", 0);
    let bound = resolver(&repository.scratch, &path)
        .place(&repository.name(), &binding(Some("sluice")))
        .expect("the place bound with sluice's data");
    let place = made(bound.as_ref(), &repository, "let-go");
    let held = Path::new(&place.location).join("notes.txt");
    std::fs::write(&held, "notes\n").expect("a file");
    assert!(
        matches!(bound.let_go(&place), Removed::Refused { .. }),
        "a place that holds work was let go of"
    );
    std::fs::remove_file(&held).expect("the file removed");
    assert_eq!(bound.let_go(&place), Removed::Removed);
    assert_eq!(bound.read(&place), PlaceRead::Gone);
    let asked = std::fs::read_to_string(&asked).expect("what sluice was asked");
    assert_eq!(
        asked.lines().collect::<Vec<_>>(),
        vec!["release --accept-failure"]
    );
}

#[test]
fn with_no_merge_queue_bound_nothing_runs() {
    let repository = Repository::new("unbound");
    let launched = Revision::new(repository.head());
    let data = place_data(&repository.name(), None, "main", Some(&launched)).expect("no data");
    let profile = profile(data, &repository.scratch);
    let place = made(&profile, &repository, "bare");
    let readiness = profile.ready(&place, &launched);
    assert!(readiness.steps.is_empty(), "{readiness:?}");
    let git_dir = git(
        Path::new(&place.location),
        &["rev-parse", "--absolute-git-dir"],
    );
    assert!(!Path::new(&git_dir).join("flume").exists());
    assert_eq!(profile.remove(&place), Removed::Removed);
    assert_eq!(profile.read(&place), PlaceRead::Gone);
    assert_eq!(profile.remove(&place), Removed::Removed, "a second remove");
}

#[test]
fn make_runs_no_hook() {
    let repository = Repository::new("hooks");
    let ran = repository.scratch.path("hook-ran");
    let hook = repository.dir.join(".git/hooks/post-checkout");
    std::fs::write(&hook, format!("#!/bin/sh\ntouch '{}'\n", ran.display())).unwrap();
    std::process::Command::new("chmod")
        .args(["+x", &hook.to_string_lossy()])
        .status()
        .expect("chmod");
    let profile = profile(PlaceData::default(), &repository.scratch);
    made(&profile, &repository, "hooked");
    assert!(!ran.exists(), "a hook ran at make");
}

/// The directory `project` holding a bare clone of `origin`,
/// `project.git`, beside its worktree `main`.
fn bare_layout(origin: &Repository, scratch: &Scratch) -> PathBuf {
    let project = scratch.path("project");
    std::fs::create_dir_all(&project).unwrap();
    let bare = project.join("project.git");
    git(
        &scratch.root,
        &[
            "clone",
            "--quiet",
            "--bare",
            &origin.name(),
            &bare.to_string_lossy(),
        ],
    );
    git(
        &bare,
        &[
            "worktree",
            "add",
            "--quiet",
            &project.join("main").to_string_lossy(),
            "main",
        ],
    );
    project
}

#[test]
fn a_bare_repositorys_places_go_under_flumes_own_data_directory() {
    // The directory holds the bare repository beside its worktrees, and
    // its places go under flume's own data directory by the repository's
    // id, as a clone's do, none in the directory itself
    // (a-place-is-a-git-worktree-under-flumes-own-data-directory).
    let origin = Repository::new("layout");
    let scratch = Scratch::new("layout-bare");
    let project = bare_layout(&origin, &scratch);
    let name = project.to_string_lossy().into_owned();
    let profile = profile(PlaceData::default(), &scratch);
    let common = project.join("project.git").canonicalize().unwrap();
    let id = flume_core::repository_id(&common.to_string_lossy());
    let location = profile
        .location(&name, "fix--beside")
        .expect("the place's location");
    assert_eq!(
        Path::new(&location),
        own(&scratch).join("places").join(&id).join("fix--beside")
    );
    assert!(!Path::new(&location).starts_with(&project));
    assert_eq!(
        profile.location(&project.join("main").to_string_lossy(), "fix--beside"),
        Ok(location.clone()),
        "the repository named from its main worktree"
    );
    let place = PlaceRef {
        repository: name.clone(),
        location,
        branch: "fix/beside".into(),
        base: "main".into(),
        drive: "local".into(),
    };
    let head = Revision::new(origin.head());
    assert_eq!(
        profile.make(&name, &head, &place.branch, &place.location),
        MakeOutcome::Made
    );
    assert!(
        !project.join("places").exists(),
        "a place was made in the repository's directory"
    );
    assert_eq!(
        git(
            &project.join("main"),
            &["status", "--porcelain", "--untracked-files=all"]
        ),
        "",
        "the main worktree shows the place"
    );
    match profile.read(&place) {
        PlaceRead::Live {
            branch,
            head: read,
            holds,
        } => {
            assert_eq!(branch, "fix/beside");
            assert_eq!(read, head);
            assert!(!holds.any(), "{holds:?}");
        }
        other => panic!("read {other:?}"),
    }
    let main = PlaceRef {
        location: format!("{name}/main"),
        ..place.clone()
    };
    assert!(matches!(profile.read(&main), PlaceRead::Live { .. }));
    assert_eq!(profile.remove(&place), Removed::Removed);
    assert_eq!(profile.read(&place), PlaceRead::Gone);
    assert_eq!(
        profile.remove_branch(&name, "fix/beside", "main", None),
        BranchRemoved::Removed
    );
}

#[test]
fn a_working_trees_places_go_under_flumes_own_data_directory() {
    // A clone's directory is its main worktree, so its places go under
    // flume's own data directory by the repository's id, and the clone's
    // own status shows none of them
    // (a-place-is-a-git-worktree-under-flumes-own-data-directory).
    let repository = Repository::new("layout-clone");
    let profile = profile(PlaceData::default(), &repository.scratch);
    let common = repository.dir.join(".git");
    let id = flume_core::repository_id(&common.to_string_lossy());
    let place = made(&profile, &repository, "clone");
    assert_eq!(
        Path::new(&place.location),
        own(&repository.scratch)
            .join("places")
            .join(&id)
            .join("fix--clone")
    );
    assert!(!Path::new(&place.location).starts_with(&repository.dir));
    let inside = repository.dir.join("inside");
    std::fs::create_dir_all(&inside).unwrap();
    assert_eq!(
        profile.location(&inside.to_string_lossy(), "fix--clone"),
        Ok(place.location.clone()),
        "the repository named from a directory inside its worktree"
    );
    assert!(matches!(profile.read(&place), PlaceRead::Live { .. }));
    assert_eq!(
        repository.git(&["status", "--porcelain", "--untracked-files=all"]),
        "",
        "the main worktree shows the place"
    );

    let other = Repository::new("layout-other");
    assert_ne!(
        profile.location(&other.name(), "fix--clone"),
        Ok(place.location.clone()),
        "two repositories' places of one name share a location"
    );

    assert_eq!(profile.remove(&place), Removed::Removed);
    assert_eq!(profile.read(&place), PlaceRead::Gone);
    assert_eq!(
        profile.remove_branch(&repository.name(), "fix/clone", "main", None),
        BranchRemoved::Removed
    );
}

#[test]
fn a_place_made_inside_the_main_worktree_is_read_and_removed_where_it_stands() {
    // A place an earlier flume made at `<repository>/places/<kind>--<name>`
    // of a clone is read and removed at that location.
    let repository = Repository::new("made-inside");
    let profile = profile(PlaceData::default(), &repository.scratch);
    let place = PlaceRef {
        repository: repository.name(),
        location: format!("{}/places/fix--inside", repository.name()),
        branch: "fix/inside".into(),
        base: "main".into(),
        drive: "local".into(),
    };
    assert_ne!(
        profile.location(&place.repository, "fix--inside"),
        Ok(place.location.clone())
    );
    repository.git(&[
        "worktree",
        "add",
        "--quiet",
        "-b",
        &place.branch,
        &place.location,
        "main",
    ]);
    let commit = work(&place, "inside.rs");
    match profile.read(&place) {
        PlaceRead::Live { branch, head, .. } => {
            assert_eq!(branch, "fix/inside");
            assert_eq!(head, Revision::new(commit));
        }
        other => panic!("read {other:?}"),
    }
    assert_eq!(profile.remove(&place), Removed::Removed);
    assert_eq!(profile.read(&place), PlaceRead::Gone);
    assert!(!Path::new(&place.location).exists());
    assert!(matches!(
        profile.remove_branch(&place.repository, &place.branch, "main", None),
        BranchRemoved::Kept { .. }
    ));
}

#[test]
fn a_place_made_beside_a_bare_repositorys_worktrees_is_read_and_removed_where_it_stands() {
    // A place an earlier flume made at `<repository>/places/<kind>--<name>`
    // beside a bare repository's worktrees is read and removed at that
    // location, never moved.
    let origin = Repository::new("made-beside");
    let scratch = Scratch::new("made-beside-bare");
    let project = bare_layout(&origin, &scratch);
    let name = project.to_string_lossy().into_owned();
    let profile = profile(PlaceData::default(), &scratch);
    let place = PlaceRef {
        repository: name.clone(),
        location: format!("{name}/places/fix--beside"),
        branch: "fix/beside".into(),
        base: "main".into(),
        drive: "local".into(),
    };
    assert_ne!(
        profile.location(&name, "fix--beside"),
        Ok(place.location.clone())
    );
    git(
        &project.join("project.git"),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            &place.branch,
            &place.location,
            "main",
        ],
    );
    let commit = work(&place, "beside.rs");
    match profile.read(&place) {
        PlaceRead::Live { branch, head, .. } => {
            assert_eq!(branch, "fix/beside");
            assert_eq!(head, Revision::new(commit));
        }
        other => panic!("read {other:?}"),
    }
    assert!(
        !own(&scratch).exists(),
        "the place was moved under flume's data directory"
    );
    assert_eq!(profile.remove(&place), Removed::Removed);
    assert_eq!(profile.read(&place), PlaceRead::Gone);
    assert!(!Path::new(&place.location).exists());
    assert!(matches!(
        profile.remove_branch(&name, &place.branch, "main", None),
        BranchRemoved::Kept { .. }
    ));
}

#[test]
fn the_main_worktree_is_never_removed() {
    let repository = Repository::new("main-worktree");
    let profile = profile(PlaceData::default(), &repository.scratch);
    let main = PlaceRef {
        repository: repository.name(),
        location: repository.name(),
        branch: "main".into(),
        base: "main".into(),
        drive: "local".into(),
    };
    assert!(matches!(profile.remove(&main), Removed::Refused { .. }));
    assert!(repository.dir.join("README").is_file());
}

/// The group folder of a place's location, `places/<id>` under flume's
/// own data directory.
fn group(place: &PlaceRef) -> PathBuf {
    Path::new(&place.location)
        .parent()
        .expect("the place's group folder")
        .to_path_buf()
}

/// What a devenv shell entered in a place writes there, ignored by every
/// worktree of `repository` through its common git directory's exclude:
/// `.devenv/state/prek`, and `.moon/cache/outputs` a link to a folder
/// outside the place holding `archive`. The folder linked to.
fn devenv_writes(repository: &Repository, location: &Path) -> PathBuf {
    let exclude = repository.dir.join(".git/info/exclude");
    std::fs::create_dir_all(exclude.parent().unwrap()).unwrap();
    std::fs::write(&exclude, ".devenv/\n.moon/\n").unwrap();
    let outputs = repository.scratch.path("moon-outputs");
    std::fs::create_dir_all(&outputs).unwrap();
    std::fs::write(outputs.join("archive"), "shared\n").unwrap();
    std::fs::create_dir_all(location.join(".devenv/state/prek")).unwrap();
    std::fs::create_dir_all(location.join(".moon/cache")).unwrap();
    std::os::unix::fs::symlink(&outputs, location.join(".moon/cache/outputs")).unwrap();
    outputs
}

#[test]
fn what_git_left_of_a_failed_removal_goes_at_the_next_remove() {
    // `git worktree remove` drops its entry of a place and fails where it
    // cannot delete what the place holds, here a folder of ignored state
    // it may not write in: the remove is refused with git's words and
    // takes nothing more, and the next remove reads the place gone and
    // takes what stands and the empty group folder, running no teardown
    // again (the-place-seam-makes-and-removes-a-worktree-all-or-nothing).
    let repository = Repository::new("half-removed");
    let mark = repository.scratch.path("torn-down");
    let profile = profile(
        PlaceData {
            teardown: vec![Step::run(
                "pre-remove",
                &format!("echo torn down >> '{}'", mark.display()),
            )],
            ..PlaceData::default()
        },
        &repository.scratch,
    );
    let place = made(&profile, &repository, "half");
    let location = Path::new(&place.location);
    let outputs = devenv_writes(&repository, location);
    let stuck = location.join(".devenv/state/stuck");
    std::fs::create_dir_all(&stuck).unwrap();
    std::fs::write(stuck.join("state"), "kept\n").unwrap();
    std::fs::set_permissions(&stuck, std::fs::Permissions::from_mode(0o555)).unwrap();
    let torn_down = || {
        std::fs::read_to_string(&mark)
            .expect("the teardown's mark")
            .lines()
            .count()
    };

    match profile.remove(&place) {
        Removed::Refused { step, words } => {
            assert_eq!(step, "git worktree remove");
            assert!(words.contains("failed to delete"), "{words}");
            assert!(words.contains("no longer lists"), "{words}");
        }
        other => panic!("a removal git failed was {other:?}"),
    }
    assert!(location.exists(), "what git left went in the same call");
    assert_eq!(profile.read(&place), PlaceRead::Gone);
    assert_eq!(torn_down(), 1, "the teardown's runs");

    assert_eq!(profile.remove(&place), Removed::Removed, "the next remove");
    assert!(!location.exists(), "the place's folder still stands");
    assert!(
        !group(&place).exists(),
        "the empty group folder still stands"
    );
    assert!(own(&repository.scratch).join("places").is_dir());
    assert!(
        outputs.join("archive").is_file(),
        "a link was followed out of the place"
    );
    assert_eq!(torn_down(), 1, "the teardown ran again");
    assert_eq!(
        profile.remove(&place),
        Removed::Removed,
        "a remove repeated"
    );
}

#[test]
fn what_a_process_wrote_at_a_gone_places_location_goes() {
    // A process that wrote into a place as its worktree went, a devenv
    // shell's `.devenv` and `.moon` among it, leaves a folder git holds no
    // worktree for: the place reads gone, and its remove takes the folder
    // and the empty group folder, never what a link points at.
    let repository = Repository::new("gone-written");
    let profile = profile(PlaceData::default(), &repository.scratch);
    let place = made(&profile, &repository, "written");
    repository.git(&["worktree", "remove", &place.location]);
    let location = Path::new(&place.location);
    let outputs = devenv_writes(&repository, location);
    assert_eq!(profile.read(&place), PlaceRead::Gone);

    assert_eq!(profile.remove(&place), Removed::Removed);
    assert!(!location.exists(), "the place's folder still stands");
    assert!(
        !group(&place).exists(),
        "the empty group folder still stands"
    );
    assert!(
        outputs.join("archive").is_file(),
        "a link was followed out of the place"
    );
    assert_eq!(
        profile.remove(&place),
        Removed::Removed,
        "a remove repeated"
    );
}

#[test]
fn a_group_folder_holding_another_place_stays() {
    let repository = Repository::new("group-kept");
    let profile = profile(PlaceData::default(), &repository.scratch);
    let gone = made(&profile, &repository, "gone");
    let stays = made(&profile, &repository, "stays");
    assert_eq!(group(&gone), group(&stays));
    devenv_writes(&repository, Path::new(&gone.location));

    assert_eq!(profile.remove(&gone), Removed::Removed);
    assert!(!Path::new(&gone.location).exists());
    assert!(
        group(&stays).is_dir(),
        "the group folder of a live place went"
    );
    assert!(matches!(profile.read(&stays), PlaceRead::Live { .. }));
}

#[test]
fn a_worktree_another_repository_holds_at_a_places_location_is_kept() {
    // What stands at a gone place's location goes only where no git holds
    // a worktree there.
    let repository = Repository::new("held-elsewhere");
    let other = Repository::new("held-elsewhere-other");
    let profile = profile(PlaceData::default(), &repository.scratch);
    let location = profile
        .location(&repository.name(), "fix--held")
        .expect("the place's location");
    other.git(&["worktree", "add", "--quiet", "-b", "theirs", &location]);
    let place = PlaceRef {
        repository: repository.name(),
        location: location.clone(),
        branch: "fix/held".into(),
        base: "main".into(),
        drive: "local".into(),
    };
    assert_eq!(profile.read(&place), PlaceRead::Gone);

    match profile.remove(&place) {
        Removed::Refused { words, .. } => {
            assert!(words.contains("git still holds"), "{words}")
        }
        other => panic!("another repository's worktree was {other:?}"),
    }
    assert!(Path::new(&location).join("README").is_file());
}

/// The worktree entry the `.git` file at `location` names removed by
/// hand, as a `git worktree remove` that failed leaves it.
fn drop_entry(location: &Path) {
    let text = std::fs::read_to_string(location.join(".git")).expect("the .git file");
    let gitdir = text
        .trim()
        .strip_prefix("gitdir:")
        .expect("a gitdir")
        .trim()
        .to_string();
    std::fs::remove_dir_all(location.join(gitdir)).expect("the worktree's entry removed");
}

/// The words a remove refused with, or a panic naming what it was.
fn refused(removed: Removed, what: &str) -> String {
    match removed {
        Removed::Refused { words, .. } => words,
        other => panic!("{what} was {other:?}"),
    }
}

#[test]
fn only_a_folder_flume_made_goes_from_a_places_location() {
    // What stands at a place's location git holds no worktree for goes
    // only where the location is in a folder flume makes places in and
    // nothing there says it is another's; the place's own folder, whose
    // worktree entry is gone, goes
    // (the-place-seam-makes-and-removes-a-worktree-all-or-nothing).
    let stray = Repository::new("flumes-stray");
    let profile_of = |repository: &Repository| profile(PlaceData::default(), &repository.scratch);
    let elsewhere = stray.scratch.path("elsewhere/fix--stray");
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::fs::write(elsewhere.join("kept"), "kept\n").unwrap();
    let place = PlaceRef {
        repository: stray.name(),
        location: elsewhere.to_string_lossy().into_owned(),
        branch: "fix/stray".into(),
        base: "main".into(),
        drive: "local".into(),
    };
    let profile = profile_of(&stray);
    assert_eq!(profile.read(&place), PlaceRead::Gone);
    let words = refused(profile.remove(&place), "a folder outside every places/");
    assert!(words.contains(&place.location), "{words}");
    assert!(words.contains("no folder flume makes places in"), "{words}");
    assert!(elsewhere.join("kept").is_file(), "the stray folder went");

    let repository = Repository::new("flumes-theirs");
    let other = Repository::new("flumes-theirs-other");
    let profile = profile_of(&repository);
    let location = profile
        .location(&repository.name(), "fix--theirs")
        .expect("the place's location");
    other.git(&["worktree", "add", "--quiet", "-b", "theirs", &location]);
    drop_entry(Path::new(&location));
    let place = PlaceRef {
        repository: repository.name(),
        location: location.clone(),
        branch: "fix/theirs".into(),
        base: "main".into(),
        drive: "local".into(),
    };
    assert_eq!(profile.read(&place), PlaceRead::Gone);
    let words = refused(
        profile.remove(&place),
        "another repository's dropped worktree",
    );
    assert!(words.contains("another repository"), "{words}");
    assert!(Path::new(&location).join("README").is_file());

    let repository = Repository::new("flumes-clone");
    let profile = profile_of(&repository);
    let location = profile
        .location(&repository.name(), "fix--clone")
        .expect("the place's location");
    std::fs::create_dir_all(&location).unwrap();
    git(Path::new(&location), &["init", "--quiet"]);
    std::fs::write(Path::new(&location).join("mine"), "mine\n").unwrap();
    let place = PlaceRef {
        repository: repository.name(),
        location: location.clone(),
        branch: "fix/clone".into(),
        base: "main".into(),
        drive: "local".into(),
    };
    assert_eq!(profile.read(&place), PlaceRead::Gone);
    refused(profile.remove(&place), "a repository of its own");
    assert!(Path::new(&location).join("mine").is_file());

    let repository = Repository::new("flumes-own");
    let profile = profile_of(&repository);
    let place = made(&profile, &repository, "own");
    let location = Path::new(&place.location);
    drop_entry(location);
    std::fs::write(location.join("left"), "left\n").unwrap();
    assert_eq!(profile.read(&place), PlaceRead::Gone);
    assert_eq!(profile.remove(&place), Removed::Removed);
    assert!(
        location.symlink_metadata().is_err(),
        "the place's folder still stands"
    );
}

/// The profile, each call of the place seam named in `asked` before it
/// is passed on.
struct Asked {
    profile: GitWorktree,
    asked: Mutex<Vec<&'static str>>,
}

impl Asked {
    fn ask(&self, call: &'static str) -> &GitWorktree {
        self.asked.lock().unwrap().push(call);
        &self.profile
    }
}

impl Place for Asked {
    fn stands(&self, location: &str) -> bool {
        self.ask("stands").stands(location)
    }

    fn location(&self, repository: &str, place: &str) -> Result<String, String> {
        self.ask("location").location(repository, place)
    }

    fn make(
        &self,
        repository: &str,
        revision: &Revision,
        branch: &str,
        location: &str,
    ) -> MakeOutcome {
        self.ask("make")
            .make(repository, revision, branch, location)
    }

    fn take_up(&self, repository: &str, branch: &str, head: &Revision, location: &str) -> TakenUp {
        self.ask("take_up")
            .take_up(repository, branch, head, location)
    }

    fn set_aside(&self, repository: &str, branch: &str, to: &str) -> Result<Revision, String> {
        self.ask("set_aside").set_aside(repository, branch, to)
    }

    fn ready(&self, place: &PlaceRef, revision: &Revision) -> Readiness {
        self.ask("ready").ready(place, revision)
    }

    fn answer(
        &self,
        place: &PlaceRef,
        words: &[String],
        input: &str,
        env: &BTreeMap<String, String>,
    ) -> Answered {
        self.ask("answer").answer(place, words, input, env)
    }

    fn read(&self, place: &PlaceRef) -> PlaceRead {
        self.ask("read").read(place)
    }

    fn remove(&self, place: &PlaceRef) -> Removed {
        self.ask("remove").remove(place)
    }

    fn let_go(&self, place: &PlaceRef) -> Removed {
        self.ask("let_go").let_go(place)
    }

    fn remove_branch(
        &self,
        repository: &str,
        branch: &str,
        base: &str,
        ended_at: Option<&Revision>,
    ) -> BranchRemoved {
        self.ask("remove_branch")
            .remove_branch(repository, branch, base, ended_at)
    }

    fn unmerged_head(&self, repository: &str, branch: &str, base: &str) -> Option<Revision> {
        self.ask("unmerged_head")
            .unmerged_head(repository, branch, base)
    }

    fn make_checkouts(&self, location: &str, checkouts: &[Checkout]) -> MakeOutcome {
        self.ask("make_checkouts")
            .make_checkouts(location, checkouts)
    }

    fn move_checkout(&self, checkout: &PlaceRef, revision: &Revision) -> Moved {
        self.ask("move_checkout").move_checkout(checkout, revision)
    }

    fn remove_checkouts(&self, location: &str, checkouts: &[Checkout]) -> Removed {
        self.ask("remove_checkouts")
            .remove_checkouts(location, checkouts)
    }
}

#[test]
fn a_base_place_is_given_its_location_and_nothing_is_made_there() {
    // A base place launched and then tidied through the core over a
    // scratch repository whose fake merge queue opens and closes its
    // branch: the profile gives its location under flume's own data
    // directory as any place's, and is asked beside it only whether the
    // branch holds what its base lacks, a read for its end, so nothing
    // stands there, git lists no worktree for it, and no hook, readiness
    // or teardown runs
    // (a-base-places-branch-is-the-merge-queues-to-make-and-close).
    let repository = Repository::new("base-place");
    let name = repository.name();
    let marks = repository.scratch.path("ran");
    std::fs::create_dir_all(&marks).expect("the marks' folder");
    let mark = |step: &str| marks.join(step);
    let hook = repository.dir.join(".git/hooks/post-checkout");
    std::fs::write(
        &hook,
        format!("#!/bin/sh\ntouch '{}'\n", mark("hook").display()),
    )
    .expect("the hook");
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755))
        .expect("the hook made executable");
    let data = PlaceData {
        readiness: vec![Step::run(
            "ready",
            &format!("touch '{}'", mark("ready").display()),
        )],
        teardown: vec![Step::run(
            "teardown",
            &format!("touch '{}'", mark("teardown").display()),
        )],
        lets_go: vec![],
        base_remote: None,
    };
    let seam = Arc::new(Asked {
        profile: profile(data, &repository.scratch),
        asked: Mutex::default(),
    });
    let world = World::new();
    base_at(&world, &name, &repository.head());
    world.kinds.set_binding(
        &name,
        Binding {
            place: Some(PLACE_PROFILE.into()),
            change: None,
            merge_queue: Some("queue".into()),
            claims: None,
        },
    );
    world
        .kinds
        .set_kinds(&name, vec![kind("train", true, vec![])]);
    world.resolver.bind_place(PLACE_PROFILE, seam.clone());

    let mut train = launch("train", "spring", None);
    train.repository = name.clone();
    let status = launched(&world.engine().launch(&train)).expect("the base place launched");
    let location = status.place.0.clone();
    let id = flume_core::repository_id(&repository.dir.join(".git").to_string_lossy());
    assert_eq!(
        Path::new(&location),
        own(&repository.scratch)
            .join("places")
            .join(&id)
            .join("train--spring"),
        "the base place's location"
    );
    assert_eq!(
        world.queue.log.of("open"),
        vec!["open train/spring from main".to_string()],
        "the merge queue's opens"
    );
    let stands = |when: &str| {
        assert!(
            !Path::new(&location).exists(),
            "something stands at {location} {when}"
        );
        let listed = repository.git(&["worktree", "list", "--porcelain"]);
        assert_eq!(
            listed
                .lines()
                .filter(|line| line.starts_with("worktree "))
                .count(),
            1,
            "a worktree beside the main one {when}: {listed}"
        );
    };
    stands("once launched");
    world.engine().settle(None);
    stands("once settled");

    match world.engine().drop_place(&status.place, false) {
        flume_core::Answer::Acted {
            tidy: Some(tidy), ..
        } => assert_eq!(tidy.removed, vec![status.place.clone()], "the tidy"),
        other => panic!("the drop answered {other:?}"),
    }
    world.engine().settle(None);
    assert!(world.held(&status.place).is_none(), "the held state stays");
    assert_eq!(
        world.queue.log.of("close"),
        vec!["close train/spring into main".to_string()],
        "the merge queue's closes"
    );
    stands("once tidied");
    let asked = seam.asked.lock().unwrap().clone();
    let reads = ["location", "unmerged_head"];
    assert!(
        asked.contains(&"location") && asked.iter().all(|call| reads.contains(call)),
        "the profile was asked {asked:?}"
    );
    for step in ["hook", "ready", "teardown"] {
        assert!(!mark(step).exists(), "the {step} ran");
    }
}

/// launch-offers' "A second try over real git": a first try commits in its
/// worktree and is dropped, by its caller or for the second offer on a computer
/// that slept, and the second try's worktree stands on that commit.
#[test]
fn a_second_offer_stands_on_the_commit_of_the_first_try() {
    const BRANCH: &str = "fix/store-drives";
    for slept in [false, true] {
        let repository = Repository::new("second-try");
        let name = repository.name();
        let main = repository.head();
        let world = World::new();
        base_at(&world, &name, &main);
        world.kinds.set_binding(
            &name,
            Binding {
                place: Some(PLACE_PROFILE.into()),
                change: None,
                merge_queue: Some("queue".into()),
                claims: None,
            },
        );
        let seam = Arc::new(profile(PlaceData::default(), &repository.scratch));
        world.resolver.bind_place(PLACE_PROFILE, seam.clone());
        let engine = || {
            flume_core::Engine::new(
                world.resolver.clone(),
                world.terminal.clone(),
                world.store.clone(),
                world.drives.clone(),
                Arc::new(GitHistory::new()),
                world.host.clone(),
                world.defaults.clone(),
            )
            .with_held_states(world.store.states())
            .with_fetcher(world.fetcher.clone())
        };
        let offers = |launch: &str| {
            let expires_at = world.host.now() + 30 * 60;
            let offer = Offer {
                work: Some("work-1".into()),
                ..Offer::new(launch, 1, expires_at)
            };
            world.host.set_clone(&offer.repository, Some(&name));
            world.bring_offer(&offer);
            let mut launched = 0;
            for _ in 0..4 {
                let decided = engine().decide_offers(OFFERED_DRIVE, HOST_ID);
                let decided = decided.expect("the offers are read");
                assert_eq!(decided.refused, [], "slept {slept}: {launch}");
                launched += decided.launched.len();
            }
            assert_eq!(launched, 1, "slept {slept}: the places of {launch}");
        };

        offers("launch-a");
        let location = seam.location(&name, "fix--store-drives");
        let location = location.expect("the place's location");
        let (at, id) = (Path::new(&location), PlaceId::new(location.clone()));
        engine().settle(Some(&id));
        std::fs::write(at.join("mend.txt"), "mended\n").expect("the first try's work");
        git(at, &["add", "mend.txt"]);
        git(at, &["commit", "--quiet", "-m", "the first try's work"]);
        let head = git(at, &["rev-parse", "HEAD"]);
        assert_ne!(head, main, "the first try's commit");
        if !slept {
            let dropped = engine().drop_place(&id, true);
            assert_eq!(dropped.refusal(), None, "{dropped:?}");
            assert!(!at.exists(), "the first try's worktree stands");
            assert_eq!(repository.git(&["rev-parse", BRANCH]), head);
        }

        world.host.advance(60 * 60);
        offers("launch-b");
        let held = world.held(&id).expect("the second try's place");
        assert_eq!(held.place.launch_id.as_deref(), Some("launch-b"));
        assert_eq!(held.place.take_up, Some(Revision::new(head.clone())));
        assert_eq!(git(at, &["rev-parse", "HEAD"]), head, "slept {slept}");
        assert_eq!(git(at, &["branch", "--show-current"]), BRANCH);
        assert!(at.join("mend.txt").is_file(), "the first try's file");
        assert_eq!(repository.head(), main, "slept {slept}: main moved");
    }
}

/// A post-checkout hook in the git directory `git_dir` that marks `ran`.
fn hooked(git_dir: &Path, ran: &Path) {
    let hook = git_dir.join("hooks/post-checkout");
    std::fs::create_dir_all(hook.parent().unwrap()).expect("the hooks' folder");
    std::fs::write(&hook, format!("#!/bin/sh\ntouch '{}'\n", ran.display())).expect("the hook");
    std::fs::set_permissions(&hook, std::fs::Permissions::from_mode(0o755))
        .expect("the hook made executable");
}

/// A standing role's place of `repositories`, each `(location, folder)`,
/// made by the profile at their heads under the location the profile
/// gives the first's `desk--east-ops`: the location and the checkouts
/// as the place seam is handed them.
fn checkouts_made(profile: &GitWorktree, repositories: &[(&str, &str)]) -> (String, Vec<Checkout>) {
    let location = profile
        .location(repositories[0].0, "desk--east-ops")
        .expect("the place's location");
    let checkouts: Vec<Checkout> = repositories
        .iter()
        .map(|(repository, folder)| Checkout {
            repository: repository.to_string(),
            folder: folder.to_string(),
            revision: Revision::new(
                flume::git::Reader::at(repository)
                    .commit("refs/heads/main")
                    .expect("main's head"),
            ),
        })
        .collect();
    assert_eq!(
        profile.make_checkouts(&location, &checkouts),
        MakeOutcome::Made
    );
    (location, checkouts)
}

/// The checkout `checkout` under `location` as the place seam reads it.
fn checkout_ref(location: &str, checkout: &Checkout) -> PlaceRef {
    PlaceRef {
        repository: checkout.repository.clone(),
        location: format!("{location}/{}", checkout.folder),
        branch: String::new(),
        base: "main".into(),
        drive: "local".into(),
    }
}

/// Checkouts of a bare repository and a clone: each a worktree of its
/// repository, detached at its revision, and no hook of either repository
/// ran.
#[test]
fn checkouts_made_of_a_bare_repository_and_a_clone() {
    let clone = Repository::new("checkouts-made");
    let bare = clone.scratch.path("blueprints.git");
    git(
        &clone.scratch.root,
        &[
            "clone",
            "--quiet",
            "--bare",
            &clone.name(),
            &bare.to_string_lossy(),
        ],
    );
    let ran = clone.scratch.path("hook-ran");
    hooked(&clone.dir.join(".git"), &ran);
    hooked(&bare, &ran);
    let profile = profile(PlaceData::default(), &clone.scratch);
    let bare_name = bare.to_string_lossy().into_owned();
    let (location, checkouts) = checkouts_made(
        &profile,
        &[(&clone.name(), "repository"), (&bare_name, "blueprints")],
    );
    assert!(Path::new(&location).starts_with(own(&clone.scratch)));
    for checkout in &checkouts {
        let place = checkout_ref(&location, checkout);
        let status = git(
            Path::new(&place.location),
            &["status", "--porcelain=v2", "--branch"],
        );
        assert!(status.contains("# branch.head (detached)"), "{status}");
        assert!(status.contains(&format!("# branch.oid {}", checkout.revision.0)));
        assert_eq!(
            profile.read(&place),
            PlaceRead::Live {
                branch: "(detached)".into(),
                head: checkout.revision.clone(),
                holds: Holds::default(),
            }
        );
        let listed: Vec<String> = flume::git::Reader::at(&checkout.repository)
            .worktrees()
            .expect("the worktrees listed")
            .into_iter()
            .map(|worktree| worktree.path.to_string_lossy().into_owned())
            .collect();
        let listed = listed.join("\n");
        assert!(listed.contains(&place.location), "{listed}");
    }
    assert!(!ran.exists(), "a hook ran at make");
    assert_eq!(
        profile.make_checkouts(&location, &checkouts),
        MakeOutcome::LocationExists,
        "a second make"
    );
}

/// A move that git carries a change over: a change to a file the new head
/// does not touch goes with the checkout.
#[test]
fn checkouts_moved_carrying_a_change() {
    let repository = Repository::new("checkouts-carried");
    let profile = profile(PlaceData::default(), &repository.scratch);
    let (location, checkouts) = checkouts_made(&profile, &[(&repository.name(), "repository")]);
    let place = checkout_ref(&location, &checkouts[0]);
    std::fs::write(Path::new(&place.location).join("README"), "mine\n").expect("a change");
    repository.write("NEWS", "the base's\n");
    let tip = Revision::new(repository.commit("the base moves on"));
    assert_eq!(profile.move_checkout(&place, &tip), Moved::Moved);
    match profile.read(&place) {
        PlaceRead::Live {
            branch,
            head,
            holds,
        } => {
            assert_eq!(branch, "(detached)");
            assert_eq!(head, tip);
            assert_eq!(holds.uncommitted, ["README"]);
        }
        other => panic!("read {other:?}"),
    }
    assert!(Path::new(&place.location).join("NEWS").is_file());
    let gone = PlaceRef {
        location: format!("{location}/elsewhere"),
        ..place
    };
    assert_eq!(profile.move_checkout(&gone, &tip), Moved::Gone);
}

/// Checkouts removed to the group folder: neither worktree is listed,
/// and neither the location nor its `places/<id>` stands; no branch was
/// removed.
#[test]
fn checkouts_removed_to_the_group_folder() {
    let repository = Repository::new("checkouts-removed");
    let other = Repository::new("checkouts-removed-other");
    let profile = profile(PlaceData::default(), &repository.scratch);
    let (location, checkouts) = checkouts_made(
        &profile,
        &[(&repository.name(), "repository"), (&other.name(), "other")],
    );
    let group = Path::new(&location).parent().unwrap().to_path_buf();
    let branches = |repository: &Repository| repository.git(&["branch", "--list"]);
    let before = (branches(&repository), branches(&other));
    let held = checkout_ref(&location, &checkouts[1]);
    std::fs::write(Path::new(&held.location).join("notes.md"), "notes\n").expect("a file");
    assert!(
        matches!(
            profile.remove_checkouts(&location, &checkouts),
            Removed::Refused { .. }
        ),
        "a checkout holding a file removed"
    );
    assert!(Path::new(&held.location).join("notes.md").is_file());
    for checkout in &checkouts {
        assert!(
            matches!(
                profile.read(&checkout_ref(&location, checkout)),
                PlaceRead::Live { .. }
            ),
            "a checkout removed beside one holding a file"
        );
    }
    std::fs::remove_file(Path::new(&held.location).join("notes.md")).unwrap();

    assert_eq!(
        profile.remove_checkouts(&location, &checkouts),
        Removed::Removed
    );
    for checkout in &checkouts {
        let listed: Vec<String> = flume::git::Reader::at(&checkout.repository)
            .worktrees()
            .expect("the worktrees listed")
            .into_iter()
            .map(|worktree| worktree.path.to_string_lossy().into_owned())
            .collect();
        let listed = listed.join("\n");
        assert!(!listed.contains(&location), "{listed}");
    }
    assert!(!Path::new(&location).exists(), "the location still stands");
    assert!(!group.exists(), "the group folder still stands");
    assert_eq!((branches(&repository), branches(&other)), before);
    assert_eq!(
        profile.remove_checkouts(&location, &checkouts),
        Removed::Removed,
        "a second remove"
    );
}

/// `git worktree add` with `args`, killed with every process of its own once
/// git has locked the worktree and begun to write its files, for which it holds
/// the lock of the index, as a stop of the computer leaves it.
fn cut_off(repository: &Repository, place: &PlaceRef, args: &[&str]) {
    use std::os::unix::process::CommandExt;
    repository.git(&["config", "filter.stuck.smudge", "sleep 600"]);
    let mut add = std::process::Command::new("git")
        .arg("-C")
        .arg(&repository.dir)
        .args(["worktree", "add", "--quiet", &place.location])
        .args(args)
        .process_group(0)
        .spawn()
        .expect("git runs");
    let location = Path::new(&place.location);
    let list = || repository.git(&["worktree", "list", "--porcelain"]);
    let until = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let writes = || {
        let link = std::fs::read_to_string(location.join(".git")).unwrap_or_default();
        let gitdir = link.trim().strip_prefix("gitdir: ");
        gitdir.is_some_and(|gitdir| location.join(gitdir).join("index.lock").exists())
    };
    while !(writes() && list().contains("locked initializing")) {
        assert!(std::time::Instant::now() < until, "git added nothing");
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    // SAFETY: killpg signals the group that this child alone leads.
    unsafe { libc::killpg(add.id() as libc::pid_t, libc::SIGKILL) };
    add.wait().expect("git ended");
    assert!(list().contains("locked initializing"), "{}", list());
}

/// A make that git refuses takes its branch back, and never one that somebody
/// else made of that name while git worked: a filter stands in for them.
#[test]
fn a_refused_make_deletes_no_branch_of_somebody_else() {
    let repository = Repository::new("their-branch");
    repository.write(".gitattributes", "* filter=theirs\n");
    repository.commit("files that a filter writes");
    let revision = Revision::new(repository.head());
    repository.git(&["checkout", "--quiet", "-b", "their-work"]);
    repository.write("work", "of somebody\n");
    repository.commit("work that main lacks");
    let theirs = repository.head();
    repository.git(&["checkout", "--quiet", "main"]);
    repository.git(&["config", "filter.theirs.required", "true"]);
    let seam = profile(PlaceData::default(), &repository.scratch);
    let remade = format!("git update-ref refs/heads/fix/two {theirs} && false");
    for (name, filter, left) in [("one", "false", None), ("two", &remade, Some(&theirs))] {
        repository.git(&["config", "filter.theirs.smudge", filter]);
        let location = seam
            .location(&repository.name(), &format!("fix--{name}"))
            .expect("a location");
        let branch = format!("fix/{name}");
        let made = seam.make(&repository.name(), &revision, &branch, &location);
        assert!(matches!(made, MakeOutcome::Refused { .. }), "{made:?}");
        assert!(!Path::new(&location).exists(), "{location} stands");
        let list = repository.git(&["branch", "--list", "--format=%(objectname)", &branch]);
        let head = Some(list.trim()).filter(|head| !head.is_empty());
        assert_eq!(
            head,
            left.map(|head| head.to_string()).as_deref(),
            "{branch}"
        );
    }
}

/// What a make that was cut off left is said with the commands that clear it,
/// and they do. The branch's own is named only where the base holds each
/// change of it, and nothing is said of a worktree that somebody else locked
/// or that somebody repaired.
#[test]
fn a_make_that_was_cut_off_says_how_to_clear_it() {
    let repository = Repository::new("cut-off");
    repository.write(".gitattributes", "* filter=stuck\n");
    repository.commit("files that a filter writes");
    let seam = profile(PlaceData::default(), &repository.scratch);
    let of = |name: &str| PlaceRef {
        repository: repository.name(),
        location: seam
            .location(&repository.name(), &format!("fix--{name}"))
            .expect("the place's location"),
        branch: format!("fix/{name}"),
        base: "main".into(),
        drive: "local".into(),
    };

    let one = of("one");
    cut_off(&repository, &one, &["-b", "fix/one", "main"]);
    let words = seam.cut_off(&one).expect("the make that was cut off");
    let commands: Vec<&str> = words.split('`').skip(1).step_by(2).collect();
    assert_eq!(commands.len(), 2, "{words}");
    for command in commands {
        let ran = std::process::Command::new("sh")
            .args(["-c", command])
            .output()
            .expect("sh runs");
        assert!(ran.status.success(), "{command}: {ran:?}");
    }
    repository.git(&["config", "--unset", "filter.stuck.smudge"]);
    let made = made(&seam, &repository, "one");
    assert_eq!(seam.cut_off(&made), None, "a whole worktree");
    repository.git(&["worktree", "lock", "--reason", "mine", &made.location]);
    assert_eq!(seam.cut_off(&made), None, "a worktree that a person locked");

    // The removal of the place itself clears one that its own make left.
    let three = of("three");
    cut_off(&repository, &three, &["-b", "fix/three", "main"]);
    let of_another = PlaceRef {
        branch: "fix/other".into(),
        ..three.clone()
    };
    let kept = seam.remove(&of_another);
    assert!(matches!(kept, Removed::Refused { .. }), "{kept:?}");
    assert_eq!(seam.remove(&three), Removed::Removed);
    assert!(!Path::new(&three.location).exists(), "it still stands");

    // So does one that was whole when git was cut off, before it unlocked it.
    repository.git(&["config", "--unset", "filter.stuck.smudge"]);
    let whole = self::made(&seam, &repository, "whole");
    let lock = ["worktree", "lock", "--reason", "initializing"];
    repository.git(&[&lock[..], &[whole.location.as_str()]].concat());
    assert!(
        seam.cut_off(&whole).is_some(),
        "a whole one that git locked"
    );
    assert_eq!(seam.remove(&whole), Removed::Removed);

    let two = of("two");
    repository.git(&["checkout", "--quiet", "-b", "fix/two"]);
    repository.write("work", "of somebody\n");
    repository.commit("work that main lacks");
    repository.git(&["checkout", "--quiet", "main"]);
    cut_off(&repository, &two, &["fix/two"]);
    let words = seam.cut_off(&two).expect("the make that was cut off");
    assert!(words.contains("worktree remove -f -f"), "{words}");
    assert!(!words.contains("branch -D"), "{words}");
    assert!(words.contains("holds changes that main lacks"), "{words}");

    // Somebody repairs it and works on there, and git's lock stays.
    repository.git(&["config", "--unset", "filter.stuck.smudge"]);
    let at = Path::new(&two.location);
    let lock = git(at, &["rev-parse", "--git-path", "index.lock"]);
    std::fs::remove_file(at.join(lock)).expect("the lock of the index that git left");
    git(at, &["reset", "--quiet", "--hard"]);
    std::fs::write(at.join("work"), "more of it\n").expect("work that is not committed");
    let list = repository.git(&["worktree", "list", "--porcelain"]);
    assert!(list.contains("locked initializing"), "{list}");
    assert_eq!(
        seam.cut_off(&two),
        None,
        "a worktree that a person repaired"
    );
}
