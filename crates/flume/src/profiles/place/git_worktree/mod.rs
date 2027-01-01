//! The place profile over plain `git worktree`. A place is a worktree of
//! the repository on a branch of its own, made with no hook run, read in
//! flume's own process with no git process, its worktree's entry and
//! lock, its branch, head and the paths it holds beyond its commits as
//! `git status` names them (flumes-reads-start-no-git-process), removed
//! by the teardown it was
//! handed and `git worktree remove` with no force
//! (flume-removes-a-place-through-its-repositorys-teardown), and its
//! branch removed only when `git cherry` against the base names no commit
//! the base lacks (a-branch-goes-only-when-its-base-holds-each-change-of-it).
//! The repository is the directory git finds one in, or the one holding a
//! bare repository beside its worktrees (`project/project.git`,
//! `project/main`).
//!
//! A place is made inside no working tree or directory of its repository
//! (a-place-is-a-git-worktree-under-flumes-own-data-directory): every
//! place is under flume's own data directory, at
//! `places/<id>/<kind>--<name>`, a bare repository's as a clone's, the id
//! its common git directory's as its agents' identities name it. A place
//! is read and removed at the location it was made at, wherever that is,
//! one at `<repository>/places/` among them. Once
//! git holds no worktree there, what still stands at the location goes,
//! and the `places/<id>` folder with it once it holds no place. A `git
//! worktree remove` that failed having dropped git's entry of the place
//! is refused, and what it left goes at a later remove, never in the call
//! git failed in, where a process that made git fail may still be
//! writing.
//!
//! A branch that stands, one a tidy kept, is taken up by `git worktree add
//! <location> <branch>`, with no `-b` and no hook run, only where its ref,
//! read in flume's own process, stands at the head given, and the
//! worktree's head is read after: a failed add, or a head that is not the
//! one given, removes what stands at the location and prunes git's entry
//! of it, and the branch is never deleted or moved
//! (one-live-place-for-each-repository-kind-and-name,
//! flume-never-commits-merges-rebases-or-lands).
//!
//! A standing role's place is a folder at a place's location holding a
//! checkout of each repository its entry names, each a worktree of its
//! repository at `<location>/<folder>` detached at a revision on no
//! branch. Each is made by `git worktree add --detach` with no hook run,
//! the place made whole or not at all: a refused add undoes every
//! checkout made, what stands at the location and each repository's
//! entry of it (the-place-seam-makes-and-removes-a-worktree-all-or-nothing).
//! A checkout is moved by `git checkout --detach` with no `--force`, so
//! git carries a change it can and refuses a move that would overwrite
//! one, which is answered kept with git's words; and removed by `git
//! worktree remove` with no `--force` and no teardown, then what stands at
//! the location and its `places/<id>` folder once empty, as a place's. No
//! branch is made, moved or removed for one
//! (flume-never-commits-merges-rebases-or-lands).
//!
//! The readiness, the teardown and where the base lives are the merge
//! queue profile's to declare; the binary's resolver hands them to this
//! profile as [`PlaceData`] when it binds a repository, the readiness
//! asked at the revision the place's launch read, and neither profile
//! calls the other
//! (a-profile-implements-its-seams-interface-and-nothing-of-the-core).
//! With no merge queue bound the data is empty and nothing runs
//! (a-place-is-made-ready-only-by-its-merge-queues-equipping). Every step
//! runs in the place under `bash -c` with an environment cleared to the
//! host user's login environment, nothing of the caller's session. A step
//! handed with a reading of what it printed, as the merge queue's
//! equipping of the place is, gives the readiness the steps that reading
//! gives, the merge queue's own; nothing of the readiness is kept in the
//! place, its git directory among it. A command of the repository that
//! answers runs in the place under the same environment and through no
//! shell.

use crate::git::{ChildCall, Git, Reader, Worktree};
use crate::host::process::Bounded;
use crate::shell::{quote, tail};
use flume_seams::{
    Answered, BranchRemoved, Checkout, HoldEnded, Holds, MakeOutcome, Moved, Place, PlaceRead,
    PlaceRef, Readiness, ReadyStep, Removed, Revision, TakenUp,
};
use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// A reading of what a step printed, whether it passed, on its output and
/// on its errors, as the readiness's steps, each with its outcome and
/// words: the merge queue profile's own, handed as data, so this profile
/// reads nothing of the merge queue's form.
pub type Reading = fn(bool, &str, &str) -> Vec<ReadyStep>;

/// One step the merge queue's profile declares for a place: its name, the
/// shell line it runs in the place, and the reading of what it printed
/// where the profile gives one.
#[derive(Clone, Debug)]
pub struct Step {
    pub name: String,
    pub command: String,
    /// The readiness's steps of what the step printed; the step itself,
    /// passed or failed with its words, where none.
    pub reading: Option<Reading>,
}

impl Step {
    /// A step that runs `command`.
    pub fn run(name: &str, command: &str) -> Step {
        Step {
            name: name.into(),
            command: command.into(),
            reading: None,
        }
    }

    /// A step that runs `command`, the steps it gives read from what it
    /// printed by `reading`.
    pub fn read(name: &str, command: &str, reading: Reading) -> Step {
        Step {
            reading: Some(reading),
            ..Step::run(name, command)
        }
    }
}

