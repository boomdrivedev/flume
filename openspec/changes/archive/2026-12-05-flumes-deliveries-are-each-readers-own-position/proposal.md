# Proposal

## Why

flume keeps, for every end and message it delivers, each reader that
has not confirmed it, so flume holds a list of what each reader still
owes. The accepted `a-reader-keeps-its-own-position` makes flume's
deliveries positions: a reader asks for what lies past its saved
position, and flume holds a position only for a reader with no storage
of its own. weir's shared delivery form moves to positions
(`a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position`,
`flumes-and-sluices-inboxes-share-one-delivery-form-and-one-crate-in-weir`),
and flume takes that form.

## What Changes

- flume takes weir's crates at the revision of weir's main that gives
  the position form, the six weir crates moved together.
- Each delivery of an end or a message takes the next number of the
  host's one feed, the host's deliveries document, when it is recorded.
- An end or a message is owed to a recipient while its number lies past
  that recipient's position. flume holds a position for each recipient
  with no storage of its own, and a confirm moves it forward to the
  confirmed delivery's number. **BREAKING**: a confirm of a key also
  delivers each earlier delivery owed to that recipient.
- `flume inbox --confirm`, `flume wait --confirm` and SessionStart's
  inbox confirm the last delivery of the run they gave from the
  recipient's position, never past a delivery owed to it that the call
  did not give.
- The host's configuration names its readers with storage of their own,
  `[host] readers_with_storage`. For each one flume holds no position,
  keeps no document, sends no notice and takes no confirm.
- `flume inbox --after <number>` gives a reader every delivery naming it
  past that number, with each delivery's number and the feed's last
  number to save, and records nothing.
- A delivery is let go of only once every reader it names has its
  position at or past it and none of them is a reader with storage. The
  feed never gives a number twice.
- A deliveries document written before reads with each delivery
  numbered in the order added, and with nothing owed before read as
  delivered.
- `flume confirm` answers with the recipient's position, and status
  gives each end's number and, for each recipient, whether its position
  passed it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `deliveries`: the host's deliveries become one numbered feed with a
  position for each reader with no storage; a delivery is let go of by
  positions; a document written before reads with nothing owed lost.
- `end-delivery`: an end is owed while it lies past its recipient's
  position; a confirm moves the position; a call that confirms on
  receipt confirms no further than what it gave; a reader with storage
  reads past its own position and is kept nothing.
- `command-line`: `flume inbox --after`, and `flume confirm`'s answer
  gives the recipient's position.
- `place-status`: status gives each end's number, and each recipient's
  position against it.
- `seam-contracts`: an end stands pending for each recipient whose
  position does not reach it.
- `store-profile`: the host's configuration reads
  `[host] readers_with_storage`.

## Impact

- `Cargo.toml` and `Cargo.lock`: the weir crates' revision.
- `crates/flume-seams`: the deliveries document's records, `Owing` and
  `EndDelivery`, the host's configuration.
- `crates/flume-core`: `deliveries.rs`, `batch.rs`, `message.rs`,
  `wait.rs`, `ends.rs`, `pending.rs`, `status.rs`, `tidy.rs` and the
  let-go in `open_sessions.rs`.
- `crates/flume`: the `inbox` and `confirm` commands and their print.
- `crates/flume-conformance`: the delivery, batch, message, restart and
  standing-role cases, and the store seam's cases.
- `site/`: the pages on the inbox, `flume confirm` and the host's
  configuration.
- flume's reading of sluice's inbox stays as it is in this change.
