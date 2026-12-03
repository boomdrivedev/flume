# Design

See proposal.md for why.

## Claims

- `the-rename-to-boomdrive`: Boomdrive is `boomdrive` in code. No name
  from before the rename survives.
- `a-stores-schema-holds-one-file-for-each-event-with-its-permission`:
  each event's file names its one permission in `x-permission`, as words
  of lowercase letters, digits and hyphens joined by dots.
  `boomdrive.host.report` is such a name.
- `each-stores-events-have-one-schema-and-one-generator`: the cloud
  leads each version and speaks it before a release of the tool offers
  it. The cloud speaks no version of flume's schemas yet, so version 1
  changes in place.

## Decisions

1. **The prefix alone changes.** Each permission keeps the words after
   its prefix: `host.report`, `launch.offer` and `hosts.manage`. The
   person chose the prefix `boomdrive.` on 2026-12-02.
2. **Version 1 changes in place.** A version 2 would keep the old names
   in version 1, which the rename forbids, for no reader.
3. **The generated Rust is weir's.** weir writes no permission into the
   Rust, so `weir schema gen` writes the same files, and
   `weir schema check` and each crate's `tests/generated.rs` hold them.