/// What the merge queue's profile declares for the places of one
/// repository, handed to this profile by the binary's resolver: none of
/// it where no merge queue is bound.
#[derive(Clone, Debug, Default)]
pub struct PlaceData {
    /// The steps that ready a place, in order.
    pub readiness: Vec<Step>,
    /// The steps that tear a place down before its worktree is removed.
    pub teardown: Vec<Step>,
    /// The steps that have the merge queue let go of what it holds for a
    /// place, in place of the teardown, and that run no command of the
    /// repository.
    pub lets_go: Vec<Step>,
    /// The remote the base lands on, whose tracking branch a branch's
    /// commits are judged against; the local base where none.
    pub base_remote: Option<String>,
}

/// The variables of the host user's login environment a step is given
/// beside the login shell's `PATH`.
const LOGIN_NAMES: [&str; 6] = ["HOME", "USER", "LOGNAME", "SHELL", "TMPDIR", "LANG"];

/// The login environment a step runs with: the host user's, read once
/// when a step first runs, or one given.
#[derive(Debug)]
pub struct Login {
    given: OnceLock<Vec<(String, String)>>,
}

impl Login {
    /// The host user's login environment: `HOME`, `USER`, `LOGNAME`,
    /// `SHELL`, `TMPDIR` and `LANG` as they stand, and the `PATH` the
    /// user's login shell sets, run with nothing else.
    pub fn of_host() -> Login {
        Login {
            given: OnceLock::new(),
        }
    }

    /// Exactly `variables`, and nothing else.
    pub fn given(variables: &[(&str, &str)]) -> Login {
        let given = OnceLock::new();
        let _ = given.set(
            variables
                .iter()
                .map(|(name, value)| (name.to_string(), value.to_string()))
                .collect(),
        );
        Login { given }
    }

    fn variables(&self) -> &[(String, String)] {
        self.given.get_or_init(|| {
            let mut variables: Vec<(String, String)> = LOGIN_NAMES
                .iter()
                .filter_map(|name| {
                    std::env::var(name)
                        .ok()
                        .map(|value| (name.to_string(), value))
                })
                .collect();
            let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
            let path = Command::new(&shell)
                .args(["-l", "-c", "printf %s \"$PATH\""])
                .env_clear()
                .envs(variables.iter().map(|(name, value)| (name, value)))
                .output()
                .ok()
                .filter(|output| output.status.success())
                .and_then(|output| String::from_utf8(output.stdout).ok())
                .filter(|path| !path.trim().is_empty())
                .unwrap_or_else(|| "/usr/bin:/bin:/usr/sbin:/sbin".into());
            variables.push(("PATH".into(), path.trim().to_string()));
            variables
        })
    }
}

/// The place profile over plain `git worktree`, bound for one repository
/// with the merge queue's data.
pub struct GitWorktree {
    data: PlaceData,
    login: Login,
    /// flume's own data directory, `$XDG_DATA_HOME/flume`, where it could
    /// be found.
    own: Option<PathBuf>,
    /// The child call each git process of the profile starts through.
    calls: ChildCall,
    /// How long the steps of one readiness or one teardown may run.
    steps_bound: Duration,
    /// How long a command of the repository that answers may run.
    answer_bound: Duration,
}

impl std::fmt::Debug for GitWorktree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GitWorktree")
            .field("data", &self.data)
            .field("login", &self.login)
            .field("own", &self.own)
            .finish_non_exhaustive()
    }
}

/// The name a place profile binding gives this profile.
pub const NAME: &str = "git-worktree";

/// The step named where `git worktree remove` refuses or what the place
/// holds keeps it.
const REMOVE_STEP: &str = "git worktree remove";

/// How long the steps of one readiness or one teardown may run: less than the
/// hour that the place's queue gives a setup and a removal, so whoever runs
/// them says how they ended.
const STEPS_BOUND: Duration = Duration::from_secs(55 * 60);

/// How long a command of the repository that answers may run.
const ANSWER_BOUND: Duration = Duration::from_secs(30);

/// How many times what stands at a gone place's location is removed
/// before the place is kept, so a process writing there as it goes does
/// not keep it on one race.
const CLEARS: usize = 3;

/// Where the place `place`, `<kind>--<name>`, of `repository` is made
/// (a-place-is-a-git-worktree-under-flumes-own-data-directory): under
/// `own`, flume's own data directory, at `places/<id>/<place>`, the id
/// the repository's, of its common git directory, whether the
/// repository's directory is its main worktree or holds its bare
/// repository beside its worktrees.
pub fn location(repository: &str, place: &str, own: Option<&Path>) -> Result<String, String> {
    let own = own.ok_or_else(|| {
        "every place goes under flume's data directory, and neither $XDG_DATA_HOME nor $HOME is set"
            .to_string()
    })?;
    let common = Reader::at(repository)
        .common_dir()
        .unwrap_or_else(|_| repository.to_string());
    Ok(canonical(own)
        .join("places")
        .join(flume_core::repository_id(&common))
        .join(place)
        .to_string_lossy()
        .into_owned())
}

impl GitWorktree {
    /// The profile bound with `data`, its steps run in the host user's
    /// login environment and its git through `calls`.
    pub fn new(data: PlaceData, calls: &ChildCall) -> GitWorktree {
        GitWorktree::with_login(data, Login::of_host(), calls)
    }

