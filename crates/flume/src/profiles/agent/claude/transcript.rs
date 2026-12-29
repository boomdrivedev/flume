//! A session's transcript as Claude Code 2.1.322 writes it, one JSON
//! record a line: `user` turns, whose `message.content` is the prompt's
//! text or blocks, a tool's result among them with its
//! `toolUseResult.backgroundTaskId` where it started work in the
//! background, a shell Claude Code moved there once it passed its bound
//! among them, which carries `timedOutAfterMs` beside it; `assistant`
//! messages, whose content blocks hold text and `tool_use` calls, each
//! with its `input`'s `description`, and whose record holds its
//! `timestamp`; and `queue-operation` records, an `enqueue` holding a
//! prompt queued while the agent worked, and an `attachment` record of
//! type `queued_command` the same prompt where a running turn took it. A
//! prompt's record names what sent it, its `origin`'s `kind`, `human` for
//! one typed at the terminal and `peer` for a line of its session's inbox,
//! wrapped in `<cross-session-message>`. A slash command's turn holds
//! `<command-name>` and `<command-args>`, and the end of work started in
//! the background a `<task-notification>` naming its `<task-id>`. A
//! start's readings read only the records that begin at or after the
//! length its started ack recorded, which a resumed session's earlier
//! records come before.

use super::record::Asking;
use super::{as_received, as_sent, collapsed, digest, untagged};
use flume_seams::{rfc3339_read, OwnTask, PromptBy, PromptHeld, Seconds, TurnRead};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::path::Path;

/// A transcript read, not yet written, or one that cannot be read.
pub enum Read {
    Read(Transcript),
    NotWritten,
    Unreadable,
}

/// The records of one session's transcript.
pub struct Transcript {
    records: Vec<Value>,
}

/// The text of a record's `message.content`: the string, or its text
/// blocks joined.
fn content_text(content: &Value) -> Option<String> {
    match content {
        Value::String(text) => Some(text.clone()),
        Value::Array(blocks) => {
            let texts: Vec<&str> = blocks
                .iter()
                .filter(|block| block["type"] == "text")
                .filter_map(|block| block["text"].as_str())
                .collect();
            (!texts.is_empty()).then(|| texts.join("\n"))
        }
        _ => None,
    }
}

/// The text between `<tag>` and `</tag>` in `text`, each time it shows.
fn tagged<'a>(text: &'a str, tag: &str) -> Vec<&'a str> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let mut found = vec![];
    let mut rest = text;
    while let Some(start) = rest.find(&open) {
        let after = &rest[start + open.len()..];
        let Some(end) = after.find(&close) else {
            break;
        };
        found.push(&after[..end]);
        rest = &after[end + close.len()..];
    }
    found
}

/// The letters and digits of `text`, its XML escapes undone.
fn letters(text: &str) -> String {
    let plain = text
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&");
    plain.chars().filter(|of| of.is_alphanumeric()).collect()
}

/// The length in bytes of the transcript at `path`, 0 where none is
/// written.
pub fn length(path: &Path) -> u64 {
    std::fs::metadata(path).map_or(0, |meta| meta.len())
}

impl Transcript {
    /// The transcript at `path`.
    pub fn read(path: &Path) -> Read {
        Transcript::read_from(path, 0)
    }

    /// The records of the transcript at `path` that begin at or after the
    /// byte `from`, a line cut there left out; all of a file shorter than
    /// `from`, which Claude Code wrote again.
    pub fn read_from(path: &Path, from: u64) -> Read {
        match std::fs::read(path) {
            Ok(bytes) => {
                let from = usize::try_from(from)
                    .ok()
                    .filter(|from| *from <= bytes.len())
                    .unwrap_or(0);
                let mut rest = &bytes[from..];
                if from > 0 && bytes[from - 1] != b'\n' {
                    let cut = rest.iter().position(|byte| *byte == b'\n');
                    rest = cut.map_or(&[][..], |cut| &rest[cut + 1..]);
                }
                Read::Read(Transcript::parse(&String::from_utf8_lossy(rest)))
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Read::NotWritten,
            Err(_) => Read::Unreadable,
        }
    }

    /// The records of `text`, a line that is no JSON (one being written)
    /// left out.
    pub fn parse(text: &str) -> Transcript {
        Transcript {
            records: text
                .lines()
                .filter_map(|line| serde_json::from_str::<Value>(line).ok())
                .filter(|record| record["isSidechain"] != true)
                .collect(),
        }
    }

    fn of_type<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a Value> + 'a {
        self.records
            .iter()
            .filter(move |record| record["type"] == kind)
    }

    /// Every text a person or flume handed the agent: each user turn's
    /// text and each queued prompt.
    fn prompts(&self) -> Vec<String> {
        let turns = self
            .of_type("user")
            .filter_map(|record| content_text(&record["message"]["content"]));
        let queued = self
            .of_type("queue-operation")
            .filter(|record| record["operation"] == "enqueue")
            .filter_map(|record| record["content"].as_str().map(str::to_string));
        turns.chain(queued).collect()
    }

