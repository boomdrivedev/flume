# Design

## Context

See proposal.md, Why, for the problem, and the `claude-code-plugin`
delta for the requirements.

`flume mcp` (`crates/flume/src/commands/mcp.rs`) serves six tools. The
`status` tool asks flume host for the status
(`flume-host-serves-status-and-its-subscription-on-its-socket`); the act
tools, `message`, `launch`, `wake`, `hibernate` and `resume`, run the
command line's parser and act through the `build` the server is handed,
which reaches flume host before each build
(`each-command-of-flume-asks-flume-host`). Each resident's socket opens
with a hello that names its version (`residents-speak-json-lines-over-a-unix-socket`):
the client sends `{"hello": "flume/<version>"}`, and flume host answers
with its `version`, its protocol, its pid and its start, and says
nothing of a client that then closes and asks nothing (`served.rs`).
`served::reach_at` already sends the hello and refuses where the answer
names no version; it gives the caller nothing of the answer.

flume already reads one tool's release and refuses by it: the sluice
profile reads `sluice --version` and hands no work to a sluice older
than `LEAST_RELEASE` (`flume-hands-no-work-to-a-merge-queue-too-old-to-merge-it-by-itself`).
Its private `release(line)` reads a version of three parts of ASCII
digits, and `0.0.0`, which a build of main says, as naming no release.
flume's own tree names `0.0.0` on main (`main-names-version-0-0-0`), and
a build takes its version from its tree alone
(`a-build-takes-its-version-from-its-tree`), so every build the checks
run is `0.0.0`, the server and flume host alike.

The claims this design relies on:

- `an-older-flume-mcp-server-refuses-each-call@d453de6ef428`, the
  decision this change builds.
- `residents-speak-json-lines-over-a-unix-socket@e206fd1f4f9f`: the
  host's release is the version flume host's hello names.
- `each-command-of-flume-asks-flume-host@367267c1b6f8`: the gate reaches
  flume host as each command does, and where none answers the tools
  refuse as they do now.
- `flume-host-serves-status-and-its-subscription-on-its-socket@38e4a20dcec5`:
  the `status` tool's answer, unchanged past the gate.
- `each-surface-answers-from-one-core-in-one-form-that-only-gains-fields@3fa3e02b37a9`:
  the refusal takes the form every refusal over MCP takes.
- `flume-hands-no-work-to-a-merge-queue-too-old-to-merge-it-by-itself@17d689a3fc35`:
  the other reading of a release, which this change makes one.
- `main-names-version-0-0-0@beed3874e15c`: `0.0.0` names no release.
- `an-upgrade-of-flume-or-sluice-starts-with-no-state@7b54881d4001`: a
  release keeps the state of the release before it, so a newer server
  reads the host's state as its own.
- `a-tool-has-no-mode-that-only-its-tests-use@5c166944dc3e`: no switch
  or variable sets the server's own release.
- `code-outside-a-profile-names-no-tool@689dfd51f07b`: the refusal names
  no agent program's command.
- `one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify@01b284faa918`:
  each task names its own narrow check.

The design reaches no tool. flume host is flume's own resident, reached
through `served`, and no seam or profile changes: the sluice profile
keeps its behavior and calls a reading that names no tool.

## Goals / Non-Goals

**Goals:**

- An older server touches nothing of the host's state on any tool call,
  and its agent reads why and what to do.
- One reading of what release a version names, for every place flume
  compares releases.

**Non-Goals:**

- A server newer than flume host. A release keeps the state of the
  release before it (`an-upgrade-of-flume-or-sluice-starts-with-no-state`),
  so such a server answers as now. The decision binds the older server
  alone.
- Servers of releases before this one. They lack the gate, and keep
  their behavior until their sessions reconnect.
- The hooks of a session's plugin, which run a binary by its absolute
  path. The decision binds the MCP server.
- flume host refusing an older client by the version its hello sends.
  The decision puts the refusal in the server, where the agent reads it
  as the tool's answer.

## Decisions

### 1. The host's release is flume host's hello

