## MODIFIED Requirements

### Requirement: The settle delivers each end once to each recipient

The settle that reads a stage's end, a stage lost, never begun or
stuck, a submission's outcome or a stall SHALL record it on the place
as an end, with what flume read, and record its delivery, numbered in
the host's feed, to its recipients, as "An end's recipients" gives
them; and SHALL hand it to each recipient with no storage of its own
once, as a notice into its own session at its next wait, recorded as a
hand-over with to whom and when, the end owed while it lies past that
recipient's position (7, 43, 46, 95, 214, 215).

#### Scenario: A delivery and its record

- **WHEN** a fix's code stage delivers at a head and the settle reads it, with the session `ops` waiting in the fake terminal
- **THEN** the fake terminal records one notice to `ops` naming the place and the end, and status gives the end handed to `ops` by notice with when, still owed to `ops`

#### Scenario: Settled twice

- **WHEN** the same place is settled again after the end was handed over
- **THEN** the fake terminal records no second notice to `ops` (74)

#### Scenario: An agent killed

- **WHEN** a code stage's agent is killed with nothing delivered and the watch's settle reads the stage lost
- **THEN** each recipient gets one notice that the stage is lost, and the end carries what flume read of it (43, 45, S28)

#### Scenario: A landing and a failure

- **WHEN** the merge queue's inbox gives the place's submission failed, and later landed
- **THEN** each outcome is an end handed once to each recipient, the failure with the merge queue's words and the landing with the commit it landed as (43, 133)

#### Scenario: A recipient that is a reader with storage

- **WHEN** the host names `runner` a reader with storage of its own, a fix whose recipients are `ops` and `runner` delivers its code end, and sessions named `ops` and `runner` wait in the fake terminal
- **THEN** one notice goes to `ops` and none to `runner`, the end's delivery names both, and no hand-over to `runner` is recorded

### Requirement: A wait is by place

`flume wait` SHALL name a place and its stage or its submission, and the
recipient it waits as. It SHALL answer at once with an end of that stage
or submission owed to the recipient, recording a hand-over by the wait,
and confirming it where `--confirm` is given as far as "A call that
confirms on receipt never passes a delivery it did not give" lets it;
answer one the recipient's position passed as a read, handing nothing
over; and otherwise follow the host's state until such an end, or exit
still waiting when its timeout passes (43).

#### Scenario: A restarted recipient waits again

- **WHEN** a recipient's session restarts while waiting on a place's submission, the submission lands, and the recipient runs the same wait
- **THEN** the wait answers at once with the landing and its commit, and the end reads handed to that recipient by the wait and still owed to it

#### Scenario: A wait that confirms

- **WHEN** the recipient, owed nothing before the landing, runs the wait again with `--confirm`
- **THEN** it answers with the landing, and the recipient's position stands at the landing's number, the wait's hand-over and its confirm recorded together (weir 103)

#### Scenario: The timeout

- **WHEN** a wait with a timeout of one minute finds nothing owed and the place's stage still runs after a minute
- **THEN** the wait exits still waiting, with its own exit, and records no hand-over

### Requirement: The inbox collects what is pending

`flume inbox` SHALL give every end owed to a recipient, of every place
on the host, with what 43 names, its key, its delivery's key and number,
whether expired, and every message owed to it, with its key, number,
sender, time and words; SHALL record a hand-over of each to that
recipient; and SHALL confirm on receipt where `--confirm` is given, as
"A call that confirms on receipt never passes a delivery it did not
give" says. Status, a wait's read and an inbox for another recipient
SHALL confirm nothing (43, 214, core.25).

#### Scenario: Collected after a restart

- **WHEN** two ends of two places are owed to `ops` while its session is gone, and its restarted session runs `flume inbox` as `ops`
- **THEN** the answer holds both ends whole, each with its key, its delivery's key and its number, each handed to `ops` by the inbox, and a second `flume inbox` gives both again

#### Scenario: Collected and confirmed

- **WHEN** `ops` runs `flume inbox --confirm`
- **THEN** the answer holds both ends, `ops`'s position moved by this call to the later one's number, and a third `flume inbox` gives nothing

#### Scenario: A message collected

- **WHEN** a message is owed to `east/planner` with an end of a fix, and `flume inbox --recipient east/planner` runs
- **THEN** the answer gives the end under `ends` and the message under `messages`, with its key, its number, its sender and its words, each handed to `east/planner` by the inbox and owed to it

### Requirement: An inbox naming a place

An inbox that names a place SHALL give and hand over only the ends of
the documents `flume status` reads under that name, the place's own,
else those kept for it once it was tidied, or the one document
`<place>@<at>` names, and SHALL give only that place's entry of the
places that wait on the recipient. It SHALL be refused, naming the
place and handing nothing over, where no document stands under that
name (43, 62, core.25).

