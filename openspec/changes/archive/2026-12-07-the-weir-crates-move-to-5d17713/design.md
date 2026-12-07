# Design

## Context

weir at 5d17713 adds to weir-attach (the file uploads call, `Call`'s
variant `FileUploads`, two refusals), to weir-resident (the constant
`REFUSAL_KEPT_FOR`, and a sync that keeps only the cloud's refusal of its
token and pulls again after a failed pull) and to weir-schema's check (a
format other than `date-time`, and an integer with no `maximum` or one
past 9007199254740991, are refused). flume matches on none of weir's
enums, and the workspace builds against 5d17713 with no change to
flume's code. weir-schema's check is what flume-events'
`events:schema-generated` and both crates' `the_generated_rust_is_what_weir_writes`
run, so each schema must meet the rule for the pin to move.

The claims this design relies on:

- `each-stores-events-have-one-schema-and-one-generator`: one schema of
  each store, and weir's one generator.
- `each-stores-schema-is-closed-json-schema-one-folder-per-version`: one
  folder for each version.
- `a-stores-schema-gives-only-limits-both-ends-check` (proposed): each
  integer gives a `maximum` of at most 2^53 − 1.
- `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`:
  a spoken version keeps its tree.
- `the-spoken-store-schemas-give-each-integer-its-maximum-in-place`
  (proposed, the user's ruling of 2026-12-07): flume's store, versions 1
  and 2, and flume host's socket, version 1, give each integer the
  maximum in place.

## Goals / Non-Goals

**Goals:**

- flume's weir crates stand at 5d17713, and the flake fetches what
  `Cargo.lock` names.
- weir reads both of flume's schemas with no refusal.

**Non-Goals:**

- The cloud's re-pin of flume's schemas, and sluice's and Boom's
  stores.
- A bound on an integer's least value beyond the `minimum` each already
  gives.

## Decisions

- **Each integer gives `maximum` 9007199254740991, in place.** The user
  chose this on 2026-12-07: "Allow it: whole numbers in formats the
  cloud reads get the limit it keeps". So versions 1 and 2 of flume's
  store and version 1 of flume host's socket change their trees, and no
  version is added. This departs from
  `a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`,
  which says a spoken version keeps its tree, by the user's ruling
  (`the-spoken-store-schemas-give-each-integer-its-maximum-in-place`): the
  maximum refuses nothing that the cloud's TypeScript takes today, since
  it reads no integer past 2^53 − 1, so no event the cloud holds is
  refused by it. The cloud re-pins each changed version with the user's
  words.
  - Not a new version with the maximum: weir checks every version of a
    schema's tree, so versions 1 and 2 would still be refused.
  - Not an exemption in weir's check for spoken versions: the two ends
    would still read a large integer otherwise, which weir's fix exists
    to end.
- **The maximum is the one keyword.** weir reads `maximum` alone, not
  `exclusiveMaximum`, so each integer gives `maximum` and nothing else
  is added.
- **No Rust is regenerated.** weir's generator writes the same Rust with
  the maximum, so `src/generated/` of each crate stays as it is, and the
  check that it is what weir writes still passes.
- **The lock moves by the revision alone.** `Cargo.lock`'s weir packages
  move their source to 5d17713, and cargo adds `futures` to
  weir-resident's dependencies, which it now takes. No other package is
  resolved again.
- **git-crates.nix's hash is taken as its header says.** Building
  `fetchgit { url; rev; sha256 = lib.fakeHash; }` against the flake's
  nixpkgs gives 08916d6's hash as the file held it, and at 5d17713 gives
  the hash each weir entry now holds.

## Risks / Trade-offs

- An event or a socket message that a host wrote with an integer past
  2^53 − 1 is now refused by its version. No count, lease, run, end or
  priority of flume's reaches it.
- Until the cloud re-pins, its pin's trees of these versions differ from
  flume's main, which its check of a pin move against main reports.
