## Purpose

Each place as a state machine whose state is built from its events in flume's store: requests committed before they act, guarded transitions, side effects that begin with an event and commit their outcome, and flume host's reaction to each change of a place.

## ADDED Requirements

### Requirement: A place's state is built from its events

A place's state SHALL be what its events in flume's store give, in the order they were committed. flume SHALL read a place only from the tables that the store builds from its events, through flume host, and SHALL keep no document of a place's state (`each-place-is-a-state-machine-built-from-its-events`).

#### Scenario: Read again from its events

- **WHEN** a place is launched and its code stage starts over the fakes, and a core built afresh over the same fake drive store reads the place
- **THEN** it reads the same state, and the fake store holds no document of the place

### Requirement: A request is committed before anything acts on it

Each request of a caller or an agent, such as a launch, an answer, a retry, a stop, a drop, a done, a message or a hold, SHALL be committed as one event before any side effect acts on it. Where the commit fails, the request SHALL be refused, naming the store's words, and nothing SHALL act on it (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: The launch's request first

- **WHEN** a place is launched over the fakes
- **THEN** the first event of the place is its launch's request, committed before the fake place makes the worktree

#### Scenario: A refused commit

- **WHEN** the fake drive store refuses its next commit and a caller retries a lost stage
- **THEN** the retry is refused naming the refusal, the fake terminal opens nothing, and the place reads as before

### Requirement: A request that no transition takes is refused

A request that no transition of the place's state takes SHALL be refused, naming the place's state, and SHALL commit nothing. A request whose transition is already taken SHALL be answered as the first was, and SHALL commit nothing (`every-act-of-flume-is-safe-to-repeat`).

#### Scenario: done of a place that lands

- **WHEN** `done` is asked of a fix place over the fakes
- **THEN** it is refused naming the place, and the fake drive store takes no event

#### Scenario: A drop repeated

- **WHEN** a place whose worktree holds work is dropped, its tidy keeping it, and the drop is asked again
- **THEN** the second answers as the first did, its status and its tidy among it, and the fake drive store takes no event for it

#### Scenario: A tidy of a live place

- **WHEN** a tidy of one live place is asked of the core
- **THEN** its answer names the place not over, and the fake drive store takes no event

#### Scenario: A retry of a working stage

- **WHEN** a retry of a stage whose agent has begun is asked of the core
- **THEN** it is refused naming the agent and its stop, and the fake drive store takes no event, not even what the retry's guard read of the agent

### Requirement: Each request carries an id and is committed once

Each request SHALL carry an id that its command makes. A request whose id the place's events already hold, the place standing, tidied or removed, SHALL be answered as the first was, from the outcomes its events hold, and SHALL commit nothing.

#### Scenario: One retry asked twice

- **WHEN** one retry is asked of the core twice under one id over the fakes
- **THEN** one request event is committed, the fake terminal opens one agent, and the two answers are equal

#### Scenario: One launch asked twice

- **WHEN** one launch is asked of the core twice under one id over the fakes, and a launch whose make the fake place refuses is asked twice under another
- **THEN** the first launch commits one request, the fake place makes one place and the two answers are equal; the second launch's two refusals are equal, and its place's events are the same after the second

#### Scenario: Requests asked again once their place is removed

- **WHEN** a drop removes a place over the fakes, and the drop and the place's launch are each asked again under their ids
- **THEN** each commits nothing and makes nothing, the drop's two answers are equal, and the launch is answered launched

#### Scenario: One stop-short asked twice

- **WHEN** an agent's stop-short is asked of the core twice under one id over the fakes
- **THEN** one stop-short is committed, the place's events are the same after the second, and the two answers are equal

### Requirement: Each side effect begins with an event and commits its outcome

Each side effect of a place, such as making its worktree, running its readiness, starting or ending an agent, handing words to an agent, submitting to the merge queue, launching a fix or tidying, SHALL begin with an event that names it and the place's lease. It SHALL commit its outcome as an event once it ends, and a failure as an outcome with its words.

