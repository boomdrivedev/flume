# Spec Delta

## ADDED Requirements

### Requirement: Work that waits on a held branch is told of once for each hold

Where the merge queue says that a hold on the base keeps a live place's submission waiting, the settle that reads it SHALL record one end of the place naming the branch, the check and the file. It SHALL record one for each hold, however many settles, notices or submissions read it (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: Told once

- **WHEN** the engine scenario "branch held: whoever launched the work is told once, and the work goes on waiting" holds `main` on `root:format` and `src/lib.rs` with a fix's submission open, and settles the fix three times
- **THEN** each of the fix's recipients is delivered one end naming `main`, `root:format` and `src/lib.rs`, and the later settles record nothing

#### Scenario: A second hold

- **WHEN** the engine scenario "branch held: a second hold of the branch is told again" ends the first hold and holds `main` again later on the same check and file
- **THEN** the recipient is delivered a second end, under another key

#### Scenario: Submitted again during the hold

- **WHEN** the engine scenario "branch held: a submit made during the hold is told nothing more" retries the fix's submission at a new head while the hold stands, and the merge queue gives a notice for the new entry
- **THEN** the recipient is delivered nothing more, and the new entry's notice is confirmed

#### Scenario: A hold that ended unread

- **WHEN** the engine scenario "branch held: a hold that ended before a settle read it is told to nobody" holds `main` and ends the hold before any settle
- **THEN** no recipient is delivered anything of the hold

### Requirement: A hold on the branch moves nothing of the place

A hold on the base SHALL leave the place's submission open and undecided. It SHALL start no stage, launch no fix, count no going-back, write no wait on the caller and submit nothing (`a-key-the-tree-does-not-bear-out-holds-the-branch`, `an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`).

#### Scenario: Held, then landed

- **WHEN** the engine scenario "branch held: whoever launched the work is told once, and the work goes on waiting" ends the hold after three settles and the entry lands
- **THEN** while the hold stands the place reads `submitted` with one submit, no verdict and no wait, and after it the work is over as landed and the landing is delivered as an end of its own

### Requirement: A hold's notice is confirmed only once the recipients are told

flume SHALL confirm the merge queue's notice of a hold only once the write that records the hold's end for the place was made, now or before. Where that write is refused, or the merge queue cannot take the confirm, the notice SHALL stay owed, and a later settle SHALL confirm it and tell nobody twice (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A write refused, then a confirm refused

- **WHEN** the engine scenario "branch held: the merge queue's notice is confirmed only once the recipients are told" settles a held fix while every write of the place is refused, then with writes taken and confirms refused, then with both taken
- **THEN** the first settle tells nobody and confirms nothing, the second delivers the end once and leaves the notice owed, and the third confirms it and delivers nothing

### Requirement: A hold's notice is not confirmed past what flume left unread

Where the inbox that gives a hold's notice passed over a branch, or gave before it an outcome that flume did not act on, flume SHALL tell of the hold and SHALL leave its notice unconfirmed, since a merge queue may read a confirmation as covering all that it gave before (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: A branch passed over beside the notice

- **WHEN** the engine scenario "branch held: a notice is not confirmed past what the inbox passed over" has the inbox pass a branch over beside a hold's notice, then give the notice alone
- **THEN** the first settle delivers the end and confirms nothing, and the second confirms the notice and delivers nothing

#### Scenario: An outcome not acted on before the notice

- **WHEN** the same scenario has the inbox give an earlier submission's failure and then the hold's notice, and refuses the write of the failure alone, then settles again with writes taken
- **THEN** the first settle delivers the hold's end and confirms neither, and the second delivers the failure, confirms both and tells the hold to nobody again

### Requirement: A hold that no inbox gives is read from the record

Where no inbox gives the hold, as for an entry taken in from a request, the settle SHALL read it from the merge queue's record of the place's own submission, by the read that it makes at each settle, and SHALL ask the merge queue nothing more for it (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: A request's entry

- **WHEN** the engine scenario "branch held: a request's entry is told of from the record" holds the base of a place whose entry an intake took in from its request
- **THEN** the recipient is delivered the end once, nothing is confirmed, and the fake merge queue logs the same calls as for a settle with no hold
