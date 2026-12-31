//! A command stage's run
//! (a-command-stage-runs-one-declared-command-in-place-of-an-agent): the
//! run's script, which the core writes into the place's own folder and
//! the stream's terminal runs as a program, so no process of flume's is
//! the command's parent. The script runs flume's launcher, `flume ack
//! launched`, with the command's words, which compares the start's record
//! with its environment and becomes the command; keeps the command's
//! output whole in the run's folder; and tells flume the command's exit
//! by `flume ack exited`. The same launcher starts an agent whose profile
//! does not build started, and its word is written once in the start's
//! run folder as a command's is
//! (flume-runs-every-program-its-terminal-can-start-under-a-profile).

use crate::machine::asks::runs::{began_otherwise, stop_gives, RunBegun, StartEnds};
use crate::Engine;
use flume_seams::{
    History, Identity, PlaceId, Ran, Secret, StageEnd, StageHeld, StageState, StageWork, StartHeld,
    StartRecord,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The folder of the place's own folder `folder` that holds a run's
/// script, its launcher's word, its output and its exit, and an agent's
/// start's record, under `ran/`, the run's identity its name with each `/`
/// written `%`.
pub fn run_folder(folder: &str, identity: &Identity) -> String {
    format!(
        "{}/{}",
        folder.trim_end_matches('/'),
        run_name(&identity.to_string())
    )
}

/// The run's folder within the place's own folder, by the run's identity
/// as its agent's environment writes it.
pub(crate) fn run_name(identity: &str) -> String {
    format!("ran/{}", identity.replace('/', "%"))
}

/// The run's script within its folder.
pub const SCRIPT: &str = "run";

/// The launcher's word within the run's folder: whether the start matched.
pub const LAUNCHED: &str = "launched.json";

/// The command's exit within the run's folder.
pub const EXIT: &str = "exit.json";

/// The command's output, kept whole, within the run's folder.
pub const OUTPUT: &str = "output.log";

/// The exit status the braces of the script keep, until `ack exited` is
/// told it.
pub const CODE: &str = "code";

/// The launcher's word, `launched.json`: when it read the start, whether
/// the start matched its record, the variables that differed, each by its
/// name alone, whether the program differed, and the process the launcher
/// becomes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LaunchedWord {
    pub at: flume_seams::Seconds,
    pub matched: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub differed: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub program: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<u32>,
    /// The program that the launcher did not find, so nothing ran; none where
    /// it found it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub missing: Option<MissingProgram>,
}

/// A program that flume's launcher did not find, and where it looked: the
/// folders of the start's `PATH`, or the program's own path where it is one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissingProgram {
    pub program: String,
    pub looked_in: String,
}

impl std::fmt::Display for MissingProgram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let MissingProgram { program, looked_in } = self;
        match program == looked_in {
            true => write!(f, "its program {program} is not there"),
            false => write!(
                f,
                "its program {program} is in no folder of its PATH, {looked_in}"
            ),
        }
    }
}

/// The command's exit, `exit.json`, as `flume ack exited` records it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExitWord {
    pub exit: i32,
}

/// How the launcher's `word` says its start began otherwise than its
/// record: each variable that differed by name alone and whether the
/// program did; none where it matched.
pub fn unsettled_of(word: &LaunchedWord) -> Option<flume_seams::Unsettled> {
    (!word.matched).then(|| flume_seams::Unsettled {
        different: word.differed.clone(),
        program: word.program,
        ..flume_seams::Unsettled::default()
    })
}

/// The launcher's `word` of the start `identity`, written once by
/// `create`, which writes its text where no word stands and gives the
/// text that stands otherwise; a second word refused, naming the process
/// the first launcher became, so nothing runs under it.
fn word_once(
    identity: &str,
    word: &LaunchedWord,
    create: impl FnOnce(&str) -> Result<Option<String>, String>,
) -> Result<(), String> {
    let text = serde_json::to_string(word).map_err(|error| error.to_string())?;
    let Some(standing) = create(&format!("{text}\n"))? else {
        return Ok(());
    };
    let first = serde_json::from_str::<LaunchedWord>(&standing)
        .ok()
        .and_then(|word| word.pid)
        .map_or_else(
            || "a process it did not name".to_string(),
            |pid| format!("the process {pid}"),
        );
    Err(format!(
        "a launcher already ran under {identity}, as {first}, so nothing was run"
    ))
}

