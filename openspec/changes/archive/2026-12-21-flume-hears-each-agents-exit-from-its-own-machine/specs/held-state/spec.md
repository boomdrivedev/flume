# Spec Delta

## MODIFIED Requirements

### Requirement: A restart loses nothing

A core built anew over the same store and seams SHALL read every place
again from its held state, its repository, its terminal and the merge
queue, arm the watch of each start whose record holds no exit, report
each agent whose watch hears it gone as its start's state names it, and
take an agent the terminal resumed as the stage's only when its
identity and its own record both match its start's (77).

#### Scenario: The host restarts while code works

- **WHEN** the core is rebuilt over the same fake store while a code stage works, and the fake terminal no longer holds its agent
- **THEN** the held state is whole, the start's watch answers gone at its arming, the stage reads lost with its room free, and no agent starts until a caller retries (S12, 45, 48)

#### Scenario: A resumed agent with another record

- **WHEN** after a rebuild the fake terminal holds an agent under the stage's identity whose own record differs from its start's
- **THEN** the stage reads lost

### Requirement: An agent brought back in a conversation's pane is left for a person

After a restart, an agent the terminal brought back that is not the
stage's SHALL be ended once quiet, but one in a conversation's pane,
which SHALL be left in its pane, sent nothing, and ended only by its
caller's stop, drop or done. Its start SHALL be exited from the
restart on, since its watch hears the process the start recorded gone,
and the agent brought back SHALL hold no room (31, 49, 51, 52, 77, 114).

#### Scenario: A bare agent in a conversation's pane

- **WHEN** after a rebuild the fake terminal brings a talk's agent back bare and quiet, and the place is settled three times
- **THEN** talk reads lost after the first, the fake terminal's log shows no close and no send to that agent, and the start is observed exited from the first settle on, its room free (31, 77, S113)

#### Scenario: A bare agent in a code stage's pane

- **WHEN** after a rebuild the fake terminal brings a code stage's agent back bare and quiet
- **THEN** code reads lost and the settle closes that agent (31, 77, S41, S116)

#### Scenario: A stop ends it

- **WHEN** the caller stops a place whose lost talk's pane holds an agent the fake terminal brought back bare, quiet
- **THEN** the stop closes it (51, 77)
