//! Claude Code's channel for flume's notices: its session's own inbox, a
//! Unix socket that 2.1.322 opens for each session and names to its hooks
//! in [`VARIABLE`]
//! (each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice).
//! The `SessionStart` and `UserPromptSubmit` hooks keep the address in the
//! start's record, and [`post`] writes one line to it, a user's message
//! from [`FROM`], which the session takes between two acts of a turn, or
//! as a turn of its own at rest, its input left as typed. The line is
//! taken with no approval where [`SETTING`] is [`ACCEPT`], which every
//! start's own settings give; a policy the host's administrator manages,
//! and a repository's own settings where they are stricter, stand over
//! it. The inbox answers nothing, so a line written whole is all that is
//! known. The token beside the address is never kept: the release asks for
//! it on Windows alone. Every fragment of the release this rests on is in
//! [`fragments`].

use super::record::Record;
use flume_seams::Posted;
use serde_json::json;
use std::io::{ErrorKind, Write};
use std::os::unix::net::UnixStream;
use std::sync::mpsc;
use std::time::Duration;

/// The variable that names a session's inbox to its hooks.
pub const VARIABLE: &str = "CLAUDE_CODE_MESSAGING_SOCKET";

/// The setting that says what a session does with a line that reaches it.
pub const SETTING: &str = "crossSessionInbound";

/// The setting's value that takes a line with no approval.
pub const ACCEPT: &str = "accept";

/// Whom a notice says it is from.
pub const FROM: &str = "flume";

/// How long a post waits in all.
pub const WITHIN: Duration = Duration::from_secs(2);

/// How long the connection stays open once the line is written, as the
/// release's own client keeps one, so the session reads who wrote it.
const LINGER: Duration = Duration::from_millis(150);

/// The line `notice` is posted as: one JSON object, a user's message.
pub fn line(notice: &str) -> String {
    let message = json!({
        "type": "user",
        "message": { "role": "user", "content": notice },
        "from": FROM,
        "priority": "next",
    });
    format!("{message}\n")
}

/// `notice` written to the inbox the start's session last reported, as
/// `record` keeps it, within [`WITHIN`]: posted once the line is written
/// whole, and else not reached, with why and no path.
pub fn post(record: &Record, notice: &str) -> Posted {
    let Some(inbox) = record.inbox() else {
        return not_reached("its session has reported no inbox");
    };
    let (line, (told, tells)) = (line(notice), mpsc::channel());
    // A connect of a Unix socket takes no bound of its own, so the post
    // runs beside its caller, which waits the bound out and no longer.
    std::thread::spawn(move || {
        let connected = UnixStream::connect(&inbox.address).and_then(|mut stream| {
            stream.set_write_timeout(Some(WITHIN))?;
            stream.write_all(line.as_bytes())?;
            Ok(stream)
        });
        match connected {
            Ok(stream) => {
                let _ = told.send(Ok(()));
                std::thread::sleep(LINGER);
                drop(stream);
            }
            Err(error) => {
                let _ = told.send(Err(error.kind()));
            }
        }
    });
    match tells.recv_timeout(WITHIN) {
        Ok(Ok(())) => Posted::Posted,
        Ok(Err(ErrorKind::NotFound)) => not_reached("the inbox its session reported is gone"),
        Ok(Err(ErrorKind::ConnectionRefused)) => {
            not_reached("nothing listens at the inbox its session reported")
        }
        Ok(Err(ErrorKind::WouldBlock | ErrorKind::TimedOut)) | Err(_) => {
            not_reached("its session's inbox did not take the line within 2 seconds")
        }
        Ok(Err(kind)) => not_reached(&format!("its session's inbox was not reached: {kind}")),
    }
}

fn not_reached(why: &str) -> Posted {
    Posted::NotReached { why: why.into() }
}

/// The source fragments of 2.1.322 the channel rests on, each named and
/// as the release's program holds it: the variable a session names its
/// inbox in, for each process it starts; the fields of the line it reads,
/// its type, its content, whom it is from and its priority; the setting's
/// three values and its place in the settings schema; and the sources it
/// is read from, the flag's over the user's.
pub fn fragments() -> Vec<(&'static str, String)> {
    vec![
        (
            "the variable that names a session's inbox",
            format!("process.env.{VARIABLE}=e,"),
        ),
        (
            "a line's type",
            "if(e.type===\"user\")await ze(e,n,s,o,f);".into(),
        ),
        (
            "a line's content, a string that is not empty",
            "let r=e.message?.content;if(typeof r!==\"string\"||r.length===0)".into(),
        ),
        (
            "whom a line is from",
            "bne({kind:\"peer\",from:e.from??\"unknown\",".into(),
        ),
        ("a line's priority", "dLt(e.priority)??\"next\"".into()),
        (
            "the setting's three values",
            format!("$un=[\"{ACCEPT}\",\"hold\",\"refuse\"]"),
        ),
        (
            "the setting as the settings schema declares it",
            format!("{SETTING}:{}", super::settings::INBOUND),
        ),
        (
            "the setting's sources, the flag's over the user's",
            "for(let o of[\"policySettings\",\"flagSettings\",\"userSettings\"])".into(),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notice_is_one_line_of_json_from_flume() {
        let notice =
            "flume: 1 waits for east/ops. ops: \"look\". Read it: flume inbox --recipient east/ops";
        let line = line(notice);
        assert_eq!(line.matches('\n').count(), 1);
        assert!(line.ends_with('\n'));
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&line).expect("JSON"),
            json!({
                "type": "user",
                "message": { "role": "user", "content": notice },
                "from": "flume",
                "priority": "next",
            })
        );
    }
}