#### Scenario: An inbox naming a place

- **WHEN** two fixes launched with the recipients `ops` and `boomdrive` have landed and been tidied, the first's ends recorded before the second's, no pane holding `boomdrive`, and `boomdrive` runs `flume inbox --confirm` naming the first
- **THEN** the answer holds the first's ends alone, its code's end and its landing, `boomdrive`'s position moved to the landing's number; the second's stay owed to `boomdrive` and its document stays (43, 62)

#### Scenario: A name under which nothing stands

- **WHEN** an inbox names a place under which no document stands on the host
- **THEN** it is refused naming the place, and nothing is handed over (43)

### Requirement: A hand-over delivers nothing

An end SHALL stay owed to a recipient until that recipient confirms its
delivery's key or the key of a delivery numbered after it: a notice, a
wait, the inbox, a session's start, a timeout and an expiry SHALL
confirm nothing. Each hand-over SHALL be recorded with to whom, when and
by what, and a notice SHALL go to a recipient only while nothing has
handed it the end (43; weir 103; core.25).

#### Scenario: Handed and stopped before acting

- **WHEN** a fix's code delivers, its notice is sent to `ops`, and `ops` is then cleared without confirming it
- **THEN** status gives the end handed to `ops` by notice and owed to it, no second notice is sent at later settles, and `ops`'s next `flume inbox` gives it (S122)

#### Scenario: A notice claimed and not recorded

- **WHEN** a notice's send to `ops` is answered sent and the deliveries document's write of its hand-over fails, and the place is settled again
- **THEN** no second notice is sent, and the settle records the hand-over at the claim's time

### Requirement: A recipient confirms an end by its key

`flume confirm` SHALL confirm each delivery key it is given as the
recipient it names, through weir's confirm, moving that recipient's
position forward to the key's number and recording when. A key at or
before the position SHALL write nothing and say where the position
stands. A key no delivery is under, or one whose delivery does not name
the recipient, SHALL be refused in weir's words naming the key or the
reader, confirming none of the keys after it (43; weir 106).

#### Scenario: Confirmed twice

- **WHEN** `ops` confirms a code end's delivery key, then confirms it again
- **THEN** the first answer gives `ops`'s position at the end's number with when, and the end delivered to `ops`; the second writes nothing and gives the position and when it moved there

#### Scenario: A later key delivers the earlier

- **WHEN** two ends numbered 3 and 5 are owed to `ops`, and `ops` confirms the key of the one numbered 5
- **THEN** both read delivered to `ops`, and its position stands at 5

#### Scenario: A key of another recipient's

- **WHEN** `ops` confirms a key whose end's recipients are `boomdrive` alone, and then a key no end is under
- **THEN** each is refused naming its key, the first naming `reader` and the second `key`, and nothing is written

### Requirement: A tidied place's document stays while an end is pending for a recipient

A place whose work is over SHALL be tidied as always, its worktree and
branch removed (66, 67), and while an end of it stands owed to a
recipient with no storage of its own its document alone SHALL stay,
naming the recipients it waits on, until each such recipient's position
passes every end; a drop of it SHALL be refused then, naming each. A
launch of the same name SHALL not be refused for it (3, 43, 62; weir
I9).

#### Scenario: A landing with its recipient away

- **WHEN** a place lands while its one recipient's session is gone
- **THEN** its worktree and branch are removed, status gives the tidied place owed to that recipient, and once the recipient confirms its ends the next settle removes the document and lets go of their deliveries

#### Scenario: Dropped while pending

- **WHEN** the caller drops a tidied place whose end stands owed to `boomdrive`
- **THEN** the drop is refused naming `boomdrive` and `flume confirm`, and the document and its owed ends stay (62; weir I9)

#### Scenario: Launched again

- **WHEN** a place of the same repository, kind and name is launched while the tidied document stays
- **THEN** the launch makes its place, and the tidied document's ends stay owed as they were

#### Scenario: Kept for a recipient no pane holds

- **WHEN** a place launched with the recipients `ops` and `boomdrive` lands, `ops` has its notices and confirms them, and no pane holds `boomdrive`
- **THEN** status gives the tidied place owed to `boomdrive` (62)

#### Scenario: A reader with storage alone

- **WHEN** the host names `runner` a reader with storage of its own, and a fix launched with the recipient `runner` alone lands
- **THEN** no notice is sent, the tidy keeps no document of the place, and the host's deliveries keep the landing's delivery

### Requirement: A recipient takes every delivery pending for it as one prompt

At its next wait a recipient with no storage of its own SHALL be
handed, as one prompt, every delivery whose readers name it, past its
position, handed to it by nothing and claimed for it by nothing, but a
drop's or a done's end, in the order of their numbers, each item the
delivery's message followed by the way that recipient confirms it and
the items joined by one blank line; each SHALL be recorded handed on
the send's answer, an end by `notice` and a message by `message` (43,
214, 215; weir 103).

