# A client waits on a busy flume host

## Why

On deneb, on 2026-12-07, `flume status` refused with "refused: reading
its answer from flume host: Resource temporarily unavailable (os error
35)", and the same command answered in full a minute later
(afterthought-ops' signal `flume-status-refuses-on-a-busy-socket`).
`os error 35` is `EAGAIN` on macOS: flume host's socket was busy, not
failed. The client of flume host's socket, which `status` and every
other command that asks flume host go through, read with
`BufRead::lines` and refused on any error of a read, `EAGAIN` and
`EWOULDBLOCK` among them. Those errors say that the read is not ready
yet, and nothing failed. Where the socket's timeout ran out, the client
also gave the same `os error 35` words, which name no bound.

## What Changes

- **A client waits on a busy socket.** The client's socket does not
  block. A read or a write that would block waits until the socket is
  ready, and the call is made again. It waits at most `WITHIN`, the
  client's bound of 60 seconds, for each line that it sends or reads,
  as before.
- **It refuses only past its bound, or on a socket that fails.** Where
  flume host does not take or give a line within the bound, the
  refusal names the bound. Any other error of the socket refuses with
  that error, as before.
- **A line is read whole.** The bytes of a line that comes in parts are
  kept between reads, so a wait in the middle of a line loses nothing.
- Nothing else in flume's behaviour changes: the protocol, the bound,
  and the words of every other refusal stay as they were.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `command-line`: a command that asks flume host waits while its socket
  is busy, and refuses only past its bound, naming it, or on a socket
  that fails.

## Impact

- `crates/flume/src/served.rs`: the client's connection, `Asking`,
  which `ask_at` goes through, and its unit tests.
- `crates/flume/Cargo.toml`: nix's `poll` feature, on which the client
  waits. nix is already a dependency, so `Cargo.lock` does not change.
