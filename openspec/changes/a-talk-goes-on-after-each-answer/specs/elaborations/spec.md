# Spec Delta

## Purpose

An elaboration is one talk on one subject, which goes on after each answer until it is closed. This says how a place keeps the elaboration that it runs and the one id of its claims, how flume reads an elaboration's life, and what a close does (`an-elaboration-stays-open-until-it-is-closed`).

## ADDED Requirements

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

### Requirement: An elaboration's life is read with the round

Each settle of a place that names an elaboration SHALL read, through the elaborations' seam of the host, what the store holds of the drive's elaborations after the last event that it read, and from the first event once flume host starts again. A close that was done already SHALL do nothing more. A read that could not run SHALL change nothing, and status SHALL give its words until a read runs.

#### Scenario: Read on from the position

- **WHEN** the scenario `elaborations: a life is read on from its position` settles a place of `elb-1` two times, the fake holding events up to 40 at the first and up to 42 at the second
- **THEN** the second read asks after 40, and a third after 42

#### Scenario: A close read again

- **WHEN** the same scenario closes `elb-1`, settles, starts flume host again and settles once more
- **THEN** the read begins at the first event, and the place's events hold one finish

#### Scenario: A read that could not run

- **WHEN** the same scenario has the fake refuse one read with "nobody answers", and then answer with a close
- **THEN** the first settle changes nothing and status gives those words, and the next does the close

### Requirement: A host that binds no elaborations says so

On a host that binds no profile for elaborations, a place of an elaboration SHALL run, and status SHALL say that the host hears no close and that `flume finish` ends the talk.

#### Scenario: No profile

- **WHEN** the scenario `elaborations: a host that hears no close` runs a place of `elb-1` on a host with no such profile, and its caller then finishes the talk
- **THEN** status says so while the talk goes on, and the finish ends the talk as any finish does

### Requirement: A close wakes the places of its drive

flume host SHALL follow the elaborations of each drive on which a live place names one, and SHALL settle those places as news comes. It SHALL settle each of them once a minute too, for news that was lost (`news-from-outside-wakes-a-tool-and-decides-nothing`).

#### Scenario: News of a close

- **WHEN** the unit test `news_of_an_elaboration_settles_its_drives_places` has the follow of one drive call back, with a place of an elaboration on it and one on another drive
- **THEN** the first place is settled at once, and the second is not

#### Scenario: News that was lost

- **WHEN** the same test lets a minute pass with no news
- **THEN** each place of an elaboration is settled once

### Requirement: A close counts for the place that it closed

A close SHALL count for a place where it names the place's launch as the one that ran last. A close that names no launch SHALL count for a place of the elaboration that was launched before it. Any other close SHALL change nothing of the place. A yes that opens the elaboration again SHALL undo no close of a place.

#### Scenario: A close from before

- **WHEN** the scenario `elaborations: which close counts` launches a place of `elb-1`, whose last close names an earlier launch
- **THEN** the place goes on

#### Scenario: Opened again before the settle

- **WHEN** the same scenario closes `elb-1` with the place's launch, and a new yes opens it before the place settles
- **THEN** the place is closed

### Requirement: A close ends the talk

A close SHALL end the running stage as its caller's forced finish does: its agent is ended whatever it does, and the stage ends finished, one that delivers claims too. The finish SHALL be recorded once, by whoever closed the elaboration. A stage that hibernates or was lost SHALL end with no agent to end (`a-conversation-ends-only-on-its-callers-finish`).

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

After a close each later stage SHALL run in its order, but one that talks or delivers claims, which SHALL read finished with no start. The place SHALL then end as its kind says, with its last stage.

#### Scenario: A stage that writes a page

- **WHEN** the scenario `elaborations: the stages after a close` closes `elb-1` in the talk `conclude` of a kind whose next stage `publish` commits a page, a simple kind and a statechart kind in turn
- **THEN** publish starts, and the place ends with its end

#### Scenario: Closed before its talk

- **WHEN** the same scenario closes `elb-1` while the first stage `gather` runs, before `conclude`
- **THEN** gather reads finished, conclude reads finished with no start, and publish runs

### Requirement: A close from a canceled intent ends the place at once

Where the end of the intents closed an elaboration, and the intent that ended last was canceled or rejected, no later stage SHALL run and the place SHALL end dropped, naming the intent. Where that intent was done, the later stages SHALL run. The claim store's log up to the entry that the close names SHALL decide. Until it can be read the place SHALL wait, its agent ended, status giving the words.

#### Scenario: Canceled

- **WHEN** the scenario `elaborations: a canceled intent` closes `elb-1` by its intents, its one intent canceled
- **THEN** the agent is ended, what waits is withdrawn, publish never starts, and the place ends dropped, naming the intent

#### Scenario: Done, and opened again since

- **WHEN** the same scenario has the intent done at the entry of the close, and in progress again after it
- **THEN** publish runs

#### Scenario: The log cannot be read

- **WHEN** the claim store cannot read the intent at one settle and can at the next
- **THEN** the place waits with the words in status, and then ends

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
