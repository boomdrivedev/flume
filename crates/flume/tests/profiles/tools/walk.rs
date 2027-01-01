//! A walkthrough's host: flume's built binary under the printed command, on a
//! scratch repository bound to `git-worktree`, `openspec` and `sluice`, its
//! base landing on a local bare remote, and the stand-in for Claude Code
//! first on `PATH` as `claude`. Its agents are signed in by a pool of one
//! account, whose `CLAUDE_CONFIG_DIR` is a scratch folder and whose
//! `CLAUDE_CODE_OAUTH_TOKEN` is a word of the walk's own. The stand-in keeps
//! that word from its hooks, as the release does, and sends it nowhere
//! (accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one). For the
//! check-live layer, there is no stand-in, and the host's terminal and
//! account are as its configuration names them. A test of the merge queue may
//! put a stand-in for sluice host between flume and the pinned sluice's: one
//! that answers the first submit decided, or each submit a pull request that
//! waits for the test to take it in. With the stand-in, and on a tools walk whose
//! test writes its own agent program, the host user's login shell is the
//! walk's own, which gives the walk's `PATH`. So a place's steps, sluice's
//! equip and release, run the sluice the tree pins and never the host's
//! (tools-at-their-pinned-versions). They run it through a `sluice` of the
//! walk's that gives it the walk's state folder and user scratch, which a
//! place's steps' login environment does not carry. Every sluice keeps its
//! state in the walk's home and its scratch, and its host process's socket in
//! the test's scratch, which the gate's sandbox lets it write
//! (a-check-finds-room-in-its-places-scratch-or-fails-naming-what-lacked-it).
//! Every process the walkthrough starts, flume, sluice, git and the stand-in,
//! runs in the scratch home with no multiplexer's session, no flume, sluice
//! or Claude Code session of the caller's, no credential and no forge: the
//! remote is a directory, and sluice's checkouts keep their scratch in the
//! walkthrough's own folder. A walkthrough may run under the pinned herdr
//! instead: its agents in panes of flume's own herdr session, started
//! headless on the walkthrough's scratch home, which it keeps behind a short
//! link so the sockets of its sessions fit, each start of the stand-in acting
//! its own script, and its sessions' servers stopped when it ends; and a test
//! may start a herdr server of its own, on a scratch socket and home, to run
//! the stand-in in one of its panes. Every herdr call a test makes is bounded
//! (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound).
//! A walkthrough may run a stream under the pinned Rex instead: its agents in
//! blocks of the Rex server flume's Rex profile starts for the stream's
//! session under flume's state, which it keeps behind a short link so the
//! servers' sockets fit, each start of the stand-in acting its own script,
//! and every Rex server under that state stopped when it ends, every Rex call
//! it makes bounded.

use crate::common::resident;
use crate::common::*;
use serde_json::{json, Value};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// The stand-in's account's `CLAUDE_CODE_OAUTH_TOKEN`: no token of any
/// account's, only a word for the stand-in to keep from its hooks.
pub const STAND_IN_TOKEN: &str = "stand-in-token";

/// The gate: the check waits while the walk holds it, `hold` standing
/// in the walk's scratch, looking every 100 milliseconds for at most 120
/// seconds, and then fails, with its words, while the tree holds
/// `broken`.
fn check(hold: &Path) -> String {
    format!(
        "i=0\nwhile [ -e '{}' ] && [ \"$i\" -lt 1200 ]; do sleep 0.1; i=$((i + 1)); done\n\
         if [ -e broken ]; then\n  echo 'the parser test failed: broken is in the tree' >&2\n  exit 1\nfi\n",
        hold.display()
    )
}

/// The file in a walk's scratch that holds its check while it stands.
const HOLD: &str = "hold";

/// The folder in a walk's scratch of the merge queue's plugin.
const QUEUE_PLUGIN: &str = "plugins/sluice";

/// The folder of the plugin that gives a repository's rules, in the scratch
/// folder, for a walk whose repository names it.
const RULES_PLUGIN: &str = "plugins/boom";

/// sluice's policy: main gated by the check and landed on `origin`.
const POLICY: &str =
    "[tests]\nrunner = \"command\"\ncommand = \"sh check.sh\"\n\n[branches.main]\nremote = \"origin\"\n";

/// The repository's binding: a profile for the place, the change and the
/// merge queue (each-seam-is-bound-by-naming-one-profile-and-none-is-guessed).
pub const BINDING: &str =
    "[profiles]\nplace = \"git-worktree\"\nchange = \"openspec\"\nmerge_queue = \"sluice\"\n";

/// The variables of a caller's session that no process of a walkthrough
/// carries.
fn a_callers(name: &str) -> bool {
    [
        "HERDR_",
        "REX_",
        "TMUX",
        "ZELLIJ",
        "SLUICE_",
        "FLUME_",
        "BOOM_",
        "CLAUDE",
        "STAND_IN_",
    ]
    .iter()
    .any(|prefix| name.starts_with(prefix))
}

/// The variable naming the folder that stands for the host user's own,
/// under which the pinned sluice keeps a checkout's scratch rather than
/// under `/tmp/sluice-<uid>`, which the gate's sandbox refuses a process
/// a check starts. sluice's own tests name theirs by it.
pub const USER_SCRATCH: &str = "SLUICE_USER_SCRATCH";

/// The socket the pinned sluice's host process binds in the folder that
/// stands for the host user's own, named by a digest of its state folder.
const HOST_SOCKET: &str = "sluice/host-0123456789.sock";

/// The short links [`user_scratch`] has made, by the scratch each leads
/// to, so every command of one test reaches one host process.
static USER_LINKS: std::sync::Mutex<Vec<(PathBuf, PathBuf)>> = std::sync::Mutex::new(Vec::new());

/// The test's own folder for the scratch of the checkouts sluice makes
/// for `repository`, and for the socket of its state folder's host
/// process: the scratch's `sluice`, through a short link to the scratch
/// where the socket would not fit beneath it, as a run whose temporary
/// folder is long needs, `cargo test` by hand on macOS among them. When no
/// link holds it, the test fails and names what lacked room
/// (a-check-finds-room-in-its-places-scratch-or-fails-naming-what-lacked-it).
pub fn user_scratch(repository: &Repository) -> PathBuf {
    // SAFETY: an address of all zeros is a valid `sockaddr_un`.
    let address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    let root = &repository.scratch.root;
    if root.join(HOST_SOCKET).as_os_str().len() < address.sun_path.len() {
        return root.join("sluice");
    }
    let mut links = USER_LINKS.lock().unwrap_or_else(|e| e.into_inner());
    let link = match links.iter().find(|(to, _)| to == root) {
        Some((_, link)) => link.clone(),
        None => {
            let link = short_link(root, HOST_SOCKET);
            links.push((root.clone(), link.clone()));
            link
        }
    };
    link.join("sluice")
}

/// The short link [`user_scratch`] made for `repository`, removed.
pub fn unlink_user_scratch(repository: &Repository) {
    let mut links = USER_LINKS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(at) = links
        .iter()
        .position(|(to, _)| *to == repository.scratch.root)
    {
        let (_, link) = links.remove(at);
        let _ = std::fs::remove_file(link);
    }
}

/// The stand-in's run: what it printed and how it ended.
pub struct Ran {
    pub out: String,
    pub code: i32,
}

/// What the session hook of the merge queue's plugin tells each session.
pub const PLUGIN_SPOKE: &str = "the merge queue's plugin spoke";

/// What the session hook of the plugin that gives the rules tells each
/// session that has it.
pub const RULES_SPOKE: &str = "the plugin of the rules spoke";

/// The merge queue's plugin written at `folder`, with two skills. A
/// launched session starts with it, since the repository binds the merge
/// queue (a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name).
fn queue_plugin(folder: &Path) {
    let skills = ["using-sluice", "setting-up-sluice"];
    plugin(folder, "sluice", PLUGIN_SPOKE, &skills, ("", "Bash", ""));
}

/// The plugin `name` written at `folder`, with the hooks that a start needs
/// in it, one that says `spoke` at a session's start and one that refuses
/// nothing, and `skills`. The last three words are what its command at the
/// start takes after its script, the tools that its other hook takes, and
/// what that one's command takes. A start looks there for the program that
/// the release's own hooks run, and here only the scripts run.
fn plugin(
    folder: &Path,
    name: &str,
    spoke: &str,
    skills: &[&str],
    (at_start, tools, before): (&str, &str, &str),
) {
    let hook = |script: &str, words: &str| json!({ "type": "command", "command": format!("\"${{CLAUDE_PLUGIN_ROOT}}/scripts/{script}\"{words}") });
    let hooks = json!({ "hooks": {
        "SessionStart": [{ "hooks": [hook("session-context.sh", at_start)] }],
        "PreToolUse": [{ "matcher": tools, "hooks": [hook("guard.sh", before)] }],
    } });
    let spoken = json!({ "hookSpecificOutput": {
        "hookEventName": "SessionStart",
        "additionalContext": spoke,
    } });
    let skill = |name: &str| format!("---\nname: {name}\ndescription: A skill.\n---\n\nWords.\n");
    let mut files = vec![
        (
            ".claude-plugin/plugin.json".to_string(),
            json!({ "name": name, "description": "a plugin" }).to_string(),
        ),
        ("hooks/hooks.json".into(), hooks.to_string()),
        (
            "scripts/session-context.sh".into(),
            format!("#!/bin/sh\ncat >/dev/null\ncat <<'END'\n{spoken}\nEND\n"),
        ),
        (
            "scripts/guard.sh".into(),
            "#!/bin/sh\ncat >/dev/null\n".to_string(),
        ),
    ];
    files.extend(
        skills
            .iter()
            .map(|name| (format!("skills/{name}/SKILL.md"), skill(name))),
    );
    for (file, text) in files {
        let file = folder.join(file);
        std::fs::create_dir_all(file.parent().expect("a folder")).expect("the plugin's folder");
        std::fs::write(&file, text).expect("the plugin's file");
        if file.extension().is_some_and(|ext| ext == "sh") {
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o755))
                .expect("the plugin's script made runnable");
        }
    }
}

