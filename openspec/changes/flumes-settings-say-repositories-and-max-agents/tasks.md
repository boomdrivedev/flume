# Tasks

Each task names the narrowest check that shows it done; `<base>` is the branch that the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. Lengths of time

- [x] 1.1 `crates/flume-seams/src/lib.rs` has `read_time`, which takes a whole number and one of `s`, `m`, `h`, `d` and `w` and whose refusal gives the value to write for a bare number, and `read_kept_time`, which takes what `read_time` or `read_span` takes (design 5). `read_span` stays as it is. A test `a_time_has_a_unit` holds each form. Check: `sluice exec <base> -- moon run seams:test-files -- a_time_has_a_unit`.
- [x] 1.2 `keep_open` in `crates/flume-core/src/agent_acts.rs` and `hibernate_after` in `end.rs` read the kept value with `read_kept_time`. A test `a_kept_time_reads_in_either_form` in `agent_acts.rs` holds `host-configuration`'s scenario "A time kept from its start". Check: `sluice exec <base> -- moon run core:test-files -- a_kept_time_reads_in_either_form`.
- [x] 1.3 A stored start of an older Flume with `keep_open` of `"0"` and of `"90"` still reads as it did, held by `an_older_places_kept_times_still_read` in `agent_acts.rs`. Check: `sluice exec <base> -- moon run core:test-files -- an_older_places_kept_times_still_read`.

## 2. The reader

- [x] 2.1 `crates/flume/src/host/config.rs` reads `repositories` in place of `repos`, and `max_agents` in place of the count `agents` on the host, a stream and an account, in both layers, the pins, `LOCAL_KEYS` and the values that status gives, and its docs and tests say so. It reads `multiplexer` alone, and no `[host] terminal`. No JSON field changes its name (design 6). Check: `sluice exec <base> -- moon run flume:test-files -- --lib host::config`.
- [x] 2.2 `crates/flume/src/host/known_keys.rs` holds the tree of design 1 and the pass over a layer, run first on each layer, and gives every fault in one line in the words of design 2, `old_keys_refused` moved into it and `strsim` a dependency of the crate at the version in `Cargo.lock`. Its tests, each named `known_keys_…` as the scenarios of `host-configuration` and `stream-labels` name them, but those of 2.3 and 4.3, pass. Check: `sluice exec <base> -- moon run flume:test-files -- --lib known_keys`.
- [x] 2.3 `keep_open`, `hibernate_after` and `ends_expire` in `config.rs`, and `keep_open` in `roles.rs`, are read by `read_time`, and the pass names each that has no unit (design 5). The test `known_keys_a_time_has_a_unit` holds each form. Check: `sluice exec <base> -- moon run flume:test-files -- --lib known_keys_a_time_has_a_unit`.
- [x] 2.4 `source_of` in `config.rs` names each unknown key of a source's file, with the closest key, by the same words. A test `a_sources_unknown_key_names_the_closest` in `crates/flume/tests/host.rs` holds the scenario of `kind-sources`. Check: `sluice exec <base> -- moon run flume:test-files -- --test host a_sources_unknown_key_names_the_closest`.
- [x] 2.5 The settings that `crates/flume/tests/host.rs` writes are in the new form, its assertions on the JSON's field names unchanged, and a new test `a_file_of_old_keys_is_refused_whole` holds the scenario "The old layout over the command line". Check: `sluice exec <base> -- moon run flume:test-files -- --test host`.

## 3. No unknown key past the reader

- [x] 3.1 `KindSessions`, `StageSession` and `Share` in `crates/flume-seams/src/host.rs` have no `unknown`, and `round_trip.rs` holds the host's facts without it (design 4). Its test `a_stored_document_with_unknown_still_reads` reads a place's document and the host's facts of an older Flume that hold the key. Check: `sluice exec <base> -- moon run seams:test`.
- [x] 3.2 `crates/flume-core/src/room.rs` refuses no start for a table's other key, and the conformance scenarios that hold those refusals, in `crates/flume-conformance/src/engine/`'s `labels.rs`, `streams.rs`, `sessions.rs`, `running_through.rs` and `host_queue.rs`, are gone or hold the rest of what they held. The settings' paths that the conformance crate and `crates/flume-fakes` write say `max_agents`. Check: `sluice exec <base> -- moon run conformance:test-files -- --test engine the_engine_passes_its_scenarios`.
- [x] 3.3 The fakes' test of the host's layers and the docs in `crates/flume-fakes/src/host.rs` say `max_agents` and `repositories`. Check: `sluice exec <base> -- moon run fakes:test`.

## 4. The Nix module

- [x] 4.1 `nix/modules/options.nix` declares `host.max_agents`, a stream's and an account's `max_agents` and `repositories`, its `span` needs a unit of `s`, `m`, `h`, `d` or `w`, and its descriptions and `toml.nix`'s comments say so (design 7). `nix/tests/every-key.nix`, `files/every-key.toml` and `options.nix` follow, with no key that Flume refuses in `every-key`. `host.terminal` stays undeclared. Check: `sluice exec <base> -- moon run nix:test`.
- [x] 4.2 Flume reads the rendered files with no fault: `the_modules_files_read_whole` in `crates/flume/tests/profiles/built_in.rs` passes, its settings in the new form. Check: `sluice exec <base> -- moon run flume:test-files -- --test profiles the_modules_files_read_whole`.
- [x] 4.3 The unit test `known_keys_each_known_key_is_taken` reads `nix/tests/files/every-key.toml` through the pass. Check: `sluice exec <base> -- moon run flume:test-files -- --lib known_keys_each_known_key_is_taken`.

## 5. The other settings that the tests write, and the pages

- [ ] 5.1 The settings written by `crates/flume/tests/commands.rs`, `src/profiles.rs`, `src/commands/print.rs` and the drives under `tests/profiles/tools` and `tests/profiles/live` are in the new form, `multiplexer` in place of `[host] terminal` among it. Check: `sluice exec <base> -- moon run flume:test`.
- [ ] 5.2 The drives that only a feature builds still build. Check: `sluice exec <base> -- moon run flume:lint`.
- [ ] 5.3 `plugins/claude/tests/hooks.sh` and `plugins/herdr/README.md` write `multiplexer` in place of `[host] terminal`. Check: `sluice exec <base> -- moon run plugin-claude:test`.
- [ ] 5.4 `site/src/content/docs/reference/configuration.md` gives the new keys, the units, and the refusal of an unknown key, an old key and a time with no unit, with one refusal's words. `guides/agent-settings.md`, `guides/places-and-herdr.mdx` and `install.mdx` write the new form, their values of `key` from status among it. No page shows an old key but the reference, where it says what replaces it. Check: `sluice exec <base> -- moon run site:build`.
