//! A client's lines on another process's socket: JSON objects, one to a
//! line, sent and read on a socket that does not block
//! (residents-speak-json-lines-over-a-unix-socket). flume host's own client
//! asks through it ([`crate::served`]), and so does the merge queue's
//! profile.
//!
//! A client waits while the other side is busy. Where its socket would
//! block, the client waits until the socket is ready, at most its bound for
//! each line ([`Bounds`]). A moment that the client gives ends the wait for
//! every line after it too. A client that gives its process's halt reads it
//! each [`TICK`] while it waits: once the halt is set, the call ends there
//! with no answer, through [`Halted::end`]
//! (no-wait-on-another-tool-holds-a-resident-past-its-bounds).

use flume_seams::Halted;
use nix::errno::Errno;
use nix::fcntl::{fcntl, FcntlArg, FdFlag};
use nix::poll::{poll, PollFd, PollFlags, PollTimeout};
use nix::sys::socket::{connect, socket, AddressFamily, SockFlag, SockType, UnixAddr};
use serde_json::Value;
use std::io::{ErrorKind, Read as _, Write as _};
use std::os::fd::{AsFd as _, AsRawFd as _};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::time::{Duration, Instant};
use weir_bounded::Halt;

/// How long a wait goes before it reads its halt again.
pub const TICK: Duration = Duration::from_millis(100);

/// A moment that ends every wait of a call, and how long the call had to
/// it, which the words of a refusal name.
#[derive(Clone, Copy, Debug)]
pub struct Until {
    at: Instant,
    span: Duration,
}

impl Until {
    /// The moment `at`, for a call that begins now.
    pub fn new(at: Instant) -> Until {
        let left = at.saturating_duration_since(Instant::now());
        // The part of a millisecond that passed since the caller took the
        // moment is given back, so the words name the bound it gave.
        let span = Duration::from_millis(left.as_micros().div_ceil(1000) as u64);
        Until { at, span }
    }
}

/// What ends a client's waits: its bound for each line, and where its
/// caller gives them, a moment that ends them all and its process's halt.
#[derive(Clone, Debug)]
pub struct Bounds {
    pub line: Duration,
    pub until: Option<Until>,
    pub halt: Option<Halt>,
}

impl Bounds {
    /// The bound `line` for each line, and nothing more.
    pub fn each(line: Duration) -> Bounds {
        Bounds {
            line,
            until: None,
            halt: None,
        }
    }

    /// The end of a wait for one line that begins now, and how long it is
    /// as a refusal names it.
    fn end(&self) -> (Instant, Duration) {
        let line = Instant::now() + self.line;
        match self.until {
            Some(until) if until.at < line => (until.at, until.span),
            _ => (line, self.line),
        }
    }

    /// Ends the call where its halt is set, the wait for `what` from `peer`
    /// named in its words.
    fn read_halt(&self, what: &str, peer: &str) {
        if self.halt.as_ref().is_some_and(Halt::halted) {
            Halted::end(format!(
                "the wait for {what} on {peer} ended, as this process stops"
            ));
        }
    }

    /// How long to wait at once of a wait that ends at `end`: up to its
    /// end, and with a halt no longer than [`TICK`]; none once it passed.
    fn step(&self, end: Instant) -> Option<Duration> {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return None;
        }
        Some(match self.halt {
            Some(_) => left.min(TICK),
            None => left,
        })
    }
}

/// A client's connection to `peer`, the other side as the words of a
/// refusal name it. It refuses only where a bound passes, and its words
/// name the bound, or where the socket fails.
pub struct Lines {
    stream: UnixStream,
    peer: &'static str,
    bounds: Bounds,
    /// The bytes read after the last whole line.
    kept: Vec<u8>,
}

impl Lines {
    /// A connection to `peer` on the socket at `at`, connected without
    /// blocking. Where the listener's backlog is full, Linux answers that
    /// the connect would block, and it is tried again within the bounds;
    /// macOS refuses it at once, as it refuses one that no process listens
    /// for. `unanswered` gives the words of a socket that no process
    /// answers on.
    pub fn connect(
        at: &Path,
        peer: &'static str,
        bounds: Bounds,
        unanswered: impl FnOnce(std::io::Error) -> String,
    ) -> Result<Lines, String> {
        const WHAT: &str = "the connection";
        let (end, span) = bounds.end();
        loop {
            bounds.read_halt(WHAT, peer);
            match connected(at) {
                Ok(stream) => return Lines::on(stream, peer, bounds),
                Err(error) if error.kind() == ErrorKind::Interrupted => {}
                Err(error) if error.kind() == ErrorKind::WouldBlock => match bounds.step(end) {
                    // A socket that is not connected has nothing to poll
                    // for, so the wait is a sleep.
                    Some(step) => std::thread::sleep(step.min(TICK)),
                    None => return Err(untaken(peer, WHAT, span)),
                },
                Err(error) => return Err(unanswered(error)),
            }
        }
    }

