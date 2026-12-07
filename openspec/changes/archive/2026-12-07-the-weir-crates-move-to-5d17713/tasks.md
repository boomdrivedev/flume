# Tasks

The group is a heading for reading. Each task names the narrowest check
that shows it done, run as written. No task runs the repository's whole
checks or a group's, which the verify runs once
(`one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`).

## 1. The schemas' integers

- [x] 1.1 Each integer of `crates/flume-events/schema/v1/` and `v2/` gives `maximum` 9007199254740991, in place, and a test holds each file to it, takes a lease of 9007199254740991 and refuses a lease, a lease's number, a run and version 2's end of 9007199254740992. Check: `devenv shell -- cargo test -p flume-events --test examples each_integer_is_at_most_the_greatest_javascript_holds`.
- [x] 1.2 Each integer of `crates/flume-host-socket/schema/v1/` gives `maximum` 9007199254740991, in place, and the range test takes the greatest of each and refuses a running and a stream's priority of 9007199254740992. Check: `devenv shell -- cargo test -p flume-host-socket --test examples the_schema_takes_each_range_and_refuses_beyond_it`.

## 2. The weir crates

- [x] 2.1 Every weir crate of `Cargo.toml` and `Cargo.lock` stands at 5d17713, the comment above them names it and what it brings, and flume-events' generated Rust is what weir writes there. Check: `sluice exec main -- moon run events:schema-generated`.
- [x] 2.2 flume-host-socket's generated Rust is what weir writes at 5d17713. Check: `devenv shell -- cargo test -p flume-host-socket --test generated the_generated_rust_is_what_weir_writes`.
- [x] 2.3 `nix/packages/git-crates.nix` holds each weir crate's revision at 5d17713 and the hash of fetchgit's tree there, taken as its header says. Check: `sluice exec main -- moon run nix:test`.
- [x] 2.4 The flake builds flume with weir at 5d17713. Check, in the devenv shell outside sluice, since the build needs the nix daemon and the network that the gate's sandbox denies (`nix:build` in `nix/moon.yml`): `devenv shell -- moon run nix:build`.
- [x] 2.5 The change's deltas validate and archive cleanly. Check: `sluice exec main -- moon run root:changes`.
