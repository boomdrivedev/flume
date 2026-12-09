# Design

## Context

Main's `flumes-deliveries-are-events-of-its-store` added
`flume_seams::Claims`, the claims of the hand-overs in flight that flume
host holds in its memory, with `HeldClaims`, `FakeClaims` and its
scenarios; flume host's socket asks for it as `claims`. This bolt's
`a-stage-that-proposes-waits-on-the-persons-round-in-boom` added a seam
of the same name, the store of claims a stage proposes to, which a
repository binds by the `claims` key of its `[profiles]` table. The
merge of main at 8cf3c6d92 into this bolt named this bolt's seam
`ClaimStore`, its fake `FakeClaimStore` and its scenarios' harness
`ClaimStoreHarness`. The specs still call both seams "the claims seam".

## Goals / Non-Goals

**Goals:**

- Each spec names the seam a stage proposes through as the code does:
  the claim store.
- "The claims seam" in `seam-contracts` and "the fake claims" in
  `seam-fakes` name main's seam alone.

**Non-Goals:**

- Any change of behavior, of a check, or of the `[profiles]` key.
- The `claims-profile` spec's purpose line, which no delta changes.

## Decisions

- **This bolt's seam takes the new name.** Main's seam keeps `claims`:
  it is landed, other work on main builds on it, and flume host's socket
  asks for it by that name. Renaming it instead would change landed code
  and the socket's protocol for every branch cut from main, where this
  bolt's seam is reached by this bolt's code alone.
- **The claim store.** The name says what the seam is, the store of
  claims a stage proposes to, and keeps "claims" beside the `claims`
  profile that binds it. "Proposals" was the other name weighed: it
  parts the seam from the profile key that binds it.
- **The profile keeps its key.** `claims = "boom"` and "the claims
  profile" stay: nothing of main's takes them, and a repository's
  binding reads as it did.
- **Renamed, or removed and added, where a name changes.** "The claims
  seam names an origin and reads a round" is renamed and modified, as
  its scenarios keep their names. "The fake claims scripts origins and
  rounds" and "The profile is held to the pinned boom" each name a
  scenario for the claims scenarios, and a MODIFIED block keeps every
  scenario name it had, so each is removed and added under a name for
  the claim store. Every other requirement is modified in place.
- The proposed decision
  `flume-reads-a-proposing-stages-round-at-each-settle-through-its-claims-seam`
  reads the round "through its claims seam". The claim store is that
  seam, the one the claims profile binds, so the decision holds as
  written; the specs and code name it the claim store, apart from the
  claims of hand-overs in flight.

## Risks / Trade-offs

- A reader of an older narrative or claim meets "the claims seam" of
  this bolt's seam. The claim store's module and the seam-contracts
  requirement each say it is the seam the `claims` profile binds, apart
  from the claims of hand-overs in flight.
