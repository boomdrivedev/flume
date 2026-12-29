//! A start's record in the place's own folder, which flume host writes from
//! the messages that the plugin's hooks leave ([`super::hook::take`]) and
//! the profile's readings read
//! (a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it):
//! under `<folder>/claude/<identity>/`, the started ack, the digests of
//! the prompts received, the asking mark, the acts the guard refused, the
//! session's end, a failed turn's reason with the transcript's length then,
//! its error and when it ran, and
//! the word that the agent began otherwise than its start recorded, and
//! the inbox its session last reported. Each
//! names the length the session's transcript held when it was first
//! written, from which every reading of the start's transcript reads, so
//! a start that carries a conversation reads none of its earlier agent's
//! records as its own. Beside them, the command writes the standing
//! prompt the start carries
//! (claude-codes-standing-prompt-goes-by-a-file-of-the-starts-own), and
//! `flume hook usage` keeps the usage windows the program last reported,
//! with when it took them.

use flume_seams::Identity;
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// The started ack: the session the start's agent runs and what it said
/// of itself (flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Started {
    pub session_id: String,
    pub transcript_path: String,
    /// Claude Code's word for how the session began: startup, resume,
    /// clear, compact or fork.
    pub source: String,
    /// The version the manifest of the plugin whose hook acked gives: the
    /// revision of the binary that wrote it. The field keeps its name, so
    /// a record an older binary wrote still reads.
    pub plugin_version: String,
    /// The transcript's length in bytes when the start's first started ack
    /// came, 0 where none was written then.
    #[serde(default)]
    pub from: u64,
}

/// The asking mark: the call a person is asked to answer, by its id where
/// Claude Code gives one, else by its tool and input.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Asking {
    #[serde(default)]
    pub tool_use_id: Option<String>,
    pub tool_name: String,
    #[serde(default)]
    pub tool_input: serde_json::Value,
}

/// A failed turn as the StopFailure hook recorded it: the failure's
/// `error`, the words it gave and when the hook ran by the host's clock.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Failure {
    pub error: String,
    pub words: String,
    pub at: u64,
}

/// The hooks' word that the agent began otherwise than its start
/// recorded: SessionStart's in place of the started ack, each variable by
/// its name alone and whether the program differed, and UserPromptSubmit's
/// in place of the start's first received ack, the mode asked and the mode
/// begun; with the session it runs, its transcript and the transcript's
/// length in bytes when the word was written
/// (a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Unsettled {
    #[serde(flatten)]
    pub unsettled: flume_seams::Unsettled,
    pub session_id: String,
    pub transcript_path: String,
    #[serde(default)]
    pub from: u64,
}

/// The usage windows the program last reported, as `flume hook usage`
/// keeps them: when the hook took them, by the host's clock, and each
/// window
/// (an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeptWindows {
    pub taken_at: u64,
    pub windows: Vec<flume_seams::UsageWindow>,
}

/// The inbox the start's session last reported, as its hooks keep it: its
/// address and when, by the host's clock
/// (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inbox {
    pub address: String,
    pub at: u64,
}

/// The file in a start's record that holds the windows its program last
/// reported.
pub const WINDOWS: &str = "windows.json";

/// One start's record in one folder.
#[derive(Clone, Debug)]
pub struct Record {
    folder: PathBuf,
    dir: PathBuf,
}

impl Record {
    /// The record of the start `identity` names in `folder`.
    pub fn at(folder: &str, identity: &Identity) -> Record {
        let folder = PathBuf::from(folder);
        let dir = folder
            .join("claude")
            .join(identity.to_string().replace('/', "%"));
        Record { folder, dir }
    }

    /// The record of the start whose identity is written `identity`.
    pub fn named(folder: &str, identity: &str) -> Record {
        let folder = PathBuf::from(folder);
        let dir = folder.join("claude").join(identity.replace('/', "%"));
        Record { folder, dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Whether the folder handed to the reading is one there is: a reading
    /// of a folder that does not stand is unknown.
    pub fn readable(&self) -> bool {
        self.folder.is_dir()
    }

    fn file(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    fn write(&self, name: &str, text: &str) -> std::io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let partial = self.file(&format!(".{name}.{}", std::process::id()));
        fs::write(&partial, text)?;
        fs::rename(partial, self.file(name))
    }

    fn append(&self, name: &str, line: &str) -> std::io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.file(name))?;
        writeln!(file, "{}", line.replace('\n', " "))
    }