    /// The profile bound with `data`, its steps run in `login` and its git
    /// through `calls`.
    pub fn with_login(data: PlaceData, login: Login, calls: &ChildCall) -> GitWorktree {
        GitWorktree {
            data,
            login,
            own: crate::host::config::flume_data().ok(),
            calls: calls.clone(),
            steps_bound: STEPS_BOUND,
            answer_bound: ANSWER_BOUND,
        }
    }

    /// The place removed once each of `steps` ran in it, or kept, naming the
    /// step that failed.
    fn taken_down(&self, place: &PlaceRef, steps: &[Step]) -> Removed {
        let refused = |words: String| Removed::Refused {
            step: REMOVE_STEP.into(),
            words,
        };
        if Path::new(&place.location).join(".git").is_dir() {
            return refused(format!(
                "{} is the repository's main worktree, which flume never removes",
                place.location
            ));
        }
        match self.read(place) {
            PlaceRead::Gone => {
                // A worktree whose directory is gone leaves git's entry of
                // it, which goes too, and what stands at its location
                // once git holds no worktree there goes with the place.
                let _ = self.git(&place.repository).prune_worktrees();
                return self.left(place);
            }
            PlaceRead::CouldNotRead { reason } => return refused(reason),
            // What its own make left half done holds nobody's work, and has no
            // files for a teardown to run in. flume host ended the git that
            // was adding it before it began anything
            // (a-launch-makes-one-place-whole-or-leaves-nothing).
            PlaceRead::Live { branch, .. } if branch == place.branch && self.half_made(place) => {
                let git = self.git(&place.repository);
                return match git.remove_half_added(&place.location) {
                    Ok(()) => self.left(place),
                    Err(words) => refused(words),
                };
            }
            PlaceRead::Live { holds, .. } if holds.any() => {
                return refused(held_words(&place.location, holds));
            }
            PlaceRead::Live { .. } => {}
        }
        let ends = Instant::now() + self.steps_bound;
        for step in steps {
            if let Some(failed) = self
                .steps(&place.location, step, false, ends)
                .into_iter()
                .find(|step| !step.passed)
            {
                return Removed::Refused {
                    step: failed.step,
                    words: failed.words,
                };
            }
        }
        // `git worktree remove` that fails once it began deleting has
        // dropped its entry of the place all the same, leaving the folder
        // with whatever it could not delete or a process wrote into it
        // meanwhile: the place is gone to git, and is refused here, what
        // stands going at a later remove as a gone place's, never in this
        // call, while the writer that made git fail may still be writing.
        // What a process wrote after a removal that passed goes now.
        let removed = self.git(&place.repository).remove_worktree(&place.location);
        match (removed, self.entry(&place.repository, &place.location)) {
            (_, Err(reason)) => refused(reason),
            (Err(words), Ok(Some(_))) => refused(words),
            (Ok(_), Ok(Some(_))) => refused(format!(
                "git still holds a worktree at {} once it removed it",
                place.location
            )),
            (Err(words), Ok(None)) => refused(format!(
                "{words}; git no longer lists {} as a worktree, and flume removes what is left of it at the next settle",
                place.location
            )),
            (Ok(_), Ok(None)) => self.left(place),
        }
    }

    /// The profile whose steps of one readiness or one teardown may run for
    /// `bound`.
    pub fn with_steps_bound(self, bound: Duration) -> GitWorktree {
        GitWorktree {
            steps_bound: bound,
            ..self
        }
    }

    /// The profile whose commands that answer may run for `bound`.
    pub fn with_answer_bound(self, bound: Duration) -> GitWorktree {
        GitWorktree {
            answer_bound: bound,
            ..self
        }
    }

    /// The repository `repository` names, its git run through the
    /// profile's child call.
    fn git(&self, repository: &str) -> Git {
        Git::at(repository, &self.calls)
    }

    /// The profile with `own` for flume's own data directory.
    pub fn with_own(self, own: &Path) -> GitWorktree {
        GitWorktree {
            own: Some(own.into()),
            ..self
        }
    }

    /// The worktree entry of `location` in `repository`'s list, if git
    /// holds one: whether its directory is there, and its lock's words;
    /// read from the repository's files in flume's own process, as `git
    /// worktree list` reads them.
    fn entry(&self, repository: &str, location: &str) -> Result<Option<Worktree>, String> {
        let wanted = canonical(Path::new(location));
        Ok(Reader::at(repository)
            .worktrees()?
            .into_iter()
            .rfind(|entry| canonical(&entry.path) == wanted))
    }

    /// Whether a make of the worktree at the location of `place` was cut off
    /// there. Only git's own lock of a worktree that it adds says so, and
    /// only while git wrote no index for it, or where each file is as its
    /// branch has it: the lock stays on one that a person repaired and works
    /// in, whose files the forced removal would throw away.
    fn half_made(&self, place: &PlaceRef) -> bool {
        let entry = self.entry(&place.repository, &place.location);
        let adding = matches!(entry, Ok(Some(entry)) if entry.lock.as_deref() == Some(ADDING));
        let index = |gitdir: PathBuf| gitdir.join("index").try_exists().unwrap_or(true);
        let clean = || {
            let status = Reader::at(&place.location).status();
            status.is_ok_and(|of| of.uncommitted.is_empty() && of.untracked.is_empty())
        };
        adding && linked(Path::new(&place.location)).is_some_and(|gitdir| !index(gitdir) || clean())
    }

