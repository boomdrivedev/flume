# Tasks

Each task names the narrowest check that shows it done.

## 1. The document's token

- [ ] 1.1 In `crates/flume-seams/src/held.rs`, `HeldDocument::token` gives `/place/token` of the document as kept, none where it holds none, as `trace` and `drive` give theirs. `crates/flume-seams/src/round_trip.rs` holds `a_document_gives_the_token_its_place_holds`: a held state with the token `0a1b2c3d` gives a document whose `token()` is `0a1b2c3d` after `read_document`, and one with no token gives none. Check: `devenv shell -- cargo test -p flume-seams a_document_gives_the_token_its_place_holds`.

## 2. The let-go of the gone

- [ ] 2.1 In `crates/flume-core/src/deliveries.rs`, `Engine::let_go_of_the_gone` lists the standing tokens from `self.profile.read_every()`, each document's `HeldDocument::token`, in two reads, the second begun once the first ended, and never from the join. A done delivery is let go of only where its key's second segment, split at `/`, is a token of neither read. Its doc comment says so. The test `a_done_delivery_of_a_document_a_tidy_moves_during_the_read_is_kept` holds as before. Check: `devenv shell -- cargo test -p flume-core deliveries::tests::a_done_delivery_of_a_document_a_tidy_moves_during_the_read_is_kept`.
- [ ] 2.2 `crates/flume-core/src/deliveries.rs` holds `a_done_delivery_of_a_place_whose_drive_store_cannot_be_read_is_kept`, as the `deliveries` delta's "A drive's store that cannot be read" says: the fake drive store made unreadable, two let-gos keep the confirmed delivery and log nothing, and after the document is removed the next let-go lets it go, its log line naming `ops` and `no document of its place stands`. Check: `devenv shell -- cargo test -p flume-core deliveries::tests::a_done_delivery_of_a_place_whose_drive_store_cannot_be_read_is_kept`.
- [ ] 2.3 `crates/flume-core/src/deliveries.rs` holds `a_done_delivery_of_a_place_the_drive_store_holds_no_launch_of_is_kept`, as the `deliveries` delta's "A document whose place flume's store does not hold" says: the fake drive store readable and holding no launch of the place, a let-go keeps the confirmed delivery and logs nothing. Check: `devenv shell -- cargo test -p flume-core deliveries::tests::a_done_delivery_of_a_place_the_drive_store_holds_no_launch_of_is_kept`.

## 3. The restart

- [ ] 3.1 `crates/flume-conformance/src/engine/restart.rs` holds the scenario "restart: an end each recipient confirmed is recorded and noticed again to neither when the first settle after the restart cannot read the drive's store", citing `43` and `77`, as the `end-delivery` delta's "A restart while the drive's store cannot be read" says: a fix for `ops` and `boomdrive` delivers code, each is handed it by notice and confirms it, the host restarts, the first settle of the rebuilt engine runs with the world's drive store unreadable, and two settles run once it reads again. Status gives code's end confirmed by both under its one key, the host's deliveries hold the delivery once with two confirmations, the fake terminal records no second notice, and the log holds no line letting go of it or recording it again. Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios` and `sluice exec <base> -- moon run conformance:coverage`.

## 4. The site

- [ ] 4.1 In `site/src/content/docs/reference/state.md`, the row of `deliveries.json` says that a record that stands keeps its deliveries whether or not flume's store of its drive can be read, so a restart of flume host sends no confirmed end again. Check: `sluice exec <base> -- moon run site:build`.
