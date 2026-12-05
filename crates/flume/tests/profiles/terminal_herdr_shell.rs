//! The herdr profile's pane shell under the host's own zsh, without
//! herdr: a zsh pane shell keeps the `PATH` flume set, so the program
//! the settings name is the one the account layer's `PATH` finds, under
//! the host's global zshenv and, where the host lets a test stand one in
//! a user and mount namespace of its own, under a global zshenv that
//! sets `PATH` again, as NixOS's does (29, 32, C.5).

use crate::common::*;
use flume::profiles::terminal::herdr::write_pane_shell;
use std::collections::BTreeSet;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// What the test types into the pane's shell: the program `claude` names,
/// the shell's emulation, and `ENV`, each on a line of its own.
const TYPED: &str = "command -v claude\nemulate\necho \"${ENV-unset}\"\nexit\n";

/// Run in a user and mount namespace of its own: the scratch zshenv
/// given first stood over each global zshenv the host has, the rest
/// run with that environment alone. 97 where a mount is refused, 98
/// where the host has no global zshenv to stand over.
const STOOD: &str = "zshenv=$1; shift; stood=0\n\
    for global in /etc/zshenv /etc/zsh/zshenv; do\n\
    if [ -e \"$global\" ]; then mount --bind \"$zshenv\" \"$global\" || exit 97; stood=1; fi\n\
    done\n\
    [ \"$stood\" = 1 ] || exit 98\n\
    exec env -i \"$@\"\n";

/// The host's zsh, each found once by its own path: on `PATH`, and
/// where systems keep it.
fn zshes() -> Vec<PathBuf> {
    let path = std::env::var("PATH").unwrap_or_default();
    let mut seen = BTreeSet::new();
    path.split(':')
        .map(|dir| Path::new(dir).join("zsh"))
        .chain(
            ["/bin/zsh", "/usr/bin/zsh", "/run/current-system/sw/bin/zsh"]
                .into_iter()
                .map(PathBuf::from),
        )
        .filter(|candidate| candidate.is_file())
        .filter(|candidate| candidate.canonicalize().is_ok_and(|own| seen.insert(own)))
        .collect()
}

/// A program at `path` that only says its name.
fn program(path: &Path) {
    fs::create_dir_all(path.parent().expect("the program's folder")).expect("a folder");
    fs::write(path, "#!/bin/sh\necho \"$0\"\n").expect("a program");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("made runnable");
}

/// `command` run with `TYPED` on its input, its lines given.
fn typed(mut command: Command) -> Output {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the shell runs");
    child
        .stdin
        .take()
        .expect("the shell's input")
        .write_all(TYPED.as_bytes())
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
/// the pane is given, another `claude` first on the `PATH` the scratch
/// global zshenv sets, and a home with no startup file.
struct World {
    scratch: Scratch,
}

impl World {
    fn new(label: &str) -> World {
        let scratch = Scratch::new(label);
        program(&scratch.path("account/bin/claude"));
        program(&scratch.path("host/bin/claude"));
        fs::create_dir_all(scratch.path("home")).expect("a home");
        fs::write(
            scratch.path("zshenv"),
            format!(
                "PATH={}:/usr/bin:/bin\nexport PATH\n",
                scratch.path("host/bin").display()
            ),
        )
        .expect("a global zshenv");
        World { scratch }
    }

    fn account(&self) -> String {
        self.scratch
            .path("account/bin/claude")
            .display()
            .to_string()
    }

    fn host(&self) -> String {
        self.scratch.path("host/bin/claude").display().to_string()
    }

    /// The environment flume gives the pane: the account layer's `PATH`
    /// and a home.
    fn env(&self) -> Vec<String> {
        vec![
            format!(
                "PATH={}:/usr/bin:/bin",
                self.scratch.path("account/bin").display()
            ),
            format!("HOME={}", self.scratch.path("home").display()),
        ]
    }

    /// The pane shell for the login shell `zsh`, in a start's folder of
    /// its own.
    fn pane_shell(&self, n: usize, zsh: &Path) -> PathBuf {
        let start = self.scratch.path(&format!("start-{n}"));
        fs::create_dir_all(&start).expect("the start's folder");
        write_pane_shell(&start, &zsh.display().to_string()).expect("the pane's shell")
    }

    /// `program` and its `arguments` run under the scratch global
    /// zshenv, with the pane's environment alone; none where this host
    /// cannot stand it, saying why.
    fn under_stood_zshenv(&self, program: &Path, arguments: &[&str]) -> Option<Output> {
        if !cfg!(target_os = "linux") {
            eprintln!("skipped: a global zshenv is stood only in a Linux namespace");
            return None;
        }
        let mut command = Command::new("unshare");
        command
            .args([
                "--user",
                "--map-root-user",
                "--mount",
                "sh",
                "-c",
                STOOD,
                "sh",
            ])
            .arg(self.scratch.path("zshenv"))
            .args(self.env())
            .arg(program)
            .args(arguments);
        let output = typed(command);
        match output.status.code() {
            Some(0) => Some(output),
            Some(98) => {
                eprintln!("skipped: this host has no global zshenv to stand over");
                None
            }
            code => {
                eprintln!(
                    "skipped: this host stands no global zshenv in a namespace ({code:?}): {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                None
            }
        }
    }
}

#[test]
fn a_zsh_pane_shell_keeps_the_path_flume_set_under_the_hosts_global_zshenv() {
    // 29, 32, C.5: under the host's own global zshenv, whatever it does
    // with `PATH`, the pane's zsh finds the account layer's program, in
    // zsh's own emulation, with no `ENV` left for what runs in it.
    let world = World::new("pane-shell-host");
    let zshes = zshes();
    if zshes.is_empty() {
        eprintln!("skipped: this host has no zsh");
    }
    for (n, zsh) in zshes.iter().enumerate() {
        let shell = world.pane_shell(n, zsh);
        let mut command = Command::new(&shell);
        command.env_clear();
        for pair in world.env() {
            let (name, value) = pair.split_once('=').expect("a variable");
            command.env(name, value);
        }
        let output = typed(command);
        assert_eq!(
            lines(&output),
            [world.account(), "zsh".to_string(), "unset".to_string()],
            "under {}: {}",
            zsh.display(),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn a_zsh_pane_shell_keeps_the_path_flume_set_under_a_global_zshenv_that_sets_it_again() {
    // 29, 32, C.5: a global zshenv that sets `PATH` again, as NixOS's
    // does where `__NIXOS_SET_ENVIRONMENT_DONE` is unset, is read by zsh
    // whatever its options, `-f` among them: there the zsh finds the
    // host's `claude`, and the pane's shell the account layer's.
    let world = World::new("pane-shell-stood");
    for (n, zsh) in zshes().iter().enumerate() {
        let Some(bare) = world.under_stood_zshenv(zsh, &["-f"]) else {
            return;
        };
        if lines(&bare).first() != Some(&world.host()) {
            eprintln!(
                "skipped: {} reads no global zshenv the test stands: {:?}",
                zsh.display(),
                lines(&bare)
            );
            continue;
        }
        let shell = world.pane_shell(n, zsh);
        let pane = world
            .under_stood_zshenv(&shell, &[])
            .expect("the pane's shell under the stood zshenv");
        assert_eq!(
            lines(&pane),
            [world.account(), "zsh".to_string(), "unset".to_string()],
            "under {}: {}",
            zsh.display(),
            String::from_utf8_lossy(&pane.stderr)
        );
    }
}