/// The file in an account's folder that its terminal's hook adds a line to
/// each time that a session runs it.
pub const TERMINALS_HOOK_RAN: &str = "hooks/ran";

/// The stand-in's account's folder `home` as a person leaves one that a
/// launched session can start under: its settings with the consent to the
/// mode that flume's kinds give, and the terminal's hook, which keeps each
/// run and tells the terminal nothing, since the stand-in shows its state by
/// its title.
fn an_accounts_home(home: &Path) {
    std::fs::create_dir_all(home.join("hooks")).expect("the account's folder");
    std::fs::write(
        home.join("settings.json"),
        "{\"skipDangerousModePermissionPrompt\": true}\n",
    )
    .expect("the account's settings");
    std::fs::write(
        home.join("hooks/herdr-agent-state.sh"),
        format!(
            "cat >/dev/null\nprintf '%s\\n' \"$1\" >> '{}'\n",
            home.join(TERMINALS_HOOK_RAN).display()
        ),
    )
    .expect("the terminal's hook");
}

/// The words of the shell line `line`, unquoted.
fn words_of(line: &str) -> Vec<String> {
    let mut words = vec![];
    let mut word: Option<String> = None;
    let mut quoted = false;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '\'' => {
                quoted = !quoted;
                word.get_or_insert_default();
            }
            '\\' if !quoted => word.get_or_insert_default().extend(chars.next()),
            c if c.is_whitespace() && !quoted => words.extend(word.take()),
            c => word.get_or_insert_default().push(c),
        }
    }
    words.extend(word);
    words
}

/// One walkthrough's host and repository.
pub struct Walk {
    pub repository: Repository,
    pub remote: PathBuf,
    home: PathBuf,
    path: String,
    /// The host user's login shell, the walk's own, with the stand-in or
    /// the test's own agent program; none for the check-live layer, whose
    /// host's own shell starts its terminal's panes.
    shell: Option<PathBuf>,
    runs: std::cell::Cell<u32>,
    /// The stand-in's account's `CLAUDE_CONFIG_DIR`, none for the
    /// check-live layer, whose configuration names its own account.
    account: Option<PathBuf>,
    /// The folder the stand-in reads each start's script from, which its
    /// account gives as `STAND_IN_SCRIPTS`, on a host under herdr.
    scripts: Option<PathBuf>,
    /// The host's flume host, served through weir-resident's kit before
    /// the walkthrough's first command, shared with each walkthrough of
    /// the same home.
    flume_host: std::cell::RefCell<Option<std::sync::Arc<flume_host::FlumeHost>>>,
    /// The pinned sluice's host process, run as `sluice daemon` as a
    /// host's service manager runs it, so flume asks its socket and starts
    /// none (flume-reads-sluices-records-on-sluice-hosts-socket).
    sluice: std::cell::RefCell<Option<std::sync::Arc<resident::Resident>>>,
    /// The folder flume's commands find sluice host's socket in where it
    /// is not sluice's own: the stand-in for sluice host on a base that
    /// takes pull requests.
    sluice_seen: std::cell::RefCell<Option<PathBuf>>,
}

impl Drop for Walk {
    fn drop(&mut self) {
        // flume host first, so it settles nothing more; then released, so
        // every run ends and the host process of the walk's state folder
        // ends with nothing in play.
        self.flume_host.borrow_mut().take();
        self.release();
        self.sluice.borrow_mut().take();
        unlink_user_scratch(&self.repository);
    }
}

impl Walk {
    /// The check held: each run of it waits until [`Walk::release`].
    pub fn hold(&self) {
        std::fs::write(self.repository.scratch.path(HOLD), "").expect("the hold");
    }

    /// The check released, so a run of it waiting ends.
    pub fn release(&self) {
        let _ = std::fs::remove_file(self.repository.scratch.path(HOLD));
    }

    /// A repository on `main` holding the binding, the gate and
    /// OpenSpec's root, pushed to its bare remote, which it tracks, and
    /// the stand-in first on `PATH` as `claude`.
    pub fn new(label: &str) -> Walk {
        Walk::made(label, true)
    }

    /// The walkthrough's repository and host with no stand-in on `PATH`:
    /// the agent program is the one the host's configuration names.
    // The check-live layer's, which the tools layer does not use.
    #[allow(dead_code)]
    pub fn without_stand_in(label: &str) -> Walk {
        Walk::made(label, false)
    }

    /// The walkthrough's repository and host with no stand-in on `PATH`,
    /// its test writing its own agent program into the walk's `bin`, and
    /// the host user's login shell the walk's own: a place's steps run the
    /// sluice the tree pins, as a walk with the stand-in's do, and never
    /// the one the host's own login shell finds
    /// (tools-at-their-pinned-versions).
    // The tools layer's, which the check-live layer does not use.
    #[allow(dead_code)]
    pub fn with_its_own_agent(label: &str) -> Walk {
        let mut walk = Walk::made(label, false);
        walk.shell = Some(login_shell(
            &walk.repository.scratch.path("login"),
            &walk.path,
            &user_scratch(&walk.repository),
        ));
        walk
    }

    fn made(label: &str, stand_in: bool) -> Walk {
        let repository = Repository::new(label);
        repository.write(".config/sluice.toml", POLICY);
        repository.write(".config/flume.toml", BINDING);
        repository.write("check.sh", &check(&repository.scratch.path(HOLD)));
        repository.write("openspec/config.yaml", "schema: spec-driven\n");
        repository.write("work.rs", "one\n");
        repository.commit("the binding, the gate and the specs' root");
        let remote = repository.bare_remote();
        repository.git(&["remote", "add", "origin", &remote.to_string_lossy()]);
        repository.fetch("origin", &[]);
        repository.git(&["branch", "--quiet", "--set-upstream-to", "origin/main"]);

        let home = repository.scratch.path("home");
        let bin = repository.scratch.path("bin");
        for dir in [&home, &bin] {
            std::fs::create_dir_all(dir).expect("the walkthrough's folder");
        }
        if stand_in {
            std::os::unix::fs::symlink(env!("CARGO_BIN_EXE_flume-stand-in"), bin.join("claude"))
                .expect("the stand-in as claude");
        }
        pinned_sluice(&bin, &user_scratch(&repository));
        let flume = Path::new(env!("CARGO_BIN_EXE_flume"))
            .parent()
            .expect("flume's folder")
            .to_path_buf();
        let path = std::env::join_paths([bin, flume].into_iter().chain(std::env::split_paths(
            &std::env::var_os("PATH").unwrap_or_default(),
        )))
        .expect("a PATH")
        .to_string_lossy()
        .into_owned();
        let shell = stand_in.then(|| {
            login_shell(
                &repository.scratch.path("login"),
                &path,
                &user_scratch(&repository),
            )
        });
        let account = stand_in.then(|| repository.scratch.path("account-1"));
        if let Some(home) = &account {
            an_accounts_home(home);
        }
        queue_plugin(&repository.scratch.path(QUEUE_PLUGIN));
        plugin(
            &repository.scratch.path(RULES_PLUGIN),
            "boom",
            RULES_SPOKE,
            &["using-boom", "proposing-claims"],
            (
                " boom hook session-start",
                "Edit|Write",
                " boom hook pre-tool-use",
            ),
        );
        let walk = Walk {
            repository,
            remote,
            home,
            path,
            shell,
            runs: std::cell::Cell::new(0),
            account,
            scripts: None,
            flume_host: std::cell::RefCell::new(None),
            sluice: std::cell::RefCell::new(None),
            sluice_seen: std::cell::RefCell::new(None),
        };
        walk.configure("");
        walk.sluice_daemon();
        walk
    }

    /// The stand-in's account's `CLAUDE_CONFIG_DIR`, where its agents
    /// keep their transcripts.
    pub fn account(&self) -> &Path {
        self.account
            .as_deref()
            .expect("a walkthrough with the stand-in")
    }

    /// The walkthrough's home at `home`: a path to the same folder, as a
    /// short link is where a socket beneath the home must fit, or another
    /// walkthrough's, so its repositories share one host.
    pub fn with_home(mut self, home: PathBuf) -> Walk {
        self.home = home;
        self.sluice.borrow_mut().take();
        self.sluice_daemon();
        self
    }

    /// The pinned sluice's host process the walkthrough runs ended at once,
    /// as a crash ends it, and waited on; its pid.
    pub fn sluice_daemon_killed(&self) -> i32 {
        let daemon = self.sluice.borrow();
        let daemon = daemon.as_ref().expect("the walkthrough's sluice daemon");
        let pid = daemon.pid() as i32;
        daemon.kill();
        pid
    }

    /// The pinned sluice's host process started again once it ended, as a
    /// host's service manager starts it; its pid. flume starts none
    /// (the-service-manager-starts-each-resident).
    pub fn sluice_daemon_started_again(&self) -> i32 {
        self.sluice.borrow_mut().take();
        self.sluice_daemon();
        let daemon = self.sluice.borrow();
        daemon
            .as_ref()
            .expect("the walkthrough's sluice daemon")
            .pid() as i32
    }

