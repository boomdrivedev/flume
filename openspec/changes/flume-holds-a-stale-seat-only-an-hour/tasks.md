# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The reproduction

- [ ] 1.1 The engine scenarios `a_pool_stating_no_threshold`, `a_seat_past_its_threshold_takes_one_start_an_hour_on`, `a_spent_seat_takes_one_start_an_hour_on` and `status_gives_a_holds_age_and_its_one_start` in `crates/flume-conformance/src/engine/account_pools.rs` hold the `account-pools` scenarios "A pool that states no threshold", "One start, then its report", "Tried again after an hour", "A held seat and a spent one" and "The one start out". Each fails on main. Check: `sluice exec <base> -- moon run conformance:test`.
- [ ] 1.2 The test `a_held_seats_age_and_its_one_start_in_the_persons_form` in `crates/flume/src/commands/print.rs` reads the same world in the person's form: the reading's age, each one start's due time, and the one start out. It fails on main. Check: `sluice exec <base> -- moon run flume:test`.

## 2. The hold

- [ ] 2.1 `THRESHOLD` in `crates/flume-core/src/accounts.rs` is 100, and its comments, `Pool`'s in `crates/flume-seams/src/host.rs`, `threshold_of`'s in `crates/flume/src/host/config.rs`, `PoolStatus`'s in `answer.rs` and the host module's option in `nix/modules/options.nix` say so (design 1). Check: `sluice exec <base> -- moon run core:test`.
- [ ] 2.2 `Hold` in `accounts.rs` decides until when a window past its threshold and a spent mark hold their account and when their one start is due; `AccountRoom` keeps its spent mark as a `Hold` and `latest`, the start of its latest live agent, and `short`, `back`, `move_off`, `past` and `reading_status` read it (design 2, 3). Check: `sluice exec <base> -- moon run core:test`.
- [ ] 2.3 The queue in `crates/flume-core/src/room.rs` reads each account's spent mark whole and `latest`, and `take_account` sets `latest` as it counts a start (design 3). Check: as 1.1.
- [ ] 2.4 `record_spent` in `crates/flume-core/src/spent.rs` takes the start's `started_at`, and the one start's record of the limit marks the account again from the clock (design 4). Check: as 1.1.

## 3. Status

- [ ] 3.1 `ReadingStatus::Read` gains `age`, `Past` gains `due`, and `AccountStatus` gains `spent_due` and `tried_at`, each left out where it has none; `host_status` gives them (design 6). Check: as 1.1.
- [ ] 3.2 `pool_lines` and `reading_line` in `crates/flume/src/commands/print.rs` give the age, each one start's due time and the one start out (design 6). Check: as 1.2.

## 4. The cases the rule moves

- [ ] 4.1 The account pools, status and answer cases of `crates/flume-conformance` that read a default of 90, or a hold to the reset whatever the reading's age, read the `account-pools`, `place-status` and `store-profile` scenarios as this change gives them. Check: as 1.1.

## 5. The site

- [ ] 5.1 `site/src/content/docs/guides/agent-settings.md` and `site/src/content/docs/reference/state.md` give the default of 100, the hour, the one start and status's new fields. Check: `sluice exec <base> -- moon run site:build`.
