## MODIFIED Requirements

### Requirement: A delivery pending for an address with no run wakes the role

A settle that finds an end or a message unread at an address with no run live or waiting for room SHALL launch the address's run, inside that settle, and a message's own act SHALL do the same; a run that is live SHALL get one notice for all that waits; a delivery a run read and did not confirm SHALL wake no run again (43, 132, 214, core.13, core.28).

#### Scenario: Three ends, one run

- **WHEN** a unit's place names `madswan/planner` as its recipient, its verify stops short needing an answer while no planner run is live, and two more ends for the address come before the run's agent starts
- **THEN** exactly one planner place is launched, and the run's `flume inbox` gives all three ends (S38)

#### Scenario: Two settles at once

- **WHEN** two settles each find an end pending for `madswan/planner` with no run and launch at once
- **THEN** one run is made, the other launch is refused naming it, and neither settle fails (3, 75)

#### Scenario: A run that did not confirm

- **WHEN** the planner run's `flume inbox` is handed a stop-short, the run is dropped before it confirms it, and the place is settled again
- **THEN** no planner run is launched for it, and status gives the stop-short handed to `madswan/planner` by the inbox and pending for it (S122)

#### Scenario: A run that only had a notice

- **WHEN** the planner run is posted a notice of a stop-short, the run is dropped before it reads its inbox, and the host settles
- **THEN** that settle launches one planner run, and its first prompt carries the stop-short

#### Scenario: The next run is handed it

- **WHEN** the unit's next end comes for `madswan/planner` with no run live, and the run it wakes runs `flume inbox`
- **THEN** one run is launched, its inbox gives both ends, and once it runs `flume confirm` with both delivery keys both are delivered to the address (S122)

#### Scenario: A message wakes the role

- **WHEN** a caller messages `madswan/planner` while no planner run is live or waiting
- **THEN** the message's own act launches one planner run, and a settle that follows launches none (132, 214)

### Requirement: A role's run takes no notice before its prompt

While the current start of an address's run is starting, or started with its prompt not yet received, a settle SHALL post and type nothing into the run's session, which its agent would take as its prompt, and what came after the prompt was filled SHALL wait until its prompt is received. A standing agent of the address SHALL be told as before (37, 38, 43, 132, 214).

#### Scenario: A run not yet given its prompt

- **WHEN** a fix's end wakes `east/planner`'s run, whose agent waits in the session `east/planner` before it says it started, and the fix is settled again
- **THEN** no notice goes into the run's session, and once the agent says it started and its prompt is received the end is recorded handed to `east/planner`, carried in that prompt, and no settle sends it again (37, 38, 43)

#### Scenario: What came after the prompt

- **WHEN** an end comes for `east/planner` after its run's prompt was filled and before it was received
- **THEN** the end is handed to none until a settle reads the prompt received, which posts one notice of it (214; record 0058)

### Requirement: A role's run's first prompt carries its batch

Each fresh start of an address's run SHALL fill its prompt with each unconfirmed delivery its address is owed and no other start claimed, however old, with its age, after its template and before the way to stop short, claiming those deliveries for the address under the start's identity and recording them handed by `session-start` once its prompt is read received; a start read never begun, or ended before its prompt was received, SHALL let its claims go and record nothing (28, 37, 43, 214).

#### Scenario: The first prompt carries the batch

- **WHEN** a message and a fix's end are pending for `east/planner` when its run's start fills its prompt
- **THEN** the prompt holds the kind's template, then the message and the end, each with when it was recorded and its confirm, then the way to stop short (28, 214)

#### Scenario: A start that never began

- **WHEN** the run's start carrying a batch is read never begun
- **THEN** its claims are let go, nothing is recorded handed, and the next start's prompt carries the same batch

### Requirement: A role's run takes nothing while it waits on an answer

While a role's run's stage ended short and waits on its answer, a settle SHALL post and type no notice into its session, so a delivery is never taken for the answer (42, 53, 214).

#### Scenario: A message while the run waits on its answer

- **WHEN** a role's run's code ended short needing an answer, its agent kept open, and a message comes for its address
- **THEN** nothing is posted or typed into its session and the message stays handed to none; once a retry's answer is received, the next settle posts one notice of it

### Requirement: A standing agent's command acts as the address it holds

