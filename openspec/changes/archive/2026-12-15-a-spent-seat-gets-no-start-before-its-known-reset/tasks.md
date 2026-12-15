# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The host's reading

- [x] 1.1 The host seam gives `Account::usage`, `HostUsage` and `Host::usage`, and the account's document `AccountSpent::again`, left out while false; a document written before reads with it false (design 2, 3). Check: `devenv shell -- cargo test -p flume-seams round_trip`.
- [x] 1.2 The real host reads the file in its form, `crates/flume/src/host/usage.rs`, and the configuration reads an account's `usage` as written, given as `<set>`, refusing an empty one (design 2). Check: `devenv shell -- cargo test -p flume --lib host::`.
- [x] 1.3 The fake host scripts the host's reading by its path, logging each read (design 2). Check: `devenv shell -- cargo test -p flume-fakes --test fakes the_hosts_reading_by_its_path`.

## 2. The hold

- [x] 2.1 `accounts.rs` holds an account past its threshold until its window's reset, or while a reading with no reset is fresh, and a spent account until its mark's `until`, with no one start; it takes the host's reading where newer, and `ends_pause` ends a spent pause on a newer reading of its window under 100% (design 1, 2, 3). Check: `devenv shell -- cargo test -p flume-core --lib accounts`.
- [x] 2.2 The queue in `room.rs` and `spent_now` in `spent.rs` read each account's reading and its spent time by that rule; `record_spent` marks an account again, `again`, from a start that began after the standing mark (design 3). Check: `sluice exec <base> -- moon run conformance:test`.

## 3. Status

- [x] 3.1 `AccountStatus` gives `usage_unread` and no `spent_due` or `tried_at`, `ReadingStatus::Read` gives `host`, and `Past` no `due`; the person's form gives `from the host's reading` and `the host's reading not read:` (design 4). Check: `devenv shell -- cargo test -p flume --lib commands::print`.

## 4. The cases

- [x] 4.1 The account pools, status and answer cases of `crates/flume-conformance` read the `account-pools` and `place-status` scenarios as this change gives them: no start before a known reset, the hour with no reset read, the host's reading, a reading that ends a spent pause once, and status without a one start. Check: `sluice exec <base> -- moon run conformance:test`.

## 5. The module and the site

- [x] 5.1 The host module declares an account's `usage`, and its threshold's words name no one start (design 2). Check: `sluice exec <base> -- moon run nix:test`.
- [x] 5.2 `site/src/content/docs/guides/agent-settings.md`, `reference/configuration.md` and `reference/state.md` give the host's reading, no start before a known reset, a reading that ends a spent pause, and status's fields. Check: `sluice exec <base> -- moon run site:build`.

## 6. The specs

- [x] 6.1 The deltas of `account-pools`, `place-status`, `store-profile`, `host-module` and `seam-fakes` validate and would archive. Check: `moon run root:changes`.
