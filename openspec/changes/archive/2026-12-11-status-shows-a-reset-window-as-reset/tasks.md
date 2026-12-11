# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The reproduction

- [x] 1.1 The engine scenario `a_window_past_its_reset` in `crates/flume-conformance/src/engine/account_pools.rs` holds the `account-pools` scenarios "A window past its reset" and "A window reset since its reading": work-1 takes the start, and status's JSON form gives the `seven_day` window `used` 0, its `resets_at` and `reset` true, and the `five_hour` window as the reading gives it. Before 2.1 it fails on the `seven_day` window's `used` 91 and no `reset`. Check: `sluice exec <base> -- moon run conformance:test`.
- [x] 1.2 The test `a_window_past_its_reset_in_the_persons_form` in `crates/flume/src/commands/print.rs` reads the same answer in the person's form: `seven_day reset at <its reset>, no reading since`, and `five_hour 42% (resets <its reset>)`. Before 2.2 it fails on `seven_day 91% (resets <its reset>)`. Check: `sluice exec <base> -- moon run flume:test`.

## 2. Status

- [x] 2.1 `reset_passed` in `crates/flume-core/src/accounts.rs` decides whether a window's reset has passed, and `used_now` reads through it; `reading_status` gives each window `used_now` and `reset`, and `WindowStatus` in `answer.rs` carries `reset`, serialized only while true (design 1, 2). Check: `sluice exec <base> -- moon run core:test`, then as 1.1.
- [x] 2.2 `reading_line` in `crates/flume/src/commands/print.rs` prints a reset window as reset at its time with no reading since (design 3). Check: as 1.2.
- [x] 2.3 The site's guide and state reference give the reset window in the person's form and `reset` in the JSON form. Check: `sluice exec <base> -- moon run site:build`.
