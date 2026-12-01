//! `flume relay <place>` (221, 222): a place's live agent's terminal
//! relayed for a caller that carries a person's screen and keys, in JSON
//! lines both ways whatever `--json` says. Out, each line the core gives,
//! `{"screen": …}`, `{"unread": …}` or `{"untyped": …}`, and last the
//! core's answer as `--json` gives it; in, one input a line, `{"text": …}`
//! or `{"keys": [ … ]}` by flume's key names, read on a thread of the
//! command's own and ended with it (120; core.13). The input's close, or
//! an output no longer read, is the caller's close. The command computes
//! nothing of the relay itself: the core relays (core.14), in flume host,
//! which the command asks the relay on its socket and to which it carries
//! each line both ways (design 8).

use super::place;
use flume_core::{Answer, Engine, RelayLine, RelayLink, RelayNext};
use flume_seams::{Key, Typed};
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// What a line of input that is no input of either form is given back
/// as (222).
const NO_INPUT: &str =
    "a line of input is one JSON object, {\"text\": \"<text>\"} or {\"keys\": [\"<key>\", …]}";

/// Relays the place `named` to `output` and from `input` until the
/// input closes, the output is no longer read or the agent's terminal
/// goes; the answer written last, the exit it gives returned. A refusal,
/// of the place's name, the core's building or the relay, is the only
/// line (4, 61, 221).
pub fn serve(
    named: &str,
    input: impl Read + Send + 'static,
    mut output: impl Write,
    build: &dyn Fn() -> Result<Engine, String>,
    repository: Option<&Path>,
) -> u8 {
    let answer = {
        let lines = read_lines(input);
        let give = |line: &RelayLine| {
            serde_json::to_string(line).is_ok_and(|written| {
                writeln!(output, "{written}").is_ok() && output.flush().is_ok()
            })
        };
        relayed(named, repository, build, lines, give)
    };
    let _ = writeln!(output, "{}", answer.to_json());
    let _ = output.flush();
    answer.exit()
}

/// The core's relay of the place `named`, its input's lines from `lines`
/// and each line it gives handed to `give`; its answer, or the refusal of
/// the place's name or the core's building.
pub(super) fn relayed(
    named: &str,
    repository: Option<&Path>,
    build: &dyn Fn() -> Result<Engine, String>,
    lines: Receiver<String>,
    give: impl FnMut(&RelayLine) -> bool,
) -> Answer {
    let held = |place: &flume_seams::PlaceId| build().is_ok_and(|core| core.held(place).is_some());
    let reached = place::place(named, repository, &held).and_then(|place| Ok((place, build()?)));
    match reached {
        Ok((place, core)) => {
            let mut link = CommandLink {
                lines,
                give,
                ticked: Instant::now(),
            };
            core.relay(&place, &mut link)
        }
        Err(refused) => Answer::refused(refused),
    }
}

/// The relay the act `acting` asks, through the host's flume host: each
/// line of this process's input sent it, each line it gives written to
/// the output, and its answer written last; the exit the answer gives, or
/// why no flume host answered (design 8).
pub fn ask(acting: &crate::served::Acting) -> Result<u8, String> {
    let (lines, mut writer) = crate::served::socket()
        .map_err(crate::served::Unanswered::NoHost)
        .and_then(|socket| crate::served::acted_at(&socket, acting))
        .map_err(|unanswered| unanswered.words())?;
    std::thread::spawn(move || {
        for line in BufReader::new(std::io::stdin()).lines() {
            let Ok(line) = line else { break };
            if writeln!(writer, "{line}").is_err() {
                break;
            }
        }
        let _ = writer.shutdown(std::net::Shutdown::Write);
    });
    let mut out = std::io::stdout().lock();
    for line in lines {
        let Ok(line) = line else { break };
        let read: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
        if let Some(document) = read.get("document") {
            let answer =
                serde_json::from_value::<Answer>(document.clone()).unwrap_or_else(|error| {
                    Answer::refused(format!("flume host's answer is not flume's: {error}"))
                });
            let _ = writeln!(out, "{}", answer.to_json());
            let _ = out.flush();
            return Ok(answer.exit());
        }
        if writeln!(out, "{line}").is_err() || out.flush().is_err() {
            break;
        }
    }
    let answer =
        Answer::refused(crate::served::Unanswered::Lost("it closed the connection".into()).words());
    let _ = writeln!(out, "{}", answer.to_json());
    Ok(answer.exit())
}

