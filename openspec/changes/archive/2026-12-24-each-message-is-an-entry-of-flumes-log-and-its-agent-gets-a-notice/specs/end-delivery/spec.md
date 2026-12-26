## ADDED Requirements

### Requirement: One notice tells a recipient of all that waits

At its next wait a recipient with no storage of its own SHALL be sent one notice for every delivery that names it and that it has not read, claimed for it by nothing, but the end of a caller's drop or done, keyed `over/dropped` or `over/done`. While a notice stands over any of them, the next SHALL wait as `message-delivery` gives (43, 214; `each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`, `a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch`).

#### Scenario: Two messages and an end while a role works

- **WHEN** the fake agent of a role's run gives no channel and works, two messages for its address and a fix's end come, and its agent then goes quiet and its place settles
- **THEN** nothing is typed while it works, and the run's session is typed one line naming the first message and that three wait, each of the three recorded handed to the address by `notice` (S126)

#### Scenario: Something read before

- **WHEN** an end was handed to `ops` by its inbox, and a message comes for `ops` after it
- **THEN** the next notice to `ops` names the message and that one waits

#### Scenario: An end with nothing left to do

- **WHEN** the unit test `a_drops_or_a_dones_end_is_carried_by_no_notice` reads the delivery keys of a place's ends `over/dropped`, `over/done` and `over/nothing`
- **THEN** a notice carries the last alone, which wakes a role as any other end does

### Requirement: A new start lets go of a claim to the session before it

A new start of an address SHALL let go of each claim of a notice in flight to the session before it, since that session is over, and carry the claimed deliveries in its own prompt as it does any other that waits (`flume-host-holds-the-claims-of-hand-overs-in-flight`).

#### Scenario: A claim of a session that is over

- **WHEN** a claim of a message to a begun fix's address is left sending, the fix settles, and its code agent then stops and code is retried
- **THEN** nothing is posted to the first agent, the second start's prompt carries the message, its one hand-over is recorded by `session-start`, and no claim is left

## MODIFIED Requirements

### Requirement: A notice is never sent into a question or left typed

A notice that the terminal types SHALL be sent only while the terminal reads the recipient waiting, never working, asking or unknown, and SHALL count handed over once its send counts as sent, as "A notice's hand-over waits on its send's answer" gives, with no reading back, delivering nothing; a recipient not found SHALL record no hand-over (43, 54, 95, 214; core.11; `a-message-reaches-its-agent-or-waits-and-never-answers-its-question`).

#### Scenario: A recipient asking

- **WHEN** an end is read while the recipient's session is asking a person a question
- **THEN** no notice is sent, no hand-over is recorded, and the first settle that reads the session waiting sends it

#### Scenario: A recipient at work

- **WHEN** an end is read while the recipient's session reads working, and a later settle reads it waiting
- **THEN** nothing is typed into it while it works, no hand-over is recorded, and the later settle sends the notice once (54, 214; S126)

#### Scenario: A recipient gone

- **WHEN** the fake terminal finds no session by the recipient's name
- **THEN** no hand-over is recorded, the end stays pending, and the settle goes on with the place's other steps

### Requirement: An end for a standing address goes into the agent found by its name

At each settle that reads a notice due to a standing address, the terminal of its address's stream SHALL be asked for the session's agents, and one notice for all that waits sent through it to the one agent of the entry's name while it waits; none, more than one, or a part not read SHALL leave it handed to none; nothing of where the agent was SHALL be kept (43, 132, 190, 193, 214, C.7; core.11, core.28).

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
- **THEN** nothing is typed while it works, and the watch's settle types it one notice of the message, recorded handed by `notice` (214)

#### Scenario: A standing agent under herdr through the binary

- **WHEN** under the pinned herdr and the stand-in, a fix names `w/planner` as its recipient, a scratch source's roles file gives it `agent = "w-planner"` and `session = "w"`, the host declares the stream `w`, and a stand-in runs in `w` under the herdr name `w-planner`
- **THEN** the fix's end reaches that pane as one notice, and no place of a planner is made (43, 132, 193, C.5)

### Requirement: A notice names the place's brief and the end's key

An end's delivery SHALL keep, as its message, one line naming the place, the first line of its brief cut at 60 characters, the end, its key and the command that reads it whole, `flume inbox` for an end the place waits on a move for and `flume status <place>` for any other. The inbox SHALL give it with `flume confirm --recipient <recipient>` and the delivery's key, and a notice whose oldest delivery it is SHALL name its place, brief and end (43; core.11, core.25).

#### Scenario: A stop-short's notice

