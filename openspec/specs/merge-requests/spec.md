# merge-requests Specification

## Purpose
A base place's merge asked for in flume's store by the place's launch and a number, and taken back the same way: which host does the request, when it submits, and the status by which flume's store says what became of it.

## Requirements

### Requirement: A request to merge submits its base place once

The host that holds the base place of a request's launch SHALL submit it, as its caller's retry of the submission does, where the branch stands at the request's `head`. It SHALL then say `queued`, with the place and that head. A request made again under its number is the same request, and SHALL submit nothing more, after a restart too. (`a-base-place-is-submitted-only-on-its-callers-retry-once-no-place-on-it-is-live`, `every-act-of-flume-is-safe-to-repeat`).

#### Scenario: A request for a base place whose work has landed

- **WHEN** the engine scenario `a_request_submits_its_base_place` launches `train--spring` by the launch id `lch-1`, lands a change on it, commits `v9.MergeRequested` of `lch-1`, number 1, at the branch's head to the fake drive store of `local`, and does the requests over the fakes
- **THEN** the fake merge queue logs one submit of `train/spring` by its name to `main`, and the store holds one status of request 1, `queued`, with the place's id, that head, no active place and no reason

#### Scenario: The same request twice

- **WHEN** the engine scenario `a_request_made_twice_is_one` commits the event of request 1 twice and does the requests three times
- **THEN** the fake merge queue logs one submit, and the store holds one status

#### Scenario: A restart before the status

- **WHEN** the engine scenario `a_request_cut_off_before_its_status` does a request while the fake drive store refuses each `v9.MergeStatusChanged`, and a core built afresh over the same stores does the requests again once the store takes them
- **THEN** the fake merge queue logs one submit, and the store holds one status, `queued`

### Requirement: A submission made before its status is said as it stands

Where a request's submission was made and its status was not written, flume SHALL submit nothing, and SHALL say `queued` while the merge queue has the submission or a fix or a named entry works for it, else how it ended (`an-act-with-no-recorded-end-is-looked-at-before-it-is-repeated`).

#### Scenario: The submission failed before the status

- **WHEN** the engine scenario `a_request_decided_before_its_status` does request 1 while the fake drive store refuses each `v9.MergeStatusChanged`, the submission of a base place whose kind names no fix fails and is settled, and a core built afresh does the requests twice once the store takes them
- **THEN** the fake merge queue logs one submit in all, and the store holds one status, `failed`, with the merge queue's words in its reason
- **AND** request 2 at the same head is then submitted, and is `queued`

#### Scenario: A fix works before the status

- **WHEN** the engine scenario `a_request_mended_before_its_status` does the same where the submission conflicts and the kind's fix works, and lands the fix after the next run
- **THEN** the store holds `queued` while the fix works and then `head-changed`, never `blocked`, and the fake merge queue logs one submit in all

### Requirement: A request waits for the places on the branch

While a place on the base place's branch is being made or is live, a request SHALL queue nothing, and flume SHALL say `blocked`, with each such place's id in `active_places` and its name in the reason. A request made after its `blocked` under the same number SHALL be done anew, at the `head` that it then gives.

#### Scenario: A change still works

- **WHEN** the engine scenario `a_request_while_a_place_works_is_blocked` commits request 1 while a change on `train/spring` works, and does the requests twice
- **THEN** the fake merge queue logs no submit, and the store holds one status, `blocked`, with the change's id and its name in the reason

#### Scenario: Asked again once the change landed

- **WHEN** the same scenario lands the change, commits request 1 again at the branch's new head, and does the requests
- **THEN** the fake merge queue logs one submit, and the newest status is `queued` at the new head

### Requirement: A request names the commit that its caller judged

Where the branch stands at another commit than the request's `head`, flume SHALL queue nothing and say `head-changed`, with the commit that the branch stands at, and both commits in the reason.

#### Scenario: The branch moved

