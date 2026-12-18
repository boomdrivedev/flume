# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The message

- [x] 1.1 `reset` in `crates/flume/src/profiles/agent/claude/limit.rs` reads a date and a time joined by ` at ` or by `, `, with the year after the day where it is not the hook's year; its unit tests read the brief's weekly words, `Dec 22, 7am (America/New_York)`, to 2026-12-22 at 12:00 UTC, and `Jan 3, 2027, 9am` to its year (design 1). Check: `sluice exec <base> -- cargo test -p flume --lib limit`.

## 2. The hold

- [x] 2.1 `AccountSpent` in `crates/flume-seams/src/store.rs` gains `window`, left out where none, and the round trip reads a document written before as it did. Check: `sluice exec <base> -- cargo test -p flume-seams --lib`.
- [x] 2.2 `record_spent` in `crates/flume-core/src/spent.rs` holds an account whose words name no reset to the latest reset of a window its readings give at its limit, naming it, and marks the hour only where none does; status gives `spent_window` in `crates/flume-core/src/answer.rs` and its line in `crates/flume/src/commands/print.rs` (design 2). Check: `sluice exec <base> -- cargo test -p flume-conformance --test engine -- the_engine_passes_its_scenarios`.
- [x] 2.3 An account room in `crates/flume-core/src/accounts.rs` and `room.rs` keeps its older reading, and `past` holds by it until a newer reading of its window ends the hold (design 3). Check: `sluice exec <base> -- cargo test -p flume-core --lib accounts`.

## 3. The stop

- [x] 3.1 `read_spent` in `crates/flume-core/src/spent.rs` takes an agent whose record names its usage limit as quiet where the terminal reads no state and it asks no one, runs no work of its own and keeps its start's record (design 4). Check: as 2.2.
- [x] 3.2 The StopFailure hook in `crates/flume/src/profiles/agent/claude/hook.rs` asks flume host to settle the place, and the received ack clears the record's failure (`record.rs`); the agent seam's `spent` reads the latest turn (design 4). Check: `sluice exec <base> -- moon run flume:test-files -- --test profiles hooks::`.

## 4. The proofs

- [x] 4.1 The conformance scenarios in `crates/flume-conformance/src/engine/account_pools.rs` force the brief's four cases: a full week the host reads holds the account from the affinity and from the strategy, though a session's later report gives only `five_hour`; words with no reset hold the account to its reading's reset; a weekly limit at the first turn that the terminal cannot read moves at the next settle with no caller's act; and with every account full the stage waits for room naming the soonest reset. Check: as 2.2.

## 5. The guide and the spec

- [x] 5.1 "A spent account" and "The host's reading" in `site/src/content/docs/guides/agent-settings.md`, the hooks table of `site/src/content/docs/guides/claude-code.mdx` and the pools row of `site/src/content/docs/reference/state.md` say what decisions 1 to 4 do. Check: `sluice exec <base> -- moon run site:build`.
- [x] 5.2 The deltas validate. Check: `sluice exec <base> -- moon run root:changes`.
