## MODIFIED Requirements

### Requirement: A usage limit read from Claude Code's own words

The Claude Code profile's `spent` SHALL read yes only where the
StopFailure hook recorded `rate_limit` with words that open as the
pinned release's usage-limit messages do, with the reset that their
`resets <when> (<zone>)` part names, read in that zone from when the
hook ran, `when` a time, or a date and a time joined by ` at ` or `, `.
Such words naming no reset so SHALL read yes with none; a `rate_limit`
with other words SHALL read no (146, 151, C.4).

#### Scenario: A session limit with a time of day

- **WHEN** the hook ran at 13:10 in New York and recorded `rate_limit` with "You've hit your session limit · resets 3pm (America/New_York)"
- **THEN** `spent` reads yes until 15:00 that day in New York (151, C.4)

#### Scenario: A weekly limit with a date

- **WHEN** the hook ran on 2026-11-05 at 20:40 UTC and recorded `rate_limit` with "You've hit your weekly limit · resets Nov 8 at 12am (America/New_York)"
- **THEN** `spent` reads yes until 2026-11-08 at 05:00 UTC (151, C.4)

#### Scenario: A weekly limit with a date joined by a comma

- **WHEN** the hook ran on 2026-12-18 at 00:14 UTC and recorded `rate_limit` with "You've hit your weekly limit · resets Dec 22, 7am (America/New_York)"
- **THEN** `spent` reads yes until 2026-12-22 at 12:00 UTC (151, C.4)

#### Scenario: A date in another year joined by a comma

- **WHEN** the hook ran on 2026-12-30 at 18:00 in London and the words say "resets Jan 3, 2027, 9am (Europe/London) · progress saved"
- **THEN** `spent` reads yes until 2027-01-03 at 09:00 in London (151)

#### Scenario: A reset past midnight

- **WHEN** the hook ran at 23:40 in UTC and the words say "resets 1am (UTC)"
- **THEN** `spent` reads yes until 01:00 UTC the next day (151)

#### Scenario: A budget with its plan limit's reset

- **WHEN** the words are "You've hit your team's shared budget · raise it at https://claude.ai/admin-settings/usage · your weekly limit resets Nov 8 at 12am (America/New_York)"
- **THEN** `spent` reads yes until 2026-11-08 at 05:00 UTC (151, C.4)

#### Scenario: No reset in the words

- **WHEN** the words are "You've hit your limit"
- **THEN** `spent` reads yes with no reset (146, 151)

#### Scenario: A reset in a form the release does not write

- **WHEN** the words are "You've hit your weekly limit · resets Monday (UTC) · progress saved"
- **THEN** `spent` reads yes with no reset (146, 151, C.4)

#### Scenario: A model under high load

- **WHEN** the hook recorded `rate_limit` with "Opus is experiencing high load, please use /model to switch to Sonnet"
- **THEN** `spent` reads no, and the words stay the agent's last words (43, 151)
