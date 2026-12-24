# end-delivery Specification

## Purpose
How whoever a place's work is for learns how it ended with no polling and
nothing lost to a restart: each end delivered once into its recipient's
pane and recorded, pending until then, waited on by place and collected
by `flume inbox` (43, 46, 119, 120, 122; record 0009; core.25).

## Requirements

### Requirement: A notice is never sent into a question or left typed

A notice SHALL name the place, the end, the command that reads it and
the delivery's key. It SHALL be sent only while the terminal reads the
recipient waiting, never working, asking or unknown, and SHALL count
handed over on the terminal's answer sent, with no reading back,
delivering nothing; a send refused, or a recipient not found, SHALL
record no hand-over (43, 54, 95, 214; core.11).

#### Scenario: A recipient asking

- **WHEN** an end is read while the recipient's session is asking a person a question
- **THEN** no notice is sent, no hand-over is recorded, and the first settle that reads the session waiting sends it

#### Scenario: A recipient at work

- **WHEN** an end is read while the recipient's session reads working, and a later settle reads it waiting
- **THEN** nothing is typed into it while it works, no hand-over is recorded, and the later settle sends the notice once (54, 214; S126)

#### Scenario: A recipient gone

- **WHEN** the fake terminal finds no session by the recipient's name
- **THEN** no hand-over is recorded, the end stays pending, and the settle goes on with the place's other steps

### Requirement: The printed command delivers nothing

Where the terminal has no pane to deliver to, no notice SHALL be sent,
every end SHALL stay pending until its recipient confirms it, and status
SHALL give it (43, C.5).

#### Scenario: Under the printed command

- **WHEN** a stage ends under a fake terminal that refuses send
- **THEN** status gives the end pending for each recipient, handed to none, and the fake terminal records no send

### Requirement: A wait drives no settle while a caller keeps watch

While a caller keeps watch over the host, a wait SHALL settle nothing
and read only the host's state. While none does, it SHALL settle the
places where something is pending before each reading, as every acting
command does, whatever terminal the host binds (119, 122, 208, 225;
core.13).

#### Scenario: Under a watch

- **WHEN** a wait follows a place while a caller keeps watch
- **THEN** the wait makes no call to any seam but the store, and the place moves on only by the caller's settles

#### Scenario: Attended under any terminal

- **WHEN** a wait follows a place while no caller keeps watch
- **THEN** the wait settles the places where something is pending before each reading (119, 208, 225)

### Requirement: A lost conversation's end says flume left an agent in its pane

The end of a conversation's stage read lost while an agent the
terminal brought back stands in its pane SHALL say that flume left that
agent in its pane, in the end held on the place and in its notice to
each recipient (43, 77).

#### Scenario: A lost talk with a bare agent

- **WHEN** after a rebuild the fake terminal brings a talk's agent back bare, with the session `ops` waiting, and the settle reads talk lost
- **THEN** the end gives `left_in_pane`, and the fake terminal records one notice to `ops` naming talk lost and that flume left the agent in its pane (43, 77, S113)

#### Scenario: A lost talk with no agent

- **WHEN** a talk's agent is killed and the settle reads talk lost
- **THEN** the end gives no `left_in_pane`, and the notice says nothing of an agent left (43, 45)

### Requirement: An end for a standing address goes into the agent found by its name

At each settle that reads an end pending for a standing address and
handed to it by nothing, the terminal of its address's stream SHALL be
asked for the session's agents, and the end sent through it as a notice,
with every other delivery pending for the address in one prompt, to the
one agent of the entry's name while it waits; none, more than one, or a
part not read SHALL leave it handed to none; nothing of where the agent
was SHALL be kept (43, 132, 190, 193, 214, C.7; core.11, core.28).

#### Scenario: A standing agent waiting

- **WHEN** a fix names `madswan/planner` as its recipient, the entry gives `agent = "madswan-planner"` and `session = "madswan"`, the fake terminal holds that agent waiting in `madswan`, and the fix's code stage delivers
- **THEN** the agent receives one notice naming the place and the end, the end is recorded handed to `madswan/planner` by notice and pending for it, and no place is made (43, 132)

