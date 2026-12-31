# proposing-stages Specification

## Purpose
A stage whose kind says it proposes claims waits, where it would end, on the person's round on its place's origin, its agent asleep and its session kept. Accept ends the stage whose agent came to its end, send back resumes its own session with the notes, and drop drops its place (`a-stage-that-proposes-waits-on-the-persons-round-in-boom`). A talk that goes on is told of each send back by a message, and no answer ends it (`a-stages-end-takes-the-policy-auto-or-manual`). In an elaboration, a stage that delivers claims goes on so too: a send back resumes its session, an accept or a drop ends nothing, and the stage stands open until the elaboration is closed (`an-elaboration-stays-open-until-it-is-closed`).

## Requirements

### Requirement: A stage that proposes is told its origin

After its own text, the prompt of a stage that proposes SHALL give what names its place's claims. It SHALL tell a stage that delivers claims that flume then waits on the person's round, and that a send back comes to the same session with the notes, and a talk that a send back reaches it as a message while it goes on. In an elaboration it SHALL tell each that the elaboration goes on after each answer until it is closed. A stage that neither delivers claims nor talks SHALL get none of these words.

#### Scenario: The words of a stage that proposes

- **WHEN** a kind's stage `conclude` delivers claims, and its place runs the elaboration `elb-1`
- **THEN** conclude's prompt holds its own text, then the id `elb-1`, and words that flume waits on the person's round, that a send back comes to the same session, and that `elb-1` goes on until it is closed; and the prompt of the kind's stage `gather`, which delivers commits, holds none of them

#### Scenario: The words of a talk

- **WHEN** a kind's stage `conclude` is a talk, and its place runs the elaboration `elb-1`
- **THEN** conclude's prompt holds its own text, then the id `elb-1`, and words that a send back reaches it as a message and that `elb-1` goes on until it is closed; and the prompt of the kind's stage `gather`, which delivers commits, holds none of them

### Requirement: A stage is told what names its claims in its store

Where the store of claims gives a variable for the id of the place's claims, the prompt of a stage that proposes SHALL say that this variable names each claim and that none is given the origin. The words of a send back, and of an accept that resumes, SHALL name the origin only for an agent whose environment holds no such variable. Where the store takes no id, each SHALL name the origin alone (`a-version-names-the-intents-it-serves-beside-its-correlation-id`).

#### Scenario: A store that takes a correlation id

- **WHEN** the engine scenario `a_store_that_takes_a_correlation_id` begins draft over a store that takes one, and `a@1` is accepted under the place's own id
- **THEN** draft's agent was given that id in the store's variable and told to give no claim the origin, and draft is delivered

#### Scenario: An older store

- **WHEN** the engine scenario `an_older_store_is_given_no_id` begins draft over a store that takes none, and `a@1` is accepted under the origin that the place's own id makes
- **THEN** draft's agent was given no such variable and told that origin, and draft is delivered

### Requirement: A statechart kind's stage waits on its round too

A session of a statechart kind's stage that delivers claims SHALL be told its origin, wait on the person's round and be moved by its end as a simple kind's stage is, and its stage SHALL go on until its sessions ended. A launch of such a kind SHALL be refused as one of a simple kind is, naming the stage by its path, where the repository binds no claims profile or the profile names no origin.

#### Scenario: Two sessions wait on one round

- **WHEN** the two sessions of `main.work`, which deliver claims, go quiet with `a@1` and `b@1` waiting, and ada then accepts both
- **THEN** both hibernate by the round and `main` stays at `work`, and the accept ends both delivered and takes `main` on

#### Scenario: A session that was cut off

- **WHEN** the first session is lost in its turn, the second waits on the round, and ada accepts what waits
- **THEN** the second ends delivered, the first's own session resumes, and `main` stays at `work` until the first ends its turn

#### Scenario: No claims profile

- **WHEN** the kind is launched in a repository that binds no claims profile
- **THEN** the launch is refused naming the kind and `main.work`, and nothing is made

### Requirement: A stage that proposes waits on its round where it would end

Where a stage that proposes would end delivered, at its deliverable read while its agent is quiet, or a conversation at its caller's finish, flume SHALL instead hibernate its agent and keep its session, whatever its kind says of hibernating. Anything unread, or a message unconfirmed, at its live agent's address SHALL hold off a settle's doing so. The stage SHALL then wait on the person's round on its place's origin, with no end, its room and account free, and never stuck, lost or past its limit.

#### Scenario: A delivered stage waits on its round

- **WHEN** a stage `draft` that proposes `decision`, which its kind does not hibernate, commits its deliverable and its agent goes quiet, while the fake claim store answers its origin with `a@1` waiting
- **THEN** draft's agent is closed through the fake terminal, its start reads not live with its session kept, draft has no end and waits on the person's round, the kind's next stage has not started, and draft holds no room and no account

#### Scenario: A conversation finished by its caller

- **WHEN** a caller finishes a conversation `conclude` that proposes `narrative`
- **THEN** conclude waits on the person's round with its session kept, and no end of conclude is recorded

#### Scenario: A long wait

- **WHEN** draft waits on its round three hours past its quiet limit
- **THEN** draft is never read stuck, lost or working past its limit, and nothing of the place changes

### Requirement: A version that waits counts since the stage's last ask

A version that waits SHALL count only where Boom's log took it after the entry at the stage's last ask. Where the last ask is an answer at which that entry could not be read, or the version's own entry cannot be read, it SHALL NOT count (`a-deliverable-counts-only-when-made-since-its-stages-last-ask`).

#### Scenario: After an answer only what was proposed since counts

