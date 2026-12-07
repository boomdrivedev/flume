# Tasks

Each group is a heading for reading. Each task names the narrowest check
that shows it done, run as written. No task runs the repository's whole
checks or a group's, which the verify runs once
(`one-agent-codes-a-change-and-its-whole-checks-run-once-at-verify`).
The tasks stand on main's move of weir's crates to 5d17713, at 4d54d0fdd
or later, in this place's tree (design, Context).

## 1. The weir crates

- [x] 1.1 Every weir crate of `Cargo.toml` and `Cargo.lock` stands at weir's main 2e92243f08b77c88f886091d227dcce06fda879c, in place of 5d17713, and the comment above them names it and that weir-resident there answers an open store's sync health (`a-stores-sync-health-is-read-from-livestore-and-a-watch-on-its-backend`, proposed). LiveStore's crates stay at fc59ceea, and the lock moves no other package but weir-resident's new dependencies, `livestore-core` and `futures`. No generated Rust of flume-events or flume-host-socket changes. Check: `devenv shell -- cargo test -p flume --test profiles a_drives_store_is_a_folder_with_no_backend`.
- [x] 1.2 `nix/packages/git-crates.nix` holds each weir crate's revision at 2e92243f and the hash of fetchgit's tree there, taken as the file's header says. Check: `sluice exec <base> -- moon run nix:test`.
- [x] 1.3 The flake builds flume with weir at 2e92243f. Check, in the devenv shell outside sluice, since the build needs the nix daemon and the network that the gate's sandbox denies (`nix:build` in `nix/moon.yml`): `devenv shell -- moon run nix:build`.

## 2. The drive store's sync

- [x] 2.1 `crates/flume-seams/src/drive.rs` holds the types of a store's sync, named for no tool: a sync with no backend, or the cloud's, with `connected`, `waiting`, `last_error` (its `words` and `at`, RFC 3339 text in UTC) and `token_refusal`. Their serde form is `{"backend": "none"}`, or `{"backend": "cloud", "connected", "waiting", "last_error": {"words", "at"} | null, "token_refusal": <words> | null}`, with a null written for a part that is none (design, Decisions). The unit test `a_stores_sync_reads_in_its_json_form` holds each form written and read back. Check: `devenv shell -- cargo test -p flume-seams a_stores_sync_reads_in_its_json_form`.
- [x] 2.2 `DriveStore` gives `sync`, its store's sync or why it cannot give one, read with no call to the network, and its doc says so (`seam-contracts`, "The drive store gives its sync"). Each implementation answers as the design's Decisions give: the LiveStore profile reads weir-resident's `OpenStore::health` part by part, its last error's time in RFC 3339 text in UTC; `FakeDriveStore` gives the sync that a test sets with a scripting call of its own, none until a test sets one; `resident::Moving` and the test store `Strays` forward; `resident::Shut` and the fakes' `Unopened` answer why, as their other reads do; `served::SocketDrive` answers that a store's sync is read through flume host's `read` ask; and the test store `Panics` panics. The unit test `the_sync_is_weirs_health_part_by_part` in the profile's module holds the scenario "Each part of weir's health" of `drive-store-profile`, each health built as weir's plain data. Check: `devenv shell -- cargo test -p flume --lib the_sync_is_weirs_health_part_by_part`.
- [x] 2.3 The conformance suite's drive store scenarios gain `a store with no backend syncs with nothing`, citing 102 and 103: the sync of the store that the harness opens is none, before and after a commit, and the module's doc names it. The fake drive store passes it. Check: `devenv shell -- cargo test -p flume-conformance --test seams the_fake_drive_store_passes_the_drive_store_scenarios`.
- [x] 2.4 The LiveStore profile passes the drive store scenarios with the new one among them. Check: `devenv shell -- cargo test -p flume --test profiles the_drive_store_profile_passes_the_drive_store_scenarios`.
- [x] 2.5 The test `an_attached_drives_store_gives_its_sync` in `crates/flume/tests/profiles/drive_livestore.rs` holds the scenario "An attached drive's store that reaches no cloud" of `drive-store-profile`: it opens the store as `an_attached_drives_store_syncs_at_its_files_origin` does, commits one event, and reads the store's sync until it holds a last error, within a bound that fails naming the sync last seen. The file's doc names it. Check: `devenv shell -- cargo test -p flume --test profiles an_attached_drives_store_gives_its_sync`.

## 3. The stores' document

- [x] 3.1 One function of `crates/flume/src/resident.rs` builds the stores' document from the open stores, each with its id, its drive, its places and its `sync`, and from the stores that are not open, each with why. The lead's `document` and the test `Drives` of `served.rs` both build it there, and a store whose places or sync cannot be read refuses the document. The docs of `LeadAsk::Read`, `Keeps::document`, `Drives::document` and the module doc of `served.rs` give the `sync` of each open store, and `PROTOCOL`'s doc says the protocol stays 4 since the document only gains a field (`flume-store-gives-each-open-stores-sync-read-at-the-ask`, proposed). The unit test `a_read_gives_the_stores_document` expects each store's sync and the empty `closed`. Check: `devenv shell -- cargo test -p flume --lib served::tests::a_read_gives_the_stores_document`.
- [x] 3.2 The unit test `a_read_gives_each_stores_sync` in `served.rs` holds the scenario "A store with no backend and a synced store" of `command-line`. Check: `devenv shell -- cargo test -p flume --lib served::tests::a_read_gives_each_stores_sync`.
- [ ] 3.3 The end-to-end test `store_asks_flume_host` in `crates/flume/tests/commands.rs` holds the scenario "Asked through the resident" of `command-line`'s "The stores' document gives each open store's sync": the store `flume_local` holds the sync `{"backend": "none"}`. Check: `sluice exec <base> -- moon run flume:test-files -- --test commands store_asks_flume_host`.
- [ ] 3.4 `site/src/content/docs/reference/commands.md` gives each open store's `sync` in the socket's `read` ask and in `flume store`: its two forms and each part's meaning, that it is read at each ask, that the last error stays while the store is open, and both examples of the document with a `sync`, to any host's operator. Check: `sluice exec <base> -- moon run site:build`.

## 4. The change

- [ ] 4.1 The change's deltas validate and archive cleanly. Check: `sluice exec <base> -- moon run root:changes`.
