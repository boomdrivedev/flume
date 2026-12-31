# elaborations Specification

## Purpose
An elaboration is one talk on one subject, which goes on after each answer until it is closed. This says how a place keeps the elaboration that it runs and the one id of its claims, how a close reaches it, and what a close does (`an-elaboration-stays-open-until-it-is-closed`).

## Requirements

### Requirement: A place keeps the elaboration that it runs

A launch MAY name an elaboration by its id, in an offer or by `flume launch --elaboration <id>`. The place SHALL keep it from its launch to its end, and status SHALL give it. A launch that names none SHALL make a place of no elaboration (`rollway-keeps-each-elaborations-life-and-the-place-that-runs-it`).

#### Scenario: A launch by hand

- **WHEN** the scenario `elaborations: a place keeps its elaboration` launches the kind `study` with the elaboration `elb-1`, and flume host starts again
- **THEN** status gives the place with `elb-1`, and its `PlaceLaunched` holds it

#### Scenario: A launch of no elaboration

- **WHEN** the same scenario launches `study` and names no elaboration
- **THEN** status gives the place with none, and its `PlaceLaunched` holds null

### Requirement: Each agent gets the id of its place's claims

Each agent of a place that keeps an origin SHALL start and resume with the variables that the claim store gives for it, `BOOM_CORRELATION` for Boom. They SHALL stand over a value of the same name from any layer, the account or the login environment (`a-version-carries-the-correlation-id-of-the-place-that-proposed-it`).

#### Scenario: The variable of an elaboration's agent

- **WHEN** the scenario `elaborations: an agent gets the id of its claims` starts a talk of a place of `elb-1`, whose account gives the same variable another value, and then resumes it
- **THEN** the agent has `elb-1` at both

#### Scenario: No claim store

- **WHEN** a place's repository binds no claims profile
- **THEN** its agents get no such variable

### Requirement: flume host does each request to close

flume host SHALL do each `ElaborationCloseRequested` of its drives' stores, as its store's wait brings it, for the place of the launch that it names. It SHALL record its own `FinishRequested` with the request as its cause and both facts of the close, whether the later stages run and the entry of Boom's log. The first close of a place SHALL count, and a request read again, or a second one for the launch, SHALL do nothing (`every-act-of-flume-is-safe-to-repeat`).

#### Scenario: A member closes

- **WHEN** the scenario `elaborations: a request to close is done once` writes a request for the launch of a place of `elb-1`, by the member `mbr-ada` at entry 9120, and a second one, and flume host then starts again
- **THEN** the store holds one `FinishRequested` of the place, by `mbr-ada`, whose cause is the first request and whose close holds entry 9120

#### Scenario: A computer that was off

- **WHEN** the request enters the store while flume host does not run, and it then starts
- **THEN** the place is closed

#### Scenario: A place of another host

- **WHEN** the request names a launch whose place another host holds
- **THEN** this host records nothing

### Requirement: A closed launch is not launched

flume host SHALL neither take nor launch a launch that a request to close names. A place whose making had begun SHALL be closed once it stands, and no agent of it SHALL start.

#### Scenario: Closed before its place

- **WHEN** the scenario `elaborations: a closed launch is not launched` closes a launch after its offer, and in another run after its take
- **THEN** no place is launched in either

#### Scenario: Closed while its place is made

- **WHEN** the request comes while the place's worktree is made
- **THEN** no agent starts, and the place ends as after any close

### Requirement: A late request closes no newer place

A request SHALL close the place of the launch that it names alone. A place of a later launch of the same elaboration SHALL go on.

#### Scenario: Opened again

- **WHEN** the scenario `elaborations: a late request` runs a place of `elb-1` under a second launch, and a request for the first launch comes
- **THEN** the place goes on

### Requirement: A finish alone closes no elaboration

`flume finish` of a place of an elaboration SHALL be refused and change nothing, forced too, and SHALL say to close the elaboration on its page or with Rollway's command (`rollway-keeps-each-elaborations-life-and-the-place-that-runs-it`, `a-conversation-ends-only-on-its-callers-finish`).

#### Scenario: A bare finish

- **WHEN** the scenario `elaborations: a finish alone closes nothing` finishes a place of `elb-1`, forced and not
- **THEN** each is refused, naming the page and Rollway's command, and the store holds no `FinishRequested`

### Requirement: A finish with the facts of the close closes

With both facts of the close, `--later-stages <run|skip>` and `--boom-entry <number>`, `flume finish` SHALL close an elaboration's place as a request does, once its agent is quiet or when forced. `--by <name>` SHALL give who closed it. One of the two alone, or either on a place of no elaboration, SHALL be refused.

#### Scenario: One fact alone

- **WHEN** the scenario `elaborations: a finish with the facts of the close` finishes a place of `elb-1` with one of the two facts
- **THEN** it is refused naming the other, and nothing changes

#### Scenario: A drive with no cloud

- **WHEN** the same scenario finishes the place, whose stage draft delivers claims and waits on its round, by ada with later stages skipped and the entry 9120
- **THEN** draft reads finished by ada, what waits is withdrawn, the finish holds both facts, and the place ends with no later stage

#### Scenario: A place of no elaboration

- **WHEN** a caller finishes a place of no elaboration with both facts, and then with none while `a@1` waits
- **THEN** the first is refused and changes nothing, and after the second the place waits on the round of `a@1`

### Requirement: A close ends the talk

A request to close SHALL end the running stage at once: its agent is ended whatever it does, and the stage ends finished, one that delivers claims too. The finish SHALL be recorded once, forced, with who closed the elaboration. A stage that hibernates or was lost SHALL end with no agent to end (`a-conversation-ends-only-on-its-callers-finish`).

