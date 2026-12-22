# Design

## Context

See proposal.md for why. The design rests on these claims in Boom:

- `a-stream-may-hold-its-own-threshold-below-its-pools`: the decision this change builds.
- `an-account-past-its-threshold-takes-no-new-start`: how a reading holds an account past a threshold, and that running agents go on.
- `each-place-runs-in-one-stream-that-the-host-declares` and `how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it`: a stream's settings, and the queue that keeps to them.
- `flume-chooses-an-account-at-each-start-under-the-room-lock`: what makes an account usable, the strategies, the wait and its soonest time.
- `an-intents-agents-keep-to-one-account-for-each-program-while-it-is-usable`: the affinity moves off an account that is not usable.
- `accounts-exist-only-in-the-hosts-pools-and-no-kind-names-one` and `an-accounts-reading-is-what-its-program-last-reported-in-a-session-flume-started`: an account's reading is kept in its own document, one per account, whatever stream reads it.
- `the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it`: the keys the local layer sets.
- `status-reads-each-fact-where-it-lives-and-changes-nothing`: status reads the configuration and the account's document, and writes nothing.
- `a-code-comment-says-its-point-or-names-a-claim`: each new function names the claim it keeps.

Today the queue, built under the room lock in `crates/flume-core/src/room.rs`, reads each pool once into a `PoolRoom` whose every `AccountRoom` carries the pool's threshold, 90 where the pool states none. `AccountRoom::past`, `short`, `usable` and `back` read that threshold through `holds_until` in `crates/flume-core/src/accounts.rs`. Every stream on a pool reads the same `PoolRoom`: `Queue::pool_of(stream)` names the pool, and `queue.pools.get(pool)` is what the choice of an account (`choose_account`), a stage's want (`Queue::wants`), the order stages start in (`Queue::must_wait`), the start (`start.rs`), the acts (`acts.rs`), a stage's move (`stage_moved`) and `flume prompt`'s preview read. The host's configuration reaches the core through the `Host` seam (`crates/flume-seams/src/host.rs`), its `Stream` read from `[streams.<stream>]` by `HostConfig` in `crates/flume/src/host/config.rs` and by the fake host in `flume-fakes`. No profile is touched: no tool is reached.

## Goals / Non-Goals

**Goals:**

- One rule decides when a threshold holds an account, read at the pool's threshold for the pool and at the lower of the pool's and the stream's for each start of a stream.
- Each place that reads a stream's pool for a start reads it through the stream.

**Non-Goals:**

- A threshold for a label, a kind or an intent. The decision gives a stream one.
- Setting the VPP stream of a client's machine. That is the host's configuration.
- A second reading of a window: an account keeps one reading, read by every stream.

## Decisions

### 1. The key, in the managed layer alone

`Stream` in the `Host` seam gains `threshold: Option<u32>`, serialized only where it is set. `HostConfig`'s stream reader adds `threshold` to the stream's keys and reads it with `threshold_of`, the reader of a pool's threshold, so the two refuse in the same words: `[streams.<stream>] threshold is not a whole percentage from 1 to 100`. The fake host carries it as the real one does.

`LOCAL_KEYS` does not change. The claim `the-hosts-configuration-is-a-managed-layer-with-a-local-layer-over-it` names what the local layer sets, and leaves the pools and every other key to the managed layer. A stream's threshold limits what the pool's accounts give, as the pool's own threshold does, so it is the managed layer's. A local file that sets it is not taken, and status names `streams.<stream>.threshold`, as for any key outside that list.

The path not taken: the local layer sets it, as it sets a stream's bound. That needs a new version of the claim, and the decision does not ask for it.

### 2. One rule holds an account past either threshold

The stream's threshold holds an account through the same `holds_until` and `past` as the pool's. Whatever holds an account past its pool's threshold also holds it past the stream's, read at the stream's percentage: a window whose reset has not passed, a window that names no reset while the reading is fresh, and whatever later rule the claim gives. A window past its reset reads as nothing used, for both.

The path not taken: a check of its own for the stream's threshold in the choice. It would be a second rule, and the next change to the pool's rule would leave the stream's behind.

### 3. The queue reads a stream's pool through the stream

