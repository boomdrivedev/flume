# Spec Delta

## ADDED Requirements

### Requirement: A hook with no record file leaves nothing

Where the environment names no `FLUME_RECORD`, a hook SHALL write nothing, ask flume host nothing and exit 0, since the place's folder is found by that file alone (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

#### Scenario: No record file

- **WHEN** the test `an_agent_with_no_record_file_leaves_nothing` runs the SessionStart and UserPromptSubmit hooks with no `FLUME_RECORD`
- **THEN** neither writes anything, neither builds a core, and neither holds up the agent

## MODIFIED Requirements

### Requirement: The MCP tools take the command line's words

`flume mcp`'s `message` SHALL take `target`, `words` and `answers`; its `launch`, `kind`, `name`, `brief` and the command's other words and switches by their long names, `base`, `recipient`, `mark`, `priority`, `stall_after`, `agent`, `stream` and `intent`, arrays where the flag repeats; its `wake`, `address`; its `hibernate`, `place` and `force`; its `resume`, `place`; and `status` alone SHALL be read-only (7, 53, 60, 132, 212, 213).

#### Scenario: The tools listed

- **WHEN** a scripted MCP session lists `flume mcp`'s tools
- **THEN** it lists `status`, `message`, `launch`, `wake`, `hibernate` and `resume`, each with its input schema, `status` alone read-only

### Requirement: The acks need no answer from flume host

Where `FLUME_RECORD` names a start's record, the SessionStart and UserPromptSubmit hooks, `flume ack started` and `flume ack received` SHALL compare the agent with that file and leave their ack as a message in the place's `messages/` folder, asking flume host nothing where the agent matches (`flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`, `each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

#### Scenario: flume host is silent

- **WHEN** flume host is stopped in its tracks, its socket open and answering nothing, and the SessionStart hook and then the UserPromptSubmit hook run for a start whose agent matches its record
- **THEN** each exits 0 within the 20 seconds Claude Code gives it, says in one line on its error stream that flume host did not give its hello within its bound, and the messages of the started ack and the received ack stand while flume host is still silent

#### Scenario: No flume host

- **WHEN** no flume host answers on the socket, and the SessionStart hook runs for a start whose agent matches its record
- **THEN** it exits 0, says in one line on its error stream the socket where no flume host answers, and the message of the started ack stands

### Requirement: hook usage keeps the windows and has the core take them

In a session flume started, `flume hook usage` SHALL keep the windows on its input beside the start's record with the time it ran, a later report kept there standing, and ask the core to take the start's reading with `FLUME_AGENT` and `FLUME_SECRET`; a report with a window in no form the profile reads SHALL keep nothing. It SHALL print nothing and exit 0, and in any other session read and write nothing (184, 211, C.4).

#### Scenario: A report under an account

- **WHEN** a fix's code agent flume launched under work-1 with the printed command runs the hook with `five_hour` 42 resetting at 17:00 and `seven_day` 107.5
- **THEN** the store of the host holds for work-1 a reading taken at the hook's time from the code agent's identity and the session its started ack names, `five_hour` 42 resetting at 17:00 and `seven_day` 100, `flume status --json` gives it fresh, and the hook printed nothing and exited 0 (184, 185, 211)

#### Scenario: A window in no such form

- **WHEN** the hook runs with a window naming no `kind`, then one whose `percentUsed` is `"42%"`, then one whose `resetsAt` is `at five`
- **THEN** each keeps nothing, the account's reading stands as it was, and the hook exits 0 each time (184)

#### Scenario: A start under no account

- **WHEN** a code agent flume launched on a host with no pool runs the hook with one window
- **THEN** the report is kept beside its start's record, no account's record is written, and the hook exits 0 (184)

#### Scenario: Outside a session flume started

- **WHEN** the hook runs with no `FLUME_AGENT` and no `FLUME_SECRET`
- **THEN** it prints nothing, every file under the scratch state directory has the digest it had before, and it exits 0 (C.4)

## REMOVED Requirements

### Requirement: An agent with no record file acks through flume host

**Reason**: Each start names its `FLUME_RECORD`, and a hook builds no core.

**Migration**: The requirement "A hook with no record file leaves nothing".
