# Verify: flume-reads-the-hosts-selectors

The verify stage's report on `change/flume-reads-the-hosts-selectors` at
`ddcc86657`, cut from `bolt/flume-schedules-each-agent-from-declared-settings`
at `ed7193252`.

## The checks

`sluice exec bolt/flume-schedules-each-agent-from-declared-settings`, run
once in the place with no command after it, ran the gate's checks for
what the head touched against the base.

It passed: 28 tasks, exit 0, their results recorded under their keys for
`ddcc866`.

| Project | Tasks |
|---|---|
| `conformance` | `format`, `lint`, `test`, `calls`, `coverage` |
| `core` | `format`, `lint`, `test` |
| `fakes` | `format`, `lint`, `test` |
| `flume` | `format`, `lint`, `test`, `calls` |
| `nix` | `format`, `lint`, `typecheck`, `test` |
| `plugin-claude` | `test` |
| `root` | `format`, `fence`, `targets`, `changes` |
| `seams` | `format`, `lint`, `test` |
| `site` | `build` |

No test failed: among them `seams:test` 180, `core:test` 144,
`fakes:test` 5 and 99, `flume:test` 708 unit tests and its integration
suites, and the conformance engine's scenarios.

## OpenSpec

- `openspec instructions apply --change flume-reads-the-hosts-selectors --json`
  gives `state: all_done`: all 17 tasks, 1.1 to 6.1, are done.
- `openspec validate flume-reads-the-hosts-selectors --strict` gives
  `Change 'flume-reads-the-hosts-selectors' is valid`.

## The requirements and their scenarios

Each delta's requirements were read against the code and the tests that
hold them.

### host-selectors (added)

