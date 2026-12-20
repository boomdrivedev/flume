# Spec Delta

## ADDED Requirements

### Requirement: flume keeps no affinity

flume SHALL keep no record of an earlier agent that picks a later
agent's account: none keyed by a place's intent, its repository and
base, or a program. Each start of an intent's agents SHALL take the
account that its carried conversation or its pool's strategy gives, so
the agents of one intent can run on several accounts
(`flume-chooses-an-account-at-each-start-under-the-room-lock`,
`affinity`; 147).

#### Scenario: Three places of one intent

- **WHEN** a caller launches three places of one intent on a least-busy pool of work-1 and work-2, each starting code in turn; then work-1 is spent and a fourth place of the intent starts code
- **THEN** the three codes start on work-1, work-2 and work-1, each from the strategy, the fourth on work-2 from the strategy, and no move is recorded (S56, 145, 147)

#### Scenario: Two programs of one intent

- **WHEN** a fill-first pool holds agent-1, agent-2, other-1 and other-2, and three places of one intent each run code on `agent` and then review on `other`; then agent-1 is spent and a fourth place of the intent starts code
- **THEN** every code starts on agent-1 and every review on other-1, each from the strategy; the fourth code starts on agent-2 from the strategy, and no move is recorded (S80, 145, 147)

#### Scenario: An account an earlier agent left

- **WHEN** a fill-first pool holds work-1 and work-2, a place's code started on work-2 while work-1 was spent, and work-1's reset passes before the place's review starts
- **THEN** review starts on work-1 from the strategy (145, 147)

### Requirement: A most-left pool chooses the usable account with the most left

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

#### Scenario: A later stage of one place

- **WHEN** a place's code started on work-1 of a most-left pool, work-1 is still usable, and work-2's reading leaves more when the place's review starts
- **THEN** review starts on work-2 from the strategy, and no move is recorded (145, 147)

### Requirement: A lost conversation's start takes the account that holds it before the strategy's

A start that carries a conversation lost with its terminal or its host
SHALL take the account its lost start ran under, while that account is
declared in the pool its stream takes, is of the stage's program and is
usable, before the strategy. Otherwise it SHALL take the account 145
chooses, waiting for one as 145 says, and a move of the stage from the
lost start's account SHALL be recorded as any stage's is (49, 145, 147).

#### Scenario: The lost start's account over the strategy's pick

- **WHEN** a lost talk's start ran under work-2 of a fill-first pool that holds work-1 and then work-2, both usable, and the caller retries talk
- **THEN** talk starts under work-2 from its conversation, though the strategy would choose work-1, and no move is recorded (145, 147, S113)

#### Scenario: The lost start's account spent

- **WHEN** a lost talk's start ran under work-1, work-1 is spent until 15:00 when the caller retries talk, and work-2 is usable
- **THEN** talk starts under work-2 by the strategy, and the place's moves give talk from work-1 to work-2, spent, with whether its conversation went with it (145, 146, S114)

#### Scenario: The lost start's account gone from the pool

- **WHEN** a lost talk's start ran under work-1, and the host's configuration no longer declares work-1 in the stream's pool when the caller retries talk
- **THEN** talk starts on the account 145 chooses, and the carry is asked of that account (145, 179)

#### Scenario: Every account spent

- **WHEN** a lost talk is retried while every account of its pool is spent, the soonest until 15:00
- **THEN** talk waits for room, and the start that takes work-1 once its reset passes carries the conversation from work-1 (145, 179)

### Requirement: A stage's prompt is previewed on the account the strategy would choose

`flume prompt` of a stage whose layers name no program and whose agent has a pool SHALL fill the prompt with the profile of the program of the account a start would choose now, else of the first account in the pool's order that can run the stage. It SHALL write nothing (`a-prompt-is-filled-whole-and-never-sent-with-a-blank`, `status-reads-each-fact-where-it-lives-and-changes-nothing`).

#### Scenario: The preview of a stage on the strategy's pick

- **WHEN** a stage names no program, its fill-first pool holds other-1 of `other` and then agent-1 of `agent`, both usable, `other`'s fake profile gives its own way to stop short, and `flume prompt` renders the stage
- **THEN** the prompt holds `other`'s way to stop short, and no held state or account document is written