- **WHEN** draft proposes `a@1` in entry 41, stops short, takes its answer at entry 44, and goes quiet with nothing new, and then `b@1` is proposed in entry 45
- **THEN** draft is not delivered and the stop check names a version proposed since the answer, and once `b@1` waits, draft waits on its round

### Requirement: An agent lost in its turn opens no round

An agent lost in the middle of its turn SHALL open no round, whatever waits: one whose record says that a failed call or a usage limit broke its latest turn off, and one that exited and whose record does not say that its turn ended.

#### Scenario: A turn that a failed call broke off

- **WHEN** a failed call breaks off the turn of draft's agent while `a@1` waits
- **THEN** draft waits on no round, and past its quiet limit it ends short with the failure's words

#### Scenario: A turn that a usage limit broke off

- **WHEN** draft's agent stops at its account's usage limit while `a@1` waits
- **THEN** draft waits on no round and starts again under the pool's next account

#### Scenario: An agent that exits in its turn

- **WHEN** draft's agent exits while `a@1` waits, its turn under way, or its record unable to say
- **THEN** draft reads lost and waits on no round

### Requirement: The round is read at each settle

While a stage waits on its round, each settle of its place SHALL read the round on the place's origin once through the claim store, waiting for nothing. A place whose stage waits on its round SHALL count as pending for a caller's watch, which settles it. A read that could not run SHALL change nothing, and status SHALL give its words until a read runs.

#### Scenario: The round goes on

- **WHEN** draft waits, and the fake claim store answers its origin with `a@1` still waiting at two settles of the watch
- **THEN** the place is among those the watch settles, the fake claim store records one read of the origin for each settle, and nothing of the place changes

#### Scenario: A read that could not run

- **WHEN** draft waits, the fake claim store cannot read at one settle with the words "the store cannot be opened", and then answers the round ended accepted
- **THEN** the first settle changes nothing and status gives "the store cannot be opened", and the next settle ends draft delivered

### Requirement: A round's end moves a stage that stands still

Each settle SHALL read the round of a stage that proposes and stands still: one whose agent was lost, never began, was stopped or hibernates for another reason, or that ended short with no question of its agent's open, its place stalled or not. A round of the stage's own that ended SHALL move it as it moves a stage that waits, an agent kept open ended once quiet. Any other round SHALL change nothing.

#### Scenario: An accept ends a stage that stands still

- **WHEN** draft was ended short by flume with its agent kept open, or was stopped or hibernated by its caller once its turn ended, and ada then accepts `a@1`
- **THEN** the next settle ends draft delivered once, no agent of draft is live or starts again, and the kind's next stage starts

#### Scenario: A place that stalled before flume host started

- **WHEN** draft ended short with no round of its own, its place stalled, ada accepted `a@1`, and flume host starts 13 hours later
- **THEN** the first settle of its watch ends draft delivered, and the next adds no end

#### Scenario: A drop of a place that stands still

- **WHEN** draft was lost in its turn, and ada drops `a@1`
- **THEN** the place's work is over with the end `over/dropped`, and the end's words name the drop by ada

#### Scenario: A send back of a stage that flume ended short

- **WHEN** draft was ended short by flume, and ada sends back `a@1` with two notes
- **THEN** draft's own session resumes with the notes and goes on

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

### Requirement: A stage that was cut off and cannot go on ends short

Where that session cannot be resumed, or its agent is cut off again after the same accept, the stage SHALL end short, needing an answer, with one notice and no fresh agent. Flume's words SHALL say that it was cut off, and name each version that it had proposed, the origin and the command that starts it again. The stage SHALL stand so until its caller's retry or a newer act of the person.

#### Scenario: A session that cannot be resumed

- **WHEN** draft's agent was lost in its turn with `a@1` proposed, its profile carries no session, and ada accepts `a@1`
- **THEN** draft ends short, its words naming `a@1`, the origin and `flume retry paper--cache`, no agent of it starts, and a later settle changes nothing

#### Scenario: Cut off again

- **WHEN** the agent that the accept of `a@1` resumed is lost in its turn too
- **THEN** draft is resumed no second time on that accept, and ends short cut off

### Requirement: Status says that a stage was cut off

The line of a place whose stage ended short cut off SHALL say `cut off` until the place reads stalled, and the stage's end SHALL say it after that too. Nothing SHALL say that the stage is done.

#### Scenario: Status of a stage that was cut off

- **WHEN** draft ended short cut off
- **THEN** the place's line says `cut off`, and no end delivered of draft is recorded

### Requirement: What keeps a stage that stands still

A question that the stage's agent asked and nobody answered SHALL keep the stage as it stands, and so SHALL a conversation that its caller has not finished (`a-conversation-ends-only-on-its-callers-finish`). A stage that its caller stopped SHALL wait on its caller's retry: a send back SHALL NOT start it, and neither SHALL an accept where its agent was cut off. Which stages this binds SHALL follow from what a stage delivers, and from no list of kinds.

#### Scenario: An open question

- **WHEN** draft stopped short with a question that nobody answered, and ada accepts `a@1`
- **THEN** draft still waits on its answer, with its agent kept open

#### Scenario: A question asked again after the place stalled

- **WHEN** draft stopped short, its place stalled on that question, draft asked anew, and ada accepts `a@1`
- **THEN** draft waits on the new question since it was asked, and its place is not stalled, also once flume host starts again

#### Scenario: A question after a send back

- **WHEN** flume ended draft short, ada sent `a@1` back, the resumed agent stops short with a question, and ada accepts `a@1`
- **THEN** the question stands under a key of its own, and draft still waits on its answer

#### Scenario: A conversation that its caller has not finished

- **WHEN** the round on the origin of the talk `conclude` ends accepted while conclude goes on, and in another run once conclude was lost
- **THEN** conclude stands as it stood

