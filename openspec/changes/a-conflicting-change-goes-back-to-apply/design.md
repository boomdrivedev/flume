# Design

## Context

A simple kind's failed or conflicting submission goes back through `fix_round` in `submit.rs`. It starts the kind's fix stage with the merge queue's words and counts one going-back in `submission.send_backs`, which status gives as "sent back N times" and which bounds the next one.

A statechart place's outcome is evidence instead (`flume-runs-a-statechart-kind-on-the-familys-engine-and-decides-no-transition`). `verdict_at` holds the verdict and the merge queue's words in `chart.words`, and starts nothing. The next settle's tick serves `place.submission` and `place.submissions`, and the engine decides. change@6's `landing` takes `failed` or `conflict` to `apply` while `place.submissions <= 3`, and to `waiting` past that. The tick starts apply's next entry with `chart.words`. The bound is the kind's, read from `place.submissions`, so flume needs no count of its own to bound it. That is why none was kept, and why status gave "sent back 0 times" on deneb.

`tick_chart` also reads a failure no transition takes: where the run is over after the tick, no wait is held and nothing is due, a held failure leaves the place waiting on its caller. The tick that turns a run over reads this too. In that tick the held verdict is the one before the run went back, and nothing is due until the same write marks it.

## Decisions

### 1. The tick counts the going-back

In the write of the tick, flume counts one going-back of the submission where all of these hold:

- the run was over before the tick,
- the held verdict is a failure or a conflict,
- and a transition the tick fired moves a top region into a state that is a stage of the kind.

The count is the record of what the engine decided. flume decides no transition and bounds nothing by it, since the kind's guard on `place.submissions` bounds it. A transition into a decision, as change@6's `waiting` past the bound, is no going-back and is not counted. A caller's `retry` out of that decision is not counted either: the run was not over.

The path not taken: count in `verdict_at`, as `fix_round` does. There flume would count before the engine decides, and it would count a failure that the kind takes to a decision, or takes nowhere.

### 2. A run over again holds no earlier failure

The tick that turns a run over reads no failure as untaken. It reads one only where the run was over before the tick. A verdict arrives only after a submit, and flume submits only a run that is over, so the tick that turns it over never holds an outcome of its own submission.

### 3. The other kinds

change@6 is the one statechart kind flume ships. fix@1, fix@2, chore@1, chore@2 and change@1 to change@5 are simple kinds, and their submission goes back through `fix_round`, which counts each going-back. The conformance scenario "a fix's failed submission starts code ... counting one going-back" holds them. `flumes-own-kinds-are-fix-chore-change-and-plan-and-each-lands` names fix@3, chore@3 and plan@1 too, and the tree holds none of them yet. A statechart kind that one adds goes back through the tick, and decision 1 counts it.

## Risks

- A place whose state an earlier flume wrote keeps the count it holds: one that went back before this change reads one going-back fewer.
- The going-back still waits for the next settle after the verdict, since a statechart ticks at most once a settle and the settle that read the verdict had ticked already. On deneb that was 46 seconds.
