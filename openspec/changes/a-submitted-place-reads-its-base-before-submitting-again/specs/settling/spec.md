## MODIFIED Requirements

### Requirement: A submit is counted with its answer

Before flume calls the merge queue to submit a place, it SHALL mark the
place as submitting and SHALL NOT count the submit. One write SHALL
count the submit, clear the mark and record the merge queue's answer.
The answer is the entry, the request, or the refusal with its words. A
refusal that the base's records read again show to be no outcome SHALL
be recorded as those records give it instead: the place's landing, or
its open entry. Thus no reader SHALL find a submit counted without its
answer. Status SHALL give `submitting` while the mark stands (48, 111,
124, core.14, core.16).

#### Scenario: A reader between flume's writes

- **WHEN** a settle submits the place and the fake store reads it just before each write. The fake merge queue answers with a request, an entry or a refusal
- **THEN** a read finds the place submitting with no count. No read finds a submit counted with no request, entry or verdict. At the end, the place has one submit and no mark

#### Scenario: A refusal at submit

- **WHEN** the fake merge queue refuses the submit, and its records hold no landed or open entry of the place's branch
- **THEN** the write that counts the submit gives the refusal as its verdict and the place waits on its caller with the merge queue's words

## ADDED Requirements

### Requirement: A submit reads the base's records first

Before any submit of a place, its due one or a caller's retry naming
it, flume SHALL read the newest entry of the place's branch on its base,
the place's own as a settle reads it. Where that entry landed on the
base, the place's work SHALL be over, landed, and flume SHALL submit
nothing, across a restart of flume host too
(`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`;
99, 111, 113, 124).

#### Scenario: A retry after a restart reads the landing

- **WHEN** flume host keeps watch and a fix's submit opens a request in the fake merge queue, then the host restarts, an intake takes the request in, and the entry lands, its outcome delivered to the request alone, and then the caller retries naming the submission
- **THEN** the fake merge queue is given one submit, and the place's work is over, landed

### Requirement: A submit anew keeps the place's open entry

Where the merge queue refuses a submit, or answers it with the request
that the place's open entry was taken in from, flume SHALL read the
base's records as before the submit. A landing there SHALL end the work
in the write that counts the submit, and an open entry there SHALL stay
the place's submission, with no verdict
(`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`).

#### Scenario: A submit anew while the entry is under test

- **WHEN** flume host keeps watch and a fix's submit opens a request in the fake merge queue, then the host restarts and an intake takes the request in, and while the entry is open the caller retries naming the submission, which the fake merge queue refuses with the forge's words for a branch that holds nothing left to merge, or answers with the same request
- **THEN** the fake merge queue is given two submits, the entry is the place's submission with no verdict and no wait, and once the entry lands the next settle ends the place's work, landed, with no submit more
