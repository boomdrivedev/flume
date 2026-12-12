## MODIFIED Requirements

### Requirement: Installed from the repository's marketplace

The repository SHALL hold a marketplace listing the plugin, so a
session installs it, and the binary SHALL write the same plugin for the
agents it starts, once per revision of flume and binary, its manifest
naming the binary's revision as the plugin's version
(`a-build-names-its-revision-and-takes-nothing-from-outside-its-tree`).

#### Scenario: The plugin an agent loads

- **WHEN** the binary gives an agent's command twice
- **THEN** both name one plugin directory, written once, whose files equal `plugins/claude` but for the manifest, which names the binary's revision as its version

### Requirement: An older MCP server refuses each call

At each tool call, `flume mcp` SHALL read the host's release from flume
host's hello. Where the host's names a release and its own names none or
an older one, it SHALL refuse the call, marked an error, naming both,
its own as no version with its revision, and saying to reconnect the
server or start a new session, and SHALL read and write nothing of the
host's state (an-older-flume-mcp-server-refuses-each-call;
`a-tool-reads-its-version-from-the-package-that-installed-it`).

#### Scenario: Each tool called while flume host is newer

- **WHEN** a server of release 0.47.0 is called with each of `status`, `message`, `launch`, `wake`, `hibernate` and `resume`, while flume host's hello names 0.48.0
- **THEN** each call's result is a refusal marked an error that names 0.47.0 and 0.48.0 and says to reconnect the server or start a new session, and the server builds no core and asks flume host nothing past its hello

#### Scenario: A server of no version while flume host names a release

- **WHEN** a server of no version is called with `status` while flume host's hello names 0.48.0
- **THEN** the call's result is a refusal marked an error that says the server is a flume of no version, names its revision and 0.48.0, and says to reconnect the server or start a new session, and the server builds no core

#### Scenario: The session's start and the tools listed while older

- **WHEN** a server of release 0.47.0, while flume host's hello names 0.48.0, is sent `initialize`, `ping` and `tools/list`
- **THEN** each answers as it does where the releases are the same, the tools listed with their input schemas

### Requirement: An MCP server not older answers as before

`flume mcp` SHALL answer a tool call as it does without the host's
release where its own release and the host's are the same, where its
own is the newer, where the host's names no release (an empty version,
`0.0.0`, or a version that is not three parts of digits) whatever its
own names, and where no flume host answers its hello.

#### Scenario: The host's release

- **WHEN** a scripted MCP session calls `status` on a host whose flume host runs the server's own release
- **THEN** the tool's result is the JSON `flume status --json` gives over the same state, and nothing is written

#### Scenario: A newer server, a release of none, and no flume host

- **WHEN** a server of 0.48.0 is called while flume host's hello names 0.47.0, a server of 0.47.0 while it names an empty version, 0.0.0 or `dev`, a server of no version while it names an empty version, and a server of 0.47.0 while no flume host answers
- **THEN** none of the calls is refused for its release, and each goes on to the tool's own answer