#### Scenario: A send back of a stage that its caller stopped

- **WHEN** draft's caller stopped it, and ada sends back `a@1`
- **THEN** draft stays stopped

#### Scenario: An accept of a stage that its caller stopped in its turn

- **WHEN** draft's caller stopped its agent in the middle of its turn, and ada accepts `a@1`
- **THEN** draft stays stopped, and no agent of it starts

### Requirement: An entry of the claim store wakes the stages that wait on it

`flume host` SHALL watch the files that the claim store names for each drive on which a settle reads a stage's round. As one of them changes, it SHALL settle at once each place whose stage's round is read in that store, and no other for it. While it hears the store, no minute SHALL settle a place whose round a settle read as going on (`news-from-outside-wakes-a-tool-and-decides-nothing`, `each-wait-names-whom-or-what-it-waits-on`).

#### Scenario: An answer wakes its stage

- **WHEN** the unit test `an_answer_in_the_claim_store_wakes_the_stage_that_waits_on_it` has draft wait three minutes on a store that is heard, and ada then accepts, which writes the store's log
- **THEN** no minute settles the place or reads its round, and the write ends draft delivered with no look and no ring of the clock

### Requirement: A send back reaches a talk that goes on as a message

A talk goes on from its start to its caller's finish, whatever its agent does. A round on its place's origin that then ends with a send back in it SHALL be recorded once, as one message at the address of the talk's agent, also once flume host starts again. Its words SHALL be those of a send back, but that the talk goes on (`a-stages-end-takes-the-policy-auto-or-manual`).

#### Scenario: A send back of an open talk

- **WHEN** ada sends back `a@1`, which the talk `conclude` proposed, with two notes while conclude's agent works, and flume host then starts again
- **THEN** one message at conclude's address gives both notes word for word, each with `a@1`, no later settle records another, and conclude goes on under its first start

#### Scenario: A talk that is asleep

- **WHEN** conclude hibernates, and ada sends back `a@1`
- **THEN** the place is among those the watch settles, and `conclude:1.1` starts carrying conclude's session, its prompt giving the message

#### Scenario: A woken talk sleeps again and is finished

- **WHEN** `conclude:1.1`, woken by a send back, proposes `a@2`, goes quiet and hibernates, and its caller then finishes it
- **THEN** conclude waits on the round on `a@2`, begun at its last resume, with nothing held of its agent's last turn, and its events alone give the same after a restart

#### Scenario: A send back while a question is open

- **WHEN** conclude stopped short with a question that nobody answered, and ada sends back `a@1`
- **THEN** the message waits at conclude's address, and the question stands with its agent kept open

### Requirement: The rounds of a talk that goes on are read one after another

While a talk goes on, each settle of its place SHALL read the rounds on the place's origin, a round among them that ended while a newer one waits. A round from before the talk, and one that the stage took after a finish, SHALL record no message, the latter also once the stage starts afresh. A read that could not run SHALL record none, and the next settle SHALL read again.

#### Scenario: Rounds one after another

- **WHEN** ada sends back `a@1`, conclude proposes `a@2` before a settle reads the round, and ada sends back `a@2` too
- **THEN** conclude is told of each round by one message of its own, the first while `a@2` waits

#### Scenario: A send back from before the talk

- **WHEN** the round on the origin ended sent back before the place of conclude was launched
- **THEN** no message is recorded

#### Scenario: A fresh start after a round that the talk took

- **WHEN** conclude is finished while `a@1` waits, a send back of `a@1` resumes it, and it is then lost and retried
- **THEN** conclude's second start holds no round and is told nothing of that send back, and a later send back of `a@2` reaches it as one message

#### Scenario: A read of a talk's round that could not run

- **WHEN** ada sends back `a@1`, and the fake claim store cannot read at one settle and reads at the next
- **THEN** the first records no message, and the second records one

### Requirement: The begin of a wait on the round names an entry of Boom's log

The `WaitStarted` of a stage's wait on its round SHALL give as `review_start_boom_entry` the newest of the entries that the stage's entry, its agent's last answer and the last round it took hold, and none where none of them was read. It SHALL hold no time. Its reason SHALL say so where the stage's agent was cut off. flume SHALL read a begin that an earlier version wrote with a time in that place, and rewrite none.

#### Scenario: Two rounds of one stage

- **WHEN** draft starts while Boom's log ends at entry 10 and waits on its round, and the person sends it back in entry 14, and it waits on its round again
- **THEN** the first wait's begin gives entry 10, and the second's entry 14

### Requirement: A round that nothing tells of is read each minute

Where the claim store names no file, its files cannot be watched, or the last read of the round did not run, the place SHALL settle each minute. `flume host` SHALL compare the sizes and write times of the files that it watches once a minute, for an event that was lost (`residents-learn-of-change-from-events-and-poll-once-a-minute-as-a-backstop`).

#### Scenario: A store that nobody hears

- **WHEN** the unit test `a_round_that_nothing_tells_of_is_read_each_minute` has draft wait on a store that names no file, and then on one that is heard and cannot be read
- **THEN** each minute settles the place, until a read runs and finds the round going on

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

### Requirement: Send back resumes the stage's own session with the notes

A round that ends sent back SHALL resume the stage's own session as a message resumes a hibernating stage. Once its agent is quiet again, the stage SHALL wait on its next round.

#### Scenario: Two notes sent back

- **WHEN** draft waits, and ada sends back `a@1` with a note on paragraph 2 and a note on the words "a drive" of paragraph 3
- **THEN** a fresh agent `flume:<repository>:<place>:draft:1.1` starts carrying draft's session, its prompt flume's words naming the send back by ada, then each note with `a@1`, its paragraph and its words, the second with "a drive", then the way to stop short; and draft's starts stay 1