#### Scenario: A make that fails

- **WHEN** the fake place refuses make because the location already exists
- **THEN** the launch is refused naming the location, and the place's events are its request, the make begun, the make's failure, the place gone and its trace's end, in that order

#### Scenario: An agent started

- **WHEN** a stage starts over the fakes
- **THEN** the place's events hold the start begun with its identity, then the agent started, and the fake terminal opened one agent

### Requirement: Each side effect runs once across restarts

A side effect whose beginning is committed and whose outcome is not SHALL run again at flume host's next reaction to the place, after a restart too, and SHALL commit one outcome only. Each side effect SHALL be safe to repeat: run again, it SHALL take what its first run did (`each-leased-event-names-its-lease-and-each-act-runs-once`).

#### Scenario: A restart while an agent starts

- **WHEN** the fake terminal opened a start's agent and the core was rebuilt over the same fake drive store before the outcome was committed, and the core then reacts to the place
- **THEN** it commits the agent started under the start's identity, and the fake terminal opens no second agent

#### Scenario: Each kind of side effect open at a restart

- **WHEN** the core is rebuilt over the same fake drive store with a place's make, readiness, agent's close, hand, confirm, clues' show, branch's open, undo's close of its branch or tidy begun and its outcome not committed, and the core then reacts to the place
- **THEN** the effect runs again, taking what its first run did, its outcome naming its key is committed once, and no effect of the place is left open

### Requirement: The machine reacts to each change of a place

flume host SHALL react to each change of a place's tables, its own commits and those that reach the store from elsewhere, by running the place's machine. The reaction SHALL begin each side effect that the place's state calls for, and SHALL commit what it reads of the world. Each place SHALL react in one task of its own, one change at a time.

#### Scenario: An outcome leads on

- **WHEN** a fix's code stage delivers over the fakes and the core reacts to the place
- **THEN** the reaction begins the place's submission, with no other ask

#### Scenario: A change from elsewhere

- **WHEN** a test commits an event of a place to the store of a running flume host from outside its acts
- **THEN** flume host reacts to that place once, and to no other

### Requirement: A readiness and a hand run beside the place's task

flume host SHALL run a readiness that a launch or a retry begins, and a hand of words to an agent, beside the place's task, and the place's task SHALL decide the place's other requests and outcomes meanwhile. The readiness's conclusion SHALL start the stage, or a statechart place's first tick, unless a stop, a hold or another start reached the stage meanwhile (`flume-host-decides-each-places-events-in-turn`).

#### Scenario: A hold while a launch's readiness runs

- **WHEN** a hold of a launched place's first stage is asked of flume host while the launch's readiness runs beside the place's task
- **THEN** the hold is taken at once, the first stage holds once the readiness is concluded, no agent opens, and the launch is answered then

### Requirement: Every side effect runs beside its place's task

Every side effect of a place SHALL run beside the place's task, commit nothing there, and give one outcome event, which flume host SHALL conclude in the task. The step after an outcome SHALL be read from the place's state, never from a continuation its beginning carried. flume host SHALL answer an act once each side effect it began, and each one its conclusions began, has ended (`a-side-effect-that-commits-as-it-runs-runs-again-in-its-places-task`).

#### Scenario: A submit open after a restart

- **WHEN** flume host restarts after the merge queue took a place's submission and before its outcome was committed
- **THEN** the submit runs again beside the place's task, committing nothing there, and the submission taken is committed once

### Requirement: A close names the request it serves

A close's beginning SHALL name its stage, its start and why it began, as a reason alone: a retry's names none of the retry's words. `AgentClosed` SHALL name the effect alone, and the close's conclusion SHALL read the request it serves from the place's state, a retry's stage, words, giver and key from its `RetryAsked`, and take the step for it. A close of an agent whose open runs SHALL run once the open has ended (`a-side-effect-that-commits-as-it-runs-runs-again-in-its-places-task`).

