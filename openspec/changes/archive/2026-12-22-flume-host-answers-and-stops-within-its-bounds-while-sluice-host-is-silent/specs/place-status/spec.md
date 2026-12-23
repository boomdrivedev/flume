# Spec Delta

## ADDED Requirements

### Requirement: A status answer gives the merge queue ten seconds in all

One status answer SHALL wait for the merge queue 10 seconds at most in all: for every repository, every checkout and every line of its answers together, the host's fetcher's copies among them. Once they pass, it SHALL wait for no more of it, so flume host answers each status ask within its client's 60 seconds, an ask that waits for a second read among them (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: Every read of one answer shares the bound

- **WHEN** the unit test `every_read_of_a_status_shares_one_bound` asks status of three places of two repositories, a standing role's place with a checkout, and a repository by its folder, over a fake merge queue and a fake fetcher that log each read's bound
- **THEN** every read logged names one and the same moment, 10 seconds after the status was asked

### Requirement: Status gives the merge queue's part as last read, with its age

Where the merge queue does not answer within a status answer's bound, status SHALL give each submission, and the copies of each place, checkout and repository, as flume host last read them, with `last_read`: when, its `age` in seconds at the ask, and words saying why none is newer. With no such read, they SHALL be could not read, with those words. A part read in time SHALL have no `last_read` (`a-read-holds-each-change-before-its-ask-and-waits-for-no-pass`).

#### Scenario: A silent merge queue after a read

- **WHEN** the engine scenario `status: a merge queue that does not answer leaves its part as last read, with its age` reads the status of a submitted fix and of its repository at 1,000 seconds, has the fake merge queue go silent with its words, and reads both again at 1,060
- **THEN** the first answer has no `last_read`, and the second gives the fix's submission and copies and the repository's copies as the first did, each with a `last_read` at 1,000 with an `age` of 60 and those words, and names nothing in `cannot_read`

#### Scenario: A silent merge queue never read

- **WHEN** the same scenario reads the status of a fix whose fake merge queue was silent from the start
- **THEN** its submission and its copies are could not read with the merge queue's words, it has no `last_read`, and every other fact of the fix is given

#### Scenario: Printed for a person

- **WHEN** the unit test `a_part_last_read_is_printed_with_its_age` prints a place whose `last_read` is 60 seconds old
- **THEN** the lines say that the merge queue's part is as last read 60 seconds ago, with the words saying why

## MODIFIED Requirements

### Requirement: Status reads where each fact lives and writes nothing

Status SHALL read each fact of a deliverable, a change or a submission
from its seam when asked, at one head per place, keeping none between
asks but a base's records with their version until it moves and the
merge queue's part as last read, and SHALL start, send and write
nothing (57, 58; flume-reads-sluices-records-on-sluice-hosts-socket).
It SHALL read its places side by side, ask each repository's merge
queue once for all its places, and read each live agent once (58, 99,
139, C.6).

#### Scenario: A change ticked between two asks

- **WHEN** status is asked, the fake change then ticks a task at a new head, and status is asked again
- **THEN** the second answer gives the new count, and neither ask wrote to the fake store or called the fake terminal's open or send

#### Scenario: Three places of one repository

- **WHEN** status is asked of every place while three fixes of one repository each run a live agent, and a hand has submitted the second's branch
- **THEN** the fake merge queue is read once, naming the three branches, the second place gives the hand's submission and the others none, and the fake terminal reads each agent's state once (58, 99, 139)
