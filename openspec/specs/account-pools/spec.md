# account-pools Specification

## Purpose
The pools of accounts a host's work runs under: a stage's pool from its
stream or the host, the account chosen by the pool's strategy among those
usable for the stage's program, an intent kept to its account while it is
usable, and a spent account set aside until its reset.

## Requirements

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

### Requirement: An account is chosen under the room lock

At each start of an agent with a pool flume SHALL choose, under the
room lock, the intent's account for the stage's program while usable,
else the strategy's: fill-first's first usable one, least-busy's
usable one running fewest of flume's agents, or most-left's, equals
in order. Usable SHALL mean not spent, not past its threshold,
under its own bound and of the stage's program. With none usable the
stage SHALL wait for room while its pool holds an account of its
program (145, 147, 184, 185).

#### Scenario: Fill-first and least-busy

- **WHEN** a stream's pool is fill-first over two accounts, the first bounded at two agents, and three stages start; then the same under least-busy
- **THEN** fill-first starts two under the first account and one under the second, and least-busy alternates first, second, first (S54)

#### Scenario: Two starts and one account's last room

- **WHEN** two settles at once each start a stage on a pool whose only account has one agent's room left
- **THEN** exactly one stage starts on it and the other waits for room (145)

#### Scenario: An account for another program

- **WHEN** a fill-first pool's first account runs `agent` and its second `other`, and a stage whose layers resolve `other` starts
- **THEN** it starts on the second account, the first not usable for it (144, 145)

#### Scenario: Nothing usable

- **WHEN** every account of a stage's pool is spent, the soonest until 15:00
- **THEN** the stage waits for room and status gives 15:00 as the pool's soonest reset (145)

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

### Requirement: A spent agent's stage starts again on another account

An agent stopped at its account's usage limit SHALL be ended once
quiet and its stage started on a usable account of the pool, or left
waiting for one, carrying the agent's conversation where its program
can carry it there and afresh otherwise, with flume's own words; the
start SHALL count toward no bound of the kind's and wait on no caller;
agents still running on that account SHALL not be ended for it (31,
112, 146, 179).

#### Scenario: The stage moves

- **WHEN** a code agent under work-1 stops at its usage limit, and work-2 is usable and does not reach its conversation
- **THEN** once quiet the agent is ended, code starts afresh under work-2 with flume's words, status says code moved from work-1 to work-2 because work-1 was spent, that its conversation stayed and why, and that the fresh agent starts without work-1's cache, and the kind's bound is unchanged (S55)

#### Scenario: The stage moves with its conversation

- **WHEN** a code agent under work-1 stops at its usage limit, and work-2 is usable and reaches its conversation
- **THEN** once quiet the agent is ended, code starts under work-2 resuming that conversation, status says code moved from work-1 to work-2 with its conversation and without work-1's cache, and the kind's bound is unchanged (S78)

#### Scenario: Another agent on the spent account

- **WHEN** a second agent works under work-1 when work-1 is read spent
- **THEN** it works on, and moves only if its own turn fails at the limit (31, 146)

#### Scenario: A stage under no account

- **WHEN** an agent with no account stops at a usage limit
- **THEN** its stage is read as before, stuck and so ended short with the agent's last words, and no account is recorded spent (43, 44, 146)

### Requirement: An intent keeps an account per program

flume SHALL keep each intent's stream and, for each program its agents
run, the account the first of them on that program started on, in the
host's own documents. A start of an agent serving the intent SHALL take
the account for the stage's program while usable, and otherwise go where
the strategy chooses, the affinity moving with it and never back. An
affinity SHALL go an hour after its intent's last place is gone, and
status SHALL say each move and the cache lost (147, 153).

#### Scenario: Three units of one intent

- **WHEN** a caller launches three places of one intent on a least-busy pool, and the first unit's account is spent after all three have started
- **THEN** all three start under the first unit's account while it has room, though another account runs fewer, and the next start goes to another account, the affinity moving and status saying so (S56)

