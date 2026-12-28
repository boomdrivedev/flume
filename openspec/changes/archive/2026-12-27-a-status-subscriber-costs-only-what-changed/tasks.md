# Tasks

`<base>` is the branch that this place was cut from and lands on. A check that names a test passes only where that test ran, since cargo also passes where a name fits no test.

## 1. The core reads parts

- [x] 1.1 `flume-core` reads a status as parts and puts it together from them (design, decision 1): `PlacePart` holds a place's held state, the facts read through seams and the moment of the read, a place that does not read is a part with why, and `Engine::status` gives the answers it gave. Places read together share one ask of each repository's merge queue and one reading of each terminal. Check: `sluice exec <base> -- moon run core:test`.
- [x] 1.2 What a place's status takes from other places and from the deliveries is worked out as the parts are put together, with no seam of a place called. Check: `sluice exec <base> -- moon run core:test-files -- a_base_place_gives_a_new_place_without_being_read`, a new test that launches a fix on a kept base place's branch and reads the fakes' logs.
- [x] 1.3 The host's part is read from the kept parts, and reads no place and no repository. It names each place whose start's life differs from the one in its part (decision 2). Check: `sluice exec <base> -- moon run core:test-files -- the_hosts_part_reads_no_place_and_names_each_exit`, a new test.
- [x] 1.4 A repository's part holds what its commit gives apart from what the merge queue answers, and the revision its binding was read at, and the core says through the history seam whether its default branch stands there still (decision 5). A part that could not be read never does. Check: `sluice exec <base> -- moon run core:test-files -- a_repositorys_part_stands_at_its_commit`, a new test with a branch at `origin`, one with no `origin`, and one unread.
- [x] 1.5 The answers for one place, for each line and with repositories named are put together from the same parts, and each age is the part's own plus the time since its read (decision 7). Check: `sluice exec <base> -- moon run core:test-files -- each_form_of_ask_is_put_together_from_the_parts`, a new test that moves the fake clock by 30 seconds between the read and the answer.

## 2. Each change says what it changed

- [x] 2.1 `Changes` and `Named` stand in `crates/flume/src/kept_status.rs`, and a commit, a file event, a store's open or shut and a change of unknown extent name the parts of the design's table. The other followers of `changed` hear each change as before. Check: `sluice exec <base> -- moon run flume:test-files -- --lib a_change_names_its_parts`, a new test.
- [x] 2.2 A turn of a place's queue names its place before its asker is answered, and so does what the process alone remembers of a place. Check: `sluice exec <base> -- moon run flume:test-files -- --test end_to_end a_turn_names_its_place_before_its_answer`, a new test over a real store.
- [x] 2.3 Each settle of a place names it as the settle ends, a pass names the host's part, and a change heard in the merge queue names its repository and each place there that its merge queue can move. Check: `sluice exec <base> -- moon run flume:test-files -- --lib a_settle_and_a_heard_change_name_their_places`, a new test in `resident.rs`.
- [x] 2.4 The stamp of the held state is taken for each place's folder and for the rest, and names only what moved. Check: `sluice exec <base> -- moon run flume:test-files -- --lib the_stamp`, which runs `the_stamp_moves_with_the_held_state_alone` and a new test, `the_stamp_names_the_folder_that_moved`.
- [x] 2.5 The look for messages before a status ask lists the folders of the places, and asks the core only for a place where a message stands. Check: `sluice exec <base> -- moon run flume:test-files -- --test end_to_end a_status_ask_takes_in_each_message_that_stands`.

## 3. flume host keeps the parts