#### Scenario: A standing agent asking

- **WHEN** the standing agent is asking when the end is read, and later reads waiting
- **THEN** no notice is sent while it asks, the end is handed to none, and the first settle that reads it waiting sends it once (43; core.11)

#### Scenario: No agent of the name

- **WHEN** the fake terminal holds no agent named `madswan-planner` in `madswan` when the end is read
- **THEN** the end stays handed to none, nothing is claimed, and the settle goes on with the place's other steps (132)

#### Scenario: Two agents of the name

- **WHEN** the fake terminal holds two agents named `madswan-planner` in `madswan`
- **THEN** neither receives a notice, and the end stays handed to none (132)

#### Scenario: An agent revived under its name

- **WHEN** the standing agent takes one end, is removed, and another agent named `madswan-planner` is added in `madswan` under a new session key before the next end is read
- **THEN** the next notice reaches the new agent, and the removed one receives no second notice (132)

#### Scenario: The session from the entry's stream

- **WHEN** the entry gives `w/planner` `agent = "w-planner"` and no session, the stream `w` names `session = "w-main"`, and the fake terminal holds `w-planner` in `w-main`
- **THEN** the notice reaches it, asked of `w`'s terminal in `w-main` (143, 190, 193)

#### Scenario: The default stream's own session

- **WHEN** the entry gives `default/planner` only `agent = "w-planner"`, the default stream names no session, and the fake terminal holds `w-planner` in its own part
- **THEN** the notice reaches it, asked of the terminal's own part (107, 143, 193)

#### Scenario: A stream the host does not declare

- **WHEN** the entry gives `gone/planner` an agent, and the host declares no stream `gone`
- **THEN** no terminal is asked, and the end stays handed to none (143, 193)

#### Scenario: The inbox collects for a standing address

- **WHEN** an end is pending for `madswan/planner`, whose agent is away, and `flume inbox --recipient madswan/planner` runs
- **THEN** it collects the end as for any recipient, handed to the address by the inbox and pending for it, and the next settle sends no notice of it (43)

#### Scenario: A message to a standing agent at the watch's settle

- **WHEN** a caller messages `madswan/planner`, whose standing agent works, and the host's watch settles once it reads waiting
- **THEN** nothing is typed while it works, and the watch's settle hands it the message once, recorded handed by `message` (214)

#### Scenario: A standing agent under herdr through the binary

- **WHEN** under the pinned herdr and the stand-in, a fix names `w/planner` as its recipient, a scratch source's roles file gives it `agent = "w-planner"` and `session = "w"`, the host declares the stream `w`, and a stand-in runs in `w` under the herdr name `w-planner`
- **THEN** the fix's end reaches that pane as one notice, and no place of a planner is made (43, 132, 193, C.5)

### Requirement: A stop-short's end says until when its agent is kept open

The end of a stage ended short needing an answer SHALL carry, where its
agent is kept open for the answer, the time it is kept open until, in
the JSON form and in the notice's words (43, 198).

#### Scenario: The notice of a question

- **WHEN** a code agent stops short needing an answer at a time t, on a terminal that hands a running agent words
- **THEN** the end delivered to each recipient gives its agent kept open until t plus its `keep_open`, and the notice's words say so (43, 198)

### Requirement: A wait after an answer waits on the next end

A wait on a stage SHALL answer only an end of its current start read
after the last answer that start took in its session, so a wait after
an answer never answers the stop-short it answered (43, 198).

#### Scenario: Waiting again after an answer

- **WHEN** a caller's wait on code delivered its stop-short, the caller answered it in its session, and the caller waits on code again
- **THEN** the wait does not answer the stop-short as a read, and answers code's next end once it is read (43)

### Requirement: An end's recipients

An end's recipients SHALL be its place's, as its launch took them. A
stop-short's that named a role SHALL be that address alone, not the
place's. A stall's SHALL be the place's, the address the stop-short it
waits on named, of whichever stream, and the answerer behind the
place's own stream, each once. A drop's or a done's SHALL be the
place's that are no role's address (7, 41, 43, 130, 193).