    /// The pinned sluice's host process for the walkthrough's home, as a
    /// host's service manager keeps it, shared with each walkthrough of
    /// the same home and repository.
    fn sluice_daemon(&self) {
        // One host process for each state folder: the walkthroughs that
        // share a home share the first's user scratch, where its socket is.
        static SCRATCHES: std::sync::Mutex<Vec<(PathBuf, PathBuf)>> =
            std::sync::Mutex::new(Vec::new());
        let folder = self.home.join("state/sluice");
        std::fs::create_dir_all(&folder).expect("sluice's state folder");
        let folder = folder.canonicalize().expect("sluice's state folder's path");
        let scratch = {
            let mut scratches = SCRATCHES.lock().unwrap_or_else(|e| e.into_inner());
            match scratches.iter().find(|(at, _)| *at == folder) {
                Some((_, scratch)) => scratch.clone(),
                None => {
                    let scratch = user_scratch(&self.repository);
                    scratches.push((folder.clone(), scratch.clone()));
                    scratch
                }
            }
        };
        if scratch != user_scratch(&self.repository) {
            // Every sluice of this walkthrough's, its own and its login
            // shell's, reaches the shared host process.
            *self.sluice_seen.borrow_mut() = Some(scratch.clone());
            pinned_sluice(&self.repository.scratch.path("bin"), &scratch);
            if self.shell.is_some() {
                login_shell(&self.repository.scratch.path("login"), &self.path, &scratch);
            }
        }
        let env = |name: &str| -> Option<std::ffi::OsString> {
            match name {
                "XDG_STATE_HOME" => Some(self.home.join("state").into()),
                "HOME" => Some(self.home.clone().into()),
                USER_SCRATCH => Some(scratch.clone().into()),
                _ => None,
            }
        };
        let socket = flume::profiles::merge_queue::sluice::subscription::socket_from(env)
            .expect("the pinned sluice's socket");
        let key = folder.clone();
        let started = resident::shared_until(
            &key,
            || {
                let mut command = self.command("sluice", &self.repository.dir);
                command.arg("daemon").env(USER_SCRATCH, &scratch);
                command
            },
            key.join("host"),
            &socket,
        );
        *self.sluice.borrow_mut() = Some(started);
    }

    /// The walkthrough's home, its configuration under `config/flume`.
    pub fn home(&self) -> &Path {
        &self.home
    }

    /// The `PATH` the walk's login shell gives: the folder of its
    /// [`login_sluice`], then the walkthrough's.
    pub fn login_path(&self) -> String {
        login_path(&self.repository.scratch.path("login"), &self.path)
    }

    /// The host user's login shell, the walk's own, which gives the walk's
    /// `PATH` to what a launch runs for a place.
    pub fn login_shell(&self) -> &Path {
        self.shell
            .as_deref()
            .expect("a walkthrough with a login shell of its own")
    }

    /// The host's configuration, `[host]` and beside it, with the
    /// stand-in's pool of one account, which the `default` stream takes
    /// its accounts from
    /// (accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one).
    pub fn configure(&self, text: &str) {
        let mut text = text.to_string();
        if let Some(account) = &self.account {
            text.push_str(&format!(
                "\n[streams.default]\npool = \"stand-in\"\n\n[pools.stand-in]\nstrategy = \"fill-first\"\naccounts = [{}]\n",
                self.stand_in_account("stand-in-1", account)
            ));
        }
        self.configure_whole(&text);
    }

    /// The host's configuration folder, `$XDG_CONFIG_HOME/flume`, which
    /// holds `config.toml` and `sources/`.
    pub fn config_dir(&self) -> PathBuf {
        self.home.join("config/flume")
    }

    /// The stand-in's account `name` as a pool's `accounts` lists it: its
    /// program `claude`, its `CLAUDE_CONFIG_DIR` the folder `home` and its
    /// `CLAUDE_CODE_OAUTH_TOKEN` the walk's word, and, on a host under
    /// herdr, `STAND_IN_SCRIPTS` the walk's folder of scripts
    /// (accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one).
    pub fn stand_in_account(&self, name: &str, home: &Path) -> String {
        let scripts = self
            .scripts
            .as_ref()
            .map(|dir| format!(", STAND_IN_SCRIPTS = {:?}", dir.display().to_string()))
            .unwrap_or_default();
        format!(
            "{{ name = {name:?}, program = \"claude\", env = {{ CLAUDE_CONFIG_DIR = {:?}, CLAUDE_CODE_OAUTH_TOKEN = \"{STAND_IN_TOKEN}\"{scripts} }} }}",
            home.display().to_string()
        )
    }

    /// The host's configuration as `text` gives it whole, its pools and
    /// accounts among it, and after it `[plugins]`, the folders of the merge
    /// queue's plugin and of the one that gives the rules.
    pub fn configure_whole(&self, text: &str) {
        let folder = |plugin: &str| self.repository.scratch.path(plugin).display().to_string();
        let text = format!(
            "{text}\n[plugins]\nsluice = {:?}\nboom = {:?}\n",
            folder(QUEUE_PLUGIN),
            folder(RULES_PLUGIN)
        );
        let dir = self.config_dir();
        std::fs::create_dir_all(&dir).expect("the configuration's folder");
        std::fs::write(dir.join("config.toml"), text).expect("the configuration");
    }

    /// A scratch folder for an account's `CLAUDE_CONFIG_DIR`, made as the
    /// stand-in's first account's is.
    pub fn account_folder(&self, name: &str) -> PathBuf {
        let dir = self.repository.scratch.path(name);
        an_accounts_home(&dir);
        dir
    }

    /// `program` with the walkthrough's environment, in `dir`.
    pub fn command(&self, program: &str, dir: &Path) -> Command {
        let mut command = Command::new(program);
        command.current_dir(dir);
        for (name, _) in std::env::vars() {
            if a_callers(&name) {
                command.env_remove(name);
            }
        }
        command
            .env("HOME", &self.home)
            .env("XDG_STATE_HOME", self.home.join("state"))
            .env("XDG_CONFIG_HOME", self.home.join("config"))
            .env("XDG_DATA_HOME", self.home.join("data"))
            .env("PATH", &self.path)
            .env("OPENSPEC_TELEMETRY", "0")
            .env(
                USER_SCRATCH,
                self.sluice_seen
                    .borrow()
                    .clone()
                    .unwrap_or_else(|| user_scratch(&self.repository)),
            )
            .env(
                resident::USER_SCRATCH,
                resident::user_scratch_of(&self.home.join("state")),
            )
            .stdin(Stdio::null());
        if let Some(shell) = &self.shell {
            command.env("SHELL", shell);
        }
        command
    }

    /// flume's binary with the walkthrough's environment in its
    /// repository, for `words`. A launch's environment names
    /// `$FLUME_RECIPIENT` as `caller`, because flume refuses a launch from
    /// no session that names no recipient and finds no role behind its
    /// stream.
    fn flume_command(&self, words: &[&str]) -> Command {
        self.flume_host();
        let mut command = self.command(env!("CARGO_BIN_EXE_flume"), &self.repository.dir);
        if words.contains(&"launch") {
            command.env("FLUME_RECIPIENT", "caller");
        }
        command
    }

    /// The host's flume host, `flume host` as the host's service manager
    /// runs it, served through weir-resident's kit where none is served yet
    /// for the walkthrough's home
    /// (a-tool-has-no-mode-that-only-its-tests-use).
    pub fn flume_host(&self) {
        if self.flume_host.borrow().is_some() {
            return;
        }
        let state = self.home.join("state/flume");
        let served = flume_host::shared(&state, || {
            let mut command = self.command(env!("CARGO_BIN_EXE_flume"), &self.repository.dir);
            command.args(["host", "--every", flume_host::EVERY]);
            flume_host::FlumeHost::serve(
                command,
                resident::user_scratch_of(&self.home.join("state")),
                weir_resident::kit::LIMIT,
            )
        });
        *self.flume_host.borrow_mut() = Some(served);
    }

    /// flume's answer to `words`, as JSON, and whether it refused.
    pub fn flume_ran(&self, words: &[&str]) -> (Value, bool) {
        Walk::answered(self.flume_command(words), words)
    }

    /// flume's answer to `words` as [`Walk::flume_ran`] gives it, run with
    /// `env` beside the walkthrough's and no `$FLUME_RECIPIENT`: a launch
    /// from the session `env` names, or from none when it names none.
    pub fn flume_ran_from(&self, words: &[&str], env: &[(&str, &str)]) -> (Value, bool) {
        self.flume_host();
        let mut command = self.command(env!("CARGO_BIN_EXE_flume"), &self.repository.dir);
        command.envs(env.iter().copied());
        Walk::answered(command, words)
    }

