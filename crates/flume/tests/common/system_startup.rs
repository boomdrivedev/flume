//! A system's shell startup files of the test's own: one scratch file
//! stood over each global startup file the host has, in a user and mount
//! namespace of the program's own, as a test of a pane's shell needs
//! where the system's files set `PATH` or an account's variable again,
//! as NixOS's `/etc/zshenv` does. Only Linux stands them, and only where
//! the host lets a user make the namespace; elsewhere a test is told
//! why, and skips.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The global startup files of zsh, bash and sh where systems keep them:
/// zsh's in `/etc` or, as Debian builds it, in `/etc/zsh`.
pub const GLOBAL_STARTUP_FILES: [&str; 9] = [
    "/etc/zshenv",
    "/etc/zprofile",
    "/etc/zshrc",
    "/etc/zsh/zshenv",
    "/etc/zsh/zprofile",
    "/etc/zsh/zshrc",
    "/etc/bashrc",
    "/etc/bash.bashrc",
    "/etc/profile",
];

/// What runs in the namespace: the file given first stood over each
/// global startup file the host has by the `mount` given second, then
/// the rest run in its place; 97 where a mount is refused, 98 where the
/// host has no global startup file.
fn stood_script() -> String {
    format!(
        "file=$1; mount=$2; shift 2; stood=0\n\
         for global in {}; do\n\
         if [ -e \"$global\" ]; then \"$mount\" --bind \"$file\" \"$global\" || exit 97; stood=1; fi\n\
         done\n\
         [ \"$stood\" = 1 ] || exit 98\n\
         exec \"$@\"\n",
        GLOBAL_STARTUP_FILES.join(" ")
    )
}

/// The host's `name`, zsh or bash, each found once by its own path: on
/// `PATH`, and where systems keep it.
pub fn shells(name: &str) -> Vec<PathBuf> {
    let path = std::env::var("PATH").unwrap_or_default();
    let mut seen = BTreeSet::new();
    path.split(':')
        .map(|dir| Path::new(dir).join(name))
        .chain(
            ["/bin", "/usr/bin", "/run/current-system/sw/bin"]
                .into_iter()
                .map(|dir| Path::new(dir).join(name)),
        )
        .filter(|candidate| candidate.is_file())
        .filter(|candidate| candidate.canonicalize().is_ok_and(|own| seen.insert(own)))
        .collect()
}

/// `name` on this process's `PATH`, by its full path.
fn on_path(name: &str) -> Option<PathBuf> {
    std::env::var("PATH")
        .unwrap_or_default()
        .split(':')
        .map(|dir| Path::new(dir).join(name))
        .find(|candidate| candidate.is_file())
}

/// The scratch file `file` stood over the system's startup files, for
/// each program a test runs under it.
pub struct Stood {
    unshare: PathBuf,
    mount: PathBuf,
    file: PathBuf,
}

impl Stood {
    /// `file` stood over the system's startup files; none where this
    /// host cannot, saying why.
    pub fn new(file: &Path) -> Option<Stood> {
        if !cfg!(target_os = "linux") {
            eprintln!("skipped: a system's startup files are stood only in a Linux namespace");
            return None;
        }
        if !GLOBAL_STARTUP_FILES
            .iter()
            .any(|global| Path::new(global).exists())
        {
            eprintln!("skipped: this host has no global startup file to stand over");
            return None;
        }
        let (Some(unshare), Some(mount)) = (on_path("unshare"), on_path("mount")) else {
            eprintln!("skipped: this host has no unshare or mount on PATH");
            return None;
        };
        let probe = file.with_extension("probe");
        std::fs::write(&probe, "").expect("a probe file");
        let made = Command::new(&unshare)
            .args(["--user", "--map-root-user", "--mount", "/bin/sh", "-c"])
            .arg("\"$1\" --bind \"$2\" \"$3\"")
            .arg("/bin/sh")
            .arg(&mount)
            .arg(file)
            .arg(&probe)
            .stdin(Stdio::null())
            .output();
        let _ = std::fs::remove_file(&probe);
        match made {
            Ok(output) if output.status.success() => Some(Stood {
                unshare,
                mount,
                file: file.to_path_buf(),
            }),
            Ok(output) => {
                eprintln!(
                    "skipped: this host makes no user and mount namespace: {}",
                    String::from_utf8_lossy(&output.stderr)
                );
                None
            }
            Err(error) => {
                eprintln!("skipped: unshare does not run: {error}");
                None
            }
        }
    }

    /// A command that runs `program` under the stood file; the test
    /// gives it its arguments and environment.
    pub fn command(&self, program: &Path) -> Command {
        let mut command = Command::new(&self.unshare);
        command
            .args(["--user", "--map-root-user", "--mount", "/bin/sh", "-c"])
            .arg(stood_script())
            .arg("/bin/sh")
            .arg(&self.file)
            .arg(&self.mount)
            .arg(program);
        command
    }
}
