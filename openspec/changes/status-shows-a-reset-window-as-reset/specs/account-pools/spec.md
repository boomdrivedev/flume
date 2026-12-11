## MODIFIED Requirements

### Requirement: An account's reading is what its program reported

An account's reading SHALL be the windows its agent program last
reported for it in a session flume started, kept in the account's own
document and asked of no program, maker or host's file. It SHALL be
fresh for fifteen minutes from when flume took it, a window past its
reset reading as nothing used; an account with none SHALL be refused
nothing, status saying why. Status SHALL give a window past its reset
as the choice reads it: reset at that time, with no reading since, and
not its old use (146, 153, 171, 184, 185, 211; core.32).

#### Scenario: A fresh reading

- **WHEN** work-1's reading, taken two minutes ago, gives its `five_hour` window 40% used and its `seven_day` window 80%
- **THEN** status gives both windows with their resets and the reading fresh, and work-1 has 20 left (184)

#### Scenario: A stale reading

- **WHEN** work-1's reading was taken twenty minutes ago and no session has reported for it since
- **THEN** status gives it stale, and a most-left pool ranks work-1 with the accounts that have no reading (184)

#### Scenario: A window past its reset

- **WHEN** work-1's reading, taken three hours ago, gives its `five_hour` window 42% used, resetting in an hour, and its `seven_day` window 91% used, resetting an hour ago
- **THEN** the `seven_day` window reads as nothing used, work-1 is not past its threshold and takes the start, and status gives `seven_day reset at <its reset>, no reading since` and `five_hour 42% (resets <its reset>)`, and in its JSON form the `seven_day` window with `used` 0, its `resets_at` and `reset` true, and the `five_hour` window with `used` 42 and no `reset` (184, 185)

#### Scenario: An account no session reported for

- **WHEN** work-3's document holds no reading, and its program's profile reports windows
- **THEN** work-3 has no reading, status gives `no session flume started has reported its windows`, and a start on its pool is not refused (184)

#### Scenario: A program whose profile gives no windows

- **WHEN** a pool's other-1 runs a program whose profile reports no windows
- **THEN** other-1 has no reading, status gives `its program's profile gives no windows`, and a start of that program on the pool is taken (171, 174, 184)

#### Scenario: An account flume runs no agent on

- **WHEN** work-2's reading was taken three hours ago, no agent of flume's has run on it since, and its `seven_day` window is 95% used, resetting Monday at 08:00
- **THEN** status gives the reading stale, and work-2 takes no start until Monday at 08:00 (184, 185)

#### Scenario: Nothing asked of the program

- **WHEN** flume chooses an account of a most-left pool whose accounts hold readings, and status is asked
- **THEN** each reading is as the account's document holds it, and the fake agent's log shows no `windows` read by the choice or by status (184; core.32)

