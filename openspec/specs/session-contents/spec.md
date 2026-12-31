# session-contents Specification

## Purpose
What a session that flume launches starts with: the skills, sub-agents, tools and plugins that its stage and its repository name, how those names add up, where a named plugin is found, what refuses a start, and the host's way to give its agents their person's own setup.

## Requirements

### Requirement: A stage and its repository name what a session holds

Each agents table of a kind and of a repository MAY give `skills`, `tools`, `subagents` and `plugins`, each a list of names. A session SHALL start with the names of every such table that speaks of its stage, added together, each once, and SHALL list no other skill, sub-agent or tool (`a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name`).

#### Scenario: A repository adds its own

- **WHEN** a kind's stage `code` gives `skills = ["one"]` and the repository's `[agents]` gives `skills = ["two", "one"]`
- **THEN** the code agent is given `one` and `two`, `one` from `kind` and `two` from `repository`

#### Scenario: Another stage's names

- **WHEN** a kind gives `skills = ["one"]` to its stage `code` and `skills = ["two"]` to its stage `verify`
- **THEN** the code agent is given `one` and no `two`

#### Scenario: Nothing named

- **WHEN** no table gives any of the four
- **THEN** the agent is given no skill, no sub-agent and the tools that every stage has

### Requirement: A statechart's stage names them in its params

A stage of a statechart kind MAY give `skills`, `tools`, `subagents` and `plugins` in its `params`, which SHALL be read as its agents table's are and added to them.

#### Scenario: Named in params

- **WHEN** a statechart's state gives `params = { skills = ["one"], agents = [{ skills = ["two"] }] }`
- **THEN** its agent is given `one` and `two`, each from `kind`

### Requirement: A tool is named by flume's own word

A tool SHALL be named by one of flume's words, `shell`, `wait`, `skill`, `read`, `edit`, `write`, `search` and `fetch`, which each agent's profile maps to its program's tools. Every stage SHALL have the first six, named or not. The tool that starts sub-agents SHALL be there where a sub-agent is named, and not otherwise.

#### Scenario: Two more tools

- **WHEN** a stage gives `tools = ["search", "fetch"]`
- **THEN** its agent is given the six that every stage has, `search` and `fetch`

#### Scenario: No word of flume's

- **WHEN** a stage gives `tools = ["Bash"]`
- **THEN** the declaration does not read, in words naming the field, `Bash`, the closest word `shell` and flume's words

### Requirement: A tool that is not on the list is refused

The agent program's profile SHALL hold the list of the tools that a table can name, made for one release of the program. A name that is not on it SHALL refuse the declaration, naming the field, the name, the closest word where one is close, the list and the release that the list is for. The core SHALL hold no such list (`code-outside-a-profile-names-no-tool`).

#### Scenario: A misspelled tool

- **WHEN** a stage gives `tools = ["serch"]`
- **THEN** the declaration does not read, in words naming the field, `serch` and the closest word `search`

#### Scenario: A tool that a later release has

- **WHEN** a stage names a tool that the program got after the list was made
- **THEN** the declaration does not read, in words naming the tool and the release that the list is for

### Requirement: A server's tool is named only where the stage lists the server

A tool of a server SHALL refuse the declaration, naming the tool and the server, unless the stage lists that server. No agents table lists a server, so none is named: an agent has each tool of the servers that it is given.

#### Scenario: A server's tool

- **WHEN** a stage gives `tools = ["mcp__docs__find"]`
- **THEN** the declaration does not read, in words naming the field, the tool and the server `docs`

### Requirement: The host and the launch name none of the four

A host's agents table or a launch that gives `skills`, `tools`, `subagents` or `plugins` SHALL be refused, naming the table and the key, since the stage and the repository name what a session holds.

#### Scenario: The host gives skills

- **WHEN** the host's `[kinds.fix.agents]` gives `skills = ["one"]`
- **THEN** every launch and start is refused naming `kinds.fix.agents` and `skills`

### Requirement: Each tool that the repository uses brings its plugin

A session SHALL be given the plugin of each merge queue and claims profile that its repository binds, where that profile names one, and each plugin that a `plugins` list names. A plugin SHALL give its hooks and the named skills and sub-agents of its own, written `<plugin>:<name>`, and nothing else.

#### Scenario: The bound merge queue

- **WHEN** a repository binds a merge queue whose profile names the plugin `queue`, and a stage gives `skills = ["queue:using"]`
- **THEN** its agent is given the plugin `queue` with the one skill `using`

#### Scenario: A plugin named by the repository

- **WHEN** the repository's `[agents]` gives `plugins = ["claims"]`, and no skill of `claims` is named
- **THEN** each of its agents is given the plugin `claims` with no skill

### Requirement: The plugin of a source goes to a stage that asks the source

A source of context MAY name, by `plugin` of its `[context.<name>]`, the plugin that comes with it. A stage whose context asks that source SHALL be given the plugin, and any other stage SHALL NOT, whoever else names it. A session that resumes while the sources cannot be read SHALL keep the plugins that it began with. flume SHALL NOT tell which from the name of a kind, a stage or a tool (`a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name`).

#### Scenario: One stage asks and one does not

- **WHEN** the repository's `[context.claims]` gives `plugin = "claims"`, its `[agents]` gives `plugins = ["claims", "other"]`, and of a kind's two stages `code` alone lists `claims`
- **THEN** the agent of `code` is given `claims` and `other`, and the agent of `verify` is given `other` and no `claims`

#### Scenario: A source of the host's

- **WHEN** the host's `[context.claims]` gives `plugin = "claims"`, the repository names no such source, and a stage asks it
- **THEN** its agent is given `claims`, from `host`

