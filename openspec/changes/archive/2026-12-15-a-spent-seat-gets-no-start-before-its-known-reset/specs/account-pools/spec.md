## MODIFIED Requirements

### Requirement: A spent account is paused for every flume process

Where an agent's own record says its account reached a usage limit,
flume SHALL record the account spent in the host's own documents until
the reset the record names, or for an hour where it names none its
profile reads, marking that hour so status gives the words, and no
start of any flume process on the host SHALL take it before then, but
where a reading ends the pause; flume SHALL ask no agent program or its
maker whether a limit has reset (146, 151, 153).

#### Scenario: A reset at 15:00

- **WHEN** an agent's turn fails with its account's usage limit, the record naming a reset at 15:00, and another flume process starts a stage of another place on the same pool before then
- **THEN** that start passes the account over, a start after 15:00 may take it again, and status gives no words for the pause (146, S55)

#### Scenario: No reset named

- **WHEN** the record names a usage limit and no reset its profile reads
- **THEN** the account is spent for an hour from the reading, its document marks the hour, and status gives the agent's words with the account while the hour stands (56, 146)

#### Scenario: A reset days away

- **WHEN** work-1, a pool's one account, is marked spent now until Monday, the reset its record names, and a fix starts on the pool
- **THEN** the fix waits with Monday its pool's soonest time an hour on and a day on, and starts on work-1 once Monday passes (145, 146)

#### Scenario: An hour at a time with no reset read

- **WHEN** work-1, a pool's one account, is spent for the hour because its agent's record named no reset, and the stage waits
- **THEN** the stage starts on work-1 once the hour passes, and that agent's record of the limit with no reset spends it for the next hour, the stage waiting again (145, 146)

### Requirement: An account past its threshold takes no new start

An account whose reading gives a window used to its pool's threshold
or past it SHALL take no new start under any strategy until that window
resets, however old the reading, or, where the window names no reset,
while the reading is fresh. flume SHALL start no agent on it to read it
again. Its running agents SHALL go on, neither ended nor moved for it,
and an intent's affinity SHALL move off it, saying which window and
until when (31, 147, 185).

#### Scenario: Past ninety percent

- **WHEN** a fill-first pool's work-1 runs two of flume's agents and its reading gives its `5-hour` window 92% used, resetting at 17:00, its pool stating a threshold of 90, and an intent whose affinity is work-1 starts its next stage
- **THEN** the two agents work on and neither is ended or moved, the stage starts on work-2, and status says the intent moved because work-1 was past its threshold in `5-hour` until 17:00; after 17:00, no newer reading written, a place of another intent starts on work-1, and the intent that moved stays on work-2 (S87)

#### Scenario: An old reading holds

- **WHEN** work-1's reading, taken at 13:00, gives its `7-day` window 95% used, resetting Monday at 08:00, its pool stating a threshold of 90
- **THEN** work-1 takes no start at 14:00, the waiting stage naming Monday at 08:00 its pool's soonest time, and takes it once Monday at 08:00 passes (185)

#### Scenario: A reset days away, an hour on and a day on

- **WHEN** work-1, a pool's one account, reads `seven_day` 91% used, resetting days away, its pool stating a threshold of 90, and a fix starts on the pool
- **THEN** the fix waits with the reset its pool's soonest time an hour on and a day on, and starts on work-1 once the reset passes (145, 185)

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
threshold (145, 185).

#### Scenario: Every account past its threshold or spent

- **WHEN** a most-left pool stating a threshold of 90 holds work-1, past its threshold in `7-day` until Monday at 08:00 by a reading taken at 13:00, and work-2, spent at 13:00 until 13:45 though its reading gives it 50% used
- **THEN** the stage waits for room on the host and not on its caller, status gives 13:45 as the pool's soonest time, a reading of 10% for work-2 at 13:30, its `5-hour` window resetting at 17:00, leaves its pause, and the first settle after 13:45 starts the stage on work-2 (S88)

### Requirement: An account's spent time and its reading each keep the other

Taking an account's reading SHALL keep its spent time, and recording it
spent SHALL keep its reading; a reading SHALL never set or lengthen a
spent time, and SHALL end a pause only as a newer reading of the
pause's window does (146, 153, 185).

#### Scenario: A spent time and a reading

- **WHEN** work-1 is recorded spent at 13:00 until 13:30, then a reading of 10% used, its `five_hour` window resetting at 13:50, is taken for it at 13:00, then a later usage limit names 13:50
- **THEN** work-1's document holds the reading and a spent time of 13:50, and work-1 takes no start before 13:50 (146, 185)

## REMOVED Requirements

### Requirement: A reading leaves a spent pause as it stands

**Reason**: a newer reading of the pause's window ends the pause, as the added requirement "A newer reading of the pause's window ends a spent pause" says (`a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another@96fb0fe5e254`).

### Requirement: An account's reading is what its program reported

**Reason**: an account's reading is its sessions' report or the host's newer one, as the added requirement "An account's reading is its sessions' report or the host's newer one" says (`an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started@35b34fd537e0`).

### Requirement: An hour-old reading past its threshold takes one start

**Reason**: an account past its threshold takes no start before its window's reset (`an-account-past-its-threshold-takes-no-new-start@2b365a0d0b06`).

### Requirement: A spent account takes one start an hour on

**Reason**: a spent account takes no start before the reset its record names (`a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another@96fb0fe5e254`).

### Requirement: Status gives a reading's age and a hold's one start

**Reason**: no hold has a one start; the added requirement "Status gives a reading's age and a hold's end" gives what status says of a hold.

