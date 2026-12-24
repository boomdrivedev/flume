# Verify

Verified at `1a8f644ab` against `bolt/flumes-settings-on-a-computer-change-once`. The checks pass, and the work meets each requirement of the change's specs.

## The checks

`sluice exec bolt/flumes-settings-on-a-computer-change-once`, run once, exits 0: 39 tasks passed. sluice left out `site:release`, which runs only in forge.

Each test that the tasks and the specs name is among those that passed: the ten `known_keys_…`, `a_file_of_old_keys_is_refused_whole`, `a_sources_unknown_key_names_the_closest`, `a_time_has_a_unit`, `a_kept_time_reads_in_either_form`, `an_older_places_kept_times_still_read`, `a_stored_document_with_unknown_still_reads`, `the_modules_files_read_whole` and `the_engine_passes_its_scenarios`. `nix:test` says every case holds, and the site's build found every internal link valid.

## OpenSpec

- `openspec instructions apply --change flumes-settings-say-repositories-and-max-agents --json`: 18 of 18 tasks done.
- `openspec validate flumes-settings-say-repositories-and-max-agents --strict`: valid.

## Requirements

| Capability | What the work does | Result |
|---|---|---|
| `host-configuration` | `known_keys.rs` judges each layer before a value is read, and gives every unknown key, old key and time with no unit on one line, in the file's order; a local layer at fault is left out whole; the pins, the layers and status use the new names | met |
| `host-module` | the options declare `max_agents` and `repositories`, a time needs a unit, and no old word is declared | met |
| `store-profile`, `streams`, `host-selectors` | the reader takes the new names alone, `multiplexer` alone, and `"0s"` for no time | met |
| `stream-labels`, `stream-sessions`, `seam-contracts` | an unknown key refuses the file, and the host's facts and the room hold none; the removed requirement's refusals are gone from `room.rs` | met |
| `kind-sources` | a source's refusal names each unknown key, with the closest | met |
| `launching`, `agent-effort`, `agent-profile`, `drive-variables`, `own-settings` | the tables' new names, with the behaviour unchanged | met |

"Met" rests on reading the code and on the tests that the checks ran. Outside the changelog and OpenSpec's own files, a search found the old names of the tables and the counts only in the reference page, where it says what replaces them.

## Limits

- The words name a key as `[host] ends_expire` or `[agents] keep_open` where some scenarios write `host.ends_expire` or `agents.keep_open`. The table and the key are the same.
- `nix:test` renders `"7d"` and `"2w"`, and not the `"2d"` of its scenario. One pattern takes all three.
- The tools and live layers were not run, as this stage runs only the gate's checks. Their drives' settings changed.
- Design 11 leaves two things to check before the chores in other repositories start: the lines of design 9, and that a switch links the new file and restarts `flume host` in one activation. Neither was checked here.
