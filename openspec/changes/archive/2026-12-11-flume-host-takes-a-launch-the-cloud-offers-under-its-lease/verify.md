# Verify: flume-host-takes-a-launch-the-cloud-offers-under-its-lease

Verified on `change/flume-host-takes-a-launch-the-cloud-offers-under-its-lease`
at `93bfcd555`, cut from `bolt/a-machine-takes-the-work-the-cloud-offers`
at `0c3cdad80`.

## The checks

`devenv shell -- sluice exec bolt/a-machine-takes-the-work-the-cloud-offers`
was run once, as CLAUDE.md names the gate's checks for a change's verify
stage. sluice ran the `check-static` tasks that the worktree's changes
since `0c3cdad` affect: 15 tasks, all passed, exit 0, and their results
recorded under their keys for `93bfcd5`.

| project | tasks |
|---|---|
| `events` | `format`, `lint`, `schema-generated` |
| `seams` | `format`, `lint` |
| `core` | `format`, `lint` |
| `fakes` | `format`, `lint` |
| `conformance` | `format`, `lint` |
| `flume` | `format`, `lint` |
| `root` | `format` |
| `nix` | `typecheck` |

`events:schema-generated` says `crates/flume-events/src/generated` is
what weir writes from the schema. The site has no `check-static` task.
`root:format` (treefmt) covers its pages. Nothing was fixed and nothing
was run a second time.

## OpenSpec

- `openspec instructions apply --change flume-host-takes-a-launch-the-cloud-offers-under-its-lease --json`
  reads `state: all_done`: 21 of 21 tasks done (1.1 to 1.4, 2.1, 3.1 to
  3.3, 4.1 to 4.7, 5.1 to 5.5, 6.1).
- `openspec validate flume-host-takes-a-launch-the-cloud-offers-under-its-lease --strict`
  says "Change 'flume-host-takes-a-launch-the-cloud-offers-under-its-lease' is valid", exit 0.

## The scenarios' tests

The gate runs no test. To confirm the scenarios, this stage ran the
check that each task names, once each, through `devenv shell --`. Each
one passed with exit 0:

| check | result |
|---|---|
| `cargo test -p flume-events` | all pass, `version_five_holds_a_hosts_decline`, `launch_declined_holds_a_declines_facts`, `the_store_as_the_cloud_speaks_it`, `the_schemas_versions_and_names_are_weirs`, `the_generated_rust_is_what_weir_writes`, `the_check_holds_each_limit_and_format` and `offers_fold_into_each_launchs_newest_lease_takes_and_declines` among them |
| `cargo test -p flume-seams` | all pass |
| `cargo test -p flume-fakes` | all pass, `the_fake_drive_store_settles_its_commits_after_another_writers` and `the_fake_host_gives_the_clones_a_test_sets` among them |
| `cargo test -p flume-core a_leased_places_events_name_its_lease` | 1 passed |
| `cargo test -p flume-conformance --test seams the_fake_drive_store_passes_the_drive_store_scenarios` | 1 passed |
| `cargo test -p flume-conformance --test engine flume_host_takes_the_launches_the_cloud_offers` | 1 passed: the 20 launch-offers scenarios |
| `cargo test -p flume --lib the_hosts_clone_root_is_the_managed_layers` | 1 passed |
| `cargo test -p flume --lib the_hosts_clone_of_a_repository_is_under_its_clone_root` | 1 passed |
| `cargo test -p flume --lib an_offer_in_an_attached_drives_store_wakes_the_lead` | 1 passed |
| `cargo test -p flume --test profiles the_profile_reads_offers_takes_and_declines_in_settled_order` | 1 passed |
| `cargo test -p flume --test profiles the_drive_store_profile_passes_the_drive_store_scenarios` | 1 passed |
| `cargo test -p flume --test profiles the_tables_give_what_the_events_mean` | 1 passed |
| `sluice exec bolt/a-machine-takes-the-work-the-cloud-offers -- moon run site:build` | passed, all internal links valid |

## Requirements and scenarios against the work

