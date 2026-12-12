# Design

## Context

An account's reading is the windows its program last reported in a session flume started (`an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started`). Nothing else renews it: flume asks no program, no maker and no host's file. So an account flume holds runs no agent, and its reading never changes. On main, `holds_until` in `accounts.rs` holds a window used to its threshold until its reset "whatever the reading's age", and the queue in `room.rs` holds a spent account until its `until`. A seat whose window fell before its reset, as when the person resets a weekly window by hand, stays held to the old reset.

The accepted rules: `an-account-past-its-threshold-takes-no-new-start@3e9bab80cd7c` holds the account until the window resets or until its reading is one hour old, then lets one start go, whose report renews the reading; one hundred percent where the pool states no threshold. `a-spent-account-is-skipped-until-its-reset-and-its-stage-goes-on-under-another@8d3b32964eba` lets one start go to a spent account once it has been spent for an hour, whose record says whether it is still spent. Both keep `flume-chooses-an-account-at-each-start-under-the-room-lock`: one start, never two, takes the hour.

The landed fix `status-shows-a-reset-window-as-reset` made `used_now` the one rule for a window's use, read by the choice and by status alike. This change keeps that shape for the hold: one rule, read by the choice, the soonest time, a move and status.

Where a reading is printed: the pool's lines in `print.rs` (`pool_lines`, `reading_line`), from `host_status` in `room.rs`. A place's status gives its moves, which keep the window and the reset they were made at; it gives no reading. flume has no doctor. The family: crew's subscription page reads the host's own usage files, not flume's readings, and holds nothing; no other tool of the family holds an account, so no rule is shared.

## Decisions

### 1. The threshold is 100 where a pool states none

`THRESHOLD` in `accounts.rs` is 100, and every comment, the host module's option and the site say so. `PoolStatus`'s serde default reads it. A pool that states its own keeps it; swancloud's pools state 90 and are left to their owner.

### 2. One `Hold` decides "held until when"

`Hold { until, due }` in `accounts.rs`: the time the hold ends, and the time its one start is due, an hour after its mark, where that comes before `until`. `Hold::of(mark, until)` builds it; the mark is a reading's `taken_at`, capped at the host's clock as today, or a spent mark's `recorded_at`.

- A window used to its threshold with a reset holds until that reset, its one start due an hour after the reading was taken.
- A window that names no reset holds until the reading stops being fresh, fifteen minutes on, and has no one start: the hour never comes first.
- A spent account holds until its `until`, its one start due an hour after flume marked it. A spent hour with no reset read ends when its one start would be due, so it has none.

A hold holds at `now` while `now` is before its end and either its one start is not due, or that start is out (decision 3). Each reader asks it: `AccountRoom::short` for the choice, `back` for the pool's soonest time, `move_off` for a move, and `host_status` for status.

`Past` names the window that holds latest, as today, with its reset as `until` and its one start's `due`. A move off an account past its threshold keeps the window and its reset, so a move reads as it did.

The path not taken: `until` as the earlier of the reset and the hour. Status would give the account held until the hour, then held until the reset once its one start is out, and a move would name the hour as the window's end.

### 3. The one start is the latest live start at or after the due time

The queue already walks every place's live starts under the room lock to count each account's agents. It now keeps, beside the count, when the latest of them started: `AccountRoom::latest`. A hold whose one start is due holds again while `latest` is at or after the due time: that start is the one start, and its agent runs and has not renewed the hold. `Queue::take_account` sets `latest` to the clock as it counts the start, so a second waiting stage in the same pass sees the start out. Each flume process reads the same documents under the room lock, and a start is written live under that lock, so two processes never both take the hour.

The renewal ends it. The one start's report takes a reading later than the start, so the reading's next due time is after it, and the start counts as no one start of the new reading: a reading under the threshold frees the account, and one still past holds it for the next hour. Its record of the limit marks the account spent again from then (decision 4).

The path not taken: a key in the account's document marking the one start. It changes the store profile's document, its round trip and its two writers, and it outlives an agent that ends without a report, so a second rule would have to clear it.

### 4. A spent account's one start marks it again

`record_spent` takes the start's `started_at`. A record of the limit from a start that began at or after the standing mark's due time is the one start's: it marks the account again from the clock, until the reset it names, or the standing one where it names none. A record from an earlier start keeps today's rules: a later reset lengthens the mark, and the same limit read again changes nothing. A settle that reads the one start's record again finds a mark newer than the start and changes nothing.

The path not taken: clearing the mark when the one start's record shows no limit. A record shows no limit before its first turn as well as after it, so a start that has not yet run would free the account to every start at once.

### 5. A one start that ends without a renewal

Its start is read ended and is no longer live, so `latest` drops below the due time, and the account's one start is due again: the next start may take it, one at a time. It is not a loop of starts: each is a stage's real work, one at a time, and a seat still at its limit stops it at once, its record marking the account spent for another hour, or its report holding it for another hour. It is not held forever: nothing outlives the agent. A spent account whose one start runs without reaching the limit stays marked to its reset, taking one start at a time until then (`A reading never shortens or lengthens a spent account's pause`).

### 6. Status

The JSON form gains, each left out where it has none:

- `reading.age`: the reading's age in seconds at the host's clock, from `taken_at` capped at the clock.
- `past.due`: when the one start of what holds the account past its threshold is due.
- `spent_due`: when a spent account's one start is due.
- `tried_at`: when that one start went, while its agent runs and has renewed nothing.

The person's form gives the age after `taken at`, as `20m ago`; `, its one start due at <time>` after a `past its threshold` line and after `spent until`; and a line `one start out since <time>: it takes no other until that agent reports or ends`.

## Risks

- An account at its limit whose agents all stop quiet at once takes, an hour on, one start whose turn fails at once. That is the hour's price, the one try the rules ask.
- A seat whose one start runs long holds every other start until it reports; Claude Code reports on its first turn, so the hold lasts one turn.
- A spent account freed by hand stays at one start at a time until its marked reset (decision 5). Clearing it needs a record that shows a turn ran without the limit, which no profile gives today.