    /// `command`'s answer to `words`, as JSON, and whether it refused.
    fn answered(mut command: Command, words: &[&str]) -> (Value, bool) {
        let output = command
            .args(words)
            .arg("--json")
            .output()
            .expect("flume runs");
        let answer = serde_json::from_slice(&output.stdout).unwrap_or_else(|_| {
            panic!(
                "flume {}: {}{}",
                words.join(" "),
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
        });
        (answer, !output.status.success())
    }

    /// flume's answer to `words`, which it must not refuse.
    pub fn flume(&self, words: &[&str]) -> Value {
        let (answer, refused) = self.flume_ran(words);
        assert!(!refused, "flume {} refused: {answer}", words.join(" "));
        answer
    }

    /// flume's answer to `words` as a person reads it, which it must not
    /// refuse.
    pub fn person(&self, words: &[&str]) -> String {
        let output = self
            .flume_command(words)
            .args(words)
            .output()
            .expect("flume runs");
        let answer = String::from_utf8_lossy(&output.stdout).into_owned();
        assert!(
            output.status.success(),
            "flume {} refused: {answer}{}",
            words.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
        answer
    }

    /// Launches `kind`, a version named or not, as `name` with `words`
    /// beside, and gives the place's location as the launch answers it,
    /// `<kind>--<name>` with no version.
    pub fn launch(&self, kind: &str, name: &str, words: &[&str]) -> String {
        let mut launch = vec!["launch", "--kind", kind, "--name", name];
        launch.extend(words);
        let launched = self.flume(&launch);
        launched["launched"]["place"]["place"]
            .as_str()
            .unwrap_or_else(|| panic!("a place launched: {launched}"))
            .to_string()
    }

    /// Every place's status and the host's.
    pub fn everything(&self) -> Value {
        self.flume(&["status"])["status"].clone()
    }

    /// The place's status, null once it is tidied.
    pub fn status(&self, place: &str) -> Value {
        self.everything()["places"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|status| status["place"] == place)
            .cloned()
            .unwrap_or(Value::Null)
    }

    /// The host's part of status.
    pub fn host(&self) -> Value {
        self.everything()["host"].clone()
    }

    /// A settle of the place, as a caller makes between its commands.
    pub fn settle(&self, place: &str) {
        self.flume(&["settle", place]);
    }

    /// Settles the place and reads its status until `holds` holds of it,
    /// with no bound on the time it waits, and gives that status: the
    /// host's load decides how long a walk takes, never whether it passes
    /// (a-gate-test-asserts-no-real-time-bound). `what` names the state
    /// awaited, for the reader.
    pub fn until(&self, place: &str, _what: &str, holds: impl Fn(&Value) -> bool) -> Value {
        loop {
            self.settle(place);
            let status = self.status(place);
            if holds(&status) {
                return status;
            }
            std::thread::sleep(Duration::from_millis(300));
        }
    }

    /// The command the place's agent was printed with.
    pub fn printed(&self, place: &str) -> String {
        let status = self.status(place);
        status["agent"]["printed"]
            .as_str()
            .unwrap_or_else(|| panic!("no command printed for {place}: {status}"))
            .to_string()
    }

    /// The prompt the printed command carries, its last word, unquoted.
    pub fn prompt(&self, place: &str) -> String {
        let printed = self.printed(place);
        words_of(&printed)
            .pop()
            .unwrap_or_else(|| panic!("no prompt in {printed}"))
    }

    /// The printed command run as a person runs it, the stand-in acting
    /// `acts`; started, not waited on.
    pub fn start_agent(&self, place: &str, acts: Value) -> Child {
        self.start_agent_with(place, acts, &[])
    }

    /// The printed command run as a person runs it, the stand-in acting
    /// `acts` with the variables `env` adds; started, not waited on.
    pub fn start_agent_with(&self, place: &str, acts: Value, env: &[(&str, &str)]) -> Child {
        let printed = self.printed(place);
        self.runs.set(self.runs.get() + 1);
        let script = self
            .repository
            .scratch
            .path(&format!("script-{}.json", self.runs.get()));
        std::fs::write(&script, acts.to_string()).expect("the stand-in's script");
        self.command("sh", &self.repository.dir)
            .args(["-c", &printed])
            .env("STAND_IN_SCRIPT", &script)
            .envs(env.iter().copied())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("the printed command runs")
    }

    /// The printed command run to its end, the stand-in acting `acts`;
    /// it must end well.
    pub fn agent(&self, place: &str, acts: Value) -> String {
        self.agent_with(place, acts, &[])
    }

    /// The printed command run to its end, the stand-in acting `acts` with
    /// the variables `env` adds; it must end well.
    pub fn agent_with(&self, place: &str, acts: Value, env: &[(&str, &str)]) -> String {
        let ran = finish(self.start_agent_with(place, acts, env));
        assert_eq!(ran.code, 0, "the stand-in in {place}: {}", ran.out);
        ran.out
    }

    /// A file in the scratch folder, for a stand-in's `wait_for`.
    pub fn signal(&self, name: &str) -> PathBuf {
        self.repository.scratch.path(name)
    }

    /// The file at `path` on the remote's main, none where it holds none.
    pub fn on_remote(&self, path: &str) -> Option<String> {
        let output = Command::new("git")
            .arg("--git-dir")
            .arg(&self.remote)
            .args(["show", &format!("main:{path}")])
            .output()
            .expect("git runs");
        output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
    }

    /// Every file on the remote's main.
    pub fn remote_files(&self) -> Vec<String> {
        git(&self.remote, &["ls-tree", "-r", "--name-only", "main"])
            .lines()
            .map(str::to_string)
            .collect()
    }

    /// The subjects of the remote's main, newest first.
    pub fn remote_log(&self) -> Vec<String> {
        git(&self.remote, &["log", "--format=%s", "main"])
            .lines()
            .map(str::to_string)
            .collect()
    }

    /// Whether the repository holds the branch.
    pub fn has_branch(&self, branch: &str) -> bool {
        !self
            .repository
            .git(&["branch", "--list", branch])
            .is_empty()
    }

    /// sluice's records of main's submissions, read in the scratch home
    /// with no session of the caller's.
    pub fn submissions(&self) -> Vec<Value> {
        let output = self
            .command("sluice", &self.repository.dir)
            .args(["status", "main", "--all", "--json"])
            .output()
            .expect("sluice runs");
        let status: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|_| {
            panic!(
                "sluice status: {}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
        });
        status["submissions"]
            .as_array()
            .cloned()
            .unwrap_or_default()
    }

    /// The delivery of the outcome under `key` in sluice's store, as `sluice
    /// outcomes --json` gives it, which `sluice status` gives no more once
    /// the branch is submitted anew.
    pub fn stored_delivery(&self, key: &str) -> Value {
        let output = self
            .command("sluice", &self.repository.dir)
            .args(["outcomes", "--json"])
            .output()
            .expect("sluice runs");
        let stored: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|_| {
            panic!(
                "sluice outcomes: {}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
        });
        stored["outcomes"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|outcome| outcome["delivery"].clone())
            .find(|delivery| delivery["key"] == key)
            .unwrap_or_else(|| panic!("sluice's store holds no {key}: {stored}"))
    }

    /// Each ask of sluice host to confirm the outcome under `key`, as its
    /// log holds it. sluice takes a second confirm of an outcome as the
    /// first, so only the asks tell the two apart.
    pub fn confirms(&self, key: &str) -> Vec<String> {
        let log = self.home.join("state/sluice/host/log");
        std::fs::read_to_string(&log)
            .unwrap_or_else(|e| panic!("sluice host's log at {}: {e}", log.display()))
            .lines()
            .filter(|line| {
                line.split_once(": change ")
                    .and_then(|(_, ask)| serde_json::from_str::<Value>(ask).ok())
                    .is_some_and(|ask| ask["ask"] == "confirm" && ask["keys"][0] == key)
            })
            .map(str::to_string)
            .collect()
    }
}

/// The pinned sluice written into `bin` as `sluice`, run with `scratch`
/// for its `SLUICE_USER_SCRATCH`. A place's equip and release run in the
/// login environment alone, which names no variable of sluice's. The
/// pinned sluice's release of a worktree it holds nothing for makes
/// `/tmp/sluice-<uid>/<key>`, which the gate's sandbox refuses. So the
/// walk's `sluice` gives it the test's own folder in the gate's scratch,
/// standing for the host user's own
/// (a-check-finds-room-in-its-places-scratch-or-fails-naming-what-lacked-it).
fn pinned_sluice(bin: &Path, scratch: &Path) {
    sluice_script(bin, scratch, "exec \"$pinned\" \"$@\"\n");
}

/// `body` written into `bin` as `sluice`, run with `$pinned` naming the
/// pinned sluice, as the test's own `PATH` finds it, and `scratch`
/// exported as its `SLUICE_USER_SCRATCH`.
pub fn sluice_script(bin: &Path, scratch: &Path, body: &str) {
    let pinned = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|dir| dir.join("sluice"))
        .find(|path| path.is_file())
        .expect("the pinned sluice on PATH");
    std::fs::create_dir_all(bin).expect("the stand-in's folder");
    let path = bin.join("sluice");
    let script = format!(
        "#! /bin/sh -e\npinned='{pinned}'\n{USER_SCRATCH}='{scratch}'\nexport {USER_SCRATCH}\n{body}",
        pinned = pinned.display(),
        scratch = scratch.display(),
    );
    std::fs::write(&path, script).expect("the stand-in for sluice");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
        .expect("the stand-in for sluice made executable");
}

/// The walk's login shell, written into `dir` as `shell`: run as a login
/// shell, it runs `/bin/sh` with the rest of its words and, for its
/// `PATH`, the folder of the walk's [`login_sluice`] and then `path`, so
/// the login environment a place's steps run in names the walk's tools,
/// the pinned sluice among them, rather than whatever the host user's own
/// login shell names (tools-at-their-pinned-versions); and every sluice a
/// step runs reaches the walk's state folder and `user_scratch`. Its
/// path.
fn login_shell(dir: &Path, path: &str, user_scratch: &Path) -> PathBuf {
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).expect("the login shell's folder");
    login_sluice(&bin, path, user_scratch);
    let shell = dir.join("shell");
    std::fs::write(
        &shell,
        format!(
            "#!/bin/sh\nPATH='{}'\nexport PATH\n[ \"$1\" = -l ] && shift\nexec /bin/sh \"$@\"\n",
            login_path(dir, path)
        ),
    )
    .expect("the login shell");
    std::fs::set_permissions(&shell, std::fs::Permissions::from_mode(0o755))
        .expect("the login shell made executable");
    shell
}

/// The `PATH` the walk's login shell in `dir` gives: its
/// [`login_sluice`]'s folder, then `path`.
fn login_path(dir: &Path, path: &str) -> String {
    format!("{}:{path}", dir.join("bin").display())
}

