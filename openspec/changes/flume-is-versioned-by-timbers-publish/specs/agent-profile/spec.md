## MODIFIED Requirements

### Requirement: Started and received from the plugin's acks

The profile SHALL read started from the start's started ack, carrying
its identity, secret, the plugin's version and the session, and
received from the start's received ack, carrying the submitted prompt's
digest; only where no ack can come SHALL it read received from the
transcript's user turn or queued `enqueue` record (38, 77, 89, 135;
record 0016). The plugin's version SHALL be the revision of the binary
that wrote the plugin.

#### Scenario: A bare resume

- **WHEN** herdr resumes a start's session with a bare `claude --resume`, no `FLUME_*` in its environment and no `--plugin-dir`
- **THEN** no started ack comes for the start, and `started` reads no (77, S41)

#### Scenario: A prompt queued while the agent worked

- **WHEN** a prompt is typed while the agent works and Claude Code submits it after the turn
- **THEN** the received ack comes at the submission, and `received` reads yes then and not before (38, 89)

#### Scenario: A plugin of another version

- **WHEN** the started ack names a plugin version other than the binary's revision
- **THEN** status reports the difference with the agent, naming the plugin's revision and the binary's