## ADDED Requirements

### Requirement: A newer reading of the pause's window ends a spent pause

A reading taken after flume marked an account spent, its reset read,
SHALL end the pause where it gives a window resetting within an hour of
the pause's end, and each such window reads under 100% used. A reading
that gives none, or was taken no later than the mark, SHALL leave the
pause. The record of an agent that started after the mark and reached
the limit again SHALL mark it spent again from then, a pause no reading
ends before its time (146, 184, 185).

#### Scenario: A reading under the threshold while spent

- **WHEN** work-2 is spent at 13:00 until 15:00, and its reading written at 13:30 gives its `5-hour` window, resetting at 17:00, 10% used
- **THEN** work-2 takes no start before 15:00, and takes one once 15:00 passes (146, S88)

#### Scenario: A reading at its limit

- **WHEN** work-1's reading gives a window 100% used, and no agent's own record said its account reached a usage limit
- **THEN** no spent time is written for work-1, and work-1 takes no start by its threshold (146, 153, 185)

#### Scenario: A reset by hand the host reads

- **WHEN** work-1, a pool's one account whose `usage` names the host's reading, is spent until Monday, the host's reading five minutes on gives its `7-day` window 100% used resetting Monday, a fix waits, and the host's reading five minutes later gives that window 0%
- **THEN** the fix waits with Monday its pool's soonest time, then starts on work-1 at the next settle, and status gives work-1 no spent time; its agent's record of the limit, naming Monday, marks work-1 spent again with `again`, and a second fix waits with Monday its soonest time though the host's reading gives 0% (146, 184)

#### Scenario: A reading of another window, or no later than the mark

- **WHEN** work-1 is spent until Monday, the host's reading taken at the mark gives its `7-day` window 0% resetting Monday, and one taken later gives only a `5-hour` window 0% resetting in four hours
- **THEN** a fix waits with Monday its pool's soonest time after each (146, 184)

### Requirement: An account's reading is its sessions' report or the host's newer one

An account's reading SHALL be the windows its program last reported in
a session flume started, kept in its document, or the host's reading in
the file its `usage` names, read at each choice and status and never
written, where that was read later. Neither SHALL be asked of a program
or its maker. A reading SHALL be fresh fifteen minutes, a window past
its reset reading as nothing used; an account with none SHALL be refused
nothing, status saying why (146, 153, 184, 211).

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

- **WHEN** work-3's document holds no reading, its program's profile reports windows, and its configuration names no `usage`
- **THEN** work-3 has no reading, status gives `no session flume started has reported its windows`, and a start on its pool is not refused (184)

#### Scenario: A program whose profile gives no windows

- **WHEN** a pool's other-1 runs a program whose profile reports no windows
- **THEN** other-1 has no reading, status gives `its program's profile gives no windows`, and a start of that program on the pool is taken (171, 174, 184)

#### Scenario: An account flume runs no agent on

- **WHEN** work-2's reading was taken three hours ago, no agent of flume's has run on it since, and its `seven_day` window is 95% used, resetting Monday at 08:00, its pool stating a threshold of 90
- **THEN** status gives the reading stale and three hours old, and a fix waits with Monday at 08:00 its pool's soonest time (184, 185)

#### Scenario: Nothing asked of the program

- **WHEN** flume chooses an account of a most-left pool whose accounts hold readings, and status is asked
- **THEN** each reading is as the account's document holds it, and the fake agent's log shows no `windows` read by the choice or by status (184; core.32)

#### Scenario: The host's reading newer than a session's

- **WHEN** work-1's `usage` names the host's reading, its session's reading, taken twenty minutes ago, gives `seven_day` 91% used under a threshold of 90, and the host's reading, read thirty minutes ago, gives `7-day` 30%; then the host's reading is read now with 30%
- **THEN** a first fix starts on work-2 and a second on work-1, status gives work-1's reading from the host, `host` and no `agent`, read now, its `7-day` window 30%, work-1's document keeps its session's reading, and the fake host's log shows each read of the file by its path (184)

#### Scenario: A host's reading not read

- **WHEN** work-1's `usage` names a missing file, and work-2's names `$USAGE_HOME`, which the login environment lacks
- **THEN** a fix starts on work-1, status gives each no reading, `usage_unread` `the file is missing` for work-1 and `its usage names $USAGE_HOME, which the host user's login environment lacks` for work-2, and no path (184)

### Requirement: Status gives a reading's age and a hold's end

Status SHALL give each account's reading with its age at the host's
clock, and, for an account past its threshold or spent, the window that
holds it and until when, in the JSON form as `reading.age`, `past` and
`spent_until`, and in the person's form, the same an hour on, with no
time a start is due before then (146, 184, 185).

#### Scenario: A held seat and a spent one

- **WHEN** a pool stating a threshold of 90 holds work-1, its reading taken twenty minutes ago giving `seven_day` 91% used, resetting Monday, and work-2, marked spent now until Monday
- **THEN** status gives work-1's reading 1200 seconds old, `20m ago` in the person's form, and `past` with `seven_day` and Monday, and work-2 spent until Monday, with no `spent_due` or `tried_at`; an hour on, the same, the reading 4800 seconds old

#### Scenario: A spent seat the host reads

- **WHEN** work-1, whose `usage` names the host's reading, is spent until Monday, and the host's reading gives its `7-day` window 100% resetting Monday
- **THEN** the person's form gives work-1 spent until Monday, its reading `from the host's reading`, and past its threshold in `7-day` until Monday