`served` gains `version()`, beside `reach()`: it sends the hello to this
host's flume host, reads the answer's `version`, closes the connection
and asks nothing, as `reach_at` does, and gives the version or the words
that say why no answer came. `reach_at` keeps its behavior.

- Not taken: `flume --version` from the `PATH`. The `PATH` is the
  session's environment, which it also kept from its start, and the
  `flume` there is not what reads and writes the host's state. flume
  host is.
- Not taken: a file that names the installed release. None exists, and a
  file is one more thing a host moves on upgrade.

### 2. The gate stands before each tool call, every call

`answer` reads the host's release at each `tools/call`, before it
dispatches the call to `status` or an act, and does not keep it: the
host moves during a session, and may move back. `initialize`, `ping`,
`tools/list` and the replies to an unknown method or tool pass no gate:
none reads the host's state, and an agent that lists the tools still
sees them and learns why at its first call.

- Not taken: reading the release once at `initialize`. A host that moves
  after the session began is the case the decision covers.
- Not taken: refusing `initialize`. Claude Code shows a server that
  fails to start as failed, with no reason, which is the decision's
  option 2.

### 3. One reading of a release

A new module, `crates/flume/src/release.rs`, gives `of(version) ->
Option<(u64, u64, u64)>`: the version, trimmed, is three parts joined by
`.`, each of ASCII digits alone, and `0.0.0` names none. Tuples compare
part by part as numbers, so `0.9.0` is older than `0.10.0`. The sluice
profile's `release(line)` reads its line's words as it does now and
calls `release::of` for the version word, so flume reads a release one
way wherever it compares one.

The gate refuses only where both versions name a release and the
server's is the less. Where either names none, the call goes on: a
build of main is no release, so it is neither older nor newer than one,
and the checks run a build of main as both server and flume host.

- Not taken: `0.0.0` as older than every release. A build of main run
  against an installed host would refuse each call, and no test-only
  mode may give the binary another release
  (`a-tool-has-no-mode-that-only-its-tests-use`).
- Not taken: a semver crate. The sluice profile already reads a release
  as three parts of digits with none, and a version with a prerelease or
  a build part names no release there. One reading keeps that.

### 4. Where no flume host answers, the call goes on

Where the hello gets no answer, the gate lets the call go on, and each
tool refuses as it does now: an act's `build` reaches flume host and
refuses with its words, and `status` asks flume host and refuses. The
gate adds no second refusal for a host with no flume host.

### 5. The refusal's form and words

The refused call's result is `{"content": [{"type": "text", "text":
<the refusal's JSON>}], "isError": true}`, the text
`Answer::refused(words).to_json()`, as the `status` tool's refusal is.
The words name both releases and the way back, and no agent program's
command:

> this flume MCP server runs flume 0.47.0, older than the host's flume
> 0.48.0, so it refuses each call and reads and writes nothing of the
> host's state: reconnect the server, or start a new session, and the
> host's flume 0.48.0 answers

### 6. The server is handed its own release and the reader

`serve` and `answer` take the server's own release and a reader of
flume host's release, beside `build` and the repository.
`commands/mod.rs` hands them `crate::VERSION` and `served::version`. A
unit test in `mcp.rs` serves a scripted session with its own release
`0.47.0` and a reader that answers `0.48.0`, and a `build` that counts
its calls, so the refusal is proved without a binary of another release
or a mode only tests use.

## Risks / Trade-offs

- [A tool call reaches flume host once more: an act's call sends two
  hellos, the gate's and its build's] → each is one round trip on a
  Unix socket, bounded by `served`'s `WITHIN`, and folding the gate into
  `build` would leave `status`, which builds no core, ungated.
- [The host moves between the gate's hello and the act] → the window is
  one call's; the next call refuses.
- [A long session has no flume tools until it reconnects] → the
  decision accepts it: the refusal says how to reconnect.
- [Servers of releases before this one still write the host's state] →
  nothing in this release reaches them. Once each session reconnects,
  its server carries the gate.

## Migration Plan

None. The change writes no state and changes no socket or schema. A
host takes it with its next release of flume, and each session takes it
at its next connection of the server.