#### Scenario: Never back

- **WHEN** an intent's affinity moved from work-1 to work-2 and work-1's reset passes
- **THEN** the intent's next start stays on work-2 while it is usable (147)

#### Scenario: Dropped an hour after the last place

- **WHEN** an intent's last place is tidied, and a place of the intent is launched 61 minutes later
- **THEN** the affinity is gone and the new place's first start is placed by the strategy, its stream chosen without the intent (147)

#### Scenario: No intent named

- **WHEN** two places on one repository and base are launched naming no intent
- **THEN** they share the intent of that repository and base, and its affinity (147)

### Requirement: An intent moves for one program alone

Where a start of an agent serving an intent goes where the strategy
chooses, the affinity for the stage's program alone SHALL move with it,
and status SHALL say for which program. A start on one program SHALL
leave the intent's account for every other program as it was and SHALL
be no move of the intent (147).

#### Scenario: Two programs of one intent

- **WHEN** a fill-first pool holds agent-1, agent-2, other-1 and other-2, and three places of one intent each run code on `agent` and then review on `other`; then agent-1 is spent
- **THEN** every code starts on agent-1 and every review on other-1, the later ones from the affinity and no move recorded; then the next code starts on agent-2, the intent moving for `agent` alone, and the next review still starts on other-1 (S80)

#### Scenario: A start on another program

- **WHEN** an intent's account for `agent` is agent-1, at its bound, and a review on `other` starts
- **THEN** the review starts on other-1, no move is recorded, and the intent's account for `agent` is still agent-1 (147)

### Requirement: An intent's document written before reads as its account's program's

An intent's document written before, holding one account, SHALL read as
the affinity for that account's program, and with its stream alone where
its pool no longer declares that account (147, 153).

#### Scenario: A document written before

- **WHEN** an intent's document holds one account, agent-2 of the pool `work`, and a move from agent-1 with no program, and a place of the intent starts code on `agent` and then review on `other`
- **THEN** code starts on agent-2 from the affinity, review on the strategy's choice with no move, and the document then holds an account for `agent` and one for `other`, its move naming `agent`, and no lone account (147, 153)

#### Scenario: A document written before whose account is gone

- **WHEN** an intent's document holds one account that its pool no longer declares
- **THEN** it reads with its stream and no account, and the intent's next start takes the strategy's choice (147)

### Requirement: A pool that holds no account of a stage's program refuses it

A launch SHALL be refused, naming the stage, the pool and the program,
with nothing made, where a stage's pool holds no account of the program
its layers resolve. At a later start, read against the host's
configuration as it stands, such a stage SHALL be refused so and start
no agent until a retry, even while it waits for room. A stage whose
pool holds an account of its program, spent or full, SHALL wait for
room (4, 32, 145).

#### Scenario: A launch on a pool of another program's accounts

- **WHEN** a kind's review stage runs `other`, and a place of it is launched on a stream whose pool holds two accounts of `agent`
- **THEN** the launch is refused naming review, the pool and `other`, and nothing is made (4, 145, S81)

#### Scenario: An account dropped before a later start

- **WHEN** a place is launched on a pool holding other-1 for its review on `other`, and the host's configuration drops other-1 from the pool while code works
- **THEN** once code delivers, review is refused naming the pool and `other`, no agent is opened, and status has the place waiting on its caller's retry; a retry once the pool holds other-1 again starts review on it (32, 145, S81)

#### Scenario: A stage waiting when its account is dropped

- **WHEN** review waits for room on a pool whose only account of `other` is spent, the host is at its bound, and the host's configuration drops that account
- **THEN** the next settle refuses review naming the pool and `other`, and opens no agent (32, 145)

### Requirement: A most-left pool chooses the account with the most left

Under most-left flume SHALL choose the usable account with the most
left, the least that any window of its fresh reading leaves, then each
usable account with no fresh reading, equals in either by fewest of
flume's agents running and then in the pool's order (145, 184).

