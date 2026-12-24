# Spec Delta

## MODIFIED Requirements

### Requirement: Every layer may give the effort, taken whole

The effort SHALL come from the first layer of clause 32 that gives it,
a stage's own before every stage's, as the model does, and SHALL be
taken whole from that layer; the launch's, the repository's and the
kind's SHALL be those the launch read, and the host's as they stand at
each start (21, 32, 197).

#### Scenario: The launch's over the kind's

- **WHEN** a kind gives `[kinds.bump.agents] effort = "high"`, and its launch gives `--agent code.effort=max`
- **THEN** code's agent starts with `max` from `launch`, and every other stage's with `high` from `kind` (32, S103)

#### Scenario: The host's over the repository's

- **WHEN** the host gives `[kinds.fix.agents] effort = "medium"` and the repository's own file gives `[kinds.fix.agents] effort = "xhigh"`
- **THEN** a fix's agent starts with `medium` from `host-kind` (32, 197)

#### Scenario: An effort for a repository, a stream and every agent

- **WHEN** the host gives `[agents] effort = "medium"`, `[agents.streams.work] effort = "high"` and `[repositories."/r".agents] effort = "xhigh"`, and the repository `/s`'s file gives `[agents] effort = "low"`
- **THEN** a fix's agent in `/r` starts with `xhigh` from `host-repository`, one in `/s` in `work` with `high` from `host-stream`, and one in `/s` in `default` with `medium` from `host`, the host's layers coming before the repository's (32, 143, 197)

#### Scenario: The host's table changed after the launch

- **WHEN** the host's `[kinds.change.agents]` gives `effort = "high"` at a change's launch and `effort = "xhigh"` before its verify starts
- **THEN** construct's agent starts with `high` and verify's with `xhigh`, each from `host-kind`, and construct's keeps `high` (32)