    /// All that the command `words` prints in the folder `location`, run
    /// through no shell under the login environment and `env`; or why there
    /// is no text, with its last words.
    fn printed(
        &self,
        location: &str,
        words: &[String],
        input: &str,
        env: &BTreeMap<String, String>,
    ) -> Result<String, String> {
        let (program, arguments) = words.split_first().ok_or("the command names no program")?;
        // A path beside the place's files is the place's, whatever folder
        // flume runs in.
        let at = match program.contains('/') {
            true => Path::new(location).join(program),
            false => PathBuf::from(program),
        };
        // Its words name the file that the name finds, so whoever reads why it
        // failed knows which program did.
        let login = self.login.variables();
        let path = login.iter().find(|(name, _)| name == "PATH");
        let named = match (at.is_absolute(), env.get("PATH"), path) {
            (true, ..) => Some(at.clone()),
            (false, Some(path), _) | (false, None, Some((_, path))) => {
                crate::host::process::found_on(path.as_ref(), &at)
            }
            (false, None, None) => None,
        };
        let nowhere = match named {
            Some(_) => "",
            None => {
                ", since no folder of the login environment's PATH holds a program of that name"
            }
        };
        let program = named.map_or(program.clone(), |file| file.display().to_string());
        let mut command = Command::new(at);
        command
            .args(arguments)
            .current_dir(location)
            .env_clear()
            .envs(
                self.login
                    .variables()
                    .iter()
                    .map(|(name, value)| (name, value)),
            )
            .envs(env);
        let ran = crate::host::process::run_bounded_whole(command, input, self.answer_bound)
            .map_err(|error| format!("{program} could not run{nowhere}: {error}"))?;
        let why = match (ran.ended, ran.output) {
            (Bounded::Exited { success: true, .. }, Some(Ok(text))) => return Ok(text),
            (Bounded::Exited { success: true, .. }, Some(Err(why))) => why,
            (Bounded::Exited { success: true, .. }, None) => "its output was not read".into(),
            (
                Bounded::Exited {
                    code: Some(code), ..
                },
                _,
            ) => format!("it exited {code}"),
            (Bounded::Exited { code: None, .. }, _) => "a signal ended it".into(),
            (Bounded::Unanswered, _) => format!(
                "it did not end within {} s, and flume ended it",
                self.answer_bound.as_secs()
            ),
        };
        let last = tail(&ran.errors);
        Err(match last.is_empty() {
            true => format!("{program}: {why}"),
            false => format!("{program}: {why}: {last}"),
        })
    }

    /// Runs `step` in the place: whether it passed, what it printed on its
    /// output and on its errors, or why it could not run. One that still runs
    /// at `ends` is ended with the processes of its own group, and no other.
    /// A step of the place's setup is `marked` as one.
    fn run(
        &self,
        location: &str,
        step: &Step,
        marked: bool,
        ends: Instant,
    ) -> Result<(bool, String, String), String> {
        let mut command = Command::new("bash");
        command
            .arg("-c")
            .arg(&step.command)
            .current_dir(location)
            .env_clear()
            .envs(
                self.login
                    .variables()
                    .iter()
                    .map(|(name, value)| (name, value)),
            );
        if marked {
            command.env(crate::host::mark::SETUP, location);
        }
        let left = ends.saturating_duration_since(Instant::now());
        let (ran, output) = crate::host::process::run_bounded_read(command, left)
            .map_err(|error| format!("{} could not run: {error}", step.name))?;
        match ran {
            Bounded::Exited {
                success, errors, ..
            } => Ok((success, output.unwrap_or_default(), errors)),
            Bounded::Unanswered => Err(format!(
                "{} did not end within the {} s that a place's steps may run, and flume ended it",
                step.name,
                self.steps_bound.as_secs()
            )),
        }
    }

    /// Runs `step` in the place: the steps it gives, read from what it
    /// printed where it has a reading, else itself, passed or failed, with
    /// its words.
    fn steps(&self, location: &str, step: &Step, marked: bool, ends: Instant) -> Vec<ReadyStep> {
        let itself = |passed, words: &str| ReadyStep {
            step: step.name.clone(),
            passed,
            words: tail(words),
        };
        match (self.run(location, step, marked, ends), step.reading) {
            (Err(why), _) => vec![itself(false, &why)],
            (Ok((passed, stdout, stderr)), Some(reading)) => reading(passed, &stdout, &stderr),
            (Ok((passed, stdout, stderr)), None) => {
                vec![itself(passed, &format!("{stdout}{stderr}"))]
            }
        }
    }
}

/// The commit that the branch `branch` of `repository` stands at, read in
/// flume's own process, or none where no such branch stands.
pub fn branch_head(repository: &str, branch: &str) -> Option<Revision> {
    let head = Reader::at(repository).commit(&format!("refs/heads/{branch}"));
    head.ok().map(Revision::new)
}

