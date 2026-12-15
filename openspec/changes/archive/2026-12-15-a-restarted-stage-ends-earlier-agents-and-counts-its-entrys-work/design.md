# Design

## Context

A statechart place holds each session of a stage as a stage of its own, named `<path>#<entry>/<n>`. `chart::works` says whether a session's stage still works at the entry it was recorded for. `step_session` ends a session whose stage no longer works (`end_left`): its agent once quiet, and an unstarted one marked stopped. But every path to a start goes through `Engine::claim`, and `claim` never asked whether the session's entry was over. The retry act found the session by its name and started it.

A stage's count is `StageHeld.counts`. It is the start that began it, the time, the head and the lines of `made.jsonl`. `carried_count` begins it at the first start since the stage last delivered, and each later start carries it. The reading of a deliverable (`reading.rs`, `delivered`) and the stop check (`agent_acts.rs`) read `start.counted()`. So they read only what the count holds. A stage that waits for room has no count until its start is made.

## Decisions

### 1. `claim` refuses a session of an entry that is over

`chart::over(held, index)` gives words where the session's stage no longer works at its entry. The words name the sessions of the stage's entry that works, if one does. `claim` returns `Start::Over(words)` before anything else, so a retry, a room grant, the start after a spent account or an unsettled agent, and a resume all refuse. The retry act checks first, before it ends an agent or takes an answer. A session of an entry that is over keeps its state, and `end_left` marks a waiting one stopped at the next settle.

The path not taken: a retry of an earlier entry's session redirected to the entry that works. That would guess which session the caller meant, and a stage of several sessions has no one session to take it.

### 2. A later session waits for an earlier entry's agent

Before a statechart session's claim, `end_over_agents` runs `end_left` for each live start whose stage no longer works. `end_left` ends an agent that is quiet or stopped, and leaves one that works on (`flume-never-ends-an-agent-that-is-not-quiet-unless-forced`). Then, in the claim's write, a session waits for room while such a start stays live. The room grant claims it again at each settle, and it starts once the earlier agent is ended. A sibling session of an entry that works, or a session of another working region, is not ended and holds nothing.

The path not taken: forcing the earlier agent's end. A stop with no force refuses a working agent, and the brief asks for the end that a stop would make.

### 3. A waiting stage's count begins at its entry

Where `claim` writes a stage waiting for room, or waiting after flume's store refused its run, and the stage holds no count, `entered` begins one. It holds the start that the stage waits to make, the time, the head and the lines of `made.jsonl` then. The start that is made later carries that count through `carried_count`. A start that is made at once writes no count before it, so it counts from itself, as before, and its held state is the same as before. A resume keeps its own start's count. A repetition given a group counts from the first start given that group, as before.

A session that waits on an earlier entry's agent writes no count (decision 2). So nothing that agent commits counts as the session's. Its count begins at the claim that finds no such agent.

The path not taken: a count begun when the statechart records the session. That would leave a simple kind's stage that waits for room counting from its start, and it would begin the count while an earlier entry's agent still works.

## Claims

- `a-deliverable-counts-only-when-made-since-its-stage-started` holds that a stage started at the first of its starts since it last delivered, and that a stage that delivers on a commit made before its first start breaks the rule. Decision 3 departs from it, because a stage that waits for room now counts what is made while it waits. The departure is proposed to Boom as a new version of the claim: a stage starts, for its count, when it is entered, at the first of its starts since it last delivered or, where that start waited for room, when it came to wait.
- `each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one` holds that a statechart kind's stage runs its sessions as its join says, each with one fresh agent. Decisions 1 and 2 keep an agent of an entry that is over from working beside a later one. The detail is proposed to Boom as a new version of that claim.
- `flume-never-ends-an-agent-that-is-not-quiet-unless-forced` bounds decision 2.
- `each-deliverable-is-one-of-seven-forms-read-where-it-lives` and `flume-never-judges-a-deliverables-content` are unchanged: what counts as made since the stage started is read as before, from the count.

## Risks

- A statechart session now waits, showing as waiting for room, while a session of its stage's earlier entry works on. Under a join of `any`, the stage after a passed stage starts only once the passed stage's working sessions are quiet and ended.
- A stage that waits for room delivers on a commit that landed while it waited. In a simple kind no other agent of the place is live then, and in a statechart place an earlier entry's agent holds the count back (decision 2). A session of another working region may commit while a session waits, as it may while the session works.
