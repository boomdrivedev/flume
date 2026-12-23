# Spec Delta

## ADDED Requirements

### Requirement: A start's record stands in its own file before its agent opens

Where an agent's profile builds started, the core SHALL write the start's record to `ran/<identity>/record.json` in the place's own folder, readable by the host's user alone, before the terminal opens the agent. The file SHALL hold no variable's value and not the start's secret. The agent's environment SHALL name the file as `FLUME_RECORD`, which no start's record holds (`a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`).

#### Scenario: The file stands at the open

- **WHEN** a fix starts under an account that gives `AGENT_HOME` and `AGENT_TOKEN`
- **THEN** the command the fake terminal opens names the file as `FLUME_RECORD` and lists it, the file reads back as the start's held record, and it holds neither a value of the two variables nor the start's secret

#### Scenario: A resume has a file of its own

- **WHEN** a hibernated stage's start is resumed under a new secret
- **THEN** the resumed agent's `FLUME_RECORD` names another file than the first agent's, and that file reads back as the record of the resumed start

#### Scenario: A start through the launcher

- **WHEN** a fix starts on a fake agent whose profile does not build started, and a command stage runs
- **THEN** neither command names a `FLUME_RECORD`, and no `record.json` is written for either
