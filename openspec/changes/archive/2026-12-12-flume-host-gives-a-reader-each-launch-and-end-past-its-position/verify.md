# Verify

The verify stage of `flume-host-gives-a-reader-each-launch-and-end-past-its-position`, on `change/flume-host-gives-a-reader-each-launch-and-end-past-its-position` at `1d6b9f6`, cut from `bolt/flume-gives-a-reader-each-launch-and-end`.

**Verdict: the checks pass and the work holds. The change is ready to archive.**

## The checks

`sluice exec bolt/flume-gives-a-reader-each-launch-and-end` ran once with no command after it. It ran the checks for what the branch changed since `0e0e1f0` on the base and passed all 17 tasks in 2m 25s. sluice recorded the 17 results under their keys for `1d6b9f6`.

| project | tasks |
|---|---|
| `events` | `format`, `lint`, `schema-generated` |
| `seams` | `format`, `lint` |
| `core` | `format`, `lint` |
| `fakes` | `format`, `lint` |
| `conformance` | `format`, `lint`, `calls` (1 passed) |
| `flume` | `format`, `lint`, `calls` (2 passed) |
| `nix` | `typecheck` |
| `root` | `format` |

The gate ran no other test, and the site's page has no `check-static` task (`no-task-reads-markdown`). The task checks that `tasks.md` names were the apply stage's to run. This stage ran none of them.

## OpenSpec

- `openspec instructions apply --change flume-host-gives-a-reader-each-launch-and-end-past-its-position --json` gives `"state": "all_done"`, with all 10 tasks done: 1.1, 2.1, 3.1, 3.2, 4.1 to 4.4, and 5.1.
- `openspec validate flume-host-gives-a-reader-each-launch-and-end-past-its-position --strict` gives `Change 'flume-host-gives-a-reader-each-launch-and-end-past-its-position' is valid`.

## The specs against the work

Each requirement and each scenario of the four delta specs has code that gives it and a test that asserts it.

### drive-stores

**flume host gives a reader each launch and end past a number.**

- `Engine::launches` (`crates/flume-core/src/launches.rs`) reads the drive's store once through `DriveStore::launches(after)`. It gives `Answer::Launches { drive, after, launches, last }`, with `last` the last number read, or `after` where it read none. It takes no claim and commits nothing.
- **Read twice.** `launches: read_twice` (`crates/flume-conformance/src/engine/launches.rs`) gives:
  - A's launch with its kind, branch and base.
  - A's end `dropped` with no commit, each with the fake store's number.
  - No run and no delivery, while the store holds a `v1.StageStarted` and a `v4.Delivery`.
  - The end's number as `last`.
  - On the second read, B's launch alone.
  - The store's count of commits unchanged across each read.
- **Another writer's launch, and the host's own before it settles.** `launches: another_writers_launch_and_the_hosts_own_before_it_settles` gives the other host's launch alone while settling is held, and then both, the host's own numbered after it.
- **Nothing past the number.** `launches: nothing_past_the_number` gives none, with `last` equal to the number given.

**A read of launches and ends names its drive.**

- `Engine::reader_drive` (`crates/flume-core/src/wait.rs`) is shared with `read_after`, so the two reads name their drive alike.
- **Two drives.** `launches: two_drives` gives:
  - A refusal naming `--drive`, `local` and `drv-east`.
  - The attached drive's launch, with `drv-east` named as the drive read.
- **A store that cannot be read.** `launches: a_store_that_cannot_be_read` gives a refusal naming why and the drive, and no commit.

The test `flume_host_gives_each_launch_and_end_past_a_number` (`crates/flume-conformance/tests/engine.rs`) runs the five scenarios. `suite::every` lists them for the clause coverage.

### seam-contracts

**The drive store gives its launch and end events after a number.**