#### Scenario: Four places of four intents

- **WHEN** a most-left pool holds work-1, reading 40% and 80% used two minutes ago, work-2, reading 60% and 30%, and work-3, with no reading, no session of flume's having reported for it, and four places of four intents start in turn: the second while work-2's reading is unchanged, the third once it is twenty minutes old, the fourth once work-1 is spent
- **THEN** the first and second start on work-2, the third on work-1, and the fourth on work-3, which runs fewer of flume's agents than work-2 (S86)

#### Scenario: No reading anywhere

- **WHEN** a most-left pool's two accounts give no reading, and three stages of three intents start
- **THEN** they alternate first, second, first, as least-busy's do (145, S54)

#### Scenario: The affinity first

- **WHEN** an intent's affinity for `agent` is work-1, usable, and work-2's reading leaves more
- **THEN** the intent's next start on `agent` stays on work-1, from the affinity (147)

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

### Requirement: A lost conversation's start takes the account that holds it first

A start that carries a conversation lost with its terminal or its host
SHALL take the account its lost start ran under, while that account is
declared in the pool its stream takes, is of the stage's program and is
usable, before the intent's affinity and the strategy, and SHALL move no
intent's affinity by it. Otherwise it SHALL take the account 145
chooses, waiting for one as 145 says, and a move of the stage from the
lost start's account SHALL be recorded as any stage's is (49, 145, 147).

#### Scenario: The lost start's account while the intent keeps another

- **WHEN** a lost talk's start ran under work-2, the intent's affinity for its program is work-1, both usable, and the caller retries talk
- **THEN** talk starts under work-2 from its conversation, the intent's affinity stays work-1, and no move is recorded (145, 147, S113)

#### Scenario: The lost start's account spent

- **WHEN** a lost talk's start ran under work-1, work-1 is spent until 15:00 when the caller retries talk, and work-2 is usable
- **THEN** talk starts under work-2 by the strategy, and the place's moves give talk from work-1 to work-2, spent, with whether its conversation went with it (145, 146, S114)

#### Scenario: The lost start's account gone from the pool

- **WHEN** a lost talk's start ran under work-1, and the host's configuration no longer declares work-1 in the stream's pool when the caller retries talk
- **THEN** talk starts on the account 145 chooses, and the carry is asked of that account (145, 179)

#### Scenario: Every account spent

- **WHEN** a lost talk is retried while every account of its pool is spent, the soonest until 15:00
- **THEN** talk waits for room, and the start that takes work-1 once its reset passes carries the conversation from work-1 (145, 179)

### Requirement: A live start's report is taken as its account's reading

The core SHALL take the windows a live current start's program
reported, asked with that start's secret, as the reading of the account
the start runs under, with when they were taken, the start's identity
and its session, by compare-and-set on the account's document. A report
taken no later than the reading kept SHALL change nothing, and a start
under no account or a secret not the start's SHALL take nothing (153,
184, 211; core.17).

#### Scenario: A report taken

- **WHEN** a fix's code agent runs under work-1, its program reports `five_hour` 42% used resetting at 17:00 and `seven_day` 18% used, taken at 14:02, and its reading is taken with its start's secret
- **THEN** work-1's document holds that reading, taken at 14:02 from the code agent's identity and its session, and status gives it fresh (184, 211)

#### Scenario: An earlier report

- **WHEN** work-1's document holds a reading taken at 14:05, and a report taken at 14:02 is then taken
- **THEN** the document holds the 14:05 reading, at the version it had (184; core.17)

#### Scenario: No account or another secret

- **WHEN** a start under no account reports windows and its reading is taken, and the reading of a start under work-1 is asked with a secret not its own
- **THEN** no account's document is written, and the second ask is refused naming the start (153, 184)

### Requirement: An account's spent time and its reading each keep the other