A command that names no recipient, with `$FLUME_RECIPIENT` unset and
run in no place whose agent has an address, SHALL act as the address a
source gives the standing agent it runs in: the one agent of the
entry's name that the address's delivery reaches, at the pane its
stream's terminal names as the command's session. `flume confirm`, `flume inbox` and `flume wait`
SHALL act as that address, and a retry's or a message's answer SHALL be
recorded as given by it (7, 43, 132, 193; core.28).

#### Scenario: A confirm from the standing agent's pane

- **WHEN** `acme` gives `east/planner` the standing agent `east-planner` in the session `east`, the fake terminal holds it waiting there, a fix for `east/planner` delivers and its end is handed to that agent by notice, and a confirm of the end's delivery key naming no recipient runs in that agent's pane with `$FLUME_RECIPIENT` unset
- **THEN** it confirms as `east/planner`, and the end is delivered and pending for no one (43, 132; weir 102)

#### Scenario: An inbox and a wait from the standing agent's pane

- **WHEN** an end stands pending for `east/planner`, and an inbox and then a wait on the fix's code stage, each naming no recipient, run in `east-planner`'s pane
- **THEN** the inbox gives the end, handed to `east/planner` by the inbox, and the wait answers it as `east/planner`'s (43, 132)

#### Scenario: An answer from the standing agent's pane

- **WHEN** a construct of a place whose recipient is `east/planner` ends short needing an answer, and a retry naming its key and words runs in `east-planner`'s pane
- **THEN** status gives the end answered by `east/planner`, with when (42, 49, 132)

#### Scenario: A standing agent under herdr confirms through the binary

- **WHEN** under the pinned herdr and the stand-in, a scratch source's roles file gives `w/planner` the agent `w-planner` in the session `w`, a stand-in runs in `w` under that herdr name, a fix for `w/planner` delivers, and the stand-in runs `flume inbox` and then `flume confirm <key>` in its pane with the delivery key that inbox gives and no recipient
- **THEN** the confirm acts as `w/planner`, and status gives the fix's code end delivered to `w/planner`, pending for no one (43, 132, 193, C.5)

### Requirement: Elsewhere a command acts as before

A command that names its recipient, or runs with `$FLUME_RECIPIENT` set, SHALL act as that, one that runs in a place whose agent has an address SHALL act as that address, a role's or the place's own, and one run in a pane no single standing agent of a declared address is found at SHALL act as the terminal's session; the terminal SHALL be asked for agents only where a source declares a standing agent (7, 132; core.15, core.28; `each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: What the command names comes first

- **WHEN** in `east-planner`'s pane a confirm runs with `$FLUME_RECIPIENT` set to `ops`, and an inbox runs with `$FLUME_PLACE` naming the place of the run of `east/ops`
- **THEN** the confirm acts as `ops` and the inbox as `east/ops` (7, 132; core.28)

#### Scenario: A command of a place's agent

- **WHEN** in a pane of `east`, an inbox naming no recipient runs with `$FLUME_RECIPIENT` unset and `$FLUME_PLACE` naming the fix `fix--one`
- **THEN** it acts as the address of `fix--one`'s agent, and the fake terminal is asked for no agents

#### Scenario: A pane no standing agent holds

- **WHEN** an inbox naming no recipient runs in a pane of `east` that the fake terminal lists under the name `east-helper`, which no source gives an address
- **THEN** it collects as that pane's session, and nothing pending for `east/planner` is handed over (7)

#### Scenario: Two agents of the standing agent's name

- **WHEN** the fake terminal holds two agents named `east-planner` in `east`, and an inbox naming no recipient runs in the pane of one
- **THEN** it collects as that pane's session, as no delivery reaches either agent, and nothing pending for `east/planner` is handed over (132)

#### Scenario: Nothing asked where no standing agent is declared

- **WHEN** no source gives any address a standing agent, and an inbox naming no recipient runs in a pane the fake terminal names
- **THEN** it collects as that pane's session, and the fake terminal is asked for no part's agents (core.15)

#### Scenario: A part that cannot be read

- **WHEN** the fake terminal refuses `east`'s agents, and an inbox naming no recipient runs in `east-planner`'s pane
- **THEN** it collects as that pane's session, and status names `east/planner` with why its part was not read (132)
