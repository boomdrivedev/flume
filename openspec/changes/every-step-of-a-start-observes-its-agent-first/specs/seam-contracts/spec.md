## ADDED Requirements

### Requirement: The host gives when it booted

The host seam SHALL give the time of the host's last boot by the host's clock, none by default, for a host that gives none. An exit's why SHALL include `rebooted`, serialized in snake case, which a held state and status give as any other exit (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: The real host's boot

- **WHEN** the unit test `the_real_host_booted_before_this_process_started` asks the real host for its boot time
- **THEN** it answers a time before the start of the test's own process and before now

#### Scenario: An exit by a reboot round trips

- **WHEN** the unit test `an_observation_round_trips` writes and reads an observation exited with the why `rebooted`
- **THEN** it reads the same, written as `"rebooted"`
