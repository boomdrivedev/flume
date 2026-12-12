## MODIFIED Requirements

### Requirement: A stage's pool

Accounts SHALL exist only in pools. A stage's pool SHALL be its
stream's, else the host's own; a stage with neither SHALL run under no
account, with no account's variable beyond the login environment. A pool SHALL name its accounts
in order, a strategy, `fill-first`, `least-busy` or `most-left`, and a
threshold, 100 where it states none, and an account a name, a program,
an `env`, an optional bound and an optional reading (29, 144, 184, 185,
C.7; `an-agents-settings-give-it-its-places-drive`).

#### Scenario: The stream's pool before the host's

- **WHEN** `[streams.work] pool = "work"` and `[host] pool = "personal"`, and fix@1 places run in `work` and in `default`
- **THEN** the place in `work` takes accounts of `work` and the place in `default` accounts of `personal` (144)

#### Scenario: No pool anywhere

- **WHEN** the host names no pool
- **THEN** every agent starts under no account, its environment the login environment with no account's variable, and no account's variable named in its settings (29, 144)

#### Scenario: No pool, and a drive variable

- **WHEN** the host names no pool and gives `[agents] drive_variables = ["TOOL_DRIVE"]`
- **THEN** every agent starts under no account, its environment the login environment with `TOOL_DRIVE` its place's drive and no account's variable

### Requirement: A spent account is paused for every flume process

Where an agent's own record says its account reached a usage limit,
flume SHALL record the account spent in the host's own documents until
the reset the record names, or for an hour where it names none its
profile reads, marking that hour so status gives the words, and no
start of any flume process on the host SHALL take it before then but
the one start an hour on; flume SHALL ask no agent program or its maker
whether a limit has reset (146, 151, 153).

#### Scenario: A reset at 15:00

- **WHEN** an agent's turn fails with its account's usage limit, the record naming a reset at 15:00, and another flume process starts a stage of another place on the same pool before then
- **THEN** that start passes the account over, a start after 15:00 may take it again, and status gives no words for the pause (146, S55)

#### Scenario: No reset named

- **WHEN** the record names a usage limit and no reset its profile reads
- **THEN** the account is spent for an hour from the reading, its document marks the hour, and status gives the agent's words with the account while the hour stands (56, 146)

### Requirement: An account past its threshold takes no new start

An account whose reading gives a window used to its pool's threshold
or past it SHALL take no new start under any strategy until that window
resets or the reading is one hour old, whichever comes first, or, where
the window names no reset, while the reading is fresh. Its running
agents SHALL go on, neither ended nor moved for it, and an intent's
affinity SHALL move off it, saying which window and until when (31,
147, 185).

#### Scenario: Past ninety percent

- **WHEN** a fill-first pool's work-1 runs two of flume's agents and its reading gives its `5-hour` window 92% used, resetting at 17:00, its pool stating a threshold of 90, and an intent whose affinity is work-1 starts its next stage
- **THEN** the two agents work on and neither is ended or moved, the stage starts on work-2, and status says the intent moved because work-1 was past its threshold in `5-hour` until 17:00; after 17:00, no newer reading written, a place of another intent starts on work-1, and the intent that moved stays on work-2 (S87)

#### Scenario: An old reading holds

- **WHEN** work-1's reading, taken at 13:00, gives its `7-day` window 95% used, resetting Monday at 08:00, its pool stating a threshold of 90
- **THEN** work-1 takes no start before 14:00, and takes one at 14:00 (185)

#### Scenario: A window with no reset

- **WHEN** work-1's reading gives a window 95% used and no `resets_at`, its pool stating a threshold of 90
- **THEN** work-1 takes no start while the reading is fresh, and takes one again once it is fifteen minutes old with none newer (185)

#### Scenario: Under least-busy

- **WHEN** a least-busy pool's work-1 runs no agent and is past its threshold, and work-2 runs two
- **THEN** the start goes to work-2 (145, 185)

#### Scenario: A threshold the pool states

- **WHEN** a pool states `threshold = 100`, and work-1's reading gives a window 99% used; then 100%
- **THEN** work-1 takes the first start and not the second (185)

#### Scenario: A pool that states no threshold

- **WHEN** a pool states no threshold, and work-1's reading gives a window 99% used; then 100%
- **THEN** work-1 takes the first start and not the second, and status gives the pool's threshold as 100 (185)

### Requirement: The soonest time counts a threshold's end

Where no account of a stage's pool is usable, status SHALL give as the
pool's soonest time the earliest at which an account of the stage's
program takes a start: where it is neither spent nor past its
threshold, or where the one start of each is due and none is out
(145, 185).

#### Scenario: Every account past its threshold or spent

- **WHEN** a most-left pool stating a threshold of 90 holds work-1, past its threshold in `7-day` until Monday at 08:00 by a reading taken at 13:00, and work-2, spent at 13:00 until 13:45 though its reading gives it 50% used
- **THEN** the stage waits for room on the host and not on its caller, status gives 13:45 as the pool's soonest time, a reading of 10% for work-2 at 13:30 leaves its pause, and the first settle after 13:45 starts the stage on work-2 (S88)

### Requirement: A reading leaves a spent pause as it stands

A spent account SHALL stay paused until its reset, or until it has been
spent for an hour, whatever its reading says, and flume SHALL record no
account spent from a reading (146, 185).

#### Scenario: A reading under the threshold while spent

- **WHEN** work-2 is spent at 13:00 until 15:00, and its reading written at 13:30 gives it 10% used
- **THEN** work-2 takes no start before 14:00, and takes one at 14:00 (146, S88)

#### Scenario: A reading at its limit

