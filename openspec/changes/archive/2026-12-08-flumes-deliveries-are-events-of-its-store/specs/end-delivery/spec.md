## ADDED Requirements

### Requirement: A batch to a recipient holds the deliveries of every store

A batch, an inbox and status SHALL give a recipient what each store that the host serves owes it, each delivery with the drive of its store, and SHALL commit each hand-over and confirm in the store of its delivery, one commit for each store (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: An end and a message in two stores

- **WHEN** over the fakes, a fix of an attached drive delivers its code end for `east/planner` while a message for `east/planner` is owed in the store of `local`, and `flume inbox --recipient east/planner --confirm` runs
- **THEN** the answer gives the end with its drive and the message with `local`, the attached drive's store holds the end's hand-over and confirm, `local`'s store holds the message's, and the next `flume inbox` gives nothing

## MODIFIED Requirements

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
- **THEN** its worktree and branch are removed, status gives the tidied place owed to that recipient, and once the recipient confirms its ends the next settle removes the document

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
- **THEN** no notice is sent, the tidy keeps no document of the place, and the store of the place's drive keeps the landing's delivery

### Requirement: A hand-over delivers nothing

An end SHALL stay owed to a recipient until that recipient confirms its
delivery's key or the key of a delivery numbered after it in the same
store: a notice, a wait, the inbox, a session's start, a timeout and an
expiry SHALL confirm nothing. Each hand-over SHALL be an event of its
delivery's store, with to whom, when and by what, and a notice SHALL go
to a recipient only while nothing has handed it the end (43; weir 103;
core.25).

#### Scenario: Handed and stopped before acting

- **WHEN** a fix's code delivers, its notice is sent to `ops`, and `ops` is then cleared without confirming it
- **THEN** status gives the end handed to `ops` by notice and owed to it, no second notice is sent at later settles, and `ops`'s next `flume inbox` gives it (S122)

#### Scenario: A notice claimed and not recorded

- **WHEN** a notice's send to `ops` is answered sent and the store's commit of its hand-over fails, and the place is settled again
- **THEN** no second notice is sent, and the settle records the hand-over at the claim's time

### Requirement: A recipient confirms an end by its key

`flume confirm` SHALL confirm each delivery key it is given as the
recipient it names, through weir's confirm, in the store that holds the
key, moving the recipient's position there to the key's number. A key
at or before the position SHALL commit nothing and say where the
position stands. A key no store holds, or one whose delivery does not
name the recipient, SHALL be refused in weir's words naming the key or
the reader, confirming none of the keys after it (43; weir 106).

#### Scenario: Confirmed twice

- **WHEN** `ops` confirms a code end's delivery key, then confirms it again
- **THEN** the first answer gives `ops`'s position at the end's number with when, and the end delivered to `ops`; the second writes nothing and gives the position and when it moved there

#### Scenario: A later key delivers the earlier

- **WHEN** two ends numbered 3 and 5 are owed to `ops`, and `ops` confirms the key of the one numbered 5
- **THEN** both read delivered to `ops`, and its position stands at 5

#### Scenario: A key of another recipient's

- **WHEN** `ops` confirms a key whose end's recipients are `boomdrive` alone, and then a key no end is under
- **THEN** each is refused naming its key, the first naming `reader` and the second `key`, and nothing is committed

### Requirement: A notice confirms as its recipient

A notice's `flume confirm` SHALL name the recipient it is sent to,
since a caller confirms as its own name where it names none, and an
agent in a pane runs under the pane's. The delivery's message, every
reader's, SHALL hold all of the notice but its way to confirm (43; weir
100, 102; core.25).

#### Scenario: A notice into a standing agent

- **WHEN** a fix for `madswan/planner`, which the host gives the standing agent `madswan-planner` in the session `madswan`, delivers, and the settle hands its end to that agent
- **THEN** the notice names `flume confirm --recipient madswan/planner` with the end's delivery key; a confirm of that key as the agent's own name in its pane is refused, and the command the notice names delivers the end (43, 132; weir 102)

### Requirement: A recipient takes every delivery pending for it as one prompt

At its next wait a recipient with no storage of its own SHALL be
handed, as one prompt, every delivery whose readers name it, past its
position in its store, handed and claimed for it by nothing, but a
drop's or a done's end, in the order they were recorded and by number
within one store, each item the delivery's message followed by the way
that recipient confirms it; each SHALL be recorded handed on the send's
answer, an end by `notice` and a message by `message` (43, 214, 215;
weir 103).

#### Scenario: Two messages and an end while a role works

- **WHEN** a role's run's agent works, two messages for its address and a fix's end come, and its agent then goes quiet and its place settles
- **THEN** nothing is typed while it works, and the run's session receives one prompt holding the two messages and the end in the order of their numbers, each with its confirm, the items joined by one blank line, each recorded handed to the address (S126)

#### Scenario: Something handed before

- **WHEN** an end was handed to `ops` by its inbox, and a message comes for `ops` after it
- **THEN** the next batch to `ops` holds the message alone

### Requirement: A delivery is claimed before it is handed

A settle SHALL claim every delivery of a batch at flume host before it
sends, read the store again and drop each item another way handed to
the recipient meanwhile, and on the send's answer commit each hand-over
and let go of the claims; a send refused or not found SHALL let go of
the claims and record nothing; a claim still sending SHALL be recorded
by no other settle and hold its delivery out of every later batch (43,
75, C.7).

#### Scenario: Two settles at once

