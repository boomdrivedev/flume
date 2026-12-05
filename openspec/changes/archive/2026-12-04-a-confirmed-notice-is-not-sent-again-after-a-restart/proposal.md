# A confirmed notice is not sent again after a restart

## Why

A recipient that confirmed an end got its notice again after flume host
restarted. On this host, 2026-12-05 at 03:58:53Z, a settle let go of
fifteen deliveries that every recipient had confirmed, each "no
document of its place stands", while each place's document stood. The
settles after it recorded nine of them again, owed to every recipient,
and noticed them again. That breaks the accepted
`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`:
an end is recorded once, and owed to a recipient only until it
confirms it.

The let-go of the gone read every place through the join with flume's
store. The join gives no place of a drive whose store cannot be read,
and no place whose store holds no launch of it. So while flume host
restarts, or while a drive's store is shut and opened again, each
place of that drive reads as gone, though its document stands.

## What Changes

- **The let-go of the gone reads the documents as kept.** It reads
  whether a place's document stands from the store seam's own read of
  every document, never through the join with flume's store. A
  document that the join cannot read still stands.
- **A delivery stands by its place's token.** A done delivery is a
  standing place's while a standing document holds the token that its
  key names. The let-go reads no fact that only flume's store holds.
- **The document gives its token.** The held document, as the store
  seam reads it, gives the token its place's launch took, as it gives
  its trace and its drive.
- **A confirmed end stays confirmed.** No restart of flume host, and no
  drive's store that cannot be read, makes an end that a recipient
  confirmed owed to it again, or sends its notice again.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `deliveries`: a place's deliveries are let go of only once no
  document of it stands, read from the documents as kept, whether or
  not flume's store of its drive can be read.
- `end-delivery`: an end that a recipient confirmed stays confirmed
  across a restart of flume host, and its notice is never sent to that
  recipient again.

## Impact

- `crates/flume-seams/src/held.rs`: `HeldDocument::token`, the token
  that the document's place holds.
- `crates/flume-core/src/deliveries.rs`: `Engine::let_go_of_the_gone`
  reads every document through the store seam's profile and matches a
  key by its token.
- `crates/flume-conformance/src/engine/restart.rs`: a restart scenario
  in which a drive's store cannot be read at the first settle.
- Boom: a new version of
  `each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`,
  which names an end noticed again after a restart among what breaks
  it.