- [x] 3.1 The keeper of `kept_status.rs` takes the place of `served::Kept`: an ask is served from the parts, waits only for a read of those that a change before it named, and shares that read with the asks beside it (decision 4). Check: `sluice exec <base> -- moon run flume:test-files -- --lib asks_at_once`, which runs `asks_at_once_share_one_read_and_a_change_reads_it_again`, now with changes of two places, and `a_status_ask_takes_in_each_message_that_stands_for_asks_at_once`.
- [x] 3.2 The round's read runs apart from the asks' reads, and never replaces what a later read gave. Check: `sluice exec <base> -- moon run flume:test-files -- --lib an_ask_after_a_change_waits_for_no_round`, a new test.
- [x] 3.3 A change heard in a repository has its binding and kinds read again only where its default branch stands at another commit. A repository that no subscription names, and no ask named since the last round, has no part. Check: `sluice exec <base> -- moon run flume:test-files -- --lib a_repository_is_read_again_only_at_another_commit`, a new test.
- [x] 3.4 Between rounds the merge queue is asked only about the repository of a place that is read, one that a change was heard in and one that a client names while no part of it is kept, once for its places and its part together, and the host's part and the putting together ask it nothing (decision 8). Check: `sluice exec <base> -- moon run flume:test-files -- --lib a_heard_change_asks_the_merge_queue_about_its_repository_alone`, a new test over 30 repositories.
- [x] 3.5 flume host reads every part at its start, before it answers a status ask, and again with the first pass that begins `--every` or more after the last such read began, whatever the count of passes. Check: `sluice exec <base> -- moon run flume:test-files -- --lib every_part_is_read_once_a_minute_whatever_the_rounds`, a new test on a paused clock.
- [x] 3.6 A round that moved a part wakes each subscription, so a change that nobody told of reaches it within the minute. Check: `sluice exec <base> -- moon run flume:test-files -- --lib a_missed_word_mends_within_the_minute`, a new test on a paused clock.
- [x] 3.7 A subscription sends a document only where it differs from the last one sent, its ages left out. Check: `sluice exec <base> -- moon run flume:test-files -- --lib an_age_that_grew_sends_no_document`, a new test.
- [x] 3.8 A subscription still gets each change once, and the changes of two seconds in one document. Check: `sluice exec <base> -- moon run flume:test-files -- --lib a_subscription_gets_each_change_once`.
- [x] 3.9 A place whose agent the host's part shows started or ended is read with the change that found it, and the same document holds both (decision 2). Check: `sluice exec <base> -- moon run flume:test-files -- --lib an_exit_in_another_place_shows_in_the_same_document`, a new test.
- [x] 3.10 A subscription waits for its client's close with no bound, so one with no change for minutes stays open and still gets the next change (decision 9). Check: `sluice exec <base> -- moon run flume:test-files -- --lib a_quiet_subscription_stays_until_its_client_closes_it`, a new test on a paused clock.
- [x] 3.11 A client that only reached flume host is said nothing of, and the next client gets the status that the test's host holds. Check: `sluice exec <base> -- moon run flume:test-files -- --lib a_reach_is_said_nothing_of`.

## 4. The proof over the socket

- [x] 4.1 The document put together from the kept parts equals one whole read of the core's at the same moment, over flume host's socket and the fakes: after a change of a place, a launch, a tidy, a confirm and a change of the host, for every place, one place, each line, and with repositories named. Check: `sluice exec <base> -- moon run flume:test-files -- --test end_to_end the_document_from_the_parts_is_the_whole_reads`, a new test in `crates/flume/tests/profiles/kept_status.rs`.
- [x] 4.2 With 200 places in 30 repositories and a subscriber that names the 30, a commit of one place gives a document that holds it, and the fakes' logs count one place read, once, no repository opened for its part, and no ask of the merge queue about any of the other 29. Check: `sluice exec <base> -- moon run flume:test-files -- --test end_to_end one_changed_place_of_200_is_the_one_place_read`, a new test beside 4.1's that counts reads and asserts no time.

## 5. The words

- [x] 5.1 The module texts of `served.rs`, `status.rs` and `repository.rs` say that flume host keeps parts, what names them and when all are read, and name `flume-host-answers-status-from-the-status-it-keeps`. Check: `sluice exec <base> -- moon run flume:lint core:lint`.
- [x] 5.2 `site/src/content/docs/reference/commands.md` says under `flume host` which part each change has read again, that everything is read at the start and once a minute, and that a grown age sends no document. Check: `sluice exec <base> -- site-build`.

## 6. The bolt's head

- [x] 6.1 The branch holds `bolt/flume-next` at `ac007e0`: `flume-core` gives both `Remembered` and the host's kinds, `HeldKind` and `KindsHeld`, and flume host's open store, which tells of each commit, gives its requests to merge. Check: `sluice exec <base> -- cargo clippy --workspace --all-targets -- -D warnings`.