`StreamRoom` gains `threshold`, taken from the stream as `StreamRoom::of` reads it. The queue gains one way to read a stream's pool, `Queue::stream_pool(stream)`, which gives the pool's name and its room as the stream reads it: the pool's `PoolRoom` as it stands where the stream states no threshold or one at or above the pool's; otherwise a copy whose every account's threshold is the stream's. `Queue::stream_account(stream, pool, name)` gives one account the same way. A pool holds a few accounts, so the copy is cheap, and it is made only where a stream states a lower threshold.

Every reading of a stage's pool for a start goes through them: `choose_account`, `Queue::wants`, `Queue::runs`, `Queue::must_wait`'s reading of whether another stage could start now, the start and the acts, `stage_moved`, and the preview's choice. `Queue::take_account` still counts each start on the pool's own `PoolRoom`, so a start of one stream counts toward the account's bound for every stream. `queue.pools` stays the pool's own room, which status's pools read.

So a stage of `vpp` held by its threshold has `RoomWanted::Pool` as its want, with the soonest time counting the end of the stream's hold through `AccountRoom::back`. It is not a stage that could start now, so it holds back no stage of `weyland` behind it. An intent's affinity whose account the stream holds is not usable, so the strategy chooses and the move is written as off an account past its threshold, with the window and its end, as today. No running agent is read again, so none is ended or moved.

The path not taken: `AccountRoom` keeping both thresholds and each caller passing the stream's. Every caller of `usable`, `short`, `past`, `back` and `move_off` would have to pass it, and one that forgot would read the pool's alone.

### 4. A stream's threshold at or above its pool's

A threshold from 1 to 100 is read whatever the pool's is, as the decision gives it. At or above the pool's it holds nothing the pool's does not, and status still gives it. A stream with a threshold and no pool reads it and holds nothing by it.

The path not taken: refusing a stream's threshold at or above its pool's. The two are set apart: the stream's pool may be the host's, which another edit changes, so a configuration read today would be refused by an edit to another table.

### 5. A move off the stream's threshold

The move is written as any move off a threshold, `why: threshold`, with the window and until when. The `MoveWhy` of the held state does not change, so a place's history reads as it does today.

The path not taken: a `why` of its own for the stream's threshold. It changes the held state's form for a word the stream's part of status already gives: the stream's threshold, and each account past it with its window.

### 6. Status

`StreamStatus` in `crates/flume-core/src/answer.rs` gains `pool`, the pool its agents take their accounts from, its own or the host's as `Queue::pool_of` names it, left out where neither names one; `threshold`, left out where the stream states none; and `past`, each account of its pool past the stream's threshold with `account`, `window` and `until`, left out where none is. `past` is read at the stream's threshold alone, so an account past the pool's threshold and not the stream's is given under its pool only. The pools' part of status does not change.

The path not taken for `pool`: the person's form reading the stream's pool from the configuration's values. It would resolve a stream's pool a second time, outside the core, and the next change to how a stream's pool is named would leave it behind.

The person's form, in `crates/flume/src/commands/print.rs`, gives under the stream's lines, after its display and before its labels:

```
    threshold 60% on the pool weyland
      work-1 past it in five_hour until 61200
```

and, for a stream with a threshold and no pool, `    threshold 60%, its agents under no account`.

### 7. The host module

`nix/modules/options.nix` declares a stream's `threshold` as a pool's is, `types.ints.between 1 100`, its description saying what it counts, its range and that the pool's alone holds where it is unset. `every-key.nix` sets it on `work`, `every-key.toml` is rendered again, and `the_modules_files_read_whole` reads it.

## Risks / Trade-offs

- [A stream with a low threshold waits while its pool's seats are busy, and its work moves slowly] → The decision accepts it. Status gives the stream's held accounts and the pool's soonest time, so a person sees why.
- [The bolt takes main in, where `an-account-past-its-threshold-takes-no-new-start` holds an account only until its reading is one hour old, and gives that account one start] → Decision 2 reads the stream's threshold through the same rule, so it takes the hour too. The one start is the account's, so whichever stream starts first takes it, and its report renews the reading for every stream.
- [A stage of another stream on the same pool runs the window up past the stream's threshold] → That is the decision: the stream's threshold holds its own starts, and the pool's threshold holds everyone's.