#### Scenario: A stop-short that named a role

- **WHEN** a construct of a place in `east`, whose recipient is `east/operator`, stops short naming `ops`
- **THEN** the end stands pending for `east/ops` alone, and none of it for `east/operator` (41, S93)

#### Scenario: A stall of a question for another stream

- **WHEN** a construct of a place in `east`, whose recipient is `east/planner`, stopped short naming `west/design`, `west/operator` stands behind `west`, and the place stalls
- **THEN** the stall is delivered to `east/planner`, `west/design` and `east/operator`, once each, and not to `west/operator` (130, 193)

### Requirement: The inbox gives what waits on its recipient

`flume inbox` SHALL also give, as `waiting`, every place that waits on
its caller and that the recipient is a recipient of, was named by the
stop-short the place waits on, or was given a stall of as the answerer,
pending or not, with its kind, name, stream and brief's first line,
the move and since when, a stop-short's words, needs, key and the
address it named, and a hold's words, since and bound. It SHALL confirm
nothing for them (43, 130, 193; core.25).

#### Scenario: A question collected, then a restart

- **WHEN** `ops` collected a construct's stop-short by `flume inbox --confirm`, did nothing with it, and its restarted session runs `flume inbox` again
- **THEN** `ends` is empty, and `waiting` gives the place with the retry of construct as its move, since the stop-short, the agent's words and the key `stage/construct/1/ended-short`

#### Scenario: A question addressed to a role

- **WHEN** a place whose recipient is `east/planner` waits on a stop-short that named `east/ops`, and `east/ops`'s run runs `flume inbox`
- **THEN** `waiting` gives that place, naming `east/ops` as the stop-short's addressee

#### Scenario: The answerer's waiting places

- **WHEN** a pane-launched place stalled and its stall was handed to the answerer `east/operator`, and the answerer's run runs `flume inbox`
- **THEN** `waiting` gives that place, though `east/operator` is not among its recipients (193)

#### Scenario: A held question

- **WHEN** a recipient holds the waiting move with words and a bound of one hour
- **THEN** `waiting` gives the place with the hold's words, since when and its bound, and the next `flume inbox` gives it the same

### Requirement: A notice names the place's brief and the end's key

A notice SHALL stay one line, the end's message as its delivery
recorded it followed by the way its recipient confirms it, and SHALL
name the place, the first line of its brief cut at 60 characters, the
end, its key, the command that reads it whole, `flume inbox` for an end
the place waits on a move for and `flume status <place>` for any other,
and `flume confirm --recipient <recipient>` with the delivery's key (43;
core.11, core.25).

#### Scenario: A stop-short's notice

- **WHEN** a change whose brief begins "Every question a place asks reaches someone who answers it" ends short needing an answer at construct, and the settle hands it to a pane
- **THEN** the fake terminal records one line naming the place, "Every question a place asks reaches someone who answers it" cut at 60 characters, "construct needs an answer", `stage/construct/1/ended-short`, `flume inbox` and `flume confirm --recipient ops` with the end's delivery key (S94)

#### Scenario: A delivery's notice

- **WHEN** the same place's construct delivers instead
- **THEN** the notice names `flume status`, the delivery's key and `flume confirm --recipient ops` with its delivery key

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

### Requirement: A recipient no pane holds collects its ends

A recipient that no pane holds SHALL be sent no notice, and each end
pending for it SHALL stay pending, keeping its tidied place's document,
until it confirms the end, by `flume confirm` or by `flume inbox` or a
wait as itself with `--confirm` (43, 62).

#### Scenario: A landing for a recipient no pane holds

- **WHEN** a fix launched with the recipients `ops` and `boomdrive` lands while `ops` waits in the fake terminal and no pane holds `boomdrive`
- **THEN** `ops` gets one notice of the landing and no notice goes to `boomdrive`; the place is tidied, its document staying with code's end and the landing pending for `ops`, handed to it by notice, and for `boomdrive`, handed to none; and once `ops` confirms them and `boomdrive` confirms them by `flume inbox --confirm` naming the place, the next settle removes the document (43, 62)