#### Scenario: A session resumed while the sources do not read

- **WHEN** a stage that asks the source of the plugin `claims` hibernates, the default branch's sources can then not be read, and the stage resumes
- **THEN** the resumed session is given `claims`, as it began

### Requirement: A plugin is found where the host says

A plugin's folder SHALL be the one that the host's `[plugins]` gives under its name, else the one of that name in the account's own list of plugin folders. A start whose plugin is in neither, or whose folder holds no such plugin, SHALL be refused before anything opens, naming the plugin and `[plugins]`.

#### Scenario: Found nowhere

- **WHEN** a repository uses the plugin `queue`, and neither the host's `[plugins]` nor the account names it
- **THEN** the stage is refused in words naming `queue` and `[plugins]`, and no terminal opens

#### Scenario: In both

- **WHEN** the host's `[plugins]` and the account each give a folder for `queue`
- **THEN** the start uses the host's

### Requirement: A named thing that is not there does not stop a start

A skill or a sub-agent that is named and found neither in the repository nor in a plugin of the start SHALL be left out, and the start's record SHALL keep its name and where it was looked for.

#### Scenario: A skill the repository lacks

- **WHEN** a stage names the skill `one`, and neither the repository nor a plugin holds it
- **THEN** the agent starts without it, and the start's record names `one` as not found

### Requirement: A host may give its agents their person's own setup

The host's `[agents]` MAY give `servers`, `listed` or `account`, `listed` where it is left out. Under `account`, a session SHALL start with its person's own skills, sub-agents, tools, servers and hooks, and flume SHALL leave none of them out. It SHALL leave `memories` as it is (`agents-that-run-as-their-person-may-keep-that-persons-claude-setup`). Any other value SHALL refuse the configuration.

#### Scenario: The person's setup

- **WHEN** the host gives `[agents] servers = "account"`, and a fix is launched
- **THEN** its agent is started with flume's plugin and settings beside its person's setup, no list of what it holds is given, and status says `account`

#### Scenario: Another value

- **WHEN** the host gives `[agents] servers = "mine"`
- **THEN** every launch and start is refused naming `agents.servers`, `mine`, `listed` and `account`

### Requirement: Memories are a setting of their own

An agent's `memories` SHALL say what its session remembers of earlier ones, in every session that flume starts, a standing role's among them. With `"off"`, flume's default, it SHALL neither read nor save its program's notes, and those on disk SHALL stay. With `"program"`, it SHALL use them. No other setting SHALL change it, `servers` among them (`a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name`).

#### Scenario: Memories with a list

- **WHEN** the host's `[agents]` gives `memories = "program"` and no `servers`
- **THEN** a fix's agent is started with its list of skills, tools and servers, and with memories on

#### Scenario: The person's setup without memories

- **WHEN** the host's `[agents]` gives `servers = "account"` and no `memories`
- **THEN** a fix's agent is started with its person's setup, and with memories off, from `default`

#### Scenario: A place's agent and a standing role's

- **WHEN** no layer gives `memories`, a fix is launched, and an end wakes a standing role
- **THEN** the fix's agent and the role's talk are each started with memories off, from `default`

#### Scenario: A standing role that remembers

- **WHEN** the host's `[kinds.desk.agents]` gives `memories = "program"`, and an end wakes a standing role of the kind `desk`, whose talk later resumes
- **THEN** its talk is started and resumed with its program's notes, from `host-kind`, and a fix's agent with memories off

### Requirement: Memories resolve as each other setting of an agent

`memories` SHALL be a key of each agents table that gives `model`, and of a launch, resolved at each start by itself from the first layer that gives it, a stage's own first in each (`an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order`). A table that gives other keys and no `memories` SHALL hide none. A value but `"off"` and `"program"` SHALL be refused naming the table, the key and the value.

#### Scenario: The host before a repository

- **WHEN** the host's `[agents]` gives `memories = "off"`, and a repository's `[agents]` gives `memories = "program"`
- **THEN** an agent in that repository is started with memories off, from `host`

#### Scenario: A repository where the host says nothing

- **WHEN** no table of the host gives it, and a repository's `[agents]` gives `memories = "program"`
- **THEN** an agent in that repository is started with memories on, from `repository`

#### Scenario: A kind and a stream of the host's

- **WHEN** the host gives `memories = "off"` in `[agents]`, `"program"` in `[agents.streams.work]` and `"off"` in `[kinds.fix.agents]`
- **THEN** in the stream `work` a change's agent is started with memories on, from `host-stream`, and a fix's with them off, from `host-kind`

#### Scenario: A stage with settings of its own

- **WHEN** the host's `[agents]` gives `memories = "program"`, and the stage `verify` has a table of the host's that gives `effort` alone
- **THEN** the verify agent is started with memories on, from `host`

#### Scenario: No choice

- **WHEN** the host's `[agents]` gives `memories = "some"`, or `memories = false`
- **THEN** every launch and start is refused naming `agents.memories`, the value, `"off"` and `"program"`

### Requirement: Each agent program says what it does with memories

Each agent's profile SHALL say whether its program saves such notes and whether flume can turn them on and off. Where flume can, the program SHALL be started as `memories` says. Where the program has none, or flume knows no way for it, the agent SHALL start all the same, and its start SHALL record which of the two it is.

#### Scenario: A program with no such notes

- **WHEN** `memories` is `"program"`, and the agent's program saves no notes
- **THEN** the agent starts, and its start records that the program has none

#### Scenario: A program that flume knows no way for

- **WHEN** `memories` is `"off"`, and the agent's profile knows no way to turn its program's notes off
- **THEN** the agent starts, and its start records that `memories` was not passed