#### Scenario: The next round

- **WHEN** the resumed agent proposes `a@2` under the same origin and goes quiet, and the fake claim store answers the origin with `a@2` waiting
- **THEN** draft waits on its round again with its session kept, and a later accept of `a@2` ends draft delivered

### Requirement: A send back's words give the person's own words, then the notes

The words that a stage sent back resumes with SHALL be flume's, naming the send back and who made it. The person's own words, where the send back carries any, SHALL follow under "The person's words, quoted:", then each note with its claim, version, paragraph, words and selected words, quoted as sent-notes says. They SHALL end by asking for new versions under the same origin that do what the person asks and answer each note there is.

#### Scenario: Words and no note sent back

- **WHEN** draft waits, and ada sends back `a@1` with the words "say it in one page" and no note
- **THEN** the words draft's session resumes with name the send back by ada, give "say it in one page" quoted on a line of its own under "The person's words, quoted:", list no notes, and ask for new versions under the same origin that do what the person asks

#### Scenario: Words and a note sent back

- **WHEN** draft waits, and ada sends back `a@1` with the words "say it in one page" and a note on paragraph 2
- **THEN** the words draft's session resumes with give the person's words before the note, and ask for new versions that do what the person asks and answer each note there is

### Requirement: Drop drops the place

In a place of no open elaboration, a round that ends dropped, by a drop, a reject that says neither or a withdrawal by its author, SHALL drop the place as its caller's drop does, with no agent to end. Its end SHALL be `over/dropped`, and flume's words SHALL name each act that ended the round and who made it.

#### Scenario: The person drops the proposal

- **WHEN** draft waits, and ada drops `a@1`
- **THEN** the place's work is over with the end `over/dropped`, no agent is closed through the fake terminal, and the end's words name the drop by ada

#### Scenario: The author withdraws the proposal

- **WHEN** draft waits, and the fake claim store answers its origin's round ended dropped by a withdrawal with the reason "folded into b"
- **THEN** the place's work is over with the end `over/dropped`, and the end's words name the withdrawal and "folded into b"

### Requirement: A drop takes back what nobody answered

Once a place that its caller or a member dropped is over, flume SHALL withdraw each version that an agent proposed under the place's own id and that waits (`the-author-of-a-proposal-withdraws-it`). The reason SHALL be "The <kind> <name> was dropped.". A version that was answered, or that a person proposed, SHALL stay. The drop's answer SHALL begin with how many are taken back, as in "Its 2 rules that wait are taken back.".

#### Scenario: A drop with versions that wait

- **WHEN** a caller drops the place while `a@1` and `b@1` wait on its origin, with draft's agent at work, and in another run with draft waiting on its round
- **THEN** each version is withdrawn once on the place's drive with the reason "The paper cache was dropped.", the drop's answer names both, and the place is removed

#### Scenario: A version that a person proposed

- **WHEN** a caller drops the place while `a@1`, an agent's, and `b@1`, a person's, wait on its origin
- **THEN** `a@1` is withdrawn, `b@1` waits still, and the place is removed

#### Scenario: The person's own drop

- **WHEN** ada drops `a@1` while draft waits on its round
- **THEN** the place is dropped and removed, and the fake claim store is asked no withdrawal

### Requirement: A drop of an open elaboration's place takes back its drafts

Where the elaboration stays open, such a drop SHALL withdraw the place's drafts alone: versions that its agent proposed and that the place never waited with for the person's round, as flume holds that round (`a-waiting-proposal-is-a-card-on-the-rail`). What waited SHALL wait on. One that flume cannot tell, as one from before the stage's entry, SHALL stay. Where another place runs the elaboration or is to run it, nothing SHALL be withdrawn. The answer SHALL say "Its 2 drafts are taken back.".

#### Scenario: Drafts beside a version that waits

- **WHEN** draft of `elb-1` waited with `a@1`, a message woke it, it proposed `b@1` and `c@1`, ada noted `c@1`, `z@1` is from before its stage, and its caller drops the place
- **THEN** `b@1` alone is withdrawn, and the place is removed

#### Scenario: A drop while the place waits

- **WHEN** a caller drops the place of `elb-1` while draft waits on its round with `a@1`
- **THEN** nothing is withdrawn, and the place is removed

#### Scenario: A talk with no deliverable

- **WHEN** conclude of `elb-1` went quiet with `a@1`, works again and proposes `b@1`, flume host starts again, and its caller drops the place
- **THEN** `b@1` alone is withdrawn

### Requirement: A place whose work is over runs no elaboration

A place whose work is over SHALL NOT count as one that runs the elaboration, also where it was removed and its document stands for ends that nobody read. Only one that is being made or is live SHALL hold back what a drop takes back.

#### Scenario: An earlier place with an unread end

- **WHEN** the first place of `elb-1` was dropped and nobody read its end, and a caller drops the second one, whose draft proposed `b@1`
- **THEN** `b@1` is withdrawn

### Requirement: A drop leaves what a person noted

Where a person wrote a note on a version that waits, sent or not, a drop SHALL leave the version, since their words hang on it, and flume's log SHALL say so once. The place SHALL be removed all the same. While the claim store cannot say whether a version has a note, its withdrawal SHALL be owed.

#### Scenario: Notes sent and not sent

- **WHEN** a caller drops the place while `a@1` with a note that ada did not send, `b@1` with one that was sent, and `c@1` with none wait under its id
- **THEN** `c@1` alone is withdrawn, and the place is removed

### Requirement: Any other end, and a newer try, keep the drafts

