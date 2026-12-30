# clause-coverage Specification

## Purpose
Keeps the conformance suite honest about the statement: every scenario
cites the clauses it exercises, and a check in the gate fails when a
clause, an invariant or a scenario of the statement is cited by nothing
(106, section 12).

## Requirements

### Requirement: The suite knows the statement's clauses

The suite SHALL hold the numbers of every clause of Part A and Part B,
the invariants I1 to I8 and the scenarios of section 11, with the
statement's revision they were read at, and SHALL name each clause no
change has built yet, each named as the change that builds it. A clause the statement adds or removes SHALL
change this list in the commit that adopts it.

#### Scenario: The clauses listed

- **WHEN** the suite's list is read
- **THEN** it names boomdrivedev/blueprints at 3a3b287; Parts A and B hold every clause that revision states; the scenarios run to S131; and it names as unbuilt what it named before this change but 170 to 174, S71, S73, S74 and S75, which this change builds, with S72 named for the plan stage's change beside 163, 164 and S68

### Requirement: Every scenario cites its clauses

Every scenario of the suite, a seam's or the engine's, SHALL cite the
clauses it exercises, and the check SHALL fail naming a scenario that
cites nothing or cites a number that is no clause, invariant or
scenario of the statement.

#### Scenario: A citation of no clause

- **WHEN** a scenario cites 100, which the statement does not hold
- **THEN** the check fails naming the scenario and 100

### Requirement: A clause cited by nothing fails the suite

The coverage check SHALL fail naming every clause of Part A and Part B,
every invariant and every scenario of section 11 that no scenario of
the suite cites, but for those the list names as built by no change yet,
and SHALL fail naming any of those a scenario cites.

#### Scenario: A clause left out

- **WHEN** the check runs over scenarios that between them leave clause 70 out
- **THEN** it fails naming 70

#### Scenario: The suite as this change leaves it

- **WHEN** the coverage check runs over the suite as this change lands it
- **THEN** it passes: every clause of Parts A and B, I1 to I8 and every scenario the list holds but those named as unbuilt is cited; 170 to 174, S71 and S73 to S75 by the scenarios of agent programs, models, parts, the launcher, terminal readings and a pool's program

### Requirement: Seam scenarios run against any profile

Each seam's scenarios SHALL be generic over that seam's interface, so a
profile unit runs the same scenarios against its real tool as the fake
passes, and SHALL sit below one marker per seam where a profile unit
adds scenarios of its own (106).

#### Scenario: The place scenarios over another implementation

- **WHEN** the place scenarios are run against a second implementation of the place seam that admits a make over an existing branch
- **THEN** the scenario citing 83 fails

### Requirement: A profile's scenarios run side by side

The conformance suite SHALL offer a runner that takes a profile's
scenarios a bounded number at a time, each over a fresh harness made in
its own thread, and that names every scenario that failed in the
scenarios' order, as the one-at-a-time runner names them; a profile
whose harnesses share nothing, each on a server and in a scratch of its
own, SHALL run its scenarios on it (106).

#### Scenario: The herdr profile's terminal scenarios

- **WHEN** the herdr profile's terminal scenarios run in the tools layer
- **THEN** they run five at a time, each on a herdr server of its own, and a failure is named with its scenario's name in the scenarios' order (106)

### Requirement: A scenario that panics hides none after it

Each runner SHALL name a scenario that panics as one that failed, with the
panic's words, and SHALL run the scenarios after it (106).

#### Scenario: A scenario that panics

- **WHEN** the suite's scenario of `a_panic_hides_no_scenario` runs one that panics, one that passes and one that fails
- **THEN** the first and the last are named, the first with the panic's words

### Requirement: A harness waits only for what a scenario awaits

The terminal harness SHALL give what a recipient's session took once it
took the number of inputs the scenario awaits, or by the harness's wait
where it takes fewer, and at once where none is awaited; and SHALL give
the seam a never-up program is opened on, its own by default or one
with the shortest bound on a start its terminal takes (43, 94, 95, 106).

#### Scenario: A session at work

- **WHEN** the scenario of a session at work reads what the session took before its send
- **THEN** it reads at once, and after the refused send it awaits one more input for the harness's wait and finds none (54, 95)

#### Scenario: A program that never comes up under herdr

- **WHEN** the herdr harness is asked for the seam a never-up program is opened on
- **THEN** it gives the profile with a start bound of 3,001 milliseconds, and the open answers not come up (35, 94)

### Requirement: The suite selects the store's events by their generated names

Each scenario of the suite that selects flume's store's events by name, by filtering, finding, counting or comparing an event's name, SHALL take the name from one list of the suite's, made from the events' generated types, and never from a string or a part of one that it spells. One test SHALL hold the list, with the versions the suite passes over, to the definition with flume-events' check (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The suite's selections held to the definition

- **WHEN** the unit test `the_suites_selections_are_held_to_the_definition` checks the suite's list as read, with each other version of those events passed over
- **THEN** the list is `v10.StageStarted`, `v10.StageEnded`, `v10.PlaceLaunched`, `v10.PlaceEnded`, `v1.LaunchOffered`, `v10.PlacePriorityChanged`, `v10.StageStartDelayed`, `v10.StageStartDelayEnded`, `v10.QuestionAsked`, `v10.QuestionAnswered`, `v10.AmendmentKept`, `v10.AmendmentReceived`, `v4.Delivery` and `v4.Handover`, and the check names nothing

#### Scenario: The scenarios that select by name

- **WHEN** the tests `the_engine_passes_its_scenarios`, `the_drive_store_agrees_with_status`, `flume_host_takes_the_launches_the_cloud_offers` and `flume_host_gives_each_launch_and_end_past_a_number` run the scenarios that select the store's events by name
- **THEN** each passes
