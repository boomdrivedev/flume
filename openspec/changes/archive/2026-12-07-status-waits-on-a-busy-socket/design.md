# Design

## Context

Every command that asks flume host goes through one client in
`crates/flume/src/served.rs`, `ask_at`: `status`, `store`, `settle`, the
reach before a command builds its core, and the socket drive's `read`,
`place`, `places`, `commit` and `drives`
(`each-command-of-flume-asks-flume-host`). The client set the socket's
read and write timeouts to `WITHIN`, 60 seconds, and read lines with
`BufRead::lines`. A read that the timeout ends gives `EAGAIN` on macOS
and Linux, and `lines` gives any error of a read as the end of the ask.
So a read that was not ready refused with `Resource temporarily
unavailable`, whether the bound had passed or not, and the words named no
bound. `lines` also drops the part of a line that it read before an
error.

## Goals / Non-Goals

**Goals:**

- A read or a write that would block waits, and never refuses.
- A refusal only where the bound passes, naming the bound, or where the
  socket fails.
- The same bound as before: `WITHIN`, for each line sent or read.

**Non-Goals:**

- A longer bound, or a bound that a setting changes.
- flume host's own side of the socket, which tokio reads with a bound
  of its own.
- flume's client of sluice host's socket,
  `profiles/merge_queue/sluice/ask.rs`, which the brief of this fix does
  not name.

## Decisions

- **A socket that does not block, and `poll` until it is ready.**
  `Asking` sets its socket not to block. A read or a write that gives
  `WouldBlock` (`EAGAIN`, `EWOULDBLOCK`) waits in `poll` until the
  socket is ready to read or to write, for the time left of the line's
  bound, then makes the call again. A call that a signal cuts short is
  made again at once. Every moment that flume host is busy goes through
  this one path, so the tests exercise the path that the deneb refusal
  took. nix, already a dependency, gives `poll` through its `poll`
  feature, with no `unsafe`.
  - Not a loop over a blocking socket with `SO_RCVTIMEO`: a socket that
    gives `EAGAIN` before its timeout would spin until the bound, and a
    busy socket could not be tested short of the bound.
  - Not a `BufReader` kept across errors: `read_line` drops what it read
    before an error, so the client keeps its own bytes.
- **The bound is the line's.** Each line's wait begins when the client
  starts to send or read it, as each timeout did before, so the time
  that a client waits for one ask is what it was.
- **The words name the bound** in the family's words for a limit,
  `weir_bounded::span`: "flume host did not give its answer within 60s,
  the most a client waits on its socket", and "did not take" for a line
  that the client sends.
- **A line is searched only in the bytes not searched yet**, so a long
  answer that comes in many reads is read in time that grows with its
  length.

## Risks / Trade-offs

- A host that takes or gives each line just under the bound can still
  hold a client for more than the bound in one ask, as before: the
  bound is each line's, and an ask has up to four lines.
