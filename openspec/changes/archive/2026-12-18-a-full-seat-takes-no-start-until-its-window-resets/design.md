# Design

## Context

A start takes an account under the room lock: the intent's affinity for the stage's program while that account is usable, else the strategy's choice over the usable accounts (`Engine::choose_account`). An account is usable when it is not spent, not past its threshold, under its own bound and of the stage's program (`AccountRoom::short`).

An account is spent when an agent's own record says it reached its usage limit. The Claude Code profile reads that record from the StopFailure hook. It reads the reset in the words' ` · resets <when> (<zone>)` part, and `when` a time of day or a date and a time joined by ` at `. `Engine::record_spent` writes the mark until that reset, or for an hour marked `unread` where the profile read none.

An account is past its threshold when its reading gives a window used to the threshold, until that window's reset (`accounts::past`). Its reading is the newer of two: the windows a session flume started last reported, kept in the account's document, and the host's own reading in the file its `usage` names (`Engine::account_reading`). The older one is dropped.

A spent agent's stage moves in `Engine::read_spent`. The settle records the account spent, and once the agent is quiet it ends the agent and starts the stage on the account the pool chooses, or the stage waits for room. Quiet needs the terminal to read the agent waiting or stopped. herdr gives no state for Claude Code at its usage limit. flume logged `cannot read the agent's state … it is not quiet` for each stalled start on the host that ran `fix--a-place-runs-one-stage-at-a-time`, and that start waited until a person moved it.

## Decisions

### 1. The words' date and time, joined either way

The release's reset formatter writes a reset more than a day off with `toLocaleString("en-US", …)`, so the ICU it runs under joins the date to the time. ICU 78 joins them with ` at `, `Dec 22 at 7am`. Another ICU joins them with `, `, `Dec 22, 7am`. The profile reads both: a date and a time joined by ` at `, else the date and the time either side of the last `, `. The date keeps its year after the day where it is not the year the hook ran in, `Jan 3, 2027 at 9am` or `Jan 3, 2027, 9am`. A time of day alone holds no `, ` and reads as before.

The path not taken: reading the ICU the release runs under. The words are what the hook gets, and the two joins cannot be confused.

### 2. The reading names the reset where the words name none

Where the record names a usage limit and the profile reads no reset in its words, `record_spent` reads the account's readings: the host's reading, where its `usage` names one, and the report its document keeps. Of each window that one of them gives at its limit, 100% used now, with a reset to come, it takes the one that resets latest. It marks the account spent until that reset, naming the window in the mark's `window`. It marks the hour only where no reading gives such a window. A reading ends this pause as it ends one whose reset the words named, since the reset was read.

Status gives the source that holds a spent account. `spent_until` alone where the words named the reset, `spent_window` with the window and the words where the reading named it, and `spent_unread` with the words for the hour.

The path not taken: mapping the limit the words name, `weekly limit`, to a window's name. The host's reading names `7-day` and Claude Code names `seven_day`, and flume defines neither. The window at its limit is the window the limit was hit in, whatever its name. Where two windows are at their limit, the later reset is the one that frees the account.

### 3. The older reading holds until a newer reading of its window

An account room keeps both readings: `reading`, the newer, which status gives and most-left ranks by, and `older`, the other. `past` takes the latest hold of either. An older hold stands unless the newer reading was taken later and gives a window that resets within an hour of the hold's end (`RESET_NEAR`), each such window under the threshold now. This rule matches the one by which a reading ends a spent pause, and it keeps the newer reading as the one that ends a hold reset by hand.

So a full week the host reads holds the account until its reset, though a session's later report gives only `five_hour`, or gives no window. The choice reads `usable` through `short`, so the hold stands for a start from an intent's affinity, for the strategy's choice and for a lost conversation's account.

The path not taken: both readings hold, with nothing that ends a hold. A week reset by hand would then hold the account until its old reset whenever the older reading had it full.

### 4. The agent's record of a failed turn reads it waiting

A turn that fails ends: Claude Code runs StopFailure in place of Stop and waits at its prompt. So the record of a usage limit is the program's own word that its latest turn has ended. `read_spent` takes the agent as quiet where the terminal reads no state, and flume reads it asking no one, running no work of its own and keeping its start's record. A terminal that reads the agent working or asking still holds it, as before.

The record must be of the latest turn. The UserPromptSubmit hook's received ack clears the failure, so a turn that a later prompt began is never read by an earlier failure. The agent seam's `spent` reads the agent's latest turn.

The StopFailure hook asks flume host to settle the place, as the Stop hook does, without waiting on its quiet. So the stage moves at once, with no caller's act and no watch.

The path not taken: ending the spent agent whatever the terminal reads. An agent the terminal reads working may have taken another prompt, and the claim below holds it.

### 5. The stage starts on an account chosen under the room lock

The move is `read_spent`'s as before. It writes the stage waiting for room with flume's words, then the words its start was given and each answer it took, and starts it through `start_stage`, which chooses under the room lock. With no account usable, the stage waits for room, and its want names the pool and the soonest time an account is back, the earliest of each account's spent time and hold.

## Claims

- `an-account-past-its-threshold-takes-no-new-start` holds that an account with a window used to its pool's threshold takes no new start until that window resets. Decision 3 keeps that hold through a newer reading that does not give the window.
- `a-held-seat-takes-no-start-before-the-reset-its-reading-names` holds that flume reads the host's own reading of an account, and that an account held to a reset that its reading or its record names takes no start before it. Decisions 1 to 3 apply it to the words' other join, to words that name no reset and to two readings.
- `an-intents-agents-keep-to-one-account-for-each-program-while-it-is-usable` holds that an affinity holds only while its account is usable. Decision 3 reads the hold through `usable`, as the affinity does.
- `flume-chooses-an-account-at-each-start-under-the-room-lock` bounds decision 5.
- `a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another` holds that the stage goes on under another account. Decision 4 makes that happen where the terminal cannot read the agent.
- `flume-never-ends-an-agent-that-is-not-quiet-unless-forced` holds that an agent whose state flume cannot read is not quiet. Under decision 4, flume reads the state from the agent's own record of its latest turn, which the program wrote as that turn ended. The claim's rule stands, and no new version is proposed.
- `an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started` holds that the reading is the newer of the two. Decision 3 keeps the newer one as the reading and lets the older one hold only what the newer one does not end.

No new claim is proposed. Each decision applies a claim that holds, and what this change builds stays in this change (`boom-holds-an-invariant-or-a-decision-only-where-it-guides-other-work`).

## Risks

- An agent that the terminal cannot read and that took a turn with no prompt after its failure would be ended. Claude Code begins every turn of an agent of flume's with a prompt, which clears the failure.
- A host's reading that is stale and gives a window at 100% holds a spent account to that window's reset, where the words name none. A newer reading of that window under its limit ends the pause, as it ends any pause whose reset was read.