Taking an account's reading SHALL keep its spent time, and recording it
spent SHALL keep its reading; a reading SHALL never set or lengthen a
spent time, and SHALL end a pause only as a newer reading of the
pause's window does (146, 153, 185).

#### Scenario: A spent time and a reading

- **WHEN** work-1 is recorded spent at 13:00 until 13:30, then a reading of 10% used, its `five_hour` window resetting at 13:50, is taken for it at 13:00, then a later usage limit names 13:50
- **THEN** work-1's document holds the reading and a spent time of 13:50, and work-1 takes no start before 13:50 (146, 185)

### Requirement: A pool names the program of a stage whose layers name none

Where no layer above flume's default names a stage's program and its agent has a pool, the account chosen SHALL name the program. The stage's usable accounts SHALL be those whose program can run it: a profile binds the program, and that profile takes each of the stage's mode, model, effort, instructions and own settings that is given. The start SHALL pass that program's entries (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: A mode on a pool of two programs

- **WHEN** a kind's `[kinds.review.agents]` gives `mode = "edits"` and names no program; its stream's fill-first pool holds agent-1 of `agent`, bounded at one agent, and other-1 of `other`, each fake profile mapping `edits` to a value of its own; and two places of the kind start review. Then the host gives `[kinds.review.agents] mode = { agent = "own-auto" }`, which `agent`'s fake profile names among its own modes, and a third place starts review once agent-1 has room
- **THEN** the first review starts on agent-1 passed `agent`'s value for `edits`, and the second on other-1 passed `other`'s, status naming `edits` from `kind` for both; the third starts on agent-1 passed `own-auto`, status naming `host-kind` and its `agent` entry; and other-1 is not usable for it, since the host's table is taken whole and names no entry for `other`

#### Scenario: A model only one program takes

- **WHEN** a stage names no program and gives `model = "large"`, and its fill-first pool holds other-1 first, whose fake profile names no way to give a model, and agent-1, whose fake profile takes `large`
- **THEN** the stage starts on agent-1, passed `large`, and other-1 is not usable for it

#### Scenario: A program no profile binds

- **WHEN** a stage names no program and its fill-first pool holds nobody-1 of `nothing-here`, which no profile binds, first and agent-1 second
- **THEN** the stage starts on agent-1, and nobody-1 is not usable for it

#### Scenario: Effort and own settings only one program takes

- **WHEN** a stage names no program and gives `effort = "high"` and own settings for `agent` alone, and its fill-first pool holds other-1 first, whose fake profile takes no effort, and agent-1, whose fake profile takes `high` and the keys given
- **THEN** the stage starts on agent-1 passed `high` and the keys given, and other-1 is not usable for it

#### Scenario: No pool

- **WHEN** a stage names no program and neither its stream nor the host names a pool
- **THEN** its agent runs flume's default program, from `default`, under no account

### Requirement: A stage whose layers name no program waits for an account that can run it

A stage whose layers name no program, whose pool holds an account that can run it but none usable, SHALL wait for room. Its want SHALL name the pool and the soonest time an account that can run it is back. The accounts that cannot run it SHALL not be counted (`a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another`).

#### Scenario: The only account that can run it is spent

- **WHEN** a stage names no program and gives `mode = { agent = "edits" }`, and its pool holds agent-1 of `agent`, spent until 15:00, and other-1 of `other`, usable
- **THEN** the stage waits for room, nothing starts on other-1, and status gives the pool with 15:00 as the soonest time an account is back

### Requirement: A pool that holds no account that can run a stage refuses it

A launch SHALL be refused, with nothing made, where a stage whose layers name no program has a pool that holds no account whose program can run it. The refusal SHALL name the stage, the pool and each of its programs with why it cannot. At a later start, read against the host's configuration as it stands, such a stage SHALL be refused so and start no agent until a retry, even while it waits for room (`flume-refuses-a-launch-that-asks-for-more-than-it-runs`).

#### Scenario: A launch no account can run

