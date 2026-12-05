//! The herdr profile's pane shell under the host's own zsh, without
//! herdr: a zsh pane shell keeps the environment flume gave it, `PATH`
//! and the account's variables, so the program the settings name is the
//! one the account layer's `PATH` finds. It does so under the host's
//! global startup files and, where the host lets a test stand its own
//! in a user and mount namespace, under global startup files that set
//! `PATH` and an account's variable again, as NixOS's `/etc/zshenv`
//! does; and a pane shell of each login shell run under a login shell
//! that sets `PATH` again sets the `PATH` flume gave it itself
//! (`an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment`).

use crate::common::system_startup::{shells, Stood};
use crate::common::*;
use flume::profiles::terminal::herdr::write_pane_shell;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// What the test types into the pane's shell: the program `claude` names,
/// the account's variable, the shell's emulation, and `ENV`, each on a
/// line of its own.
const TYPED: &str =
    "command -v claude\necho \"$ACCOUNT_VALUE\"\nemulate\necho \"${ENV-unset}\"\nexit\n";

/// What the test types into a pane's shell of any login shell: its
/// `PATH` and the program `claude` names, each on a line of its own.
const PATH_TYPED: &str = "echo \"$PATH\"\ncommand -v claude\nexit\n";

/// A program at `path` that only says its name.
fn program(path: &Path) {
    fs::create_dir_all(path.parent().expect("the program's folder")).expect("a folder");
    fs::write(path, "#!/bin/sh\necho \"$0\"\n").expect("a program");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("made runnable");
}

/// `command`, under the pane's environment alone, with `TYPED` on its
/// input.
fn typed(command: Command, env: &[(String, String)]) -> Output {
    typed_lines(command, env, TYPED)
}

/// `command`, under the pane's environment alone, with `text` on its
/// input.
fn typed_lines(mut command: Command, env: &[(String, String)], text: &str) -> Output {
    let mut child = command
        .env_clear()
        .envs(env.iter().cloned())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the shell runs");
    child
        .stdin
        .take()
        .expect("the shell's input")
        .write_all(text.as_bytes())
        .expect("the lines typed");
    child.wait_with_output().expect("the shell's output")
}

fn lines(output: &Output) -> Vec<String> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::to_string)
        .collect()
}

/// The world of one test: the account layer's `claude` on the `PATH`
/// the pane is given, with the account's variable; and a system startup
/// file that puts another `claude` first on `PATH` and sets the
/// variable again.
struct World {
    scratch: Scratch,
}

impl World {
    fn new(label: &str) -> World {
        let scratch = Scratch::new(label);
        program(&scratch.path("account/bin/claude"));
        program(&scratch.path("system/bin/claude"));
        fs::create_dir_all(scratch.path("home")).expect("a home");
        fs::write(
            scratch.path("startup"),
            format!(
                "PATH={}:/usr/bin:/bin\nexport PATH\nACCOUNT_VALUE=system\nexport ACCOUNT_VALUE\n",
                scratch.path("system/bin").display()
            ),
        )
        .expect("a system's startup file");
        World { scratch }
    }

    /// What the pane's shell says when it keeps the environment flume
    /// gave it, in zsh's own emulation with no `ENV` left.
    fn kept(&self) -> Vec<String> {
        [
            self.scratch
                .path("account/bin/claude")
                .display()
                .to_string(),
            "account".to_string(),
            "zsh".to_string(),
            "unset".to_string(),
        ]
        .to_vec()
    }

    fn system(&self) -> String {
        self.scratch.path("system/bin/claude").display().to_string()
    }

    /// The `PATH` flume gives the pane, the account layer's.
    fn path(&self) -> String {
        format!(
            "{}:/usr/bin:/bin",
            self.scratch.path("account/bin").display()
        )
    }

