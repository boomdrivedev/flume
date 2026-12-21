## MODIFIED Requirements

### Requirement: An older MCP server refuses each call

At each tool call, `flume mcp` SHALL read the host's version from flume
host's hello. Where the host's names a version and its own names none or
an older one, by SemVer precedence with a prerelease below its release,
it SHALL refuse the call, marked an error, naming both, its own as no
version with its revision, and saying to reconnect the server or start a
new session, and SHALL read and write nothing of the host's state
(an-older-flume-mcp-server-refuses-each-call).

#### Scenario: Each tool called while flume host is newer

- **WHEN** a server of version 0.47.0 is called with each of `status`, `message`, `launch`, `wake`, `hibernate` and `resume`, while flume host's hello names 0.48.0
- **THEN** each call's result is a refusal marked an error that names 0.47.0 and 0.48.0 and says to reconnect the server or start a new session, and the server builds no core and asks flume host nothing past its hello

#### Scenario: A prerelease of the host's version

- **WHEN** a server of version 0.48.0-pre.2 is called with `status` while flume host's hello names 0.48.0, and a server of 0.48.0-pre.1 while it names 0.48.0-pre.2
- **THEN** each call's result is a refusal marked an error that names both versions, and the server builds no core (`an_older_server_refuses_each_call` in `crates/flume/src/commands/mcp.rs`)

#### Scenario: A server of no version while flume host names a release

- **WHEN** a server of no version is called with `status` while flume host's hello names 0.48.0, and while it names 0.0.0
- **THEN** each call's result is a refusal marked an error that says the server is a flume of no version, names its revision and the host's version, and says to reconnect the server or start a new session, and the server builds no core

#### Scenario: The session's start and the tools listed while older

- **WHEN** a server of version 0.47.0, while flume host's hello names 0.48.0, is sent `initialize`, `ping` and `tools/list`
- **THEN** each answers as it does where the versions are the same, the tools listed with their input schemas

### Requirement: An MCP server not older answers as before

`flume mcp` SHALL answer a tool call as it does without the host's
version where its own version and the host's are the same, where its
own is the newer by SemVer precedence, where the host's names no
version (an empty version, or text that is no SemVer version with no
build metadata) whatever its own names, and where no flume host answers
its hello.

#### Scenario: The host's release

- **WHEN** a scripted MCP session calls `status` on a host whose flume host runs the server's own version
- **THEN** the tool's result is the JSON `flume status --json` gives over the same state, and nothing is written

#### Scenario: A newer server, a release of none, and no flume host

- **WHEN** a server of 0.48.0 is called while flume host's hello names 0.47.0 and while it names 0.48.0-pre.2, a server of 0.47.0 while it names an empty version, 0.0.0, `dev` or `0.47.0+build.1`, a server of no version while it names an empty version, and a server of 0.47.0 while no flume host answers
- **THEN** none of the calls is refused for its version, and each goes on to the tool's own answer (`a_server_not_older_goes_on_to_the_tool` in `crates/flume/src/commands/mcp.rs`)
