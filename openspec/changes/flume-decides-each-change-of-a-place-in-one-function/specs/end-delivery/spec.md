# Spec Delta

## ADDED Requirements

### Requirement: The inbox gives each place that waits on its recipient

`flume inbox` SHALL also give, as `waiting`, every place that waits on its caller and that the recipient is a recipient of, was named by the stop-short the place waits on, or was given a stall of as the answerer, pending or not, with its kind, name, stream and brief's first line, the move and since when, and a stop-short's words, needs, key and the address it named. It SHALL confirm nothing for them (43, 130, 193; core.25).

#### Scenario: A question collected, then a restart

- **WHEN** `ops` collected a construct's stop-short by `flume inbox --confirm`, did nothing with it, and its restarted session runs `flume inbox` again
- **THEN** `ends` is empty, and `waiting` gives the place with the retry of construct as its move, since the stop-short, the agent's words and the key `stage/construct/1/ended-short`

#### Scenario: A question addressed to a role

- **WHEN** a place whose recipient is `east/planner` waits on a stop-short that named `east/ops`, and `east/ops`'s run runs `flume inbox`
- **THEN** `waiting` gives that place, naming `east/ops` as the stop-short's addressee

#### Scenario: The answerer's waiting places

- **WHEN** a pane-launched place stalled and its stall was handed to the answerer `east/operator`, and the answerer's run runs `flume inbox`
- **THEN** `waiting` gives that place, though `east/operator` is not among its recipients (193)

### Requirement: A tidied place stays while an end is pending for a recipient

A place whose work is over SHALL be tidied as always, its worktree and branch removed (66, 67), and while an end of it stands owed to a recipient with no storage of its own the place SHALL stay on the host, tidied, naming the recipients it waits on, until each such recipient's position passes every end; a drop of it SHALL be refused then, naming each. A launch of the same name SHALL not be refused for it (3, 43, 62; weir I9).

#### Scenario: A landing with its recipient away

- **WHEN** a place lands while its one recipient's session is gone
- **THEN** its worktree and branch are removed, status gives the tidied place owed to that recipient, and once the recipient confirms its ends the next settle lets go of the place

#### Scenario: Dropped while pending

- **WHEN** the caller drops a tidied place whose end stands owed to `boomdrive`
- **THEN** the drop is refused naming `boomdrive` and `flume confirm`, and the place and its owed ends stay (62; weir I9)

#### Scenario: Launched again

- **WHEN** a place of the same repository, kind and name is launched while the tidied one stays
- **THEN** the launch makes its place, and the tidied place's ends stay owed as they were

#### Scenario: Kept for a recipient no pane holds

- **WHEN** a place launched with the recipients `ops` and `boomdrive` lands, `ops` has its notices and confirms them, and no pane holds `boomdrive`
- **THEN** status gives the tidied place owed to `boomdrive` (62)

#### Scenario: A reader with storage alone

- **WHEN** the host names `runner` a reader with storage of its own, and a fix launched with the recipient `runner` alone lands
- **THEN** no notice is sent, the host lets go of the place, and the store of the place's drive keeps the landing's delivery

## MODIFIED Requirements

### Requirement: An inbox naming a place

An inbox that names a place SHALL give and hand over only the ends of the place that `flume status` reads under that name, live or tidied, and SHALL give only that place's entry of the places that wait on the recipient. It SHALL be refused, naming the place and handing nothing over, where no place stands under that name (43, 62, core.25).

#### Scenario: An inbox naming a place

- **WHEN** two fixes launched with the recipients `ops` and `boomdrive` have landed and been tidied, the first's ends recorded before the second's, no pane holding `boomdrive`, and `boomdrive` runs `flume inbox --confirm` naming the first
- **THEN** the answer holds the first's ends alone, its code's end and its landing, `boomdrive`'s position moved to the landing's number; the second's stay owed to `boomdrive` and its place stays (43, 62)

#### Scenario: A name under which nothing stands

- **WHEN** an inbox names a place under which no place stands on the host
- **THEN** it is refused naming the place, and nothing is handed over (43)

### Requirement: A recipient no pane holds collects its ends

A recipient that no pane holds SHALL be sent no notice, and each end pending for it SHALL stay pending, keeping its tidied place, until it confirms the end, by `flume confirm` or by `flume inbox` or a wait as itself with `--confirm` (43, 62).

#### Scenario: A landing for a recipient no pane holds

