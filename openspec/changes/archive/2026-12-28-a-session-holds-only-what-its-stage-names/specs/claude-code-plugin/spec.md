# Spec Delta

## MODIFIED Requirements

### Requirement: /launch, and launch, status, message and wake over MCP

The plugin SHALL give a person's session `/launch <brief>`, which launches
through `flume launch --json` and reports the place, and SHALL serve
over MCP by `flume mcp` the tools `status`, answering what `flume status
--json` answers and settling nothing, and `message`, `launch` and
`wake`, each of the last three turned into the command line's arguments
and run by its parser and act, its result the act's JSON and a refusal
marked an error (7, 53, 57, 60, 132, section 9).

#### Scenario: status over MCP

- **WHEN** a scripted MCP session initializes `flume mcp`, lists its tools and calls `status`
- **THEN** the tool's result is the JSON `flume status --json` gives over the same state, and nothing is written

#### Scenario: message over MCP

- **WHEN** a scripted MCP session calls `message` with the target `east/planner` and words, on a host whose source declares the address with a run
- **THEN** the tool's result is the JSON `flume message east/planner <words> --json` gives, its key `message/east/planner/<token>`

#### Scenario: launch over MCP, refused as the command line refuses it

- **WHEN** a scripted MCP session calls `launch` naming a kind no declaration holds
- **THEN** the tool's result is the refusal `flume launch` gives for it, marked an error, and no place is made (4)

## ADDED Requirements

### Requirement: A launched agent gets the plugin's hooks and its named skills

An agent that flume starts with a list of what it holds SHALL be given the plugin's hooks and hooks module whole, and no command, skill or server of the plugin that the list does not name. flume's own server SHALL reach it by the start's list of servers.

#### Scenario: The plugin of a launched agent

- **WHEN** a code agent is started whose stage names no skill of flume's
- **THEN** each event of the plugin's hooks and its hooks module are there, and `/launch` and `setting-up-flume` are not listed

### Requirement: The setup guide asks whether agents remember

The skill `setting-up-flume` SHALL have the agent ask the person "Should your agents remember things from one piece of work to the next? Off is the default.", with what each answer does. It SHALL have the agent write `memories = "program"` where the answer is yes, and no line of it otherwise.

#### Scenario: The skill holds the question

- **WHEN** the skill's text is read
- **THEN** it holds the question in those words, what yes and no each do, the line `memories = "program"` for a yes, the tables that the line may stand in, and that a no writes nothing