- **WHEN** a change whose brief begins "Every question a place asks reaches someone who answers it" ends short needing an answer at construct, the settle notices it to a pane, and `ops` runs `flume inbox`
- **THEN** the fake terminal records one line naming the place, that brief's line cut at 60 characters, "construct needs an answer" and `flume inbox --recipient ops`, and the inbox gives `stage/construct/1/ended-short` and `flume confirm --recipient ops` with the end's delivery key (S94)

#### Scenario: A delivery's notice

- **WHEN** the same place's construct delivers instead
- **THEN** the notice names `construct delivered` and the inbox, and the inbox gives `flume status`, the delivery's key and `flume confirm --recipient ops` with it

### Requirement: A hand-over delivers nothing

An end SHALL stay owed to a recipient until that recipient confirms its delivery's key or the key of a delivery numbered after it in the same store: a notice, a wait, the inbox, a session's start, a timeout and an expiry SHALL confirm nothing. Each hand-over SHALL be an event of its delivery's store, with to whom, when and by what, and a notice posted again SHALL be none. A notice SHALL go to a recipient only while nothing but a notice has handed it the end (43; weir 103; core.25).

#### Scenario: Handed and stopped before acting

- **WHEN** a fix's code delivers, its notice is sent to `ops`, and `ops` is then cleared without confirming it
- **THEN** status gives the end handed to `ops` by notice and owed to it, no second notice is sent within ten minutes, the one sent after them adds no event to the store, and `ops`'s next `flume inbox` gives it (S122)

#### Scenario: A notice claimed and not recorded

- **WHEN** a notice's send to `ops` is answered sent and the store's commit of its hand-over fails, and the place is settled again
- **THEN** no second notice is sent, and the settle records the hand-over at the claim's time

### Requirement: A notice confirms as its recipient

A notice's `flume inbox`, and each `flume confirm` that inbox gives, SHALL name the recipient the notice is sent to, since a caller acts as its own name where it names none, and an agent in a pane runs under the pane's. The delivery's message, every reader's, SHALL hold no way to confirm (43; weir 100, 102; core.25).

#### Scenario: A notice into a standing agent

- **WHEN** a fix for `madswan/planner`, which the host gives the standing agent `madswan-planner` in the session `madswan`, delivers, and the settle hands its end to that agent
- **THEN** the notice names `flume inbox --recipient madswan/planner`, which gives `flume confirm --recipient madswan/planner` with the end's delivery key; a confirm of that key as the agent's own name in its pane is refused, and the command the inbox names delivers the end (43, 132; weir 102)

### Requirement: A notice's hand-over waits on its send's answer

A notice's hand-over SHALL be recorded only once the program's channel took it or its send by the terminal, to a place's agent or any other session, counts as sent: answered sent, or given no answer, since the line may stand typed, and then posted again if unread. A send refused SHALL record nothing and take its claim back, leaving the end to the next settle's notice. A settle that reads another's claim of a notice whose send is in flight SHALL record nothing of it (43, 75; weir 103; core.25).

#### Scenario: A notice refused while another settle reads its claim

- **WHEN** a settle claims a notice to `ops`, another settle runs while its send is in flight, and the terminal then refuses the send, nothing typed
- **THEN** neither settle records a hand-over of the refused send, the claim is taken back, and the delivery that follows, the settle's own later pass or the next settle, sends the notice to `ops` once, its one hand-over recorded by that send (43, 75)

#### Scenario: A send with no answer

- **WHEN** a message comes for a begun fix whose fake agent waits and gives no channel, the fake terminal types the settle's notice and gives no answer, and the place is settled a minute later and again ten minutes after the notice, the message unread
- **THEN** the hand-over is recorded once, by `notice`, and status gives the message noticed; the settle a minute later types nothing, and the one after ten minutes types the line again and records no second hand-over (43, 54)

#### Scenario: A send to a standing agent with no answer

- **WHEN** a fix's code end comes for `madswan/planner`, whose standing agent waits, the fake terminal types the settle's notice into its session and gives no answer, and the place is settled a minute later and again ten minutes after the notice, the end unread
- **THEN** the hand-over is recorded once, by `notice`, and no claim is left; the settle a minute later types nothing, and the one after ten minutes types the line again and records no second hand-over (43, 54, 132)

#### Scenario: A send the start's terminal refused

- **WHEN** a message comes for such a fix, the fake terminal refuses each send of a settle, nothing typed, and the place is settled again once it takes them
- **THEN** the refused settle records no hand-over and leaves no claim, status gives the message waiting, and the next settle types the line and records its one hand-over (43, 54)

### Requirement: The settle hands each end once to each recipient with no storage of its own

