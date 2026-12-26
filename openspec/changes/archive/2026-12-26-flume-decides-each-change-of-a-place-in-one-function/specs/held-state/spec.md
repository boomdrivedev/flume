# Spec Delta

## ADDED Requirements

### Requirement: A write decided on a moved version is decided again

Each write of a place SHALL name the version of the state that it was decided on, the count of the place's events. A write refused because the version moved SHALL be read and decided again, so two acts on one place leave it as one or the other would have (75, 103).

#### Scenario: Two acts on one place at once

- **WHEN** a stop and a retry act on one place at once over one fake store
- **THEN** the place ends as one of them alone would leave it, with at most one agent (75, 30)

### Requirement: A statechart place's engine state reads back from its events

A place of a statechart kind SHALL read, from its events, the engine's state of its statechart, each region's state and when it entered it, its counters, the answers it applied and what its states set aside; each answer given with who gave it and when; and each stage's entry and how many times it was sent back (74, 75, 103, 176, core.16).

#### Scenario: A restart between two settles

- **WHEN** a statechart place's stage has recorded its sessions and the host restarts before the next settle
- **THEN** the next settle reads the same engine state, starts no session twice and performs no effect already proven (74, 76, core.17)

### Requirement: A launch gives the place its trace

A launch SHALL name the place's trace and its place's span, the ids from the host's source of secrets, and the place's span SHALL go once: a dropped or done place's at its end, a landed place's once the place is gone. The launch's time SHALL be its `PlaceLaunched`'s (217; core.16, core.17).

#### Scenario: A launch names the trace

- **WHEN** a place is launched over the fakes
- **THEN** the place holds a trace of 32 hex digits and a place's span of 16 and the time of its `PlaceLaunched`, and every later read gives the same (217)

## MODIFIED Requirements

### Requirement: No worktree or branch the held state does not name

The core SHALL commit a place's launch and registration before the place seam makes its worktree, and SHALL take the registration back only after the place and its branch are gone or named kept, so no act leaves a worktree or branch of flume's that its held state does not name (17, 76).

#### Scenario: A make that is refused

- **WHEN** the fake place refuses make because the location already exists
- **THEN** the launch is refused naming the location, and the host holds no place of it once the refused launch is tidied (2, 76)

### Requirement: An agent brought back in a conversation's pane is left for a person

After a restart of flume host or of the terminal, an agent the terminal brought back in the pane of a start closed lost or never begun is not the stage's and SHALL be ended once quiet, but one in a conversation's pane SHALL be left there, sent nothing, ended only by its caller's stop, drop or done, and each retry before the stage's next start SHALL wait while it stands. Its start SHALL be exited from the restart on, and the agent brought back SHALL hold no room (31, 49, 51, 52, 77, 114).

#### Scenario: A bare agent in a conversation's pane

- **WHEN** after a rebuild the fake terminal brings a talk's agent back bare and quiet, and the place is settled three times
- **THEN** talk reads lost after the first, the fake terminal's log shows no close and no send to that agent, and the start is observed exited from the first settle on, its room free (31, 77, S113)

#### Scenario: A bare agent in a code stage's pane

- **WHEN** after a rebuild the fake terminal brings a code stage's agent back bare and quiet
- **THEN** code reads lost and the settle closes that agent (31, 77, S41, S116)

#### Scenario: A stop ends it

- **WHEN** the caller stops a place whose lost talk's pane holds an agent the fake terminal brought back bare, quiet
- **THEN** the stop closes it (51, 77)

#### Scenario: A bare agent in a never-begun code stage's pane

- **WHEN** the engine scenario `restart: a bare agent in a never-begun code stage's pane is ended once quiet and never sent its prompt` closes a fix's starting code start never begun at a rebuild, the fake terminal bringing its agent back bare and working, and settles the place twice, the agent quiet before the second
- **THEN** the first settle closes nothing and sends it nothing, and the second closes it (31, 77)

#### Scenario: A bare agent in a never-begun talk's pane

- **WHEN** the engine scenario `restart: a bare agent in a never-begun talk's pane is left for a person, a retry waits while it stands, and a stop ends it` closes a research place's starting talk start never begun at a rebuild, the fake terminal bringing its agent back bare and quiet, settles three times, then retries talk unforced, settles, and then stops the place
- **THEN** the settles close and send nothing to it and status gives it left in talk's pane; the retry is taken, its answer says talk waits for that agent, and no agent opens; the stop closes it (31, 49, 51, 77)

#### Scenario: A later retry beside a left agent

- **WHEN** the engine scenario `restart: every retry of a talk beside the agent left in its pane waits while it stands, a second among them, never begun or lost` retries talk twice beside the bare agent left in its pane, settling after each, and then ends that agent and settles, once for a talk closed never begun and once for a lost one
- **THEN** each retry is taken and talk waits, no agent opened or closed, the lost talk still waiting to carry its conversation after the second; and once the agent has exited, talk starts once (31, 49, 77)

## REMOVED Requirements

### Requirement: One document per place, written by compare-and-set

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirements "A write decided on a moved version is decided again" here and "Each place has one queue" of place-decisions.

### Requirement: The held document keeps no launch's or end's fact

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirement "A place's state is the fold of its events" of place-decisions.

### Requirement: Each read joins the document with the store

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirement "A place's state is the fold of its events" of place-decisions.

### Requirement: A held state joined once while its document and its facts stand

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirement "A place's state is the fold of its events" of place-decisions.

### Requirement: The held document keeps no run's count or end

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirement "A place's state is the fold of its events" of place-decisions.

### Requirement: A read document gives no fact of the store's before its join

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirement "A place's state is the fold of its events" of place-decisions.

### Requirement: Each read joins a stage's runs from the store

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirement "A place's state is the fold of its events" of place-decisions.

### Requirement: A statechart place's engine state is in its one document

**Reason**: A place has no document: its state is the fold of its events.

**Migration**: The requirement "A statechart place's engine state reads back from its events".

### Requirement: A launch names the place's trace

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "A launch gives the place its trace".
