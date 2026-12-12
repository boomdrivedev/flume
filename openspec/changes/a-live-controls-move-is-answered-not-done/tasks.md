# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The specs

- [ ] 1.1 The delta specs of `live-controls`, `streams`, `drive-store-profile`, `drive-stores` and `seam-contracts` hold each requirement within OpenSpec's bound as the archive writes it. Check: `devenv shell -- moon run root:changes`.

## 2. A move is answered not done

- [ ] 2.1 `answer_controls` in `crates/flume-core/src/live_controls.rs` answers a `move` of a live place that this host holds not done, its words naming the place's stream and that the launch fixes a place's stream, and writes nothing; a move of a place whose work is over, of a place this host holds no document of, and of a place the store lacks are taken as each control of a place is (design: "A move is answered not done, by the host that holds the place"). `Engine::move_stream` goes. The engine scenarios `a_move_is_answered_not_done` and `a_live_controls_move_keeps_the_launchs_stream` in `crates/flume-conformance/src/engine/live_controls.rs` hold the `live-controls` scenario "A move answered not done" and the `streams` scenario "A live control's move of the place". Check: `devenv shell -- cargo test -p flume-conformance --test engine flume_host_does_each_live_control`.
- [ ] 2.2 `StreamFrom::Control` goes from `crates/flume-seams/src/host.rs` with `round_trip.rs`'s case of it, the words of it in `crates/flume-core/src/launch.rs` and `crates/flume/src/commands/print.rs`, and the exception in `crates/flume-core/src/accounts.rs` that kept an intent's affinity off it. Check: `devenv shell -- cargo test -p flume-seams --test round_trip`.

## 3. The store holds no stream now

- [ ] 3.1 The `Places` fold in `crates/flume-events/src/places.rs` keeps no move and changes no place at a live control, and `PlaceFacts::stream` goes. `crates/flume-events/tests/places.rs` holds `a_live_control_changes_no_place`, which folds a launch with a move and its answer done and equals the fold of the launch alone. Check: `devenv shell -- cargo test -p flume-events --test places`.
- [ ] 3.2 `drive::facts_of_held` in `crates/flume-core/src/drive.rs` gives no stream now, and `crates/flume-conformance/src/engine/drive_store.rs` compares status and the store with no stream now, its scenario of a moved place gone. Check: `devenv shell -- cargo test -p flume-conformance --test engine the_drive_store_agrees_with_status`.
- [ ] 3.3 The seam scenario `a_control_and_its_answers` in `crates/flume-conformance/src/seams/drive.rs` holds the `seam-contracts` scenario "A control and its answers read back". Check: `devenv shell -- cargo test -p flume-conformance --test seams the_fake_drive_store_passes_the_drive_store_scenarios`.
- [ ] 3.4 The `places` table of `crates/flume/src/profiles/drive/livestore.rs` holds no `stream_now`, and `LiveControlAnswered`'s materializer changes no place. `the_tables_give_what_the_events_mean` in `crates/flume/tests/profiles/drive_livestore.rs` holds the `drive-store-profile` scenario "A place with a move answered not done", and `the_drive_store_profile_passes_the_drive_store_scenarios` passes the seam's scenarios of 3.3. Check: `devenv shell -- cargo test -p flume --test profiles drive_livestore`.

## 4. The site

- [ ] 4.1 The site's `reference/state.md` says that a move is answered not done since the launch fixes a place's stream, that a place's document records only a priority's control, and that a place's row holds no stream now; and `reference/commands.md`'s `flume store` document gives no place's `stream`. Check: `devenv shell -- prose`.
