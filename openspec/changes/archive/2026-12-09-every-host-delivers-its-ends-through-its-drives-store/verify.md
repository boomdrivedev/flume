# Verify: every-host-delivers-its-ends-through-its-drives-store

Checked on 2026-12-09 at
`change/every-host-delivers-its-ends-through-its-drives-store`
6eb07cbb7, cut from
`bolt/flume-delivers-each-end-through-the-drives-store` at dbb463fc7,
which is still the bolt's head on origin. The check covers the change's
proposal, design, three delta specs and tasks, and the four scenarios
of `command-line` and `deliveries` that the binary tests prove.

**The work holds, and the change is archived.** The gate's whole checks
pass at 6eb07cbb7. Every task is done as OpenSpec reads them, and the
change passes the strict check. Every requirement of the three delta
specs is built, and each scenario has a test that asserts its WHEN and
THEN. Each task's own check passes.

## The whole checks

`devenv shell -- sluice exec bolt/flume-delivers-each-end-through-the-drives-store`,
run once with the worktree clean, ran the gate's `#check-static` tasks
that 6eb07cbb7 affects against the bolt at dbb463fc7. It passed all 13
and recorded their results for 6eb07cb:

- `events`: format, lint and `schema-generated`;
- `fakes`, `conformance` and `flume`: format and lint;
- `seams` and `core`: lint;
- `nix:typecheck`;
- `root:format`.

## OpenSpec

- **Tasks.** `openspec instructions apply --change every-host-delivers-its-ends-through-its-drives-store --json`
  gives the state `all_done`: all 12 tasks of the five groups are done,
  and none is open.
- **Validation.** `openspec validate every-host-delivers-its-ends-through-its-drives-store --strict`
  answers "Change 'every-host-delivers-its-ends-through-its-drives-store' is valid".

## Each task's own check

The gate runs no test, so each task's check was run once as the task
names it, after the gate:

| Task | Check | Outcome |
|---|---|---|
| 1.1 | `cargo test -p flume-events the_store_as_the_cloud_speaks_it` | 1 passed |
| 1.2 | `cargo test -p flume-core` | 131 passed |
| 2.1 | `cargo test -p flume-fakes the_fake_drive_store_speaks_the_versions_a_test_gives_it` | 1 passed |
| 2.2 | `cargo test -p flume-conformance --test seams the_fake_drive_store_passes_the_drive_store_scenarios` | 1 passed |
| 2.3 | `cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios` | 1 passed |
| 3.1 | `cargo test -p flume --test profiles the_drive_store_profile_passes_the_drive_store_scenarios` | 1 passed |
| 3.2 | `cargo test -p flume --lib` | 541 passed |
| 4.1 | `cargo test -p flume --test commands a_wait_exits_by_its_outcome` | 1 passed |
| 4.2 | `cargo test -p flume --test commands a_key_confirmed_through_the_binary` | 1 passed |
| 4.3 | `cargo test -p flume --test commands a_readers_place_collected_through_the_binary` | 1 passed |
| 4.4 | `cargo test -p flume --test commands a_read_after_a_position_through_the_binary` | 1 passed |
| 5.1 | `sluice exec bolt/flume-delivers-each-end-through-the-drives-store -- moon run site:build` | 2 tasks completed, 1 from cache |

Each ran under `devenv shell --`.

## Requirements and scenarios

Each test below exists under its name at 6eb07cbb7. Each was matched to
its scenario, and its assertions were read against the scenario's WHEN
and THEN.