- `DriveStore::launches(after) -> Result<Vec<NumberedEvent>, String>` (`crates/flume-seams/src/drive.rs`) has no default, and `LAUNCH_AND_END_EVENTS` names `v1.PlaceLaunched`, `v3.PlaceLaunched` and `v1.PlaceEnded`.
- Each store gives it:
  - `FakeDriveStore` and `Unopened`.
  - The LiveStore profile.
  - `Moving` forwards it and `Shut` refuses it.
  - The resident's test doubles.
  - `SocketDrive`, which asks flume host.
  - The seam's `Bare`.
- **Over the fake and the profile.** The drive store scenario `launch_and_end_events_after_a_number` (`crates/flume-conformance/src/seams/drive.rs`) commits a launch, a run's start, a `v4.Delivery`, the end and a `v3.PlaceLaunched`. The read after 0 gives the two launches and the end in that order with rising numbers. The read after the end's number gives the second launch alone. The fake and the profile both run it (`the_drive_store_profile_passes_the_drive_store_scenarios`).
- **Through flume host's socket.** `a_launches_ask_gives_the_stores_launch_and_end_events` (`crates/flume/src/served.rs`) commits a launch and an end through the socket. It checks that:
  - `launches` after 0 gives both lines, with the numbers the open store gave.
  - After the launch's number, the ask gives the end alone.
  - Each line reads back through `event_of` as the store gave it.
  - A drive flume host does not serve is refused with an `error`.
  - The lead runs 0 times.

  `PROTOCOL` stays at 4, and its comment and the module's doc name the ask.

### drive-store-profile

**The profile reads its launch and end events in its settled order.**

- `LiveStoreDrive::launches` reads through `logged_after(&LAUNCH_AND_END_EVENTS, after, true)`, the query that `logged` reads with:
  - `since` is the number given.
  - `until` is the upstream head where the store has a backend.
  - `client_ids` is none.
  - The batch is whole.
  - Each event is numbered by its `seq_num.global`.
- **Launch and end events of a store of local**, and **Read again after an opening.** `the_profile_reads_its_launch_and_end_events_after_a_number` (`crates/flume/tests/profiles/drive_livestore.rs`) commits a `v1.PlaceLaunched`, a `v4.Delivery`, the end and a `v3.PlaceLaunched`. It checks that:
  - The read after 0 gives the three, numbered and rising, with no delivery.
  - The read after the end's number gives the `v3.PlaceLaunched` alone.
  - Once the store is shut and opened again, the read after 0 gives the same three with the same numbers.

### command-line

**launches reads past a reader's position.**

- `Command::Launches` (`crates/flume/src/commands/mod.rs`) requires `--after <NUMBER>`, takes `--drive <DRIVE>`, and answers `Engine::launches`. Its help says that it reads past a reader's own position in a drive's store, and that it records nothing.
- `print.rs` gives the text form, with a line that says when nothing lies past the number. `FIELDS` and the written answers in `crates/flume-conformance/src/engine/answers.rs` list the JSON form's fields.
- **A read of launches and ends through the binary.** `a_read_of_launches_and_ends_through_the_binary` (`crates/flume/tests/commands.rs`) launches a fix and drops it, then runs `flume launches --after 0 --json` twice. Each answer gives:
  - The drive `local`.
  - The fix's launch with its kind, branch and base.
  - Its end `dropped` with `commit` null, each with the store's number.
  - The end's number as `last`.

  The second answer equals the first.
- **The help, and no --after.** `launches_help_names_after_and_drive` checks that:
  - The help names `--after <NUMBER>` and `--drive <DRIVE>` and says "It records nothing".
  - `flume launches --json` with no `--after` exits non-zero, names `--after`, and gives no `launches` answer.

### The site

`site/src/content/docs/reference/commands.md` gives `flume launches`:

- A row in the commands table, beside `flume inbox`.
- A place among the commands that only read.
- A section of its own with its flags, its JSON form, the text form, `last` for the reader to save with its drive, and that it records nothing.

## Findings

None. The work meets each task, requirement and scenario of the change.