    /// Whether the transcript holds `prompt` as a user turn or a queued
    /// prompt, a slash command as its name and arguments: the prompt as
    /// Claude Code delivers it ([`as_sent`]), each text with its paste
    /// tags taken off, and whitespace collapsed.
    pub fn holds_prompt(&self, prompt: &str) -> bool {
        let wanted = as_sent(prompt);
        let command = wanted.strip_prefix('/').map(|rest| {
            let (name, args) = rest.split_once(' ').unwrap_or((rest, ""));
            (format!("/{name}"), args.to_string())
        });
        self.prompts().iter().any(|text| {
            if as_received(text) == wanted {
                return true;
            }
            let Some((name, args)) = &command else {
                return false;
            };
            tagged(text, "command-name").first() == Some(&name.as_str())
                && tagged(text, "command-args")
                    .first()
                    .is_some_and(|given| collapsed(given) == *args)
        })
    }

    /// Each prompt the session took, as a user turn or folded into a turn
    /// that ran, in order: the kind of its origin, when it was sent, a
    /// queued one's when it was queued, and its text as it stands.
    fn taken(&self) -> Vec<(Option<&str>, Option<Seconds>, String)> {
        let time = |record: &Value| record["timestamp"].as_str().and_then(rfc3339_read);
        let mut queued: Vec<(String, Option<Seconds>)> = vec![];
        let mut taken = vec![];
        for record in &self.records {
            let folded = &record["attachment"];
            let (said, origin, waited) = match record["type"].as_str() {
                Some("queue-operation") if record["operation"] == "enqueue" => {
                    if let Some(text) = record["content"].as_str() {
                        queued.push((as_received(text), time(record)));
                    }
                    continue;
                }
                Some("user") => (
                    content_text(&record["message"]["content"]),
                    &record["origin"],
                    record["promptSource"] == "queued",
                ),
                Some("attachment") if folded["type"] == "queued_command" => {
                    let mode = &folded["commandMode"];
                    if !mode.is_null() && mode != "prompt" {
                        continue;
                    }
                    (content_text(&folded["prompt"]), &folded["origin"], true)
                }
                _ => continue,
            };
            let Some(said) = said else {
                continue;
            };
            let text = as_received(&said);
            let first = queued.iter().position(|(queued, _)| *queued == text);
            let first = first.filter(|_| waited).map(|at| queued.remove(at).1);
            let at = first.flatten().or_else(|| time(record));
            taken.push((origin["kind"].as_str(), at, said));
        }
        taken
    }

    /// Each prompt the session took, its key the digest that its received
    /// ack has: typed at the terminal only where its record says a person
    /// was its origin
    /// (words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them).
    pub fn prompts_held(&self) -> Vec<PromptHeld> {
        self.taken()
            .into_iter()
            .map(|(origin, at, said)| PromptHeld {
                key: digest(&as_received(&said)),
                by: match origin {
                    Some("human") => PromptBy::Keyboard,
                    _ => PromptBy::Other,
                },
                at,
                words: untagged(&said),
            })
            .collect()
    }

    /// Whether the session holds `line`, one posted to its inbox at `since`
    /// or later: taken by a turn, or queued behind the one that runs. The
    /// session wraps a line in a tag of its own and can escape what looks
    /// like one, so the letters and digits are compared.
    pub fn took_line(&self, line: &str, since: Seconds) -> bool {
        let wanted = letters(line);
        let queued = self
            .of_type("queue-operation")
            .filter(|record| record["operation"] == "enqueue")
            .filter_map(|record| {
                let at = record["timestamp"].as_str().and_then(rfc3339_read);
                Some((at, record["content"].as_str()?.to_string()))
            });
        let turns = self.taken().into_iter();
        let turns =
            turns.filter_map(|(origin, at, said)| (origin == Some("peer")).then_some((at, said)));
        let mut held = turns.chain(queued);
        held.any(|(at, said)| at.is_none_or(|at| at >= since) && letters(&said).contains(&wanted))
    }

    /// The id of the call `mark` names: its own, or the last call of its
    /// tool with its input.
    fn call_of(&self, mark: &Asking) -> Option<String> {
        if let Some(id) = &mark.tool_use_id {
            return Some(id.clone());
        }
        self.of_type("assistant")
            .filter_map(|record| record["message"]["content"].as_array())
            .flatten()
            .filter(|block| block["type"] == "tool_use" && block["name"] == mark.tool_name)
            .filter(|block| mark.tool_input.is_null() || block["input"] == mark.tool_input)
            .filter_map(|block| block["id"].as_str().map(str::to_string))
            .last()
    }

    /// Whether the call `mark` names has its answer: a tool result for it.
    pub fn answered(&self, mark: &Asking) -> bool {
        let Some(id) = self.call_of(mark) else {
            return false;
        };
        self.of_type("user")
            .filter_map(|record| record["message"]["content"].as_array())
            .flatten()
            .any(|block| block["type"] == "tool_result" && block["tool_use_id"] == id.as_str())
    }