- **WHEN** a fix launched with the recipients `ops` and `boomdrive` delivers its code end, which `ops` reads by `flume inbox` and does not confirm, and lands while `ops` waits in the fake terminal and no pane holds `boomdrive`
- **THEN** `ops` gets one notice of the landing and no notice goes to `boomdrive`; the place is tidied and stays with code's end and the landing pending for `ops`, the landing handed to it by notice, and for `boomdrive`, handed to none; and once `ops` confirms them and `boomdrive` confirms them by `flume inbox --confirm` naming the place, the next settle lets go of the place (43, 62)

### Requirement: A drop or a done is an end no notice carries

A drop, and a done of a place whose kind does not land, SHALL record an end of the place, keyed `over/dropped` or `over/done`, in the write that makes its work over. No notice of it SHALL be sent and no role SHALL be woken for it: its delivery's recipients SHALL be the place's that are no role's address, and it SHALL have no delivery where every recipient is one (43, 52, 114, 132).

#### Scenario: A drop for a role and a reader

- **WHEN** the caller drops a live fix launched with the recipients `east/planner`, which the scratch source `acme` declares with a run, and `boomdrive`
- **THEN** status of the tidied place gives the end `over/dropped` pending for `boomdrive` alone; no notice is sent and no run of `east/planner` is launched; and the place stays until `boomdrive` confirms the end (43, 52, 62)

#### Scenario: A drop for a role alone

- **WHEN** the caller drops a live fix launched with the recipient `east/planner` alone, which `acme` declares with a run
- **THEN** the end `over/dropped` is recorded with no delivery, no notice is sent, no run of `east/planner` is launched, and the host lets go of the place (43, 52, 62, 132)

#### Scenario: A drop for a session in a pane

- **WHEN** the caller drops a live fix launched with the recipient `ops` while `ops` waits in the fake terminal, every earlier end confirmed
- **THEN** `ops` gets no notice of the drop, the end `over/dropped` stays pending for `ops`, and the place stays until `ops` confirms it (43, 52, 62)

#### Scenario: A done

- **WHEN** a place of a kind that does not land, launched with the recipient `boomdrive`, is declared done
- **THEN** the end `over/done` stands pending for `boomdrive`, and the tidied place stays until it is confirmed (43, 114)

### Requirement: An end pending past the host's span is expired

An end pending for a recipient once the host's span has passed since it was read SHALL be expired for that recipient: still pending, shown so with its recipient by status, the inbox and a wait, never dropped, and delivered by its recipient's confirmation alone; a recipient's name no confirmation was ever made under SHALL be shown so (43, 56; weir 104, 106).

#### Scenario: A misspelt recipient

- **WHEN** a fix launched naming the recipient `bomdrive` lands, nothing collects its ends, and the fake host's clock moves past the week the host's span gives
- **THEN** status gives each end expired for `bomdrive`, a name never confirmed under, the host's status lists them, the tidied place stays, and a drop of it is refused naming `bomdrive` (S123)

#### Scenario: Confirmed once expired

- **WHEN** the operator runs `flume confirm --recipient bomdrive` with the ends' delivery keys
- **THEN** they are delivered, `bomdrive` reads known, and the next settle lets go of the place (weir 104, 106, 107)

### Requirement: A delivery is claimed before it is handed

A settle SHALL claim every delivery of a notice or a batch at flume host before it sends, read the store and the times of the recipient's notices again, and drop what was handed or noticed meanwhile. Once the send counts as sent it SHALL commit each hand-over and let go of the claims; a send refused or not found SHALL let go of the claims and record nothing. A claim still sending SHALL be recorded by no other settle and hold its delivery out of every later one, until a new start (43, 75, C.7).

#### Scenario: Two settles at once

- **WHEN** two settles read the same batch for `ops` pending at once
- **THEN** one claims it and sends it, the other finds it claimed and sends nothing, and `ops` receives one prompt (75)

#### Scenario: A repeat already posted

- **WHEN** a settle reads a repeat due to `ops`, another settle posts it first and lets its claims go, and the first then claims
- **THEN** the first reads the times of the notices again, sends nothing and lets its claims go

#### Scenario: A send refused

- **WHEN** the fake terminal refuses the send of a batch to `ops`
- **THEN** no hand-over is recorded, no claim is left, and the next settle that reads `ops` waiting sends the batch

#### Scenario: A settle ended mid-send

- **WHEN** a claim for `ops` is left sending, and a new end comes for `ops`
- **THEN** the next batch holds the new end alone, and `ops`'s inbox gives both

