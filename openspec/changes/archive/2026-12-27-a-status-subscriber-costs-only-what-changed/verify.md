# Verification

**Outcome: the work meets its specs by reading, and lint, format and OpenSpec pass. No test was run on this head.** The tests run on the Mac Studio, on the bolt's newest head, by the person's word of 27 December 2026.

## Checks

Read and checked at `40ee3e1d1b`, which holds `bolt/flume-next` at `ac007e0`.

| Check | Result |
|---|---|
| `sluice exec bolt/flume-next -- moon run core:format flume:format root:format core:lint flume:lint` | all five passed; clippy also type-checks the tests |
| `openspec instructions apply --change a-status-subscriber-costs-only-what-changed --json` | 26 of 26 tasks done, `all_done` |
| `openspec validate a-status-subscriber-costs-only-what-changed --strict` | valid |
| the whole gate, `sluice exec bolt/flume-next` | begun, then ended on that word before it gave a result; not run again |

The gate last ran to a result at `0b5c42064c`. Every task but `flume:test` passed there. `flume:test` gave 870 passed and 2 failed in the library, and stopped before its `end_to_end` tests. Since then the branch has changed `served.rs`, and has taken in the bolt.

## The two failures of that run

Both are mended by reading, in `9ecb06b6e1`. Neither test has run since.

- `a_reach_is_said_nothing_of` expected a stale document. It now expects the status that the test's host holds.
- `a_missed_word_mends_within_the_minute` lost its connection, since a subscription waited for its client's close under the 60 seconds of a hello. `connection` in `served.rs` now reads the client's lines with no bound once it has subscribed. `a_quiet_subscription_stays_until_its_client_closes_it` is the new test of it.

## The merge with the bolt

`9ed39ac170` had two conflicts, and both are resolved rightly by reading. `flume-core` exports `Remembered` beside `HeldKind` and `KindsHeld`. The open store that tells of each commit, `Telling`, passes `merge_requests` on to the store it wraps. No code that came with the bolt moves a counter of changes past `Changes`.

## Requirements

Each was held against the code and against the test that its scenario names. Each named test exists and asserts what its scenario says.

| Requirement | Where it is met | Proof |
|---|---|---|
| Status reads where each fact lives and writes nothing | `Engine::read_parts`, `repository_reads` | conformance suite |
| One status takes one reading of the places | `Engine::status_of` | conformance suite |
| One status takes one reading of each terminal | `read_shown_and_host`, `read_terminals` | by reading alone |
| flume host serves status and a subscription to it | `served.rs`, `connection` | `a_subscription_gets_each_change_once`, `an_age_that_grew_sends_no_document` |
| flume host reads status again at each change | `Kept::asks`, `moved_lives` | `one_changed_place_of_200_is_the_one_place_read` (never run by the gate), `an_exit_in_another_place_shows_in_the_same_document` |
| A subscription stays open however long nothing changes | `served.rs`, `connection` | `a_quiet_subscription_stays_until_its_client_closes_it` (never run by the gate) |
| Each change names the parts of the status that it changed | `Named`, `Telling`, `named_by` | `a_change_names_its_parts` |
| flume host keeps its status in parts | `parts.rs`, `Keeper` | `the_document_from_the_parts_is_the_whole_reads` (never run by the gate), `a_base_place_gives_a_new_place_without_being_read` |
| A repository is read again only where its default branch moved | `stands_at_its_commit` | `a_repository_is_read_again_only_at_another_commit` |
| The merge queue is asked again only about the repository that changed | `repository_reads`, `Ask::of` | `a_heard_change_asks_the_merge_queue_about_its_repository_alone` |
| flume host reads every part at its start and once a minute | `Keeper::rounds_until` | `every_part_is_read_once_a_minute_whatever_the_rounds`, `a_missed_word_mends_within_the_minute` (failed at `0b5c42064c`) |
| An answer holds each change before its ask and waits for no round | `Keeper::status`, `Kept::take_every` | `an_ask_after_a_change_waits_for_no_round`, `asks_at_once_share_one_read_and_a_change_reads_it_again` |

Where the table marks no other result, the test passed at `0b5c42064c`, before the merge with the bolt.

`flume-host-answers-status-from-the-status-it-keeps` is accepted in Boom at 1b792c7962da, the version that this change relies on.

## Runs owed

The whole of `flume:test` and `core:test`, on the bolt's newest head. Look first at `the_document_from_the_parts_is_the_whole_reads`: it compares the kept status with a whole read after each kind of change, and no gate run has reached it. Then:

- `one_changed_place_of_200_is_the_one_place_read`, `a_turn_names_its_place_before_its_answer` and `a_status_ask_takes_in_each_message_that_stands`, in `end_to_end`;
- `a_missed_word_mends_within_the_minute`, `a_quiet_subscription_stays_until_its_client_closes_it` and `a_reach_is_said_nothing_of`, in the library.
