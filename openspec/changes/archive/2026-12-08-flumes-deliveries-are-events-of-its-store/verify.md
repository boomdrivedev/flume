# Verify

The verify stage of `flumes-deliveries-are-events-of-its-store`, on
`change/flumes-deliveries-are-events-of-its-store` at `6c054b01b`, cut
from `bolt/flumes-deliveries-are-events-of-its-store` (`374ad05f7`).

**Verdict: the work holds. The change is archived.** The gate's checks
pass, OpenSpec's checks pass, every test of the crates that the change
touches passes, and each scenario of the deltas is met by the work, three
of them through the engine and the profile rather than the binary, as
the ruling on task 6.6 says.

## The whole checks

`devenv shell -- sluice exec bolt/flumes-deliveries-are-events-of-its-store`,
run once: **passed**, 17 tasks, exit 0, its results recorded under their
keys for `6c054b0`.

The tasks were `conformance:format`, `conformance:lint`, `core:format`,
`core:lint`, `events:format`, `events:lint`, `events:schema-generated`,
`fakes:format`, `fakes:lint`, `flume:format`, `flume:lint`,
`host-socket:format`, `host-socket:lint`, `nix:typecheck`,
`root:format`, `seams:format` and `seams:lint`.

## OpenSpec

- `openspec instructions apply --change flumes-deliveries-are-events-of-its-store --json`:
  `state` is `all_done`, and all 29 tasks are ticked.
- `openspec validate flumes-deliveries-are-events-of-its-store --strict`:
  `Change 'flumes-deliveries-are-events-of-its-store' is valid`.
- `openspec archive flumes-deliveries-are-events-of-its-store --yes`
  archives the change in the commit that holds this report.

## The crates' tests

The gate runs no test, so the stage ran the suites of the two crates
whose code changed after the tasks of sections 1 to 7 were ticked
(`crates/flume/src/resident.rs`,
`crates/flume-conformance/src/engine/drive_store.rs` and
`crates/flume/tests/commands.rs`), through sluice:
`sluice exec bolt/flumes-deliveries-are-events-of-its-store -- cargo test -p flume-conformance -p flume --no-fail-fast`.
It exited 0: 959 tests passed, none failed, and `tests/cloud.rs`'s two
tests are ignored as that file marks them.

| target | passed |
|---|---|
| `flume` lib | 534 |
| `flume` main | 2 |
| `flume` `command_line` | 22 |
| `flume` `commands` | 31 |
| `flume` `host` | 33 |
| `flume` `profiles` | 256 |
| `flume` `scratch` | 2 |
| `flume` `socket` | 41 |
| `flume` `telemetry` | 6 |
| `flume-conformance` lib | 10 |
| `flume-conformance` `engine` | 3 |
| `flume-conformance` `no_tool` | 2 |
| `flume-conformance` `seams` | 16 |
| `flume-conformance` `suite` | 1 |

