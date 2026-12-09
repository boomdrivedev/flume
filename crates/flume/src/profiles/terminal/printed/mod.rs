//! The terminal profile that prints the command. Open answers the
//! command, the prompt carried in it, for a person to run in the place,
//! and status gives it with the agent. Send and close are refused, so a
//! message is refused and a prompt not received is never begun
//! (a-message-reaches-a-waiting-agent-or-nothing-at-all). So is every send
//! to a recipient's session, which it holds none of, so every end stays
//! pending, read from status, a wait or the inbox. State is unknown from
//! the terminal: the core reads the agent stopped once its own record says
//! the session ended. Screen is nothing. Tidy and show do nothing, as it
//! makes nothing and shows no clue. It settles nothing
//! (no-terminal-settles-a-place). It names no session, and attach
//! refuses, since it holds no session a person can be shown, and runs
//! answers it holds no part, in the same words. agents_in keeps the seam's
//! default, not read, since it holds no agent a name finds, so a standing
//! agent is never found under it and nothing is run. Relay refuses, since
//! it holds no part of a terminal a person can be shown, running nothing.
//! A command printed once for an identity is printed for it never again,
//! kept as a mark in the place's own folder. The command's environment is
//! kept beside the mark in a file the host's user alone may read, which
//! the line names, so no value of it, a secret's or a token's, is
//! printed. A command stage's run is printed as an agent's command is, its
//! program and its script each quoted, for a person to run in the place,
//! and its state is unknown as an agent's is, so an unread run fails
//! nothing.

use crate::shell;
use flume_seams::{
    AgentCommand, AgentState, Attached, Closed, Clues, Identity, OpenIn, Opened, PlaceRef, Relay,
    Sent, SessionRuns, Shown, ShownAt, Terminal, TerminalTidy, ToSession, View,
};
use std::fs::{self, OpenOptions};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

/// The profile's name in the host's configuration, `[host] terminal`, and
/// the one bound where it names none.
pub const NAME: &str = "printed";

/// Why attach refuses and runs holds no part: its agents run in the
/// commands it printed.
const NO_SESSION: &str = "the printed command holds no session a person can be shown; its agents run in the commands it printed";

/// Why relay refuses: no part of the printed command's is a terminal a
/// person can be shown.
pub const NO_RELAY: &str = "the printed command holds no part of a terminal a person can be shown; its agents run in the commands it printed";

/// The terminal that prints each agent's command for a person to run.
#[derive(Clone, Copy, Debug, Default)]
pub struct Printed;

/// Where the command printed for `identity` is marked in the place's
/// folder.
fn mark(folder: &str, identity: &Identity) -> PathBuf {
    Path::new(folder)
        .join("printed")
        .join(identity.to_string().replace('/', "%"))
}

/// Where the environment of the command printed for `identity` is kept,
/// beside its mark: the line names the file and never a value, since a
/// value may be a secret.
fn environment(folder: &str, identity: &Identity) -> PathBuf {
    let mut path = mark(folder, identity).into_os_string();
    path.push(".env");
    PathBuf::from(path)
}

/// The environment file's text: one `NAME=value` line a POSIX shell
/// reads per variable, each value quoted.
fn environment_text(command: &AgentCommand) -> String {
    command
        .env
        .iter()
        .map(|(name, value)| format!("{name}={}\n", shell::quote(value)))
        .collect()
}

/// The line a person runs: into the place, then a POSIX shell that reads
/// the command's environment from `env` over theirs and runs the program
/// with its arguments and the prompt, the command's launcher words before
/// the program, by its name as the settings give it, where it carries
/// them, so a person who runs it starts the program through flume's
/// launcher as a terminal would
/// (flume-runs-every-program-its-terminal-can-start-under-a-profile). The
/// words of the start's hold come first, before the launcher's, so a
/// person who runs it runs the program in the start's hold
/// (every-process-of-a-stages-agent-ends-with-the-agent). No
/// value of the environment is in it, only the file's path; the person's
/// own shell is left as it was.
pub fn line(place: &PlaceRef, command: &AgentCommand, env: &Path) -> String {
    let mut words: Vec<String> = vec!["cd".into(), shell::quote(&place.location), "&&".into()];
    if !command.env.is_empty() {
        words.push(shell::words([
            "sh",
            "-c",
            "set -a && . \"$0\" && set +a && exec \"$@\"",
            &env.to_string_lossy(),
        ]));
    }
    words.push(shell::words(
        command
            .hold
            .iter()
            .chain(&command.launcher)
            .map(String::as_str)
            .chain(std::iter::once(command.program.as_str()))
            .chain(command.args.iter().map(String::as_str))
            .chain(command.prompt_args.iter().map(String::as_str)),
    ));
    words.join(" ")
}