/// The `sluice` first on the walk's login shell's `PATH`, written into `bin`:
/// a place's steps, sluice's equip and its release, run under the login
/// environment alone, which gives the walk's home and none of its
/// `XDG_STATE_HOME` or `SLUICE_USER_SCRATCH`, so it gives them where they are
/// unset, the state folder the walk's home's `state` as [`Walk::command`]
/// gives it and the user scratch `user_scratch`, and runs the `sluice` `path`
/// finds first, a stand-in of the walk's or the pinned one. The pinned sluice
/// reaches or starts the host process of the state folder it is given, its
/// socket in the user scratch, so the teardown's release reaches the walk's
/// own rather than starting one under the home's `.local/state` with its
/// socket in the host user's `/tmp/sluice-<uid>`, which the gate's sandbox
/// refuses
/// (a-check-finds-room-in-its-places-scratch-or-fails-naming-what-lacked-it).
fn login_sluice(bin: &Path, path: &str, user_scratch: &Path) {
    let program = bin.join("sluice");
    std::fs::write(
        &program,
        format!(
            "#!/bin/sh\n: \"${{XDG_STATE_HOME:=$HOME/state}}\"\n: \"${{{USER_SCRATCH}:={}}}\"\n\
             export XDG_STATE_HOME {USER_SCRATCH}\nPATH='{path}'\nexport PATH\nexec sluice \"$@\"\n",
            user_scratch.display()
        ),
    )
    .expect("the login shell's sluice");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
        .expect("the login shell's sluice made executable");
}

/// The walk's login shell at `shell` written again to export `exports`
/// beside `path` as its `PATH`.
fn login_shell_exporting(shell: &Path, path: &str, exports: &[(&str, String)]) {
    let mut text = format!("#!/bin/sh\nPATH='{path}'\nexport PATH\n");
    for (name, value) in exports {
        text.push_str(&format!("{name}='{value}'\nexport {name}\n"));
    }
    text.push_str("[ \"$1\" = -l ] && shift\nexec /bin/sh \"$@\"\n");
    std::fs::write(shell, text).expect("the login shell");
}

/// The pull request the stand-in for sluice on a base that takes pull
/// requests answers with.
pub const PULL_REQUEST: &str = "7";

/// The stand-in for sluice written into `bin` as `sluice`, for a base that
/// takes pull requests where the walkthrough has no forge: `sluice take-in`
/// has the pinned sluice take the request in from the place whose submit
/// [`pull_request_host`] answered, as an intake on the host that takes the
/// base's requests in does. Every other command is the pinned sluice's own,
/// each given `scratch` as [`pinned_sluice`] gives it.
pub fn stand_in_pull_requests(bin: &Path, scratch: &Path) {
    let body = format!(
        r#"state='{state}'
if [ "$1" != take-in ]; then exec "$pinned" "$@"; fi
if [ ! -e "$state/place" ] || [ -e "$state/taken" ]; then
  echo 'sluice take-in: no pull request waits to be taken in' >&2
  exit 1
fi
: > "$state/taken"
cd "$(cat "$state/place")"
exec "$pinned" submit "$(cat "$state/base")" --no-wait --json
"#,
        state = bin.join(".sluice-request").display(),
    );
    sluice_script(bin, scratch, &body);
}

/// What a stand-in for sluice host does with an ask of flume's.
enum Asked {
    /// The pinned sluice's host process is asked this, and answers it.
    Passed(Value),
    /// The stand-in answers this itself, and the pinned one is not asked.
    Answered(Value),
}

/// A stand-in for sluice host listening on `socket`, between flume and the
/// pinned sluice's host process on `pinned`: each line of flume's, its hello
/// among them, goes through `ask`, and each line the pinned one answers goes
/// back through `answer`, given the name of the connection's ask. Its
/// threads end with the test's process.
fn host_between(
    socket: &Path,
    pinned: &Path,
    ask: impl Fn(Value) -> Asked + Send + Sync + 'static,
    answer: impl Fn(&str, String) -> String + Send + Sync + 'static,
) {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::sync::{Arc, Mutex};
    let listener = UnixListener::bind(socket)
        .unwrap_or_else(|error| panic!("no room for {}: {error}", socket.display()));
    let pinned = pinned.to_path_buf();
    let (ask, answer) = (Arc::new(ask), Arc::new(answer));
    std::thread::spawn(move || {
        for client in listener.incoming().flatten() {
            let Ok(upstream) = UnixStream::connect(&pinned) else {
                continue;
            };
            let asked = Arc::new(Mutex::new(String::new()));
            let (mut to_upstream, from_client, mut own) = (
                upstream.try_clone().expect("upstream"),
                client.try_clone().expect("client"),
                client.try_clone().expect("client"),
            );
            let (ask, named) = (ask.clone(), asked.clone());
            std::thread::spawn(move || {
                for line in BufReader::new(from_client).lines().map_while(Result::ok) {
                    let line = serde_json::from_str::<Value>(&line).expect("a line of flume's");
                    if let Some(name) = line["ask"].as_str() {
                        *named.lock().expect("the ask's name") = name.to_string();
                    }
                    let sent = match ask(line) {
                        Asked::Passed(line) => writeln!(to_upstream, "{line}"),
                        Asked::Answered(line) => writeln!(own, "{line}"),
                    };
                    if sent.is_err() {
                        return;
                    }
                }
                let _ = to_upstream.shutdown(std::net::Shutdown::Write);
            });
            let answer = answer.clone();
            std::thread::spawn(move || {
                let mut to_client = client;
                for line in BufReader::new(upstream).lines().map_while(Result::ok) {
                    let line = answer(&asked.lock().expect("the ask's name"), line);
                    if writeln!(to_client, "{line}").is_err() {
                        return;
                    }
                }
            });
        }
    });
}

/// The stand-in for sluice host on a base that takes pull requests,
/// listening on `socket` for flume's asks. It answers a `submit` as the
/// pinned sluice answers a no-wait submit whose pull request intake has not
/// taken in, `{pull_request, branch, state}` with no entry, and makes none;
/// what it was asked it writes in `state`, where the stand-in for sluice
/// takes the request in from. Every other ask goes to the pinned sluice's
/// host process on `pinned` and back, but the output of a `status`, whose
/// entries of that branch it gives as sluice records one intake took in from
/// a pull request, `pull/<n>` its `from.worktree` and the branch its
/// `from.head`, and the output of an `inbox`, which it gives with no
/// outcomes, sluice delivering them to the request.
pub fn pull_request_host(socket: &Path, pinned: &Path, state: &Path) {
    let (asked, state) = (state.to_path_buf(), state.to_path_buf());
    host_between(
        socket,
        pinned,
        move |ask| match ask["ask"] == "submit" {
            true => Asked::Answered(requested(&ask, &asked)),
            false => Asked::Passed(ask),
        },
        move |asked, line| match asked {
            "status" => as_taken_in(&line, &state),
            "inbox" => delivered_to_the_request(&line),
            _ => line,
        },
    );
}

/// The answer to the submit `ask` of a place whose pull request waits for
/// intake: the place, its branch and its base written in `state`.
fn requested(ask: &Value, state: &Path) -> Value {
    let named = |key: &str| {
        ask[key]
            .as_str()
            .unwrap_or_else(|| panic!("a submit with no {key}: {ask}"))
    };
    let (place, base) = (named("folder"), named("branch"));
    let branch = git(Path::new(place), &["rev-parse", "--abbrev-ref", "HEAD"]);
    std::fs::create_dir_all(state).expect("the request's folder");
    for (name, text) in [("place", place), ("branch", &branch), ("base", base)] {
        std::fs::write(state.join(name), text).expect("the request written");
    }
    let number: u64 = PULL_REQUEST.parse().expect("the request's number");
    let entry = json!({ "branch": base, "pull_request": number, "state": "waiting" });
    json!({ "submitted": { "output": { "code": 0, "stdout": entry.to_string(), "stderr": [] } } })
}

/// The stand-in for sluice host whose first `submit` is answered decided,
/// listening on `socket`. It has `sluice`, a command of the pinned sluice in
/// the place's worktree, make that submit and wait for its outcome, and
/// answers what the command printed and its code. That is how the pinned
/// sluice answers a no-wait submit that it finds decided as it takes it in,
/// on a base that takes pull requests: the entry's record and its
/// `delivery`, owed to the worktree. Every other ask, and every later
/// submit, goes to the pinned sluice's host process on `pinned` and back.
pub fn deciding_host(socket: &Path, pinned: &Path, sluice: Command) {
    let first = std::sync::Mutex::new(Some(sluice));
    host_between(
        socket,
        pinned,
        move |ask| {
            let first = match ask["ask"] == "submit" {
                true => first.lock().expect("the first submit").take(),
                false => None,
            };
            match first {
                Some(sluice) => Asked::Answered(decided(&ask, &sluice)),
                None => Asked::Passed(ask),
            }
        },
        |_, line| line,
    );
}

/// The answer to the submit `ask` once `sluice` made it and waited for its
/// outcome, and that outcome's delivery stands: sluice commits the delivery
/// after it writes the decided state, so a wait that ends between the two
/// prints a record with none, and the submission is waited on again.
fn decided(ask: &Value, sluice: &Command) -> Value {
    let named = |key: &str| {
        ask[key]
            .as_str()
            .unwrap_or_else(|| panic!("a submit with no {key}: {ask}"))
    };
    assert_eq!(ask["no_wait"], true, "flume's submit waits: {ask}");
    assert_eq!(
        sluice.get_current_dir(),
        Some(Path::new(named("folder"))),
        "the worktree submitted from: {ask}"
    );
    let base = named("branch");
    let mut submit = same(sluice);
    submit
        .args(["submit", base, "--drive", named("drive")])
        .args(["--priority", &ask["priority"].to_string(), "--json"]);
    let mut ran = submit.output().expect("sluice runs");
    let deadline = Instant::now() + Duration::from_secs(50);
    loop {
        let entry = serde_json::from_slice::<Value>(&ran.stdout).unwrap_or_default();
        if entry["delivery"]["key"].is_string() {
            break;
        }
        assert!(
            entry["id"].is_u64() && Instant::now() < deadline,
            "no delivery of the submission's outcome: {ran:?}"
        );
        std::thread::sleep(Duration::from_millis(100));
        ran = same(sluice)
            .args(["wait", &entry["id"].to_string(), "--branch", base, "--json"])
            .output()
            .expect("sluice runs");
    }
    let said = String::from_utf8_lossy(&ran.stderr);
    json!({ "submitted": { "output": {
        "code": ran.status.code(),
        "stdout": String::from_utf8_lossy(&ran.stdout),
        "stderr": said.lines().collect::<Vec<_>>(),
    } } })
}