    fn lines(&self, name: &str) -> Vec<String> {
        fs::read_to_string(self.file(name))
            .map(|text| text.lines().map(str::to_string).collect())
            .unwrap_or_default()
    }

    pub fn started(&self) -> Option<Started> {
        let text = fs::read_to_string(self.file("started.json")).ok()?;
        serde_json::from_str(&text).ok()
    }

    /// The started ack written, keeping the length an ack already written
    /// names, so a later SessionStart of the start, a compaction's or a
    /// clear's, never moves it.
    pub fn ack_started(&self, started: &Started) -> std::io::Result<()> {
        let from = self.started().map_or(started.from, |earlier| earlier.from);
        let started = Started {
            from,
            ..started.clone()
        };
        let text = serde_json::to_string_pretty(&started).expect("the ack as JSON");
        self.write("started.json", &text)
    }

    /// How the agent began otherwise than its start recorded; none where
    /// it began as recorded, or the word cannot be read.
    pub fn unsettled(&self) -> Option<Unsettled> {
        let text = fs::read_to_string(self.file("unsettled.json")).ok()?;
        serde_json::from_str(&text).ok()
    }

    pub fn set_unsettled(&self, unsettled: &Unsettled) -> std::io::Result<()> {
        let text = serde_json::to_string_pretty(unsettled).expect("the word as JSON");
        self.write("unsettled.json", &text)
    }

    /// The file holding the standing prompt the start carries, which its
    /// command names (claude-codes-standing-prompt-goes-by-a-file-of-the-starts-own).
    pub fn standing_prompt(&self) -> PathBuf {
        self.file("standing-prompt.md")
    }

    /// The standing prompt written to its file as given.
    pub fn set_standing_prompt(&self, text: &str) -> std::io::Result<()> {
        self.write("standing-prompt.md", text)
    }

    /// The session's transcript and the length the start's own part of it
    /// follows, as the started ack named them, else the word that the agent
    /// began otherwise.
    pub fn transcript(&self) -> Option<(String, u64)> {
        self.started()
            .map(|started| (started.transcript_path, started.from))
            .or_else(|| {
                self.unsettled()
                    .map(|unsettled| (unsettled.transcript_path, unsettled.from))
            })
    }

    pub fn received_path(&self) -> PathBuf {
        self.file("received")
    }

