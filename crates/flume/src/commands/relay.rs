//! `flume relay <place>`: a place's live agent's terminal relayed for a
//! caller that carries a person's screen and keys, in JSON lines both ways
//! whatever `--json` says
//! (a-relay-carries-a-persons-screen-and-keys-and-keeps-nothing). Out, each
//! line the core gives, `{"screen": …}` with `columns`, `rows` and `cursor`
//! beside it where the terminal gives them, `{"unread": …}` or
//! `{"untyped": …}`, `{"given": …}` to one that asked for it, and last the
//! core's answer as `--json` gives it; in, one input a line, `{"text": …}`
//! or `{"keys": [ … ]}` by flume's key names, or an ask, `{"given": …}`
//! or `{"size": …}`, read on a thread of the command's own and ended with
//! it. The
//! input's close, or an output no longer read, is the caller's close. The
//! command computes nothing of the relay itself: the core relays
//! (each-surface-answers-from-one-core-in-one-form-that-only-gains-fields).

use super::place;
use flume_core::{Answer, Engine, GivenAsked, RelayLine, RelayLink, RelayNext, SizeAsked};
use flume_seams::{Key, Typed};
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::Path;
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// What a line of input that is no input of either form is given back
/// as.
const NO_INPUT: &str =
    "a line of input is one JSON object, {\"text\": \"<text>\"}, {\"keys\": [\"<key>\", …]}, {\"given\": {\"stage\": \"<stage>\", \"start\": <n>}} or {\"size\": {\"columns\": <n>, \"rows\": <n>}}";

/// Relays the place `named` to `output` and from `input` until the
/// input closes, the output is no longer read or the agent's terminal
/// goes; the answer written last, the exit it gives returned. A refusal,
/// of the place's name, the core's building or the relay, is the only
/// line.
pub fn serve(
    named: &str,
    input: impl Read + Send + 'static,
    mut output: impl Write,
    build: &dyn Fn() -> Result<Engine, String>,
    repository: Option<&Path>,
) -> u8 {
    let reached = place::place(named, repository, &place::working(), &super::held_by(build))
        .and_then(|place| Ok((place, build()?)));
    let answer = match reached {
        Ok((place, core)) => {
            let mut link = CommandLink::new(input, &mut output);
            core.relay(&place, &mut link)
        }
        Err(refused) => Answer::refused(refused),
    };
    let _ = writeln!(output, "{}", answer.to_json());
    let _ = output.flush();
    answer.exit()
}

/// The command's side of a relay: the input's lines as they come, read
/// on a thread of the command's own, and the core's lines written to
/// the output as they are given.
struct CommandLink<W: Write> {
    lines: Receiver<String>,
    output: W,
    ticked: Instant,
}

impl<W: Write> CommandLink<W> {
    fn new(input: impl Read + Send + 'static, output: W) -> CommandLink<W> {
        let (send, lines) = channel();
        std::thread::spawn(move || {
            for line in BufReader::new(input).lines() {
                let Ok(line) = line else { break };
                if send.send(line).is_err() {
                    break;
                }
            }
        });
        CommandLink {
            lines,
            output,
            ticked: Instant::now(),
        }
    }
}

impl<W: Write> RelayLink for CommandLink<W> {
    fn give(&mut self, line: &RelayLine) -> bool {
        let Ok(written) = serde_json::to_string(line) else {
            return false;
        };
        writeln!(self.output, "{written}").is_ok() && self.output.flush().is_ok()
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
            match said(&line) {
                Ok(next) => return next,
                Err(why) => {
                    if !self.give(&RelayLine::Untyped(why)) {
                        return RelayNext::Closed;
                    }
                }
            }
        }
    }
}

/// A line of input read as the person's input or as an ask, or why it is
/// neither: no object of a form, or a key flume does not name, naming it and
/// flume's names.
pub(crate) fn said(line: &str) -> Result<RelayNext, String> {
    let read: Value = serde_json::from_str(line).map_err(|_| NO_INPUT.to_string())?;
    let Some(object) = read.as_object().filter(|object| object.len() == 1) else {
        return Err(NO_INPUT.into());
    };
    if let Some(asked) = object.get("given") {
        return serde_json::from_value::<GivenAsked>(asked.clone())
            .map(RelayNext::Given)
            .map_err(|_| NO_INPUT.into());
    }
    if let Some(asked) = object.get("size") {
        let size: SizeAsked =
            serde_json::from_value(asked.clone()).map_err(|_| NO_INPUT.to_string())?;
        if size.is_sane() {
            return Ok(RelayNext::Sized(size));
        }
        let (columns, rows) = (SizeAsked::COLUMNS, SizeAsked::ROWS);
        return Err(format!(
            "a terminal's size is from {} to {} columns and from {} to {} rows",
            columns.start(),
            columns.end(),
            rows.start(),
            rows.end()
        ));
    }
    typed(object).map(RelayNext::Typed)
}

