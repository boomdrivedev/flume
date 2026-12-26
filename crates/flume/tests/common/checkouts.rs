//! The scratch host the main checkouts' tests keep on: a home, flume's
//! roots of clones and of main checkouts, an account's `host.toml`
//! registering the repositories to each drive, the host's own `host.toml`
//! where a test asks for the workspaces, and origins standing in for
//! GitHub, each with the host's clone of it, made as the host's fetcher
//! makes one: bare, fetching `+refs/heads/*:refs/remotes/origin/*`, its
//! `origin/HEAD` set. Each fetch that stands in for the host's fetcher's
//! goes through [`super::fetch`], which the fence lists. Every git a test
//! makes runs isolated (`super::isolate`).

use super::{fetch, git, Scratch};
use flume::git::ChildCall;
use flume::host::checkouts::{self, Keeping, Memory, Outcome};
use std::cell::RefCell;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

/// The lines flume host's keeper said, in order, as it says them.
#[derive(Clone, Default)]
pub struct Said(Arc<Mutex<Vec<String>>>);

impl Said {
    /// Each line said so far.
    pub fn lines(&self) -> Vec<String> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Waits until `count` lines are said, letting the runtime run, and
    /// gives them; the test fails once 30 seconds of real time pass.
    pub async fn wait_for(&self, count: usize) -> Vec<String> {
        until(|| self.lines().len() >= count, &format!("{count} lines")).await;
        self.lines()
    }
}