| spec | requirement / scenario | where the work meets it |
|---|---|---|
| launch-offers | An offer is open while its lease is the launch's newest and live / An offer past its expiry, An offer a settled take holds, An offer at an older number | `Engine::decide_offers` in `flume-core/src/offers.rs`. Scenarios `an_offer_past_its_expiry_is_left` (no clone kept, no take, no decline), `an_offer_another_host_took_is_left` (the other host's take alone, no decline) and `only_the_newest_lease_is_open` (one take, lease 2, this host) in `flume-conformance/src/engine/launch_offers.rs` |
| launch-offers | flume host decides each attached drive's offers at each run of its lead / An offer in an attached drive's store wakes the lead | `DriveLead` in `flume/src/resident.rs` follows each attached store's offers beside its moves. `an_offer_in_an_attached_drives_store_wakes_the_lead`: a `hst-` and 32 hexadecimal digits host, an offer brought as drv-a's sync brings it, a take naming the host well before the minute's wake |
| launch-offers | A host takes an offer it lacks nothing for by its take / A take, and the same offer decided again | `a_host_takes_an_offer_it_can_run`: two decisions with settling held, one take in the copy naming the host and a 32-digit place id, no place launched |
| launch-offers | A place launches only from the first settled take of its lease / The first settled take, Another host's take settled first, A take settled after its lease's expiry, A restart between the take and the launch | `the_first_settled_take_launches_its_place` (one `PlaceLaunched` under the take's place and lease, status gives it), `a_take_settled_second_launches_nothing` (the other host first, nothing launched, no event more), `a_take_settled_late_waits_for_its_renewal`, `a_take_launches_once_across_a_restart` |
| launch-offers | A place from an offer runs the offer's launch under its lease / The offer's launch | `a_place_runs_the_offers_launch_under_its_lease`: `acme/atlas`, `flume/fix@2`, `store-drives`, the brief, the offered drive, the code stage running, and the `PlaceLaunched` and `StageStarted` each naming `launch-a` lease 1 |
| launch-offers | A launch from a won take that flume refuses ends refused / A kind gone between the take and the launch | `a_launch_refused_after_its_take_ends_refused`: `PlaceLaunched` and `PlaceEnded` `refused` in one commit, each under the lease, the words one line, no place on the host, nothing refused again |
| launch-offers | A place from an offer names no recipient / No recipient | `a_place_from_an_offer_names_no_recipient`: launched with `FLUME_RECIPIENT` unset, status gives no recipients and no source of them |
| launch-offers | An offer's repository is the host's clone of it / The clone under the root the configuration names | `location` and `RealHost::clone_of` in `flume/src/host/clones.rs`. `the_hosts_clone_of_a_repository_is_under_its_clone_root`: `<root>/acme/atlas`, none for a plain folder, a missing one, `acme/..` and no root |
| launch-offers | A host declines an offer naming the first thing it lacks / Each lack | `a_host_declines_naming_the_first_thing_it_lacks`: `repository`, `kind` (naming the lock), `stream`, `room`, `repository`, in turn, and no take |
| launch-offers | A stream has room for an offer while a stage would start in it now / A stream with a stage waiting | `a_stream_with_a_stage_waiting_has_no_room`: declined for `room` alone |
| launch-offers | A host declines a lease again only where its lack changes / The same lack, then room | `a_declined_offer_is_taken_once_it_can_be`: one decline over two decisions, then the host's take once the running agent ends |
| launch-offers | A lease's expiry is the newest offered at its number / A renewal | `a_renewal_moves_the_leases_expiry`: the second stage starts past the first expiry, and the host committed no `LaunchOffered` |
| launch-offers | A place past its lease's expiry starts and submits nothing / A stage waiting past the expiry, A submission past the expiry | `a_place_past_its_leases_expiry_starts_nothing` (no start, then a start after the renewal, phase `Live`) and `a_place_past_its_leases_expiry_submits_nothing` (no submit, then one) |
| launch-offers | A replaced lease drops its place / An offer at the next number | `a_replaced_lease_drops_its_place`: `PlaceEnded` `dropped` under lease 1, before any take of lease 2, the agent closed and the place removed |
| drive-stores | A store that does not speak version 5 is given no decline / A store of versions 1, 2 and 4 | `a_store_of_no_version_five_is_given_no_decline`: no decline, and the take of the kept clone's offer |
| drive-stores | The store gives the offers its sync brought from every writer / Another host's take beside the host's own | `the_store_gives_every_writers_takes`: the other host's take first, then the host's own |
| drive-store-schema | flume's store's schema is one folder in weir's form / weir reads the schema | `crates/flume-events/schema/v5/`. `the_generated_rust_is_what_weir_writes` reads versions 1 to 5 |
| drive-store-schema | The schema's versions, names and check are weir's generated Rust / The versions and the names, Each example passes the check | `src/generated/v5.rs` and `mod.rs`. `the_schemas_versions_and_names_are_weirs`, `the_check_holds_each_limit_and_format` |
| drive-store-schema | flume-events gives its store as the cloud speaks it / The spoken versions and the maker of a move | `SPOKEN` stays `[1, 2, 4]` and `DECLINES` is 5 in `flume-events/src/lib.rs`. `the_store_as_the_cloud_speaks_it` |
| drive-store-schema | Version 5 holds a host's decline of an offer / Version 5's event and its permission | `v5/LaunchDeclined.schema.json` under `boomdrive.host.report`, with no `place`. `version_five_holds_a_hosts_decline` |
| drive-store-schema | LaunchDeclined holds a decline's facts / A decline's facts | `launch_declined_holds_a_declines_facts`: the six fields required, the examples pass, the five bad instances refused |
| drive-store-profile | The profile opens a store speaking the versions it is given / A store as the cloud speaks it and a store of every version | `the_drive_store_profile_passes_the_drive_store_scenarios`, with versions 1 to 5 for the store of every version |
| drive-store-profile | The profile reads each launch's offers, takes and declines in its settled order / Offers, takes and declines of a store of local, Read again after an opening | `LiveStoreDrive::offers` in `flume/src/profiles/drive/livestore.rs` reads the log of every writer, up to the upstream head or all of it where there is no backend. `the_profile_reads_offers_takes_and_declines_in_settled_order`, which also reads the store again after a shut and an opening |
| drive-store-profile | The profile takes version 5's event into no table / A place beside a decline | `v5.LaunchDeclined` has a materializer that writes no table. `the_tables_give_what_the_events_mean` with its examples |
| seam-contracts | The drive store says which versions it speaks / A store as the cloud speaks it | The scenario `a store speaks the versions it was opened with` in `flume-conformance/src/seams/drive.rs`, versions 1 to 5 |
| seam-contracts | The drive store gives each launch's offers, takes and declines / Offers, takes and declines over the fake and the profile | `DriveStore::offers` in `flume-seams/src/drive.rs`, forwarded by the stores that `Opened` gives, `Moving` and `Shut` (`flume/src/resident.rs`), and refused by `SocketDrive` (`served.rs`). The scenario `offers_takes_and_declines_in_settled_order`, which the fake and the profile both pass |
| seam-contracts | The host gives its clone of a repository / The fake host's clones | `Host::clone_of` in `flume-seams/src/host.rs`, none by default. `the_fake_host_gives_the_clones_a_test_sets` |
| seam-fakes | The fake drive store settles its own commits when a test lets it / Another writer's take settles first | `hold_settling` and `settle` in `flume-fakes/src/drive.rs`. `the_fake_drive_store_settles_its_commits_after_another_writers` |
| seam-fakes | The fake host gives the clones a test sets / A clone set and one not set | `flume-fakes/src/host.rs`. `the_fake_host_gives_the_clones_a_test_sets` |
| host-configuration | The managed layer names the root of the host's clones / A root named, No root named, A root refused, A root in the local layer | `[host] clones` in `flume/src/host/config.rs`. `the_hosts_clone_root_is_the_managed_layers`: `~` under the home, given by the managed layer; none; refused for `"repositories"`, `"~other/repositories"` and `3`, naming `host.clones`; a local `/elsewhere` not taken |
| launching | A launch no one would answer is refused / ..., A launch from an offer | `a_place_from_an_offer_names_no_recipient` |
| launching | flume finds no clone by its address / ..., An offer's repository | `a_place_runs_the_offers_launch_under_its_lease`: the place's repository is the fake host's clone of `acme/atlas` |

The site documents the work in `reference/configuration.md` (`[host]
clones` and its refusal) and `reference/state.md` (version 5, the
offer, the take, the decline, the lease's expiry and its replacement).

## Observations

- drive-store-profile's "Offers, takes and declines of a store of
  local" says planning's offer and the other host's take come in "as
  its sync would". The test `the_profile_reads_offers_takes_and_declines_in_settled_order`
  commits them through the profile's own `commit`. A store of `local`
  has no backend, so the profile reads its whole log, and the THEN
  holds. Another writer's events, read up to the upstream head, are
  shown by the engine's and the fake's scenarios and the lead's unit
  test, not by the profile against a store with a backend. This does
  not stop the archive.

## Claims

The design names five decisions that its propose stage proposed to
Boom. Each one is still proposed, with no version accepted:
`flume-host-finds-an-offers-repository-under-the-clone-root-its-configuration-names@0f4f4d19959c`,
`flume-host-launches-a-place-only-from-the-first-settled-take-of-its-lease@a3f15768d3dc`,
`a-place-launched-from-an-offer-names-no-recipient@d8acee62dbf5`,
`a-host-declines-an-offer-once-for-each-lack-it-names@adabcde13379` and
`a-place-past-its-leases-expiry-by-its-hosts-clock-starts-and-submits-nothing@485996806126`.

## Outcome

The checks pass and the work holds. The change is archived with
`openspec archive flume-host-takes-a-launch-the-cloud-offers-under-its-lease --yes`.