| Spec | Requirement | Scenario | Test | Met |
|---|---|---|---|---|
| drive-store-schema | flume-events gives its store as the cloud speaks it | The spoken versions and the maker of a move | `crates/flume-events/tests/schema.rs` `the_store_as_the_cloud_speaks_it`: `SPOKEN` is `[1, 2, 4]`, each one of `VERSIONS`, `DELIVERIES` among them, 3 not, and the maker `v1.MoveMade`'s `by` | yes |
| seam-contracts | The drive store says which versions it speaks | A store as the cloud speaks it | `crates/flume-conformance/src/seams/drive.rs` `a_store_speaks_the_versions_it_was_opened_with`, run over the fake by `the_fake_drive_store_passes_the_drive_store_scenarios`: the store as it opens speaks `[1, 2, 4]`, takes a lone `v4.Delivery`, gives its key among `deliveries(0)`, holds no place, refuses `v3.PlaceLaunched` naming it; opened speaking every version, it speaks all four and takes the launch | yes |
| drive-store-profile | The profile opens a store speaking the versions it is given | A store as the cloud speaks it and a store of every version | `crates/flume/tests/profiles/drive_livestore.rs` `the_drive_store_profile_passes_the_drive_store_scenarios`, which runs the same scenario over a store of `local` opened through `profiles::drive_store` | yes |

The binary tests that come back prove scenarios that stand in the main
specs as they read with version 4 spoken:

| Spec | Scenario | Test in `crates/flume/tests/commands.rs` | Met |
|---|---|---|---|
| command-line | A key confirmed through the binary | `a_key_confirmed_through_the_binary`: the inbox gives each end's key, `over/dropped`'s among them; the first confirm moves `boomdrive`'s position to each, with `at`; the second answers each `before`, not moved, and the same position | yes |
| deliveries | An end confirmed through the binary | the same test: no `deliveries.json` in the state directory, and the next inbox, of the place and of every place, gives nothing | yes |
| command-line | A reader's place collected | `a_readers_place_collected_through_the_binary`: status gives `boomdrive` and `ops` before the drop; the first inbox gives `over/dropped` among the ends, each handed to `boomdrive` by `inbox` and owed to it; the second, with `--confirm`, gives the same keys, each confirmed, and the position stands at the last one's number; a third gives nothing | yes |
| command-line | A read after a position through the binary | `a_read_after_a_position_through_the_binary`: with `runner` named a reader with storage, two `inbox --recipient runner --after 0 --json` runs exit 0 with the same answer, `over/dropped` with its number in `local`'s store, the drive `local` and the last number; status gives no hand-over to `runner` | yes |

`a_wait_exits_by_its_outcome` confirms on receipt again: once construct
delivers, the wait with `--confirm` exits 0 answering the end delivered
with its key, handed to `ops` by `wait` and confirmed by `ops`, and the
next wait reads it with the same key.

The code, read against each requirement:

- **Version 4 spoken.** `flume_events::SPOKEN` is `[1, 2, 4]`, and its
  doc comment and `DELIVERIES`' say the cloud's pin marks 1, 2 and 4
  and not 3. The profile's `SPOKEN`, the fake's default and the seam's
  `speaks` read the list with no code of their own; the doc comments of
  `drive::livestore::SPOKEN` and `EVERY_VERSION` name version 3 as the
  version the cloud does not speak.
- **The check stays.** No `speaks(DELIVERIES)` check of flume-core
  changed (design decision 2). The scenarios that need a store without
  version 4 give their fakes `[1, 2]`: `deliveries.rs`,
  `drive_store.rs` and `end_delivery.rs` of the conformance engine, and
  the core's own.
- **The world.** `world::delivering` is gone, and nothing names it. The
  world's stores speak `SPOKEN`; `a_delivery_not_yet_recorded` moves its
  store to `SPOKEN`. `a_hosts_world` is gone from `resident.rs`, and the
  resident's two tests assert that the world's events hold a version 4
  event before flume host's store takes them.
- **The site.** `reference/state.md` says flume's store speaks versions
  1, 2 and 4 and not 3, so every host records each end's delivery, its
  hand-overs and its confirms. The paragraph that began "Until the
  store of a drive speaks version 4" keeps a store that cannot be read,
  the claims in flume host's memory and no `deliveries.json`. No other
  page says that version 4 is unspoken; `reference/commands.md`'s
  "version 4" is the socket's.

## Outside the change

- **The walkthroughs.** The design's risks name the `check-tools` and
  `check-live` walkthroughs, which read a delivery key through the real
  binary again. A person runs those layers by hand; this check did not
  run them.
- **The deployed cloud.** The design's risk that the deployed cloud lags
  main's pin, refusing an attached drive's version 4 events, is not
  something a check here can see.