### Requirement: A stream's threshold holds an account from each new start of the stream's agents

Where a stage's stream states a threshold, an account of its pool whose
reading holds it past that threshold, as a reading holds an account past
its pool's threshold, SHALL take no new start of the stream's agents,
under any strategy or for a lost conversation, until that hold ends.
The pool's threshold SHALL still hold each stream's starts, and no
running agent SHALL be ended or moved for the stream's threshold
(`a-stream-may-hold-its-own-threshold-below-its-pools`).

#### Scenario: Past the stream's threshold

- **WHEN** a fill-first pool `willdan` stating a threshold of 90 holds work-1 and work-2, the stream `vpp` takes it stating `threshold = 60` and the stream `willdan` takes it stating none, and work-1's fresh reading gives its `five_hour` window 65% used, resetting at 17:00; then a place in `vpp` and a place in `willdan` each start a stage
- **THEN** the stage in `vpp` starts on work-2, and the stage in `willdan` starts on work-1

#### Scenario: Under the stream's threshold

- **WHEN** as above, but work-1's reading gives its `five_hour` window 59% used
- **THEN** the stage in `vpp` starts on work-1

#### Scenario: The pool's threshold still holds

- **WHEN** `vpp` states `threshold = 95` on the pool `willdan`, stating 90, and work-1's fresh reading gives a window 92% used
- **THEN** a stage in `vpp` starts on work-2, and status gives `vpp`'s threshold as 95 with no account past it

#### Scenario: Its agents run on

- **WHEN** two agents of places in `vpp` run on work-1, work-1's reading then gives its `five_hour` window 62% used, resetting at 17:00, and a place in `vpp` whose code ran on work-1 starts its review
- **THEN** the two agents work on and neither is ended or moved, review starts on work-2 from the strategy, and no move is recorded; after 17:00, no newer reading written, a stage of a place in `vpp` starts on work-1

## MODIFIED Requirements

### Requirement: An account is chosen under the room lock

At each start of an agent with a pool flume SHALL choose, under the
room lock, the account of the conversation it carries, else the
strategy's: fill-first's first usable one, least-busy's usable one running fewest of flume's agents,
or most-left's, equals in order. Usable SHALL mean
not spent, not past its threshold, under its own bound and of the
stage's program. With none usable the stage SHALL wait for room while
its pool holds an account of its program (145, 147, 184, 185).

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

### Requirement: An account past its threshold takes no new start

An account whose reading gives a window used to its pool's threshold
or past it SHALL take no new start under any strategy until that window
resets, however old the reading, or, where the window names no reset,
while the reading is fresh. flume SHALL start no agent on it to read it
again. Its running agents SHALL go on, neither ended nor moved for it,
and a stage that starts again off it SHALL move, saying which window
and until when (31, 147, 185).

#### Scenario: Past ninety percent

- **WHEN** a fill-first pool's work-1 runs two of flume's agents and its reading gives its `5-hour` window 92% used, resetting at 17:00, its pool stating a threshold of 90, and a place whose code ran on work-1 starts its review
- **THEN** the two agents work on and neither is ended or moved, review starts on work-2 from the strategy, and no move is recorded; after 17:00, no newer reading written, the place's next stage starts on work-1 (S87)

#### Scenario: A stage started again past its threshold

- **WHEN** a place's code ran on work-1, work-1's reading then gives its `5-hour` window 92% used, resetting at 17:00, its pool stating a threshold of 90, and code starts again
- **THEN** code starts on work-2, and the place's moves give code from work-1 to work-2 with `why` `threshold`, the window `5-hour` and 17:00 (56, 147, 185)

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

### Requirement: A conversation stays with its program

A start of a stage whose layers name no program that carries a lost or hibernated conversation SHALL take the account its earlier start ran under first, while that account is usable and can run the stage. A spent agent's stage that moves to an account of another program SHALL start afresh, and status SHALL say its conversation stayed and why (`a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another`).

#### Scenario: A spent agent's stage moves to another program