| Requirement | Held by |
|---|---|
| The host holds its selectors in one table | `selectors_three_read` (`crates/flume/src/host/config.rs`): three selectors keyed by match, research of `boomdrivedev/blueprints` given `boomdrive-talks` from `host-repository-kind`; none where the file gives none |
| A selector out of its form is refused naming it | `selectors_out_of_their_form_are_refused`: two of one match, one folder two ways (`~` read as the home), `match = {}` and no match, a selector giving nothing, `priority` and a match's `stage`, `selectors = "work"`, `match = { kind = 3 }`, `label = "two words"`; each refusal names the selector by its match |
| The selectors give a stream and a label in one order | `selectors_in_one_order`: the kind's before the repository's, a label alone giving no stream, the file's order reversed giving the same. `HostConfig::selected` tries repository and kind, kind, then repository, for both `stream_for` and `label_for` |
| A selector names a repository by its address, else its folder | `selectors_by_address_else_by_folder` and `selectors_matched_exactly`; `selector_name_for` takes the address only where a selector names it exactly |
| A stream or a label in another table is refused naming its selector | `selectors_an_old_tables_stream_or_label_is_refused` (each old table, the agents' settings beside them read) and `selectors_an_old_key_in_the_local_layer_is_not_taken`; `old_keys_refused` writes the selector to use |
| The local layer's selectors are read over the managed layer's | `selectors_set_locally_by_match` (a key over the managed match's, a new match added) and `selectors_pinned` (the pin `selectors` passing over each, local selectors at fault leaving the layer not taken) |
| Status names the selector that gave a stream or a label | the engine scenario `status_names_each_selector` (JSON form: the launch's selector kept for the stream, the label's read now, none where no selector gave it), `a_places_stream_and_label_name_their_selectors` (the person's form), `selectors_values_with_their_layers` (`selectors[{ kind = "fix" }].stream` with its layer) |

### streams (modified)

"A place's stream is chosen once, at its launch, and kept":
`Engine::stream_of` (`crates/flume-core/src/launch.rs`) takes the launch,
`Host::stream_for`, the drive's own, then `default`, and reads no
affinity. Its refusal names the selector that gave an undeclared stream.
The scenarios in `crates/flume-conformance/src/engine/streams.rs` hold
each of the delta's: `each_source_in_its_order`, `the_launchs_stream`,
`an_undeclared_stream`, `a_selectors_undeclared_stream`,
`the_stream_fixed_at_the_launch`, `a_later_place_of_an_intent` (`work`
from `host-repository`, no affinity read), `a_place_of_an_attached_drive`
with `a_drives_stream_line`, and `the_hosts_word_over_the_drives`.
`a_live_controls_move_keeps_the_launchs_stream` in `live_controls.rs`
holds the live control's move. `a_document_written_before_whose_account_is_gone`
in `account_pools.rs` expects the later place's stream from the host's
selector, not from the document.

### stream-labels (modified)

"A place's label": `Engine::label_of` (`room.rs`) takes `Host::label_for`,
else the kind's own. `s85_each_source_of_a_label` in `labels.rs` holds
"Each source of a label", `/s`'s repository selector and `/t`'s kind's own
among it; `a_label_changed_between_starts` holds the change by a selector;
`selectors_out_of_their_form_are_refused` holds "A label that is no word".
`LabelFrom` gains `host-repository`, held by `a_label_and_its_share`.

### host-configuration (modified)

The local layer sets each selector's `stream` and `label` and none of the
five old keys (`LOCAL_KEYS`). `a_stream_only_the_local_layer_names` and
`a_table_pinned` give selectors; `by_address_a_stream_is_set_locally_and_pinned`
holds "An address's stream set locally". The repository's tables'
scenarios read through agents' settings alone.

### launching (modified)

`the_address_kept_and_given` and `its_starts_take_the_addresss_tables` in
`launching.rs` take the stream and the label through a selector for the
address `acme/acme`, each with its match.

### host-module (added and modified)

`nix/modules/options.nix` declares `settings.selectors`, a list of tables
of `match` (`repository`, `kind`), `stream` and `label`, and no `stream`
or `label` in a kind's, a repository's or a repository's kind's table.
`nix/tests/options.nix` holds "A selector rendered", "The declared keys",
"A kind's stream passes undeclared" and "Two modules' settings merge";
`nix/tests/fails.nix` with `nix/tests/scripts.sh` holds "A selector's
mistyped key". `the_modules_files_read_whole` reads the five selectors
`every-key.toml` gives.

### seam-fakes (modified)

`the_fake_hosts_selectors_in_the_hosts_order` (`crates/flume-fakes/tests/fakes.rs`)
holds "Scripted selectors in the host's order", each value with its
selector, and the address's selectors over the folder's.

### The seams

`SelectorMatch` and the `selector` of `StreamHeld` and `LabelHeld` are
left out of the JSON where none and read as none where absent, held by
`a_held_streams_selector_round_trips`
(`a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over`).

### The site

`site/src/content/docs/reference/configuration.md` gives `[[selectors]]`,
its order, its match, its refusals, the local layer's selectors and the
pin; `guides/agent-settings.md` gives a place's stream with no row for the
intent's affinity and the words status names a selector by.

## Observations

- The `launching` delta's "A launch over git" scenario names no test.
  The base held none by name either; this change rewrites only its
  `[repos."acme/acme"] stream` into a selector. Its parts are held: the
  origin read over real git by `a_rewritten_origin_is_read_as_configured`
  (`crates/flume/tests/host.rs`), the address's selector by
  `selectors_by_address_else_by_folder`, and the launch's stream by the
  address over the fakes by `the_address_kept_and_given`.
- The removed names (`StreamsNamed`, `LabelsNamed`, `kinds_streams`,
  `kinds_labels`, and the tests the tasks replace) appear nowhere in
  `crates/` or `nix/`.

## Verdict

The checks pass and the work holds: every task is done, the change
validates strictly, and each requirement and scenario of its seven deltas
is met. The change is archived with `openspec archive
flume-reads-the-hosts-selectors --yes`.