/// `command`'s program in its folder and environment, with none of its
/// words, reading nothing.
fn same(command: &Command) -> Command {
    let mut same = Command::new(command.get_program());
    if let Some(dir) = command.get_current_dir() {
        same.current_dir(dir);
    }
    for (name, value) in command.get_envs() {
        match value {
            Some(value) => same.env(name, value),
            None => same.env_remove(name),
        };
    }
    same.stdin(Stdio::null());
    same
}

/// sluice host's `output` line `line` for an `inbox`, given with no
/// outcomes, as sluice gives a place whose outcomes it delivered to its
/// pull request.
fn delivered_to_the_request(line: &str) -> String {
    let Ok(mut answer) = serde_json::from_str::<Value>(line) else {
        return line.to_string();
    };
    if answer.get("output").is_none() {
        return line.to_string();
    }
    answer["output"]["stdout"] = Value::from(r#"{"outcomes":[]}"#);
    answer["output"]["code"] = Value::from(0);
    answer.to_string()
}

/// sluice host's `output` line `line`, its `status` document's entries of
/// the branch in `state/branch` given as taken in from the pull request.
fn as_taken_in(line: &str, state: &Path) -> String {
    let Ok(branch) = std::fs::read_to_string(state.join("branch")) else {
        return line.to_string();
    };
    let branch = branch.trim();
    let Ok(mut answer) = serde_json::from_str::<Value>(line) else {
        return line.to_string();
    };
    let Some(stdout) = answer["output"]["stdout"].as_str() else {
        return line.to_string();
    };
    let Ok(mut document) = serde_json::from_str::<Value>(stdout) else {
        return line.to_string();
    };
    if let Some(entries) = document["submissions"].as_array_mut() {
        for entry in entries {
            if entry["from"]["worktree"] == branch {
                entry["from"]["worktree"] = Value::from(format!("pull/{PULL_REQUEST}"));
                entry["from"]["head"] = Value::from(branch);
                if let Some(from) = entry["from"].as_object_mut() {
                    from.remove("path");
                }
            }
        }
    }
    answer["output"]["stdout"] = Value::from(document.to_string());
    answer.to_string()
}

/// The stand-in's run waited on to its end.
pub fn finish(child: Child) -> Ran {
    let output = child.wait_with_output().expect("the printed command ends");
    Ran {
        out: format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
        code: output.status.code().unwrap_or(-1),
    }
}

/// The prompt of the talk of `desk@1`: the inbox read once, then a wait
/// for what comes later, each read whole and confirmed.
pub const DESK_PROMPT: &str = "You are w's ops desk. Read what is pending for you with `flume inbox`, say in one line what it holds, and then wait: when a line from flume says that something waits for you, read it with the command the line gives, answer each in one line, and confirm each with the command the inbox gives.\n";

/// The source acme of the walk's host, its kind `desk@1`, whose one stage
/// `talk` is a conversation that hibernates and lands nothing, and its
/// roles file declaring `w/ops` the standing role of the walk's
/// repository in the stream `w`, which the host's configuration declares
/// and `desk@1` is locked for by the caller.
pub fn desk_source(walk: &Walk) {
    let config = walk.config_dir();
    let kinds = config.join("kinds/acme");
    let dir = kinds.join("desk@1");
    std::fs::create_dir_all(dir.join("prompts")).expect("the package's folder");
    std::fs::write(
        dir.join("kind.toml"),
        "[kinds.desk]\nversion = 1\nbranch = \"desk\"\nstarts_unready = true\nlands = false\n\n\
         [[kinds.desk.stages]]\nname = \"talk\"\nprompt = \"prompts/talk.md\"\n\
         policy = \"manual\"\nhibernate = true\nagents = [{}]\n",
    )
    .expect("the package's declaration");
    std::fs::write(dir.join("prompts/talk.md"), DESK_PROMPT).expect("the package's prompt");
    let roles = config.join("acme-roles.toml");
    let repository = walk.repository.dir.display().to_string();
    std::fs::write(
        &roles,
        format!(
            "[roles.\"w/ops\"]\nkind = \"desk\"\nrepositories = [{repository:?}]\n\
             answers = \"w's live systems\"\n"
        ),
    )
    .expect("acme's roles file");
    std::fs::create_dir_all(config.join("sources")).expect("the sources folder");
    std::fs::write(
        config.join("sources/acme.toml"),
        format!(
            "kinds_dir = {:?}\nroles = {:?}\n",
            kinds.display().to_string(),
            roles.display().to_string()
        ),
    )
    .expect("acme's source file");
}

/// The place's stage named `name`, as status gives it.
pub fn stage<'a>(status: &'a Value, name: &str) -> &'a Value {
    status["stages"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|stage| stage["name"] == name)
        .unwrap_or(&Value::Null)
}

/// The bound on each herdr call a test makes of its own: herdr answers a
/// local call in milliseconds, and one that does not answer within this
/// fails the test naming it
/// (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound).
pub const HERDR_BOUND: Duration = Duration::from_secs(10);

/// What the pinned herdr's call `command` answers within [`HERDR_BOUND`]:
/// its `result` where it answers JSON holding one, else its text; its
/// words where it refuses, or the bound named where it does not answer
/// within it, the call then killed.
pub fn herdr_within(command: &mut Command) -> Result<Value, String> {
    herdr_bounded(command, HERDR_BOUND)
}

/// What the pinned herdr's call `command` answers within `bound`, as
/// [`herdr_within`] gives it: for a call that itself waits, as herdr's
/// agent start waits for its agent to be ready.
pub fn herdr_bounded(command: &mut Command, bound: Duration) -> Result<Value, String> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("herdr could not be run: {error}"))?;
    let read = |pipe: Option<Box<dyn std::io::Read + Send>>| {
        std::thread::spawn(move || {
            let mut text = String::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_string(&mut text);
            }
            text
        })
    };
    let out = read(child.stdout.take().map(|pipe| Box::new(pipe) as _));
    let err = read(child.stderr.take().map(|pipe| Box::new(pipe) as _));
    let began = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if began.elapsed() < bound => {
                std::thread::sleep(Duration::from_millis(20));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!(
                    "herdr did not answer within {} seconds",
                    bound.as_secs()
                ));
            }
        }
    };
    let (out, err) = (
        out.join().unwrap_or_default(),
        err.join().unwrap_or_default(),
    );
    match serde_json::from_str::<Value>(out.trim()) {
        Ok(answer) if answer.get("result").is_some() => Ok(answer["result"].clone()),
        _ if status.success() => Ok(Value::String(out)),
        _ => Err(format!("{out}{err}")),
    }
}

/// The pinned herdr, by its own path, the first on the test's `PATH`.
pub fn pinned_herdr() -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|dir| dir.join("herdr"))
        .find(|candidate| candidate.is_file())
        .and_then(|found| found.canonicalize().ok())
        .expect("the pinned herdr on PATH")
}

/// How many short links this run has made, which names the next.
static LINKS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// A link to `target` short enough that `socket` beneath it fits a
/// socket's path on this host: in the temporary folder where it fits
/// there, else in `/tmp` where the run may write there. When neither may
/// hold it, the test fails and names what lacked room
/// (a-check-finds-room-in-its-places-scratch-or-fails-naming-what-lacked-it).
pub fn short_link(target: &Path, socket: &str) -> PathBuf {
    // SAFETY: an address of all zeros is a valid `sockaddr_un`.
    let address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    let limit = address.sun_path.len() - 1;
    let named = format!(
        "w{}-{}",
        std::process::id(),
        LINKS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    );
    let temporary = std::env::temp_dir();
    [temporary.clone(), PathBuf::from("/tmp")]
        .into_iter()
        .filter(|folder| folder.join(&named).join(socket).as_os_str().len() <= limit)
        .find_map(|folder| {
            let link = folder.join(&named);
            let _ = std::fs::remove_file(&link);
            std::os::unix::fs::symlink(target, &link)
                .ok()
                .map(|()| link)
        })
        .unwrap_or_else(|| {
            let socket = temporary.join(&named).join(socket);
            panic!(
                "a socket would be {}, {} bytes, past the {limit} a socket's path holds on this \
                 host, and /tmp cannot be written",
                socket.display(),
                socket.as_os_str().len()
            )
        })
}

/// A herdr server of the test's own, headless on a scratch socket with a
/// scratch home, its panes' shell `/bin/sh` and its `PATH` herdr's own
/// folder and the system's, so no herdr session of the host's is touched
/// and no `HERDR_*` of the caller's reaches it; stopped, its panes with
/// it, when dropped.
pub struct HerdrServer {
    pub scratch: Scratch,
    socket: PathBuf,
    link: PathBuf,
    child: Option<Child>,
}

