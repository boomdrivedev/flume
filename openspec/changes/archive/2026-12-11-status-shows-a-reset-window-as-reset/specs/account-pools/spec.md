## ADDED Requirements

### Requirement: Status gives a window past its reset as reset

Status SHALL give a window whose reset has passed at the host's clock
as the choice reads it: reset at that time, with no reading since, and
not its old use, its JSON form giving `used` 0 and `reset` true. A
window whose reset has not passed SHALL read as its reading gives it
(184, 185).

#### Scenario: A window reset since its reading

- **WHEN** work-1's reading, taken three hours ago, gives its `five_hour` window 42% used, resetting in an hour, and its `seven_day` window 91% used, resetting an hour ago
- **THEN** work-1 is not past its threshold and takes the start, status gives `seven_day reset at <its reset>, no reading since` and `five_hour 42% (resets <its reset>)`, and its JSON form gives the `seven_day` window with `used` 0, its `resets_at` and `reset` true, and the `five_hour` window with `used` 42 and no `reset` (184, 185)
