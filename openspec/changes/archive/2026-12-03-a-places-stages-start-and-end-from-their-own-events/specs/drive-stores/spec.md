## MODIFIED Requirements

### Requirement: flume host alone leads the store

flume host SHALL be the one process of flume's that opens the store, through weir-resident's opening of a tool's store, and every other process SHALL reach it only through flume host's socket, by its `read` and `commit` asks (`each-tool-keeps-its-own-store-for-each-drive`, `reads-go-through-the-resident`, `a-tool-opens-its-store-for-a-drive-through-weir-resident`). flume SHALL read a place's launch, its end and its runs from the store, and the rest from its held state.

#### Scenario: No flume host

- **WHEN** `flume store` is asked where nothing answers on flume host's socket
- **THEN** it is refused, naming the socket, and no store's folder is made

### Requirement: Each change is the events of what differs

For each place that the store holds, flume host SHALL commit one event for each of the place's questions and answers that differs from what the store holds. It SHALL commit no launch, no end of a place's work, no run's start and no run's end, and nothing for a place that the store does not hold. Where nothing differs, it SHALL commit nothing.

#### Scenario: One stage's change

- **WHEN** a place's code stage moves from `starting` to `begun` and the core brings the store into line
- **THEN** it commits nothing

#### Scenario: A question asked

- **WHEN** a place's code stage stops short needing an answer, and the core brings the store into line
- **THEN** it commits one `QuestionAsked` for the stop-short, and nothing else

#### Scenario: Nothing differs

- **WHEN** the core brings the store into line twice with no write between
- **THEN** the second commits nothing

#### Scenario: A restart

- **WHEN** a core built afresh over the same held state and the same store brings it into line
- **THEN** it commits nothing

#### Scenario: A place the store does not hold

- **WHEN** the core's unit test `the_lead_makes_nothing_for_a_place_the_store_lacks` gives the lead a held place whose id the store holds no launch of
- **THEN** the lead makes no event for it

### Requirement: Each end of a place is kept

Each end of a stage's run whose outcome is `delivered`, `ended-short`, `finished`, `lost` or `never-begun` SHALL be in the store once, as an end of its run by its number, committed by the write that records it. The ends of a submission, of a stall, and of a drop or a done SHALL stay the held state's alone, since their deliveries name them by their keys.

#### Scenario: A delivered stage and a landing

- **WHEN** a fix's code stage delivers and its submission lands over the fakes
- **THEN** the store holds the code stage's run 1 with one end, `delivered`, and the place ended `landed`, and holds no end of the submission

### Requirement: Status and the store agree for every place

For every place whose document stands, status and the store SHALL give the same place by its id, with the same name, kind identity, repository, branch, base, why its work is over and its landed commit; the same stages by their names, each with its runs by their numbers and each run's ends by their numbers and outcomes; and the same questions with their answers. Status SHALL give no place that the store lacks.

#### Scenario: Through a place's life over the fakes

- **WHEN** a fix is launched, its code stage starts, stops short, is answered, delivers, and its submission lands, over the fakes, the store brought into line after each step
- **THEN** after each step, status's places read for the store equal the fake store's places

#### Scenario: Through a fix's life on a real host

- **WHEN** the walkthrough `a_fixs_store_agrees_with_status_as_it_lands` asks `flume store --json` and `flume status --json` after each step of a fix until it lands
- **THEN** after each step the two give the same places with the same facts

### Requirement: A repeated commit commits nothing

The store SHALL hold each event of a place's launch or end against the places it holds before it commits it. A `PlaceLaunched` of a place it holds with the same facts, its time aside, or a `PlaceEnded` of a place ended with the same outcome and commit, SHALL commit nothing (`every-act-of-flume-is-safe-to-repeat`, `each-leased-event-names-its-lease-and-each-act-runs-once`).

#### Scenario: A drop repeated

- **WHEN** a live place is dropped over the fakes and the drop is repeated
- **THEN** the fake drive store holds one `PlaceEnded` of the place

## ADDED Requirements

### Requirement: A start commits its run before its agent opens