impl GitWorktree {
    /// The commits of `branch` that keep it, those whose change its base
    /// lacks as `git cherry` judges and the merges that hold a change of their
    /// own, or none where the base holds each of them. A base that cannot be read judges nothing: the branch is kept,
    /// and no commit is named
    /// (a-branch-goes-only-when-its-base-holds-each-change-of-it).
    fn kept_for(&self, repository: &str, branch: &str, base: &str) -> Option<Vec<Revision>> {
        let base = match &self.data.base_remote {
            Some(remote) => format!("refs/remotes/{remote}/{base}"),
            None => format!("refs/heads/{base}"),
        };
        let git = self.git(repository);
        let branch = format!("refs/heads/{branch}");
        let lacking = git.cherry(&base, &branch).and_then(|mut commits| {
            commits.extend(git.merges_with_changes(&base, &branch)?);
            Ok(commits)
        });
        match lacking {
            Ok(commits) if commits.is_empty() => None,
            Ok(commits) => Some(commits.into_iter().map(Revision::new).collect()),
            Err(_) => Some(vec![]),
        }
    }

    /// What stands at the location of a place git holds no worktree for
    /// removed, the place's own folder with it, and then its group
    /// folder, `places/<id>` under flume's own data directory, once that
    /// holds no other place: the `.devenv` or `.moon` a process wrote
    /// there while `git worktree remove` deleted it, or what an earlier
    /// removal that failed left. Only a folder flume made goes, as
    /// [`foreign`] reads it, and anything else is refused, left whole
    /// (flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them).
    fn left(&self, place: &PlaceRef) -> Removed {
        let location = Path::new(&place.location);
        if let Some(words) = foreign(location, self.own.as_deref(), &place.repository) {
            return Removed::Refused {
                step: REMOVE_STEP.into(),
                words,
            };
        }
        if let Err(words) = clear(location) {
            return Removed::Refused {
                step: REMOVE_STEP.into(),
                words,
            };
        }
        self.ungrouped(location);
        Removed::Removed
    }

    /// The group folder of `location`, `places/<id>` under flume's own
    /// data directory, removed once it holds no place.
    fn ungrouped(&self, location: &Path) {
        if let (Some(own), Some(group)) = (&self.own, location.parent()) {
            if group.parent().map(canonical) == Some(canonical(&own.join("places"))) {
                // Only an empty folder goes: another place's keeps it.
                let _ = std::fs::remove_dir(group);
            }
        }
    }

    /// A standing role's checkouts made under `location`, each a worktree
    /// of its repository at `<location>/<folder>` detached at its revision,
    /// by `git worktree add --detach` with no hook run; refused where
    /// anything stands at the location, and a refused add undoing every
    /// checkout made, what stands at the location and each repository's
    /// entry, so the place is made whole or not at all
    /// (the-place-seam-makes-and-removes-a-worktree-all-or-nothing).
    pub fn make_checkouts(&self, location: &str, checkouts: &[Checkout]) -> MakeOutcome {
        if Path::new(location).symlink_metadata().is_ok() {
            return MakeOutcome::LocationExists;
        }
        for (at, checkout) in checkouts.iter().enumerate() {
            let folder = format!("{location}/{}", checkout.folder);
            let added =
                self.git(&checkout.repository)
                    .add_worktree(&folder, &checkout.revision.0, None);
            if let Err(reason) = added {
                // All or nothing: every checkout made goes, with what
                // stands at the location and git's entries of them.
                let _ = clear(Path::new(location));
                for made in &checkouts[..=at] {
                    let _ = self.git(&made.repository).prune_worktrees();
                }
                self.ungrouped(Path::new(location));
                return MakeOutcome::Refused {
                    reason: format!(
                        "the checkout of {} at {} could not be made: {reason}",
                        checkout.repository, checkout.revision.0
                    ),
                };
            }
        }
        MakeOutcome::Made
    }

    /// The checkout `checkout` moved to `revision`, detached, by `git
    /// checkout --detach` with no `--force` and no hook run: git carries a
    /// change it can and refuses a move that would overwrite one, which
    /// is kept with git's words; gone where git holds no worktree there
    /// (flume-never-commits-merges-rebases-or-lands).
    pub fn move_checkout(&self, checkout: &PlaceRef, revision: &Revision) -> Moved {
        match self.entry(&checkout.repository, &checkout.location) {
            Err(reason) => return Moved::Kept { reason },
            Ok(None) => return Moved::Gone,
            Ok(Some(entry)) if !entry.path.is_dir() => return Moved::Gone,
            Ok(Some(_)) => {}
        }
        match self.git(&checkout.location).move_checkout(&revision.0) {
            Ok(()) => Moved::Moved,
            Err(reason) => Moved::Kept { reason },
        }
    }

