# The weir crates move to 5d17713

## Why

flume's weir crates stand at weir's main 08916d6, which lacks two weir
fixes from the design review of flume's store: weir-resident keeps only
the cloud's typed refusal of a sync token, for an hour, pulls again after
a failed pull and names a stopped leader's cause (weir's fix
main--the-resident-retries-what-can-pass); and weir's check of a schema
and its TypeScript emitter refuse a format other than `date-time` and an
integer whose `maximum` is missing or past 9007199254740991, 2^53 − 1
(weir's fix main--the-typescript-emitter-checks-what-its-schema-says,
`a-stores-schema-gives-only-limits-both-ends-check`, proposed).

No integer of flume's store's schema, versions 1 and 2, or of flume
host's socket's schema, version 1, gives a `maximum`, so weir at 5d17713
refuses both schemas. The cloud speaks each of those versions, and a
spoken version keeps its tree
(`a-tools-store-schema-is-spoken-once-the-clouds-pin-on-main-marks-it`).
weir's design of its fix left how each tool's spoken versions meet the
rule to the person. The user chose, on 2026-12-07: "Allow it: whole
numbers in formats the cloud reads get the limit it keeps", whose option
said: "Flume's store (versions 1 and 2), flume host's link (version 1),
sluice's store (version 1) and Boom's store (version 1) each give every
whole number a top of 9,007,199,254,740,991, in place."

## What Changes

- Every weir crate in `Cargo.toml` and `Cargo.lock` stands at weir's main
  5d17713, and `nix/packages/git-crates.nix` holds each one's revision
  and fetchgit hash there. weir-resident now takes `futures`, which the
  lock gains. weir's API between the two revisions only adds, so no call
  of flume's changes.
- Each integer of flume's store's schema, versions 1 and 2, and of flume
  host's socket's schema, version 1, gives `maximum` 9007199254740991, in
  place, by the user's ruling above. No version is added. The Rust that
  weir writes from either schema does not change, since it carries no
  limit.
- Tests hold each integer to that maximum, take the greatest value and
  refuse the next one.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `drive-store-schema`: each integer of versions 1 and 2 gives the
  maximum, and version 1 keeps its tree but for it.
- `host-socket-schema`: each count, bound, room and priority is at most
  the maximum, and version 1 keeps its message but for it.

## Impact

- `Cargo.toml`, `Cargo.lock`, `nix/packages/git-crates.nix`.
- `crates/flume-events/schema/v1/`, `crates/flume-events/schema/v2/` and
  `crates/flume-host-socket/schema/v1/`, with their tests.
- The cloud re-pins both schemas, with the user's words in each
  `spoken-changes.json`, once flume's main holds this; that is the
  cloud's work, not this change's. sluice's and Boom's stores move in
  their own repositories.
