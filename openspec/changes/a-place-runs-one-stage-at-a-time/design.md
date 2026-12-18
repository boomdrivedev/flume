# Design

## Context

A stage that waits for room has the state `waiting-for-room` and a `RoomWait` with its order in the host's queue, its words and its carry. The write of a place's held state reads each wait from the next state alone (`a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it`). It commits `RoomWaitBegan` for a stage that waits with no recorded wait, and `RoomWaitEnded` for a stage with a recorded wait that waits no more.

A retry runs `Engine::retry_answering`. It ends the place's live agent, drops the holds, and calls `start_stage`, whose `claim` either starts the stage or writes it waiting with a new order and the retry's words. For a stage that already waits, that write leaves the state `waiting-for-room`, so the store sees no end and no new wait. The retry's words replace the earlier wait's words in the same `RoomWait`.

`claim` refuses a start of a simple kind's stage only while a start of the place is live (`Start::AgentLive`). A statechart session is refused while its own start is live, or when its entry is over (`Start::Over`).

The reported incident ran flume 0.55.0. There, a retry of `main.apply#1/1` was taken after verify sent the place back and `main.apply#2/1` waited, and both sessions ran. On main, `chart::over` refuses that retry. The decisions below close what main still leaves open.

## Decisions

### 1. The retry ends the wait it replaces in its own write

The retry's first write, which drops the holds, takes a stage out of its wait: its state goes to `not-reached` and its `RoomWait` goes. In a simple kind's place, it does so for every stage that waits, since a waiting stage is the place's one run. In a statechart place, it does so for the session that the retry names alone. The other sessions run as their join says. The write commits `RoomWaitEnded` for each wait it ends. Then `start_stage` claims the fresh run. Its write commits `StageStarted`, or `RoomWaitBegan` at the retry's time with the retry's words. So the store records the end of the old wait before the fresh run's start or wait. The old wait's words and carry go with it, so the retry's words reach the fresh run alone. A retry of a lost conversation still writes its own wait with its carry, in its second write.

No settle starts the stage between the two writes. A settle starts a simple kind's stage at `not-reached` only as the first stage of a place with no current stage, or as the stage after a delivered current one. A statechart settle starts a session at `not-reached` only when it is a command's.

The path not taken: one write that ends the old wait and begins the new one. The write reads each wait from the next state alone. A stage that waits in both states gives no event, unless the held state carries one more mark of which wait it is. And `claim` commits `StageStarted` before the write that ends the wait, so the end would follow the start.

### 2. A wait for room is the place's one run

`holding(held, index)` names the run that holds the place against a start of the stage at `index`. For a simple kind's place, it is the place's live start, whichever stage's, or its current stage, another than `index`, while that stage waits for room. For a statechart place, it is the session's own live start. `claim` refuses with `Start::Holds(words)`. The words name the stage, its run number and its state, as status gives them. A run that waits is the start that its stage will make, or the hibernated start that a resume goes on with. Where another stage holds the place and the refused stage waits for room, its wait ends in the same write. So a place that an earlier flume left with two waits starts its current stage alone, and status shows one run.

`Start::Holds` replaces `Start::AgentLive`. The retry, a command session's retry and a hibernated stage's resume answer the refusal's words.

The path not taken: a refusal that leaves the second wait. The host's queue would offer it at each settle and refuse it each time, and status would show two runs.

### 3. A session of an entry that is over has its wait ended

Before a statechart session's claim, `end_over_agents` runs `end_left` for each other session whose stage no longer works at its entry. Each such session's live start is ended as before. `end_left` also marks a session that has not started as stopped, one that waits for room among them. So its wait ends before the later session starts or waits. The settle's own step marks such a session stopped too, at the settle after the tick. The claim does it first.

## Claims

- `each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one` holds that a place of a simple kind has at most one agent at a time. Decisions 1 to 3 make a wait for room count as the place's run. The brief asks for that rule as an invariant, so it is proposed to Boom as a new version of this claim, which the brief names as its provenance: a place of a simple kind has at most one stage run at a time, and a run that waits for room counts as that run. In a statechart place, each session has at most one run.
- `a-wait-for-room-begins-and-ends-in-the-store-with-the-write-that-makes-or-ends-it` and `flumes-store-records-each-wait-for-room-and-each-priority` hold that a stage that waits again, after a retry, begins a new wait of its own. Decision 1 follows them.
- `a-retry-runs-the-stage-it-names-afresh-with-its-words` holds that a retry runs its stage with a fresh agent and its words, ending the place's agent first. Decision 1 keeps the words to the fresh run alone.
- `flume-never-ends-an-agent-that-is-not-quiet-unless-forced` bounds decision 3, as it bounds the ending of live agents.

## Risks

- A retry of a stage that waits for room moves it to the back of the host's queue, as a retry did before. The fresh run is a new wait, with a new order.
- A retry of a stage after a simple kind's current stage ends the current stage's wait. That stage reads `not-reached`, as a later stage does once a retry names one before it.
