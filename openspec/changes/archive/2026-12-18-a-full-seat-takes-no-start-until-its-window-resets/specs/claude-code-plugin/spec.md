## ADDED Requirements

### Requirement: StopFailure asks flume host to settle the place

Once it has recorded the failure, the StopFailure hook SHALL ask flume
host to settle the place, as the Stop hook does, without waiting on its
quiet, so a stage whose agent stopped at its usage limit moves with no
caller's act (146;
`a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another`).

#### Scenario: A usage limit settles the place

- **WHEN** the hook runs with `error` `rate_limit` and a usage limit's words in an agent whose start names flume host's socket
- **THEN** flume host is asked to settle the agent's place, and the hook exits 0 whether or not it takes the ask (146)

### Requirement: The received ack clears a failed turn

The record SHALL hold the failure of the agent's latest turn alone: the
UserPromptSubmit hook's received ack SHALL clear the failure that the
StopFailure hook recorded, leaving the agent's last words (146, 151).

#### Scenario: The next prompt clears it

- **WHEN** the StopFailure hook recorded a usage limit, and the agent then takes a prompt that the UserPromptSubmit hook acks received
- **THEN** the agent's record holds no failure, its last words stay, and `spent` reads no (146, 151)
