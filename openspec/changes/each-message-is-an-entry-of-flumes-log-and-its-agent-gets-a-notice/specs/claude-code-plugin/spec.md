## ADDED Requirements

### Requirement: A session gets its notice with its draft kept

Under herdr, on a host that sets nothing for it, a notice SHALL reach a Claude Code session that flume started as a message from another session, with no approval asked of a person and nothing typed into its pane by flume, and words typed into its input and not submitted SHALL stand as typed (54, 193, 214, C.4; `each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: A notice while words are half typed

- **WHEN** the tools test `a_notice_reaches_a_session_with_its_draft_kept`, under the pinned herdr and the stand-in, which opens an inbox and holds what comes for approval unless its settings accept it, as the pinned release does, wakes the standing role `w/ops` on a host whose settings name nothing of an inbox, types words into its pane and does not submit them, and runs `flume message w/ops`
- **THEN** the stand-in logs the notice taken and none held for approval, its input still holds the words, its script's `flume inbox --confirm` gives the message whole, and status gives it confirmed

#### Scenario: A place's agent at work

- **WHEN** the tools test `a_notice_reaches_a_fixs_agent_at_work` messages a fix whose stand-in works
- **THEN** the stand-in takes the notice between two of its acts, its `flume inbox --confirm` names no recipient and gives the message, and the fix lands

## MODIFIED Requirements

### Requirement: The MCP tools take the command line's words

`flume mcp`'s `message` SHALL take `target`, `words` and `answers`; its `launch`, `kind`, `name`, `brief` and the command's other words and switches by their long names, `base`, `recipient`, `hold`, `hold_submission`, `mark`, `priority`, `stall_after`, `agent`, `stream` and `intent`, arrays where the flag repeats; its `wake`, `address`; its `hibernate`, `place` and `force`; its `resume`, `place`; and `status` alone SHALL be read-only (7, 53, 60, 132, 212, 213).

#### Scenario: The tools listed

- **WHEN** a scripted MCP session lists `flume mcp`'s tools
- **THEN** it lists `status`, `message`, `launch`, `wake`, `hibernate` and `resume`, each with its input schema, `status` alone read-only

### Requirement: The plugin carries its one hooks module

`hooks/hooks.json` SHALL name `./flume.ts` as its one module, which pins the place's line and takes no message, since the pinned Claude Code takes one hooks module per plugin, each event's hook once in it and `$` into no function of another file; and the binary SHALL write it into the plugin it gives each agent, naming the binary by its absolute path, the plugin passing the pinned Claude Code's strict validation (C.4).

#### Scenario: The plugin written for an agent

- **WHEN** the binary writes the plugin for a start
- **THEN** its `hooks/flume.ts` names the binary's absolute path where `plugins/claude` names `flume`, it holds no `hooks/line.ts`, runs no `flume hook deliver`, and `claude plugin validate --strict` passes over it

### Requirement: The engine the module rests on pinned to the release the tree holds

The plugin SHALL keep the engine types the pinned Claude Code writes, a `check-fast` task SHALL fail where they differ from the pinned release's, and its modules and tests SHALL be typed against them, so `$.ui.status`, `$.clock.every`, `$.process.run`, `$.env.get`, `session.measure` with its `changed` and `rateLimits`, and the other events the module registers on are the pinned release's (C.4; core.22, core.39).

#### Scenario: A release that moves the engine

- **WHEN** the vendored engine types differ from those the pinned Claude Code writes
- **THEN** `plugin-claude:engine-types` fails naming the file and the release (core.22)

## REMOVED Requirements

### Requirement: The deliver mod runs the hook at the session's wait

**Reason**: A notice reaches the session by its own inbox, so the plugin polls for nothing (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`). On 2026-12-19 its flag for a running turn stuck, and an idle agent took no message.

**Migration**: None. The `agent-profile` requirement "Claude Code's channel is its session inbox" holds the path.

### Requirement: The deliver mod submits what the hook prints

**Reason**: A notice reaches the session by its own inbox, so the plugin polls for nothing (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`). On 2026-12-19 its flag for a running turn stuck, and an idle agent took no message.

**Migration**: None. The agent reads what waits with `flume inbox`.

### Requirement: A role's session takes its deliveries through the deliver part, its draft kept

**Reason**: A notice reaches the session by its own inbox, so the plugin polls for nothing (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`). On 2026-12-19 its flag for a running turn stuck, and an idle agent took no message.

**Migration**: The requirement "A session gets its notice with its draft kept" holds the draft's rule.