/// The launcher's word on the start of `record`, taken at `at`: each
/// variable that the record names compared with `env` by its digest keyed by
/// `secret`, and `program`, the one the launcher is to become, compared with
/// the record's as the launcher's `find` finds it. `pid` is the process that
/// the launcher becomes.
fn compared(
    record: &StartRecord,
    secret: &Secret,
    env: &BTreeMap<String, String>,
    program: &str,
    find: &dyn Fn(&str) -> Option<String>,
    pid: u32,
    at: flume_seams::Seconds,
) -> LaunchedWord {
    let differed: Vec<String> = record
        .env
        .iter()
        .filter(|(name, digest)| {
            env.get(*name).is_none_or(|value| {
                &crate::start_record::variable_digest(secret, name, value) != *digest
            })
        })
        .map(|(name, _)| name.clone())
        .collect();
    let found = find(&record.program);
    let missing = found.is_none().then(|| MissingProgram {
        program: record.program.clone(),
        looked_in: match record.program.contains('/') {
            true => record.program.clone(),
            false => env.get("PATH").cloned().unwrap_or_default(),
        },
    });
    let program = program != found.unwrap_or_else(|| record.program.clone());
    LaunchedWord {
        at,
        matched: differed.is_empty() && !program,
        differed,
        program,
        pid: Some(pid),
        missing,
    }
}

/// flume's launcher's word on its own start, and whether the start is an
/// agent's, not a command's run. `file` holds the start's record, and is
/// taken only for `identity` with its `secret`
/// ([`crate::start_record::read_record`]). The rest is as
/// [`Engine::launched`] takes it. The word is written once beside the
/// record, readable by the host's user alone, where the place's next settle
/// reads it. It asks flume host nothing, so a program starts also where
/// flume host is away
/// (flume-runs-every-program-its-terminal-can-start-under-a-profile).
pub fn launched_here(
    file: &str,
    identity: &str,
    secret: &str,
    env: &BTreeMap<String, String>,
    program: &str,
    find: &dyn Fn(&str) -> Option<String>,
    pid: u32,
) -> Result<(LaunchedWord, bool), String> {
    let secret = Secret(secret.to_string());
    let (_, record) = crate::start_record::read_record(file, identity, &secret)?;
    let ran = std::path::Path::new(file)
        .parent()
        .ok_or_else(|| format!("{file} is in no run's folder"))?;
    let at = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let word = compared(&record, &secret, env, program, find, pid, at);
    word_once(identity, &word, |text| create(&ran.join(LAUNCHED), text))?;
    Ok((word, !ran.join(SCRIPT).exists()))
}

/// The file at `path` written holding `text` whole only where none stands
/// there, readable by the host's user alone: none once written, and the text
/// that stands otherwise. Two writers of one path never both write.
fn create(path: &std::path::Path, text: &str) -> Result<Option<String>, String> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let could_not =
        |error: std::io::Error| format!("{} could not be written: {error}", path.display());
    let beside = path.with_extension(format!("{}.tmp", std::process::id()));
    let linked = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&beside)
        .and_then(|mut open| {
            open.write_all(text.as_bytes())?;
            open.sync_all()
        })
        .and_then(|()| std::fs::hard_link(&beside, path));
    let _ = std::fs::remove_file(&beside);
    match linked {
        Ok(()) => Ok(None),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            std::fs::read_to_string(path).map(Some).map_err(could_not)
        }
        Err(error) => Err(could_not(error)),
    }
}

/// What the launcher's ask answered: its word, the place of its start,
/// and whether the start is an agent's, not a command's run.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launch {
    pub word: LaunchedWord,
    pub place: PlaceId,
    pub agent: bool,
}

