## ADDED Requirements

### Requirement: The terminal seam says whether it brings an agent back

The terminal seam SHALL say whether the terminal can bring back an agent whose program ended, asking the terminal's program nothing: that it can by default (77; `flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: A terminal that says nothing of it

- **WHEN** the unit test `a_terminal_that_keeps_the_seams_default_may_bring_an_agent_back` asks a terminal that answers only the seam's required operations
- **THEN** it answers that it can (77)

### Requirement: The terminal seam's kept answers from what its tidies recorded

The terminal seam's `kept` SHALL name each thing the terminal made and keeps for what flume did not make, with what holds it, as the terminal's tidies recorded it, and SHALL ask the terminal's program nothing. A record SHALL go once the terminal answers its thing gone, so nothing asks about it again (138; `when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there`, `one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: What a tidy kept

- **WHEN** the terminal seam's scenario `terminal: tidy keeps what a person's pane holds, named, and closes nothing it did not make` runs against the fake terminal in `the_fake_terminal_passes_the_terminal_scenarios`
- **THEN** after the tidy keeps the workspace a person's pane holds, `kept` names it with that pane (138)

#### Scenario: A profile's kept asks nothing

- **WHEN** the unit tests `herdrs_kept_reads_its_records_and_asks_herdr_nothing` and `rexs_kept_reads_its_records_and_asks_rex_nothing` ask each profile's `kept` over a stand-in that logs each call
- **THEN** each names what its tidy recorded, and its stand-in logs no call (138)
