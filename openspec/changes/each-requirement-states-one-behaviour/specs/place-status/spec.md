## ADDED Requirements

### Requirement: Status gives a place's recipients, what waits, what was made and the ends owed to no role

Status SHALL give, beside clause 56's other facts, each place's
recipients and its ends; for a place waiting on its caller, the move,
since when, a hold's words and whether it is stalled; a role run's
address; each stage's made lines; and the ends owed to an address the
host names no role for (43, 56, 129, 130, 132).

#### Scenario: The fields kept

- **WHEN** the suite's field list is read after this change
- **THEN** it holds each address's standing with its agent, stream, session and its `from`, terminal and what was found, and the wake's held answer, and an answer lacking one fails the suite (61; core.14)

### Requirement: Status gives each end's delivery and where it stands for each recipient

Status SHALL give each end with its delivery's key, number and expiry,
its hand-overs, and per recipient whether it is owed, expired, delivered
by its position with when the position passed it, or keeping its own
position, and whether its name is known (43, 56, 129, 130, 132).

#### Scenario: A stalled place with a pending end

- **WHEN** status is asked of a place stalled on a retry of construct whose end was handed to `ops` by notice and confirmed by it, and is owed to `madswan/planner`
- **THEN** the answer gives the move, since when, stalled, the end's number, its hand-over to `ops` with when, its delivery to `ops` by `ops`'s position with when, and owed to `madswan/planner`, a name never confirmed under

## REMOVED Requirements

### Requirement: Status gives what waits, what was made and what is pending

**Reason**: It ran past 500 characters, which `openspec validate --strict` fails, it stated two behaviours, and OpenSpec's archive keeps every scenario of a MODIFIED requirement, so its halves are requirements of their own.

**Migration**: "Status gives a place's recipients, what waits, what was made and the ends owed to no role" and "Status gives each end's delivery and where it stands for each recipient" state it whole, each with the scenarios that prove it, every scenario under its own name.
