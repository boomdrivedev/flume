# Verify

The change `an-older-flume-mcp-server-refuses-each-call` on
`change/an-older-flume-mcp-server-refuses-each-call` at `afc24465a`,
cut from `bolt/an-older-flume-mcp-server-touches-nothing`.

## The whole checks

`devenv shell -- sluice exec bolt/an-older-flume-mcp-server-touches-nothing`
ran the gate's checks that the worktree's changes since `39a38e2` affect,
once. It passed, exit 0:

| task | outcome |
|---|---|
| `nix:typecheck` | passed, "every case holds" |
| `root:format` | passed |
| `flume:format` | passed |
| `flume:lint` | passed, clippy finished with no warning |

sluice recorded the 4 results under their keys for `afc2446`.

## OpenSpec

- `devenv shell -- openspec instructions apply --change an-older-flume-mcp-server-refuses-each-call --json`:
  state `all_done`, 7 of 7 tasks done (1.1, 1.2, 2.1, 3.1, 3.2, 3.3,
  4.1).
- `devenv shell -- openspec validate an-older-flume-mcp-server-refuses-each-call --strict`:
  "Change 'an-older-flume-mcp-server-refuses-each-call' is valid".

## The tasks' own checks

Each task's check, run as the task names it, passed:

| task | check | outcome |
|---|---|---|
| 1.1 | `cargo test -p flume --lib a_version_names_a_release_of_three_parts_of_digits` | 1 passed |
| 1.2 | `cargo test -p flume --lib profiles::merge_queue::sluice::tests::a_sluice_` | 4 passed |
| 2.1 | `cargo test -p flume --lib the_hello_gives_flume_hosts_release` | 1 passed |
| 3.1 | `cargo test -p flume --lib an_older_server_refuses_each_call` | 1 passed |
| 3.2 | `cargo test -p flume --lib a_server_not_older_goes_on_to_the_tool` | 1 passed |
| 3.3 | `cargo test -p flume --test commands status_over_mcp` | 1 passed |
| 4.1 | `sluice exec bolt/an-older-flume-mcp-server-touches-nothing -- moon run site:build` | built, all internal links valid |

## The requirements and their scenarios

`claude-code-plugin`, ADDED.

### An older MCP server refuses each call

Met. `answer` in `crates/flume/src/commands/mcp.rs` holds each
`tools/call` of `status` and the five acts to `older(own, host)` before
it dispatches: `older` reads the host's release through the reader
(`crate::served::version` from `Command::Mcp`, the version flume host's
hello names), reads both through `crate::release::of`, and refuses where
both name a release and the server's is the less. The refusal is
`Answer::refused(words).to_json()` as the tool's text, `isError: true`,
with design 5's words, which name both releases and say to reconnect the
server or start a new session, and name no agent program's command. On
a refusal neither `status` nor `act` runs, so no core is built and
flume host is asked nothing past the gate's hello.

- **Each tool called while flume host is newer**: held by
  `an_older_server_refuses_each_call`, which calls all six tools on a
  server of 0.47.0 with a reader that answers 0.48.0: each result is
  marked an error and its refusal is design 5's words naming 0.47.0 and
  0.48.0, the reader is read six times, once a call, and `build` is
  called none. `status` reached past the gate would refuse with other
  words, so the refusal's exact text shows it was not reached.
- **The session's start and the tools listed while older**: held by the
  same test: `initialize`, `ping` and `tools/list` give replies equal to
  a session whose releases are the same, the six tools listed, each with
  an input schema. `initialize`, `ping`, `tools/list`, an unknown tool
  and an unknown method pass no gate in `answer`.

### An MCP server not older answers as before

Met. `older` gives none where the reader refuses (no flume host
answers), where either version names no release (`0.0.0`, or a version
that is not three parts of ASCII digits), and where the server's release
is the same or the newer, so the call goes on to `status` or `act` as
before.

- **The host's release**: held by `status_over_mcp`, which runs the
  built `flume mcp` against the test's flume host, each of the tree's
  release: `status` gives the JSON `flume status --json` gives over the
  same state, and the host's state holds the same files after.
- **A newer server, a release of none, and no flume host**: held by
  `a_server_not_older_goes_on_to_the_tool`, which calls `wake` with
  (0.48.0, 0.47.0), (0.0.0, 0.48.0), (0.47.0, 0.0.0), (0.47.0, `dev`),
  (0.47.0, 0.47.0) and with a reader that is `served::version_at` on a
  socket where nothing listens: each result is the test's own `build`
  refusal, and `build` is called once a call.

## The rest of the design

- One reading of a release: `crates/flume/src/release.rs` gives
  `of(version)`, and the sluice profile's `release(line)` now calls it
  and keeps no reading of a version's parts of its own; the sluice
  profile's tests pass unchanged.
- `served::version_at` and `served::version` send the hello, read its
  `version` and ask nothing, giving `reach_at`'s words where nothing
  answers; `reach_at` and `reach` are unchanged.
- The `flume mcp` section of `site/src/content/docs/reference/commands.md`
  says what the server reads at each call, what an older server does,
  how to reconnect, and that a build of main, `0.0.0`, names no release.
- No change to flume host's socket, its schema or the host's state.

## Outcome

The whole checks pass, every task is done, the change validates, and
the work meets each requirement and scenario of its spec. The change is
archived with `openspec archive an-older-flume-mcp-server-refuses-each-call --yes`.
