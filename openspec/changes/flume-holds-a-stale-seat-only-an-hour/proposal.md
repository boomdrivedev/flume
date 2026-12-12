# Proposal

## Why

On 2026-12-11 flume held the seat cswanberg for three days on one `seven_day` reading of 91%, taken on 2026-12-09: `flume status` gave `seven_day 91% (resets 1797138000) · stale, taken at 1796835428`, with no agent on the seat. The person had reset the seat's weekly window by hand, so it stood at 0% before the reset the reading named. No agent ran there, so no report renewed the reading, and the freed time went unused (signal flume-keeps-a-stale-seat-reading). The person: "We don't want to stop it at over 90% because then we don't get to use the full 100%." and "At any point after it runs out, we need to check to see if it's been reset."

The person accepted both rules in Boom entry 4372: `an-account-past-its-threshold-takes-no-new-start@3e9bab80cd7c` and `a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another@8d3b32964eba`. flume on main still holds a window at its threshold until its reset whatever the reading's age (`holds_until` in `crates/flume-core/src/accounts.rs`), holds a spent account until its reset, and takes 90 where a pool states no threshold.

## What Changes

- **The threshold is 100 where a pool states none.** In code, its comments, status's `status.host.pools[].threshold`, the host module's option, the site and the conformance cases. A pool that states its own keeps it.
- **A reading past its threshold holds its account for an hour.** A window used to its threshold holds the account until its reset or until the reading is one hour old, whichever comes first. Then one start may go to the account. While that start's agent runs and has not reported, the account takes no other start; its report renews the reading, and a reading still past holds the account for the next hour. A window that names no reset holds while the reading is fresh, as today.
- **A spent account is tried again after an hour.** A spent account is skipped until its reset or for one hour from when it was marked, whichever comes first. Then one start may go to it, and no other while that agent runs. That agent's record saying the account is still spent marks it again, from then.
- **One rule decides "held until when"** for the choice, the soonest time a pool gives, a move off an account and status.
- **Status gives each reading's age, and for a held account when its one start is due and when it went,** in the person's form and the JSON form: `reading.age`, `past.due`, `spent_due` and `tried_at`.

## Capabilities

### New Capabilities

### Modified Capabilities

- `account-pools`: the threshold of a pool that states none is 100; a reading past its threshold and a spent mark each hold their account for an hour at most before one start; the soonest time counts that hour; status gives the age and the one start.
- `place-status`: the host's pools give each reading's age, when a held account's one start is due and when it went, and a threshold of 100 for a pool that states none.
- `store-profile`: a pool that states no threshold reads 100.

## Impact

- `crates/flume-core/src/accounts.rs`: `THRESHOLD`, the hour, `Hold`, `past`, `AccountRoom`'s choice, `back` and `reading_status`.
- `crates/flume-core/src/room.rs`: the queue reads each account's spent mark whole and the start of its latest live agent.
- `crates/flume-core/src/spent.rs`: the one start's record of the limit marks the account again.
- `crates/flume-core/src/answer.rs`: `ReadingStatus::Read` gains `age`, `Past` gains `due`, `AccountStatus` gains `spent_due` and `tried_at`.
- `crates/flume/src/commands/print.rs`: the pool's lines.
- `crates/flume/src/host/config.rs`, `crates/flume-seams/src/host.rs`, `nix/modules/options.nix`: the default's words.
- `crates/flume-conformance`: the account pools cases, the status cases and the answer's fields.
- `site/src/content/docs/guides/agent-settings.md` and `site/src/content/docs/reference/state.md`.
- No seam's shape, no profile and no document changes: the account's document keeps its spent time and reading as today.