    /// Whether a prompt of `digest` was acked received; none where the
    /// acks cannot be read.
    pub fn received(&self, digest: &str) -> Option<bool> {
        match fs::read_to_string(self.file("received")) {
            Ok(text) => Some(text.lines().any(|line| line == digest)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Some(false),
            Err(_) => None,
        }
    }

    /// Whether any prompt was acked received: false where none was, or
    /// the acks cannot be read.
    pub fn received_any(&self) -> bool {
        fs::read_to_string(self.file("received")).is_ok_and(|text| !text.trim().is_empty())
    }

    /// The prompt of `digest` acked received, once: a message taken in
    /// again writes nothing.
    pub fn ack_received(&self, digest: &str) -> std::io::Result<()> {
        if self.received(digest) == Some(true) {
            return Ok(());
        }
        self.append("received", digest)
    }

    pub fn asking(&self) -> Option<Asking> {
        let text = fs::read_to_string(self.file("asking.json")).ok()?;
        serde_json::from_str(&text).ok()
    }

    pub fn mark_asking(&self, asking: &Asking) -> std::io::Result<()> {
        let text = serde_json::to_string(asking).expect("the mark as JSON");
        self.write("asking.json", &text)
    }

    pub fn clear_asking(&self) -> std::io::Result<()> {
        match fs::remove_file(self.file("asking.json")) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// Each act the guard refused, in the order refused
    /// (an-agent-never-submits-merges-or-pushes-and-flume-refuses-each-try).
    pub fn refused(&self) -> Vec<String> {
        self.lines("refused")
            .into_iter()
            .map(|line| match line.split_once('\t') {
                Some((_, act)) => act.to_string(),
                None => line,
            })
            .collect()
    }

    /// The act the guard refused, written once for the message `id` that
    /// says it: its line is the id, a tab and the act.
    pub fn refuse(&self, id: &str, act: &str) -> std::io::Result<()> {
        let of = format!("{id}\t");
        if self
            .lines("refused")
            .iter()
            .any(|line| line.starts_with(&of))
        {
            return Ok(());
        }
        self.append("refused", &format!("{of}{}", act.replace('\t', " ")))
    }

    /// The SessionEnd hook's mark, the program's own record, which flume
    /// reads nothing of: an agent's exit is its terminal's watch's
    /// (one-observation-says-whether-a-starts-agent-lives).
    pub fn mark_ended(&self, reason: &str) -> std::io::Result<()> {
        self.write("ended", reason)
    }

    pub fn last_words(&self) -> Option<String> {
        fs::read_to_string(self.file("last-words"))
            .ok()
            .filter(|words| !words.trim().is_empty())
    }

    /// The reason of a failed turn, and the length in bytes that the
    /// session's transcript held when the turn failed: what the agent says
    /// past it is later than the reason. The length is written first, so no
    /// reason stands with an earlier one's.
    pub fn set_last_words(&self, words: &str, after: Option<u64>) -> std::io::Result<()> {
        let after = after.map(|length| length.to_string()).unwrap_or_default();
        self.write("last-words-after", &after)?;
        self.write("last-words", words)
    }

    /// The length that the transcript held when the turn of the last words
    /// failed; none where the hook's word gave none, as an earlier flume's.
    pub fn last_words_after(&self) -> Option<u64> {
        let text = fs::read_to_string(self.file("last-words-after")).ok()?;
        text.trim().parse().ok()
    }

    /// The agent's latest turn where it failed, none where none was
    /// recorded since its last prompt was received or it cannot be read.
    pub fn failure(&self) -> Option<Failure> {
        let text = fs::read_to_string(self.file("failure.json")).ok()?;
        serde_json::from_str(&text).ok()
    }

    pub fn set_failure(&self, failure: &Failure) -> std::io::Result<()> {
        let text = serde_json::to_string(failure).expect("the failure as JSON");
        self.write("failure.json", &text)
    }

    /// Takes the failed turn out of the record, as a prompt received
    /// begins another turn; its last words stay.
    pub fn clear_failure(&self) -> std::io::Result<()> {
        match fs::remove_file(self.file("failure.json")) {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }

    /// The inbox the start's session last reported; none where it reported
    /// none or it cannot be read.
    pub fn inbox(&self) -> Option<Inbox> {
        let text = fs::read_to_string(self.file("inbox.json")).ok()?;
        serde_json::from_str(&text).ok()
    }

    pub fn set_inbox(&self, inbox: &Inbox) -> std::io::Result<()> {
        let text = serde_json::to_string(inbox).expect("the inbox as JSON");
        self.write("inbox.json", &text)
    }

    /// The windows the program last reported, as `flume hook usage` kept
    /// them: none where none was kept, and an error where a file is kept
    /// that cannot be read.
    pub fn windows(&self) -> Result<Option<KeptWindows>, String> {
        match fs::read_to_string(self.file(WINDOWS)) {
            Ok(text) => serde_json::from_str(&text)
                .map(Some)
                .map_err(|error| error.to_string()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.to_string()),
        }
    }

    /// The windows `kept` written whole, beside the file and renamed over
    /// it, where the file holds none taken later; false where it kept a
    /// later one (every-act-of-flume-is-safe-to-repeat).
    pub fn keep_windows(&self, kept: &KeptWindows) -> std::io::Result<bool> {
        if let Ok(Some(standing)) = self.windows() {
            if standing.taken_at > kept.taken_at {
                return Ok(false);
            }
        }
        let text = serde_json::to_string(kept).expect("the windows as JSON");
        self.write(WINDOWS, &text)?;
        Ok(true)
    }
}
