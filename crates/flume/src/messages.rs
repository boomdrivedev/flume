//! The messages that a hook or a run's wrapper leaves in a place's folder
//! for flume host. Each is one file, `messages/<id>.json`, that the host's
//! user alone can read, written beside its name and renamed to it. Its id is
//! a UUID of version 7, so the files' names give the order in which they
//! were left. It holds the agent's identity and what it says, and never the
//! start's secret: who leaves one finds the folder by the file of its own
//! start's record, which only that start's secret opens
//! (each-command-of-flume-asks-flume-host).
//!
//! A process that leaves a message builds no core and writes no store.
//! flume host takes each message in, in order, at its start, when one who
//! left a message says so, before a settle that a client asks for, before
//! it answers a status, and once a settle reads the place's agent exited
//! ([`take_in`]). What it takes in outside a settle wakes the place
//! ([`take_in_every`]). It removes the file once what
//! it says is written, or refused as an exit of a run that is over with its
//! exit or as one of no start of the place's. What a hook says of a start that
//! is over goes to that start's record, and a limit it tells of to its account.
//! A stop between the two has the message taken in again, which changes nothing.
//! A file that does not read as a message stays where it is, and is said
//! with its path and why.

use crate::resident::Say;
use flume_core::Engine;
use flume_seams::{PlaceId, StageHeld};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// The folder of the messages within a place's own folder.
pub const MESSAGES: &str = "messages";

/// One message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    /// The identity of the agent, or of the command's run, that says it.
    pub agent: String,
    pub said: Said,
}

/// What a message says.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Said {
    /// What a hook of the agent's program says, in the form that the
    /// program's profile writes and reads.
    Hook(Value),
    /// The code that a command's run exited with.
    Exited(i32),
}

/// What of a hook's word the core is to look at once it is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Took {
    /// Nothing more than the record itself.
    Word,
    /// Nothing at all: the record held a later word of the same.
    Older,
    /// The account's windows, whose reading the core takes from the record.
    Windows,
    /// A turn that failed, perhaps at the account's limit.
    Failure,
}

/// Why a message was not taken in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Untaken {
    /// It is the exit of a run that is over with its exit, or of none of the
    /// place's: it is said and removed.
    Refused(String),
    /// It is in no form that flume reads: it stays, and is said.
    Unread(String),
    /// What it says could not be written now: it stays, with each message
    /// after it, for the next look.
    Failed(String),
}

/// What one look at a place's messages gave.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Taken {
    /// How many were taken in.
    pub taken: usize,
    /// Each that was refused and removed, in words.
    pub refused: Vec<String>,
    /// Each that does not read, by its path and why.
    pub unread: Vec<String>,
    /// Why the rest wait for the next look, where one could not be written.
    pub waits: Option<String>,
}

/// An id for a message left now: a UUID of version 7, its time to a part of
/// a millisecond, so two messages left one after the other keep their order.
fn id_now() -> uuid::Uuid {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let mut rest = [0; 10];
    rest.copy_from_slice(&uuid::Uuid::new_v4().as_bytes()[..10]);
    // The twelve bits after the version hold the part of the millisecond.
    let part = (now.subsec_nanos() % 1_000_000) * 4096 / 1_000_000;
    rest[0] = (part >> 8) as u8;
    rest[1] = (part & 0xff) as u8;
    let millis = u64::try_from(now.as_millis()).unwrap_or(u64::MAX);
    uuid::Builder::from_unix_timestamp_millis(millis, &rest).into_uuid()
}

/// Leaves `message` in the place's own `folder`, and gives its file. The
/// folder is never made: where it is gone, the place is over.
pub fn leave(folder: &str, message: &Message) -> Result<PathBuf, String> {
    let dir = Path::new(folder).join(MESSAGES);
    let failed = |error: std::io::Error| format!("{}: {error}", dir.display());
    match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
        Err(error) if error.kind() != ErrorKind::AlreadyExists => return Err(failed(error)),
        _ => {}
    }
    let text = serde_json::to_string(message).map_err(|error| error.to_string())?;
    let id = id_now();
    let (path, beside) = (
        dir.join(format!("{id}.json")),
        dir.join(format!(".{id}.tmp")),
    );
    let written = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&beside)
        .and_then(|mut file| {
            file.write_all(text.as_bytes())?;
            file.sync_all()
        })
        .and_then(|()| std::fs::rename(&beside, &path));
    if let Err(error) = written {
        let _ = std::fs::remove_file(&beside);
        return Err(failed(error));
    }
    Ok(path)
}

/// A message's file, with its id and what it holds, or why it does not read.
struct Standing {
    path: PathBuf,
    read: Result<(String, Message), String>,
}