A place that ends in any way but a drop by its caller or a member, or the close of its elaboration, SHALL withdraw nothing. A dropped place whose launch goes on at a newer lease, or in a later try of its work, or whose kind was launched again for the notes on its versions, SHALL withdraw nothing, so the next agent goes on from its drafts.

#### Scenario: A place that is done

- **WHEN** `a@1` waits, and the caller says that the place is done
- **THEN** the place is removed, and the fake claim store is asked no withdrawal

#### Scenario: A dropped place kept beside the place for its notes

- **WHEN** a dropped place is kept since its folder can't be read, a note on its version launches its kind again, and the new place's agent proposes `c@1` under the same id
- **THEN** no settle and no tidy of the dropped place withdraws `c@1`, also once the new place is over

#### Scenario: A newer try goes on from the drafts

- **WHEN** the engine scenario `a_newer_try_keeps_the_drafts` offers the place's launch again at lease 2, and in another run a later try of its work, while `a@1` waits
- **THEN** the old place is dropped and the new one stands, and `a@1` waits still

### Requirement: A withdrawal that the claim store did not take is owed

The drop SHALL not wait for the claim store. Where the store cannot be read or does not withdraw a version, the place SHALL be kept, status saying that the withdrawal is still owed and why, and each settle SHALL ask it again, after a restart too, until no version that flume withdraws waits.

#### Scenario: A drop while the claim store cannot be read

- **WHEN** a caller drops the place while `a@1` waits and the fake claim store cannot read with "the store cannot be opened", flume host starts again, a settle runs, and the store then reads
- **THEN** the drop is taken, status says that the withdrawal is still owed with those words, and the next settle withdraws `a@1` once and removes the place

### Requirement: A stage takes only a round of its own, once

The stage SHALL take only a round whose newest act came after the stage's entry, and SHALL take each round's end once, in one write that records its newest act; an accept that resumed an agent that was cut off SHALL also end its stage, once. Where a stage that waits finds that the store holds no version of the origin, or only a round taken already or ended before the stage's entry, it SHALL end short in flume's words naming the origin, as a stuck stage does.

#### Scenario: Nothing proposed

- **WHEN** draft's agent commits its deliverable and goes quiet having proposed nothing, the fake claim store answering its origin waiting on no version
- **THEN** draft ends short in flume's words naming the origin, and its recipients get the end short's one notice

#### Scenario: A resumed agent that proposes nothing

- **WHEN** draft was sent back, and its resumed agent goes quiet having proposed nothing, the fake claim store answering the same send back again
- **THEN** draft is not resumed a second time, and it ends short at once in flume's words that the agent stopped without an answer

#### Scenario: A round of an earlier place of the same name

- **WHEN** a place of an elaboration is launched after an earlier place of it was tidied, whose round on the same origin ended accepted before the new place's stage began, and the new stage goes quiet having proposed nothing
- **THEN** the new stage takes no round, is not read delivered, and stands idle

#### Scenario: Two settles read one accept

- **WHEN** two settles at once read the round on draft's origin ended accepted
- **THEN** draft ends once, and the kind's next stage starts once

### Requirement: A fresh start holds no round

A fresh start of the stage SHALL hold no round that a start before it waited on, and that wait SHALL end as the fresh start is made; a resume SHALL keep its start's round.

#### Scenario: A retry after a round

- **WHEN** draft waited on its round and ended short with no round of its own, and its caller retries it
- **THEN** draft starts with a fresh agent and no round, and the wait of the start before it is over; and once draft proposes `a@1` it waits on a round of its own, whose accept ends it delivered

### Requirement: A round counts from the stage's entry

An act SHALL count as after the stage's entry where its entry in Boom's log comes after the one that the stage's entry holds, or, where that holds none, where its time is at or after the entry's. An act that came before the stage's newest start or its last answer SHALL count. A fresh start SHALL take no send back that came before it, since an earlier start can have taken it.

#### Scenario: An accept before the start that went quiet

- **WHEN** draft waits on its round, a message resumes it, ada accepted `a@1` a moment before that, and the resumed agent goes quiet
- **THEN** draft ends delivered, and not short

#### Scenario: An accept by a clock that is behind

- **WHEN** ada accepts `a@1` in an entry after the one that draft's entry holds, by a clock that gives a time a minute before draft's start
- **THEN** draft ends delivered, and not short

#### Scenario: An accept before an answer

- **WHEN** draft proposes `a@1` and stops short, ada accepts `a@1`, and draft then takes its answer and goes quiet with nothing new
- **THEN** once past its quiet limit, draft ends delivered

### Requirement: A caller's acts on a stage that waits on its round

A caller's message or resume to a place whose stage waits on its round SHALL resume the stage's own session as any hibernating stage's, and the stage SHALL wait on its round again once its agent is quiet with nothing unread and no message unconfirmed at its address. A caller's drop SHALL drop the place with no agent to end.

#### Scenario: A message while the round goes on

- **WHEN** draft waits on its round, and its caller messages the place "add the term too"
- **THEN** draft resumes its own session with that message and its confirm, then the way to stop short, and once its agent has confirmed it and is quiet draft waits on its round again

#### Scenario: A caller's drop while the round goes on

- **WHEN** draft waits on its round, and its caller drops the place
- **THEN** the place's work is over with the end `over/dropped`, and no agent is closed through the fake terminal

### Requirement: Status names the round a stage waits on

Status SHALL give a stage that waits on its round with its place's origin, each version that waits as the last read gave it, and since when the stage waits. The place's line SHALL say that it waits on the person's round. Status SHALL give the words of the last read that could not run, until a read runs.

#### Scenario: Status of a waiting round

