# Design

## Context

flume keeps the host's deliveries in one host document, reached through
the store seam's host documents and kept by the store profile at
`deliveries.json` under the state directory, written whole by
compare-and-set
(`flume-keeps-its-held-state-on-its-host-outside-every-repository@55c958c3e86d`,
`a-profile-implements-its-seams-interface-and-nothing-of-the-core@31e73cfbee98`).
A notice still goes through the terminal seam or the agent profile's
deliver part, and this change names no tool outside a profile
(`code-outside-a-profile-names-no-tool@689dfd51f07b`).
It holds weir's records: each delivery with its readers, each hand-over,
each confirmation of one key by one reader, and each known name. flume
reads what is owed through weir's `owed`, and `crates/flume-core/src/deliveries.rs`
maps the answer into `Owing` and `EndDelivery` for the settle, the batch,
the inbox, a wait, status and the let-go. flume spells no field of a
record (`weir-delivery-alone-spells-a-deliverys-records@1bedb1a5bbc4`).

weir's shared form moves to positions, in weir's change
`weirs-deliveries-are-owed-past-each-readers-position`:
`a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position@3e1f6cbd223e`
and `flumes-and-sluices-inboxes-share-one-delivery-form-and-one-crate-in-weir@c0504f1551bb`,
both proposed. Each delivery takes the next number of its deliverer's
feed. A reader with no storage of its own confirms the last delivery it
took, by its key, and the deliverer holds its position. A hand-over
moves no position. The records' formats and the calls' shape are weir's
construct's, so this design names the form's acts, never their
spelling.

flume's own rule takes the form in
`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it@a907d6d0cdf9`,
proposed, and the choice of how flume knows a reader with storage is
`a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration@3a6d391842f2`,
proposed. Both rest on `a-reader-keeps-its-own-position@d51065348f25`.

## Goals / Non-Goals

**Goals:**

- Every owed answer flume gives, to a settle, a batch, the inbox, a
  wait, status, a tidy or a let-go, comes from positions.
- flume holds nothing for a reader with storage of its own, and gives
  it a read past its own position.
- A host's deliveries document written before reads with nothing owed
  lost and no notice sent twice.

**Non-Goals:**

- flume as a reader of sluice's inbox. The merge-queue profile keeps
  collecting outcomes as it does. sluice's change
  `sluices-inbox-is-each-readers-own-position` gives sluice's read past
  a position, and flume's profile takes it in a change of its own.
- The drive stores' events. A place's end reaches the cloud as an event
  in flume's store, and the cloud is no recipient
  (`a-places-end-reaches-the-cloud-as-an-event-in-flumes-store@5e51637ec149`).
  Nothing of this change touches a drive's store.
- Cutting the feed into an archive. The feed lets go of what every
  position passed, and keeps the rest.

## Decisions

### One feed for the host, the host's deliveries document

Each delivery of an end or a message takes the next number of the
host's one feed when the settle, a message or a drop records it.

- Not taken: a feed for each drive's store, with positions over the
  store's events. A message to a role's address belongs to no drive.
  One recipient reads the ends of every drive through one inbox, and it
  would keep one position for each drive. The store's events are the
  cloud's read, not a delivery
  (`a-places-end-reaches-the-cloud-as-an-event-in-flumes-store@5e51637ec149`).

### Positions go through weir's calls alone

flume records, hands, confirms and reads what is owed through weir's
calls over the records it read, as it does today
(`the-delivery-calls-are-functions-over-records-and-times@87367cbeafee`).
`owing` keeps its place as flume's one map of weir's answer, and gives
each delivery its number, each reader it is owed to, expired or not
(`a-deliverys-expiry-is-fixed-when-recorded-and-an-expired-one-stays-shown@5b9a772734a2`),
each reader whose position passed it with the time of the confirm that
moved the position there, each reader with storage, each hand-over, and
whether each name is known
(`an-answer-of-what-is-owed-says-whether-the-readers-name-is-known@a52d8d9b7428`).
Every caller of `owing` keeps its shape, so the batch, the notice and
the tidy change only where they read `confirmed`.