impl HerdrServer {
    pub fn start(label: &str) -> HerdrServer {
        let scratch = Scratch::new(label);
        std::fs::create_dir_all(scratch.path("home")).expect("the server's home");
        let link = short_link(&scratch.root, "s");
        let socket = link.join("s");
        let program = pinned_herdr();
        let child = Command::new(&program)
            .arg("server")
            .env_clear()
            .env(
                "PATH",
                format!(
                    "{}:/usr/bin:/bin",
                    program.parent().expect("herdr's folder").display()
                ),
            )
            .env("HOME", scratch.path("home"))
            .env("SHELL", "/bin/sh")
            .env("TERM", "xterm-256color")
            .env("LANG", "en_US.UTF-8")
            .env("HERDR_SOCKET_PATH", &socket)
            .current_dir(scratch.path("home"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("herdr's server starts");
        let server = HerdrServer {
            scratch,
            socket,
            link,
            child: Some(child),
        };
        // Waits on the server's answer, not a clock
        // (a-gate-test-asserts-no-real-time-bound).
        while server.try_herdr(&["workspace", "list"]).is_err() {
            std::thread::sleep(Duration::from_millis(100));
        }
        server
    }

    /// herdr's answer to `args` on this server, within the bound.
    pub fn try_herdr(&self, args: &[&str]) -> Result<Value, String> {
        self.try_herdr_for(args, HERDR_BOUND)
    }

    /// herdr's answer to `args` on this server, within `bound`.
    pub fn try_herdr_for(&self, args: &[&str], bound: Duration) -> Result<Value, String> {
        let mut command = Command::new(pinned_herdr());
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().starts_with("HERDR_") {
                command.env_remove(name);
            }
        }
        herdr_bounded(
            command
                .args(args)
                .env("HERDR_SOCKET_PATH", &self.socket)
                .env("HOME", self.scratch.path("home")),
            bound,
        )
    }

    /// herdr's answer to `args` on this server, which it must give.
    pub fn herdr(&self, args: &[&str]) -> Value {
        self.try_herdr(args)
            .unwrap_or_else(|words| panic!("herdr {}: {words}", args.join(" ")))
    }

    /// A pane of a new workspace in `cwd`, each of `env` set on its shell:
    /// its id.
    pub fn pane_in(&self, cwd: &Path, env: &[(&str, &Path)]) -> String {
        let cwd = cwd.to_string_lossy();
        let set: Vec<String> = env
            .iter()
            .map(|(name, value)| format!("{name}={}", value.display()))
            .collect();
        let mut args = vec!["workspace", "create", "--label", "stand-in", "--cwd", &cwd];
        for each in &set {
            args.extend(["--env", each]);
        }
        let made = self.herdr(&args);
        made["root_pane"]["pane_id"]
            .as_str()
            .unwrap_or_else(|| panic!("no pane in {made}"))
            .to_string()
    }

    /// The agent of `kind` started in `pane` by herdr's agent start under
    /// `name`, with no argument, as flume's herdr profile starts one: once
    /// the pane's shell shows its prompt, asked again while herdr answers
    /// that the shell cannot yet take the line, and done once herdr finds the
    /// program and reads it ready. Each of the two waits is held to `limit`,
    /// herdr's own waits within it by [`HERDR_BOUND`].
    pub fn start_agent(&self, pane: &str, name: &str, kind: &str, limit: Duration) {
        let timeout = limit.saturating_sub(HERDR_BOUND).as_millis().to_string();
        self.try_herdr_for(
            &[
                "pane",
                "wait-output",
                pane,
                "--source",
                "visible",
                "--regex",
                r"\S",
                "--timeout",
                &timeout,
            ],
            limit,
        )
        .unwrap_or_else(|words| panic!("the pane's shell showed no prompt: {words}"));
        let deadline = Instant::now() + limit;
        loop {
            let args = [
                "agent",
                "start",
                name,
                "--kind",
                kind,
                "--pane",
                pane,
                "--timeout",
                &timeout,
            ];
            let left = deadline.saturating_duration_since(Instant::now());
            match self.try_herdr_for(&args, left) {
                Ok(_) => return,
                Err(words) if words.contains("agent_start_input_failed") => {
                    std::thread::sleep(Duration::from_millis(250));
                }
                Err(words) => panic!("herdr agent start {name}: {words}"),
            }
        }
    }

    /// The pane as herdr reads it.
    pub fn pane(&self, pane: &str) -> Value {
        self.herdr(&["pane", "get", pane])["pane"].clone()
    }

    /// The text typed into the pane's agent as flume's herdr profile sends
    /// it: ctrl+c, then `agent prompt`.
    pub fn prompt(&self, pane: &str, text: &str) {
        self.herdr(&["agent", "send-keys", pane, "ctrl+c"]);
        self.herdr(&["agent", "prompt", pane, text]);
    }
}

impl Drop for HerdrServer {
    fn drop(&mut self) {
        let _ = self.try_herdr(&["server", "stop"]);
        if let Some(mut child) = self.child.take() {
            let deadline = Instant::now() + Duration::from_secs(10);
            while child.try_wait().ok().flatten().is_none() && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(100));
            }
            let _ = child.kill();
            let _ = child.wait();
        }
        let _ = std::fs::remove_file(&self.link);
    }
}

/// A walkthrough's host under the pinned herdr: the walk, its home a short
/// link so the sockets the pinned herdr binds for its sessions beneath its
/// configuration home fit a socket's path, every herdr call it makes itself
/// bounded and passing the session's socket
/// (the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound),
/// and each session's server running under its home stopped, its panes with
/// it, and its link removed when it is dropped. Made by
/// [`Walk::under_herdr`], it runs its agents in panes of flume's own herdr
/// session, whose server flume's herdr profile starts headless on the
/// walkthrough's scratch home, never the host's; the stand-in first on the
/// panes' `PATH` as `claude`, through the login environment the walk's shell
/// gives; and the walkthrough's account giving `STAND_IN_SCRIPTS`, the walk's
/// folder of each start's script, beside its scratch `CLAUDE_CONFIG_DIR` and
/// token.
pub struct UnderHerdr {
    pub walk: Walk,
    pub link: PathBuf,
}

impl std::ops::Deref for UnderHerdr {
    type Target = Walk;

    fn deref(&self) -> &Walk {
        &self.walk
    }
}

impl Walk {
    /// A walkthrough's host under the pinned herdr, its agents in flume's
    /// own session.
    pub fn under_herdr(label: &str) -> UnderHerdr {
        let mut walk = Walk::made(label, true);
        let scripts = walk.repository.scratch.path("scripts");
        std::fs::create_dir_all(&scripts).expect("the scripts' folder");
        walk.scripts = Some(scripts);
        let host = UnderHerdr::new(walk, own_session());
        host.configure("", "");
        host
    }
}

impl UnderHerdr {
    /// `walk` under herdr, its home a short link whose sockets fit for the
    /// session `longest`, the longest name it opens
    /// (a-check-finds-room-in-its-places-scratch-or-fails-naming-what-lacked-it).
    pub fn new(walk: Walk, longest: &str) -> UnderHerdr {
        // The longest socket the pinned herdr binds for a session,
        // beneath the configuration home.
        let socket = format!("config/herdr/sessions/{longest}/herdr-client.sock");
        let link = short_link(walk.home(), &socket);
        // The set's herdr configuration, herdr's login mode, in which a
        // pane runs flume's pane shell on every host
        // (a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path).
        let herdr = link.join("config/herdr");
        std::fs::create_dir_all(&herdr).expect("herdr's configuration folder");
        std::fs::write(
            herdr.join("config.toml"),
            "[terminal]\nshell_mode = \"login\"\n",
        )
        .expect("herdr's configuration");
        UnderHerdr {
            walk: walk.with_home(link.clone()),
            link,
        }
    }

    /// The host's configuration: `[host]` naming herdr with `host`'s keys
    /// beside, then `rest`, with the stand-in's pool of one account.
    pub fn configure(&self, host: &str, rest: &str) {
        self.walk
            .configure(&format!("[host]\nmultiplexer = \"herdr\"\n{host}\n{rest}"));
    }

    /// herdr's answer to `args` under the host's configuration home, on
    /// the server at `socket` where one is named, within the bound: its
    /// JSON where it answers JSON, else its text, or its words where it
    /// refuses or does not answer.
    pub fn try_herdr(&self, socket: Option<&str>, args: &[&str]) -> Result<Value, String> {
        let mut command = self.walk.command("herdr", &self.walk.repository.dir);
        command.args(args);
        if let Some(socket) = socket {
            command.env("HERDR_SOCKET_PATH", socket);
        }
        herdr_within(&mut command).map(|answer| match answer {
            Value::String(text) => serde_json::from_str(&text).unwrap_or(Value::String(text)),
            answer => answer,
        })
    }

    /// herdr's answer to `args` as [`UnderHerdr::try_herdr`] gives it, or
    /// null where herdr refused or did not answer within the bound.
    pub fn herdr(&self, socket: Option<&str>, args: &[&str]) -> Value {
        self.try_herdr(socket, args).unwrap_or(Value::Null)
    }

    /// The sessions herdr lists running under the host's configuration
    /// home, by name, with their sockets.
    pub fn running(&self) -> Vec<(String, String)> {
        self.herdr(None, &["session", "list", "--json"])["sessions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|session| session["running"] == Value::Bool(true))
            .filter_map(|session| {
                Some((
                    session["name"].as_str()?.to_string(),
                    session["socket_path"].as_str()?.to_string(),
                ))
            })
            .collect()
    }

    /// The socket of the session `name` herdr lists running under the
    /// host's configuration home.
    pub fn socket_of(&self, name: &str) -> String {
        self.running()
            .into_iter()
            .find(|(running, _)| running == name)
            .map(|(_, socket)| socket)
            .unwrap_or_else(|| panic!("no session {name}: {:?}", self.running()))
    }

    /// The labels of what herdr lists of `what`, `tab` or `workspace`, on
    /// the server at `socket`.
    pub fn labels(&self, socket: &str, what: &str) -> Vec<String> {
        self.herdr(Some(socket), &[what, "list"])[format!("{what}s")]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|listed| listed["label"].as_str().map(str::to_string))
            .collect()
    }

    /// The panes of flume's own session, as herdr lists them.
    pub fn panes(&self) -> Vec<Value> {
        let Some((_, socket)) = self
            .running()
            .into_iter()
            .find(|(name, _)| name == own_session())
        else {
            return vec![];
        };
        self.herdr(Some(&socket), &["pane", "list"])["panes"]
            .as_array()
            .cloned()
            .unwrap_or_default()
    }
}

