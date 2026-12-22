## ADDED Requirements

### Requirement: The host gives when it booted

The host seam SHALL give the time of the host's last boot by the host's clock, none by default, for a host that gives none. An exit's why SHALL include `rebooted`, serialized in snake case, which a held state and status give as any other exit (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: The real host's boot

- **WHEN** the unit test `the_real_host_booted_before_this_process_started` asks the real host for its boot time
- **THEN** it answers a time before the start of the test's own process and before now

#### Scenario: An exit by a reboot round trips

- **WHEN** the unit test `an_observation_round_trips` writes and reads an observation exited with the why `rebooted`
- **THEN** it reads the same, written as `"rebooted"`

### Requirement: The terminal seam says whether it holds its agents

The terminal seam SHALL say whether it holds what it opened, true by default, asking the terminal nothing: the printed command SHALL say it does not, its agents running where a person ran them. The core SHALL read nothing standing under an exited start's identity in a terminal that holds no agent, whatever state it answers, and SHALL read any state but stopped as something standing in one that does (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: A terminal that keeps the seam's default holds its agents

- **WHEN** the unit test `a_terminal_that_keeps_the_seams_default_holds_its_agents` asks a terminal that answers only the seam's required operations
- **THEN** it says it holds them

#### Scenario: The printed command holds no agent

- **WHEN** the profile test `the_printed_command_holds_no_agent` asks the printed command's profile
- **THEN** it says it holds none