- **WHEN** draft waits on its round, the last read giving `a@1` waiting
- **THEN** status gives draft waiting on the person's round on the origin that the place keeps, with `a@1` waiting and since when, and the place's line says it waits on the person's round

### Requirement: Each ask of a stage that proposes holds Boom's last log entry

At the entry of a stage that proposes, and at each answer it takes, flume SHALL read Boom's last log entry on the place's drive through the claim store its binding names: the `last` of a read of the sends after the position the drive's notes keep, else after entry 0. The ask SHALL hold it, or the words of a read that could not run. A stage that proposes nothing SHALL reach no claim store at an ask (25).

#### Scenario: The entry at a stage's entry

- **WHEN** the conformance scenario "each ask of a stage that proposes holds Boom's last log entry" starts a stage `draft` that proposes `decision` while the fake claim store's sends on the place's drive end at entry 40
- **THEN** draft's count holds entry 40, and the fake claim store recorded one read of the sends after entry 0

#### Scenario: The entry at an answer

- **WHEN** the same scenario has draft stop short needing an answer, the fake claim store's sends then ending at entry 44, and draft take the answer in its session
- **THEN** draft's start's last ask holds entry 44

#### Scenario: A read that could not run

- **WHEN** the fake claim store cannot read the sends with the words "the store cannot be opened" as draft starts
- **THEN** draft starts, and its count holds those words in place of an entry

#### Scenario: A stage that proposes nothing

- **WHEN** the kind's stage `gather`, which proposes nothing, starts and takes an answer
- **THEN** its count and its last ask hold no entry, and the fake claim store recorded no read of the sends for them

### Requirement: No stage proposes without the words that name its claims

A stage that proposes SHALL NOT start afresh while its store of claims cannot say what names them. Its start SHALL be refused with the store's words, until a retry (`a-prompt-is-filled-whole-and-never-sent-with-a-blank`). A start that goes on with the stage's own session SHALL wait on no store of claims, since its agent was told them.

#### Scenario: A store that cannot be asked

- **WHEN** the engine scenario `a_store_that_cannot_be_asked_starts_no_proposal` launches the place while the fake claim store cannot be read, and settles it
- **THEN** no agent opens, and draft is refused with the store's words

#### Scenario: A message while the store is away

- **WHEN** draft sleeps on the round of `a@1`, the claim store cannot be read, a message arrives, and flume host starts again
- **THEN** the message resumes draft's own session, and nothing is refused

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

### Requirement: A round of an open elaboration is read whatever its agent does

In an open elaboration, each settle SHALL read the rounds of a stage that delivers claims also while its agent works or asks, and a round that ended before a newer version waited. One that ended with a send back SHALL reach the agent once, as one message, and resume it no second time. The words of an accept or a drop SHALL be kept for its next words.

#### Scenario: A send back behind a newer version

- **WHEN** ada sends back `a@1` with two notes, and draft, at work, proposes `b@1` before a settle reads that
- **THEN** one message gives both notes, also once flume host starts again, and draft then waits on `b@1` with no resume by that send back

#### Scenario: An accept behind a newer version

- **WHEN** ada accepts `a@1`, and draft proposes `b@1` before a settle reads that
- **THEN** status gives the accept as not told, and the next message begins with it

#### Scenario: A send back while the stage asks

- **WHEN** draft stopped short with a question, and ada sends back `a@1` with two notes
- **THEN** one message gives both notes, and the question stands with its agent kept open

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

### Requirement: A stage of claims is the talk of its open elaboration

A stage that delivers claims in a place of an open elaboration SHALL be that elaboration's talk (`a-conversation-ends-only-on-its-callers-finish`). It SHALL have no quiet limit, no working limit and no stop check, also before it proposed anything. Once its agent is quiet with nothing that waits, it SHALL read as open and idle since then, and SHALL hibernate past its hibernate time, whatever its kind says. The elaboration's close SHALL end it so, and no finish.

#### Scenario: A quiet talk that delivers claims

- **WHEN** the talk of `research--cache`, of `elb-1`, delivers claims, proposed none, asks nothing and has been quiet for 31 minutes, and later past its hibernate time
- **THEN** it runs still, reads as idle since it went quiet, is not sent back by the stop check and gives no notice, and later it sleeps, reads as idle, and wakes in its session at a message

### Requirement: A talk of an open elaboration sleeps whatever its kind says

flume SHALL hibernate the talk of an open elaboration, also one that delivers claims, as a stage whose kind hibernates it: idle past its hibernate time, at the end of the time that its agent is kept open for an answer, or at its caller's word. Its session SHALL be kept, and its next words SHALL wake it (`an-elaborations-talk-hibernates-once-idle-past-its-prompt-caches-lifetime`).

#### Scenario: A kind that does not hibernate its talk

- **WHEN** draft, which delivers claims, and in another run conclude, which delivers nothing, each the talk of `elb-1` whose kind does not hibernate it, goes quiet with nothing proposed, and an hour passes
- **THEN** it stands idle with no notice, then sleeps with its agent ended, and wakes in its session at a message

### Requirement: A question of a talk waits as long as its person needs

A question that the agent of an open elaboration's talk put to a person SHALL never end the talk short by a clock. Past its kept-open time its agent SHALL sleep, holding no room, and status SHALL give since when the talk waits and on whose answer. The answer SHALL go on in the same session, also after a restart of the computer (`an-elaborations-talk-hibernates-once-idle-past-its-prompt-caches-lifetime`).

#### Scenario: Three questions for a night

- **WHEN** the scenario `waiting talks: three questions out for a night` has the talk of `elb-1` ask a set of three, and 31 minutes and then 9 hours pass
- **THEN** its question is open at each, its agent sleeps at the second and holds no room, and the answer goes on in the same session after flume host starts again

