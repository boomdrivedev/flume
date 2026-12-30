# Spec Delta

## MODIFIED Requirements

### Requirement: Status gives each message left at a place that ended

Status of the host SHALL give, as `undelivered`, each message unconfirmed, but of an amendment, at the address of a place that ended, with the address, its key, first line, sender and time, whether it is expired, whether its sender was told and the command that confirms it, read from the log once the host let go of the place (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`, `flumes-store-keeps-each-place-after-its-document-goes`).

#### Scenario: A fix that landed unread

- **WHEN** the engine scenario `place status: status gives a message left at a place that ended` lands a fix with `ops`'s message unconfirmed, its other ends confirmed, and asks status of the host
- **THEN** the fix is gone from the host, `undelivered` gives the message at the fix's address, `ops` told, and once the command it gives runs `undelivered` gives none

#### Scenario: An amendment's message left behind

- **WHEN** the engine scenario `amendments: a message of one left at a place that ended is no undelivered message` lands a place with an amendment's message unconfirmed
- **THEN** `undelivered` does not give it, no sender is told, and the store still gives the amendment with the agents that had it