/// Waits until `done` holds, letting the runtime run, so that a paused
/// clock is never advanced by the wait; the test fails, naming `what`,
/// once 30 seconds of real time pass.
pub async fn until(done: impl Fn() -> bool, what: &str) {
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    while !done() {
        assert!(
            std::time::Instant::now() < deadline,
            "flume host's keeper gave no {what} within 30 seconds"
        );
        tokio::task::yield_now().await;
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// What a keep keeps: each drive by its name, with its addresses, in
/// order; the root of the main checkouts under the home; and whether the
/// host's own `host.toml` asks for the workspaces.
#[derive(Clone, Debug)]
pub struct Config {
    drives: Vec<(String, Vec<String>)>,
    root: String,
    asks: bool,
}

impl Config {
    /// The same, asking for the workspaces.
    pub fn asking(mut self) -> Config {
        self.asks = true;
        self
    }

    /// The same, its root of main checkouts `~/<root>`.
    pub fn under(mut self, root: &str) -> Config {
        self.root = root.to_string();
        self
    }
}

/// Keeping `addresses`, in order, in the drive `home`, under `~/Code`.
pub fn keeping(addresses: &[&str]) -> Config {
    drives(&[("home", addresses)])
}

/// Keeping each of `drives`, by its name, with its addresses, in order,
/// under `~/Code`; with none, the account keeps no drive.
pub fn drives(drives: &[(&str, &[&str])]) -> Config {
    Config {
        drives: drives
            .iter()
            .map(|(drive, addresses)| {
                (
                    drive.to_string(),
                    addresses
                        .iter()
                        .map(|address| address.to_string())
                        .collect(),
                )
            })
            .collect(),
        root: "Code".to_string(),
        asks: false,
    }
}

/// An account's `host.toml` naming each of `drives` by the id
/// `drv-<name>` and its name, and registering to each its addresses.
pub fn account<D: AsRef<str>, A: AsRef<str>>(drives: &[(D, Vec<A>)]) -> String {
    let names: Vec<String> = drives
        .iter()
        .map(|(name, _)| {
            let name = name.as_ref();
            format!("{{ id = \"drv-{name}\", name = \"{name}\" }}")
        })
        .collect();
    let mut text = format!(
        "format = \"weir-attachment/1\"\n\
         host_id = \"hst-0123456789abcdef0123456789abcdef\"\n\
         account_id = \"own\"\n\
         cloud_origin = \"https://cloud.example\"\n\
         drives = [{}]\n",
        names.join(", ")
    );
    if !drives.is_empty() {
        text.push_str("\n[registered_repositories]\n");
        for (name, addresses) in drives {
            let addresses: Vec<String> = addresses
                .iter()
                .map(|address| format!("{:?}", address.as_ref()))
                .collect();
            text.push_str(&format!(
                "drv-{} = [{}]\n",
                name.as_ref(),
                addresses.join(", ")
            ));
        }
    }
    text
}

/// A scratch host, removed when dropped.
pub struct Host {
    scratch: Scratch,
    /// `HOME`, which the root of main checkouts lies under.
    pub home: PathBuf,
    /// The origins, `<owner>/<name>.git` for each, standing in for GitHub.
    pub forge: PathBuf,
    calls: ChildCall,
    memory: RefCell<Memory>,
}

impl Host {
    pub fn new() -> Host {
        let scratch = Scratch::new("checkouts");
        let home = scratch.path("home");
        let forge = scratch.path("forge");
        std::fs::create_dir_all(&home).expect("the scratch home");
        std::fs::create_dir_all(&forge).expect("the scratch forge");
        let calls = super::direct(&scratch.path("state"));
        Host {
            scratch,
            home,
            forge,
            calls,
            memory: RefCell::default(),
        }
    }

    /// The scratch folder, which holds the home and the forge.
    pub fn root(&self) -> &Path {
        &self.scratch.root
    }

    /// The root of the host's clones, `[host] clones`.
    pub fn data(&self) -> PathBuf {
        self.home.join(".local/share/boomdrive/repositories")
    }

    /// The folder of `address`'s clone, `<clones>/<owner>/<name>`.
    pub fn container(&self, address: &str) -> PathBuf {
        self.data().join(address)
    }

    /// The bare clone of `address`, `<container>/<name>.git`.
    pub fn clone_of(&self, address: &str) -> PathBuf {
        let name = address.rsplit('/').next().expect("a name");
        self.container(address).join(format!("{name}.git"))
    }

    /// The accounts' folder, beside which the host's own `host.toml` lies.
    pub fn accounts(&self) -> PathBuf {
        self.home.join(".config/flume/accounts")
    }

    /// The child call of the host's git.
    pub fn calls(&self) -> ChildCall {
        self.calls.clone()
    }

    /// Writes `config`'s files: the account `own`'s `host.toml`, as
    /// [`account`] writes it, and the host's own `host.toml`, asking for
    /// the workspaces where it asks.
    pub fn configure(&self, config: &Config) {
        let text = account(&config.drives);
        self.write_account("own", &text);
        let host = self.home.join(".config/flume/host.toml");
        std::fs::write(
            host,
            format!(
                "format = \"weir-host-drives/1\"\n[workspaces]\nvscode = {}\n",
                config.asks
            ),
        )
        .expect("the host's own host.toml");
    }

    /// Writes `text` as the `host.toml` of `account`.
    pub fn write_account(&self, account: &str, text: &str) {
        let file = self.accounts().join(account).join("host.toml");
        std::fs::create_dir_all(file.parent().expect("its folder")).expect("its folder");
        std::fs::write(file, text).expect("host.toml written");
    }

    /// What a keep of `config` keeps by: both roots named.
    pub fn keeping(&self, config: &Config) -> Keeping {
        Keeping {
            calls: self.calls(),
            clones: Some(self.data()),
            main_checkouts: Some(self.home.join(&config.root)),
            accounts: self.accounts(),
        }
    }

    /// One keep of `config`, its files written first: its outcome and the
    /// lines it said. What the keeper holds between keeps is the host's.
    pub fn keep(&self, config: &Config) -> (Outcome, Vec<String>) {
        self.configure(config);
        self.keep_by(&self.keeping(config))
    }

    /// One keep by `keeping`, the files as they stand.
    pub fn keep_by(&self, keeping: &Keeping) -> (Outcome, Vec<String>) {
        let mut lines = Vec::new();
        let outcome = checkouts::keep(
            keeping,
            &mut self.memory.borrow_mut(),
            &AtomicBool::new(false),
            &mut |line| lines.push(line),
        );
        (outcome, lines)
    }

    /// Runs `test` on a runtime whose clock is paused, with flume host's
    /// keeper of the main checkouts started on its tasks over `config`, its
    /// files written first, each line it says given to `test`'s [`Said`];
    /// the tasks stopped once `test` ends.
    pub fn with_keeper<F, Fut>(&self, config: &Config, test: F)
    where
        F: FnOnce(Said) -> Fut,
        Fut: Future<Output = ()>,
    {
        self.configure(config);
        let keeping = self.keeping(config);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .start_paused(true)
            .build()
            .expect("a runtime");
        runtime.block_on(async {
            let tasks = weir_resident::tasks::Tasks::new();
            let said = Said::default();
            let heard = said.clone();
            flume::host::keep_checkouts(
                &tasks,
                Arc::new(move || Ok(keeping.clone())),
                Arc::new(move |line: &str| {
                    heard
                        .0
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(line.to_string())
                }),
            );
            test(said).await;
            super::stopped(&tasks).await;
        });
    }

    /// git's output from `args` in `dir`, trimmed; panics with git's words
    /// where it fails.
    pub fn git(&self, dir: &Path, args: &[&str]) -> String {
        git(dir, args)
    }

    /// Whether git answers yes to `args` in `dir`.
    pub fn holds(&self, dir: &Path, args: &[&str]) -> bool {
        super::isolate();
        Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .expect("git runs")
            .status
            .success()
    }

    /// The host's fetch of `address`'s clone, as its fetcher fetches it:
    /// every branch of origin to `refs/remotes/origin/`, pruned, its
    /// `origin/HEAD` set where it is unset.
    pub fn fetch(&self, address: &str) {
        fetch(
            &self.clone_of(address),
            &["-c", "remote.origin.followRemoteHEAD=create"],
            &["--quiet", "--prune", "origin"],
        );
    }

    /// Guards `branch` in the bare clone `bare` as a merge queue's
    /// protection guards a branch it keeps, by a stand-in
    /// `reference-transaction` hook: it refuses every write that moves or
    /// deletes the branch where it stands, and, where `creations`, every
    /// write that makes it too. Each write it refuses is a line of the
    /// file it gives, `<old> <new> <ref>`, which it makes empty.
    pub fn guard(&self, bare: &Path, branch: &str, creations: bool) -> PathBuf {
        let refused = self.root().join(format!("refused-{branch}"));
        std::fs::write(&refused, "").expect("the guard's file");
        let stands = if creations {
            ""
        } else {
            "  git rev-parse --verify --quiet \"$name\" >/dev/null || continue\n"
        };
        let hook = bare.join("hooks/reference-transaction");
        std::fs::create_dir_all(hook.parent().expect("the hooks folder"))
            .expect("the hooks folder");
        std::fs::write(
            &hook,
            format!(
                "#!/bin/sh\n\
                 [ \"$1\" = prepared ] || exit 0\n\
                 refused=0\n\
                 while read -r old new name; do\n\
                 \x20 [ \"$name\" = refs/heads/{branch} ] || continue\n\
                 {stands}\
                 \x20 echo \"$old $new $name\" >> '{}'\n\
                 \x20 refused=1\n\
                 done\n\
                 [ $refused = 0 ] || echo 'refs/heads/{branch} is guarded' >&2\n\
                 exit $refused\n",
                refused.display()
            ),
        )
        .expect("the hook written");
        let mut permissions = std::fs::metadata(&hook)
            .expect("the hook's metadata")
            .permissions();
        std::os::unix::fs::PermissionsExt::set_mode(&mut permissions, 0o755);
        std::fs::set_permissions(&hook, permissions).expect("the hook made runnable");
        refused
    }

    /// A repository on the forge at `address`, `owner/name`, with a first
    /// commit on `main`, and the host's clone of it.
    pub fn origin(&self, address: &str) -> Origin<'_> {
        let origin = self.bare_origin(address);
        origin.commit("main", "README", "a scratch repository\n");
        self.cloned(&origin);
        origin
    }

    /// A repository on the forge at `address` with no commit, its HEAD
    /// naming `main`, and the host's clone of it, which names no default
    /// branch.
    pub fn empty_origin(&self, address: &str) -> Origin<'_> {
        let origin = self.bare_origin(address);
        self.cloned(&origin);
        origin
    }

    /// The host's clone of `origin`, made as the host's fetcher makes one:
    /// a bare repository whose `origin` is the forge's, fetched once.
    fn cloned(&self, origin: &Origin<'_>) {
        let bare = self.clone_of(&origin.address);
        std::fs::create_dir_all(&bare).expect("the clone's folder");
        git(
            &bare,
            &["init", "--quiet", "--bare", "--initial-branch=main"],
        );
        git(
            &bare,
            &["remote", "add", "origin", &origin.bare.to_string_lossy()],
        );
        self.fetch(&origin.address);
    }

    /// A bare repository on the forge at `address`, with no commit, and a
    /// clone of it outside the forge that the helpers commit in.
    fn bare_origin(&self, address: &str) -> Origin<'_> {
        let bare = self.forge.join(format!("{address}.git"));
        let work = self.scratch.path("work").join(address);
        for dir in [&bare, &work] {
            std::fs::create_dir_all(dir.parent().expect("an owner's folder"))
                .expect("the owner's folder");
        }
        git(
            self.root(),
            &[
                "init",
                "--quiet",
                "--bare",
                "--initial-branch=main",
                &bare.to_string_lossy(),
            ],
        );
        git(
            self.root(),
            &[
                "clone",
                "--quiet",
                &bare.to_string_lossy(),
                &work.to_string_lossy(),
            ],
        );
        Origin {
            host: self,
            address: address.to_string(),
            bare,
            work,
        }
    }
}