- **WHEN** a stage names no program, its agent on other-1 of `other` stops at its usage limit, and the pool's only usable account that can run it is agent-1 of `agent`
- **THEN** once quiet the agent is ended and the stage starts afresh on agent-1, its program `agent` from `account`; status says it moved from other-1 to agent-1 because other-1 was spent, and that its conversation stayed because agent-1 runs another program

#### Scenario: A lost conversation's retry

- **WHEN** a stage names no program, its agent on other-1 of `other` is reported lost, and its caller retries it while other-1 is usable
- **THEN** the start takes other-1 for its conversation, its program `other` from `account`, and no move is recorded

### Requirement: An older reading holds until a newer reading of its window

Of an account's two readings, its sessions' and the host's, the older
SHALL hold it past its threshold, as 185 holds it, until the newer gives
a window resetting within an hour of that hold's end, under the
threshold. No start SHALL take an account so held, for its conversation
or by strategy (`a-held-seat-takes-no-start-before-the-reset-its-reading-names`;
147, 184, 185).

#### Scenario: A full week the host reads

- **WHEN** a fill-first pool stating no threshold holds work-1 and then work-2, work-1's `usage` names the host's reading, which, read five minutes ago, gives its `7-day` window 100% used resetting days away, a session's report on work-1 taken a minute ago gives only `five_hour` 10% used, and a place whose code ran on work-1 and a place of a new intent each start a stage
- **THEN** both stages start on work-2, and status gives work-1's reading as the session's and work-1 past its threshold in `7-day` until that reset (147, 185)

#### Scenario: A newer reading of that window

- **WHEN** as above, then a session's report on work-1 taken now gives its `seven_day` window 30% used, resetting within the hour of the host's `7-day` reset
- **THEN** the next stage of a new intent starts on work-1 (184, 185)

## REMOVED Requirements

### Requirement: An intent keeps an account per program

**Reason**: flume keeps no affinity: no record of an earlier agent picks a later agent's account, and no intent's stream is kept for its later places (`flume-chooses-an-account-at-each-start-under-the-room-lock@d8b15625e135`, `affinity@e85d629a0f5b`).

**Migration**: None on a host. Each start takes its carried conversation's account, else the pool's strategy's pick, as "flume keeps no affinity" states. An intent's document that an earlier version wrote is read by nothing.

### Requirement: An intent moves for one program alone

**Reason**: No intent keeps an account, so no intent moves between accounts. A stage's move off its last start's account stays.

**Migration**: None. A move `on` `intent` that an earlier version wrote in a held state reads as written.

### Requirement: An intent's document written before reads as its account's program's

**Reason**: No version reads an intent's document, so none folds one an earlier version wrote.

**Migration**: None. The `intents/` folder that an earlier version wrote is read by nothing, and a host may remove it.

### Requirement: An intent keeps the program its last agent ran

**Reason**: flume keeps no record of an intent's last program. A stage whose layers name no program runs the program of the account the strategy picks among those that can run it.

**Migration**: None.

### Requirement: A most-left pool chooses the account with the most left

**Reason**: Its scenarios name an intent's affinity, which flume no longer keeps; the requirement "A most-left pool chooses the usable account with the most left" holds its behavior with the strategy's pick in the affinity's place.

**Migration**: None.

### Requirement: A lost conversation's start takes the account that holds it first

**Reason**: Its scenarios name an intent's affinity, which flume no longer keeps; the requirement "A lost conversation's start takes the account that holds it before the strategy's" holds its behavior with the strategy's pick in the affinity's place.

**Migration**: None.

### Requirement: A stage's prompt is previewed on the account a start would choose

**Reason**: Its scenarios name an intent's affinity, which flume no longer keeps; the requirement "A stage's prompt is previewed on the account the strategy would choose" holds its behavior with the strategy's pick in the affinity's place.

**Migration**: None.

### Requirement: An account past its stream's threshold takes no new start of the stream's agents

**Reason**: Its scenarios name an intent's affinity, which flume no longer keeps; the requirement "A stream's threshold holds an account from each new start of the stream's agents" holds its behavior with the strategy's pick in the affinity's place.

**Migration**: None.
