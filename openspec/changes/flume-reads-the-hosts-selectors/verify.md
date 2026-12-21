# Verify: flume-reads-the-hosts-selectors

The verify stage's report on `change/flume-reads-the-hosts-selectors` at
`2e2ed83b6`, cut from `bolt/flume-schedules-each-agent-from-declared-settings`
at `a9523531d`. The branch holds the bolt at `a9523531d` by the merge
`9ff55abe6`, which took in
`flume-takes-each-agents-account-from-the-pools-strategy`.

## The checks

`sluice exec bolt/flume-schedules-each-agent-from-declared-settings`, run
once in the place with no command after it, ran the gate's checks for
what the head touched against the base.

It passed: 28 tasks, exit 0, their results recorded under their keys for
`2e2ed83`. Sluice replayed 16 tasks it had recorded no result for and ran
them again.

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
| `site` | `install`, `build` |

No test failed: `seams:test` 179, `core:test` 144, `fakes:test` 5 and
99, `flume:test` 1256 over its 15 suites, `conformance:test` 52 with the
engine's scenarios, `plugin-claude:test` 22, and `nix:test` "every case
holds".

## OpenSpec

- `openspec instructions apply --change flume-reads-the-hosts-selectors --json`
  gives `state: all_done`: all 18 tasks, 1.1 to 6.1 with 3.4, are done.
- `openspec validate flume-reads-the-hosts-selectors --strict` gives
  `Change 'flume-reads-the-hosts-selectors' is valid`.
- `openspec/specs` on the head is the bolt's at `a9523531d`, with no
  difference, so the deltas archive onto the bolt's specs. Each
  `MODIFIED` requirement of the seven deltas names a requirement that
  the bolt's spec of its capability holds; `host-selectors` and the
  `host-module` delta's "settings declares the host's selectors" are
  added.

## The merge of the bolt (3.4)

- `Engine::stream_of` (`crates/flume-core/src/launch.rs`) takes the
  launch's stream, else `Host::stream_for` (the selectors in their one
  order), else the drive's own, else `default`, and reads no affinity;
  the module's comment says no record another place wrote chooses it.
- The affinity's scenarios are gone from
  `crates/flume-conformance/src/engine/account_pools.rs`, as the bolt has
  it: neither `dropped_an_hour_after_the_last_place` nor
  `a_document_written_before_whose_account_is_gone` appears in `crates/`.
- `a_later_place_of_an_intent` (`streams.rs`) holds the earlier place in
  `personal` from `launch`, and the later place and another intent's
  each in `work` from the repository's selector.
- `StreamFrom::Intent` stays, read as an earlier version wrote it
  (`an-upgrade-of-flume-or-sluice-starts-with-no-state`), and the
  `place_status.rs` scenario of held state an earlier version wrote reads
  it as written.
- `site/src/content/docs/guides/agent-settings.md`'s table of a place's
  stream gives the launch, the three selectors in their order, the
  drive's own and `default`, with no row for an intent, and links
  "flume keeps no affinity".

## The requirements and their scenarios

Each delta's requirements were read against the code and the tests that
hold them; every test named below exists and passed in the checks.

### host-selectors (added)