impl Engine {
    /// The start of the command's run that `identity` names and that still
    /// takes its exit ([`StageHeld::takes_exit`]), and its place, given only
    /// with that start's secret.
    fn run_start(&self, identity: &str, secret: &str) -> Result<(PlaceId, StartHeld), String> {
        self.start_where(identity, secret, StageHeld::takes_exit)
            .map_err(|refused| {
                refused.unwrap_or_else(|| {
                    format!("no command's run that takes its exit is {identity}")
                })
            })
    }

    /// The place of the live start `identity` names, its own folder,
    /// where `flume ack leased` keeps the start's lease, and the start's
    /// identity, given only with that start's secret
    /// (an-agent-lives-until-its-machine-sends-its-exit,
    /// a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it).
    pub fn lease_folder(
        &self,
        identity: &str,
        secret: &str,
    ) -> Result<(PlaceId, String, Identity), String> {
        let (place, start) = self.live_start(identity, secret)?;
        let folder = self.store.folder(&place);
        Ok((place, folder, start.identity))
    }

    /// The live start `identity` names, a command's run or an agent's, its
    /// place, given only with that start's secret.
    fn live_start(&self, identity: &str, secret: &str) -> Result<(PlaceId, StartHeld), String> {
        let live = |stage: &StageHeld| stage.start.as_ref().is_some_and(|start| !start.exited());
        self.start_where(identity, secret, live)
            .map_err(|refused| refused.unwrap_or_else(|| format!("no live start is {identity}")))
    }

    /// The start `identity` names of a stage that `takes` answers for, and
    /// its place, given only with that start's secret: why it is refused,
    /// or none where no such start stands.
    fn start_where(
        &self,
        identity: &str,
        secret: &str,
        takes: impl Fn(&StageHeld) -> bool,
    ) -> Result<(PlaceId, StartHeld), Option<String>> {
        let found = self.store.read_every().into_iter().find_map(|read| {
            let start = read
                .state
                .stages
                .iter()
                .filter(|stage| takes(stage))
                .filter_map(|stage| stage.start.as_ref())
                .find(|start| start.identity.to_string() == identity)
                .cloned()?;
            Some((read.state.place.id.clone(), start))
        });
        let (place, start) = found.ok_or(None)?;
        if start.secret.0 != secret {
            return Err(Some(format!("the secret is not {identity}'s start's")));
        }
        Ok((place, start))
    }

    /// flume's launcher's ask
    /// (flume-runs-every-program-its-terminal-can-start-under-a-profile):
    /// the live start `identity` names, a command's run or an agent's,
    /// taken with its secret, compared with `env`, the launcher's
    /// environment, as an agent's started ack compares its own, each
    /// variable the start's record names by its digest, and the program:
    /// `program`, the one the launcher found and is to become, beside the
    /// record's found by the launcher's own `find`, a path as given or the
    /// first file of that name on its `PATH` that is not the launcher;
    /// its word written once to `launched.json` of the start's run folder:
    /// the time, whether it matched, each variable that differed by name
    /// alone, and `pid`, the process the launcher becomes. Refused,
    /// writing nothing, for a secret that is not the start's, a start that
    /// is not live, or a start whose word stands, naming the process the
    /// first launcher became (every-act-of-flume-is-safe-to-repeat).
    pub fn launched(
        &self,
        identity: &str,
        secret: &str,
        env: &BTreeMap<String, String>,
        program: &str,
        find: &dyn Fn(&str) -> Option<String>,
        pid: u32,
    ) -> Result<Launch, String> {
        let (place, start) = self.live_start(identity, secret)?;
        let word = compared(
            &start.start_record,
            &start.secret,
            env,
            program,
            find,
            pid,
            self.host.now(),
        );
        let path = format!(
            "{}/{LAUNCHED}",
            run_folder(&self.store.folder(&place), &start.identity)
        );
        word_once(identity, &word, |text| {
            self.store.create_file(&place, &path, text)
        })?;
        Ok(Launch {
            word,
            place,
            agent: !start.command,
        })
    }