- **WHEN** the engine scenario `a_request_at_another_head` commits request 1 at a commit that `train/spring` no longer stands at, and does the requests
- **THEN** the fake merge queue logs no submit, and the store holds one status, `head-changed`, whose `head` is the branch's and whose reason names both commits

### Requirement: A request that can never be done is rejected with its reason

flume SHALL say `rejected`, with its reason, and queue nothing, for a request whose launch no place of the store has, with a null `place`; whose place is no base place; whose place's work ended with nothing landed; or whose submission the merge queue refuses, in the merge queue's words.

#### Scenario: A launch that the store does not hold

- **WHEN** the engine scenario `a_request_of_a_launch_nobody_made` commits a request of `lch-none` and does the requests twice
- **THEN** the store holds one status, `rejected`, whose `place` is null and whose reason names `lch-none`

#### Scenario: A place that is no base place

- **WHEN** the engine scenario `a_request_of_a_place_with_stages` commits a request of a change's launch and does the requests
- **THEN** the store holds `rejected`, its reason saying that the place is no base place, and the change is not submitted by it

#### Scenario: A dropped base place

- **WHEN** the engine scenario `a_request_of_a_dropped_base_place` drops `train--spring` and then commits a request of its launch, once before and once after the host lets the place go
- **THEN** each request is `rejected`, its reason saying that the place's work is over

#### Scenario: The merge queue refuses the submission

- **WHEN** the engine scenario `a_request_the_merge_queue_refuses` has the fake merge queue refuse the submit with `main takes no work`
- **THEN** the store holds `rejected` with those words

### Requirement: A request is left where its host cannot know yet

flume SHALL write no status, and do the request again at a later run, while a take of the place's base is open, while the branch's head cannot be read, or while whether the submission was made is not known. A host SHALL leave a request of a place that another host registered, and write nothing of it.

#### Scenario: A take is open

- **WHEN** the engine scenario `a_request_while_a_take_is_open` commits request 1 while the fake merge queue holds `train--spring`'s take, does the requests, then ends the take with nothing to merge and does them again
- **THEN** the first run writes no status and submits nothing, and the second says `queued`

#### Scenario: The branch cannot be read

- **WHEN** the engine scenario `a_request_whose_branch_cannot_be_read` does request 1 while the head of `train/spring` cannot be read, and again once it can
- **THEN** the first run gives why and writes no status, and the second says `queued`

#### Scenario: Another host's place

- **WHEN** the engine scenario `a_request_of_another_hosts_place` commits a request of a launch whose base place the store holds and this host never registered
- **THEN** this host submits nothing and writes no status

### Requirement: The store says how a queued request ended

After `queued`, flume SHALL say `merged` once the place's submission landed. Where it left the merge queue unlanded and the place waits on its caller, no fix of it live, flume SHALL say `head-changed` where the branch moved past the request's `head`, else `failed` with the words that the place waits with. While a fix works or a named entry is queued, `queued` SHALL stand. flume SHALL submit nothing again on its own.

#### Scenario: It landed

- **WHEN** the engine scenario `a_queued_request_lands` lands the submission of request 1, settles and does the requests twice
- **THEN** the store holds `queued` and then one `merged` with no reason, and the place's end is `landed`

#### Scenario: A fix landed on the branch

- **WHEN** the engine scenario `a_fix_moves_the_branch_of_a_queued_request` has the submission conflict with `main`, does the requests while the kind's fix works, lands the fix and does the requests again
- **THEN** no status is written while the fix works; then the store holds one `head-changed` with the branch's new head, and the fake merge queue logs one submit in all

#### Scenario: Past the fixes' bound

- **WHEN** the engine scenario `a_request_past_its_fixes_bound` has the submission of a base place whose kind names no fix fail
- **THEN** the store holds `failed`, its reason the words that the place waits on its caller with

### Requirement: A request taken back is withdrawn