### Requirement: A confirmed end stays confirmed across a restart

An end that a recipient's position passed SHALL stay delivered to that recipient while its place stands on the host. No restart of flume host, and no store of the place's drive that cannot be read, SHALL record the end's delivery again, move the recipient's position back, make the end owed to that recipient again, or send that recipient its notice again (43, 77).

#### Scenario: A restart while the drive's store cannot be read

- **WHEN** a fix launched for `ops` and `boomdrive` delivers its code end, each is handed it by notice and confirms it, flume host restarts, the first settle after the restart runs while the store of the place's drive cannot be read, and two settles run after the store can be read again
- **THEN** status gives code's end delivered to `ops` and `boomdrive` under its one delivery key, the store of the place's drive holds that delivery once and each recipient's position at its number, the fake terminal records no second notice to either recipient, and flume's log names no delivery recorded again

### Requirement: A reader with storage of its own reads past its own position

`flume inbox --recipient <reader> --drive <drive> --after <number>` SHALL give every delivery of that drive's store naming the reader whose number lies past that number, in order, each with its number, its key and its message, and an end whole while its place stands on the host, and the number of the store's last event read, for the reader to save. It SHALL record no hand-over, move no position and confirm nothing (`a-reader-keeps-its-own-position`).

#### Scenario: Read twice

- **WHEN** `runner` reads a drive's store `--after 0` while it holds three deliveries naming it, then an end for another reader and an end for `runner` are recorded there, and `runner` reads `--after` the last number of its first read
- **THEN** the first read gives the three with their numbers and a last number at or past the third's, the second gives the end for `runner` alone with its number as the last number, and the store holds no hand-over to `runner` and no confirm by it

#### Scenario: An end whose place is gone

- **WHEN** `runner` reads past an end whose place the host let go of
- **THEN** the read gives the end's key, number and message as its delivery recorded them

### Requirement: flume keeps nothing for a reader with storage of its own

For a reader that the host's configuration names as one with storage of its own, flume SHALL hold no position, send no notice or batch, record no hand-over, wake nothing, keep no tidied place and refuse no drop, and status SHALL give the reader keeping its own position, never owed or expired. Its confirm SHALL be refused naming the reader and `--after`, writing nothing (`a-reader-keeps-its-own-position`).

#### Scenario: A confirm refused

- **WHEN** the host names `runner` a reader with storage of its own, and `flume confirm --recipient runner` runs with the key of a delivery that names `runner`
- **THEN** it is refused naming `runner` and `--after`, and nothing is written

#### Scenario: Status of an end for a reader with storage

- **WHEN** status is asked of a place whose code end names `ops` and `runner`, `runner` a reader with storage of its own, past the host's span
- **THEN** the end reads expired for `ops`, and keeping its own position for `runner`, which the host's `expired` does not list

### Requirement: A place with nothing left to do tells every recipient

The end of a landing place that held no change SHALL be recorded once, keyed `over/nothing`, in the write that makes its work over, in place of `over/done`. It SHALL reach each recipient, a role's address among them, by a notice, a wait or the inbox as a stage's end does. Its words SHALL say that nothing was left to do and name the base, its revision and the branch's last commit in full (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: A launcher in a pane

- **WHEN** a place launched with the recipient `ops`, which waits in the fake terminal, ends with no change
- **THEN** `ops` gets a notice of `over/nothing` that says nothing was left to do, its inbox gives the end with the base, its revision, and the full id of the commit that the branch stood at, and no end `over/done` is recorded

#### Scenario: A launcher that waits

- **WHEN** a caller confirmed the place's earlier ends and waits on it as it ends with no change
- **THEN** the wait answers with `over/nothing` and exits 0

#### Scenario: A role alone

- **WHEN** the place's one recipient is `east/planner`, which its source declares with a run
- **THEN** a run of `east/planner` is launched for the end, and the tidied place stays until the end is confirmed

#### Scenario: A settle repeated

- **WHEN** the place is settled again after the end was recorded
- **THEN** no second end is recorded and nothing more is committed to the store

## REMOVED Requirements

### Requirement: The inbox gives what waits on its recipient

**Reason**: It names a hold, and work has none.

**Migration**: Its text with no hold is the requirement "The inbox gives each place that waits on its recipient".

### Requirement: A tidied place's document stays while an end is pending for a recipient

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirement "A tidied place stays while an end is pending for a recipient".
