//! A command as flume host runs it. A command that acts on a place acts on
//! nothing itself: it sends flume host its words with what its own process
//! alone knows, a [`CommandAsk`], and flume host runs the same command code
//! over its own engine and stores, then gives back what the command prints
//! and its exit, a [`Said`] (each-command-of-flume-asks-flume-host).
//!
//! The command code takes its environment, its folder and the files that
//! only its process can open from one value, the [`Caller`], whichever
//! process runs it. A read that a profile makes as the core is built, the
//! recipient or the terminal's session among them, takes them through
//! [`var`], which answers for the caller whose command runs.
//!
//! An ask holds an agent's secret in its environment, so nothing prints one:
//! its `Debug` form gives its id alone.

use super::{Env, Outcome, AGENT, PLACE, SECRET};
use crate::git::ChildCall;
use flume_core::Engine;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::{BTreeMap, VecDeque};
use std::future::Future;
use std::io::{Error, ErrorKind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tokio::sync::OnceCell;
use weir_bounded::Halt;

/// The variables that a command's code reads of its caller, by name: the
/// agent's identity, secret and place, the recipient, and those that name
/// the terminal's session it runs in, as the terminal profiles read them.
/// An ask carries these and no other variable of its process.
pub fn names() -> Vec<&'static str> {
    let mut names = vec![AGENT, SECRET, PLACE, crate::host::RECIPIENT];
    names.extend(crate::profiles::session_variables());
    names
}

/// One command that a client asks flume host to run.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandAsk {
    /// The request's id, a UUID that the command makes. flume host runs an
    /// id once, and answers each later ask of it with the first's answer.
    pub id: String,
    /// The words after the program's name.
    pub args: Vec<String>,
    /// Each variable of [`names`] that the command's process sets.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// The folder the command runs in; none where it cannot be read.
    #[serde(default)]
    pub folder: Option<String>,
    /// The text of each file that the words name and only the command's
    /// process can open, its standard input among them, by the path given.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub files: BTreeMap<String, String>,
}

impl std::fmt::Debug for CommandAsk {
    /// The ask's id alone: its environment holds an agent's secret, and its
    /// words can hold anything.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CommandAsk")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// Whether only the process that is given `path` can open what it names: a
/// descriptor of the process's own, as `/dev/stdin` is.
fn of_one_process(path: &Path) -> bool {
    path.starts_with("/dev") || path.starts_with("/proc")
}

impl CommandAsk {
    /// The ask of the command `words`, its program's name first, for
    /// `caller`, with an id of its own. `files` are the files that the words
    /// name and the command reads as text: those that only this process can
    /// open are read now. Refused where a word or the folder is not UTF-8
    /// text, or such a file does not read, before anything is asked.
    pub(super) fn of(
        words: &[std::ffi::OsString],
        caller: &Caller<'_>,
        files: &[(&str, &Path)],
    ) -> Result<CommandAsk, String> {
        let args = words
            .iter()
            .skip(1)
            .enumerate()
            .map(|(at, word)| {
                word.to_str().map(str::to_string).ok_or_else(|| {
                    format!(
                        "the command's word {} is not UTF-8 text, which flume host takes; nothing was asked",
                        at + 1
                    )
                })
            })
            .collect::<Result<_, _>>()?;
        let folder = caller
            .folder
            .as_ref()
            .ok()
            .map(|folder| {
                folder.to_str().map(str::to_string).ok_or_else(|| {
                    format!(
                        "the folder {} is not UTF-8 text, which flume host takes; nothing was asked",
                        folder.display()
                    )
                })
            })
            .transpose()?;
        let mut held = BTreeMap::new();
        for (what, path) in files {
            let name = path.to_string_lossy().into_owned();
            if !of_one_process(path) || held.contains_key(&name) {
                continue;
            }
            let text = caller
                .text(path)
                .map_err(|error| format!("{what} {}: {error}", path.display()))?;
            held.insert(name, text);
        }
        Ok(CommandAsk {
            id: uuid::Uuid::new_v4().to_string(),
            args,
            env: names()
                .into_iter()
                .filter_map(|name| Some((name.to_string(), (caller.env)(name)?)))
                .collect(),
            folder,
            files: held,
        })
    }
}

/// Who a command runs for: its environment, the folder it runs in, and what
/// only its own process can read, whichever process runs its code.
pub struct Caller<'a> {
    /// A variable's value by its name.
    pub(super) env: &'a Env<'a>,
    /// The folder the command runs in, or why it cannot be read.
    pub(super) folder: super::place::Folder,
    /// The files that the command's process read for flume host, where
    /// flume host runs the command.
    files: Option<&'a BTreeMap<String, String>>,
    /// Whether no one waits for the command's answer any more, where flume
    /// host runs it.
    unattended: Option<&'a dyn Fn() -> bool>,
}

