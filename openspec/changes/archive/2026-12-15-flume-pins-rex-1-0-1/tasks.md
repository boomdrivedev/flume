# Tasks

Each task names the narrowest check that shows it done, run as written. `<base>` is the branch that the place running it was cut from and lands on.

## 1. The spec

- [x] 1.1 The delta spec of `terminal-profiles` names Rex 1.0.1 as the pinned Rex in "The terminal through Rex" and in the relay's two requirements on the keys it refuses, each requirement within OpenSpec's bound as the archive writes it. Check: `sluice exec <base> -- moon run root:changes`.

## 2. The pin

- [x] 2.1 `devenv.yaml` takes Rex's flake at `https://pkgs.superlogical.com/rex/nix/stable/1.0.1.tar.gz`, locked in `devenv.lock`, and the pinned Rex starts a server of the test's own at API revision 12 or later. Check: `sluice exec <base> -- cargo test -p flume --features tools --test tools terminal_rex::the_pinned_rex_runs_at_api_revision_twelve_or_later`, with `CARGO_TARGET_DIR` at `target/tools`.

## 3. The refusals

- [x] 3.1 The Rex relay refuses a key it does not hand `send-key` naming it as a key Rex 1.0.1 cannot type, and attach of a view in a window is refused saying Rex 1.0.1 has no terminal client; the unit tests of the profile hold the words. Check: `sluice exec <base> -- cargo test -p flume --lib profiles::terminal::rex`.
- [x] 3.2 Every key name against the pinned Rex types or is refused as the spec's scenario says, each refusal naming Rex 1.0.1. Check: `sluice exec <base> -- cargo test -p flume --features tools --test tools terminal_rex::relay_types_each_of_flumes_key_names_into_a_block`, with `CARGO_TARGET_DIR` at `target/tools`.