/// The lines of `input`, read on a thread of the command's own.
fn read_lines(input: impl Read + Send + 'static) -> Receiver<String> {
    let (send, lines) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(input).lines() {
            let Ok(line) = line else { break };
            if send.send(line).is_err() {
                break;
            }
        }
    });
    lines
}

/// The command's side of a relay: the input's lines as they come, and
/// each line the core gives handed on as it is given (221).
struct CommandLink<G: FnMut(&RelayLine) -> bool> {
    lines: Receiver<String>,
    give: G,
    ticked: Instant,
}

impl<G: FnMut(&RelayLine) -> bool> RelayLink for CommandLink<G> {
    fn give(&mut self, line: &RelayLine) -> bool {
        (self.give)(line)
    }

    fn next(&mut self, every: Duration) -> RelayNext {
        loop {
            let due = self.ticked + every;
            let line = match self
                .lines
                .recv_timeout(due.saturating_duration_since(Instant::now()))
            {
                Ok(line) => line,
                Err(RecvTimeoutError::Timeout) => {
                    self.ticked = Instant::now();
                    return RelayNext::Tick;
                }
                Err(RecvTimeoutError::Disconnected) => return RelayNext::Closed,
            };
            if line.trim().is_empty() {
                continue;
            }
            match typed(&line) {
                Ok(input) => return RelayNext::Typed(input),
                Err(why) => {
                    if !self.give(&RelayLine::Untyped(why)) {
                        return RelayNext::Closed;
                    }
                }
            }
        }
    }
}

/// A line of input read as the person's input, or why it is none: no
/// object of either form, or a key flume does not name, naming it and
/// flume's names (222).
fn typed(line: &str) -> Result<Typed, String> {
    let read: Value = serde_json::from_str(line).map_err(|_| NO_INPUT.to_string())?;
    let Some(object) = read.as_object().filter(|object| object.len() == 1) else {
        return Err(NO_INPUT.into());
    };
    if let Some(text) = object.get("text") {
        return text
            .as_str()
            .map(|text| Typed::Text(text.to_string()))
            .ok_or_else(|| NO_INPUT.into());
    }
    let Some(keys) = object.get("keys").and_then(Value::as_array) else {
        return Err(NO_INPUT.into());
    };
    keys.iter()
        .map(|key| {
            key.as_str()
                .ok_or_else(|| NO_INPUT.to_string())
                .and_then(|name| name.parse::<Key>())
        })
        .collect::<Result<Vec<Key>, String>>()
        .map(Typed::Keys)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_of_input_read_as_text_keys_or_why_not() {
        assert_eq!(typed(r#"{"text":"yes"}"#), Ok(Typed::Text("yes".into())));
        assert_eq!(
            typed(r#"{"keys":["ctrl+c","enter"]}"#),
            Ok(Typed::Keys(vec![
                "ctrl+c".parse().unwrap(),
                "enter".parse().unwrap()
            ]))
        );
        for no in [
            "hello",
            "[]",
            r#"{"text":1}"#,
            r#"{"keys":"enter"}"#,
            r#"{"keys":[1]}"#,
            r#"{"text":"a","keys":[]}"#,
        ] {
            assert_eq!(typed(no), Err(NO_INPUT.to_string()), "{no}");
        }
        let refused = typed(r#"{"keys":["enter","hyper+x"]}"#).unwrap_err();
        assert!(
            refused.starts_with("hyper+x is no key flume names") && refused.contains("pagedown"),
            "{refused}"
        );
    }
}
