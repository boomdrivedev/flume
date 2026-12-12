## MODIFIED Requirements

### Requirement: Status gives the host's pools

Status SHALL give, for the host, each pool with its strategy and its
threshold, 100 where it states none, and each account with its agents
running, its bound, the time it stops being spent and when its one
start is due where that comes before, the words in which no reset was
read while it is spent for the hour 146 gives, its reading with its age
and whether it is fresh, or why it has none, and, while it is past its
threshold, the window that holds it, until when and when its one start
is due, and when that one start went while its agent runs and has
renewed nothing; and no value of an account's environment and no path
but its configuration home (56, 144 to 146, 184, 185, C.4; core.14;
`an-account-past-its-threshold-takes-no-new-start`).

#### Scenario: A pool with a spent account

- **WHEN** status is asked while work-1 runs two agents under a bound of four and work-2 is spent until 15:00
- **THEN** the pool `work` gives fill-first, work-1 with two running and a bound of four, and work-2 spent until 15:00 (56, 146)

#### Scenario: An account spent for an hour

- **WHEN** status is asked while work-3 is spent for an hour because no reset was read in "You've hit your weekly limit · resets Nov 8, 12am (UTC)"
- **THEN** work-3 gives its spent time and `spent_unread` with those words, and the person's form gives them under its line (56, 146)

#### Scenario: A pool with readings

- **WHEN** status is asked of a most-left pool stating no threshold, whose work-1 reads `five_hour` 42% used resetting at 17:00, taken two minutes ago from a fix's code agent in the session `s-1`, whose work-2's reading is twenty minutes old, and for whose work-3 no session has reported
- **THEN** the pool gives most-left and a threshold of 100, work-1 its window with 42, 17:00 and fresh, `read_at` when flume took it and `age` 120, the code agent's identity as `agent` and `s-1` as `session`, the JSON form keeping every field it gave before, work-2 its reading stale and `age` 1200, and work-3 no reading with `no session flume started has reported its windows`, in the JSON form and the person's, and neither gives a path (56, 184, 185)

#### Scenario: An account past its threshold

- **WHEN** status is asked while work-1's reading, taken now, gives `seven_day` 95% used, resetting Monday at 08:00, its pool stating a threshold of 90
- **THEN** work-1 gives `past` with `seven_day`, Monday at 08:00 and its one start due an hour from now, and its window `past` (56, 185)
