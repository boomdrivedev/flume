# Spec Delta

## MODIFIED Requirements

### Requirement: Status reads where each fact lives and writes nothing

Status SHALL read each fact of a deliverable, a change or a submission
from its seam when asked, at one head per place, keeping none between
asks but a base's records with their version until it moves, the merge
queue's part as last read and the parts `flume host` keeps, and SHALL start, send and write
nothing (flume-reads-sluices-records-on-sluice-hosts-socket).
It SHALL read its places side by side, ask each repository's merge
queue once for all its places, and read each live agent once.

#### Scenario: A change ticked between two asks

- **WHEN** status is asked, the fake change then ticks a task at a new head, and status is asked again
- **THEN** the second answer gives the new count, and neither ask wrote to the fake store or called the fake terminal's open or send

#### Scenario: Three places of one repository

- **WHEN** status is asked of every place while three fixes of one repository each run a live agent, and a hand has submitted the second's branch
- **THEN** the fake merge queue is read once, naming the three branches, the second place gives the hand's submission and the others none, and the fake terminal reads each agent's state once (58, 99, 139)

### Requirement: One status takes one reading of the places

One whole read of status SHALL read every place of this host once for the whole answer, whatever the count of base places, and SHALL keep that reading for no other ask but in the parts that `flume host` keeps (flume-host-answers-status-from-the-status-it-keeps, status-reads-each-fact-where-it-lives-and-changes-nothing).

#### Scenario: Several base places in one status

- **WHEN** status is asked of three base places together, one with a fix on its branch, then of that one alone, then of it again once another fix was launched on its branch, then of a landed place kept for its pending end
- **THEN** each ask reads every place once, and the third gives both fixes on the branch (56, 58, 203)

### Requirement: One status takes one reading of each terminal

One read of status SHALL read each terminal once for all that it gives of it:
what the terminal keeps, wherever the answer names it, and where it shows
each place's clues and each base's count, whatever the count of places and
of bases. It SHALL keep that reading for no other ask
but in the parts that `flume host` keeps
(status-reads-each-fact-where-it-lives-and-changes-nothing).

#### Scenario: Many bases in one status

- **WHEN** status is asked while 20 live places stand on 20 bases, each base with a workspace on five herdr servers, under the herdr profile
- **THEN** each record of a tab and each record of a workspace is read once, and the host's part gives each of the 100 workspaces with its base's count