    /// A command's run's exit `code`, told by its script's `flume ack
    /// exited` with the start's secret: written to `exit.json` of the
    /// run's folder, `{"exit": <code>}`, and the place it is of given,
    /// for its settle to be asked. One told once the run was judged with no
    /// exit recorded is written too, for status to give, and judges nothing
    /// again. Refused, writing nothing, for a secret that is not the
    /// start's or a run that is over with its exit.
    pub fn exited(&self, identity: &str, secret: &str, code: i32) -> Result<PlaceId, String> {
        let (place, start) = self.run_start(identity, secret)?;
        let path = format!(
            "{}/{EXIT}",
            run_folder(&self.store.folder(&place), &start.identity)
        );
        let text =
            serde_json::to_string(&ExitWord { exit: code }).map_err(|error| error.to_string())?;
        self.store.write_file(&place, &path, &format!("{text}\n"))?;
        Ok(place)
    }
}

/// The words of the end of the run of `session` whose exit its kind took,
/// `taken` as [`Ran::taken`] gives it, its output at `output`.
fn taken_words(session: &str, taken: &str, output: &str) -> String {
    format!("`{session}` {taken}{TAKEN_OUTPUT}{output}")
}

/// What follows the state in [`taken_words`], before the output's path.
const TAKEN_OUTPUT: &str = "; its output is at ";

/// The state that the kind took the exit `exit` of the run of `session` to,
/// as the words of its end say it ([`taken_words`]); none for the words of
/// a failure. flume's store holds such an end as any failed run's, its
/// outcome `failed`, or, for an exit 0, as any delivered run's, so its words
/// alone say where the exit went
/// (a-failed-command-run-ends-in-version-two-of-flumes-store).
pub(crate) fn went_to(session: &str, exit: i32, words: &str) -> Option<String> {
    let said = words.strip_prefix(&format!("`{session}` exited with {exit}, went to "))?;
    let (to, _) = said.split_once(TAKEN_OUTPUT)?;
    Some(to.to_string())
}

/// The end of a run judged with no exit recorded as status gives it, once
/// `exit` was told after: its words keep how the run was judged, and say the
/// exit after them.
fn told_since(end: &StageEnd, exit: i32) -> StageEnd {
    let mut end = end.clone();
    if let Some(ran) = end.ran.as_mut() {
        ran.exit = Some(exit);
    }
    let late = format!("it exited with {exit}, which was told only once it was judged");
    end.words = Some(match end.words.take() {
        Some(words) => format!("{words}; {late}"),
        None => late,
    });
    end
}

impl Engine {
    /// The exit that the file `path` of a run's folder holds; none where
    /// none was told.
    fn exit_at(&self, id: &PlaceId, path: &str) -> Option<i32> {
        let text = self.store.read_file(id, path)?;
        let word: ExitWord = serde_json::from_str(&text).ok()?;
        Some(word.exit)
    }

    /// The end of `stage` as status gives it: the end it holds, with the
    /// exit that its run's folder holds where the run was judged with none
    /// (status-reads-each-fact-where-it-lives-and-changes-nothing). The end
    /// held stands as it was judged.
    pub(crate) fn end_given(&self, id: &PlaceId, stage: &StageHeld) -> Option<StageEnd> {
        let end = stage.end.as_ref()?;
        let late = end
            .ran
            .as_ref()
            .filter(|ran| ran.exit.is_none())
            .and_then(|ran| ran.output.strip_suffix(OUTPUT))
            .and_then(|ran| self.exit_at(id, &format!("{ran}{EXIT}")));
        Some(late.map_or_else(|| end.clone(), |exit| told_since(end, exit)))
    }

