# Proposal

## Why

On chuck-herdr-alpha, flume 0.51.1, at 1797026507, `flume status` gave a client's pool's seat weyland-chuck as `seven_day 91% (resets 1797019200) · stale, taken at 1797010149`, and weyland-alex the same, though their `seven_day` window had reset at 1797019200. The client's ops agent read that as the pool keeping both seats out. It does not: `used_now` in `crates/flume-core/src/accounts.rs` reads a window whose reset has passed as nothing used, so `holds_until` and `past` hold neither seat, and a most-left pool ranks each stale reading with the accounts that have none (`an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started`, `an-account-past-its-threshold-takes-no-new-start`). Status alone gives the window at its last reading: `reading_status` puts the window's `used` as the reading holds it, and the person's form prints that with "resets" and a time already past. This is signal 2026-12-11-boomdrive-design-c6873a7b/01.

## What Changes

- **Status gives a window whose reset has passed as reset.** Where a window's reset has passed at status's clock, the person's form gives the window as reset at that time, with no reading since, and not its old use: `seven_day reset at 1797019200, no reading since`.
- **The JSON form gives it the same.** Each window of `status.host.pools[].accounts[].reading.windows[]` gains `reset`, `true` where the window's reset has passed, beside `used`, `resets_at` and `past`. Its `used` is then 0, the use the choice reads, and its `resets_at` is when it reset. A window whose reset has not passed gives no `reset` and reads as before.
- **One rule decides it.** Status reads the window's use and whether it reset through the same `used_now` that the choice, the threshold and most-left read. No second rule.

## Capabilities

### New Capabilities

### Modified Capabilities

- `account-pools`: a requirement that status gives a window past its reset as reset at that time with no reading since, `used` 0 and `reset` true in the JSON form.

## Impact

- `crates/flume-core/src/accounts.rs`: `used_now` and `reading_status`.
- `crates/flume-core/src/answer.rs`: `WindowStatus` gains `reset`.
- `crates/flume/src/commands/print.rs`: `reading_line`.
- `crates/flume-conformance/src/engine/account_pools.rs`: the scenario of a window past its reset reads status's answer in its JSON form; `print.rs` reads the same answer in the person's form. Each fails on main.
- `site/src/content/docs/guides/agent-settings.md` and `site/src/content/docs/reference/state.md`: the person's and the JSON forms.
- No seam, no profile and no document changes. A reading as the account's document holds it is unchanged.
