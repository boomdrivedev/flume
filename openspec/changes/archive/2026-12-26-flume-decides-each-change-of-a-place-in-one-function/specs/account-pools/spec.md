# Spec Delta

## MODIFIED Requirements

### Requirement: A spent account is paused for every flume process

Where an agent's own record says its account reached a usage limit, flume SHALL record the account spent in the store of the host until the reset the record names, else its reading's, else for an hour, marking that hour so status gives the words, and no start of any flume process on the host SHALL take it before then, but where a reading ends the pause; flume SHALL ask no agent program or its maker whether a limit has reset (146, 151, 153).

#### Scenario: A reset at 15:00

- **WHEN** an agent's turn fails with its account's usage limit, the record naming a reset at 15:00, and another flume process starts a stage of another place on the same pool before then
- **THEN** that start passes the account over, a start after 15:00 may take it again, and status gives no words for the pause (146, S55)

#### Scenario: No reset named

- **WHEN** the record names a usage limit and no reset its profile reads, and the account's reading gives no window at its limit
- **THEN** the account is spent for an hour from the reading, its record marks the hour, and status gives the agent's words with the account while the hour stands (56, 146)

#### Scenario: A reset days away

- **WHEN** work-1, a pool's one account, is marked spent now until Monday, the reset its record names, and a fix starts on the pool
- **THEN** the fix waits with Monday its pool's soonest time an hour on and a day on, and starts on work-1 once Monday passes (145, 146)

#### Scenario: An hour at a time with no reset read

- **WHEN** work-1, a pool's one account, is spent for the hour because its agent's record named no reset and its reading gives no window at its limit, and the stage waits
- **THEN** the stage starts on work-1 once the hour passes, and that agent's record of the limit with no reset spends it for the next hour, the stage waiting again (145, 146)

### Requirement: A live start's report is taken as its account's reading

The core SHALL take the windows a live current start's program reported, asked with that start's secret, as the reading of the account the start runs under, with when they were taken, the start's identity and its session, by compare-and-set on the account's record. A report taken no later than the reading kept SHALL change nothing, and a start under no account or a secret not the start's SHALL take nothing (153, 184, 211; core.17).

#### Scenario: A report taken

- **WHEN** a fix's code agent runs under work-1, its program reports `five_hour` 42% used resetting at 17:00 and `seven_day` 18% used, taken at 14:02, and its reading is taken with its start's secret
- **THEN** work-1's record holds that reading, taken at 14:02 from the code agent's identity and its session, and status gives it fresh (184, 211)

#### Scenario: An earlier report

- **WHEN** work-1's record holds a reading taken at 14:05, and a report taken at 14:02 is then taken
- **THEN** the record holds the 14:05 reading, at the version it had (184; core.17)

#### Scenario: No account or another secret

- **WHEN** a start under no account reports windows and its reading is taken, and the reading of a start under work-1 is asked with a secret not its own
- **THEN** no account's record is written, and the second ask is refused naming the start (153, 184)

### Requirement: An account's spent time and its reading each keep the other

Taking an account's reading SHALL keep its spent time, and recording it spent SHALL keep its reading; a reading SHALL never set or lengthen a spent time, and SHALL end a pause only as a newer reading of the pause's window does (146, 153, 185).

#### Scenario: A spent time and a reading

- **WHEN** work-1 is recorded spent at 13:00 until 13:30, then a reading of 10% used, its `five_hour` window resetting at 13:50, is taken for it at 13:00, then a later usage limit names 13:50
- **THEN** work-1's record holds the reading and a spent time of 13:50, and work-1 takes no start before 13:50 (146, 185)

### Requirement: An account's reading is its sessions' report or the host's newer one

An account's reading SHALL be the windows its program last reported in a session flume started, kept in its record, or the host's reading in the file its `usage` names, read at each choice and status and never written, where that was read later. Neither SHALL be asked of a program or its maker. A reading SHALL be fresh fifteen minutes, a window past its reset reading as nothing used; an account with none SHALL be refused nothing, status saying why (146, 153, 184, 211).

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

- **WHEN** work-3's record holds no reading, its program's profile reports windows, and its configuration names no `usage`
- **THEN** work-3 has no reading, status gives `no session flume started has reported its windows`, and a start on its pool is not refused (184)

#### Scenario: A program whose profile gives no windows

- **WHEN** a pool's other-1 runs a program whose profile reports no windows
- **THEN** other-1 has no reading, status gives `its program's profile gives no windows`, and a start of that program on the pool is taken (171, 174, 184)

#### Scenario: An account flume runs no agent on

- **WHEN** work-2's reading was taken three hours ago, no agent of flume's has run on it since, and its `seven_day` window is 95% used, resetting Monday at 08:00, its pool stating a threshold of 90
- **THEN** status gives the reading stale and three hours old, and a fix waits with Monday at 08:00 its pool's soonest time (184, 185)

#### Scenario: Nothing asked of the program

- **WHEN** flume chooses an account of a most-left pool whose accounts hold readings, and status is asked
- **THEN** each reading is as the account's record holds it, and the fake agent's log shows no `windows` read by the choice or by status (184; core.32)

#### Scenario: The host's reading newer than a session's

- **WHEN** work-1's `usage` names the host's reading, its session's reading, taken twenty minutes ago, gives `seven_day` 91% used under a threshold of 90, and the host's reading, read thirty minutes ago, gives `7-day` 30%; then the host's reading is read now with 30%
- **THEN** a first fix starts on work-2 and a second on work-1, status gives work-1's reading from the host, `host` and no `agent`, read now, its `7-day` window 30%, work-1's record keeps its session's reading, and the fake host's log shows each read of the file by its path (184)

#### Scenario: A host's reading not read

- **WHEN** work-1's `usage` names a missing file, and work-2's names `$USAGE_HOME`, which the login environment lacks
- **THEN** a fix starts on work-1, status gives each no reading, `usage_unread` `the file is missing` for work-1 and `its usage names $USAGE_HOME, which the host user's login environment lacks` for work-2, and no path (184)

### Requirement: A spent mark takes its reading's reset where its words name none

Where an agent's record names a usage limit and no reset its profile reads, flume SHALL mark the account spent until the latest reset to come of a window that its reading, the host's or its sessions', gives at its limit, 100% used, naming that window, and not for an hour. A reading SHALL end that pause as it ends one whose reset the record named (146, 184; `a-held-seat-takes-no-start-before-the-reset-its-reading-names`).

#### Scenario: No reset in the words, and the host's reading

- **WHEN** work-1's `usage` names the host's reading, which gives its `7-day` window 100% used resetting Monday and its `5-hour` window 40%, and its agent's record names a usage limit and no reset its profile reads
- **THEN** work-1 is spent until Monday, its record naming `7-day` and marking no hour, status gives work-1 spent until Monday by its reading's `7-day` with the agent's words, and a fix starts on work-1 only once Monday passes (146, 184)

### Requirement: A stage's prompt is previewed on the account the strategy would choose

`flume prompt` of a stage whose layers name no program and whose agent has a pool SHALL fill the prompt with the profile of the program of the account a start would choose now, else of the first account in the pool's order that can run the stage. It SHALL write nothing (`a-prompt-is-filled-whole-and-never-sent-with-a-blank`, `status-reads-each-fact-where-it-lives-and-changes-nothing`).

#### Scenario: The preview of a stage on the strategy's pick

- **WHEN** a stage names no program, its fill-first pool holds other-1 of `other` and then agent-1 of `agent`, both usable, `other`'s fake profile gives its own way to stop short, and `flume prompt` renders the stage
- **THEN** the prompt holds `other`'s way to stop short, and no held state or account record is written