impl<'a> Caller<'a> {
    /// This process as its own caller, its environment read through `env`.
    pub fn of_process(env: &'a Env<'a>) -> Caller<'a> {
        Caller::at(env, super::place::working())
    }

    /// The caller whose environment `env` reads, in `folder`.
    pub fn at(env: &'a Env<'a>, folder: Result<PathBuf, String>) -> Caller<'a> {
        Caller {
            env,
            folder,
            files: None,
            unattended: None,
        }
    }

    /// Whether a wait goes on for no one, where flume host runs the
    /// command; none where the command waits in its own process.
    pub(super) fn unattended(&self) -> Option<bool> {
        self.unattended.map(|unattended| unattended())
    }

    /// The bytes of the file at `path`, taken from the caller's folder where
    /// it is relative. One that only the command's process can open is the
    /// text that process read, and never flume host's own.
    pub(super) fn read(&self, path: &Path) -> std::io::Result<Vec<u8>> {
        if let (Some(files), true) = (self.files, of_one_process(path)) {
            return files
                .get(path.to_string_lossy().as_ref())
                .map(|text| text.clone().into_bytes())
                .ok_or_else(|| {
                    Error::new(
                        ErrorKind::NotFound,
                        "only the command's process can open it",
                    )
                });
        }
        std::fs::read(super::place::absolute(path, &self.folder).map_err(Error::other)?)
    }

    /// The text of the file at `path`, read as [`Caller::read`] reads it.
    pub(super) fn text(&self, path: &Path) -> std::io::Result<String> {
        String::from_utf8(self.read(path)?)
            .map_err(|_| Error::new(ErrorKind::InvalidData, "stream did not contain valid UTF-8"))
    }

    /// `path` as an absolute one of the caller's, for a file that is read
    /// later. Refused where only the command's process can open it and flume
    /// host runs the command.
    pub(super) fn absolute(&self, path: &Path) -> Result<PathBuf, String> {
        if self.files.is_some() && of_one_process(path) {
            return Err(
                "flume host reads this file, and only the command's process can open it: name a file of a folder"
                    .into(),
            );
        }
        std::path::absolute(super::place::absolute(path, &self.folder)?)
            .map_err(|error| error.to_string())
    }
}

thread_local! {
    /// The variables of the ask whose command runs on this thread.
    static HERE: RefCell<Option<BTreeMap<String, String>>> = const { RefCell::new(None) };
}

/// The value of the variable `name` for the command that runs on this
/// thread: the asking command's for one of [`names`] where flume host runs
/// an ask, unset where that command sets none, and this process's own
/// otherwise. A profile that reads its caller's recipient or session reads
/// it here.
pub fn var(name: &str) -> Option<String> {
    HERE.with_borrow(|here| match here {
        Some(env) if names().contains(&name) => env.get(name).cloned(),
        _ => super::process_env(name),
    })
}

/// Runs `call` with [`var`] answering from `env`, and then as before, also
/// where `call` panics.
fn within<T>(env: &BTreeMap<String, String>, call: impl FnOnce() -> T) -> T {
    struct Restore(Option<BTreeMap<String, String>>);
    impl Drop for Restore {
        fn drop(&mut self) {
            HERE.set(self.0.take());
        }
    }
    let _restore = Restore(HERE.replace(Some(env.clone())));
    call()
}

/// Runs the command that `ask` holds, in flume host: each core built by
/// `build`, flume host's own, its git run through `calls`. `unattended`
/// says whether no one waits for the answer any more, which ends a wait and
/// nothing else. Words that name no command which flume host runs for
/// another process are refused.
pub fn run(
    ask: &CommandAsk,
    build: &dyn Fn() -> Result<Engine, String>,
    calls: &ChildCall,
    unattended: &dyn Fn() -> bool,
) -> Result<Said, String> {
    within(&ask.env, || {
        let caller = Caller {
            env: &var,
            folder: ask
                .folder
                .as_ref()
                .map(PathBuf::from)
                .ok_or_else(|| "the command's working directory cannot be read".into()),
            files: Some(&ask.files),
            unattended: Some(unattended),
        };
        super::run_asked(&ask.args, &caller, build, &|| Ok(calls.clone()))
    })
    .map(|outcome| Said::of(&outcome))
}

