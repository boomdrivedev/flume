# Spec Delta

## ADDED Requirements

### Requirement: The acks need no answer from flume host

Where `FLUME_RECORD` names a start's record, the SessionStart and UserPromptSubmit hooks, `flume ack started` and `flume ack received` SHALL compare the agent with that file and write their ack in the place's own folder. They SHALL ask flume host nothing where the agent matches. So an ack is written also where flume host is slow or away (`flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`, `each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

#### Scenario: flume host is silent

- **WHEN** flume host is stopped in its tracks, its socket open and answering nothing, and the SessionStart hook and then the UserPromptSubmit hook run for a start whose agent matches its record
- **THEN** each exits 0 within the 20 seconds Claude Code gives it, says nothing on its error stream, and the start's started ack and received ack stand while flume host is still silent

#### Scenario: No flume host

- **WHEN** no flume host answers on the socket, and the SessionStart hook runs for a start whose agent matches its record
- **THEN** it exits 0, says nothing on its error stream, and the started ack stands

### Requirement: An ack is taken only from the start its record names

An ack that reads the start's record from `FLUME_RECORD` SHALL be refused, writing nothing, where the record's digest of `FLUME_AGENT` is not the one the agent's `FLUME_AGENT` and `FLUME_SECRET` give, or where the file is not there or cannot be read (`each-agent-carries-an-identity-that-no-other-live-agent-carries`).

#### Scenario: Another secret

- **WHEN** the SessionStart hook runs with the start's `FLUME_AGENT` and `FLUME_RECORD` and another `FLUME_SECRET`
- **THEN** no ack and no word that the agent began otherwise is written

#### Scenario: Another start's record

- **WHEN** the SessionStart hook runs with a start's `FLUME_AGENT` and `FLUME_SECRET`, and a `FLUME_RECORD` that names another start's file
- **THEN** nothing is written for either start

#### Scenario: A place tidied away

- **WHEN** the SessionStart hook runs for a start whose place's own folder is gone
- **THEN** it exits 0 and does not make the folder again

### Requirement: An agent with no record file acks through flume host

Where the environment names a start and no `FLUME_RECORD`, as that of an agent an earlier flume started does, each ack SHALL take the start's record from flume's core, which reaches flume host first (`each-command-of-flume-asks-flume-host`).

#### Scenario: An agent of an earlier flume

- **WHEN** the SessionStart and UserPromptSubmit hooks run for a start with no `FLUME_RECORD` in their environment, and flume host answers
- **THEN** both acks are taken as they were

### Requirement: A hook's ask to settle an agent begun otherwise is bounded

Where an ack finds that its agent began otherwise than its start's record, the hook SHALL write what differed before it asks flume host to settle the place, and SHALL wait at most 5 seconds in all for that ask. A settle not taken SHALL lose nothing, since flume reads what was written at its next look (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

#### Scenario: Another mode while flume host is silent

- **WHEN** flume host answers nothing, and the UserPromptSubmit hook runs at the first prompt of a start whose record names `bypassPermissions`, its input's `permission_mode` reading `default`
- **THEN** within 20 seconds the hook answers a block naming both modes, no received ack is written, and the agent's record names the mode asked and the mode begun
