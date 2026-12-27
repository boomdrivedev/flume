# Proposal

## Why

flume's look at one place costs more with each other place on the computer. One settle of one place reads and checks the whole history of every place again, up to 24 times for a place that waits. It also asks the terminal about each place on the same base, and asks the merge queue about a place that has nothing submitted. The accepted rule is that a settle reads only the places where something is pending (`a-settle-reads-only-the-places-where-something-is-pending@a367cdbfc901`).

The history also grows with each restart of a stage: over nine retried starts of one stage, each took longer than the last, from 24 to 57 seconds.

## What Changes

- **flume host keeps the checked events of each store while the store is open.** Every settle and every other read shares them, and each read adds the new events alone.
- **It keeps only the events that have their place for good:** those up to the head that the store's object confirmed. It reads that border first and then the rows, and it reads the events after the border anew each time. The border is a number of the store's log. In a store with no cloud, every event has its place at once.
- **A base's count takes each agent's last known state.** A settle asks the terminal about its own place's agent alone, and once.
- **A place with nothing submitted asks the merge queue nothing.** A place that has something submitted takes its state from what flume host hears by its one subscription. A settle asks for a base's records only where they moved, and asks the inbox only where an outcome can wait there.
- **A place's state still comes from its events by the one function,** and each answer stays the same.
- **Three proofs join the checks.** One counts the reads and the asks of one settle, with 20 places and with 200, of a base place too. One counts the old rows that each of nine restarts of one stage reads: none, at the ninth as at the first. The last compares each read with a read from nothing, in a store that syncs with a cloud that puts another computer's event before ours.

One time changes: a landing that a hand made outside flume, of a place with nothing submitted, in a repository that flume host does not follow. flume reads it at the place's submit or at a settle that names no place.

The code begins once weir's main holds the change `weir-builds-each-checker-of-an-events-form-once`, since both change how events are read.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store-profile`: the profile keeps the checked events that have their place for good, and answers each read from them and the events after them.
- `settling`: what one settle reads and asks, and that this is the same with any number of other places.
- `stage-runs`: a base's count takes each other agent's last known state.
- `merge-queue-profile`: the sluice profile answers a settle from the overview that its subscription heard.
- `seam-contracts`: the merge queue seam gives what was heard of a branch, and the drive store seam gives the count of a place's events.
- `seam-fakes`: the fake merge queue hears or does not hear, and logs what it was asked apart from what was heard.

## Impact

- `crates/flume`: the drive store's profile (`profiles/drive/livestore.rs`), the sluice profile and its subscription (`profiles/merge_queue/sluice/`).
- `crates/flume-core`: the submission's step, the clues, the readings of an agent and the memory that flume host's engines share.
- `crates/flume-seams`, `crates/flume-fakes`, `crates/flume-conformance`: the merge queue seam, its fake and the scenarios.
- `Cargo.toml`, `Cargo.lock`, `nix/packages/git-crates.nix`: weir's crates at a revision of weir's main that holds its checker.
- No event, no published form, no command and no setting changes.
