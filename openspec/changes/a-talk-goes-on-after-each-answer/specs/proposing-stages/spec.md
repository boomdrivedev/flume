# Spec Delta

## ADDED Requirements

### Requirement: No stage proposes without the words that name its claims

A stage that proposes SHALL NOT start while its store of claims cannot say what names them. Its start SHALL be refused with the store's words, until a retry (`a-prompt-is-filled-whole-and-never-sent-with-a-blank`).

#### Scenario: A store that cannot be asked

- **WHEN** the engine scenario `a_store_that_cannot_be_asked_starts_no_proposal` launches the place while the fake claim store cannot be read, and settles it
- **THEN** no agent opens, and draft is refused with the store's words

### Requirement: An answer leaves an open elaboration open

In a place whose elaboration is open, a round that ends accepted or dropped SHALL end the round alone. Neither the stage nor the place SHALL end by it: the stage SHALL stay as it stands with its session kept, and go on at the next message (`a-stage-that-proposes-waits-on-the-persons-round-in-boom`).

#### Scenario: An accept of a stage of claims

- **WHEN** the scenario `proposing stages: an answer leaves an elaboration open` has draft, of a place of `elb-1`, wait on its round, and ada accepts `a@1`
- **THEN** draft has no end, no agent of it starts, the next stage does not start, and a message then resumes draft's session

#### Scenario: A drop

- **WHEN** the same scenario has ada drop `a@1`
- **THEN** the place goes on, and draft has no end

#### Scenario: A second round

- **WHEN** the resumed draft proposes `b@1` and goes quiet, and ada sends it back
- **THEN** draft waits on the round of `b@1`, and its session resumes with the notes

### Requirement: The agent hears of an answer with its next words

Each act that accepted, rejected, dropped or withdrew a version of an open talk or of an open elaboration SHALL be given to the stage's agent once, before the next words that it gets: a message, a send back, a sent note or an answer. It SHALL be named with its versions and who made it. It SHALL wake nobody.

#### Scenario: An accept and then a message

- **WHEN** the scenario `proposing stages: the next words tell of an answer` has ada accept `a@1` while conclude hibernates, and the caller then sends two messages
- **THEN** conclude sleeps until the first message, which begins with the accept of `a@1` by ada, and the second does not

#### Scenario: After a restart

- **WHEN** flume host starts again between the accept and the message
- **THEN** the message begins with the accept still

### Requirement: A stage that answered a message is idle

In an open elaboration, a stage that took a round and whose agent then goes quiet with nothing new proposed SHALL stand idle, and SHALL NOT end short.

#### Scenario: A message that asked for no version

- **WHEN** the scenario `proposing stages: a stage that answered a message is idle` accepts `a@1` of draft, of a place of `elb-1`, and a message resumes draft, which goes quiet with nothing new for longer than its quiet limit
- **THEN** draft stands idle with its session kept, and nobody gets a notice

#### Scenario: Nothing was ever proposed

- **WHEN** draft goes quiet and never proposed anything
- **THEN** draft ends short in flume's words

### Requirement: A talk of an elaboration waits on the person once quiet

A talk of an open elaboration whose agent is quiet while a version of it waits SHALL read as waiting on the person's round, and SHALL go on at any message. Its agent SHALL hibernate when it would have without the round.

#### Scenario: A quiet talk with a proposal

- **WHEN** the scenario `proposing stages: a talk of an elaboration waits` has conclude propose `a@1` and go quiet, and a message then comes
- **THEN** status says that the place waits on the person's round with `a@1`, and conclude takes the message under its first start

## MODIFIED Requirements

### Requirement: A stage is told what names its claims in its store

Where the store of claims gives a variable for the id of the place's claims, the prompt of a stage that proposes SHALL say that this variable names each claim and that none is given the origin. The words of a send back, and of an accept that resumes, SHALL name the origin only for an agent whose environment holds no such variable. Where the store takes no id, each SHALL name the origin alone (`a-version-names-the-intents-it-serves-beside-its-correlation-id`).

#### Scenario: A store that takes a correlation id

- **WHEN** the engine scenario `a_store_that_takes_a_correlation_id` begins draft over a store that takes one, and `a@1` is accepted under the place's own id
- **THEN** draft's agent was given that id in the store's variable and told to give no claim the origin, and draft is delivered

#### Scenario: An older store

- **WHEN** the engine scenario `an_older_store_is_given_no_id` begins draft over a store that takes none, and `a@1` is accepted under the origin that the place's own id makes
- **THEN** draft's agent was given no such variable and told that origin, and draft is delivered

### Requirement: A stage that proposes is told its origin

After its own text, the prompt of a stage that proposes SHALL give what names its place's claims. It SHALL tell a stage that delivers claims that flume then waits on the person's round, and that a send back comes to the same session with the notes, and a talk that a send back reaches it as a message while it goes on. In an elaboration it SHALL tell each that the elaboration goes on after each answer until it is closed. A stage that neither delivers claims nor talks SHALL get none of these words.

#### Scenario: The words of a stage that proposes

- **WHEN** a kind's stage `conclude` delivers claims, and its place runs the elaboration `elb-1`
- **THEN** conclude's prompt holds its own text, then the id `elb-1`, and words that flume waits on the person's round, that a send back comes to the same session, and that `elb-1` goes on until it is closed; and the prompt of the kind's stage `gather`, which delivers commits, holds none of them