- **WHEN** a kind's code stage names no program and gives `mode = { agent = "edits" }`, and a place of it is launched on a stream whose pool holds only other-1 of `other`
- **THEN** the launch is refused naming code, the pool and `other`, with the mode's table naming no entry for `other`, and nothing is made

#### Scenario: The account that could run it dropped before a later start

- **WHEN** a place's review names no program and gives `mode = { agent = "edits" }`, its pool holds agent-1 and other-1 at its launch, and the host's configuration drops agent-1 from the pool while code works
- **THEN** once code delivers, review is refused naming the pool and `other` with why, no agent is opened, and status has the place waiting on its caller's retry; a retry once the pool holds agent-1 again starts review on it

### Requirement: An intent keeps the program its last agent ran

flume SHALL keep, in each intent's affinity, the program its last agent ran. A start of a stage whose layers name no program SHALL take the affinity's account for that program while it is usable and can run the stage. Otherwise it SHALL go where the strategy chooses among the accounts that can run it, and the affinity for the chosen account's program SHALL be written or moved as for a stage that names it (`an-intents-agents-keep-to-one-account-for-each-program-while-it-is-usable`).

#### Scenario: A stage that names no program keeps to the last program

- **WHEN** a fill-first pool holds agent-1 of `agent` and then other-1 of `other`, and a place's code names `other` and its review names no program
- **THEN** code starts on other-1, and review starts on other-1 from the affinity, though fill-first's first account is agent-1, and no move is recorded

#### Scenario: The last program cannot run the stage

- **WHEN** as above, but review gives `mode = { agent = "edits" }`
- **THEN** review starts on agent-1 from the strategy, no move is recorded, and the affinity keeps other-1 for `other` and agent-1 for `agent`, its last program `agent`

#### Scenario: The last program's account is spent

- **WHEN** a stage names no program, the intent's last program is `other` with other-1, and other-1 is spent while other-2 of `other` and agent-1 of `agent` are usable in a fill-first pool ordered agent-1, other-1, other-2
- **THEN** the stage starts on agent-1 from the strategy; the affinity keeps other-1 for `other`, records no move for `other`, and writes agent-1 for `agent`, its last program `agent`

### Requirement: A conversation stays with its program

A start of a stage whose layers name no program that carries a lost or hibernated conversation SHALL take the account its earlier start ran under first, while that account is usable and can run the stage. A spent agent's stage that moves to an account of another program SHALL start afresh, and status SHALL say its conversation stayed and why (`a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another`).

#### Scenario: A spent agent's stage moves to another program

- **WHEN** a stage names no program, its agent on other-1 of `other` stops at its usage limit, and the pool's only usable account that can run it is agent-1 of `agent`
- **THEN** once quiet the agent is ended and the stage starts afresh on agent-1, its program `agent` from `account`; status says it moved from other-1 to agent-1 because other-1 was spent, and that its conversation stayed because agent-1 runs another program

#### Scenario: A lost conversation's retry

- **WHEN** a stage names no program, its agent on other-1 of `other` is reported lost, and its caller retries it while other-1 is usable
- **THEN** the start takes other-1 for its conversation, its program `other` from `account`, and no affinity moves

### Requirement: A stage's prompt is previewed on the account a start would choose

`flume prompt` of a stage whose layers name no program and whose agent has a pool SHALL fill the prompt with the profile of the program of the account a start would choose now, else of the first account in the pool's order that can run the stage. It SHALL write nothing (`a-prompt-is-filled-whole-and-never-sent-with-a-blank`, `status-reads-each-fact-where-it-lives-and-changes-nothing`).

#### Scenario: The preview of a stage on the last program

- **WHEN** a stage names no program, its intent's last program is `other` with other-1 usable, `other`'s fake profile gives its own way to stop short, and `flume prompt` renders the stage
- **THEN** the prompt holds `other`'s way to stop short, and no held state, affinity or account document is written