### Requirement: A drop or a done is an end no notice carries

A drop, and a done of a place whose kind does not land, SHALL record an
end of the place, keyed `over/dropped` or `over/done`, in the write that
makes its work over. No notice of it SHALL be sent and no role SHALL be
woken for it: its delivery's recipients SHALL be the place's that are no
role's address, and it SHALL have no delivery where every recipient is
one (43, 52, 114, 132).

#### Scenario: A drop for a role and a reader

- **WHEN** the caller drops a live fix launched with the recipients `east/planner`, which the scratch source `acme` declares with a run, and `boomdrive`
- **THEN** status of the tidied document gives the end `over/dropped` pending for `boomdrive` alone; no notice is sent and no run of `east/planner` is launched; and the document stays until `boomdrive` confirms the end (43, 52, 62)

#### Scenario: A drop for a role alone

- **WHEN** the caller drops a live fix launched with the recipient `east/planner` alone, which `acme` declares with a run
- **THEN** the end `over/dropped` is recorded with no delivery, no notice is sent, no run of `east/planner` is launched, and the tidy keeps no document of the place (43, 52, 62, 132)

#### Scenario: A drop for a session in a pane

- **WHEN** the caller drops a live fix launched with the recipient `ops` while `ops` waits in the fake terminal, every earlier end confirmed
- **THEN** `ops` gets no notice of the drop, the end `over/dropped` stays pending for `ops`, and the document stays until `ops` confirms it (43, 52, 62)

#### Scenario: A done

- **WHEN** a place of a kind that does not land, launched with the recipient `boomdrive`, is declared done
- **THEN** the end `over/done` stands pending for `boomdrive`, and the tidied document stays until it is confirmed (43, 114)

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

### Requirement: An end pending past the host's span is expired

An end pending for a recipient once the host's span has passed since it
was read SHALL be expired for that recipient: still pending, shown so
with its recipient by status, the inbox and a wait, never dropped, and
delivered by its recipient's confirmation alone; a recipient's name no
confirmation was ever made under SHALL be shown so (43, 56; weir 104,
106).

#### Scenario: A misspelt recipient

- **WHEN** a fix launched naming the recipient `bomdrive` lands, nothing collects its ends, and the fake host's clock moves past the week the host's span gives
- **THEN** status gives each end expired for `bomdrive`, a name never confirmed under, the host's status lists them, the tidied document stays, and a drop of it is refused naming `bomdrive` (S123)

#### Scenario: Confirmed once expired

- **WHEN** the operator runs `flume confirm --recipient bomdrive` with the ends' delivery keys
- **THEN** they are delivered, `bomdrive` reads known, and the next settle removes the document (weir 104, 106, 107)

### Requirement: A notice confirms as its recipient

A notice's `flume confirm` SHALL name the recipient it is sent to,
since a caller confirms as its own name where it names none, and an
agent in a pane runs under the pane's. The delivery's message, every
reader's, SHALL hold all of the notice but its way to confirm (43; weir
100, 102; core.25).

#### Scenario: A notice into a standing agent

- **WHEN** a fix for `madswan/planner`, which the host gives the standing agent `madswan-planner` in the session `madswan`, delivers, and the settle hands its end to that agent
- **THEN** the notice names `flume confirm --recipient madswan/planner` with the end's delivery key; a confirm of that key as the agent's own name in its pane is refused, and the command the notice names delivers the end (43, 132; weir 102)

### Requirement: A notice's hand-over waits on its send's answer

A notice's hand-over SHALL be recorded only once the terminal answered
its send sent. A settle that reads another's claim of a notice whose
send is still unanswered SHALL record nothing of it, and a send refused
SHALL take its claim back, leaving the end to the next delivery's
notice (43, 75; weir 103; core.25).

#### Scenario: A notice refused while another settle reads its claim

