# Verify

The verify stage of `flumes-deliveries-are-events-of-its-store`, on
`change/flumes-deliveries-are-events-of-its-store` at `7ec10d15c`, cut
from `bolt/flumes-deliveries-are-events-of-its-store` (`374ad05f7`).

**Verdict: the work does not hold. The change is not archived.** The
gate's checks pass and OpenSpec's checks pass, but four tests of the
crates that the change touches fail on this head, each because of this
change. The change goes back to its code stage.

## The whole checks

`devenv shell -- sluice exec bolt/flumes-deliveries-are-events-of-its-store`,
run once: **passed**, 17 tasks, exit 0.

The tasks were `conformance:format`, `conformance:lint`, `core:format`,
`core:lint`, `events:format`, `events:lint`, `events:schema-generated`,
`fakes:format`, `fakes:lint`, `flume:format`, `flume:lint`,
`host-socket:format`, `host-socket:lint`, `nix:typecheck`,
`root:format`, `seams:format` and `seams:lint`.

## OpenSpec

- `openspec instructions apply --change flumes-deliveries-are-events-of-its-store --json`:
  `state` is `all_done`, and all 26 tasks are ticked.
- `openspec validate flumes-deliveries-are-events-of-its-store --strict`:
  `Change 'flumes-deliveries-are-events-of-its-store' is valid`.
- `openspec archive flumes-deliveries-are-events-of-its-store --yes`
  ran in a scratch copy of `openspec/` only, and nothing was archived
  here. It applies cleanly (+24, ~23, −14), and
  `openspec validate --specs --strict` passes over what it writes
  (69 of 69).

## The crates' tests

The gate runs no test, so the stage also ran the touched crates' suites
through sluice:
`sluice exec bolt/flumes-deliveries-are-events-of-its-store -- moon run events:test seams:test fakes:test core:test conformance:test flume:test plugin-claude:test`,
then `sluice exec … -- cargo test -p flume-conformance -p flume --no-fail-fast`
for the whole outcome of the two crates where moon stopped at the first
failure. `events`, `seams`, `fakes`, `core` and `plugin-claude` pass.
In `flume`, `command_line`, `commands`, `host`, `profiles`, `scratch`,
`socket` and `telemetry` pass, as do the conformance crate's `seams`,
`suite` and `the_engine_passes_its_scenarios`. Four tests fail:

1. **`flume` lib, `resident::tests::a_move_the_store_holds_wakes_the_lead`**
   (`crates/flume/src/resident.rs:2134`): `the store takes them: "the store
   `flume_local` refused the commit, as its event `4`, `v4.Delivery`, the
   cloud does not speak version 4 of the store's schema; LiveStore took none
   of its events"`. The test fills the real store of `local`, opened
   speaking flume-events' `SPOKEN` (1 and 2), with the fake world's events.
   Since task 5.8 the world's fake stores speak `DELIVERIES`, so those
   events now hold a `v4.Delivery`.
2. **`flume` lib, `resident::tests::a_move_in_an_attached_drives_store_wakes_the_lead`**
   (`crates/flume/src/resident.rs:2556`): the same failure for `drv-a`: `the
   store `flume_drv-a` refused the commit, as its event `4`, `v4.Delivery`
   …`.
3. **`flume-conformance --test engine`, `the_drive_store_agrees_with_status`**:
   `1 of 56 drive store scenarios failed: drive store: a store that speaks
   versions 1 and 2 is given v1.PlaceLaunched and no event of version 3
   through a wait for room, a priority raised and a start: an event of
   version 3 was asked of the store: ["v1.PlaceLaunched",
   "v1.StageStarted", "v1.PlaceLaunched", "v1.StageEnded", "v4.Delivery",
   "v1.PlaceEnded", "v4.Delivery", "v1.StageStarted"]`. The scenario
   (`crates/flume-conformance/src/engine/drive_store.rs`, check at line
   3040) refuses every event of version 3 or later. Its world's store now
   speaks version 4 and is given the ends' deliveries, so the scenario's
   title no longer matches its world either.
4. **`flume-conformance --test no_tool`, `no_tool_is_named_outside_a_profile`**:
   `a tool is named outside a profile (core.1):
   …/crates/flume/tests/commands.rs:1838: sluice`. The comment of
   `an_inbox_reads_no_document_an_earlier_release_left`, added by
   `d7179e408`, names the claim
   `an-upgrade-of-flume-or-sluice-starts-with-no-state`, which holds a
   tool's name (`code-outside-a-profile-names-no-tool`).

No task's check names any of the four, which is why each task's check
passed.

## The specs against the work

Each scenario of the deltas maps to a test of the work, except the three
named below:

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
  `an_ends_delivery_and_a_landings`, `a_delivery_the_store_refuses` and
  `a_write_made_again`.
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

These three scenarios have no test here: deliveries' "An end confirmed
through the binary", and command-line's "A reader's place collected" and
"A read after a position through the binary". Each needs a delivery key
from flume host's own store, and that store speaks versions 1 and 2
until version 4 is listed as spoken. The design's ruling on task 6.6
moves them to the unit `every-host-delivers-its-ends-through-its-drives-store`,
and `a_key_confirmed_through_the_binary` proves what holds through the
binary until then. The engine's scenarios over fake stores that speak
version 4 prove the same behaviour with a key. The archive would still
add these scenarios to `openspec/specs/` with no test of their own until
that unit lands.

The site carries the change: `reference/state.md`,
`reference/commands.md` and `guides/callers-and-holds.md`. weir's crates
are at `47487cc3`, and LiveStore's at `fc59cee`. `SPOKEN` stays `[1, 2]`
and `DELIVERIES` is 4. The four claims of decisions 6, 7, 8 and 10 are
in Boom, proposed and not yet accepted.

## Remarks outside the deltas

`openspec/specs/caller-acts` ("A message to a role with no run live", "A
message to an address no source declares") and `openspec/specs/settling`
("A watch reads only the places where something is pending") still say
"the host's deliveries". Read as the deliveries that the host's copies of
its stores committed, they still hold, so nothing is asked of them here.
