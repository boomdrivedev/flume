## ADDED Requirements

### Requirement: An older reading holds until a newer reading of its window

Of an account's two readings, its sessions' and the host's, the older
SHALL hold it past its threshold, as 185 holds it, until the newer gives
a window resetting within an hour of that hold's end, under the
threshold. No start SHALL take an account so held, by affinity or by
strategy (`a-held-seat-takes-no-start-before-the-reset-its-reading-names`;
147, 184, 185).

#### Scenario: A full week the host reads

- **WHEN** a fill-first pool stating no threshold holds work-1 and then work-2, work-1's `usage` names the host's reading, which, read five minutes ago, gives its `7-day` window 100% used resetting days away, a session's report on work-1 taken a minute ago gives only `five_hour` 10% used, and a place of an intent whose affinity is work-1 and a place of a new intent each start a stage
- **THEN** both stages start on work-2, the intent moving because work-1 is past its threshold in `7-day` until that reset, and status gives work-1's reading as the session's and work-1 past its threshold in `7-day` until that reset (147, 185)

#### Scenario: A newer reading of that window

- **WHEN** as above, then a session's report on work-1 taken now gives its `seven_day` window 30% used, resetting within the hour of the host's `7-day` reset
- **THEN** the next stage of a new intent starts on work-1 (184, 185)

### Requirement: A spent mark takes its reading's reset where its words name none

Where an agent's record names a usage limit and no reset its profile
reads, flume SHALL mark the account spent until the latest reset to come
of a window that its reading, the host's or its sessions', gives at its
limit, 100% used, naming that window, and not for an hour. A reading
SHALL end that pause as it ends one whose reset the record named (146,
184; `a-held-seat-takes-no-start-before-the-reset-its-reading-names`).

#### Scenario: No reset in the words, and the host's reading

- **WHEN** work-1's `usage` names the host's reading, which gives its `7-day` window 100% used resetting Monday and its `5-hour` window 40%, and its agent's record names a usage limit and no reset its profile reads
- **THEN** work-1 is spent until Monday, its document naming `7-day` and marking no hour, status gives work-1 spent until Monday by its reading's `7-day` with the agent's words, and a fix starts on work-1 only once Monday passes (146, 184)

### Requirement: A spent agent's record reads it waiting

Where the terminal reads no state for an agent whose own record shows
its latest turn stopped at its usage limit, that record SHALL read it
waiting. It is then quiet once flume reads it asking no one, running no
work of its own and keeping its start's record, and the next settle
moves its stage with no caller's act. A terminal that reads it working
or asking SHALL hold it (146;
`flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: A weekly limit at the first turn, and no state read

- **WHEN** a fix's code agent under work-1 stops at its weekly limit in its first turn, its record naming the limit, the terminal reads no state for it, and work-2 is usable
- **THEN** the next settle, with no caller's act, ends the agent and starts code on work-2 with flume's words and the prompt its start was given, and status says code moved from work-1 to work-2 because work-1 was spent (146, S55)

#### Scenario: Every account full

- **WHEN** as above, but work-2 is spent until 15:00 and work-1's reading gives its `seven_day` window 100% used resetting Monday
- **THEN** the next settle ends the agent, and code waits for room on the host and not on its caller, its want naming the pool and 15:00, the soonest time an account is back (145, 146)

#### Scenario: Working, though its record names a limit

- **WHEN** a code agent's record names a usage limit, and the terminal reads it working
- **THEN** the account is recorded spent, and the agent is neither ended nor moved while it works (31, 146)

## MODIFIED Requirements

### Requirement: A spent account is paused for every flume process

Where an agent's own record says its account reached a usage limit,
flume SHALL record the account spent in the host's own documents until
the reset the record names, else its reading's, else for an hour,
marking that hour so status gives the words, and no start of any flume
process on the host SHALL take it before then, but where a reading ends
the pause; flume SHALL ask no agent program or its maker whether a
limit has reset (146, 151, 153).

#### Scenario: A reset at 15:00

- **WHEN** an agent's turn fails with its account's usage limit, the record naming a reset at 15:00, and another flume process starts a stage of another place on the same pool before then
- **THEN** that start passes the account over, a start after 15:00 may take it again, and status gives no words for the pause (146, S55)

#### Scenario: No reset named

- **WHEN** the record names a usage limit and no reset its profile reads, and the account's reading gives no window at its limit
- **THEN** the account is spent for an hour from the reading, its document marks the hour, and status gives the agent's words with the account while the hour stands (56, 146)

#### Scenario: A reset days away

- **WHEN** work-1, a pool's one account, is marked spent now until Monday, the reset its record names, and a fix starts on the pool
- **THEN** the fix waits with Monday its pool's soonest time an hour on and a day on, and starts on work-1 once Monday passes (145, 146)

#### Scenario: An hour at a time with no reset read

- **WHEN** work-1, a pool's one account, is spent for the hour because its agent's record named no reset and its reading gives no window at its limit, and the stage waits
- **THEN** the stage starts on work-1 once the hour passes, and that agent's record of the limit with no reset spends it for the next hour, the stage waiting again (145, 146)