    /// A standing role's checkouts under `location` removed, each by `git
    /// worktree remove` with no `--force` and no teardown, then what
    /// stands at the location and its group folder once empty; or, with
    /// nothing removed, the first checkout that cannot be read or holds
    /// work, and otherwise the first git refused, with its words, nothing
    /// at the location removed while git still holds a worktree there
    /// (flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them).
    pub fn remove_checkouts(&self, location: &str, checkouts: &[Checkout]) -> Removed {
        let refused = |words: String| Removed::Refused {
            step: REMOVE_STEP.into(),
            words,
        };
        for checkout in checkouts {
            let place = PlaceRef {
                repository: checkout.repository.clone(),
                location: format!("{location}/{}", checkout.folder),
                branch: String::new(),
                base: String::new(),
                drive: "local".into(),
            };
            match self.read(&place) {
                PlaceRead::CouldNotRead { reason } => return refused(reason),
                PlaceRead::Live { holds, .. } if holds.any() => {
                    return refused(held_words(&place.location, holds))
                }
                _ => {}
            }
        }
        for checkout in checkouts {
            let folder = format!("{location}/{}", checkout.folder);
            let git = self.git(&checkout.repository);
            match self.entry(&checkout.repository, &folder) {
                Err(reason) => return refused(reason),
                Ok(None) => continue,
                Ok(Some(entry)) if !entry.path.is_dir() => {
                    let _ = git.prune_worktrees();
                    continue;
                }
                Ok(Some(_)) => {}
            }
            let removed = git.remove_worktree(&folder);
            match (removed, self.entry(&checkout.repository, &folder)) {
                (_, Err(reason)) => return refused(reason),
                (Err(words), Ok(Some(_))) => return refused(words),
                (Ok(_), Ok(Some(_))) => {
                    return refused(format!(
                        "git still holds a worktree at {folder} once it removed it"
                    ))
                }
                (_, Ok(None)) => {}
            }
        }
        if let Ok(entries) = std::fs::read_dir(location) {
            for entry in entries.flatten() {
                if let Some(gitdir) = linked(&entry.path()) {
                    return refused(format!(
                        "{} is the worktree of {}, which git still holds",
                        entry.path().display(),
                        gitdir.display()
                    ));
                }
            }
        }
        self.left(&PlaceRef {
            repository: String::new(),
            location: location.to_string(),
            branch: String::new(),
            base: String::new(),
            drive: "local".into(),
        })
    }
}

/// Why what stands at `location`, a place of `repository` git holds no
/// worktree for, is not flume's to remove, where something stands there
/// and it is not
/// (flume-removes-only-places-it-made-once-their-work-is-over-and-nothing-holds-them):
/// its folder is in no group folder directly under `own`'s `places/`, nor
/// in the repository's own `places/`, or what it holds says it is
/// another's, as [`claimed`] reads it.
fn foreign(location: &Path, own: Option<&Path>, repository: &str) -> Option<String> {
    location.symlink_metadata().ok()?;
    if !in_places(location, own, repository) {
        return Some(format!(
            "{} is in no folder flume makes places in, and flume leaves what stands there",
            location.display()
        ));
    }
    claimed(location, repository)
}

/// Whether `location` is directly in a group folder under `own`'s
/// `places/`, under any id, or directly in `repository`'s own `places/`,
/// compared as the file system resolves them.
fn in_places(location: &Path, own: Option<&Path>, repository: &str) -> bool {
    let (Some(parent), Some(_)) = (location.parent(), location.file_name()) else {
        return false;
    };
    let parent = canonical(parent);
    let flumes = own.map(|own| canonical(&own.join("places")));
    matches!((parent.parent(), flumes), (Some(group), Some(flumes)) if group == flumes)
        || parent == canonical(&Path::new(repository).join("places"))
}

/// Why what stands at `location` is another's, where its `.git` says so:
/// a `.git` folder, a repository of its own; a `.git` file naming a git
/// directory that stands, a worktree git still holds; one naming a git
/// directory outside `repository`'s own `<common>/worktrees`, another
/// repository's worktree; or a `.git` file that cannot be judged. None
/// where no `.git` stands, or where its file names the repository's own
/// worktree entry, which no longer stands, as git's failed removal
/// leaves it. A relative `gitdir:` is read against the location.
fn claimed(location: &Path, repository: &str) -> Option<String> {
    let shown = location.display();
    let dotgit = location.join(".git");
    let metadata = dotgit.symlink_metadata().ok()?;
    if metadata.is_dir() {
        return Some(format!("{shown} holds a repository of its own"));
    }
    let text = match std::fs::read_to_string(&dotgit) {
        Ok(text) => text,
        Err(error) => {
            return Some(format!(
                "the .git file at {shown} could not be read, so what stands there is kept: {error}"
            ))
        }
    };
    let Some(named) = text.lines().find_map(|line| line.strip_prefix("gitdir:")) else {
        return Some(format!(
            "the .git file at {shown} names no gitdir, so what stands there is kept"
        ));
    };
    let gitdir = location.join(named.trim());
    if gitdir.exists() {
        return Some(format!(
            "{shown} is the worktree of {}, which git still holds",
            gitdir.display()
        ));
    }
    let common = match Reader::at(repository).common_dir() {
        Ok(common) => common,
        Err(reason) => {
            return Some(format!(
                "the common git directory of {repository} could not be read, so what stands at {shown} is kept: {reason}"
            ))
        }
    };
    let entries = canonical(&Path::new(&common).join("worktrees"));
    if gitdir.parent().map(canonical) != Some(entries) {
        return Some(format!(
            "{shown} is a worktree of another repository, {}",
            gitdir.display()
        ));
    }
    None
}

/// The git directory a worktree at `location` names in its `.git` file,
/// where that directory stands, so git still holds the worktree: none
/// where `location` holds no such file, or what it names is gone. A
/// relative `gitdir:` is read against the location.
fn linked(location: &Path) -> Option<PathBuf> {
    let text = std::fs::read_to_string(location.join(".git")).ok()?;
    let gitdir = location.join(text.trim().strip_prefix("gitdir:")?.trim());
    gitdir.exists().then_some(gitdir)
}

