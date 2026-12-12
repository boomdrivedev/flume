# Tasks

Each task names the narrowest check that shows it done, run as written. `<base>` is the branch that the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The specs

- [x] 1.1 The delta spec of `kinds-profile` holds each requirement within OpenSpec's bound as the archive writes it. Check: `sluice exec <base> -- moon run root:changes`.

## 2. change@7 as released and change@8

- [x] 2.1 change@7's apply and verify prompts are their content at its release, and `built_in::the_hashes_recorded` records change@8's hash beside change@7's and passes; it fails on main naming change@7's hash. Check: `sluice exec <base> -- cargo test -p flume --test profiles the_hashes_recorded`.
- [x] 2.2 change@8 is among flume's own, change@7's statechart at version 8 with change@7's propose and change@7's apply and verify with the one paragraph added; a bare change runs it. The tests of `crates/flume/tests/profiles/kinds_weir.rs` hold the `kinds-profile` scenarios "The kinds built in", "Each version's prompts are its own", "change@8 read", "apply asks its caller", "verify asks its caller" and "A bare change runs change@8, and change@7 is as released". Check: `sluice exec <base> -- cargo test -p flume --test profiles kinds_weir`.
- [x] 2.3 The fake's own kinds hold change@8, and the kinds seam's and the engine's scenarios name change@1 to change@8 and run change@8 for a bare change. Check: `sluice exec <base> -- cargo test -p flume-conformance`.
