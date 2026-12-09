# A stage proposes through the claim store

## Why

`flumes-deliveries-are-events-of-its-store`, landed on main as #47, and
`a-stage-that-proposes-waits-on-the-persons-round-in-boom`, landed on
this bolt as #19, each added a seam its specs call "the claims seam",
with a fake each calls "the fake claims". Main's holds the claims of
the hand-overs in flight (`flume-host-holds-the-claims-of-hand-overs-in-flight`);
this bolt's names a place's origin and reads the person's round
(`a-stage-that-proposes-waits-on-the-persons-round-in-boom`). Taken
together, `seam-contracts` and `seam-fakes` say "the claims seam" of
two seams that do different things. The merge of main into this bolt
named this bolt's seam the claim store in the code (`ClaimStore`,
`FakeClaimStore`), and kept `Claims` for main's.

## What Changes

- Each requirement that says "the claims seam", "the fake claims" or
  "the claims scenarios" of the seam a stage proposes through says "the
  claim store", "the fake claim store" or "the claim store scenarios".
- "The claims seam names an origin and reads a round" is renamed "The
  claim store names an origin and reads a round", and says it is apart
  from the claims of hand-overs in flight.
- "The fake claims scripts origins and rounds" gives way to "The fake
  claim store scripts origins and rounds", and "The profile is held to
  the pinned boom" to "The profile is held to the pinned boom by the
  claim store scenarios", each in its words but for the name, as each
  names a scenario for the claim store.
- The `claims` key of the `[profiles]` table and "the claims profile"
  stay as they are: they name the profile that binds the claim store.
- No behavior changes: each SHALL and each scenario reads as it did,
  but for the seam's name.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `seam-contracts`: the claim store's requirement renamed, and its
  scenarios named the claim store scenarios.
- `seam-fakes`: the fake claim store's requirement in place of the
  fake claims'.
- `claims-profile`: the boom profile held to the claim store
  scenarios, in a requirement of that name.
- `kinds-profile`: a table that names no claims profile leaves the claim
  store unbound.
- `proposing-stages`: the round read through the claim store, and each
  scenario's fake named the fake claim store.
- `launching`: each scenario's fake named the fake claim store.

## Impact

- The six specs above.
- The tests and comments that cite their words: the scenario names of
  `flume-conformance`'s proposing stages, the fake claim store's tests,
  and the boom profile's tools test.