#### Scenario: A stop's close beside the task

- **WHEN** a stop of a place whose agent is live is asked of the core as flume host builds it
- **THEN** the stop begins a close naming the stage, the start and the stop it serves, and awaits it; once its `AgentClosed` is concluded, the agent is gone, the stage stopped, and the stop answered

#### Scenario: A stop while an agent opens

- **WHEN** a stop is asked, unforced, while the start's open runs beside the place's task
- **THEN** the stop's close runs once the open has ended, and the agent the open opened is closed

### Requirement: A start's beginning names its choices

A start's beginning SHALL name its choices: its account by its name, its program, its mode, its terminal, its session's name, its stage and its start. Its run SHALL resolve the command and the environment again from them, and no event SHALL hold an environment value, a command line or a secret (`a-side-effect-that-commits-as-it-runs-runs-again-in-its-places-task`).

#### Scenario: A start's choices

- **WHEN** a stage starts under an account whose environment names a value
- **THEN** the start's beginning names the account by its name, no event of the place holds the value, and the command the fake terminal opens holds it, resolved again

### Requirement: A tidy ends with its report

A tidy SHALL end with `TidyEnded`, whose facts are its report: whether the place was removed, why it was kept, each branch kept and each terminal tidied. A drop or a tidy SHALL be answered from it, and one asked while a tidy runs SHALL await that tidy and begin none (`a-side-effect-that-commits-as-it-runs-runs-again-in-its-places-task`).

#### Scenario: A drop's tidy

- **WHEN** a drop is asked of the core as flume host builds it, and a tidy of the place while the drop's tidy runs
- **THEN** one tidy is begun, both await it, and each is answered from its `TidyEnded`, the place removed

### Requirement: Two acts on one place are decided in turn

flume host SHALL decide each request and each outcome of a place against every event of the place committed before it, one at a time. Two acts on one place SHALL leave it as one of them would: the one decided second, against the state the first left. They SHALL never give a stage two agents (`flume-host-decides-each-places-events-in-turn`).

#### Scenario: A stop and a retry at once

- **WHEN** a stop and a retry of one place are asked of flume host at once
- **THEN** the place ends as one of the two would leave it, the one decided second, with at most one agent

### Requirement: A place's materials stay on its host by their digest

Content of a place that the store does not hold, such as a path on the host, a kind's text, a prompt or an agent's settings, SHALL be a material: a file in the place's own folder named by its SHA-256, written whole before the event that names it is committed, and never changed. An event SHALL name a material by its digest alone.

#### Scenario: A launch's materials

- **WHEN** a place is launched over the fakes
- **THEN** its launch's request names a material by its digest, the place's folder holds that file, and no event of the place holds the location or the kind's prompts

### Requirement: A place's events are in the order flume made them

flume host SHALL commit a place's events in the order that it decides them and that their side effects end, and the store SHALL give a place's events in that order (`the-cloud-learns-flumes-status-from-flumes-store`).

#### Scenario: Through a fix's life

- **WHEN** the walkthrough `a_fixs_events_are_in_the_order_flume_made_them` asks `flume store --json` once a fix's submission landed
- **THEN** the fix's events begin with its launch's request, then the make begun and the place made; each start begun comes before its agent started, the submission begun before the submission taken, and the landing after each of them

### Requirement: A tidied place leaves the tables once no end of it is pending

flume host SHALL commit a tidied place's removal once no end of it is pending for any recipient. The store's tables SHALL then give the place no more, and the store's log SHALL keep each of its events (`flume-keeps-only-the-live-state-of-its-places`).

#### Scenario: Tidied with an end pending

- **WHEN** a place whose end waits on a recipient is tidied over the fakes, and the end is then delivered
- **THEN** the store gives the place, tidied, until the end is delivered, then commits its removal and gives it no more, and its events stay in the fake drive store's log
