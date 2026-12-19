## ADDED Requirements

### Requirement: Status gives the reading's window that holds an account spent

Where an account is spent until its reading's reset because its words
named none, status SHALL give `spent_window`, with that window and the
words, and no `spent_unread`, and the person's form SHALL say so under
the account's line (56, 146, 184).

#### Scenario: An account held to its reading's reset

- **WHEN** status is asked while work-4 is spent until Monday because no reset was read in "You've hit your weekly limit" and its host's reading gives its `7-day` window 100% used resetting Monday
- **THEN** work-4 gives its spent time, Monday, and `spent_window` with `7-day` and those words, and no `spent_unread`, and the person's form gives `spent until its reading's reset in 7-day: no reset read in "You've hit your weekly limit"` under its line (56, 146, 184)

## MODIFIED Requirements

### Requirement: Status gives the host's pools

Status SHALL give, for the host, each pool with its strategy and
threshold, and each account with its agents running, its bound, the time
it stops being spent, the words in which no reset was read for the hour
146 gives, its reading, its age and whether it is the host's, or why it
has none, why the host's reading was not read, and the window that holds
it past its threshold and until when; and no value of its environment
and no path but its configuration home (56, 144 to 146, 184, 185;
core.14).

#### Scenario: A pool with a spent account

- **WHEN** status is asked while work-1 runs two agents under a bound of four and work-2 is spent until 15:00
- **THEN** the pool `work` gives fill-first, work-1 with two running and a bound of four, and work-2 spent until 15:00 (56, 146)

#### Scenario: An account spent for an hour

- **WHEN** status is asked while work-3 is spent for an hour because no reset was read in "You've hit your limit" and its reading gives no window at its limit
- **THEN** work-3 gives its spent time and `spent_unread` with those words, and the person's form gives them under its line (56, 146)

#### Scenario: A pool with readings

- **WHEN** status is asked of a most-left pool stating no threshold, whose work-1 reads `five_hour` 42% used resetting at 17:00, taken two minutes ago from a fix's code agent in the session `s-1`, whose work-2's reading is twenty minutes old, and for whose work-3 no session has reported
- **THEN** the pool gives most-left and a threshold of 100, work-1 its window with 42, 17:00 and fresh, `read_at` when flume took it and `age` 120, the code agent's identity as `agent` and `s-1` as `session`, the JSON form keeping every field it gave before, work-2 its reading stale and `age` 1200, and work-3 no reading with `no session flume started has reported its windows`, in the JSON form and the person's, and neither gives a path (56, 184, 185)

#### Scenario: An account past its threshold

- **WHEN** status is asked while work-1's reading, taken now, gives `seven_day` 95% used, resetting Monday at 08:00, its pool stating a threshold of 90
- **THEN** work-1 gives `past` with `seven_day` and Monday at 08:00, and its window `past` (56, 185)

#### Scenario: The host's reading in the person's form

- **WHEN** the person's form is given of a pool whose work-6 reads `7-day` 100% from the host's reading, taken five minutes ago, and whose work-7's host's reading was not read because its file is missing
- **THEN** work-6's line gives `7-day 100% (resets <its reset>) · taken at <when> from the host's reading, 5m ago` and `past its threshold in 7-day until <its reset>`, and work-7's gives `the host's reading not read: the file is missing` (56, 184)