/// The person's input that `object` holds.
fn typed(object: &serde_json::Map<String, Value>) -> Result<Typed, String> {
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

    /// How a flume before `given` and `size` read a line of its caller's or
    /// of a page's: as its own code did, word for word but for its refusal.
    fn older_typed(line: &str) -> Result<Typed, String> {
        let no_input = || "no input".to_string();
        let read: Value = serde_json::from_str(line).map_err(|_| no_input())?;
        let Some(object) = read.as_object().filter(|object| object.len() == 1) else {
            return Err(no_input());
        };
        if let Some(text) = object.get("text") {
            return text
                .as_str()
                .map(|text| Typed::Text(text.to_string()))
                .ok_or_else(no_input);
        }
        let Some(keys) = object.get("keys").and_then(Value::as_array) else {
            return Err(no_input());
        };
        keys.iter()
            .map(|key| {
                key.as_str()
                    .ok_or_else(no_input)
                    .and_then(|name| name.parse::<Key>())
            })
            .collect::<Result<Vec<Key>, String>>()
            .map(Typed::Keys)
    }

    /// An older flume types nothing of either ask, and answers each as a
    /// line that is no input, after which its relay goes on.
    #[test]
    fn an_older_flume_takes_neither_ask_for_input() {
        for ask in [
            r#"{"given":{"stage":"code","start":2}}"#,
            r#"{"size":{"columns":120,"rows":40}}"#,
        ] {
            assert!(said(ask).is_ok(), "{ask}");
            assert_eq!(older_typed(ask), Err("no input".into()), "{ask}");
        }
        assert_eq!(
            older_typed(r#"{"text":"yes"}"#),
            Ok(Typed::Text("yes".into()))
        );
    }

    #[test]
    fn a_line_of_input_read_as_text_keys_or_why_not() {
        let typed = |line: &str| match said(line) {
            Ok(RelayNext::Typed(input)) => Ok(input),
            Ok(other) => panic!("{line} is {other:?}"),
            Err(why) => Err(why),
        };
        assert_eq!(typed(r#"{"text":"yes"}"#), Ok(Typed::Text("yes".into())));
        assert_eq!(
            typed(r#"{"keys":["ctrl+c","enter"]}"#),
            Ok(Typed::Keys(vec![
                "ctrl+c".parse().unwrap(),
                "enter".parse().unwrap()
            ]))
        );
        assert_eq!(
            said(r#"{"given":{"stage":"code","start":2}}"#),
            Ok(RelayNext::Given(GivenAsked {
                stage: "code".into(),
                start: 2
            }))
        );
        for (columns, rows) in [(20, 5), (500, 300)] {
            assert_eq!(
                said(&format!(
                    r#"{{"size":{{"columns":{columns},"rows":{rows}}}}}"#
                )),
                Ok(RelayNext::Sized(SizeAsked { columns, rows }))
            );
        }
        for (columns, rows) in [(19, 40), (501, 40), (80, 4), (80, 301)] {
            assert_eq!(
                said(&format!(
                    r#"{{"size":{{"columns":{columns},"rows":{rows}}}}}"#
                )),
                Err("a terminal's size is from 20 to 500 columns and from 5 to 300 rows".into())
            );
        }
        for no in [
            "hello",
            "[]",
            r#"{"text":1}"#,
            r#"{"keys":"enter"}"#,
            r#"{"keys":[1]}"#,
            r#"{"text":"a","keys":[]}"#,
            r#"{"given":"code"}"#,
            r#"{"size":{"columns":80}}"#,
            r#"{"size":{"columns":80.5,"rows":24}}"#,
            r#"{"given":{"stage":"code"}}"#,
            r#"{"given":{"stage":"code","start":-1}}"#,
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