/// Whether a message stands in the place's own `folder`, by the names in it
/// alone. Where they cannot be listed one may, and a look says why.
pub(crate) fn stand(folder: &Path) -> bool {
    match std::fs::read_dir(folder.join(MESSAGES)) {
        Ok(entries) => entries
            .flatten()
            .any(|entry| !entry.file_name().to_string_lossy().starts_with('.')),
        Err(error) => error.kind() != ErrorKind::NotFound,
    }
}

/// The messages that stand in the place's own `folder`, in the order in
/// which they were left; why, where they cannot be listed.
fn standing(folder: &str) -> Result<Vec<Standing>, String> {
    let dir = Path::new(folder).join(MESSAGES);
    let failed = |error: std::io::Error| format!("{}: {error}", dir.display());
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(vec![]),
        Err(error) => return Err(failed(error)),
    };
    let mut paths = vec![];
    for entry in entries {
        let path = entry.map_err(failed)?.path();
        // A name that opens with a dot is a message still being written.
        let hidden = path
            .file_name()
            .is_none_or(|name| name.to_string_lossy().starts_with('.'));
        if !hidden {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths
        .into_iter()
        .filter_map(|path| {
            let read = match std::fs::read_to_string(&path) {
                // Another look took it in.
                Err(error) if error.kind() == ErrorKind::NotFound => return None,
                Err(error) => Err(error.to_string()),
                Ok(text) => read_as(&path, &text),
            };
            Some(Standing { path, read })
        })
        .collect())
}

/// The id and the message of the file at `path`, which holds `text`.
fn read_as(path: &Path, text: &str) -> Result<(String, Message), String> {
    let id = path
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_suffix(".json"))
        .filter(|id| uuid::Uuid::parse_str(id).is_ok())
        .ok_or("its name is no message's, <id>.json")?;
    let message = serde_json::from_str(text).map_err(|error| error.to_string())?;
    Ok((id.to_string(), message))
}

/// What the hooks of `agent` said in the messages that stand in the place's
/// own `folder`, in order. A hook that decides by what was said before it
/// reads these, and after them what flume host has written: a message is
/// removed only once what it says is written, so it is in one of the two.
pub fn left_by(folder: &str, agent: &str) -> Vec<Value> {
    standing(folder)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|standing| match standing.read {
            Ok((_, message)) if message.agent == agent => match message.said {
                Said::Hook(said) => Some(said),
                Said::Exited(_) => None,
            },
            _ => None,
        })
        .collect()
}

/// Takes in each message that stands in the folder of `place`, in order:
/// what a hook of a start's agent says, live or over, is written by its
/// program's profile, and a command's exit by the core. It returns once each message
/// that stood when it was called is taken in, refused or found not to read,
/// or waits by [`Taken::waits`].
pub fn take_in(engine: &Engine, place: &PlaceId) -> Taken {
    take_in_from(&engine.place_folder(place), |id, message| {
        take(engine, place, id, message).map(drop)
    })
}

/// Takes in the messages of `place` within its settle, once the settle
/// reads its agent exited, and gives each that was refused, in words. One
/// that waits or does not read is said by status ([`left_standing`]) and
/// by the next look of [`take_in_every`]. It waits on no settle: taking a
/// message in writes its place's files and the account's reading alone.
pub fn take_in_at_exit(engine: &Engine, place: &PlaceId) -> Vec<String> {
    let taken = take_in(engine, place);
    taken.refused.iter().map(|words| refused(words)).collect()
}

/// Each place's own folder in which the last look of this process left a
/// message, with why it left each.
static LEFT: Mutex<BTreeMap<String, Vec<String>>> = Mutex::new(BTreeMap::new());

/// Why each message stands that the last look of this process left in the
/// place's own `folder`: it does not read, or it waits for the next look.
pub fn left_standing(folder: &str) -> Vec<String> {
    let left = LEFT.lock().unwrap_or_else(PoisonError::into_inner);
    left.get(folder).cloned().unwrap_or_default()
}

/// Takes in as [`take_in_each`] does, and keeps what it left for
/// [`left_standing`].
fn take_in_from(folder: &str, take: impl FnMut(&str, &Message) -> Result<(), Untaken>) -> Taken {
    let taken = take_in_each(folder, take);
    let unread = taken.unread.iter().map(|words| not_a_message(words));
    let waits = taken.waits.iter().map(|words| waiting(words));
    let stands: Vec<String> = unread.chain(waits).collect();
    let mut left = LEFT.lock().unwrap_or_else(PoisonError::into_inner);
    if stands.is_empty() {
        left.remove(folder);
    } else {
        left.insert(folder.to_string(), stands);
    }
    taken
}

fn not_a_message(words: &str) -> String {
    format!("a file is no hook's message, and stays: {words}")
}

fn refused(words: &str) -> String {
    format!("a hook's message was refused and removed: {words}")
}