    /// The connection to `peer` on `stream`.
    pub fn on(stream: UnixStream, peer: &'static str, bounds: Bounds) -> Result<Lines, String> {
        stream
            .set_nonblocking(true)
            .map_err(|error| format!("asking {peer}: {error}"))?;
        Ok(Lines {
            stream,
            peer,
            bounds,
            kept: Vec::new(),
        })
    }

    /// Sends `line` and its newline. `what` names the line in the words of a
    /// refusal. Once the halt is set, nothing is sent.
    pub fn send(&mut self, line: &Value, what: &str) -> Result<(), String> {
        let peer = self.peer;
        self.bounds.read_halt(what, peer);
        let bytes = format!("{line}\n").into_bytes();
        let (end, span) = self.bounds.end();
        let mut sent = 0;
        while sent < bytes.len() {
            match (&self.stream).write(&bytes[sent..]) {
                Ok(0) => return Err(format!("writing to {peer}: it took none of {what}")),
                Ok(written) => sent += written,
                Err(error) => match self.wait(error, PollFlags::POLLOUT, end, what) {
                    Ok(true) => {}
                    Ok(false) => return Err(untaken(peer, what, span)),
                    Err(error) => return Err(format!("writing to {peer}: {error}")),
                },
            }
        }
        Ok(())
    }

    /// The next line that the peer sends, as JSON. `what` names the line in
    /// the words of a refusal.
    pub fn line(&mut self, what: &str) -> Result<Value, String> {
        let peer = self.peer;
        let (end, span) = self.bounds.end();
        let mut chunk = [0; 8192];
        let mut searched = 0;
        loop {
            if let Some(at) = self.kept[searched..].iter().position(|&byte| byte == b'\n') {
                let end = searched + at;
                let line: Vec<u8> = self.kept.drain(..=end).collect();
                let line = &line[..end];
                return serde_json::from_slice(line).map_err(|error| {
                    let line = String::from_utf8_lossy(line);
                    format!("{peer}'s {what}, {line}, is not JSON: {error}")
                });
            }
            searched = self.kept.len();
            match (&self.stream).read(&mut chunk) {
                Ok(0) => return Err(format!("{peer} closed the connection before {what}")),
                Ok(read) => self.kept.extend_from_slice(&chunk[..read]),
                Err(error) => match self.wait(error, PollFlags::POLLIN, end, what) {
                    Ok(true) => {}
                    Ok(false) => {
                        return Err(format!(
                            "{peer} did not give {what} within {}, the most a client waits on its socket",
                            weir_bounded::span(span)
                        ))
                    }
                    Err(error) => return Err(format!("reading {what} from {peer}: {error}")),
                },
            }
        }
    }

    /// Waits after a read or a write that gave `error`. Where the socket
    /// would block, it waits until the socket is ready for `ready`, but not
    /// after `end`, and reads the halt between. Where a signal cut the call
    /// short, it waits for nothing. It gives true to try the call again, and
    /// false once `end` has passed. Any other error is the socket's failure,
    /// and it gives that.
    fn wait(
        &self,
        error: std::io::Error,
        ready: PollFlags,
        end: Instant,
        what: &str,
    ) -> std::io::Result<bool> {
        match error.kind() {
            ErrorKind::Interrupted => return Ok(true),
            ErrorKind::WouldBlock => {}
            _ => return Err(error),
        }
        self.bounds.read_halt(what, self.peer);
        let Some(step) = self.bounds.step(end) else {
            return Ok(false);
        };
        // poll counts whole milliseconds. The wait rounds up, so that the
        // last part of a millisecond is waited and not spun.
        let timeout = PollTimeout::try_from(step.as_millis() + 1).unwrap_or(PollTimeout::MAX);
        match poll(&mut [PollFd::new(self.stream.as_fd(), ready)], timeout) {
            Ok(_) | Err(Errno::EINTR) => Ok(true),
            Err(errno) => Err(errno.into()),
        }
    }
}

/// The words where `peer` did not take `what` within `span`.
fn untaken(peer: &str, what: &str, span: Duration) -> String {
    format!(
        "{peer} did not take {what} within {}, the most a client waits on its socket",
        weir_bounded::span(span)
    )
}

