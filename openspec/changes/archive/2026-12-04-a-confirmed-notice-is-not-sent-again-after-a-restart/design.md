# Design

## Context

See proposal.md, Why, for the incident. The host's deliveries are one
document of weir's records in the store seam's profile, the state
directory's `deliveries.json`. A restart keeps it whole. The records
were never lost: the engine wrote the let-go itself.

`Engine::let_go_of_the_gone` (`crates/flume-core/src/deliveries.rs`)
lets go of each done delivery whose place has no document. It lists the
standing places by `self.store.read_every()`, the read through
`joined::Joined`. That read gives no place of a drive whose store
refuses `places()`, and no document whose trace names a place that the
drive's store does not hold. A drive's store refuses while flume host
has not opened it, while a command reaches a host that is not up, and
while flume host shuts a store to open it again with another backend.
The let-go then reads each place of that drive as gone, in both of its
reads, and lets go of its done deliveries.

The next settle that reads the place through the join gives its ends to
`record_deliveries`. weir's `record` finds no record under the key, so
it records the delivery again, owed to every reader. The batch at each
recipient's next wait sends the notice again.

The claims that bind the files this change touches, as
`boom query --path flume:<file>` gives them, and that the design rests
on:

- `each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`:
  an end is recorded once and owed to a recipient until it confirms
  it. The let-go of a standing place breaks it.
- `a-read-document-gives-no-fact-of-flumes-store-before-its-join`: the
  let-go reads the token, a fact that the document holds and flume's
  store does not, as `HeldDocument::trace` and `HeldDocument::drive`
  read theirs. It reads no held state from an unjoined document, so
  the design keeps this claim.
- `flume-keeps-only-the-live-state-of-its-places`: a tidied place's
  document stays while an end of it is pending. The let-go keeps
  reading that document as standing.
- `flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`:
  a restart loses nothing that flume held. A confirmation is something
  flume held.
- `every-act-of-flume-is-safe-to-repeat`: a let-go repeated over the
  same documents changes nothing.
- `flume-host-serves-each-drive-an-attachment-or-a-held-place-names`:
  a store opens and is opened again while settles run, so the let-go
  meets a store that refuses.
- `logic-is-tested-as-units-and-few-tests-run-the-binary`: the let-go
  is proved by unit tests over the fakes and one engine scenario.

The change reaches no tool. It reads the store seam, through the
profile that the engine already holds, and the drive store seam, whose
fake can be made unreadable.

## Goals / Non-Goals

**Goals:**

- The let-go of the gone counts a place gone only where no document of
  it is kept, whatever flume's store of its drive reads.
- A restart of flume host sends no confirmed end again.

**Non-Goals:**

- A settle, a status or an inbox while a drive's store cannot be read.
  Each still reads no place of that drive, as now.
- The deliveries recorded again before this change. Each stays owed
  until its recipient confirms it.
- A document that the store seam's profile cannot read at all. It
  counts as gone, as now.

## Decisions

### The let-go reads the documents as kept

`let_go_of_the_gone` lists the standing places by
`self.profile.read_every()`, the store seam's own read of every
document, and never by the join. A document stands while the profile
keeps it. Whether flume's store of its drive can be read, or holds its
place, changes nothing.

Alternatives considered:

- *Skip the let-go while any drive's store cannot be read.* It covers a
  store that refuses, but not a store that is open and has not yet
  synced a place's launch. A drive could stay unreadable for a long
  time and hold back every let-go of the host.
- *Let a joined read give the places of an unreadable drive.* The join
  then gives a held state without the store's facts, which
  `a-read-document-gives-no-fact-of-flumes-store-before-its-join`
  forbids.
- *Never let go of a done delivery by the host's settle.* The act that
  removes a place's last document lets go of its deliveries. But a
  removal whose let-go did not land would keep its deliveries for
  ever.

### A key stands by its token

A key `<kind>--<name>/<token>/<end key>` is a standing place's where
its second segment, split at `/`, is the token of a standing document.
`HeldDocument::token` gives `/place/token` of the document, none where
the document holds none. The place's name lies in flume's store's
launch, not in the document, so the let-go cannot build the key's
prefix `<kind>--<name>/<token>/` from a document alone.

The token is eight hex characters drawn for each launch (deliveries,
"An end's delivery key"). Two places that share a token only keep a
done delivery longer, never let one go early. A message's key,
`message/<stream>/<role>/<token>`, has a stream as its second segment,
and `settle_host` lets go of a confirmed message as it does now.

Alternative considered: *match the prefix by the file name of the
document's location*, which ends in `<kind>--<name>`. The document that
a tidy keeps for a place's pending ends lies under another location,
so that prefix would miss it.

### Two reads stay

The let-go still reads every document twice, the second read begun
once the first ended, and lets go only of a key that neither read
holds. A tidy writes the document it keeps before it removes the
place's own, so one listing of the state directory can lack both. The
second read holds the document kept.

### Boom names the restart

The rule is Boom's. A new version of
`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`
keeps its statement and adds to what breaks it: an end that a
recipient confirmed and that flume records or notices to it again
after flume host restarts, or while a drive's store cannot be read.
It stays proposed until the person accepts it.

## Risks / Trade-offs

- [A document whose token is absent, written before tokens, is read as
  holding no token, so its done deliveries could be let go of] → A
  settle gives such a document its token before any delivery of it is
  recorded (`Engine::with_token`), so no delivery is keyed by a
  document with no token.
- [A store that stays unreadable keeps each document of its drive
  standing] → A document that stands keeps its deliveries by rule. The
  let-go is for documents removed, and a removal reads no store.
- [The profile's read lists the documents while a tidy writes] → The
  second read, as above.
