# Spec Delta

## MODIFIED Requirements

### Requirement: Readings from the agent's own record

The profile SHALL read own-work and asking from the transcript of the
session the plugin's SessionStart hook recorded for that start in the
place's own folder and the plugin's marks; and last words from the
transcript's last message or the reason the StopFailure hook recorded;
an answer the record does not give SHALL be unknown (43, 77, 90, 91,
93). It SHALL read nothing of whether the session ended, which is the
watch of the agent's terminal.

#### Scenario: Seam scenarios over fixture transcripts

- **WHEN** the agent seam's scenarios run against the profile over fixture transcripts of the pinned Claude Code
- **THEN** each passes: a prompt received by its ack, a background shell started and not finished as own work, an open question as asking, and a missing transcript as unknown

### Requirement: Claude Code's profile builds every part

Claude Code's profile SHALL build every part of the agent seam that a profile may degrade, each from Claude Code's own record or its plugin's hooks. So status SHALL name no part of a Claude Code agent degraded, and the core SHALL read none of its parts from its terminal or from flume's launcher (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: Claude Code's parts

- **WHEN** the profile test `claude_code_builds_every_part` asks Claude Code's profile for its parts
- **THEN** each of the fifteen is built and none is degraded, and it offers send-back, on-quiet and deliver, reports windows and reads its mode back

#### Scenario: The seam's parts scenarios

- **WHEN** the agent seam's scenarios run against Claude Code's profile in `the_profile_passes_the_agent_scenarios`
- **THEN** the parts scenarios pass, each of its answers agreeing with its parts