Among them, the tests of tasks 5.11, 6.8 and 6.9 pass:
`resident::tests::a_move_the_store_holds_wakes_the_lead`,
`resident::tests::a_move_in_an_attached_drives_store_wakes_the_lead`,
`the_drive_store_agrees_with_status` (its scenario's world now speaks
versions 1 and 2, as drive-stores' "A store that speaks versions 1 and
2" says) and `no_tool_is_named_outside_a_profile`. The crates `events`,
`seams`, `fakes`, `core` and `plugin-claude` hold no change after the
tasks were ticked, and their suites passed over this change's code.

## The specs against the work

The deltas hold 61 requirements and 76 scenarios over ten capabilities.
Each scenario maps to a test of the work:

- deliveries: `an_end_of_an_attached_drive`, `numbers_that_skip`,
  `another_hosts_delivery`, `a_watchs_settles_read_after_the_last_number`,
  `a_claims_ask_refuses_a_claim_that_stands` and
  `the_fake_claims_refuse_a_claim_that_stands` (two processes),
  `a_claim_left_sending_across_a_restart`, `a_store_that_cannot_be_read`,
  the log scenario in `end_delivery.rs`, `a_place_launched_twice`,
  `the_pack_over_the_drive_store` (over the fake and the profile),
  `a_delivery_not_yet_recorded`, `a_message_recorded`,
  `a_message_from_no_one_the_command_names`,
  `a_position_moves_forward_only`, `a_hand_over_moves_no_position`,
  `one_position_in_each_store` and
  `an_inbox_reads_no_document_an_earlier_release_left`.
- end-delivery: `an_end_and_a_message_in_two_stores`, the tidied
  document's scenarios, the hand-over, confirm, batch, claim, deliver
  part, restart, confirm-on-receipt, read-after, settle and inbox
  scenarios in `end_delivery.rs`, `batches.rs`, `messages.rs` and
  `restart.rs`.
- drive-stores: `a_store_that_speaks_versions_one_and_two`,
  `an_ends_delivery_and_a_landings`, `a_delivery_the_store_refuses`,
  `a_write_made_again`, and the drive store scenario
  `a_store_of_versions_one_and_two`.
- drive-store-profile: `the_profile_reads_its_delivery_events_after_a_number`,
  `the_tables_give_what_the_events_mean` and
  `the_drive_store_profile_passes_the_drive_store_scenarios`.
- drive-store-schema: `version_four_holds_a_deliverys_four_events`,
  `version_four_delivery_holds_weirs_fields`,
  `version_four_handover_confirmation_and_known_hold_weirs_fields`,
  `version_four_examples_read_through_weir_delivery`,
  `the_schemas_versions_and_names_are_weirs` and
  `the_generated_rust_is_what_weir_writes`.
- seam-contracts and seam-fakes: `delivery_events_after_a_number`,
  `a_deliveries_ask_gives_the_stores_delivery_events`,
  `a_claim_stands_until_it_is_let_go`,
  `a_token_and_a_recorded_delivery_round_trip`,
  `the_fake_drive_store_numbers_each_event_it_takes` and
  `the_fake_claims_refuse_a_claim_that_stands`.
- place-status: `each_ends_drive_in_status`, `two_expired_ends` and
  `a_stalled_place_with_a_pending_end`.
- command-line: `each_commands_help_says_its_words`,
  `after_is_refused_beside_a_place_or_confirm` and
  `a_read_after_names_its_drive`.
- store-profile removes one requirement, and the state directory
  profile writes no `deliveries.json` and no lock
  (`the_store_profile_passes_the_store_scenarios`).

Three scenarios need a delivery key from flume host's own store through
the binary: deliveries' "An end confirmed through the binary", and
command-line's "A reader's place collected" and "A read after a
position through the binary". flume host opens its stores speaking
`SPOKEN`, versions 1 and 2, and `DELIVERIES` is 4, so through the binary
no delivery is recorded until a commit lists version 4 as spoken after
the cloud's mark (design decision 3 and its Non-Goals). The ruling on
task 6.6 keeps version 4 unspoken here, adds no mode for tests
(`a-tool-has-no-mode-that-only-its-tests-use`), and moves those binary
tests to the unit `every-host-delivers-its-ends-through-its-drives-store`.
The behaviour they name is proved here by the engine's scenarios over
fake stores that speak version 4 and by the profile's conformance opened
with every version. Through the binary this change proves what a host
does while its stores speak versions 1 and 2: an end shows in status, a
wait and the inbox owed with no key, and a confirm of a key no store
holds is refused naming the key (`a_key_confirmed_through_the_binary`,
`a_wait_exits_by_its_outcome`).

The work holds the design's removals: no code reads or writes
`deliveries.json`, `HostKey::Deliveries`, `DeliveryClaim`, `NoticeClaim`,
`let_go_of_the_gone` or `weir_delivery::upgrade`, and the only mentions
of `deliveries.json` are the tests and pages that say no host keeps it.
`SPOKEN` is `[1, 2]` and `DELIVERIES` is 4.

The site carries the change: `reference/state.md`,
`reference/commands.md` and `guides/callers-and-holds.md`. weir's crates
are at `47487cc3`, and LiveStore's at `fc59cee`. The four claims of
decisions 6, 7, 8 and 10 are in Boom, proposed and not yet accepted.

## Remarks outside the deltas

`openspec/specs/caller-acts` ("A message to a role with no run live", "A
message to an address no source declares") and `openspec/specs/settling`
("A watch reads only the places where something is pending") still say
"the host's deliveries". Read as the deliveries that the host's copies of
its stores committed, they still hold, so nothing is asked of them here.