    /// Steps the command's run of the session at `index`, in place of an
    /// agent's delivery and end: its launcher's word and its exit read
    /// from the run's folder, and its state through the terminal that ran
    /// it. Where it reads no exit and then hears the run's program gone,
    /// it takes in what the run left and reads the exit again, since the
    /// run can tell its exit and end between the two. It takes the first
    /// of these that holds: an exit 0 with a commit on the place's branch
    /// since the run started, delivered; any other exit, or an exit 0 with
    /// nothing committed, exited where the kind takes that exit
    /// ([`Engine::exit_goes_to`]) and failed otherwise; the launcher's word
    /// that the start began otherwise, failed; the launcher's word that it matched and no exit,
    /// begun; the run read stopped, and no exit recorded at a read after
    /// that, failed. An unknown reading fails nothing. At an end, the
    /// run's exit and its output's path are recorded with words that say
    /// how it ended, a stop of the computer that cut it off among them, and
    /// never what its output holds, and its pane or block is closed. True when it changed something.
    pub(crate) fn read_run(&self, id: &PlaceId, index: usize) -> bool {
        let Some(read) = self.store.read(id) else {
            return false;
        };
        let held = read.state;
        let stage = &held.stages[index];
        let Some(start) = stage
            .start
            .clone()
            .filter(|start| !start.exited() && start.command)
        else {
            return false;
        };
        let session = stage.name.clone();
        let ran = run_folder(&self.store.folder(id), &start.identity);
        let output = format!("{ran}/{OUTPUT}");
        let told = format!("{ran}/{EXIT}");
        let mut exit = self.exit_at(id, &told);
        // A run stops once its watch hears its program's exit
        // (an-agent-lives-until-its-machine-sends-its-exit). Its own exit was
        // told before that, so only a read after it says that none was.
        let gone = exit.is_none() && self.observe(id, &start, crate::Look::Life).exited();
        if gone {
            self.take_left(id);
            exit = self.exit_at(id, &told);
        }
        let launched: Option<LaunchedWord> = self
            .store
            .read_file(id, &format!("{ran}/{LAUNCHED}"))
            .and_then(|text| serde_json::from_str(&text).ok());
        let otherwise = launched.as_ref().filter(|word| !word.matched).map(|word| {
            let mut how: Vec<String> = word
                .differed
                .iter()
                .map(|name| format!("{name} differed"))
                .collect();
            if word.program {
                how.push("its program differed".into());
            }
            format!(
                "{}, {}, so its command was not run",
                began_otherwise(&session),
                how.join(", ")
            )
        });
        // The computer has not the program that the command names, so what the
        // run came to is said with its name and where it was looked for.
        let missing = launched
            .as_ref()
            .and_then(|word| word.missing.as_ref())
            .map_or_else(String::new, |missing| format!("; {missing}"));
        let place = &held.place;
        let head = self.history.head(&place.repository, &place.branch);
        let ended = |words: Option<String>| StageEnd {
            head: head.clone(),
            words,
            ran: Some(Ran {
                exit,
                output: output.clone(),
                went_to: None,
            }),
            ..StageEnd::default()
        };
        // An exit that the kind takes is said as what it is and where it
        // went, and any other as the failure in `words`. A run that exited 0
        // is done where its kind takes that exit, with nothing committed.
        let judged = |code: i32, words: String| {
            let end = ended(Some(words));
            let Some(to) = self.exit_goes_to(id, &held, index, &end) else {
                return (StageState::Failed, end);
            };
            let ran = Ran {
                exit: Some(code),
                output: output.clone(),
                went_to: Some(to),
            };
            let words = ran
                .taken()
                .map(|taken| taken_words(&session, &taken, &output) + &missing);
            let end = StageEnd {
                words,
                ran: Some(ran),
                ..end
            };
            let state = match code {
                0 => StageState::Delivered,
                _ => StageState::Exited,
            };
            (state, end)
        };
        // What a stop that can have ended the run says of it.
        let cut_off = |can: bool| {
            let of = can.then(|| self.cut_off(id, &start)).flatten()?;
            let begun = stage.state == StageState::Begun || launched.is_some();
            Some(of.words(StageWork::Command, begun).to_string())
        };
        let (state, end) = match (exit, otherwise) {
            (Some(0), None)
                if self.history.holds_since(
                    &place.repository,
                    head.as_ref().unwrap_or(&place.base_revision),
                    place.counts_from(&start.start_head),
                ) =>
            {
                (StageState::Delivered, ended(None))
            }
            (Some(0), None) => judged(
                0,
                format!(
                    "`{session}` exited with 0 and committed nothing on {} since it started; its output is at {output}",
                    place.branch
                ),
            ),
            (Some(code), None) => {
                // A signal's exit that no run of flume host judged before the
                // stop was told as the computer stopped.
                let cut_off = cut_off(stop_gives(code));
                judged(
                    code,
                    cut_off.unwrap_or_else(|| {
                        format!("`{session}` exited with {code}; its output is at {output}{missing}")
                    }),
                )
            }
            (Some(code), Some(otherwise)) => (
                StageState::Failed,
                ended(Some(format!(
                    "{otherwise}: it exited with {code}; its output is at {output}"
                ))),
            ),
            (None, Some(otherwise)) => (
                StageState::Failed,
                ended(Some(format!("{otherwise}; its output is at {output}"))),
            ),
            (None, None) => {
                if launched.is_some() && stage.state != StageState::Begun {
                    self.ask(id, RunBegun { identity: start.identity.clone() });
                    return true;
                }
                if !gone {
                    return false;
                }
                (
                    StageState::Failed,
                    ended(Some(cut_off(true).unwrap_or_else(|| {
                        format!(
                            "`{session}` stopped with no exit recorded; its output is at {output}"
                        )
                    }))),
                )
            }
        };
        // The run ended by its own records: its pane or block goes, and a
        // terminal that leaves a run's end to a person, as the printed
        // command does, keeps it with nothing to end.
        let _ = self.close_agent(id, &start);
        self.end_start(id, &start.identity, StartEnds::Ran(state), Some(end));
        true
    }
}