/// What a command said, a line at a time, and its exit, as flume host sends
/// it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Said {
    /// The lines for the command's output.
    pub out: Vec<String>,
    /// The lines for its error stream.
    pub err: Vec<String>,
    pub code: u8,
}

impl Said {
    /// The lines of `outcome`, which [`Said::outcome`] gives back as it was.
    fn of(outcome: &Outcome) -> Said {
        let lines: Vec<String> = match outcome.text.as_str() {
            "" => vec![],
            text => text.split('\n').map(str::to_string).collect(),
        };
        let (out, err) = match outcome.usage {
            true => (vec![], lines),
            false => (lines, vec![]),
        };
        Said {
            out,
            err,
            code: outcome.code,
        }
    }

    /// The command's outcome. A command's words go to one stream, its error
    /// stream's where any line is for it.
    pub fn outcome(self) -> Outcome {
        let usage = !self.err.is_empty();
        Outcome {
            text: if usage { self.err } else { self.out }.join("\n"),
            usage,
            code: self.code,
        }
    }
}

/// The most answers that flume host keeps of commands that ended. A command
/// that got no answer asks again at once, so an old one is of no use.
const KEPT: usize = 256;

/// flume host's memory of the commands it was asked, by their ids: each runs
/// once while flume host runs, and each ask of its id gets the one answer.
/// The newest [`KEPT`] answers are kept, and every command that still runs.
#[derive(Default)]
pub struct Answers(Mutex<Memory>);

#[derive(Default)]
struct Memory {
    acts: BTreeMap<String, Arc<Act>>,
    /// The ids in the order in which they were first asked.
    order: VecDeque<String>,
}

/// One command that flume host was asked.
#[derive(Default)]
struct Act {
    askers: Mutex<Askers>,
    said: OnceCell<Result<Said, String>>,
}

/// Those who wait for a command's answer.
#[derive(Default)]
struct Askers {
    /// One for each ask, set once its client left.
    left: Vec<Halt>,
    /// The command was told that no one waits for it.
    over: bool,
}

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Act {
    /// Adds an asker, whose client left once `left` is set; false where the
    /// command was told already that no one waits for it.
    fn join(&self, left: &Halt) -> bool {
        let mut askers = held(&self.askers);
        if !askers.over {
            askers.left.push(left.clone());
        }
        !askers.over
    }

    /// Whether each asker's client left. A command that is told so gives an
    /// answer for no one, so a later ask of its id runs it anew.
    fn unattended(&self) -> bool {
        let mut askers = held(&self.askers);
        askers.over = askers.over || askers.left.iter().all(Halt::halted);
        askers.over
    }
}

impl Answers {
    /// The answer to the ask `id`: that of `run`, which runs the command and
    /// is given what says that no one waits for it, where the id is new, and
    /// otherwise the answer of its first ask, once there is one. `left` is
    /// set once this ask's client left.
    pub async fn once<F>(
        &self,
        id: &str,
        left: Halt,
        run: impl FnOnce(Arc<dyn Fn() -> bool + Send + Sync>) -> F,
    ) -> Result<Said, String>
    where
        F: Future<Output = Result<Said, String>>,
    {
        let act = self.act(id, &left);
        let asked = act.clone();
        act.said
            .get_or_init(|| run(Arc::new(move || asked.unattended())))
            .await
            .clone()
    }

