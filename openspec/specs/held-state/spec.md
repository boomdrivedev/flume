# held-state Specification

## Purpose
flume's live state of each place: what the place's events give, in the
store of its drive and the store of the host, each write decided on the
version that it read, so a restart loses nothing (62, 73 to 77, 102 to
104).

## Requirements

### Requirement: No worktree or branch the held state does not name

The core SHALL commit a place's launch and registration before the place seam makes its worktree, and SHALL take the registration back only after the place and its branch are gone or named kept, so no act leaves a worktree or branch of flume's that its held state does not name (17, 76).

#### Scenario: A make that is refused

- **WHEN** the fake place refuses make because the location already exists
- **THEN** the launch is refused naming the location, and the host holds no place of it once the refused launch is tidied (2, 76)

### Requirement: Every act is safe to repeat

A repeat of an act already done SHALL change nothing (74).

#### Scenario: A drop repeated

- **WHEN** a place is dropped and the drop is repeated
- **THEN** the second answers as the first did, and the fakes record no second end or remove

### Requirement: A restart loses nothing

A core built anew over the same store and seams SHALL read every place
again from its held state, its repository, its terminal and the merge
queue, observe each start whose record holds no exit, close each start
whose agent did not survive with the close its state names, never begun
where it had not begun, and take an agent the terminal resumed as the
stage's only when its identity and its own record both match its
start's (77).

#### Scenario: The host restarts while code works

- **WHEN** the core is rebuilt over the same fake store while a code stage works, and the fake terminal no longer holds its agent
- **THEN** the held state is whole, the start's watch answers gone at its arming, the stage reads lost with its room free, and no agent starts until a caller retries (S12, 45, 48)

#### Scenario: A resumed agent with another record

- **WHEN** after a rebuild the fake terminal holds an agent under the stage's identity whose own record differs from its start's
- **THEN** the stage reads lost

#### Scenario: A start starting when its host stopped

- **WHEN** the engine scenario `restart: a start starting when flume host stopped, its agent gone when it comes back, closes never begun and frees its room at the host's start` runs a host of one agent, a fix whose code start is starting, its agent not yet having said it started, and a second fix waiting for room; the core is rebuilt, the fake terminal no longer holds the agent, and the rebuilt core runs its host start alone
- **THEN** code reads never begun with its room free, the second fix's code has started, no stop was asked, and the first fix waits on its caller's retry (77, 70)

#### Scenario: A reboot while code starts, its pane brought back bare

- **WHEN** the engine scenario `restart: after a reboot a starting code start whose pane came back bare closes never begun at the host's start, and its bare agent is ended once quiet` runs a fix whose code start is starting, reboots the fake host, has the fake terminal bring the agent back bare and quiet under its identity, and runs the rebuilt core's host start
- **THEN** code reads never begun with its observation exited, the host rebooted; the fake terminal's log holds a close of that bare agent and no send to it; and the room count holds no agent for the fix (31, 77)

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

### Requirement: Each start and each wait is held with its span

Each start SHALL name its span in its `StartHeld` as the write that
claims it is made, before its agent's command is built, and SHALL hold
since when a settle read its agent asking a person. Each wait of the
place SHALL be held with its span, whom it waits on, its move, its
stage and since when, from the write that first reads it to the one
that reads it ended (217; core.16).

#### Scenario: A start's span before its command

- **WHEN** a stage starts over the fakes
- **THEN** the start's span is in the held state before the agent seam is asked for its command (217, 219)

#### Scenario: The trace round trips

- **WHEN** a held state with a trace, a start's span, a start asking since a time and two open waits is written and read back
- **THEN** it reads the same, and one with none of them is written with no key for them (core.16)

### Requirement: A kept held state is never changed

An act that changes a held state it read SHALL change its own copy, and never the kept one.

#### Scenario: A state changed by its reader

- **WHEN** the core's unit test `a_change_to_a_state_read_leaves_the_kept_one_as_it_was` changes the state a read gave
- **THEN** the next read gives the state as it was

### Requirement: A retry ends what its stage's last start left in its pane

A caller's retry of a stage that is not a conversation SHALL end what
its terminal holds under the stage's last start's identity, where that
start is exited, lost or never begun, before the stage's next start: a
process flume did not start, an agent the terminal restored after its
own restart among them, is never the stage's. Unforced, the retry SHALL
end it only once quiet, and SHALL be refused naming it otherwise;
forced, it SHALL end it (31, 77).

#### Scenario: A process the terminal restored after its own restart

- **WHEN** the engine scenario `restart: an agent the terminal restores in a code stage's pane after its own restart is not the stage's, and a retry ends it before the next start` begins a fix's code start, the fake terminal brings an agent back bare and working under its identity with no rebuild of the core, the place is settled, and code is retried unforced and then forced
- **THEN** the settle reads code lost with its room free and closes nothing; the unforced retry is refused naming that agent and opens nothing; and in the fake terminal's log the forced retry's close of that agent comes before the open of code's next start (31, 77)

### Requirement: A terminal that holds no agent leaves nothing in a pane

Under a terminal that says it holds no agent, as the printed command,
nothing SHALL be read as left in the pane of a start whose observation
is exited, and a retry or an answer SHALL be neither refused nor made to
wait for it (31, 49, 77).

#### Scenario: A terminal that holds no agent

- **WHEN** the engine scenario `restart: under a terminal that holds no agent, an exited start leaves nothing in its pane, and an unforced retry opens the next start` ends the agent of a begun code, a begun talk and a starting talk under a fake terminal that holds no agent, settles, and retries each unforced
- **THEN** no stage's end says an agent was left in its pane, and each retry is taken and opens the next start, closing nothing (31, 49, 77)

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

### Requirement: A git fetcher's record that does not read is never written over

The git fetcher's record of a repository, in flume's state folder, SHALL read as none only where no file stands at its path. Where a file stands and does not read, the fetcher SHALL refuse what needs it, naming the file's path and why, and SHALL make no fetch and leave the file as it is.

#### Scenario: A record that is not JSON

- **WHEN** a launch has the git fetcher fetch for a repository whose record holds `{"remotes":`
- **THEN** the fetch is refused naming the record's path and why it does not read, no call is made to the remote, and the file stands byte for byte

### Requirement: flume's log names a message that does not read

Where `flume host` looks at the messages in the places' folders and finds a file that does not read as a message, it SHALL say in its log that the file stays, with its path and why, once while it runs.

#### Scenario: Two looks at one file

- **WHEN** a file that is no message stands in a place's `messages/` folder, and `flume host` looks at the messages twice
- **THEN** its log names the file's path and why one time, and the file stands
