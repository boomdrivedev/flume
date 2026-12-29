# Spec Delta

## ADDED Requirements

### Requirement: The merge queue's withdraw

The merge queue seam SHALL give withdraw: given a repository, a base and the id of an entry of that base's queue, the entry taken out of the queue. It SHALL answer withdrawn, also where the entry was withdrawn before; asked, where the merge queue takes it out later; decided, where the entry left the queue by landing or failing first; or refused, with the words. It SHALL hold no wait. A profile that cannot withdraw SHALL be refused, saying so (203).

#### Scenario: An open entry withdrawn

- **WHEN** the merge queue seam's scenario "withdraw takes an open entry out, and again changes nothing" submits a branch that the queue holds, withdraws its entry by its id twice, and reads it by its id
- **THEN** both answers are withdrawn, and the entry reads withdrawn (203)

#### Scenario: A landed entry

- **WHEN** the merge queue seam's scenario "withdraw of a landed entry says it was decided" lands a submission and then withdraws its entry
- **THEN** the answer is decided, and the entry reads landed with its commit (203)

#### Scenario: A profile that keeps the seam's default

- **WHEN** the unit test `a_merge_queue_that_keeps_the_seams_default_withdraws_nothing` asks withdraw of a merge queue that implements none
- **THEN** it is refused, naming the entry and that its profile cannot withdraw it (203)

### Requirement: The drive store gives its requests to merge

The drive store seam SHALL give each request to merge that its store holds, by its launch and number, in the order of its first event: the `head` and the time of the request that stands, or none for a cancel alone; whether it is canceled; whether it is open; and each status in the store's order. It SHALL count a request and a cancel only once settled. A store that wraps another SHALL forward it.

#### Scenario: Requests, cancels and statuses read back

- **WHEN** the drive store scenario `merge_requests_and_their_statuses` commits request 1 of a launch, its status `blocked`, request 1 again at another head, its status `queued`, its cancel, and a cancel of request 2, reading the requests after each
- **THEN** request 1 is open at its first head, then not open, then open at the second head, then not open, then open and canceled; and request 2 is open, canceled and holds no head

### Requirement: The drive store takes each status of a request once

The drive store seam's commit SHALL drop a `v9.MergeStatusChanged` that says what the newest status of its request says, whatever its time, and one that follows `canceled` or `merged`. It SHALL refuse the whole commit where a status names a request that the store holds neither a request nor a cancel of, naming the launch and the number.

#### Scenario: A repeated and a stray status

- **WHEN** the drive store scenario `a_status_of_a_merge_request_is_taken_once` commits request 1, its `queued` twice, its `canceled`, a late `queued`, and a `queued` of request 9, which nobody made
- **THEN** the store takes one `queued` and one `canceled`, and the last commit is refused naming the launch and 9
