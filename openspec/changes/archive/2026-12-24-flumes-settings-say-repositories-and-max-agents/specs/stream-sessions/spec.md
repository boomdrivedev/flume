# Spec Delta

## MODIFIED Requirements

### Requirement: A launch names its place's session

A launch SHALL name a session for every stage or one by its settings'
`session`, which SHALL come before every session its stream names. No
other layer SHALL give one: a kind's agents table naming `session` gives
nothing, and a host's refuses its file. A stage whose settings name a
pane SHALL open beside it, whatever session is named (32, 107, 158, 199;
`a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused`).

#### Scenario: A launch's session over its stream's

- **WHEN** a fix is launched on `work` with `--agent session=review`
- **THEN** its agents open in the session `review`, whatever its stream (107, S82)

#### Scenario: One stage's session

- **WHEN** a change is launched on `work` with `--agent verify.session=review`
- **THEN** its construct and code agents open in `work` and its verify agent in `review` (32, 107)

#### Scenario: A pane before a session

- **WHEN** a launch names the pane `operator` for a conversation stage and the session `review` for every stage
- **THEN** the conversation's agent opens beside `operator` (107)

#### Scenario: A session no other layer gives

- **WHEN** a launch's declaration gives a stage's agent `session = "x"`
- **THEN** it is not read as a setting, and the fix's agents open in its stream's session (32, 158)

#### Scenario: A session in the host's agents table

- **WHEN** the host's `[kinds.fix.agents]` gives `session = "y"`
- **THEN** the configuration is refused naming the table and `session` (107)

#### Scenario: A launch's session over the stream's word for a kind

- **WHEN** the host's `work` names `work-design` for research, and a research place is launched on `work` with `--agent session=review`
- **THEN** every one of its agents opens in `review` (107, 199, S106)

#### Scenario: A launch's session over the stream's word for a stage

- **WHEN** the host's `work` names `work-review` for release's review, and a release is launched on `work` with `--agent session=elsewhere`
- **THEN** every one of its agents opens in `elsewhere` (107, 199, S106)

#### Scenario: A pane before the stream's word for a kind

- **WHEN** the host's `work` names `work-design` for a kind with a conversation stage, and a launch of that kind on `work` names the pane `operator` for that stage
- **THEN** the conversation's agent opens beside `operator`, and the kind's other stages in `work-design` (107, 199, S106)

## REMOVED Requirements

### Requirement: A table's other key refuses the starts that read it

**Reason**: a key that flume does not know refuses the whole file, in a stream's table for a kind or a stage as in every other table.
**Migration**: take the key out of the table; the refusal names the table and the key (`host-configuration`, "A key flume does not know is refused").