fn waiting(words: &str) -> String {
    format!("a hook's message waits for the next look: {words}")
}

/// Takes in as [`take_in`] does, from the place's own `folder`, each message
/// by `take`, which is given its id.
fn take_in_each(
    folder: &str,
    mut take: impl FnMut(&str, &Message) -> Result<(), Untaken>,
) -> Taken {
    /// Held while one look takes messages in, so no two take one in at once,
    /// and a look that waited finds what the one before it wrote.
    static TAKING: Mutex<()> = Mutex::new(());
    let mut taken = Taken::default();
    match standing(folder) {
        Ok(standing) if standing.is_empty() => return taken,
        _ => {}
    }
    let _taking = TAKING.lock().unwrap_or_else(PoisonError::into_inner);
    let stood = match standing(folder) {
        Ok(stood) => stood,
        Err(why) => {
            taken.waits = Some(why);
            return taken;
        }
    };
    for Standing { path, read } in stood {
        let named = |why: &str| format!("{}: {why}", path.display());
        let done = read
            .map_err(Untaken::Unread)
            .and_then(|(id, message)| take(&id, &message).map(|()| message.agent));
        match done {
            Ok(_) => taken.taken += 1,
            Err(Untaken::Refused(why)) => taken.refused.push(named(&why)),
            Err(Untaken::Unread(why)) => {
                taken.unread.push(named(&why));
                continue;
            }
            Err(Untaken::Failed(why)) => {
                taken.waits = Some(named(&why));
                break;
            }
        }
        if let Err(error) = std::fs::remove_file(&path) {
            if error.kind() != ErrorKind::NotFound {
                taken.waits = Some(named(&error.to_string()));
                break;
            }
        }
    }
    taken
}

/// Takes in `message`, whose id is `id`, through the core's own acts, with
/// the secret of the start that it names. Whether a settle of the place has
/// what it says to read, as it has not of the account's windows.
fn take(engine: &Engine, place: &PlaceId, id: &str, message: &Message) -> Result<bool, Untaken> {
    let agent = message.agent.as_str();
    let held = engine
        .held(place)
        .ok_or_else(|| Untaken::Failed(format!("the state of {place} cannot be read")))?;
    let stage = held.state.stages.iter().find(|stage| {
        let start = stage.start.as_ref();
        start.is_some_and(|start| start.identity.to_string() == agent)
    });
    let start = stage.and_then(|stage| stage.start.as_ref());
    match &message.said {
        Said::Exited(code) => {
            let start =
                start.ok_or_else(|| Untaken::Refused(format!("no start of {place} is {agent}")))?;
            if !stage.is_some_and(StageHeld::takes_exit) {
                return Err(Untaken::Refused(format!(
                    "no command's run that takes its exit is {agent}"
                )));
            }
            engine
                .exited(agent, &start.secret.0, *code)
                .map(|_| true)
                .map_err(Untaken::Failed)
        }
        Said::Hook(said) => {
            let secret = start.map(|start| start.secret.0.as_str());
            let live = secret.and_then(|secret| {
                let folder = engine.agent_folder(agent, secret).ok()?;
                Some((folder, secret))
            });
            // A hook never holds its agent up, so what it says can come after
            // the agent's exit was judged. It goes to the record of its own
            // start.
            let folder = match &live {
                Some((folder, _)) => folder.clone(),
                None => engine
                    .folder_after(place, agent)
                    .map_err(Untaken::Refused)?,
            };
            let took = crate::profiles::take_said(&folder, agent, id, said)?;
            match (took, live) {
                // A limit goes to the account now, of a live start too: no
                // settle reads the agent of a stage that its caller stopped.
                (Took::Failure, _) => engine
                    .limit_told(place, agent)
                    .map(|()| true)
                    .map_err(Untaken::Failed),
                (Took::Windows, Some((_, secret))) => engine
                    .take_reading(agent, secret)
                    .map(|_| false)
                    .map_err(Untaken::Failed),
                (Took::Windows, None) | (Took::Older, _) => Ok(false),
                (Took::Word, _) => Ok(true),
            }
        }
    }
}