- Not taken: flume computes positions from weir's earlier records. That
  keeps a position form of flume's own beside weir's, which the shared
  form's decision rules out.

### A call that confirms on receipt confirms the run it gave

`flume inbox --confirm`, `flume wait --confirm` and SessionStart's inbox
confirm the last delivery of the unbroken run, from just past the
recipient's position, that the call gave. Where a delivery owed to the
recipient that the call did not give lies before a delivery it gave,
the position stops before it, and the answer names each delivery given
and left owed. `flume confirm <key>` by hand moves the position to the
key's number, as weir's rule says: the recipient says what it took.

- Not taken: confirm the last delivery the call gave. An inbox naming a
  place, or a wait on one place, then moves the position past another
  place's ends that the recipient never saw, and loses them.
- Not taken: refuse `--confirm` beside a place. SessionStart and a
  recipient no pane holds collect by place, and lose nothing by the
  rule above.

### The host's configuration names each reader with storage

`[host] readers_with_storage`, from the managed layer alone, read beside
`ends_expire`. For a name on the list flume holds no position, sends no
notice or batch, records no hand-over, wakes nothing, keeps no document
and refuses no drop, and refuses its confirm naming `--after`. Status
gives the reader `own`. The choice and the options not taken are
`a-reader-with-storage-of-its-own-is-named-by-the-hosts-configuration@3a6d391842f2`.
A role's address stays a reader with no storage
(`a-role-is-a-recipient-at-its-address-woken-held-or-carried-as-its-source-declares@ed60736177a3`,
`a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch@932b405181bb`).

### A reader with storage reads by `flume inbox --after <number>`

The read takes one reading of the host's deliveries, gives each delivery
naming the reader past the number, in order, with its number, key and
message, and an end whole while a document of its place stands. It
gives the feed's last number at the read, so the reader's next read
skips the deliveries that name others. It writes nothing. `--after`
takes any recipient, and is refused beside a place or `--confirm`, since
a position covers the whole feed and the read confirms nothing.

### The let-go reads positions

An end's delivery is let go of once each reader it names has its
position at or past it, none of them is a reader with storage, and no
document of its place stands; a message's once its reader's position
passed it. A delivery that names a reader with storage stays in the
feed, since flume does not know how far that reader read. The feed's
next number stays one past the highest it gave across a let-go, as
weir's form keeps it.

### An earlier document reads through weir

weir reads every earlier major of its records
(`every-record-names-its-format-and-major@3f35f0f82cd3`). flume's
requirement on that read is that no delivery then owed reads as past
its reader's position, and every hand-over stays, so no notice goes
twice. A delivery confirmed out of the order of its numbers can read
owed once more after the upgrade; its hand-over stands, so it goes as
no notice and shows in the next inbox.

### The weir pin moves once weir's change lands

The six weir crates in `Cargo.toml` move together to the revision of
weir's main where `weirs-deliveries-are-owed-past-each-readers-position`
landed, as their comment says. No task of this change runs before that
revision exists.

## Risks / Trade-offs

- [weir's form lands with a shape this design does not expect: no
  feed number kept across a let-go, or an earlier major read with a
  position past an unconfirmed delivery] → the pin's task runs weir's
  pack over flume's store first, and the upgrade's test fails on a lost
  delivery; the code stage stops short to weir naming the gap.
- [A confirm by hand passes deliveries its recipient did not take] →
  weir's rule makes the recipient's word the position. Each notice item
  keeps its own key, so a recipient confirms as far as it read.
- [A feed that names a reader with storage grows with each delivery to
  it] → only a listed reader holds deliveries back, and the host lists
  none until a reader with a store of its own runs there.
- [An older flume cannot read the new form's document] → see the
  migration plan.

## Migration Plan

- The first write of the host's deliveries by the new flume writes
  weir's new form; every read before it reads the earlier form through
  weir.
- Rollback to a flume before this change: the older flume refuses the
  host's deliveries document. Move `deliveries.json` aside; the next
  settles record the ends of live places anew, owed to each recipient,
  and the ends of tidied places kept for a recipient are lost to that
  recipient's inbox.