A cancel, `v9.MergeCancelRequested`, SHALL name a request by its launch and number. The host that holds the place SHALL withdraw its submission from the merge queue and say `canceled` once the merge queue holds it no more. While a withdrawal is asked and not yet done, flume SHALL write nothing and look again at a later run. Where nothing of the request is queued, flume SHALL say `canceled` at once.

#### Scenario: Withdrawn

- **WHEN** the engine scenario `a_canceled_request_is_withdrawn` cancels request 1 while the fake merge queue holds its submission waiting, and does the requests
- **THEN** the fake merge queue logs one withdraw, the newest status is `canceled`, a change launches on `train/spring` again, and request 2 at the branch's head is then `queued`

#### Scenario: A withdrawal that is not yet done

- **WHEN** the engine scenario `a_withdrawal_that_is_asked` has the fake merge queue answer the withdraw as asked, does the requests, and then has the queue let the submission go
- **THEN** no status is written before the submission is out, and `canceled` is written once after it, and never `failed`

#### Scenario: Canceled while a fix works

- **WHEN** the engine scenario `a_request_canceled_while_its_fix_works` cancels request 1 after its submission conflicted and while the fix works
- **THEN** the fake merge queue logs no withdraw, the store says `canceled`, and the fix works on

### Requirement: A cancel that comes after the landing says merged

Where the submission landed before it could be withdrawn, flume SHALL say `merged` with the reason that the merge came before the cancel, and `canceled` never.

#### Scenario: The landing came first

- **WHEN** the engine scenario `a_landing_before_the_cancel` cancels request 1 and has the fake merge queue land the submission before flume asks it to withdraw
- **THEN** the store holds one `merged`, its reason saying that the merge came before the cancel, no `canceled`, and the place's end is `landed`

### Requirement: A cancel asked twice is one act, and one of no request says so

flume SHALL answer a second cancel of a request with nothing more. A cancel of a number that no request made SHALL be answered `canceled`, its reason saying that flume took no such request, with a null `place` where the store holds no place of the launch. A request that comes after its cancel SHALL do nothing.

#### Scenario: Canceled twice

- **WHEN** the engine scenario `a_request_canceled_twice` cancels request 1 twice and does the requests after each
- **THEN** the fake merge queue logs one withdraw, and the store holds one `canceled`

#### Scenario: Canceled before it is asked

- **WHEN** the engine scenario `a_cancel_of_a_request_never_made` cancels request 4 of `lch-1`, does the requests, then commits request 4 and does them again
- **THEN** the store holds one status of request 4, `canceled`, its reason saying that flume took no such request, and the fake merge queue logs no submit

### Requirement: A cancel leaves a later request alone

A cancel of a request SHALL withdraw nothing while a request of the same launch with a higher number, itself not canceled, has the newest status `queued`. The canceled request SHALL be said `canceled`.

#### Scenario: An older request canceled late

- **WHEN** the engine scenario `a_cancel_of_an_older_request` has requests 1 and 2 both `queued` for one submission, and cancels request 1
- **THEN** the fake merge queue logs no withdraw, request 1 is `canceled` and request 2 stays `queued`

### Requirement: flume host does each request through its store's wait

flume host's lead SHALL do the requests of each store it serves, one at a time in the store's settled order, at its start and once a minute, each time after its live controls, at each wake of weir-resident's wait on the open requests, and, while a request is not over, as a place's settle ends. Where a wait cannot be taken, the lead SHALL say so once and do the requests at its other runs. A `read` ask's run SHALL do none.

#### Scenario: A request that the store brings

- **WHEN** the unit test `a_merge_request_the_store_holds_wakes_the_lead` starts flume host's lead in weir-resident's kit over an open store of `local`, and commits a request of a launch that the store does not hold as the store's sync would bring it, with no settle asked
- **THEN** the store holds its status `rejected` before the wait's minute

#### Scenario: A read ask

- **WHEN** the unit test `a_read_of_every_place_does_no_merge_request` reads every place of a store that holds an open request
- **THEN** the store holds no status of it
