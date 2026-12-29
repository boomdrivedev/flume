//! The common agent profile: the profile of every program an entry of
//! [`programs`] names that has no profile of its own, built over that
//! entry and the absolute path of the binary that runs, as Claude Code's
//! profile is (flume-runs-every-program-its-terminal-can-start-under-a-profile).
//! Its command runs the program the settings name, by its name or its
//! path, in the place: its entry's way of passing a model, an effort and
//! a mode where the settings give one, its entry's way of turning its own
//! notes on or off as `memories` says, the account's environment with
//! flume's four words over it, as Claude Code's command sets them, and
//! its entry's kind; it passes no prompt argument, answers no
//! folder-trust question and writes no file. Its way to stop short names
//! the same binary by its absolute path
//! (an-agent-stops-short-only-through-flume-with-its-starts-secret). A
//! model, an effort or a mode its entry names no way to pass is refused
//! naming the program. It builds none of the agent seam's parts, the
//! seam's default, so the core reads its start from flume's launcher and
//! its received, asking, own work and last words from its terminal,
//! asking it nothing of them, and status names all fifteen degraded with
//! the agent. Every reading answers as the seam's default
//! where it is asked, and nothing of the terminal is read here
//! (code-outside-a-profile-names-no-tool).
//!
//! [`programs`]: super::programs

use super::claude::{AGENT, PLACE, SECRET, STAGE};
use super::programs::Program;
use crate::shell::quote;
use flume_seams::{
    Agent, AgentCommand, Guarded, Identity, Memories, MemoriesWay, ModeEntry, PerProgram, PlaceRef,
    Reading, Received, Secret, Settings,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// The common profile over one entry.
#[derive(Clone, Debug)]
pub struct Common {
    entry: &'static Program,
    /// The binary its way to stop short names, by its absolute path.
    binary: PathBuf,
}

impl Common {
    /// The common profile over `entry`, its way to stop short naming the
    /// binary that runs.
    pub fn of_host(entry: &'static Program) -> Common {
        let binary = std::env::current_exe()
            .and_then(fs::canonicalize)
            .unwrap_or_else(|_| PathBuf::from("flume"));
        Common::new(entry, &binary)
    }

    /// The common profile over `entry`, its way to stop short naming
    /// `binary`.
    pub fn new(entry: &'static Program, binary: &Path) -> Common {
        Common {
            entry,
            binary: binary.to_path_buf(),
        }
    }

    /// The entry it runs.
    pub fn entry(&self) -> &'static Program {
        self.entry
    }

    /// Words refusing `what`, a model, an effort or a mode, which its
    /// entry names no way to give its program.
    fn no_way(&self, what: &str) -> String {
        format!(
            "the entry for `{}` names no way to give it {what}",
            self.entry.name
        )
    }
}

impl Agent for Common {
    /// The program the settings name, its entry's name where they name
    /// none, in the place: the model, the effort and the mode its entry
    /// names a way for, where the settings give them, flume's four words
    /// over the account's environment, its entry's kind, and no prompt
    /// argument, folder-trust answer or file.
    fn command(
        &self,
        _folder: &str,
        settings: &Settings,
        _standing: Option<&str>,
        mode: Option<&str>,
        _own: &BTreeMap<String, serde_json::Value>,
        _holds: &flume_seams::Held,
        _resume: Option<&str>,
        env: &BTreeMap<String, String>,
        place: &PlaceRef,
        identity: &Identity,
        secret: &Secret,
        _prompt: &str,
    ) -> AgentCommand {
        let mut args = vec![];
        if let (Some(flag), Some(model)) = (
            self.entry.model,
            settings.model.as_ref().and_then(PerProgram::one),
        ) {
            args.extend([flag.to_string(), model.to_string()]);
        }
        if let (Some(effort), Some(word)) = (
            self.entry.effort,
            settings.effort.as_ref().and_then(PerProgram::one),
        ) {
            args.extend([effort.flag.to_string(), word.to_string()]);
        }
        if let (Some(_), Some(mode)) = (self.entry.modes, mode) {
            args.push(mode.to_string());
        }
        if let Some(switch) = self.entry.memories {
            let words = match settings.memories.unwrap_or_default() {
                Memories::Program => switch.on,
                Memories::Off => switch.off,
            };
            args.extend(words.iter().map(|word| word.to_string()));
        }
        let mut env = env.clone();
        env.insert(AGENT.into(), identity.to_string());
        env.insert(SECRET.into(), secret.0.clone());
        env.insert(PLACE.into(), place.location.clone());
        env.insert(STAGE.into(), identity.stage.clone());
        AgentCommand {
            session: Default::default(),
            unwritten: None,
            program: settings
                .program
                .clone()
                .unwrap_or_else(|| self.entry.name.to_string()),
            args,
            env,
            prompt_args: vec![],
            folder_trust: None,
            kind: self.kind().map(str::to_string),
            files: BTreeMap::new(),
            launcher: vec![],
            hold: vec![],
        }
    }