/// `location` removed with all it holds, never following a link, each
/// folder in it made writable where a removal is refused, and removed
/// again while a process writing there races it, `CLEARS` times in all.
fn clear(location: &Path) -> Result<(), String> {
    let mut last = String::new();
    for attempt in 0..CLEARS {
        let Ok(metadata) = location.symlink_metadata() else {
            return Ok(());
        };
        if attempt > 0 {
            std::thread::sleep(Duration::from_millis(100));
            writable(location);
        }
        let removed = if metadata.is_dir() {
            std::fs::remove_dir_all(location)
        } else {
            std::fs::remove_file(location)
        };
        match removed {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => last = error.to_string(),
        }
    }
    Err(format!(
        "what stands at {} could not be removed: {last}",
        location.display()
    ))
}

/// Every folder at and under `path` given its owner's write, read and
/// search, never through a link.
fn writable(path: &Path) {
    let Ok(metadata) = path.symlink_metadata() else {
        return;
    };
    if !metadata.is_dir() {
        return;
    }
    let mut permissions = metadata.permissions();
    if permissions.mode() & 0o700 != 0o700 {
        permissions.set_mode(permissions.mode() | 0o700);
        let _ = std::fs::set_permissions(path, permissions);
    }
    if let Ok(entries) = std::fs::read_dir(path) {
        for entry in entries.flatten() {
            writable(&entry.path());
        }
    }
}

/// The words of what the worktree at `location` holds that keeps it.
fn held_words(location: &str, holds: Holds) -> String {
    let mut words = vec![];
    if !holds.uncommitted.is_empty() {
        words.push(format!("uncommitted: {}", holds.uncommitted.join(", ")));
    }
    if !holds.untracked.is_empty() {
        words.push(format!(
            "neither committed nor ignored: {}",
            holds.untracked.join(", ")
        ));
    }
    if let Some(lock) = holds.lock {
        words.push(format!("locked: {lock}"));
    }
    format!("{location} holds work: {}", words.join("; "))
}

/// `path` as the file system resolves it, its parent where it does not
/// exist yet.
fn canonical(path: &Path) -> PathBuf {
    if let Ok(path) = path.canonicalize() {
        return path;
    }
    match (path.parent(), path.file_name()) {
        (Some(parent), Some(name)) => canonical(parent).join(name),
        _ => path.to_path_buf(),
    }
}

/// The words of the lock that git holds on a worktree while it adds it.
const ADDING: &str = "initializing";

impl Place for GitWorktree {
    fn stands(&self, location: &str) -> bool {
        Path::new(location).symlink_metadata().is_ok()
    }

    /// The branch's own command is named only where the base holds each change
    /// of it.
    fn cut_off(&self, place: &PlaceRef) -> Option<String> {
        let (repository, branch) = (&place.repository, &place.branch);
        if !self.half_made(place) {
            return None;
        }
        let at = quote(repository);
        let remove = format!(
            "`git -C {at} worktree remove -f -f {}`",
            quote(&place.location)
        );
        let clears = match branch_head(repository, branch) {
            None => format!("{remove} clears it"),
            Some(_) if self.kept_for(repository, branch, &place.base).is_some() => format!(
                "{remove} clears it, and the branch {branch} holds changes that {} lacks",
                place.base
            ),
            Some(_) => format!(
                "{remove} and then `git -C {at} branch -D {}` clear it",
                quote(branch)
            ),
        };
        Some(format!(
            "a make of a worktree was cut off there, and what it left keeps the name taken: once no git still adds it, {clears}"
        ))
    }

    fn location(&self, repository: &str, place: &str) -> Result<String, String> {
        location(repository, place, self.own.as_deref())
    }

    fn make(
        &self,
        repository: &str,
        revision: &Revision,
        branch: &str,
        location: &str,
    ) -> MakeOutcome {
        let git = self.git(repository);
        let reader = Reader::at(repository);
        let reference = format!("refs/heads/{branch}");
        if reader.commit(&reference).is_ok() {
            return MakeOutcome::BranchExists;
        }
        if Path::new(location).symlink_metadata().is_ok() {
            return MakeOutcome::LocationExists;
        }
        match git.add_worktree(location, &revision.0, Some(branch)) {
            Ok(()) => MakeOutcome::Made,
            Err(reason) => {
                // All or nothing: what the refused add left is undone. A
                // folder that git holds no worktree at is somebody else's.
                if matches!(self.entry(repository, location), Ok(Some(_))) {
                    let _ = std::fs::remove_dir_all(location);
                }
                let _ = git.prune_worktrees();
                // A branch at another commit is somebody else's.
                if reader.commit(&reference).is_ok_and(|at| at == revision.0) {
                    let _ = git.delete_branch(branch);
                }
                MakeOutcome::Refused { reason }
            }
        }
    }