    /// The command of the id `id`, joined by the asker of `left`.
    fn act(&self, id: &str, left: &Halt) -> Arc<Act> {
        let mut memory = held(&self.0);
        if let Some(act) = memory.acts.get(id) {
            if act.join(left) {
                return act.clone();
            }
        }
        let act = Arc::new(Act::default());
        act.join(left);
        if memory.acts.insert(id.to_string(), act.clone()).is_none() {
            memory.order.push_back(id.to_string());
        }
        let Memory { acts, order } = &mut *memory;
        while acts.len() > KEPT {
            let ended = order
                .iter()
                .position(|id| acts.get(id).is_none_or(|act| act.said.initialized()));
            let Some(id) = ended.and_then(|at| order.remove(at)) else {
                break;
            };
            acts.remove(&id);
        }
        act
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn said(words: &str) -> Said {
        Said {
            out: vec![words.into()],
            ..Said::default()
        }
    }

    #[test]
    fn an_outcome_comes_back_as_it_was() {
        for (text, usage, code) in [
            ("", false, 0),
            ("one line", false, 0),
            ("two\nlines", false, 1),
            ("a last line's end\n", false, 3),
            ("\nan empty line first", false, 0),
            ("error: words\n\nfor the error stream\n", true, 2),
        ] {
            let outcome = Outcome {
                text: text.into(),
                usage,
                code,
            };
            assert_eq!(Said::of(&outcome).outcome(), outcome, "{text:?}");
        }
    }

    #[test]
    fn an_asks_debug_form_gives_its_id_alone() {
        let ask = CommandAsk {
            id: "the-id".into(),
            args: vec!["needs".into(), "the-words".into()],
            env: [(SECRET.to_string(), "the-secret".to_string())].into(),
            folder: Some("/the-folder".into()),
            files: [("/dev/stdin".to_string(), "the-file".to_string())].into(),
        };
        let shown = format!("{ask:?}");
        assert!(shown.contains("the-id"), "{shown}");
        for hidden in ["the-secret", "the-words", "the-folder", "the-file"] {
            assert!(!shown.contains(hidden), "{shown}");
        }
    }

    #[test]
    fn a_variable_is_the_callers_while_its_command_runs() {
        // One that the ask leaves out is unset, whatever this process sets,
        // and a name that no ask carries is this process's own.
        let env = BTreeMap::from([(SECRET.to_string(), "s".to_string())]);
        let path = super::super::process_env("PATH");
        let before = var(SECRET);
        within(&env, || {
            assert_eq!(var(SECRET).as_deref(), Some("s"));
            assert_eq!(var(AGENT), None);
            assert_eq!(var("PATH"), path);
        });
        assert_eq!(var(SECRET), before);
    }

    #[test]
    fn a_file_of_one_process_is_the_one_the_ask_carries() {
        let env = |_: &str| None;
        let files = BTreeMap::from([("/dev/stdin".to_string(), "the brief".to_string())]);
        let caller = Caller {
            files: Some(&files),
            ..Caller::at(&env, Ok("/nowhere".into()))
        };
        assert_eq!(caller.text(Path::new("/dev/stdin")).unwrap(), "the brief");
        assert!(caller.text(Path::new("/dev/fd/9")).is_err());
        assert!(caller.absolute(Path::new("/dev/stdin")).is_err());
        assert_eq!(
            caller.absolute(Path::new("kinds.toml")).unwrap(),
            PathBuf::from("/nowhere/kinds.toml")
        );
    }

    #[tokio::test]
    async fn each_ask_of_one_id_gets_the_first_ones_answer() {
        let (answers, ran) = (&Answers::default(), &AtomicUsize::new(0));
        let ask = |id: &'static str, words: &'static str| {
            answers.once(id, Halt::default(), move |_| async move {
                ran.fetch_add(1, Ordering::SeqCst);
                tokio::task::yield_now().await;
                Ok(said(words))
            })
        };
        let (first, second) = tokio::join!(ask("a", "first"), ask("a", "second"));
        assert_eq!((first, second), (Ok(said("first")), Ok(said("first"))));
        assert_eq!(ask("a", "third").await, Ok(said("first")));
        assert_eq!(ran.load(Ordering::SeqCst), 1);
        assert_eq!(ask("b", "other").await, Ok(said("other")));
        assert_eq!(ran.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn a_command_that_ended_for_no_one_runs_anew() {
        let (answers, left) = (Answers::default(), Halt::default());
        left.halt();
        let first = answers
            .once("a", left, |unattended| async move {
                assert!(unattended(), "its one client left");
                Err("no one waits".into())
            })
            .await;
        assert!(first.is_err());
        let again = answers
            .once("a", Halt::default(), |unattended| async move {
                assert!(!unattended(), "its client waits");
                Ok(said("the end"))
            })
            .await;
        assert_eq!(again, Ok(said("the end")));
    }

    #[tokio::test]
    async fn the_oldest_answers_are_let_go() {
        let answers = Answers::default();
        for n in 0..=KEPT {
            let id = n.to_string();
            let answer = answers
                .once(&id, Halt::default(), |_| async { Ok(said("x")) })
                .await;
            assert!(answer.is_ok());
        }
        let memory = held(&answers.0);
        assert_eq!((memory.acts.len(), memory.order.len()), (KEPT, KEPT));
        assert!(!memory.acts.contains_key("0"), "the oldest stays");
    }
}