    /// The work the agent started in the background and the transcript
    /// does not show finished: a shell or an agent left running, by its
    /// task's id.
    pub fn background_running(&self) -> BTreeSet<String> {
        let mut started = BTreeSet::new();
        for record in self.of_type("user") {
            let result = &record["toolUseResult"];
            if let Some(id) = result["backgroundTaskId"].as_str() {
                started.insert(id.to_string());
            }
            if result["status"] == "async_launched" {
                if let Some(id) = result["agentId"].as_str() {
                    started.insert(id.to_string());
                }
            }
        }
        let mut finished = BTreeSet::new();
        for text in self.prompts().iter().chain(self.results().iter()) {
            for notification in tagged(text, "task-notification") {
                for id in tagged(notification, "task-id") {
                    finished.insert(id.trim().to_string());
                }
            }
        }
        for record in self.of_type("assistant") {
            for block in record["message"]["content"]
                .as_array()
                .into_iter()
                .flatten()
            {
                if block["type"] == "tool_use" {
                    for key in ["shell_id", "task_id"] {
                        if let Some(id) = block["input"][key].as_str() {
                            if block["name"] == "KillShell" || block["name"] == "TaskStop" {
                                finished.insert(id.to_string());
                            }
                        }
                    }
                }
            }
        }
        started.difference(&finished).cloned().collect()
    }

    /// Each task of the work the agent started in the background that the
    /// transcript does not show finished, in the order it started: its
    /// task's id, the `description` of the call that started it, and that
    /// call's time by the host's clock, each none where the transcript
    /// gives none
    /// (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said).
    pub fn background_tasks(&self) -> Vec<OwnTask> {
        let running = self.background_running();
        let mut calls: BTreeMap<&str, (Option<String>, Option<flume_seams::Seconds>)> =
            BTreeMap::new();
        for record in self.of_type("assistant") {
            let at = record["timestamp"]
                .as_str()
                .and_then(flume_seams::rfc3339_read);
            for block in record["message"]["content"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|block| block["type"] == "tool_use")
            {
                if let Some(id) = block["id"].as_str() {
                    let description = block["input"]["description"].as_str().map(str::to_string);
                    calls.insert(id, (description, at));
                }
            }
        }
        let mut tasks: Vec<OwnTask> = vec![];
        for record in self.of_type("user") {
            let result = &record["toolUseResult"];
            let id = result["backgroundTaskId"].as_str().or_else(|| {
                (result["status"] == "async_launched")
                    .then(|| result["agentId"].as_str())
                    .flatten()
            });
            let Some(id) = id.filter(|id| running.contains(*id)) else {
                continue;
            };
            if tasks.iter().any(|task| task.id == id) {
                continue;
            }
            let call = record["message"]["content"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|block| block["type"] == "tool_result")
                .and_then(|block| block["tool_use_id"].as_str())
                .and_then(|call| calls.get(call));
            let (description, since) = call.cloned().unwrap_or_default();
            tasks.push(OwnTask {
                id: id.to_string(),
                description,
                since,
            });
        }
        tasks
    }

    /// The text of every tool result.
    fn results(&self) -> Vec<String> {
        self.of_type("user")
            .filter_map(|record| record["message"]["content"].as_array())
            .flatten()
            .filter(|block| block["type"] == "tool_result")
            .filter_map(|block| match &block["content"] {
                Value::String(text) => Some(text.clone()),
                other => content_text(other),
            })
            .collect()
    }

    /// How the latest turn stands. Each `assistant` record holds the
    /// `stop_reason` of its whole message, so the turn ended where the last
    /// record of the conversation is a message that stopped for no tool; an
    /// API error's message broke it off; and any other last record, a
    /// prompt, a tool's call or its result, or none, leaves it under way.
    /// What `/exit` and a local command write is of no turn.
    pub fn turn(&self) -> TurnRead {
        let of_no_turn = |record: &Value| {
            record["type"] == "user"
                && content_text(&record["message"]["content"]).is_some_and(|text| {
                    let text = text.trim_start();
                    text.starts_with("<local-command-")
                        || tagged(text, "command-name")
                            .first()
                            .is_some_and(|name| matches!(*name, "/exit" | "/quit"))
                })
        };
        let last = self
            .records
            .iter()
            .rev()
            .filter(|record| record["type"] == "user" || record["type"] == "assistant")
            .find(|record| !of_no_turn(record));
        match last {
            Some(record) if record["type"] == "assistant" => {
                if record["isApiErrorMessage"] == true {
                    return TurnRead::BrokenOff;
                }
                match record["message"]["stop_reason"].as_str() {
                    None | Some("tool_use" | "pause_turn") => TurnRead::UnderWay,
                    Some(_) => TurnRead::Ended,
                }
            }
            _ => TurnRead::UnderWay,
        }
    }

    /// The agent's last message's text.
    pub fn last_message(&self) -> Option<String> {
        self.of_type("assistant")
            .filter_map(|record| content_text(&record["message"]["content"]))
            .filter(|text| !text.trim().is_empty())
            .last()
    }
}
