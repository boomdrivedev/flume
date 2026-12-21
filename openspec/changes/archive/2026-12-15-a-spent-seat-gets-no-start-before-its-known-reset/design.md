# Design

## Context

The claims that decide this change, in their proposed versions, caused by `a-held-seat-takes-no-start-before-the-reset-its-reading-names@981bd0d8b77f`:

- `an-account-past-its-threshold-takes-no-new-start@2b365a0d0b06`: an account with a window used to its threshold takes no new start until that window resets; no start an hour on.
- `a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another@96fb0fe5e254`: a spent account takes no start before the reset its record names, or for an hour where it names none; a later reading of the window of that reset under 100% ends the pause, once.
- `an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started@35b34fd537e0` and the term `reading@3ef64e2b2484`: an account's reading is its sessions' report, or the host's own reading in the file its `usage` names, where that is newer.

This change departs from the accepted versions of those claims (`@3e9bab80cd7c`, `@8d3b32964eba`, `@56ce1d63c2c6`, `reading@154ba3d9ebb1`) and from the path `a-person-ends-a-seats-hold-after-resetting-its-window` did not take, as the decision says why: a start was the one way to read a held account, and it cost a place each hour. Each holds until the person accepts or rejects the batch.

It keeps `flume-chooses-an-account-at-each-start-under-the-room-lock` (the choice reads every hold under the lock), `accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one` (an account's `usage` is the host's configuration's), `the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it` (status gives `usage` as `<set>`), `status-reads-each-fact-where-it-lives-and-changes-nothing` (status reads the host's file and writes nothing), and `code-outside-a-profile-names-no-tool` (the host seam reads a JSON file; no tool is named).

The family: no other tool holds an account. The host's usage reader is the host's configurer's, outside flume (flume's design stops at its host configuration); flume defines the file's form and reads it through its host seam.

## Decisions

### 1. A hold is a time

A reading past its threshold holds its account until its window's reset, or, for a window with no reset, until the reading stops being fresh. A spent mark holds its account until its `until`. With no one start, `Hold { until, due }`, `TRIED_AFTER`, `AccountRoom::latest` and `tried` go: `AccountRoom::spent` is the time the mark holds the account until, and `Past` is its window and `until`. `short`, `back`, `move_off` and status read the same two times.

The path not taken: keeping the one start where the host's configuration names no `usage`. The decision gives a reset by hand on such a host to a session's report or the person's word (`a-person-ends-a-seats-hold-after-resetting-its-window`), so no host loses a start an hour to an account at its limit.

### 2. The host's reading is read at each choice and never kept

`Account::usage` is the path as the configuration wrote it. The engine reads it at each choice and each status, `~` and `$VAR` read against the login environment as `env` is, and asks `Host::usage`, which the real host answers from the file (`crates/flume/src/host/usage.rs`, the form an earlier release read) and the fake host from its script. The queue takes the host's reading where its `read_at` is later than the document's `taken_at`: `Reading::Host`, with no agent. Nothing of it is written: the document keeps its session's reading, and a session's report later than the host's takes over again.

The path not taken: writing the host's reading into the account's document. It would make flume the writer of a reading it did not take, and the document would no longer say which session reported.

### 3. A newer reading ends a spent pause, once

`ends_pause` reads a spent mark whose reset was read and that is not `again`, and a reading taken after the mark's `recorded_at`. The windows of the reading that reset within `RESET_NEAR`, an hour, of the mark's `until` are the window of the limit: the record names the reset to the minute or the hour, the reading to the second. Where there is one or more and each reads under 100%, the pause ends: the queue reads the account unspent, and so does `spent_now`.

`record_spent` reads a record from a start that began after the standing mark's `recorded_at` as one that a reading let through: it marks the account again from the clock, until the reset it names or the one that stands, with `again`. No reading ends an `again` pause, so a host's reading that misses the window of a limit, such as a limit of one model, costs one start, not one each time the host reads.

The path not taken: a reading under 100% in every window ending any pause. A host's reading that gives no window of the limit would free the account at each read, and each start would stop at the limit again.

### 4. Status

`AccountStatus` loses `spent_due` and `tried_at`, and `Past` its `due`. `ReadingStatus::Read` gains `host`, true for the host's reading, its `agent` then left out; `AccountStatus` gains `usage_unread`, the host's words for a file not read, naming no path. The person's form gives `from the host's reading`, `the host's reading not read:` and the hold's time alone.
