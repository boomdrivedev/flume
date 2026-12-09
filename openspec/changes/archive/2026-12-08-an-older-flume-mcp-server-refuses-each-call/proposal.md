# Proposal

## Why

A Claude Code session keeps the flume MCP server of the release the host
ran when the session began, for the session's whole life, while the host
moves to newer releases. On 2026-12-08 eleven such servers ran on one
host, the oldest at 0.6.4, and on deneb servers of 0.45.2 and 0.42.0
read the deliveries document that 0.46.0 wrote as none and wrote it
again from 1, losing each recipient's confirmations. The accepted
decision `an-older-flume-mcp-server-refuses-each-call` settles what such
a server does: it refuses each call, names both releases and how to
reconnect, and touches none of the host's state.

## What Changes

- At each tool call, `flume mcp` reads the host's release from flume
  host's hello, the version flume host names first on its socket.
- Where the server's own release and the host's each name a release,
  and the server's is the older, the call is refused, marked an error:
  the refusal names both releases and says to reconnect the server or
  start a new session, and the server builds no core, asks flume host
  nothing past its hello, and reads and writes nothing of the host's
  state.
- Where the releases are the same, where the server's is the newer, where
  either names no release (`0.0.0`, a build of main), or where flume host
  does not answer the hello, the call answers as it does now.
- `initialize`, `ping` and `tools/list` answer as they do now, since they
  read nothing of the host's state.
- What release a version names is read in one place, which the sluice
  profile's reading of `sluice --version` calls too: three parts of
  ASCII digits, `0.0.0` naming none.
- The reference page of `flume mcp` says what an older server does.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `claude-code-plugin`: a requirement that a `flume mcp` server older
  than the host's flume refuses each tool call, naming both releases and
  how to reconnect, and touches nothing of the host's state.

## Impact

- `crates/flume/src/commands/mcp.rs`: the gate before each tool call.
- `crates/flume/src/served.rs`: flume host's release as its hello names
  it.
- `crates/flume/src/release.rs` (new) and `crates/flume/src/lib.rs`: the
  one reading of a release from a version.
- `crates/flume/src/profiles/merge_queue/sluice/mod.rs`: its reading of
  `sluice --version` calls the shared reading.
- `crates/flume/src/commands/mod.rs`: `flume mcp` hands the server its
  own release and the reader of flume host's.
- `site/src/content/docs/reference/commands.md`: the `flume mcp` section.
- No change to flume host's socket, its schema or the host's state.
