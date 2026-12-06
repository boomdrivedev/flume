## MODIFIED Requirements

### Requirement: A launch of a statechart kind is taken

A launch of a statechart kind from a repository's declaration or a
launch's SHALL make its place, keep the kind and the text of the
templates flume binds, `stage` and `command`, as the launch read them,
record its statechart's first state as the engine starts it, and settle
the place once, so a first stage's sessions start at the launch (2, 21,
175, 176). A place launched before flume bound `command` SHALL keep the
stage template's text alone and read as before.

#### Scenario: A statechart kind launched

- **WHEN** a repository declares a statechart kind whose one region starts at a state running the stage template with one agent, and it is launched
- **THEN** the launch makes the place, its held state holds the kind's statechart and the text of both templates, its region holds its initial state, and the stage's one session has started (2, 21, 175, 176)

#### Scenario: A place held with the stage template alone

- **WHEN** a statechart place whose held state was written before flume bound `command`, its templates' text the stage template's alone, is settled
- **THEN** the kinds seam reads its statechart back with the stage template, and its stage runs as before

### Requirement: A launch naming what flume does not bind is refused

A launch of a statechart kind SHALL be refused, naming it and making
nothing, where its statechart names a template other than `stage` and
`command`, a rule other than `every-file`, an evidence other than
`region.entered`, `place.submission` and `place.submissions`, or any
effect (4, 175, 178).

#### Scenario: A template flume does not bind

- **WHEN** a statechart kind's state runs `session`
- **THEN** its launch is refused naming the template, and the fakes record no make and no held state (4, 175)

#### Scenario: An atom flume does not bind

- **WHEN** a statechart kind's transition reads `ev = "lamp.switch"`, and another's performs `do = "start_sessions"`
- **THEN** each launch is refused naming the atom, and nothing is made (4, 178)

#### Scenario: A rule flume does not bind

- **WHEN** a stage-template state's agents give `rule = "every-persona-definition"`
- **THEN** its launch is refused naming the rule and the state (4, 175)

#### Scenario: Both templates taken

- **WHEN** a statechart kind runs one state by `stage` and another by `command`
- **THEN** its launch refuses neither template