- **WHEN** a settle claims a notice to `ops`, another settle runs while its send is in flight, and the terminal then refuses the send, nothing typed
- **THEN** neither settle records a hand-over of the refused send, the claim is taken back, and the delivery that follows, the settle's own later pass or the next settle, sends the notice to `ops` once, its one hand-over recorded by that send (43, 75)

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

### Requirement: The settle hands each end once to each recipient with no storage of its own

The settle SHALL hand each end to each recipient with no storage of its
own once, as a notice into its own session at its next wait, recorded as
a hand-over with to whom and when, the end owed while it lies past that
recipient's position (7, 43, 46, 95, 214, 215).

#### Scenario: A delivery and its record

- **WHEN** a fix's code stage delivers at a head and the settle reads it, with the session `ops` waiting in the fake terminal
- **THEN** the fake terminal records one notice to `ops` naming the place and the end, and status gives the end handed to `ops` by notice with when, still owed to `ops`

#### Scenario: Settled twice

- **WHEN** the same place is settled again after the end was handed over
- **THEN** the fake terminal records no second notice to `ops` (74)

#### Scenario: A recipient that is a reader with storage

- **WHEN** the host names `runner` a reader with storage of its own, a fix whose recipients are `ops` and `runner` delivers its code end, and sessions named `ops` and `runner` wait in the fake terminal
- **THEN** one notice goes to `ops` and none to `runner`, the end's delivery names both, and no hand-over to `runner` is recorded

### Requirement: A wait names its place and answers at once with an end it finds

`flume wait` SHALL name a place and its stage or its submission, and the
recipient it waits as. It SHALL answer at once with an end of that stage
or submission owed to the recipient, recording a hand-over by the wait,
and confirming it where `--confirm` is given as far as "A call that
confirms on receipt never passes a delivery it did not give" lets it;
and answer one the recipient's position passed as a read, handing
nothing over (43).

#### Scenario: A restarted recipient waits again

- **WHEN** a recipient's session restarts while waiting on a place's submission, the submission lands, and the recipient runs the same wait
- **THEN** the wait answers at once with the landing and its commit, and the end reads handed to that recipient by the wait and still owed to it

#### Scenario: A wait that confirms

- **WHEN** the recipient, owed nothing before the landing, runs the wait again with `--confirm`
- **THEN** it answers with the landing, and the recipient's position stands at the landing's number, the wait's hand-over and its confirm recorded together (weir 103)

### Requirement: A wait with no end to answer follows the host until one or its timeout

Where no end of its stage or submission is owed to its recipient or
passed by that recipient's position, `flume wait` SHALL follow the
host's state until such an end, or exit still waiting when its timeout
passes (43).

#### Scenario: The timeout

- **WHEN** a wait with a timeout of one minute finds nothing owed and the place's stage still runs after a minute
- **THEN** the wait exits still waiting, with its own exit, and records no hand-over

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

### Requirement: The inbox confirms on receipt where --confirm is given

`flume inbox` SHALL confirm on receipt where `--confirm` is given, as
"A call that confirms on receipt never passes a delivery it did not
give" says. Status, a wait's read and an inbox for another recipient
SHALL confirm nothing (43, 214, core.25).

#### Scenario: Collected and confirmed

- **WHEN** two ends of two places are owed to `ops`, its `flume inbox` has given both, and `ops` runs `flume inbox --confirm`
- **THEN** the answer holds both ends, `ops`'s position moved by this call to the later one's number, and a third `flume inbox` gives nothing

### Requirement: A batch to a recipient holds the deliveries of every store