#### Scenario: Two messages and an end while a role works

- **WHEN** a role's run's agent works, two messages for its address and a fix's end come, and its agent then goes quiet and its place settles
- **THEN** nothing is typed while it works, and the run's session receives one prompt holding the two messages and the end in the order of their numbers, each with its confirm, each recorded handed to the address (S126)

#### Scenario: Something handed before

- **WHEN** an end was handed to `ops` by its inbox, and a message comes for `ops` after it
- **THEN** the next batch to `ops` holds the message alone

### Requirement: A confirmed end stays confirmed across a restart

An end that a recipient's position passed SHALL stay delivered to that
recipient while a document of its place stands. No restart of flume
host, and no store of the place's drive that cannot be read, SHALL
record the end's delivery again, move the recipient's position back,
make the end owed to that recipient again, or send that recipient its
notice again (43, 77).

#### Scenario: A restart while the drive's store cannot be read

- **WHEN** a fix launched for `ops` and `boomdrive` delivers its code end, each is handed it by notice and confirms it, flume host restarts, the first settle after the restart runs while the store of the place's drive cannot be read, and two settles run after the store can be read again
- **THEN** status gives code's end delivered to `ops` and `boomdrive` under its one delivery key, the host's deliveries hold that delivery once and each recipient's position at its number, the fake terminal records no second notice to either recipient, and flume's log names no delivery let go of and none recorded again

## ADDED Requirements

### Requirement: A call that confirms on receipt never passes a delivery it did not give

An inbox, a wait or a session's start that confirms on receipt SHALL
confirm the last delivery of the run it gave that starts just past the
recipient's position. It SHALL never move the position past a delivery
owed to the recipient that the call did not give, and its answer SHALL
name each delivery it gave and left owed
(`a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position`).

#### Scenario: A named place's end after another place's

- **WHEN** `boomdrive`'s position is none, a fix A's code end numbered 1, a fix B's code end numbered 2 and A's landing numbered 3 are owed to it, and it runs `flume inbox --confirm` naming A
- **THEN** the answer gives A's code end and landing, `boomdrive`'s position stands at 1, the answer names A's landing as left owed, and B's code end stays owed

#### Scenario: Every owed delivery given

- **WHEN** a message numbered 4 and an end numbered 6 are owed to `ops`, whose position stands at 3, and `ops` runs `flume inbox --confirm` naming no place
- **THEN** the answer gives both, names none left owed, and `ops`'s position stands at 6

#### Scenario: A wait behind an owed end

- **WHEN** a fix A's code end numbered 1 is owed to `ops` and not given, and `ops` runs `flume wait` on fix B's submission with `--confirm`, whose landing is numbered 2
- **THEN** the wait answers with B's landing, `ops`'s position stays none, and the answer names the landing as left owed

### Requirement: A reader with storage of its own reads past its own position

`flume inbox --recipient <reader> --after <number>` SHALL give every
delivery naming the reader whose number lies past that number, in
order, each with its number, its key and its message, and an end whole
while a document of its place stands, and the feed's last number for
the reader to save. It SHALL record no hand-over, move no position and
confirm nothing
(`a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position`).

#### Scenario: Read twice

- **WHEN** `runner` reads `--after 0` while the feed holds three deliveries naming it, numbered 1 to 3, then a message numbered 4 to another reader and an end numbered 5 for `runner` are recorded, and `runner` reads `--after 3`
- **THEN** the first read gives the three with the last number 3, the second gives the end numbered 5 alone with the last number 5, and the host's deliveries hold no hand-over and no position of `runner`

#### Scenario: An end whose place is gone

- **WHEN** `runner` reads past an end whose place's documents were removed
- **THEN** the read gives the end's key, number and message as its delivery recorded them

### Requirement: flume keeps nothing for a reader with storage of its own

For a reader that the host's configuration names as one with storage of
its own, flume SHALL hold no position, send no notice or batch, record
no hand-over, wake nothing, keep no document and refuse no drop, and
status SHALL give the reader keeping its own position, never owed or
expired. Its confirm SHALL be refused naming the reader and `--after`,
writing nothing (`a-reader-keeps-its-own-position`).

#### Scenario: A confirm refused

- **WHEN** the host names `runner` a reader with storage of its own, and `flume confirm --recipient runner` runs with the key of a delivery that names `runner`
- **THEN** it is refused naming `runner` and `--after`, and nothing is written

#### Scenario: Status of an end for a reader with storage

- **WHEN** status is asked of a place whose code end names `ops` and `runner`, `runner` a reader with storage of its own, past the host's span
- **THEN** the end reads expired for `ops`, and keeping its own position for `runner`, which the host's `expired` does not list