The settle SHALL tell each recipient with no storage of its own of each end by a notice, one for all that waits, into its own session, at its next wait or through its program's channel, recorded once as a hand-over with to whom and when, and posted again only while it stays unread, the end owed while it lies past that recipient's position (7, 43, 46, 95, 214, 215).

#### Scenario: A delivery and its record

- **WHEN** a fix's code stage delivers at a head and the settle reads it, with the session `ops` waiting in the fake terminal
- **THEN** the fake terminal records one notice to `ops` naming the place and the end, and status gives the end handed to `ops` by notice with when, still owed to `ops`

#### Scenario: Settled twice

- **WHEN** the same place is settled again within ten minutes of its notice
- **THEN** the fake terminal records no second notice to `ops` (74)

#### Scenario: A recipient that is a reader with storage

- **WHEN** the host names `runner` a reader with storage of its own, a fix whose recipients are `ops` and `runner` delivers its code end, and sessions named `ops` and `runner` wait in the fake terminal
- **THEN** one notice goes to `ops` and none to `runner`, the end's delivery names both, and no hand-over to `runner` is recorded

### Requirement: A recipient no pane holds collects its ends

A recipient that no pane holds SHALL be sent no notice, and each end
pending for it SHALL stay pending, keeping its tidied place's document,
until it confirms the end, by `flume confirm` or by `flume inbox` or a
wait as itself with `--confirm` (43, 62).

#### Scenario: A landing for a recipient no pane holds

- **WHEN** a fix launched with the recipients `ops` and `boomdrive` delivers its code end, which `ops` reads by `flume inbox` and does not confirm, and lands while `ops` waits in the fake terminal and no pane holds `boomdrive`
- **THEN** `ops` gets one notice of the landing and no notice goes to `boomdrive`; the place is tidied, its document staying with code's end and the landing pending for `ops`, the landing handed to it by notice, and for `boomdrive`, handed to none; and once `ops` confirms them and `boomdrive` confirms them by `flume inbox --confirm` naming the place, the next settle removes the document (43, 62)

### Requirement: A delivery is claimed before it is handed

A settle SHALL claim every delivery of a notice or a batch at flume host before it sends, read the store and the times of the recipient's notices again, and drop what was handed or noticed meanwhile. Once the send counts as sent it SHALL commit each hand-over and let go of the claims; a send refused or not found SHALL let go of the claims and record nothing. A claim still sending SHALL be recorded by no other settle and hold its delivery out of every later one, until a new start (43, 75, C.7).

#### Scenario: Two settles at once

- **WHEN** two settles read the same batch for `ops` pending at once
- **THEN** one claims it and sends it, the other finds it claimed and sends nothing, and `ops` receives one prompt (75)

#### Scenario: A repeat already posted

- **WHEN** a settle reads a repeat due to `ops`, another settle posts it first and lets its claims go, and the first then claims
- **THEN** the first reads the host's document of the notices again, sends nothing and lets its claims go

#### Scenario: A send refused

- **WHEN** the fake terminal refuses the send of a batch to `ops`
- **THEN** no hand-over is recorded, no claim is left, and the next settle that reads `ops` waiting sends the batch

#### Scenario: A settle ended mid-send

- **WHEN** a claim for `ops` is left sending, and a new end comes for `ops`
- **THEN** the next batch holds the new end alone, and `ops`'s inbox gives both

### Requirement: A delivered end carries no part of its place's work

A delivery SHALL be all that its place's name says, so flume SHALL read
no part of one from its agent's words: a delivered end, its delivery's
message, its notice, the inbox and status SHALL carry no `partial`
field, whatever line the agent's last words begin with. A caller that
wants a part launches a place named for that part (the person,
2026-12-18: "It seems unambiguous to me").

#### Scenario: A delivery whose last words begin partial:

- **WHEN** a fix's code agent, whose last words begin with the line `partial: b.rs is left, since docs/b.md does not exist` and go on with its report, delivers for `ops`, and the settle hands the end to its pane
- **THEN** the fake terminal records one notice naming `code delivered` with no line after it, and status gives no `partial` field, on the stage's end or on the end recorded

## REMOVED Requirements

### Requirement: A recipient takes every delivery pending for it as one prompt

**Reason**: A recipient's session gets one line that says what waits, in place of the text of all that waits (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

**Migration**: The requirement "One notice tells a recipient of all that waits" holds how a recipient's session learns of them, and `flume inbox` gives each whole.

### Requirement: The deliver part takes the place of the terminal

**Reason**: No program takes a batch by a hook (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

**Migration**: The `message-delivery` requirement "The program's channel takes the notice" holds what goes in the terminal's place.