| Requirement | Held by |
|---|---|
| The host holds its selectors in one table | `selectors_three_read` (`crates/flume/src/host/config.rs`): three selectors keyed by match, research of `boomdrivedev/blueprints` given `boomdrive-talks` from `host-repository-kind`; none where the file gives none |
| A selector out of its form is refused naming it | `selectors_out_of_their_form_are_refused`: two of one match, one folder two ways (`~` read as the home), `match = {}` and no match, a selector giving nothing, `priority` and a match's `stage`, `selectors = "work"`, `match = { kind = 3 }`, `label = "two words"`; each refusal names the selector by its match |
| The selectors give a stream and a label in one order | `selectors_in_one_order`: the kind's before the repository's, a label alone giving no stream, the file's order reversed giving the same. `HostConfig::selected` tries repository and kind, kind, then repository, for both `stream_for` and `label_for` |
| A selector names a repository by its address, else its folder | `selectors_by_address_else_by_folder` and `selectors_matched_exactly` |
| A stream or a label in another table is refused naming its selector | `selectors_an_old_tables_stream_or_label_is_refused` and `selectors_an_old_key_in_the_local_layer_is_not_taken` |
| The local layer's selectors are read over the managed layer's | `selectors_set_locally_by_match` and `selectors_pinned` |
| Status names the selector that gave a stream or a label | the engine scenario `status_names_each_selector` (JSON form), `a_places_stream_and_label_name_their_selectors` (the person's form), `selectors_values_with_their_layers` |

### streams (modified)

"A place's stream is chosen once, at its launch, and kept": held by
`Engine::stream_of` and the scenarios of
`crates/flume-conformance/src/engine/streams.rs`: `each_source_in_its_order`,
`the_launchs_stream`, `an_undeclared_stream`, `a_selectors_undeclared_stream`,
`the_stream_fixed_at_the_launch`, `a_later_place_of_an_intent`,
`a_place_of_an_attached_drive` with `a_drives_stream_line`, and
`the_hosts_word_over_the_drives`. `a_live_controls_move_keeps_the_launchs_stream`
in `live_controls.rs` holds the live control's move.

### stream-labels (modified)

"A place's label": `Engine::label_of` (`room.rs`) takes `Host::label_for`,
else the kind's own. `s85_each_source_of_a_label` and
`a_label_changed_between_starts` (`labels.rs`) hold its scenarios;
`selectors_out_of_their_form_are_refused` holds "A label that is no word";
`a_label_and_its_share` holds `host-repository` among `LabelFrom`'s words.

### host-configuration (modified)

The local layer sets each selector's `stream` and `label` and none of the
five old keys (`LOCAL_KEYS`). `a_stream_only_the_local_layer_names` and
`a_table_pinned` give selectors; `by_address_a_stream_is_set_locally_and_pinned`
holds "An address's stream set locally". The repository's tables'
scenarios read through agents' settings alone.

### launching (modified)

`the_address_kept_and_given` and `its_starts_take_the_addresss_tables`
(`launching.rs`) take the stream and the label through a selector for the
address `acme/acme`, each with its match.

### host-module (added and modified)

`nix/modules/options.nix` declares `settings.selectors`, and no `stream`
or `label` in a kind's, a repository's or a repository's kind's table.
`nix/tests/options.nix` holds "A selector rendered", "The declared keys",
"A kind's stream passes undeclared" and "Two modules' settings merge";
`nix/tests/fails.nix` with `nix/tests/scripts.sh` holds "A selector's
mistyped key". `the_modules_files_read_whole` reads the selectors
`every-key.toml` gives.

### seam-fakes (modified)

`the_fake_hosts_selectors_in_the_hosts_order` (`crates/flume-fakes/tests/fakes.rs`)
holds "Scripted selectors in the host's order".

### The seams

`SelectorMatch` and the `selector` of `StreamHeld` and `LabelHeld` are
left out of the JSON where none and read as none where absent, held by
`a_held_streams_selector_round_trips`
(`a-document-flume-cannot-read-is-never-taken-as-absent-or-written-over`).

## Observations

- The `launching` delta's "A launch over git" scenario names no test, as
  the base's did not. Its parts are held: the origin over real git by
  `a_rewritten_origin_is_read_as_configured` (`crates/flume/tests/host.rs`),
  the address's selector by `selectors_by_address_else_by_folder`, and
  the launch's stream by the address by `the_address_kept_and_given`.
- The `streams` delta's requirement and its "A later place of an intent"
  cite 143 and no longer 147, which the bolt's cited for the affinity;
  the engine scenario `a_later_place_of_an_intent` still cites 147, for
  the pool its places start on. `conformance:coverage` passes.
- The gate's selection held no `root:specs`, which task 3.4's check
  names; the archive checks the specs it writes.
- The removed names (`StreamsNamed`, `LabelsNamed`, `kinds_streams`,
  `kinds_labels`, and the tests the tasks replace) appear nowhere in
  `crates/` or `nix/`.

## Verdict

The checks pass and the work holds: every task is done, the change
validates strictly, and each requirement and scenario of its seven deltas
is met on the bolt's specs. The change is archived with `openspec archive
flume-reads-the-hosts-selectors --yes`.
