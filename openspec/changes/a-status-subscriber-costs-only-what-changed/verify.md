# Verification

**Outcome: the change is not ready. The gate's checks fail on two tests of `flume:test`, both of this change's making. It is not archived.**

## The gate's checks

`sluice exec bolt/flume-next` ran once, at `0b5c42064c`. It exited with 1: `failed: flume:test`. Every other task passed, and sluice recorded 14 results. An earlier call from the change's own folder ran no check, since sluice opens a repository only at its root.

`flume:test`'s library tests gave 870 passed and 2 failed. Cargo stopped there, so **the `end_to_end` tests did not run**. Tasks 2.2, 2.5, 4.1 and 4.2 rest on them, and this run proves none of those.

### 1. `served::tests::a_reach_is_said_nothing_of`

`crates/flume/src/served.rs:4533`: `assertion left == right failed: the next client`. The left is the whole status with `"running":1`, the right `{"status":{"n":1}}`.

The test's setup now holds `running(1)`, but its last assertion still expects the document that the old setup held. By its text it fails at each run. The expected value is stale, and the behavior is right.

### 2. `resident::tests::a_missed_word_mends_within_the_minute`

`crates/flume/src/resident.rs:6911`: `a document`. The subscriber's connection was closed before the minute's round sent its document.

The cause below is read from the code. It was not reproduced by a second run.

- In `connection` (`served.rs`), a subscription waits for its client's close through `next()`, which ends after `WITHIN`, 60 seconds. The subscription then returns `Ok(())`, so flume host closes an idle subscription and says nothing.
- Only a change or a round begins that wait again. The base has the same bound, but there the first word of a heard change was the end of the pass. The subscription gathered for 2 seconds after it, so its wait outlived the next pass, a minute on, by 2 seconds.
- `Heard::change` now tells `changes` as the change is heard. The subscription's 2 seconds and the watch's own 2 seconds then run side by side. The pass's word can be taken in by the same read, and the 60 seconds end at the moment that the next pass begins. The order of the two decides whether the subscriber stays.

This is no fault of the test alone. A pass tells its word only once its settle ended, so in flume host too a quiet subscriber can be closed before it. The spec says that a subscription goes on "until the client closes the connection". A subscription's wait for its client to close needs no bound; the bound is for a hello and an ask.

## OpenSpec

- `openspec instructions apply --change a-status-subscriber-costs-only-what-changed --json`: 23 of 23 tasks done, `all_done`.
- `openspec validate a-status-subscriber-costs-only-what-changed --strict`: valid.
- Each test that the tasks and the scenarios name exists.

## Requirements

"Passed" is of this run. "Not run" is a test of `end_to_end`.

| Requirement | Scenario | Proof | Result |
|---|---|---|---|
| Status reads where each fact lives and writes nothing | both | `core:test`, `conformance:test`, and a reading of `parts.rs` | holds; both suites passed |
| One status takes one reading of the places | Several base places in one status | the same | holds; both suites passed |
| One status takes one reading of each terminal | Many bases in one status | a reading of `read_terminals` | holds by reading; its test under the herdr profile was not matched to this run |
| flume host serves status and a subscription to it | A subscription | `a_subscription_gets_each_change_once` | passed, but **falls short**: an idle subscription can be closed (failure 2) |
| | Only an age grew | `an_age_that_grew_sends_no_document` | passed |
| | An ask it does not know | `an_ask_it_cannot_read_is_an_error` | passed |
| flume host reads status again at each change | One place of 200 changes | `one_changed_place_of_200_is_the_one_place_read` | not run |
| | An exit in another place | `an_exit_in_another_place_shows_in_the_same_document` | passed |
| Each change names the parts of the status that it changed | A change that names nothing | `a_change_names_its_parts` | passed |
| flume host keeps its status in parts | A document put together | `the_document_from_the_parts_is_the_whole_reads` | not run |
| | A place launched on a base place's branch | `a_base_place_gives_a_new_place_without_being_read` | passed |
| A repository is read again only where its default branch moved | The default branch stands and then moves | `a_repository_is_read_again_only_at_another_commit` | passed |
| The merge queue is asked again only about the repository that changed | A change heard in one of 30 repositories | `a_heard_change_asks_the_merge_queue_about_its_repository_alone` | passed |
| flume host reads every part at its start and once a minute | A word that was missed | `a_missed_word_mends_within_the_minute` | **failed** |
| | Rounds closer than a minute | `every_part_is_read_once_a_minute_whatever_the_rounds` | passed |
| An answer holds each change before its ask and waits for no round | An ask while the round runs | `an_ask_after_a_change_waits_for_no_round` | passed |
| | Asks after two changes | `asks_at_once_share_one_read_and_a_change_reads_it_again` | passed |

## Smaller point

The requirement on the merge queue says that between rounds it is asked "only" about the repository of a changed place and one that a change was heard in. The code also asks about a repository that a client names for the first time, and about that of a place whose agent the host's part shows ended. The code is right, and the text of the requirement leaves both out.