#### Scenario: A close while the agent works

- **WHEN** the scenario `elaborations: a close ends the talk` has ada close `elb-1` while the talk `conclude` works
- **THEN** its agent is ended, conclude reads finished by ada, and a second settle records nothing more

#### Scenario: A close of a stage of claims that sleeps

- **WHEN** the stage `draft`, which delivers claims, waits on its round asleep, and `elb-1` is closed
- **THEN** draft reads finished, and no agent is started or closed

#### Scenario: A restart in the middle

- **WHEN** flume host stops after the finish is written and before the agent is ended, and starts again
- **THEN** the agent is ended, and the store holds one finish

### Requirement: A close ends the open question

A question of the place that nobody answered SHALL end with the close, under its id and with no answer recorded. It SHALL take no move after that.

#### Scenario: A question stands at the close

- **WHEN** the scenario `elaborations: a close ends the question` closes `elb-1` while conclude waits on its question, and a member then answers it
- **THEN** conclude reads finished, no answer is recorded, and the member's move is answered not done

### Requirement: A close withdraws what waits

A close SHALL withdraw each version that waits on the place's origin and that an agent proposed, with the reason that its elaboration was closed. One that was answered, or that a person proposed, SHALL stay. What the claim store did not take SHALL be owed as after a drop, and SHALL hold back no later stage.

#### Scenario: Two versions wait

- **WHEN** the scenario `elaborations: a close withdraws what waits` closes `elb-1` while `a@1` waits and `b@1` was accepted
- **THEN** `a@1` is withdrawn once, and `b@1` stays accepted

#### Scenario: The claim store does not answer

- **WHEN** the same scenario has the claim store refuse until the last stage has ended
- **THEN** the later stages run, the place is kept with the words that a withdrawal is owed, and the next settle withdraws `a@1` and removes the place

### Requirement: The stages after a closed talk run

After a close each later stage SHALL run in its order, but one that talks or delivers claims, which SHALL read finished with no start and which status SHALL name as passed over. The place SHALL then end as its kind says, with its last stage.

#### Scenario: A stage that writes a page

- **WHEN** the scenario `elaborations: the stages after a close` closes `elb-1` in the talk `conclude` of a kind whose next stage `publish` commits a page, a simple kind and a statechart kind in turn
- **THEN** publish starts, and the place ends with its end

#### Scenario: Closed before its talk

- **WHEN** the same scenario closes `elb-1` while the first stage `gather` runs, before `conclude`
- **THEN** gather reads finished, conclude reads finished with no start and status names it as passed over, and publish runs

### Requirement: A close that runs no later stage ends the place at once

Where the close says that the later stages do not run, as after an intent that was canceled or rejected, none SHALL start, and the place SHALL end dropped once its agent ended. flume SHALL decide by its own `FinishRequested`, and SHALL ask no other tool why.

#### Scenario: A canceled intent

- **WHEN** the scenario `elaborations: a close that runs no later stage` closes `elb-1` with `runs_later_stages` false and `requested_by` null
- **THEN** the agent is ended, what waits is withdrawn, publish never starts, and the place ends dropped with words that say so

#### Scenario: After a restart

- **WHEN** flume host stops after the finish is written, and starts again
- **THEN** publish does not start, and the place ends dropped

### Requirement: A close keeps work that nobody committed

Where the worktree of a closed place holds a change that nobody committed as the place ends, flume SHALL keep the worktree, and status SHALL name it and the files.

#### Scenario: A file left behind

- **WHEN** the scenario `elaborations: uncommitted work stays` closes `elb-1` while the worktree holds an uncommitted file, by a member and in another run by a canceled intent
- **THEN** each place ends, its worktree stays, and status names the file

### Requirement: Status says how an elaboration stands

Status SHALL say of a place of an elaboration that its agent works, that it waits on the person, that it is open and idle and since when, or that it was closed, when and by whom. It SHALL give each answer that the agent was not told of yet.

#### Scenario: Idle, and closed

- **WHEN** the scenario `elaborations: status of an elaboration` has ada accept `a@1` while conclude sleeps, and then close `elb-1` while a later stage runs
- **THEN** status gives the place idle since the accept with `a@1` accepted and not told, and then closed by ada

### Requirement: A member's message reaches the agent

flume host SHALL do each `MemberMessageSent` that has no answer, for the open place of its launch on this host. Where a key that stands for the member in the computer's copy of the account's ledger signed the message, it SHALL record the new words, each with its signal, and then the member's own, once, as one message at the agent's address, and answer `MemberMessageAnswered` done. The message SHALL answer no question (`a-message-reaches-its-agent-or-waits-and-never-answers-its-question`).

#### Scenario: Go on

- **WHEN** the scenario `elaborations: a member's message` has ada send one signal's words and words of their own to a place of `elb-1` whose talk hibernates, and flume host reads it twice
- **THEN** the talk's session resumes with one message that holds both, and the store holds one answer, done

#### Scenario: A signature that does not hold

- **WHEN** the unit test `a_members_message_is_checked_whole` changes in turn the drive, the launch, the message's id, a signal, the words and the member of a signed message
- **THEN** the message as it was signed holds, and none of the others does

#### Scenario: A place that ended

- **WHEN** the same scenario sends a message to a place that was closed, and one whose signature does not hold
- **THEN** each is answered not done with why, and no agent gets it

#### Scenario: Keys that cannot be read

- **WHEN** the computer's copy of the ledger cannot be read
- **THEN** the message stays with no answer, the log says why once, and a later read does it