#### Scenario: The words of a talk

- **WHEN** a kind's stage `conclude` is a talk, and its place runs the elaboration `elb-1`
- **THEN** conclude's prompt holds its own text, then the id `elb-1`, and words that a send back reaches it as a message and that `elb-1` goes on until it is closed; and the prompt of the kind's stage `gather`, which delivers commits, holds none of them

### Requirement: An accept ends a stage only where its agent came to its end

An agent comes to the stage's end where it ends its own turn with the stage's work proposed. Where it did so at any time since the stage's entry, an accept SHALL end the stage whatever became of the agent after, but in an open elaboration. An accept SHALL NOT end the stage of an agent that was cut off, lost before that. What decides SHALL be the agent's turn alone, with no list of kinds and no count of claims (`flume-reads-a-proposing-stages-round-at-each-settle-through-its-claims-seam`).

#### Scenario: Lost after it came to its end

- **WHEN** draft waited on its round, a message resumed it, its agent was lost in that turn, and ada accepts `a@1`
- **THEN** draft ends delivered, and no agent of it starts

### Requirement: An accept resumes an agent that was cut off

The accept of what an agent that was cut off had proposed SHALL resume the stage's own session with the acts of the round, asking no person. The agent proposes what is left, and the stage waits on its next round; or it ends its turn, and the same accept SHALL then end the stage, which in an open elaboration stands idle instead.

#### Scenario: Cut off, with nothing left

- **WHEN** draft's agent was lost in its turn with `a@1` proposed, and ada accepts `a@1`
- **THEN** draft is not delivered, and `draft:1.1` starts carrying its session, its prompt naming the accept by ada and asking for what is left; and once that agent ends its turn with nothing new, draft ends delivered, and in a place of the open elaboration `elb-1` stands idle

#### Scenario: Cut off, with more to propose

- **WHEN** the resumed agent proposes `b@1` and goes quiet, and ada accepts `b@1`
- **THEN** draft waits on its next round, and the accept of `b@1` ends it delivered

### Requirement: Accept ends the stage as it would have ended

In a place of no open elaboration, a round on the stage's origin that ends accepted SHALL end the stage, its agent having come to its end, as it would have ended without proposing: delivered at its deliverable read at that settle's head, or a conversation finished. The place SHALL then go on as its kind says, and the stage's hibernated session SHALL not be resumed.

#### Scenario: An accept moves the place on

- **WHEN** draft waits, and the fake claim store answers its origin's round ended accepted by ada
- **THEN** draft reads delivered, the kind's next stage starts, and no agent of draft starts again

#### Scenario: An accept of a landing kind's last stage

- **WHEN** the last stage of a kind that lands waits on its round, and the round ends accepted
- **THEN** the stage reads delivered and the place is submitted at its head

#### Scenario: An accept of a conversation

- **WHEN** conclude waits after its caller's finish, and the round ends accepted
- **THEN** conclude reads finished, and the place goes on as its kind says

### Requirement: Drop drops the place

In a place of no open elaboration, a round that ends dropped, by a drop, a reject that says neither or a withdrawal by its author, SHALL drop the place as its caller's drop does, with no agent to end. Its end SHALL be `over/dropped`, and flume's words SHALL name each act that ended the round and who made it.

#### Scenario: The person drops the proposal

- **WHEN** draft waits, and ada drops `a@1`
- **THEN** the place's work is over with the end `over/dropped`, no agent is closed through the fake terminal, and the end's words name the drop by ada

#### Scenario: The author withdraws the proposal

- **WHEN** draft waits, and the fake claim store answers its origin's round ended dropped by a withdrawal with the reason "folded into b"
- **THEN** the place's work is over with the end `over/dropped`, and the end's words name the withdrawal and "folded into b"

### Requirement: Any other end, and a newer try, keep the drafts

A place that ends in any way but a drop or the close of its elaboration SHALL withdraw nothing. A dropped place whose launch goes on at a newer lease, or in a later try of its work, SHALL withdraw nothing, so the next agent goes on from its drafts.

#### Scenario: A place that is done

- **WHEN** `a@1` waits, and the caller says that the place is done
- **THEN** the place is removed, and the fake claim store is asked no withdrawal

#### Scenario: A newer try goes on from the drafts

- **WHEN** the engine scenario `a_newer_try_keeps_the_drafts` offers the place's launch again at lease 2, and in another run a later try of its work, while `a@1` waits
- **THEN** the old place is dropped and the new one stands, and `a@1` waits still

### Requirement: Status names the round a stage waits on

Status SHALL give a stage that waits on its round with its place's origin, each version that waits as the last read gave it, and since when the stage waits. The place's line SHALL say that it waits on the person's round. Status SHALL give the words of the last read that could not run, until a read runs.

#### Scenario: Status of a waiting round

- **WHEN** draft waits on its round, the last read giving `a@1` waiting
- **THEN** status gives draft waiting on the person's round on the origin that the place keeps, with `a@1` waiting and since when, and the place's line says it waits on the person's round

## REMOVED Requirements

### Requirement: An accept or a drop tells a talk that goes on nothing

**Reason**: The agent of a talk that goes on works better when it knows what the person accepted and dropped.
**Migration**: "The agent hears of an answer with its next words" gives each such act with the next words, and still wakes nobody.
