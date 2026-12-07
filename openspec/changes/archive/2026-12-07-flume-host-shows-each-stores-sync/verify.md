# Verify: flume-host-shows-each-stores-sync

Checked on 2026-12-07 at `change/flume-host-shows-each-stores-sync`
534e600a2, against its base `bolt/flume-host-shows-each-stores-sync-health`
at 07047af80, which the head holds. The check covers the change's
proposal, design, three delta specs and tasks.

**The work holds, and the change is archived.** The whole checks pass.
Every task is done, the change passes OpenSpec's strict check, and each
of the three specs' requirements is built, with a test for each of its
five scenarios that passes.

## The whole checks

`sluice exec bolt/flume-host-shows-each-stores-sync-health`, run once at
534e600a2 with the worktree clean, ran the gate's checks that the
branch's changes since 07047af affect. It passed 19 of 19 tasks, exit 0,
and recorded their results for 534e600:

- `events`: format, lint and `schema-generated`;
- `host-socket`, `seams`, `core`, `fakes`, `conformance` and `flume`:
  format and lint;
- `nix`: format, lint and typecheck;
- `root:format`.

## OpenSpec

- `openspec instructions apply --change flume-host-shows-each-stores-sync --json`
  gives `"state": "all_done"`: 13 of 13 tasks done, in four groups.
- `openspec validate flume-host-shows-each-stores-sync --strict`:
  "Change 'flume-host-shows-each-stores-sync' is valid".

## Requirements and scenarios

Each scenario's test was read against its WHEN and THEN, and run once
through `sluice exec` on the base. All eight passed:
`flume-seams` `a_stores_sync_reads_in_its_json_form`;
`flume-conformance --test seams`
`the_fake_drive_store_passes_the_drive_store_scenarios`; `flume --lib`
`the_sync_is_weirs_health_part_by_part`, `a_read_gives_each_stores_sync`
and `a_read_gives_the_stores_document`; `flume --test profiles`
`the_drive_store_profile_passes_the_drive_store_scenarios` and
`an_attached_drives_store_gives_its_sync`; and `flume:test-files --
--test commands store_asks_flume_host`.

| Spec | Requirement | Scenario | Test | Met |
|---|---|---|---|---|
| seam-contracts | The drive store gives its sync | A store with no backend | conformance `a store with no backend syncs with nothing`, before and after a commit, passed by the fake and the LiveStore profile | yes |
| drive-store-profile | The profile gives its store's sync as weir-resident answers it | Each part of weir's health | `the_sync_is_weirs_health_part_by_part`, the time given at UTC−8 and read back as `2026-12-07T10:00:00Z` | yes |
| drive-store-profile | (as above) | An attached drive's store that reaches no cloud | `an_attached_drives_store_gives_its_sync`: cloud, not connected, 1 waiting, a last error with words, no token refusal | yes |
| command-line | The stores' document gives each open store's sync | A store with no backend and a synced store | `a_read_gives_each_stores_sync` | yes |
| command-line | (as above) | Asked through the resident | `store_asks_flume_host`: `flume_local`'s sync is `{"backend": "none"}` | yes |

What the requirements ask beyond their scenarios:

- **The seam's types and their form.** `StoreSync` and `CloudSync` in
  `crates/flume-seams/src/drive.rs` give `{"backend": "none"}`, or
  `{"backend": "cloud"}` with `connected`, `waiting`, `last_error`
  (`words` and `at`, RFC 3339 in UTC) and `token_refusal`, the last two
  written as null where none. `DriveStore::sync` has no default, so
  each implementation answers on its own: the profile reads
  `OpenStore::health` with no call to the network, the fake gives the
  set sync or none, `Moving` and `Strays` forward, `Shut` and `Unopened`
  answer why, `SocketDrive` answers that the sync is read through the
  `read` ask, and `Panics` panics.
- **The stores' document.** `resident::stores_document` builds it for
  both the lead and the `served.rs` test `Drives`. It reads each open
  store's sync at the ask and keeps each store that is not open in
  `closed`, with why. A store whose places or sync cannot be read
  refuses the document. `PROTOCOL` stays 4, and its doc says why.
- **The weir crates.** Each weir crate in `Cargo.toml`, `Cargo.lock` and
  `nix/packages/git-crates.nix` is at 2e92243f. LiveStore's crates stay
  at fc59ceea. `nix:typecheck` passes above. Task 1.3's build ran in the
  code stage, outside the gate.
- **The site.** `site/src/content/docs/reference/commands.md` gives the
  `sync` in the `read` ask and in `flume store`, with both forms, each
  part's meaning, both document examples and a cloud example.
- **Claims.** The design cites
  `flume-store-gives-each-open-stores-sync-read-at-the-ask` (proposed
  in Boom at 3b81e2ba409d) and weir's
  `a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend`
  (proposed at 7d15cead2bbe). Both are still proposed, as the design
  says.

## Warnings

- **W1. A weir claim's name in the seam's doc.** The doc of `StoreSync`
  cites `no-record-of-weirs-holds-a-secret`. That is a claim's name in a
  comment, and no type, field or call of the seam names a tool, so the
  requirement that the seam name no tool holds. The seams crate already
  names weir elsewhere, in `kinds.rs` and `held.rs`.
- **W2. Not part of the gate.** The gate runs no test, and no branch
  requires `check-fast`. Apart from the eight scenario tests above, no
  layer ran here.