/// A repository on the scratch forge.
pub struct Origin<'a> {
    host: &'a Host,
    /// Its address, `owner/name`.
    pub address: String,
    /// The bare repository, `<forge>/<owner>/<name>.git`.
    pub bare: PathBuf,
    /// A clone outside the forge that the helpers commit in and push
    /// from, as someone pushing to GitHub would.
    work: PathBuf,
}

impl Origin<'_> {
    /// Writes `text` at `file` in a commit on `branch`, from the branch's
    /// tip on the forge, else from `main`'s, else from nothing, pushes it,
    /// and gives the commit. The host's clone does not see it until it is
    /// fetched.
    pub fn commit(&self, branch: &str, file: &str, text: &str) -> String {
        let work = &self.work;
        fetch(work, &[], &["--quiet", "--prune", "origin"]);
        let from = [branch, "main"]
            .into_iter()
            .map(|from| format!("refs/remotes/origin/{from}"))
            .find(|from| {
                self.host
                    .holds(work, &["rev-parse", "--verify", "--quiet", from])
            });
        match from {
            Some(from) => git(
                work,
                &["switch", "--quiet", "--force-create", branch, &from],
            ),
            None => git(work, &["switch", "--quiet", "--orphan", branch]),
        };
        let path = work.join(file);
        std::fs::create_dir_all(path.parent().expect("the file's folder"))
            .expect("the file's folder");
        std::fs::write(&path, text).expect("the file written");
        git(work, &["add", "--all"]);
        git(
            work,
            &["commit", "--quiet", "-m", &format!("{file} on {branch}")],
        );
        git(work, &["push", "--quiet", "origin", branch]);
        git(work, &["rev-parse", "HEAD"])
    }

    /// A commit as [`Origin::commit`] makes it, landed: the host's clone
    /// fetched after it, as the host's fetcher fetches after a landing.
    pub fn land(&self, branch: &str, file: &str, text: &str) -> String {
        let commit = self.commit(branch, file, text);
        self.host.fetch(&self.address);
        commit
    }

    /// The commit `branch` names on the forge.
    pub fn tip(&self, branch: &str) -> String {
        git(&self.bare, &["rev-parse", &format!("refs/heads/{branch}")])
    }

    /// Points the forge's HEAD, its default branch, at `branch`.
    pub fn point_head(&self, branch: &str) {
        git(
            &self.bare,
            &["symbolic-ref", "HEAD", &format!("refs/heads/{branch}")],
        );
    }
}