#### Scenario: The computer starts again

- **WHEN** the scenario `waiting talks: a computer that starts again within the hour` ends the agent that is kept open for its answer, and the answer comes 9 hours later
- **THEN** it goes on in the same session

#### Scenario: An agent that hangs with no question out

- **WHEN** the scenario `waiting talks: an agent that hangs beside it` has gather, which delivers commits in `elb-1`, quiet for 31 minutes with nothing made and nothing asked
- **THEN** gather ends short in flume's words

### Requirement: A message wakes a talk that sleeps on its question

A message unread at the address of an open elaboration's talk that sleeps on its question, but an amendment's, SHALL wake it in its session. Its prompt SHALL say that the question is still open, and then give the message. The question SHALL keep its key and take its answer as before, and the message SHALL answer nothing (`a-message-reaches-its-agent-or-waits-and-never-answers-its-question`).

#### Scenario: A member's message

- **WHEN** the scenario `waiting talks: a member's message to a talk that sleeps on its question` sends one while conclude sleeps, and in another run while its agent is kept open
- **THEN** conclude's session wakes once with it, in the second run once its agent slept, the question stays open, and the answer goes on in that session

### Requirement: Words given while a talk wakes start no new agent

While the talk of an open elaboration goes back to its own session with its question open, from its wait for room until its agent has begun, a retry with words SHALL be refused, forced or not. The refusal SHALL say that the question takes its answer once the agent has begun. It SHALL start and record nothing (`a-resume-goes-on-with-the-hibernating-stages-own-session`).

#### Scenario: A retry on a full computer

- **WHEN** the scenario `waiting talks: an answer while a message wakes the talk` retries conclude with words, and then forced, while it waits for room
- **THEN** each is refused, conclude still waits to go on with its session, and no new agent starts

### Requirement: A question that lost its session is put again

An agent that starts or goes on where its talk's newest question has no answer, and can take none any more, SHALL be told to put it again: once, in the same words or as the same set, after it read what the person said since. It SHALL NOT be told that an answer to the earlier one reaches it. The start's record SHALL NOT keep these words (`a-resume-goes-on-with-the-hibernating-stages-own-session`).

#### Scenario: A message, and the session is gone

- **WHEN** the scenario `waiting talks: a message to a talk whose session is gone` wakes conclude by a message, and in other runs by the caller's resume or by a start that does not begin and then a retry
- **THEN** the new agent's prompt says so once, with the question or its set, and the question that it puts takes its answer

#### Scenario: The session goes on after all

- **WHEN** the scenario `waiting talks: a carried start that does not begin, and a session that then goes on` retries conclude once flume ended it short
- **THEN** its own session is told to put the question again

### Requirement: The talk so far is a quote

In what a new agent gets of its talk so far, each line that a person, an agent or a page wrote SHALL be marked as quoted, between one line that begins the talk and one that ends it. flume's own words SHALL stand in no quote. A message SHALL be left out only where it is flume's own and the prompt gives it whole elsewhere.

#### Scenario: Words that copy flume's

- **WHEN** the scenario `waiting talks: what was said so far is quoted` has a message hold the line that ends the talk, and then an order, and another message is `ok`
- **THEN** each of their lines is marked, and flume's one last line stands after them

### Requirement: A long talk so far keeps its newest

What a prompt gives of a talk so far SHALL hold at most 20,000 characters of its questions and messages, the newest of them, each whole. The newest one SHALL be given whole however long it is. One line SHALL say how many before them are left out, and name the commands that read them.

#### Scenario: Six long messages

- **WHEN** the scenario `waiting talks: a long talk so far is cut` has six messages of 7,500 characters before the question
- **THEN** the newest are whole, the oldest is not there, and one line gives the count and the two commands

### Requirement: A new agent of a talk gets what was said so far

Where a new agent starts in an open elaboration's talk that started before, its prompt SHALL give what was said in it, in order: each question with its answer, each message that was confirmed, and the versions that wait. It SHALL give nothing twice that its other words hold. The start's record SHALL keep its own words alone (`an-elaboration-stays-open-until-it-is-closed`).

#### Scenario: The session is gone as the answer comes

- **WHEN** the scenario `waiting talks: a session that is gone` has a talk with a message, an answered question and a version that waits take the answer to its second question, its transcript gone
- **THEN** a new agent's prompt gives each of them once, in order, and then that answer

### Requirement: A send back is owed an answer

The agent that was given a send back SHALL owe it one answer: a new version, a question, or its own withdrawal of a version sent back. A message answered meanwhile SHALL NOT count. In a place of no open elaboration, a stage of claims whose agent ends its turn with none SHALL end short with one notice, its words beginning "The agent stopped without an answer to your notes.". After an accept or a drop nothing is owed (`a-stage-that-proposes-waits-on-the-persons-round-in-boom`).

#### Scenario: No answer

- **WHEN** ada sends back `a@1` of draft, of a place of no elaboration, flume host starts again, and draft answers a message and ends its turn with nothing proposed or asked
- **THEN** draft ends short with those words and one notice, and its place goes on

#### Scenario: Each of the three answers

- **WHEN** draft, of `elb-1`, proposes `b@1`, in another run withdraws `a@1` itself, and in a third asks a question that is answered, and then ends its turn
- **THEN** draft does not end short, and status names nothing as not answered

### Requirement: A version from before the telling answers no notes

A version SHALL answer a send back only where the agent proposed it after it was told of the notes: in an entry above the last one that the claim store held as flume sent them. Where that entry could not be read, the send back's own entry SHALL count (`a-stage-that-proposes-waits-on-the-persons-round-in-boom`).

