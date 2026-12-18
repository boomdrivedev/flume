# Proposal

## Why

boomdrive-ops found this on 2026-12-18, on flume 0.55.0. Three fixes made their first start on a seat whose week was used up. Each stalled on "You've hit your weekly limit" until ops restarted it on admin: 5755 and 5773 on amadden, which resets 22 Dec, and `fix--a-place-runs-one-stage-at-a-time` on cswanberg, which resets 20 Dec. flume picked each from the intent's affinity for `claude` or from the strategy. Status gave "spent an hour: no reset read in …". So flume read no reset in the weekly words, held the seat for one hour, and then started on it again.

The host that ran `fix--a-place-runs-one-stage-at-a-time` shows a second fault. There the words named their reset in the form flume reads, and flume recorded cswanberg spent until 20 Dec. But its log has `flume cannot read the agent's state … it is not quiet, so its stage is not read stuck` at the second the account was recorded spent. herdr gives no state for Claude Code at its usage limit. flume moves a spent agent's stage only once the agent is quiet, so the stage waited on a person. `fix--main--staging-stripe-is-the-standard-accounts-test-mode` stalled the same way on amadden.

Main has four faults:

1. **A date and a time joined by a comma read as no reset.** The profile reads `Nov 8 at 12am`, the join the pinned release writes under its own ICU. A release that runs under another ICU writes `Dec 22, 7am`. flume reads no reset there and holds the account for one hour.
2. **Words that name no reset hold the account for one hour, though its reading names the reset.** The host's reading, or the failing turn's own report, gives the window at 100% and its reset.
3. **A newer reading drops an older reading's hold.** The account's reading is the newer of its sessions' report and the host's reading. A newer report that does not give the full window, or that gives no window at all, leaves the account usable though the older reading holds it to a reset days away.
4. **A spent agent that the terminal cannot read is never moved.** Its own record says its turn failed at the limit, and so its turn has ended. flume still waits for the terminal to read it quiet.

## What Changes

- **The message.** The Claude Code profile reads the reset from a date and a time joined by ` at ` or by `, `, with the year after the day where it is not the hook's year.
- **The hold where the words name no reset.** flume holds the account to the latest reset of a window that the account's reading gives at its limit, the host's reading or its sessions' report, and names that window. It holds the account for one hour only where neither the words nor the reading names a reset. Status says which source held it.
- **Both readings hold.** The older of the account's two readings still holds the account past its threshold until the newer gives a window of that reset under the threshold. This holds for a start from an intent's affinity as for the strategy's.
- **The stop.** A spent agent's own record of its failed turn reads it waiting where the terminal reads no state. So the next settle ends it and starts its stage on a usable account of the pool, chosen under the room lock, or the stage waits for room naming the soonest reset. The StopFailure hook asks flume host for that settle at once. The next prompt the agent takes clears the record of the failure, so only the agent's latest turn is read.

## Capabilities

### New Capabilities

### Modified Capabilities

- `agent-profile`: the Claude Code profile reads a date and a time joined by `, `.
- `account-pools`: a spent account is held to its reading's reset where its words name none; an older reading holds until a newer reading of its window ends the hold; a spent agent whose terminal reads no state is moved by its own record.
- `claude-code-plugin`: StopFailure asks flume host to settle, and UserPromptSubmit clears the record of a failed turn.
- `place-status`: status gives the window of the reading that holds an account spent where its words named no reset.
- `seam-contracts`: the agent seam's `spent` reads the agent's latest turn.

## Impact

- `crates/flume/src/profiles/agent/claude/limit.rs`: the comma join.
- `crates/flume/src/profiles/agent/claude/hook.rs` and `record.rs`: StopFailure's settle, and the failure cleared at the received ack.
- `crates/flume-seams/src/store.rs`: `AccountSpent` gains `window`, left out where none, so a document written before reads as it did.
- `crates/flume-core/src/spent.rs`: the reset from the reading in `record_spent`, and the move by the record in `read_spent`.
- `crates/flume-core/src/accounts.rs` and `room.rs`: an account room keeps its older reading, and `past` reads both.
- `crates/flume-core/src/answer.rs` and `crates/flume/src/commands/print.rs`: `spent_window` in status.
- `crates/flume-conformance/src/engine/account_pools.rs`: the four proofs as scenarios.
- `site/src/content/docs/guides/agent-settings.md`, `guides/claude-code.mdx` and `reference/state.md`: a spent account, the hooks and status.
