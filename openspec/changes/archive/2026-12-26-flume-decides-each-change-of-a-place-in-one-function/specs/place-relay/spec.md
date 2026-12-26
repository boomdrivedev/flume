# Spec Delta

## MODIFIED Requirements

### Requirement: A relay writes, settles and keeps nothing

A relay SHALL write no event and no file, record no act, settle nothing and keep nothing it carried but the last screen given, held to compare with; status and the list SHALL name no relay (56, 120, 200, 221; core.16, core.57).

#### Scenario: Nothing written

- **WHEN** a relay types `secret-typed` and is given a screen holding `secret-screen`, then its link closes
- **THEN** the place is at the version it was before, it holds no new act, the place's status answers as it did before the relay, and no event the fake stores hold has `secret-typed` or `secret-screen` (56, 221)

#### Scenario: Through the binary under herdr

- **WHEN** a fix is launched on a host whose terminal is herdr, with the stand-in agent program, `flume relay fix--one` runs once the fix's agent has said it started, the text `relay-marker` is written to its input and then the input is closed
- **THEN** its first line is a screen of the agent's pane, a later line is a screen holding `relay-marker`, its last line is the relayed answer ended by the caller, it exits 0, the place is at the version it was before, and no file under the host's state directory holds `relay-marker` (107, 221, 222, C.5)