#### Scenario: Proposed between the send back and the telling

- **WHEN** ada sends back `a@1` in entry 14, draft of `elb-1` proposes `b@1` in entry 15 and is told after that, and it ends its turn with nothing more
- **THEN** status names `a@1` as not answered, a retry sends the notes again, and `c@1` of entry 16 answers them

### Requirement: A retry gives the notes that got no answer again

A retry of a stage that ended short with no answer to the notes SHALL go on with its own session, its prompt the same notes and then the retry's words. Each other session of claims that a retry starts while an answer is owed SHALL be given the notes too.

#### Scenario: Try again

- **WHEN** draft ended short with no answer to ada's notes, and its caller retries it with no words
- **THEN** draft's own session resumes, and its prompt gives both notes

### Requirement: A retry of a crashed talk goes on in its session

A retry of an open elaboration's talk that was lost, also one that delivers claims, SHALL go on in its session: after its agent's crash, a restart of its computer, a refused start, or its agent's end while it asked, as at a spent account. Its prompt SHALL give the person's acts in the round that the agent has not heard of, the notes with no answer, and the retry's words last, each once. An act SHALL count as told once a start is made (`a-lost-stage-waits-for-its-caller`).

#### Scenario: A talk of claims lost in its turn

- **WHEN** draft, which delivers claims in `elb-1`, is lost in its turn on ada's notes, by a crash and in another run by a restart of its computer, and is retried with words
- **THEN** draft's session goes on, its prompt ada's notes and then the retry's words

#### Scenario: The round moved while it was lost

- **WHEN** draft was lost while `a@1` waited, ada drops `a@1`, and draft is retried with words
- **THEN** its session goes on, its prompt names the drop and then the retry's words

#### Scenario: Its retry was refused

- **WHEN** the terminal refuses the program at that retry, flume host starts again, and draft is retried with no words
- **THEN** the same session goes on, with the notes and the first retry's words

#### Scenario: What a refused retry was to tell

- **WHEN** draft was lost, ada drops `a@1`, the terminal refuses the program at its retry with words, and draft is retried once more with words of its own
- **THEN** status names the drop as not told until a start is made, and that start's prompt gives the drop, the first retry's words and then its own, each once

#### Scenario: An agent brought back in its pane

- **WHEN** the terminal brings draft's agent back bare after a restart, and draft is retried
- **THEN** that agent is left in its pane, draft waits while it stands, and then goes on in its session

#### Scenario: A talk that was cut off again

- **WHEN** draft was cut off again after the accept that resumed it, and is retried
- **THEN** its session goes on

#### Scenario: Its account is spent while it asks

- **WHEN** draft waits on its answer, its account is spent and its agent is let go, and its caller retries it with the answer
- **THEN** its session goes on under the pool's other account, its prompt the question and then the answer

#### Scenario: A stage of claims that is no talk

- **WHEN** draft, of a place of no elaboration, is lost in its turn and retried
- **THEN** a fresh agent starts, with no session

### Requirement: A crashed talk whose session is gone says so

Where the session of an open elaboration's talk cannot be carried at its retry, or its carried start does not begin, no new agent SHALL start. The talk SHALL end short, its words beginning "The session of this talk does not go on", with why and the command that starts a new agent. The retry SHALL answer those words where it reads it. The next retry SHALL try a session that was not carried once more, and else start the talk anew, with the words and the notes that wait.

#### Scenario: No transcript

- **WHEN** draft, and in another run conclude, which delivers nothing, each of `elb-1`, was lost, its transcript cannot be read, and it is retried with words
- **THEN** the retry answers so, the talk ends short with those words, a restart and later settles start no agent, and one more retry starts a new agent with the first retry's words

#### Scenario: Its account is usable again

- **WHEN** draft's account is spent, no other account reaches its session, a retry ends draft short so, and draft is retried once more, after the account's reset and in another run before it
- **THEN** its session goes on under that account after the reset, and a new agent starts before it, each with the words that waited

#### Scenario: A carried start that ends first

- **WHEN** the program finds no such session as draft is retried
- **THEN** draft ends short with those words, and only one more retry starts a new agent

### Requirement: A talk that did not answer a send back stays open

A send back that a talk of an open elaboration did not answer SHALL end nothing, also where the talk delivers claims. Once its agent is quiet, status and the place's line SHALL say that the notes are not answered, and a retry that is not forced SHALL send its agent the same notes once more, as a message, and end no agent.

#### Scenario: Notes that a talk passed over

- **WHEN** conclude, a talk of `elb-1`, reads ada's notes on `a@1` and goes quiet, and its caller then retries it
- **THEN** it stays open and idle, status names `a@1` as not answered, one more message gives the same notes under conclude's first start, and status names it no more once `a@2` waits

#### Scenario: Notes that a talk of claims passed over

- **WHEN** draft, which delivers claims in `elb-1`, reads ada's notes on `a@1` and goes quiet, and its caller then retries it
- **THEN** it stands idle with no end, status names `a@1` as not answered, its session wakes with the same notes, and status names it no more once `b@1` waits

### Requirement: A talk of an elaboration waits on the person once quiet

A talk of an open elaboration whose agent is quiet while a version of it waits SHALL read as waiting on the person's round, and SHALL go on at any message. Its agent SHALL hibernate when it would have without the round.

#### Scenario: A quiet talk with a proposal

- **WHEN** the scenario `proposing stages: a talk of an elaboration waits` has conclude propose `a@1` and go quiet, and a message then comes
- **THEN** status says that the place waits on the person's round with `a@1`, and conclude takes the message under its first start