/// Takes in the messages of `place`, or of every place where it is none, and
/// says by `say` each that was refused, and each that waits or does not
/// read, once while flume host runs. A place that has a word to read is woken
/// for it ([`Engine::word_taken`]), since the message is gone and no event of
/// the place says what it said.
pub fn take_in_every(engine: &Engine, place: Option<&PlaceId>, say: &Say) {
    static STANDS: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    let once = |words: String| {
        let new = STANDS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(words.clone());
        if new {
            say(&words);
        }
    };
    let places = match place {
        Some(place) => vec![place.clone()],
        None => match engine.known_places() {
            Ok(places) => places,
            Err(why) => {
                once(format!("the hooks' messages wait for the next look: {why}"));
                return;
            }
        },
    };
    for place in places {
        let taken = take_in_from(&engine.place_folder(&place), |id, message| {
            if take(engine, &place, id, message)? {
                engine.word_taken(&place);
            }
            Ok(())
        });
        for words in &taken.refused {
            say(&refused(words));
        }
        if let Some(words) = &taken.waits {
            once(waiting(words));
        }
        for words in &taken.unread {
            once(not_a_message(words));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::os::unix::fs::PermissionsExt;

    /// A folder of the test's own, which stands for a place's.
    fn folder(test: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("fmsg-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("the test's folder");
        dir
    }

    fn hook(agent: &str, said: &str) -> Message {
        Message {
            agent: agent.into(),
            said: Said::Hook(json!(said)),
        }
    }

    #[test]
    fn a_message_is_the_users_alone_and_reads_back() {
        let dir = folder("alone");
        let at = dir.to_str().unwrap();
        let path = leave(at, &hook("a", "one")).expect("left");
        let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(&path), 0o600);
        assert_eq!(mode(path.parent().unwrap()), 0o700);
        let id = path.file_stem().unwrap().to_str().unwrap();
        assert_eq!(uuid::Uuid::parse_str(id).unwrap().get_version_num(), 7);
        leave(at, &hook("b", "another's")).expect("left");
        assert_eq!(left_by(at, "a"), [json!("one")]);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_folder_that_is_gone_is_not_made() {
        let dir = folder("gone");
        std::fs::remove_dir_all(&dir).unwrap();
        assert!(leave(dir.to_str().unwrap(), &hook("a", "one")).is_err());
        assert!(!dir.exists());
    }

    #[test]
    fn messages_are_taken_in_the_order_they_were_left_and_once() {
        let dir = folder("order");
        let at = dir.to_str().unwrap();
        let mut heard = vec![];
        for n in 0..20 {
            leave(at, &hook("a", &n.to_string())).expect("left");
            // Longer than the least part of a millisecond an id tells.
            std::thread::sleep(std::time::Duration::from_micros(5));
        }
        let taken = take_in_from(at, |_, message| {
            heard.push(message.said.clone());
            Ok(())
        });
        assert_eq!((taken.taken, taken.waits), (20, None));
        let left: Vec<Said> = (0..20)
            .map(|n: u32| Said::Hook(json!(n.to_string())))
            .collect();
        assert_eq!(heard, left);
        assert_eq!(
            take_in_from(at, |_, _| panic!("taken twice")),
            Taken::default()
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_file_that_is_no_message_stays_and_holds_back_none() {
        let dir = folder("unread");
        let at = dir.to_str().unwrap();
        leave(at, &hook("a", "one")).expect("left");
        let messages = dir.join(MESSAGES);
        let half = messages.join("00000000-0000-7000-8000-000000000000.json");
        let other = messages.join("notes.txt");
        std::fs::write(&half, "{\"agent\":").unwrap();
        std::fs::write(&other, "no message").unwrap();
        std::fs::write(messages.join(".half.tmp"), "being written").unwrap();
        let taken = take_in_from(at, |_, _| Ok(()));
        assert_eq!(taken.taken, 1, "{taken:?}");
        for path in [&half, &other] {
            assert!(path.exists(), "{} is gone", path.display());
            let named = path.display().to_string();
            assert!(
                taken.unread.iter().any(|words| words.contains(&named)),
                "{taken:?}"
            );
        }
        assert_eq!(taken.unread.len(), 2, "{taken:?}");
        // Status names both until they are gone.
        let stands = left_standing(at);
        assert_eq!(stands.len(), 2, "{stands:?}");
        assert!(stands[0].contains("notes.txt") || stands[1].contains("notes.txt"));
        std::fs::remove_file(&half).unwrap();
        std::fs::remove_file(&other).unwrap();
        take_in_from(at, |_, _| Ok(()));
        assert_eq!(left_standing(at), Vec::<String>::new());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_refused_message_goes_and_one_that_failed_waits_with_those_after_it() {
        let dir = folder("waits");
        let at = dir.to_str().unwrap();
        for said in ["over", "full", "after"] {
            leave(at, &hook("a", said)).expect("left");
            std::thread::sleep(std::time::Duration::from_micros(5));
        }
        let taken = take_in_from(at, |_, message| match &message.said {
            Said::Hook(said) if said == "over" => Err(Untaken::Refused("its run ended".into())),
            _ => Err(Untaken::Failed("no room".into())),
        });
        assert_eq!((taken.taken, taken.refused.len()), (0, 1), "{taken:?}");
        assert!(taken.waits.is_some_and(|why| why.contains("no room")));
        assert_eq!(left_by(at, "a"), [json!("full"), json!("after")]);
        let _ = std::fs::remove_dir_all(dir);
    }
}