/// Writes `text` to a new file at `path` that the host's user alone may
/// read, refusing one that stands.
fn write_new(path: &Path, text: &str, private: bool) -> std::io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    if private {
        options.mode(0o600);
    }
    options.open(path)?.write_all(text.as_bytes())
}

impl Printed {
    /// The line printed for `command` under `identity`, marked once in the
    /// place's own folder with its environment beside the mark; `carried`
    /// says the line carries a prompt, as an agent's does and a run's
    /// does not.
    fn print(
        place: &PlaceRef,
        folder: &str,
        command: &AgentCommand,
        identity: &Identity,
        carried: bool,
    ) -> Opened {
        let env = environment(folder, identity);
        let printed = line(place, command, &env);
        let mark = mark(folder, identity);
        let made = mark
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| write_new(&mark, &printed, false))
            .and_then(|()| match fs::remove_file(&env) {
                Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
                _ => Ok(()),
            })
            .and_then(|()| write_new(&env, &environment_text(command), true));
        match made {
            Ok(()) => Opened::Opened {
                carried,
                printed: Some(printed),
            },
            Err(error) if error.kind() == ErrorKind::AlreadyExists => Opened::Refused {
                reason: format!("a command was printed for {identity} already"),
            },
            Err(error) => Opened::Refused {
                reason: format!("{}: {error}", mark.display()),
            },
        }
    }
}

impl Terminal for Printed {
    fn open(
        &self,
        place: &PlaceRef,
        folder: &str,
        command: &AgentCommand,
        identity: &Identity,
        _at: &OpenIn,
        _session: Option<&str>,
    ) -> Opened {
        Printed::print(place, folder, command, identity, true)
    }

    /// A command stage's run, printed as an agent's command is, with no
    /// prompt: a person runs its program and its script in the place,
    /// each word quoted, its environment read from its file.
    fn run(
        &self,
        place: &PlaceRef,
        folder: &str,
        command: &AgentCommand,
        identity: &Identity,
        _at: &OpenIn,
        _session: Option<&str>,
    ) -> Opened {
        Printed::print(place, folder, command, identity, false)
    }

    fn send(&self, _agent: &Identity, _text: &str) -> Sent {
        Sent::Refused {
            reason: "the printed command sends nothing to a running agent; nothing was typed"
                .into(),
        }
    }

    /// The printed command types into no running agent, so it keeps none
    /// open for an answer.
    fn sends(&self) -> bool {
        false
    }

    fn state(&self, _agent: &Identity) -> AgentState {
        AgentState::Unknown
    }

    fn send_to(&self, session: &str, _text: &str) -> ToSession {
        ToSession::Refused {
            reason: format!(
                "the printed command sends nothing to a session, {session} among them; nothing was typed"
            ),
        }
    }

    /// The printed command holds no session to read.
    fn session_state(&self, _session: &str) -> Option<AgentState> {
        None
    }

    fn screen(&self, _agent: &Identity) -> Option<String> {
        None
    }

    fn close(&self, agent: &Identity) -> Closed {
        Closed::Refused {
            reason: format!(
                "the printed command ends no agent: {agent} ends where a person ran it"
            ),
        }
    }

    /// The printed command makes nothing to hold an agent, so it tidies
    /// nothing.
    fn tidy(&self, _place: &PlaceRef) -> TerminalTidy {
        TerminalTidy::default()
    }

    fn kept(&self) -> Vec<String> {
        vec![]
    }

    /// Nothing beside a person's own terminal shows a clue.
    fn show(&self, _place: &PlaceRef, _clues: &Clues) -> Shown {
        Shown::ShowsNone
    }

    /// Nothing shows a clue, so nothing is shown anywhere.
    fn shown_at(&self, _place: &PlaceRef, _agent: Option<&Identity>) -> ShownAt {
        ShownAt::default()
    }

    fn session(&self) -> Option<String> {
        None
    }

    /// Its agents run in the commands it printed, so it holds no session
    /// a person can be shown in either view.
    fn attach(&self, _session: Option<&str>, _view: View) -> Attached {
        Attached::Refused {
            reason: NO_SESSION.into(),
        }
    }

    /// It holds no part, for every part asked, in attach's words, and runs
    /// nothing.
    fn runs(&self, sessions: &[Option<&str>]) -> Vec<SessionRuns> {
        sessions
            .iter()
            .map(|_| SessionRuns::NoPart {
                reason: NO_SESSION.into(),
            })
            .collect()
    }

    /// Refused: it holds no part of a terminal a person can be shown,
    /// and runs nothing.
    fn relay(&self, _agent: &Identity) -> Result<Box<dyn Relay + '_>, String> {
        Err(NO_RELAY.into())
    }
}