    /// The environment flume gives the pane: the account layer's `PATH`,
    /// the account's variable and a home.
    fn env(&self) -> Vec<(String, String)> {
        vec![
            ("PATH".to_string(), self.path()),
            ("ACCOUNT_VALUE".to_string(), "account".to_string()),
            (
                "HOME".to_string(),
                self.scratch.path("home").display().to_string(),
            ),
        ]
    }

    /// The pane shell for the login shell `login`, in a start's folder of
    /// its own, setting the `PATH` flume gives the pane.
    fn pane_shell(&self, n: usize, login: &Path) -> PathBuf {
        let start = self.scratch.path(&format!("start-{n}"));
        fs::create_dir_all(&start).expect("the start's folder");
        write_pane_shell(&start, &login.display().to_string(), &self.path())
            .expect("the pane's shell")
    }
}

#[test]
fn a_zsh_pane_shell_keeps_the_environment_flume_gave_it_under_the_hosts_startup_files() {
    // Under the host's own global startup files, whatever they do, the
    // pane's zsh finds the account layer's program and keeps the
    // account's variable, in zsh's own emulation, with no `ENV` left for
    // what runs in it.
    let world = World::new("pane-shell-host");
    let zshes = shells("zsh");
    if zshes.is_empty() {
        eprintln!("skipped: this host has no zsh");
    }
    for (n, zsh) in zshes.iter().enumerate() {
        let output = typed(Command::new(world.pane_shell(n, zsh)), &world.env());
        assert_eq!(
            lines(&output),
            world.kept(),
            "under {}: {}",
            zsh.display(),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn a_zsh_pane_shell_keeps_the_environment_flume_gave_it_under_a_systems_zshenv_that_sets_it_again()
{
    // A system's zshenv that sets `PATH` again, as NixOS's does where
    // `__NIXOS_SET_ENVIRONMENT_DONE` is unset, is read by zsh whatever
    // its options, `-f` among them: there that zsh finds the system's
    // `claude`, and the pane's shell the account layer's, with the
    // account's variable.
    let world = World::new("pane-shell-stood");
    let Some(stood) = Stood::new(&world.scratch.path("startup")) else {
        return;
    };
    for (n, zsh) in shells("zsh").iter().enumerate() {
        let mut bare = stood.command(zsh);
        bare.arg("-f");
        let bare = typed(bare, &world.env());
        if lines(&bare).first() != Some(&world.system()) {
            eprintln!(
                "skipped: {} reads no global zshenv the test stands: {:?}",
                zsh.display(),
                lines(&bare)
            );
            continue;
        }
        let pane = typed(stood.command(&world.pane_shell(n, zsh)), &world.env());
        assert_eq!(
            lines(&pane),
            world.kept(),
            "under {}: {}",
            zsh.display(),
            String::from_utf8_lossy(&pane.stderr)
        );
    }
}

#[test]
fn a_pane_shell_run_under_a_login_shell_that_sets_path_again_sets_flumes_path_itself() {
    // herdr may run the pane's shell under another, as a login shell
    // whose profile sets `PATH` again, with the system's `claude` first,
    // and then runs the pane's own shell: under zsh, bash and sh, the
    // pane's shell sets the `PATH` flume gave it again itself, and finds
    // the account layer's program.
    let world = World::new("pane-shell-wrapped");
    let logins: Vec<PathBuf> = shells("zsh")
        .into_iter()
        .chain(shells("bash"))
        .chain([PathBuf::from("/bin/sh")])
        .collect();
    for (n, login) in logins.iter().enumerate() {
        let mut wrapped = Command::new("/bin/sh");
        wrapped
            .arg("-c")
            .arg(format!(
                "PATH={}:/usr/bin:/bin\nexport PATH\nexec \"$0\"",
                world.scratch.path("system/bin").display()
            ))
            .arg(world.pane_shell(n, login));
        let output = typed_lines(wrapped, &world.env(), PATH_TYPED);
        assert_eq!(
            lines(&output),
            [
                world.path(),
                world
                    .scratch
                    .path("account/bin/claude")
                    .display()
                    .to_string(),
            ],
            "under {}: {}",
            login.display(),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
