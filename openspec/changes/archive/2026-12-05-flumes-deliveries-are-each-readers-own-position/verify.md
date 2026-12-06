# Verify: flumes-deliveries-are-each-readers-own-position

Verified on `change/flumes-deliveries-are-each-readers-own-position` at
`14bf5d2`, cut from `bolt/flumes-readers-keep-their-own-positions`, on
2026-12-05.

## The whole checks

`devenv shell -- sluice exec bolt/flumes-readers-keep-their-own-positions`
ran the gate's checks, `#check-static`, for the projects that the
branch's changes since `58342ff` affect. Its outcome: **passed: 16
tasks**, exit 0, and sluice recorded the 16 results under their keys for
`14bf5d2`.

| task | outcome |
|---|---|
| `conformance:format`, `conformance:lint` | passed |
| `core:format`, `core:lint` | passed |
| `events:format`, `events:lint` | passed |
| `fakes:format`, `fakes:lint` | passed |
| `flume:format`, `flume:lint` | passed |
| `host-socket:format`, `host-socket:lint` | passed |
| `seams:format`, `seams:lint` | passed |
| `root:format` | passed |
| `nix:typecheck` | passed |

## OpenSpec

- `openspec instructions apply --change flumes-deliveries-are-each-readers-own-position --json`:
  `state` is `all_done`, the 23 tasks of `tasks.md` each `done: true`.
- `openspec validate flumes-deliveries-are-each-readers-own-position --strict`:
  `Change 'flumes-deliveries-are-each-readers-own-position' is valid`.

## The tests beside the checks

To show each scenario holds, the crates' tests and the conformance
suite's clause coverage ran beside the whole checks, through sluice:
`devenv shell -- sluice exec bolt/flumes-readers-keep-their-own-positions -- moon run seams:test core:test conformance:test conformance:coverage flume:test`.
Its outcome: 5 tasks completed, exit 0, 1120 tests passed and none
failed.

| task | outcome |
|---|---|
| `seams:test` | 146 passed, 0 failed |
| `core:test` | 124 passed, 0 failed |
| `conformance:test` | passed, `the_engine_passes_its_scenarios` and `the_fake_store_passes_the_store_scenarios` among them |
| `conformance:coverage` | every clause of Parts A and B, I1 to I8 and S1 to S131 is cited by the suite's 1315 scenarios, the clauses left to later changes named |
| `flume:test` | passed, the lib's 477 and every test binary, `store_state_dir::the_store_profile_passes_the_store_scenarios` among them |

Each test a task names ran and passed: `a_deliveries_document_round_trips`,
`whom_each_end_is_pending_for`, `owing_gives_a_later_confirm_every_earlier_delivery`,
`deliveries_are_numbered_in_order`, `a_number_after_a_let_go`,
`a_position_moves_forward_only`, `a_hand_over_moves_no_position`,
`a_confirm_on_receipt_never_passes_a_delivery_it_did_not_give`,
`a_deliveries_document_of_the_earlier_form_loses_nothing_owed`, the four
`readers_with_storage_…` tests, `an_ends_recipients_pending_expired_and_confirmed`,
`a_read_after_a_position_through_the_binary`,
`after_is_refused_beside_a_place_or_confirm`,
`a_key_confirmed_through_the_binary`,
`a_readers_place_collected_through_the_binary` and
`each_commands_help_says_its_words`.

## The specs against the work

Each delta was read against the code and the test that holds each
scenario.

### deliveries

| requirement | where it holds |
|---|---|
| The host's deliveries are one document of weir's records | `HostDeliveries` and `owing` in `crates/flume-core/src/deliveries.rs` write and read only through `weir_delivery`; "A delivery, a hand-over and a confirmation round-trip" is `a_deliveries_document_round_trips` (`crates/flume-seams/src/round_trip.rs`); "Two writes at one version" is the store seam's scenario in `crates/flume-conformance/src/seams/store.rs` |
| A place's deliveries are let go of only once no document of it stands | `let_go_where` lets go only of weir's `done` deliveries with no reader that keeps its own (`delivery.own.is_empty()`), through `let_go_of` and `let_go_of_the_gone`; "Kept until each recipient confirms", "A document a tidy moves while every place is read", "A kept document not written" and "A delivery that names a reader with storage" are scenarios of `end_delivery.rs`, beside the three `a_done_delivery_…_is_kept` tests |
| flume's log names each delivery recorded and let go of | the record line names the key, `numbered <n>`, the place, the readers and the expiry; the let-go line names the readers whose positions passed it and why; "Each delivery logged as it is recorded and let go of" asserts both lines whole |
| A message's delivery is let go of once its reader confirmed it | "Confirmed, then let go of" is `confirmed_then_let_go_of`, "Passed by a later confirm" `passed_by_a_later_confirm` (`crates/flume-conformance/src/engine/messages.rs`); "Expired and kept" holds as before |
| Each delivery takes the next number of the host's feed | weir's `record` numbers each delivery; `deliveries_are_numbered_in_order` and `a_number_after_a_let_go` |
| flume holds a position for each reader with no storage of its own | `Engine::confirm` through weir's `confirm`, `AlreadyConfirmed` writing nothing; `a_position_moves_forward_only` and `a_hand_over_moves_no_position` |
| A deliveries document written before loses nothing owed | `a_deliveries_document_of_the_earlier_form_loses_nothing_owed`: numbered 1 to 3, the second owed to `ops`, no notice, the second settle writing nothing |

### end-delivery