- **WHEN** two settles read the same batch for `ops` pending at once
- **THEN** one claims it and sends it, the other finds it claimed and sends nothing, and `ops` receives one prompt (75)

#### Scenario: A send refused

- **WHEN** the fake terminal refuses the send of a batch to `ops`
- **THEN** no hand-over is recorded, no claim is left, and the next settle that reads `ops` waiting sends the batch

#### Scenario: A settle ended mid-send

- **WHEN** a claim for `ops` is left sending, and a new end comes for `ops`
- **THEN** the next batch holds the new end alone, and `ops`'s inbox gives both

### Requirement: The deliver part takes the place of the terminal

Where a recipient is a role's run whose live agent's profile offers
deliver, a settle SHALL hand it nothing through the terminal, and the
agent's take SHALL hand it the same batch, claimed at flume host and
recorded handed in one commit (214, 215).

#### Scenario: A run whose agent takes its batch

- **WHEN** the fake agent of a role's run offers deliver, an end comes for its address while it works, and it goes quiet and takes
- **THEN** no notice goes through the fake terminal, its take answers the end's notice with its confirm, and the end is recorded handed to the address by notice

### Requirement: A confirmed end stays confirmed across a restart

An end that a recipient's position passed SHALL stay delivered to that
recipient while a document of its place stands. No restart of flume
host, and no store of the place's drive that cannot be read, SHALL
record the end's delivery again, move the recipient's position back,
make the end owed to that recipient again, or send that recipient its
notice again (43, 77).

#### Scenario: A restart while the drive's store cannot be read

- **WHEN** a fix launched for `ops` and `boomdrive` delivers its code end, each is handed it by notice and confirms it, flume host restarts, the first settle after the restart runs while the store of the place's drive cannot be read, and two settles run after the store can be read again
- **THEN** status gives code's end delivered to `ops` and `boomdrive` under its one delivery key, the store of the place's drive holds that delivery once and each recipient's position at its number, the fake terminal records no second notice to either recipient, and flume's log names no delivery recorded again

### Requirement: A call that confirms on receipt never passes a delivery it did not give

An inbox, a wait or a session's start that confirms on receipt SHALL
confirm, in each store, the last delivery of the run it gave that starts
just past the recipient's position there. It SHALL never move a
position past a delivery owed to the recipient that the call did not
give, and its answer SHALL name each delivery it gave and left owed
(`a-delivery-is-pending-for-a-reader-while-it-lies-after-the-readers-position`).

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

`flume inbox --recipient <reader> --drive <drive> --after <number>`
SHALL give every delivery of that drive's store naming the reader whose
number lies past that number, in order, each with its number, its key
and its message, and an end whole while a document of its place stands,
and the number of the store's last event read, for the reader to save.
It SHALL record no hand-over, move no position and confirm nothing
(`a-reader-keeps-its-own-position`).

#### Scenario: Read twice

- **WHEN** `runner` reads a drive's store `--after 0` while it holds three deliveries naming it, then an end for another reader and an end for `runner` are recorded there, and `runner` reads `--after` the last number of its first read
- **THEN** the first read gives the three with their numbers and a last number at or past the third's, the second gives the end for `runner` alone with its number as the last number, and the store holds no hand-over to `runner` and no confirm by it

#### Scenario: An end whose place is gone

- **WHEN** `runner` reads past an end whose place's documents were removed
- **THEN** the read gives the end's key, number and message as its delivery recorded them

### Requirement: The settle records each end and its delivery

The settle that reads a stage's end, a stage lost, never begun or
stuck, a submission's outcome or a stall SHALL record it on the place
as an end, with what flume read, and SHALL commit its delivery to its
recipients, as "An end's recipients" gives them, in the store of the
place's drive with the write that records the end (7, 43, 46, 95, 214,
215).

#### Scenario: An agent killed

- **WHEN** a code stage's agent is killed with nothing delivered and the watch's settle reads the stage lost
- **THEN** each recipient gets one notice that the stage is lost, and the end carries what flume read of it (43, 45, S28)

#### Scenario: A landing and a failure

- **WHEN** the merge queue's inbox gives the place's submission failed, and later landed
- **THEN** each outcome is an end handed once to each recipient, the failure with the merge queue's words and the landing with the commit it landed as (43, 133)

### Requirement: The inbox gives and hands over what is owed to its recipient

`flume inbox` SHALL give every end owed to a recipient, of every place
on the host, with what 43 names, its key, its delivery's key, drive and
number, whether expired, and every message owed to it, with its key,
number, sender, time and words; and SHALL record a hand-over of each to
that recipient in its store (43, 214, core.25).

#### Scenario: Collected after a restart

- **WHEN** two ends of two places are owed to `ops` while its session is gone, and its restarted session runs `flume inbox` as `ops`
- **THEN** the answer holds both ends whole, each with its key, its delivery's key, its drive and its number, each handed to `ops` by the inbox, and a second `flume inbox` gives both again

#### Scenario: A message collected

- **WHEN** a message is owed to `east/planner` with an end of a fix, and `flume inbox --recipient east/planner` runs
- **THEN** the answer gives the end under `ends` and the message under `messages`, with its key, its number, its sender and its words, each handed to `east/planner` by the inbox and owed to it

## REMOVED Requirements

### Requirement: An end written before reads as delivered where it was

**Reason**: An end's deliveries of the old form are state of an earlier release, which no release reads (`an-upgrade-of-flume-or-sluice-starts-with-no-state`, `a-release-that-changes-a-kept-field-names-the-hosts-move-in-its-notes`).
**Migration**: The release's notes name the host's reset.