    fn started(&self, _folder: &str, _agent: &Identity) -> Reading {
        Reading::Unknown
    }

    fn received(&self, _folder: &str, _agent: &Identity, _text: &str) -> Received {
        Received::Unknown
    }

    fn asking(&self, _folder: &str, _agent: &Identity) -> Reading {
        Reading::Unknown
    }

    fn own_work(&self, _folder: &str, _agent: &Identity) -> Reading {
        Reading::Unknown
    }

    fn last_words(&self, _folder: &str, _agent: &Identity) -> Option<String> {
        None
    }

    /// The value its entry maps each of flume's four to; every entry
    /// refused naming the program where its entry names no way to give a
    /// mode, and a program's own value refused, since no entry lists one.
    fn mode(&self, entry: &ModeEntry) -> Result<String, String> {
        let Some(modes) = self.entry.modes else {
            return Err(self.no_way("a mode"));
        };
        match entry {
            ModeEntry::Flume(mode) => modes
                .iter()
                .find(|(each, _)| each == mode)
                .map(|(_, value)| value.to_string())
                .ok_or_else(|| self.no_way(&format!("the mode `{mode}`"))),
            ModeEntry::Own(value) => Err(format!(
                "the entry for `{}` names no value of its own, `{value}` among them",
                self.entry.name
            )),
        }
    }

    /// Every name, passed as written, where its entry names a way to give
    /// a model; every name refused naming the program otherwise.
    fn model(&self, _name: &str) -> Result<(), String> {
        match self.entry.model {
            Some(_) => Ok(()),
            None => Err(self.no_way("a model")),
        }
    }

    /// Whether its entry names a way to turn its program's notes on and
    /// off.
    fn memories(&self) -> MemoriesWay {
        match self.entry.memories {
            Some(_) => MemoriesWay::Switched,
            None => MemoriesWay::NotPassed,
        }
    }

    /// Its entry's kind, by which the terminal starts it.
    fn kind(&self) -> Option<&str> {
        Some(self.entry.kind)
    }

    /// Each word its entry's release takes, any other refused naming it,
    /// the program and the words; every word refused naming the program
    /// where its entry names no way to give an effort.
    fn effort(&self, word: &str) -> Result<(), String> {
        let Some(effort) = self.entry.effort else {
            return Err(self.no_way("an effort"));
        };
        if effort.words.contains(&word) {
            Ok(())
        } else {
            Err(format!(
                "`{word}` is no effort `{}` takes, which are {}",
                self.entry.name,
                effort.words.join(", ")
            ))
        }
    }

    /// `flume needs`, naming the binary that started the agent by its
    /// absolute path (each-prompt-gives-its-agent-the-one-way-to-stop-short).
    fn stop_short(&self, _agent: &Identity) -> String {
        let flume = quote(&self.binary.to_string_lossy());
        format!(
            "run `{flume} needs \"<words>\"` when you cannot go on without an answer, saying what you need, or `{flume} needs --found \"<words>\"` when you found work a stage before this one must do again, saying what you found; then stop. Where the answers to your question can be picked, or it has more than one part, ask it as a set in place of the words: `{flume} needs --set <file>`, or `--set -` for standard input, in the form that `{flume} needs --help` gives."
        )
    }

    /// `--to <name>` given to `flume needs`, naming the binary as
    /// [`Common::stop_short`] does.
    fn stop_short_to(&self) -> String {
        let flume = quote(&self.binary.to_string_lossy());
        format!(
            "name it with `--to`, as `{flume} needs --to <name> \"<words>\"` or `{flume} needs --found --to <name> \"<words>\"`, the name written as listed here"
        )
    }

    fn guard(&self, _folder: &str, _agent: &Identity) -> Guarded {
        Guarded::NotOffered
    }
}