### Requirement: Status gives a window past its reset as reset

Status SHALL give a window whose reset has passed at the host's clock
as the choice reads it: reset at that time, with no reading since, and
not its old use, its JSON form giving `used` 0 and `reset` true. A
window whose reset has not passed SHALL read as its reading gives it
(184, 185).

#### Scenario: A window reset since its reading

- **WHEN** work-1's reading, taken three hours ago, gives its `five_hour` window 42% used, resetting in an hour, and its `seven_day` window 91% used, resetting an hour ago
- **THEN** work-1 is not past its threshold and takes the start, status gives `seven_day reset at <its reset>, no reading since` and `five_hour 42% (resets <its reset>)`, and its JSON form gives the `seven_day` window with `used` 0, its `resets_at` and `reset` true, and the `five_hour` window with `used` 42 and no `reset` (184, 185)

### Requirement: An account past its stream's threshold takes no new start of the stream's agents

Where a stage's stream states a threshold, an account of its pool whose
reading holds it past that threshold, as a reading holds an account past
its pool's threshold, SHALL take no new start of the stream's agents,
under any strategy, from an intent's affinity or for a lost
conversation, until that hold ends. The pool's threshold SHALL still
hold each stream's starts, and no running agent SHALL be ended or moved
for the stream's threshold (`a-stream-may-hold-its-own-threshold-below-its-pools`).

#### Scenario: Past the stream's threshold

- **WHEN** a fill-first pool `weyland` stating a threshold of 90 holds work-1 and work-2, the stream `vpp` takes it stating `threshold = 60` and the stream `weyland` takes it stating none, and work-1's fresh reading gives its `five_hour` window 65% used, resetting at 17:00; then a place in `vpp` and a place in `weyland` each start a stage
- **THEN** the stage in `vpp` starts on work-2, and the stage in `weyland` starts on work-1

#### Scenario: Under the stream's threshold

- **WHEN** as above, but work-1's reading gives its `five_hour` window 59% used
- **THEN** the stage in `vpp` starts on work-1

#### Scenario: The pool's threshold still holds

- **WHEN** `vpp` states `threshold = 95` on the pool `weyland`, stating 90, and work-1's fresh reading gives a window 92% used
- **THEN** a stage in `vpp` starts on work-2, and status gives `vpp`'s threshold as 95 with no account past it

#### Scenario: Its agents run on and its intent moves

- **WHEN** two agents of places in `vpp` run on work-1, work-1's reading then gives its `five_hour` window 62% used, resetting at 17:00, and an intent in `vpp` whose affinity is work-1 starts its next stage
- **THEN** the two agents work on and neither is ended or moved, the stage starts on work-2, and status says the intent moved because work-1 was past its threshold in `five_hour` until 17:00; after 17:00, no newer reading written, a place of another intent in `vpp` starts on work-1

### Requirement: A stage held by its stream's threshold waits on the host

Where no account of a stage's pool is usable for its stream, the stage
SHALL wait for room on the host and not on its caller, status giving as
the pool's soonest time the earliest at which an account of the stage's
program is neither spent nor past the pool's threshold or the stream's.
It SHALL hold back no stage of another stream that an account of the
pool can start (`a-stream-may-hold-its-own-threshold-below-its-pools`).

#### Scenario: Every account past the stream's threshold

- **WHEN** `vpp`, at priority 20 and stating `threshold = 60`, and `weyland`, at priority 10 and stating none, take a fill-first pool stating a threshold of 90; work-1's fresh reading gives its `five_hour` window 65% used, resetting at 17:00, and work-2's 70% used, resetting at 16:00; and a stage in `vpp` and then a stage in `weyland` are due to start
- **THEN** the stage in `vpp` waits for room on the host and not on its caller, status giving 16:00 as the pool's soonest time; the stage in `weyland` starts on work-1, though the stage in `vpp` stands before it; and the first settle after 16:00 starts the stage in `vpp` on work-2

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
