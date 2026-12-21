## ADDED Requirements

### Requirement: A place refused at submit stays pending

A live place that waits on its caller after the merge queue refused its submission SHALL be pending, its submission in flight until the base's records decide it. A watch's settle SHALL read it, and SHALL ask its inbox nothing. Where the records hold neither a landed nor an open entry of its branch, the refusal SHALL stay its verdict (`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`; 112, 225).

#### Scenario: A refusal the records hold nothing for

- **WHEN** flume host keeps watch, the fake merge queue refuses a fix's submit, its records hold no entry of the fix's branch, and the watch settles twice
- **THEN** each of the watch's settles reads the fix's branch from the fake merge queue and asks its inbox nothing, the fix waits on its caller with the merge queue's words, and the fake merge queue is given one submit

### Requirement: A landing read after a refusal ends the work

Where the base's records hold the branch of a place that waits on its caller after a refusal landed on its base, a settle SHALL make the place's work over, landed, and SHALL submit nothing. A submit whose answer flume could not read from the merge queue is such a refusal, and the records decide it (`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`; 113).

#### Scenario: A landing after a lost answer

- **WHEN** flume host keeps watch, a fix's submit opens a request in the fake merge queue whose answer is lost, so flume reads the submit refused, and then an intake takes the request in and its entry lands
- **THEN** the watch's next settle ends the fix's work, landed, and the fake merge queue is given one submit

### Requirement: An open entry read after a refusal becomes the place's submission

Where the base's records hold an open entry of the branch of a place that waits on its caller after a refusal, waiting, under test or held, a settle SHALL make that entry the place's submission with no verdict, and the wait on the caller SHALL end. The settles after it SHALL read it as any open submission (`an-open-submission-is-read-again-at-each-settle-and-never-submitted-anew-for-it`; 124).

#### Scenario: An entry under test after a lost answer

- **WHEN** flume host keeps watch, a fix's submit opens a request in the fake merge queue whose answer is lost, so flume reads the submit refused, and then an intake takes the request in
- **THEN** the watch's next settle makes the entry the fix's submission with no verdict and no wait, once the entry lands the settle after it ends the fix's work, landed, and the fake merge queue is given one submit

#### Scenario: A held entry after a lost answer

- **WHEN** flume host keeps watch, a fix's submit opens a request in the fake merge queue whose answer is lost, so flume reads the submit refused, and then an intake takes the request in and the fake merge queue holds the entry's landing with the forge's words
- **THEN** the watch's settles make the entry the fix's submission, and the fix waits on its caller to retry code with the forge's words, takes no verdict and counts no send-back

## MODIFIED Requirements

### Requirement: The resident follows the repositories its merge queue can move

The resident SHALL follow, on one subscription to the merge queue's
resident, the repository of each live place whose submission is in
flight, a refused one its caller waits on among them, and of each base
place, read from held state alone, and no other; it SHALL ask nothing
while it follows none, and SHALL hold the subscription again a minute
after it ended, settling each minute meanwhile (124, 203, 225; record
0082).

#### Scenario: A chore followed while in flight

- **WHEN** a chore works, is submitted and stays open, and then lands
- **THEN** no repository is followed while it works, its repository while its submission is open, and none once it landed and was tidied

#### Scenario: A refused chore followed while it waits

- **WHEN** a chore works, the fake merge queue refuses its submit, and its caller then drops it
- **THEN** no repository is followed while it works, its repository while it waits on its caller after the refusal, and none once it was dropped and tidied

#### Scenario: The newest set followed

- **WHEN** the resident's settles give one repository, then two, then none
- **THEN** its subscription follows each set in turn

#### Scenario: A subscription that ended

- **WHEN** the subscription ends a second after the resident starts
- **THEN** it is held again a minute later, and the minute's settle ran meanwhile