A start of a stage's run SHALL commit `StageStarted`, with a `run_id` it makes, before it writes the start and before flume opens the run's agent. A resume of a hibernated run goes on with that run, and SHALL commit no `StageStarted` (`an-act-is-done-only-after-its-event-is-committed`, `a-resume-goes-on-with-the-hibernating-stages-own-session`).

#### Scenario: A start

- **WHEN** a fix's code stage starts over the fakes
- **THEN** the fake drive store's log holds the commit of `StageStarted` of the code stage's run 1 before the fake store's write of the start and before the fake terminal's open, and the store holds the code stage with that run

#### Scenario: A resume

- **WHEN** a hibernated stage of a place is resumed over the fakes
- **THEN** the store holds one run of the stage

### Requirement: A start the store refuses waits for the next settle

Where the store refuses a start's `StageStarted`, flume SHALL write no start and open nothing, SHALL answer the store's words, and SHALL write the stage waiting to start with its words kept, whichever act started it. The next settle SHALL start the stage (`an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: A start the store refuses

- **WHEN** a retry starts a fix's held code stage over the fakes while the fake drive store refuses every commit, and then a settle runs once the store takes commits again
- **THEN** the retry answers the store's words, the fake terminal opens nothing, and the code stage waits to start; after the settle the fake terminal has opened its agent and the store holds the code stage's run 1

#### Scenario: A start the store refuses, whichever act started it

- **WHEN** over the fakes, while the fake drive store refuses each commit of `StageStarted`, a fix launches, a fix's failed submission starts its fix round, an end wakes a standing role, and a statechart kind launches its one session, and then a settle of each place runs once the store takes commits again
- **THEN** after each refusal the stage waits to start, current, with nothing opened; after the settle its agent has opened and the store holds its run, and the fix round's agent holds the merge queue's words

### Requirement: A run's end is committed before the write that records it

Where a write records an end of a run whose outcome is one of the five, flume SHALL first commit `StageEnded`, naming the run's id as the store holds it, and the end's number, one past the ends of the run that the held state records. Where the store refuses, or holds no run of that stage and number, flume SHALL write nothing, and the next settle SHALL read the end again. A stuck end SHALL commit nothing (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: An end

- **WHEN** a fix's code stage delivers over the fakes
- **THEN** the fake drive store's log holds the commit of `StageEnded` `delivered`, end 1 of the code stage's run 1, before the fake store's write that records the end

#### Scenario: A run that stops short twice

- **WHEN** a stage stops short needing an answer, is answered, and stops short again, over the fakes
- **THEN** the store holds the stage's run with two ends, each `ended-short`, numbered 1 and 2

#### Scenario: An end the store refuses

- **WHEN** a fix's code stage delivers over the fakes while the fake drive store refuses every commit, and then a settle runs once it takes commits again
- **THEN** after the first settle the held state records no end of the stage, and after the second the store holds the end and the held state records it

### Requirement: A repeated run or end commits nothing

A `StageStarted` whose place, stage and run the store holds SHALL commit nothing, whatever its `run_id`. A `StageEnded` whose `run_id` and `end` the store holds SHALL commit nothing, whatever its outcome. So two processes that read one end at once commit it once (`every-act-of-flume-is-safe-to-repeat`, `each-leased-event-names-its-lease-and-each-act-runs-once`).

#### Scenario: A run and an end committed twice

- **WHEN** the drive store scenario commits a run's `StageStarted` twice under two ids, and its `StageEnded` twice
- **THEN** the store holds the run once, under the first id, with one end

#### Scenario: Two settles of one end

- **WHEN** two engines over one fake store and one fake drive store settle a place whose code stage delivered, the second settling in full before the first's write
- **THEN** the store holds one end of the run, and the held state records the end once

### Requirement: A run or an end out of turn is refused

A `StageStarted` of a place the store does not hold, or whose run is not one past the stage's last, SHALL be refused, naming the place, the stage and the run. A `StageEnded` whose `run_id` the store does not hold, or whose end is not one past the run's last, SHALL be refused, naming the run. The store SHALL commit nothing of that batch.

#### Scenario: A run skipped and an end of no run

- **WHEN** the drive store scenario commits run 3 of a stage whose last run is 1, and then an end of a run the store does not hold
- **THEN** each commit is refused, naming the run, and the store still gives the stage with its one run
