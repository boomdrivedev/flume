# Verify

The verify stage of `a-confirmed-notice-is-not-sent-again-after-a-restart`, on `change/a-confirmed-notice-is-not-sent-again-after-a-restart` at `79cc5c30c`, cut from `bolt/a-confirm-outlasts-a-flume-host-restart`. The whole checks pass and the work holds.

## The whole checks

`sluice exec bolt/a-confirm-outlasts-a-flume-host-restart`, run once: **passed**, exit 0. It ran the checks that the worktree's changes since `d0f9df3` affect, 10 tasks, and recorded their results under their keys for `79cc5c3`:

| task | outcome |
|---|---|
| `nix:typecheck` | passed |
| `root:format` | passed |
| `seams:format`, `seams:lint` | passed |
| `core:format`, `core:lint` | passed |
| `fakes:lint` | passed |
| `conformance:format`, `conformance:lint` | passed |
| `flume:lint` | passed |

## OpenSpec

- `openspec instructions apply --change a-confirmed-notice-is-not-sent-again-after-a-restart --json`: `state` is `all_done`. All 6 tasks are done.
- `openspec validate a-confirmed-notice-is-not-sent-again-after-a-restart --strict`: `Change 'a-confirmed-notice-is-not-sent-again-after-a-restart' is valid`.

## The tasks' checks

The gate runs no test, so the stage ran the check that each task names, once:

| task | check | outcome |
|---|---|---|
| 1.1 | `cargo test -p flume-seams a_document_gives_the_token_its_place_holds` | passed, 1 of 1 |
| 2.1 | `cargo test -p flume-core deliveries::tests::a_done_delivery_of_a_document_a_tidy_moves_during_the_read_is_kept` | passed, 1 of 1 |
| 2.2 | `cargo test -p flume-core deliveries::tests::a_done_delivery_of_a_place_whose_drive_store_cannot_be_read_is_kept` | passed, 1 of 1 |
| 2.3 | `cargo test -p flume-core deliveries::tests::a_done_delivery_of_a_place_the_drive_store_holds_no_launch_of_is_kept` | passed, 1 of 1 |
| 3.1 | `cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios` | passed; the suite holds `restart::scenarios()`, the new scenario among them |
| 3.1 | `sluice exec bolt/a-confirm-outlasts-a-flume-host-restart -- moon run conformance:coverage` | passed: every clause is cited by the suite's 1303 scenarios |
| 4.1 | `sluice exec bolt/a-confirm-outlasts-a-flume-host-restart -- moon run site:build` | passed: 18 pages built, every internal link valid |

## Each requirement and scenario

| spec | requirement | scenario | held by |
|---|---|---|---|
| `deliveries` | A document stands while it is kept, whether or not flume's store reads its place | A drive's store that cannot be read | `a_done_delivery_of_a_place_whose_drive_store_cannot_be_read_is_kept`: the place seeded in the fake drive store, then the drive made unreadable; two let-gos keep the delivery and log no let-go; once the document is removed the next let-go lets it go, logging `let go of the delivery …, confirmed by ops: no document of its place stands` |
| | | A document whose place flume's store does not hold | `a_done_delivery_of_a_place_the_drive_store_holds_no_launch_of_is_kept`: a document with a trace, the fake drive store readable and `places()` empty; the let-go keeps the delivery and logs no let-go |
| `end-delivery` | A confirmed end stays confirmed across a restart | A restart while the drive's store cannot be read | the conformance scenario "restart: an end each recipient confirmed is recorded and noticed again to neither when the first settle after the restart cannot read the drive's store" (`a_confirmed_end_across_a_restart_with_the_drive_unread`, citing 43 and 77): `ops` and `boomdrive` each handed code's end once by notice and confirming it; the host restarts and its first settle runs with the drive unreadable, two more once it reads again; status gives code's end under its one key, pending for no one and confirmed by both; the host's deliveries hold the delivery once and its two confirmations; the fake terminal records no further notice, its sessions still standing; the log gains no `let go of the delivery` line and no `recorded the delivery` line |

## The design against the code

- `Engine::let_go_of_the_gone` (`crates/flume-core/src/deliveries.rs`) reads `self.profile.read_every()`, the store seam's profile, which `Engine::new` keeps beside the join, and never `self.store`, the join. It lists each document's `HeldDocument::token`, in two reads, the second begun lazily once the first ended, and lets go of a done key only where the key's second segment, split at `/`, is a token of neither read. Its doc comment says so and cites `a-read-document-gives-no-fact-of-flumes-store-before-its-join`.
- `HeldDocument::token` (`crates/flume-seams/src/held.rs`) gives `/place/token` of the document as kept, as `trace` and `drive` give theirs, and none where it holds none.
- A message's key, `message/<stream>/<role>/<token>`, has a stream as its second segment, so the let-go treats it as before: it matched no place's prefix before, and it matches no token now.
- The row of `deliveries.json` in `site/src/content/docs/reference/state.md` says that a record that stands keeps its deliveries by its place's token whether or not flume's store of its drive can be read.
- Boom: the design's new version of `each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`, `d2f5d846bcf8`, is proposed in entry 3038, amending the accepted `ab63e8b2d721`. It keeps the statement and adds to what breaks the rule an end that a recipient confirmed, which flume records again, owes it again or notices to it again after flume host restarts, or while the store of its place's drive cannot be read. It stays proposed until the person accepts it.
