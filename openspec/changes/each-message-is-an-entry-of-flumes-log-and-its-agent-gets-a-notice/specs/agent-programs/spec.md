## MODIFIED Requirements

### Requirement: The common profile builds no part

The common profile SHALL build none of the agent seam's parts, so the core reads each part a lesser way, and status names every part degraded. Each reading SHALL answer as the seam's default where it is asked: unknown, none, or not offered, and own settings given refused (`flume-runs-every-program-its-terminal-can-start-under-a-profile`, `the-agent-seam-answers-from-the-programs-own-record-or-says-unknown`).

#### Scenario: Nothing read of amp

- **WHEN** the profile test `the_common_profile_builds_no_part` asks the common profile over amp's entry for its parts and for each reading of an agent it started
- **THEN** its parts degrade all fifteen in their order; started, received, asking, own work, spent, windows and live answer unknown; last words and conversation none; send-back, on-quiet, guard and carry not offered; a notice not reached, its program giving no channel; no key is reserved; and its own settings `{ "x": 1 }` are refused