/// `word` single-quoted whole, a `'` in it written `'\''`, so no shell
/// reads any of it.
fn quoted(word: &str) -> String {
    format!("'{}'", word.replace('\'', "'\\''"))
}

/// The text of a run's script, from flume's launcher by its absolute path
/// `launcher`, the run's folder `ran` and the command's `words`, each
/// single-quoted
/// (a-commands-run-script-keeps-its-output-and-tells-its-exit). It runs
/// `<launcher> ack launched -- <words>` inside braces that keep its
/// status in `code`, both of the braces' streams piped through `tee` into
/// `output.log`, so a person who watches sees the output and the folder
/// keeps it whole; then it becomes `<launcher> ack exited <code>`. A
/// script that is killed tells nothing, and the terminal reads its run
/// stopped with no exit recorded.
pub fn run_script(launcher: &str, ran: &str, words: &[String]) -> String {
    let launcher = quoted(launcher);
    let at = |file: &str| quoted(&format!("{ran}/{file}"));
    let words: Vec<String> = words.iter().map(|word| quoted(word)).collect();
    format!(
        "#!/bin/sh\n\
         # flume's run of a command stage: its launcher checks the start and becomes the\n\
         # command, whose output is kept whole beside this script, and then flume is told\n\
         # the command's exit.\n\
         {{ {launcher} ack launched -- {words}; printf '%s\\n' \"$?\" > {code}; }} 2>&1 | tee {output}\n\
         exec {launcher} ack exited \"$(cat {code})\"\n",
        words = words.join(" "),
        code = at(CODE),
        output = at(OUTPUT),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use flume_fakes::FakeStore;
    use flume_seams::{PlaceId, Store};

    /// The state that an exit went to is read back from the words of its
    /// end, and from no failure's.
    #[test]
    fn where_an_exit_went_is_read_from_its_words() {
        let ran = Ran {
            exit: Some(4),
            output: "/f/ran/a/output.log".into(),
            went_to: Some("passed".into()),
        };
        let taken = ran.taken().expect("an exit taken");
        let words = taken_words("main.move#1/1", &taken, &ran.output);
        assert_eq!(
            words,
            "`main.move#1/1` exited with 4, went to passed; its output is at /f/ran/a/output.log"
        );
        assert_eq!(went_to("main.move#1/1", 4, &words), ran.went_to);
        assert_eq!(went_to("main.move#2/1", 4, &words), None, "another run");
        assert_eq!(went_to("main.move#1/1", 2, &words), None, "another exit");
        let failed = "`main.move#1/1` exited with 4; its output is at /f/ran/a/output.log";
        assert_eq!(went_to("main.move#1/1", 4, failed), None);
    }

    /// A second launcher's word under one start writes nothing, naming the
    /// process the first became, and the first word stands
    /// (every-act-of-flume-is-safe-to-repeat).
    #[test]
    fn a_launchers_word_is_written_once() {
        let store = FakeStore::default();
        let place = PlaceId::new("/r/places/fix--one");
        let identity = "flume:0a1b2c3d4e5f:fix--one:code:1";
        let path = format!("{}/ran/{identity}/{LAUNCHED}", store.folder(&place));
        let word = |pid| LaunchedWord {
            at: 100,
            matched: true,
            differed: vec![],
            program: false,
            pid: Some(pid),
            missing: None,
        };
        let create = |text: &str| store.create_file(&place, &path, text);
        assert_eq!(word_once(identity, &word(41), create), Ok(()));
        let refused = word_once(identity, &word(42), |text: &str| {
            store.create_file(&place, &path, text)
        })
        .expect_err("a second word under one start");
        assert!(refused.contains("the process 41"), "{refused}");
        let standing: LaunchedWord =
            serde_json::from_str(&store.read_file(&place, &path).expect("the word"))
                .expect("the word's JSON");
        assert_eq!(standing, word(41), "the first word stands");
    }

    /// The words a run's script hands its launcher come back as given,
    /// each word's quotes, `$HOME`, backtick and `;` read by no shell,
    /// and the exit it records is the launcher's status.
    #[test]
    fn the_run_script_quotes_each_word() {
        let scratch = std::env::temp_dir().join(format!(
            "flume-run-script-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |since| since.as_nanos())
        ));
        let ran = scratch.join("a run's folder");
        std::fs::create_dir_all(&ran).expect("the run's folder");
        // A stand-in launcher that prints each of its arguments on a line
        // of its own, then exits 3 where it is asked to launch.
        let launcher = scratch.join("flume");
        std::fs::write(
            &launcher,
            "#!/bin/sh\nfor word in \"$@\"; do printf '[%s]\\n' \"$word\"; done\n[ \"$2\" = launched ] && exit 3\nexit 0\n",
        )
        .expect("the stand-in launcher");
        std::fs::set_permissions(
            &launcher,
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .expect("the launcher made executable");
        let words: Vec<String> = [
            "/r/places/update--one/.config/bin/move",
            "a word with spaces",
            "it's",
            "$HOME",
            "`date`",
            "a; touch gone",
            "",
        ]
        .map(str::to_string)
        .to_vec();
        let ran_text = ran.to_string_lossy().into_owned();
        let script = run_script(&launcher.to_string_lossy(), &ran_text, &words);
        let path = ran.join(SCRIPT);
        std::fs::write(&path, &script).expect("the script");
        let output = std::process::Command::new("/bin/sh")
            .arg(&path)
            .current_dir(&scratch)
            .env("HOME", "/nowhere")
            .output()
            .expect("sh runs the script");
        assert!(output.status.success(), "{output:?}");
        let mut expected: Vec<String> = ["ack", "launched", "--"].map(str::to_string).to_vec();
        expected.extend(words.iter().cloned());
        let kept = std::fs::read_to_string(ran.join(OUTPUT)).expect("the output kept");
        let printed: Vec<String> = kept
            .lines()
            .map(|line| {
                line.trim_start_matches('[')
                    .trim_end_matches(']')
                    .to_string()
            })
            .collect();
        assert_eq!(printed, expected, "{script}");
        assert_eq!(
            std::fs::read_to_string(ran.join(CODE)).expect("the code kept"),
            "3\n"
        );
        let told: Vec<String> = String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::to_string)
            .collect();
        assert!(
            told.ends_with(&["[ack]".into(), "[exited]".into(), "[3]".into()]),
            "{told:?}"
        );
        assert!(!scratch.join("gone").exists(), "a word was run");
        let _ = std::fs::remove_dir_all(&scratch);
    }
}
