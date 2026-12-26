# merge-queue-profile delta

## ADDED Requirements

### Requirement: A submit says whose submission it is

Each submit of a place SHALL name the submission it asks for: the place by its id in the stores; its launch, by its lease's launch and number, or else by the id its caller gave, if any; and the submission's number in its place. The number SHALL be the one that `SubmissionQueued` holds for it, and a submission asked again with no answer recorded SHALL carry the same one (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: Whose the submissions of three places are

- **WHEN** the engine's scenario "launch offers: a submit names its place by the store's id, and its launch" submits a place under lease 3 of `launch-a`, one launched with the id `unit-7f3a`, and one with none
- **THEN** each submit names the place's id in the store and the number 1, the first with the launch and its lease, the second with its id and no lease, and the third with neither

#### Scenario: Asked twice, its first answer lost

- **WHEN** the test `a_submission_asked_twice_carries_one_number` has a place's first submission refused, ends flume host while the merge queue has the second and gave no answer, and starts flume host again
- **THEN** the submits carry the numbers 1, 2 and 2, and `SubmissionQueued` holds 2

### Requirement: sluice's submit ask names the submission as launch

The sluice profile SHALL name the submission in the `submit` ask of a place, and of a base place by name, as `launch`, an object of `launch_id`, `place_id`, `lease_number`, `launch_event_number` and `submission_number`. `launch_id` SHALL be null where the place has none, `lease_number` where it has no lease, and `launch_event_number` always. A take is no submission of its place, so its ask SHALL hold no `launch`.

#### Scenario: By hand, under a lease, and a take

- **WHEN** the unit test `a_submit_names_whose_submission_it_is_and_a_take_none` submits a place of no launch id, one with an id and a base place by name under a lease, and takes a base in, through a stand-in sluice host that logs every ask
- **THEN** each submit's `launch` holds the five fields, with null for each that the place lacks, and the take's ask holds no `launch`

### Requirement: A place follows the entry that the answer names

A place SHALL take as its submission the entry that the answer to its submit names, an earlier one that is given back among them. The sluice profile SHALL read the commit that the submission has from the answer's `head_revision`. An answer with neither `submission_id` nor `head_revision` SHALL be read as one of the head asked for.

#### Scenario: The entry that the answer names

- **WHEN** the unit test `a_submit_follows_the_entry_that_the_answer_names` has a stand-in sluice host answer with entry 4 under an earlier `submission_id`, at the head asked for, at another, and with neither field, to a submit and to a take
- **THEN** each answer gives entry 4, and the second submit's alone is another commit's

### Requirement: A number used for another commit is passed over

Where the merge queue has a submission's number for another commit than the branch's head, flume SHALL ask again under the next number, and `SubmissionQueued` SHALL hold the number that was taken. After 20 such numbers the place SHALL wait on its caller with words that say so. An entry that a cut-off submit made of an earlier commit SHALL be neither the place's submission nor the end of its work.

#### Scenario: A commit made after a submit that a stop cut off

- **WHEN** the test `a_commit_after_a_cut_off_submit_is_submitted_under_the_next_number` stops flume host after the merge queue made a submit's entry, adds a commit to the branch, and starts flume host again, once with the entry queued and once with it landed
- **THEN** the submits carry the numbers 1, 1 and 2, the place's submission has the new commit, `SubmissionQueued` holds 2, and the place is live

### Requirement: A cut-off submit's entry waits for a head that cannot be read

While the branch's head cannot be read, flume SHALL submit nothing and end nothing for an entry that a cut-off submit made, and SHALL read both again at the next settle. A branch that is gone has no later commit, and its landed entry SHALL end the place: a base place's branch that its remote no longer holds, or of which no ref is left, and any other place's that somebody removed.

#### Scenario: The head unread after a submit that a stop cut off

- **WHEN** the engine's scenario "submit: the landing of a submit that a stop cut off" adds a commit after such a submit, whose entry has landed, and settles three times while git gives no head of the branch, then once it does
- **THEN** the place stays live with nothing submitted while the head is unread, flume's log says once what it waits on, and the next settle submits the new commit

#### Scenario: A base place's branch gone after its landing

- **WHEN** the engine's scenario "submit: a base place's landing after a submit that a stop cut off" settles three times while the branch cannot be read, then once with the branch gone: from its remote, from every ref of the host's copy, or from the repository that alone had it
- **THEN** the base place stays live while the branch cannot be read, and the next settle ends it landed with no other submit

#### Scenario: A place's branch removed after a submit that a stop cut off

- **WHEN** the engine's scenario "submit: the landing of a submit that a stop cut off ends the place" removes the branch of a place whose cut-off submit made an entry that has landed, and settles once
- **THEN** the place ends landed with no other submit
