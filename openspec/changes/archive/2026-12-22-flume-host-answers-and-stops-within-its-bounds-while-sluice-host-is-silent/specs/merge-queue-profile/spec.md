# Spec Delta

## ADDED Requirements

### Requirement: A repository's read for status ends at its bound

The profile's read of a repository for status SHALL end at the moment it is given, whatever number of lines and asks it takes. Every other ask SHALL wait 60 seconds at most for each line, the whole of a change's answer unbounded (`sluice-host-sends-a-line-every-ten-seconds-while-it-makes-a-change`). Each ask SHALL bound its connect as it bounds a line, so a sluice host that takes no connection holds none.

#### Scenario: An overview not answered

- **WHEN** the unit test `a_repositorys_read_ends_at_its_bound` reads a repository, its bound 300 milliseconds away, from a stand-in sluice host that answers the hello and not the overview, then from one that answers the overview and not a base's status, then from a socket whose backlog is full
- **THEN** each read ends within a second, its words naming sluice host, and the bound wherever it waited: at the full backlog too on Linux, where macOS refuses the connect at once

### Requirement: The profile keeps a repository's last whole read

The profile SHALL keep, in its process, each repository's last read that sluice host answered whole, a settle's among them: the overview with the records of every base it names, and when it was read. A read for status that sluice host does not answer whole in time SHALL give that read, with its time and why, never a part of one read beside a part of another. A read of the copies alone SHALL give the last overview (`a-read-holds-each-change-before-its-ask-and-waits-for-no-pass`).

#### Scenario: Last read by a settle, then silence

- **WHEN** the unit test `a_repository_is_given_as_last_read_whole` reads a branch's submission as a settle does, has the stand-in sluice host answer a new overview but none of its bases' status, and reads the repository for status
- **THEN** the read gives the submission and the copies of the first read, with the first read's time and words that name the status not answered, and once the stand-in answers again the read is the new one with no such time

### Requirement: A halt ends each ask of sluice host

The profile SHALL take its process's halt. Once the halt is set, each ask of sluice host's socket that waits, for its connect, its hello, a line or a write, SHALL end within a second as a halted call, and each later ask SHALL end so before it connects. The subscription SHALL end at the resident's stop wherever it waits, its connect and its hello among them. A process with no halt to give SHALL ask as before (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: Each ask halted

- **WHEN** the unit test `a_halt_ends_each_ask_of_sluice_host` makes a read, a submit, a claim, a confirm and a forecast of a stand-in sluice host that answers the hello alone, and sets the halt
- **THEN** each call ends halted within a second, and a read made after the halt ends halted and the stand-in logs no connection for it

#### Scenario: The subscription stopped at its hello

- **WHEN** the unit test `a_stop_ends_the_subscription_at_its_hello` holds a subscription to a stand-in that takes the connection and answers nothing, and stops it
- **THEN** the hold ends within a second