A batch, an inbox and status SHALL give a recipient what each store that the host keeps owes it, the store of each drive it serves and its store of the host, each delivery with the drive of its store, `host` for the store of the host, and SHALL commit each hand-over and confirm in the store of its delivery, one commit for each store (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: An end and a message in two stores

- **WHEN** over the fakes, a fix of an attached drive delivers its code end for `east/planner` while a message for `east/planner` is owed in the store of the host, and `flume inbox --recipient east/planner --confirm` runs
- **THEN** the answer gives the end with its drive and the message with `host`, the attached drive's store holds the end's hand-over and confirm, the store of the host holds the message's, and the next `flume inbox` gives nothing

### Requirement: A delivered end carries no part of its place's work

A delivery SHALL be all that its place's name says, so flume SHALL read
no part of one from its agent's words: a delivered end, its delivery's
message, its notice, the inbox and status SHALL carry no `partial`
field, whatever line the agent's last words begin with. A caller that
wants a part launches a place named for that part (the person,
2026-12-18: "It seems unambiguous to me").

#### Scenario: A delivery whose last words begin partial:

- **WHEN** a fix's code agent, whose last words begin with the line `partial: b.rs is left, since docs/b.md does not exist` and go on with its report, delivers for `ops`, and the settle hands the end to its pane
- **THEN** the fake terminal records one notice naming `code delivered` with no line after it and the end's key, and status gives no `partial` field, on the stage's end or on the end recorded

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
- **THEN** a run of `east/planner` is launched for the end, and the tidied place's document stays until the end is confirmed

#### Scenario: A settle repeated

- **WHEN** the place is settled again after the end was recorded
- **THEN** no second end is recorded and nothing more is committed to the store

### Requirement: An earlier submission's end is an end of its own

An end of an earlier submission SHALL be recorded and delivered to the place's recipients as any submission's, keyed by its own number, marked as an earlier one's, its notice saying that a later submission was made. An end already recorded SHALL not be recorded again (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: The notice of an earlier submission's failure

- **WHEN** the unit test `an_earlier_submissions_end_says_a_later_one_was_made` gives the notice of submission 2's failure while submission 3 is open
- **THEN** its words say that the earlier submission 2 failed and that submission 3 was made since, with the key `submission/2/failed`

#### Scenario: Recorded once

- **WHEN** the unit test `an_earlier_submissions_end_is_recorded_once` records a place's update that holds submission 1's withdrawal, then another that holds it still
- **THEN** the place's ends hold it once

#### Scenario: A wait on the submission waits on the last one

- **WHEN** the unit test `a_wait_on_the_submission_passes_an_earlier_ones_end` asks what answers a wait on the submission of a place with submission 1 failed and submission 2 open
- **THEN** nothing answers it yet

### Requirement: A notice of a held branch says that the work goes on waiting

The words of a held branch's end SHALL name the branch, the check and the file, and say that nobody's work is blamed, that this work stays in the merge queue, and what ends the hold. They SHALL ask nothing of the reader and SHALL name no repository (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: The words

- **WHEN** the unit test `a_held_branch_is_told_in_plain_words` words the end of a hold of `main` on `root:format` and `src/lib.rs`
- **THEN** they are "still waits in the merge queue: main is held, because the check root:format read src/lib.rs, and the tested files do not hold it as the check read it. Nobody's work is blamed. This work goes on by itself once a change of main ends the hold", and the notice's command is `flume status <place>`

### Requirement: A held branch's end is owed to the place's recipients

The end of a held branch SHALL be a delivery to each of the place's recipients, under the key `branch-held/<branch>/<since>`, committed with the write that records it and owed until each confirms it, as any end is (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`, `an-ends-delivery-is-committed-with-the-write-that-records-the-end`).

#### Scenario: Two recipients

- **WHEN** the engine scenario "branch held: whoever launched the work is told once, and the work goes on waiting" holds the base of a fix launched for `ops` and `boomdrive`
- **THEN** the store of the fix's drive holds one delivery under that key for both, `ops`'s confirm of the key delivers it to `ops`, and `boomdrive` is still owed it

### Requirement: A held branch's end answers no wait on the submission

A wait on a place's submission SHALL go on past the end of a held branch and answer the submission's own end (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: A wait during a hold

- **WHEN** the unit test `a_wait_on_the_submission_passes_a_held_branch` reads the newest end of the submission of a place that holds a held branch's end, first alone and then with submission 1 landed
- **THEN** the first finds none, and the second finds the landing
