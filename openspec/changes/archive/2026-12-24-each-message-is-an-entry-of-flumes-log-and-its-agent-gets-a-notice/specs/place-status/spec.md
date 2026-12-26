## ADDED Requirements

### Requirement: Status gives each message at a place's agent's address

With a place, status SHALL give its agent's address and each message there in the order recorded: its key, first line, sender and time, whether waiting, noticed or confirmed and since when, its last notice's time, when and by what it was read, whether expired, and what a waiting one waits on, the next settle from its agent's hibernation begun to its exit recorded. The person's form SHALL give the same (`a-message-reaches-its-agent-or-waits-and-never-answers-its-question`).

#### Scenario: A message in each state

- **WHEN** the engine scenario `place status: status gives each message at a place's address` asks status of a begun fix, its agent working and giving no channel, with one message confirmed, one noticed twice and unread, and one waiting
- **THEN** status gives the three in that order, the second with the later notice's time, and the third waiting on its agent's work

#### Scenario: A message behind a standing notice

- **WHEN** the same scenario records a fourth message while the second's notice stands
- **THEN** status gives the fourth waiting, and what it waits on is the next notice, with when that is due

#### Scenario: The person's form

- **WHEN** the unit test `status_gives_a_places_messages` writes the person's form of a place with a message from `ops` noticed at 14:02 and one waiting on its stage's answer
- **THEN** the form gives, under the place, the first noticed at 14:02 with its first line, and the second naming that the stage waits on an answer

### Requirement: Status gives each message left at a place that ended

Status of the host SHALL give, as `undelivered`, each message unconfirmed at the address of a place that ended, with the address, its key, first line, sender and time, whether it is expired, whether its sender was told and the command that confirms it, read from the log, the place's own document tidied as ever (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`, `flumes-store-keeps-each-place-after-its-document-goes`).

#### Scenario: A fix that landed unread

- **WHEN** the engine scenario `place status: status gives a message left at a place that ended` lands a fix with `ops`'s message unconfirmed, its other ends confirmed, and asks status of the host
- **THEN** the fix's document is gone, `undelivered` gives the message at the fix's address, `ops` told, and once the command it gives runs `undelivered` gives none

## MODIFIED Requirements

### Requirement: Status gives a role's messages and the places reporting to it

For each address it gives, status SHALL give each message pending at it with its key, who sent it, when, its words' first line, whether it is waiting or noticed and since when, its last notice, each hand-over and whether it is expired, and each place whose work is not over that names it among its recipients, each read at the ask (56, 214; core.15).

#### Scenario: A role's messages and the places reporting to it

- **WHEN** the run of `east/ops` launched two places naming no recipient, both still working, and a message from `ops` is pending at `east/ops`, handed to it by nothing
- **THEN** status gives `east/ops` with its run, `messages` holding the message's key, `ops`, when and its first line, waiting, handed to none, and `reporting` naming both places; the person's form gives the same under the address (56, 214, S128)

#### Scenario: A place whose work is over

- **WHEN** one of those places lands and is tidied
- **THEN** status gives `reporting` naming the other alone