/// One connect to the socket at `at` that does not block, its descriptor
/// closed in each process this one starts.
fn connected(at: &Path) -> std::io::Result<UnixStream> {
    // std's own check of the path, for its words where the path is too long.
    std::os::unix::net::SocketAddr::from_pathname(at)?;
    let stream = UnixStream::from(socket(
        AddressFamily::Unix,
        SockType::Stream,
        SockFlag::empty(),
        None,
    )?);
    fcntl(&stream, FcntlArg::F_SETFD(FdFlag::FD_CLOEXEC))?;
    stream.set_nonblocking(true)?;
    connect(stream.as_raw_fd(), &UnixAddr::new(at)?)?;
    Ok(stream)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::thread::spawn;

    /// A socket's path of the test's own, short enough for one.
    fn at(name: &str) -> PathBuf {
        let at = std::env::temp_dir().join(format!("fln-{name}-{}", std::process::id()));
        let _ = std::fs::remove_file(&at);
        at
    }

    fn unanswered(error: std::io::Error) -> String {
        format!("the peer answers on no socket ({error})")
    }

    /// Bounds with 60 seconds for each line, ended by the moment 300
    /// milliseconds from now, or by a halt set 300 milliseconds from now.
    fn ended(by_halt: bool) -> Bounds {
        let mut bounds = Bounds::each(Duration::from_secs(60));
        let soon = Duration::from_millis(300);
        if by_halt {
            let halt = Halt::default();
            bounds.halt = Some(halt.clone());
            spawn(move || {
                std::thread::sleep(soon);
                halt.halt();
            });
        } else {
            bounds.until = Some(Until::new(Instant::now() + soon));
            bounds.halt = Some(Halt::default());
        }
        bounds
    }

    /// `call` run to its end within 30 seconds, which a busy computer keeps
    /// and a wait of the 60 seconds for a line does not: its words where it
    /// refused, or the words it ended halted with.
    fn words(call: impl FnOnce() -> Result<(), String> + Send + 'static) -> Result<String, String> {
        let began = Instant::now();
        let ended = spawn(call).join();
        let took = began.elapsed();
        assert!(took < Duration::from_secs(30), "it ended after {took:?}");
        match ended {
            Ok(answer) => Ok(answer.expect_err("the peer said nothing")),
            Err(payload) => Err(payload
                .downcast::<Halted>()
                .expect("a halted call's payload")
                .words),
        }
    }

    /// Each kind of wait ended once by its moment and once by its halt.
    #[test]
    fn a_line_waited_for_ends_at_its_moment_and_at_its_halt() {
        for by_halt in [false, true] {
            let (client, _silent) = UnixStream::pair().expect("a pair of sockets");
            let bounds = ended(by_halt);
            let read = words(move || {
                Lines::on(client, "the peer", bounds)?
                    .line("its answer")
                    .map(drop)
            });
            assert_eq!(
                read,
                match by_halt {
                    false => Ok("the peer did not give its answer within 300ms, the most a client waits on its socket".into()),
                    true => Err("the wait for its answer on the peer ended, as this process stops".into()),
                }
            );

            let (client, _silent) = UnixStream::pair().expect("a pair of sockets");
            let bounds = ended(by_halt);
            let sent = words(move || {
                let large = Value::String("a".repeat(4 << 20));
                Lines::on(client, "the peer", bounds)?.send(&large, "the ask")
            });
            assert_eq!(
                sent,
                match by_halt {
                    false => Ok("the peer did not take the ask within 300ms, the most a client waits on its socket".into()),
                    true => Err("the wait for the ask on the peer ended, as this process stops".into()),
                }
            );

            // A listener that accepts nothing, its backlog filled.
            let full = at(if by_halt { "halt" } else { "until" });
            let _listener = std::os::unix::net::UnixListener::bind(&full).expect("a listener");
            let mut waiting = vec![];
            while let Ok(stream) = connected(&full) {
                waiting.push(stream);
            }
            let bounds = ended(by_halt);
            let on = full.clone();
            let connected =
                words(move || Lines::connect(&on, "the peer", bounds, unanswered).map(drop));
            if cfg!(target_os = "linux") {
                assert_eq!(
                    connected,
                    match by_halt {
                        false => Ok("the peer did not take the connection within 300ms, the most a client waits on its socket".into()),
                        true => Err("the wait for the connection on the peer ended, as this process stops".into()),
                    }
                );
            } else {
                // macOS refuses a connect to a full backlog at once.
                let refused = connected.expect("a refusal");
                assert!(
                    refused.starts_with("the peer answers on no socket"),
                    "{refused}"
                );
            }
            let _ = std::fs::remove_file(&full);
        }

        // Once the halt is set, nothing is connected.
        let halt = Halt::default();
        halt.halt();
        let bounds = Bounds {
            halt: Some(halt),
            ..Bounds::each(Duration::from_secs(60))
        };
        let none = at("none");
        let ended = words(move || Lines::connect(&none, "the peer", bounds, unanswered).map(drop));
        assert!(ended.is_err(), "{ended:?}");
    }
}