impl Walk {
    /// The script the stand-in acts at the start `start` of the stage
    /// `stage`: its runs, each a list of acts, the first taking the start's
    /// prompt and each later one the next prompt typed into its session or
    /// the next notice its inbox takes.
    pub fn script(&self, stage: &str, start: u32, runs: Value) {
        let file = self.scripts().join(format!("{stage}-{start}.json"));
        // A statechart's stage has a slash in its name.
        std::fs::create_dir_all(file.parent().expect("a folder")).expect("the script's folder");
        std::fs::write(file, runs.to_string()).expect("the stand-in's script");
    }

    /// The prompts the stand-in took at the start `start` of `stage`, in
    /// order, as its log keeps them: its first, and each typed after it.
    pub fn prompts(&self, stage: &str, start: u32) -> Vec<String> {
        self.took("prompt", stage, start)
    }

    /// What the stand-in took by its session's inbox at the start `start`
    /// of `stage`, in order, as its log keeps it: each notice, and each
    /// answer to a question it was kept open for
    /// (a-message-reaches-its-agent-or-waits-and-never-answers-its-question).
    pub fn notices(&self, stage: &str, start: u32) -> Vec<String> {
        self.took("notice", stage, start)
    }

    /// What the stand-in's log says it took as a `what`, in order.
    fn took(&self, what: &str, stage: &str, start: u32) -> Vec<String> {
        let took = format!("stand-in: took the {what}: ");
        self.log(stage, start)
            .lines()
            .filter_map(|line| line.strip_prefix(&took))
            .map(|words| serde_json::from_str(words).expect("the words as JSON"))
            .collect()
    }

    /// The standing prompt of the session at the start `start` of `stage`, as
    /// the stand-in's log keeps it; empty where it had none.
    pub fn standing(&self, stage: &str, start: u32) -> String {
        self.log(stage, start)
            .lines()
            .find_map(|line| line.strip_prefix("stand-in: stands on: "))
            .map(|text| serde_json::from_str(text).expect("a standing prompt as JSON"))
            .unwrap_or_default()
    }

    /// The stand-in's log at the start `start` of `stage`, empty where no
    /// agent of it ran.
    pub fn log(&self, stage: &str, start: u32) -> String {
        std::fs::read_to_string(self.scripts().join(format!("{stage}-{start}.log")))
            .unwrap_or_default()
    }

    /// Every start's stand-in log, each under its `<stage>-<n>.log`, and
    /// every other log in the scripts' folder, a person's session's among
    /// them, in the order of their names, then the host's own log, so a
    /// walkthrough that never came to what it waited on says what each
    /// agent took and did and what flume's settles could not do.
    pub fn logs(&self) -> String {
        let mut logs: Vec<PathBuf> = std::fs::read_dir(self.scripts())
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "log"))
            .collect();
        logs.sort();
        logs.push(self.home().join("state/flume/flume.log"));
        logs.iter()
            .filter(|path| path.exists())
            .map(|path| {
                let name = path.file_name().unwrap_or_default().to_string_lossy();
                let log = std::fs::read_to_string(path).unwrap_or_default();
                format!("--- {name}\n{log}")
            })
            .collect()
    }

    /// The folder the stand-in's scripts and logs are kept in.
    pub fn scripts(&self) -> &Path {
        self.scripts.as_deref().expect("a host under a multiplexer")
    }
}

/// The name of flume's own herdr session.
fn own_session() -> &'static str {
    flume::profiles::terminal::herdr::SESSION
}

impl Drop for UnderHerdr {
    fn drop(&mut self) {
        for (_, socket) in self.running() {
            let _ = self.try_herdr(Some(&socket), &["server", "stop"]);
        }
        let deadline = Instant::now() + Duration::from_secs(10);
        while !self.running().is_empty() && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = std::fs::remove_file(&self.link);
    }
}

/// A walkthrough's host whose stream `trial` runs its places under the pinned
/// Rex (rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is): the
/// walk, its home a short link so the sockets of the Rex servers flume's Rex
/// profile starts for its sessions, under flume's state, fit a socket's path;
/// the pinned `rex` on the walk's `PATH`, which the test's own leads with it;
/// the stand-in for Claude Code first on the blocks' `PATH` as `claude`,
/// reporting its state to Rex, through the login environment the walk's shell
/// gives; and the walkthrough's account giving `STAND_IN_SCRIPTS` beside its
/// scratch `CLAUDE_CONFIG_DIR` and token. Every Rex server under flume's
/// state is stopped, and the link removed, when it is dropped.
pub struct UnderRex {
    pub walk: Walk,
    pub link: PathBuf,
}

impl std::ops::Deref for UnderRex {
    type Target = Walk;

    fn deref(&self) -> &Walk {
        &self.walk
    }
}

impl Walk {
    /// A walkthrough's host whose stream `trial` names the multiplexer
    /// `rex`, its agents opened in the Rex server of the session `trial`.
    pub fn under_rex(label: &str) -> UnderRex {
        let mut walk = Walk::made(label, true);
        let scripts = walk.repository.scratch.path("scripts");
        std::fs::create_dir_all(&scripts).expect("the scripts' folder");
        walk.scripts = Some(scripts);
        let link = short_link(walk.home(), "state/flume/terminal/rex/trial.sock");
        let walk = walk.with_home(link.clone());
        // A block's program runs under the login environment alone, none of
        // the Rex server's, so the walk's login shell gives the walk's state,
        // configuration and data, where flume's own commands run, and the
        // tests' git environment, its identity among it, as a host user's
        // login environment and configuration give theirs.
        let mut exports: Vec<(&str, String)> = ["state", "config", "data"]
            .iter()
            .map(|dir| {
                let at = walk.home().join(dir).to_string_lossy().into_owned();
                match *dir {
                    "state" => ("XDG_STATE_HOME", at),
                    "config" => ("XDG_CONFIG_HOME", at),
                    _ => ("XDG_DATA_HOME", at),
                }
            })
            .collect();
        exports.extend(git_isolated());
        // And the folder of flume host's socket, which each of flume's
        // commands in a block reaches before it acts, as a host user's
        // flume finds its own.
        let user = resident::user_scratch_of(&walk.home().join("state"));
        exports.push((resident::USER_SCRATCH, user.to_string_lossy().into_owned()));
        login_shell_exporting(walk.login_shell(), &walk.login_path(), &exports);
        let host = UnderRex { walk, link };
        host.walk
            .configure("[streams.trial]\nmultiplexer = \"rex\"\npool = \"stand-in\"\n");
        host
    }
}

impl UnderRex {
    /// The socket of the Rex server flume's Rex profile runs for the
    /// session `name`, under flume's state.
    pub fn socket(&self, name: &str) -> PathBuf {
        self.home()
            .join(format!("state/flume/terminal/rex/{name}.sock"))
    }

    /// Rex's answer to `args` on the session `name`'s server, the caller's
    /// `REX_*` stripped, within the bound; its words where it refuses or
    /// does not answer.
    pub fn try_rex(&self, name: &str, args: &[&str]) -> Result<Value, String> {
        let mut command = self.walk.command("rex", &self.walk.repository.dir);
        command
            .arg("--autostart=false")
            .arg("-S")
            .arg(format!("unix://{}", self.socket(name).display()))
            .args(args);
        for (variable, _) in std::env::vars_os() {
            if variable.to_string_lossy().starts_with("REX_") {
                command.env_remove(variable);
            }
        }
        rex_within(&mut command)
    }

    /// Rex's answer to `args` on the session `name`'s server, which it
    /// must give.
    pub fn rex(&self, name: &str, args: &[&str]) -> Value {
        self.try_rex(name, args)
            .unwrap_or_else(|words| panic!("rex {}: {words}", args.join(" ")))
    }
}

impl Drop for UnderRex {
    fn drop(&mut self) {
        let sockets = self.home().join("state/flume/terminal/rex");
        for entry in std::fs::read_dir(&sockets).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "sock") {
                let name = path
                    .file_stem()
                    .map(|stem| stem.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let pid = self
                    .try_rex(&name, &["api", "call", "server.status"])
                    .ok()
                    .and_then(|status| status["pid"].as_i64());
                let _ = self.try_rex(&name, &["server", "stop"]);
                if let Some(pid) = pid.and_then(|pid| libc::pid_t::try_from(pid).ok()) {
                    let deadline = Instant::now() + Duration::from_secs(10);
                    // SAFETY: signal 0 asks only whether the process stands.
                    while unsafe { libc::kill(pid, 0) } == 0 && Instant::now() < deadline {
                        std::thread::sleep(Duration::from_millis(100));
                    }
                    // SAFETY: a signal to a server the walk's flume started.
                    unsafe { libc::kill(pid, libc::SIGKILL) };
                }
            }
        }
        let _ = std::fs::remove_file(&self.link);
    }
}

/// What the pinned Rex's call `command` answers within ten seconds: its
/// JSON, null where it printed nothing; its words where it refuses, or the
/// bound named where it does not answer within it, the call then killed
/// (rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is).
pub fn rex_within(command: &mut Command) -> Result<Value, String> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("rex could not be run: {error}"))?;
    let read = |pipe: Option<Box<dyn std::io::Read + Send>>| {
        std::thread::spawn(move || {
            let mut text = String::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_string(&mut text);
            }
            text
        })
    };
    let out = read(child.stdout.take().map(|pipe| Box::new(pipe) as _));
    let err = read(child.stderr.take().map(|pipe| Box::new(pipe) as _));
    let began = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if began.elapsed() < Duration::from_secs(10) => {
                std::thread::sleep(Duration::from_millis(20));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("rex did not answer within 10 seconds".into());
            }
        }
    };
    let (out, err) = (
        out.join().unwrap_or_default(),
        err.join().unwrap_or_default(),
    );
    if !status.success() {
        return Err(format!("{out}{}", err.trim()));
    }
    match out.trim() {
        "" => Ok(Value::Null),
        text => Ok(serde_json::from_str(text).unwrap_or(Value::String(out.clone()))),
    }
}