| requirement | where it holds |
|---|---|
| The settle delivers each end once to each recipient | `record_deliveries` records the numbered delivery to every recipient; notices and batches go only to `owed`, which `owing` gives readers with no storage alone; "A recipient that is a reader with storage" is a scenario of `end_delivery.rs` |
| A wait is by place | `waited` in `crates/flume-core/src/wait.rs` hands over only an end pending for the recipient and answers one its position passed as a read; "A restarted recipient waits again", "A wait that confirms" and "The timeout" are scenarios |
| The inbox collects what is pending | each collected end gives its delivery's key and `number`; "Collected after a restart", "Collected and confirmed" (`collected_and_confirmed`) and "A message collected" are scenarios |
| An inbox naming a place | `an_inbox_naming_a_place`: `boomdrive`'s position at the first's landing, the second's ends owed; "A name under which nothing stands" holds |
| A hand-over delivers nothing | `hand_over` confirms only where the call confirms, through `confirmed_on_receipt`; "Handed and stopped before acting" and "A notice claimed and not recorded" are scenarios |
| A recipient confirms an end by its key | "Confirmed twice", "A later key delivers the earlier" (also `owing_gives_a_later_confirm_every_earlier_delivery`) and "A key of another recipient's" are scenarios |
| A tidied place's document stays while an end is pending for a recipient | pending is `owed`, so a reader with storage holds back no tidy and no drop; "A landing with its recipient away", "Dropped while pending", "Launched again", "Kept for a recipient no pane holds" and "A reader with storage alone" are scenarios |
| A recipient takes every delivery pending for it as one prompt | `batch.rs` reads `owing_over`, which passes the host's readers with storage, and hands through weir's `deliver`; "Two messages and an end while a role works" and "Something handed before" hold |
| A confirmed end stays confirmed across a restart | "A restart while the drive's store cannot be read" (`restart.rs`): the delivery once and each recipient's position at its number |
| A call that confirms on receipt never passes a delivery it did not give | `confirmed_on_receipt` and its property test `a_confirm_on_receipt_never_passes_a_delivery_it_did_not_give`; `left_owed` in the inbox's and the wait's answers; "A named place's end after another place's", "Every owed delivery given" and "A wait behind an owed end" are scenarios |
| A reader with storage of its own reads past its own position | `Engine::read_after` reads once through weir's `read_after`, writes nothing, and gives an end whole while a document stands; "Read twice" and "An end whose place is gone" are scenarios |
| flume keeps nothing for a reader with storage of its own | `Engine::confirm` refuses it naming the reader and `--after`; status gives it under `own`; "A confirm refused" and "Status of an end for a reader with storage" are scenarios |

Two scenarios hold their requirement over a world that differs in a
detail from the scenario's words, and neither changes what the
requirement asks:

- "Every owed delivery given" runs as `east/planner`, not `ops`, since a
  message goes to a role's address; the message numbered 4, the end
  numbered 6, a delivery to another reader between them, and the
  position moving from 3 to 6 are asserted as written.
- "A wait behind an owed end" gives fix B a code end of its own owed to
  `ops` too, so A's code end, B's code end and B's landing number 1 to 3
  rather than A's 1 and B's landing 2; the test asserts A's code end
  before the landing, `ops`'s position none and the landing named left
  owed.

### command-line

| requirement | where it holds |
|---|---|
| inbox takes a place | `flume inbox --after <NUMBER>`, refused beside a place or `--confirm` naming `--after`; "A reader's place collected" is `a_readers_place_collected_through_the_binary`, "The helps" `each_commands_help_says_its_words`, "A read after a position through the binary" `a_read_after_a_position_through_the_binary`, and "--after refused beside a place or --confirm" `after_is_refused_beside_a_place_or_confirm` |
| confirm, and wait --confirm | the answer gives each key's `moved` and the position after the call; "A key confirmed through the binary" is `a_key_confirmed_through_the_binary`; "The helps of confirm and wait" is `each_commands_help_says_its_words` |

### place-status

| requirement | where it holds |
|---|---|
| Status gives what waits, what was made and what is pending | `EndStatus` gives `number`, `owed`, `confirmed` and `own`; `print.rs` prints `delivered by its position at` and keeping its own position; "A stalled place with a pending end" is `a_stalled_place_with_a_pending_end`, "The fields kept" `the_fields_kept` (`place_status.rs`), beside `an_ends_recipients_pending_expired_and_confirmed` |

### seam-contracts

| requirement | where it holds |
|---|---|
| Whom a drop's or a done's end is pending for | `EndHeld::pending` gives the delivery's `owed`, readers with no storage whose position does not reach it; "Whom each end is pending for" and "The drop confirmed" are `whom_each_end_is_pending_for` |

### store-profile

| requirement | where it holds |
|---|---|
| The host's readers with storage of their own | `readers_with_storage_of` in `crates/flume/src/host/config.rs`, the managed layer alone; the four scenarios are `readers_with_storage_stated`, `readers_with_storage_not_stated`, `readers_with_storage_refused` and `readers_with_storage_in_the_local_layer` |

### The site

`site/src/content/docs/reference/state.md` gives `deliveries.json` as
the host's feed, `configuration.md` lists `[host] readers_with_storage`
beside `ends_expire`, managed layer alone, and `commands.md` describes
`flume inbox --after`, `flume confirm`'s position and that a confirm
delivers each earlier delivery owed to its recipient.

## Outcome

The whole checks pass, every task is done, the change validates
strictly, and every requirement and scenario of its six deltas is met by
the work. The change is archived with
`openspec archive flumes-deliveries-are-each-readers-own-position --yes`.