- **WHEN** work-1's reading gives a window 100% used, and no agent's own record said its account reached a usage limit
- **THEN** no spent time is written for work-1, and work-1 takes no start by its threshold (146, 153, 185)

### Requirement: An account's reading is what its program reported

An account's reading SHALL be the windows its agent program last
reported for it in a session flume started, kept in the account's own
document and asked of no program, maker or host's file. It SHALL be
fresh for fifteen minutes from when flume took it, a window past its
reset reading as nothing used; an account with none SHALL be refused
nothing, status saying why (146, 153, 171, 184, 211; core.32).

#### Scenario: A fresh reading

- **WHEN** work-1's reading, taken two minutes ago, gives its `five_hour` window 40% used and its `seven_day` window 80%
- **THEN** status gives both windows with their resets and the reading fresh, and work-1 has 20 left (184)

#### Scenario: A stale reading

- **WHEN** work-1's reading was taken twenty minutes ago and no session has reported for it since
- **THEN** status gives it stale, and a most-left pool ranks work-1 with the accounts that have no reading (184)

#### Scenario: A window past its reset

- **WHEN** work-1's reading gives its `five_hour` window 95% used, resetting an hour ago
- **THEN** the window reads as nothing used, and work-1 is not past its threshold (184, 185)

#### Scenario: An account no session reported for

- **WHEN** work-3's document holds no reading, and its program's profile reports windows
- **THEN** work-3 has no reading, status gives `no session flume started has reported its windows`, and a start on its pool is not refused (184)

#### Scenario: A program whose profile gives no windows

- **WHEN** a pool's other-1 runs a program whose profile reports no windows
- **THEN** other-1 has no reading, status gives `its program's profile gives no windows`, and a start of that program on the pool is taken (171, 174, 184)

#### Scenario: An account flume runs no agent on

- **WHEN** work-2's reading was taken three hours ago, no agent of flume's has run on it since, and its `seven_day` window is 95% used, resetting Monday at 08:00, its pool stating a threshold of 90
- **THEN** status gives the reading stale and three hours old, work-2 takes one start now, and a second start waits on that start's agent (184, 185)

#### Scenario: Nothing asked of the program

- **WHEN** flume chooses an account of a most-left pool whose accounts hold readings, and status is asked
- **THEN** each reading is as the account's document holds it, and the fake agent's log shows no `windows` read by the choice or by status (184; core.32)

### Requirement: An account's spent time and its reading each keep the other

Taking an account's reading SHALL keep its spent time, and recording it
spent SHALL keep its reading; a reading SHALL never set, shorten or
lengthen a spent time (146, 153, 185).

#### Scenario: A spent time and a reading

- **WHEN** work-1 is recorded spent at 13:00 until 13:30, then a reading of 10% used is taken for it, then a later usage limit names 13:50
- **THEN** work-1's document holds the reading and a spent time of 13:50, and work-1 takes no start before 13:50 (146, 185)

## ADDED Requirements

### Requirement: An hour-old reading past its threshold takes one start

Once the reading that holds an account past its threshold is one hour
old, before the window resets, one start MAY take the account, and no
other while that start's agent runs and has not reported. Its report
SHALL renew the reading, and a reading still past the threshold SHALL
hold the account again for an hour (145, 185;
`an-account-past-its-threshold-takes-no-new-start`).

#### Scenario: One start, then its report

- **WHEN** a pool stating a threshold of 90 holds work-1 alone, its reading taken at 13:00 giving `seven_day` 91% used, resetting Monday; fix one starts on the pool, then fix two; one's agent reports `seven_day` 91% at 14:00; fix three starts after two; two's agent reports 0%; then fix four starts
- **THEN** one waits until 14:00 and starts on work-1 then; two waits on one's report, its pool's soonest time Monday, then until 15:00, and starts on work-1 then; three waits on two's report and starts on work-1 once two reports 0%, and four starts on work-1 beside it (145, 185)

### Requirement: A spent account takes one start an hour on

Once an account has been spent for an hour, before its reset, one start
MAY take it, and no other while that start's agent runs. That agent's
record saying the account is still spent SHALL mark it spent again from
then (145, 146;
`a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another`).

#### Scenario: Tried again after an hour

- **WHEN** work-1, a pool's one account, is marked spent at 13:00 until Monday at 08:00, and fix one and then fix two start on the pool; then one's agent's record says work-1 reached its limit at 14:01, naming Monday at 08:00
- **THEN** one waits until 14:00 and starts on work-1 then, two waits on that start with Monday at 08:00 its pool's soonest time, work-1 is marked spent again at 14:01, and two waits until 15:01 and starts on work-1 then (145, 146)


### Requirement: Status gives a reading's age and a hold's one start

Status SHALL give each account's reading with its age at the host's
clock, and, for an account past its threshold or spent, the window that
holds it and until when, when its one start is due where that comes
before, and when that start went while its agent runs and has renewed
nothing, in the JSON form, as `reading.age`, `past.due`, `spent_due`
and `tried_at`, and in the person's form (184, 185, 146;
`an-account-past-its-threshold-takes-no-new-start`).

#### Scenario: A held seat and a spent one

- **WHEN** a pool stating a threshold of 90 holds work-1, its reading taken twenty minutes ago giving `seven_day` 91% used, resetting Monday, and work-2, marked spent now until Monday
- **THEN** status gives work-1's reading 1200 seconds old, `20m ago` in the person's form, `past` with `seven_day`, Monday and its one start due when the reading is an hour old, and work-2 spent until Monday with its one start due an hour from now

#### Scenario: The one start out

- **WHEN** the same, once work-1's reading is an hour old, and a fix starts on work-1
- **THEN** status gives work-1's reading 3600 seconds old, `tried_at` the time that start went, and the person's form `one start out since <that time>: it takes no other until that agent reports or ends`