    fn take_up(&self, repository: &str, branch: &str, head: &Revision, location: &str) -> TakenUp {
        let reference = format!("refs/heads/{branch}");
        match Reader::at(repository).commit(&reference) {
            Ok(standing) if standing == head.0 => {}
            Ok(standing) => {
                return TakenUp::NotAt {
                    head: Some(Revision::new(standing)),
                }
            }
            Err(_) => return TakenUp::NotAt { head: None },
        }
        if Path::new(location).symlink_metadata().is_ok() {
            return TakenUp::LocationExists;
        }
        let git = self.git(repository);
        // All or nothing: what a refused add, or one whose worktree is not
        // on the branch at its head, left at the location goes with git's
        // entry of it, and the branch stays where it stood.
        let undone = |reason: String| {
            let _ = clear(Path::new(location));
            let _ = git.prune_worktrees();
            self.ungrouped(Path::new(location));
            TakenUp::Refused { reason }
        };
        if let Err(reason) = git.add_worktree_on(location, branch) {
            return undone(reason);
        }
        match Reader::at(location).status() {
            Ok(status) if status.branch == branch && status.head == head.0 => TakenUp::Made,
            Ok(status) => undone(format!(
                "the worktree at {location} stood on {} at {} once added, not on {branch} at {head}",
                status.branch, status.head
            )),
            Err(reason) => undone(reason),
        }
    }

    /// git's own rename, which takes the branch's head as it stands, so a
    /// commit made on it meanwhile goes with it, and refuses a name that is
    /// taken.
    fn set_aside(&self, repository: &str, branch: &str, to: &str) -> Result<Revision, String> {
        self.git(repository).rename_branch(branch, to)?;
        branch_head(repository, to)
            .ok_or_else(|| format!("the head of {to} could not be read once {branch} was moved"))
    }

    /// The steps the resolver handed, built for `revision`, the revision
    /// the place's launch read
    /// (a-place-is-made-ready-only-by-its-merge-queues-equipping).
    fn ready(&self, place: &PlaceRef, _revision: &Revision) -> Readiness {
        let mut readiness = Readiness::default();
        // The services spare flume host's children, so a stop leaves the steps
        // of a setup running: they end before it is repeated.
        if let HoldEnded::Left { words } = crate::host::hold::end_setup(&place.location) {
            readiness.steps.push(ReadyStep {
                step: "setup".into(),
                passed: false,
                words: format!("an earlier setup of the place still runs: {words}"),
            });
            return readiness;
        }
        let ends = Instant::now() + self.steps_bound;
        for step in &self.data.readiness {
            let ran = self.steps(&place.location, step, true, ends);
            readiness.steps.extend(ran);
            if readiness.failed().is_some() {
                break;
            }
        }
        readiness
    }

    fn answer(
        &self,
        place: &PlaceRef,
        words: &[String],
        input: &str,
        env: &BTreeMap<String, String>,
    ) -> Answered {
        match self.printed(&place.location, words, input, env) {
            Ok(text) => Answered::Printed { text },
            Err(why) => Answered::Not { why },
        }
    }

    fn read(&self, place: &PlaceRef) -> PlaceRead {
        let entry = match self.entry(&place.repository, &place.location) {
            Ok(entry) => entry,
            Err(reason) => return PlaceRead::CouldNotRead { reason },
        };
        let Some(entry) = entry.filter(|entry| entry.path.is_dir()) else {
            return PlaceRead::Gone;
        };
        let status = match Reader::at(&place.location).status() {
            Ok(status) => status,
            Err(reason) => return PlaceRead::CouldNotRead { reason },
        };
        PlaceRead::Live {
            branch: status.branch,
            head: Revision::new(status.head),
            holds: Holds {
                uncommitted: status.uncommitted,
                untracked: status.untracked,
                lock: entry.lock,
            },
        }
    }

    fn remove(&self, place: &PlaceRef) -> Removed {
        self.taken_down(place, &self.data.teardown)
    }

    fn let_go(&self, place: &PlaceRef) -> Removed {
        self.taken_down(place, &self.data.lets_go)
    }

    fn remove_branch(
        &self,
        repository: &str,
        branch: &str,
        base: &str,
        ended_at: Option<&Revision>,
    ) -> BranchRemoved {
        let git = self.git(repository);
        let Some(head) = branch_head(repository, branch) else {
            return BranchRemoved::Gone;
        };
        // A branch git refuses to delete, as one checked out in a worktree,
        // stays, given with git's words. One that somebody else deleted
        // meanwhile is gone.
        let delete = || match git.delete_branch(branch) {
            Ok(()) => BranchRemoved::Removed,
            Err(_) if branch_head(repository, branch).is_none() => BranchRemoved::Gone,
            Err(reason) => BranchRemoved::Refused { reason },
        };
        // A branch at the commit its work ended at holds nothing left to
        // do, so its commits are not judged
        // (a-branch-goes-only-when-its-base-holds-each-change-of-it).
        if ended_at == Some(&head) {
            return delete();
        }
        match self.kept_for(repository, branch, base) {
            Some(commits) => BranchRemoved::Kept { commits },
            None => delete(),
        }
    }

    fn unmerged_head(&self, repository: &str, branch: &str, base: &str) -> Option<Revision> {
        let head = branch_head(repository, branch)?;
        self.kept_for(repository, branch, base).map(|_| head)
    }

    fn make_checkouts(&self, location: &str, checkouts: &[Checkout]) -> MakeOutcome {
        GitWorktree::make_checkouts(self, location, checkouts)
    }

    fn move_checkout(&self, checkout: &PlaceRef, revision: &Revision) -> Moved {
        GitWorktree::move_checkout(self, checkout, revision)
    }

    fn remove_checkouts(&self, location: &str, checkouts: &[Checkout]) -> Removed {
        GitWorktree::remove_checkouts(self, location, checkouts)
    }
}
