# Spec Delta

## ADDED Requirements

### Requirement: Each start is given its own address

Each start of an agent and of a command's run SHALL be given `FLUME_RECIPIENT`, its own place's address. No call that flume makes of a terminal SHALL pass on a variable of another start, so nothing that outlives a start holds one (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: Two starts of two places

- **WHEN** a stage of each of two places starts, the second while flume runs in the environment of the first
- **THEN** each agent's `FLUME_RECIPIENT` is its own place's address, and the terminal's own process holds no variable of either start

## MODIFIED Requirements

### Requirement: A start's record stands in its own file before its agent opens

The core SHALL write each start's record, an agent's and a command's run's alike, to `ran/<identity>/record.json` in the place's own folder, readable by the host's user alone, before the terminal opens it. The file SHALL hold no variable's value and not the start's secret. The start's environment SHALL name the file as `FLUME_RECORD`, which no start's record holds (`a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`).

#### Scenario: The file stands at the open

- **WHEN** a fix starts under an account that gives `AGENT_HOME` and `AGENT_TOKEN`
- **THEN** the command the fake terminal opens names the file as `FLUME_RECORD` and lists it, the file reads back as the start's held record, and it holds neither a value of the two variables nor the start's secret

#### Scenario: A resume has a file of its own

- **WHEN** a hibernated stage's start is resumed under a new secret
- **THEN** the resumed agent's `FLUME_RECORD` names another file than the first agent's, and that file reads back as the record of the resumed start

#### Scenario: A start through the launcher

- **WHEN** a fix starts on a fake agent whose profile does not build started, and a command stage runs
- **THEN** each command names its own `FLUME_RECORD`, and each file reads back as the record of its start
