## MODIFIED Requirements

### Requirement: Status gives what waits, what was made and what is pending

Status SHALL give, beside clause 56's other facts, each place's
recipients; each end with its delivery's key, number and expiry, its
hand-overs, and per recipient whether it is owed, expired, delivered by
its position with when the position passed it, or keeping its own
position, and whether its name is known; for a place waiting on its
caller, the move, since when, a hold's words and whether it is stalled;
a role run's address; each stage's made lines; and the ends owed to an
address the host names no role for (43, 56, 129, 130, 132).

#### Scenario: A stalled place with a pending end

- **WHEN** status is asked of a place stalled on a retry of construct whose end was handed to `ops` by notice and confirmed by it, and is owed to `madswan/planner`
- **THEN** the answer gives the move, since when, stalled, the end's number, its hand-over to `ops` with when, its delivery to `ops` by `ops`'s position with when, and owed to `madswan/planner`, a name never confirmed under

#### Scenario: The fields kept

- **WHEN** the suite's field list is read after this change
- **THEN** it holds the recipients, the ends with their deliveries and `pending_for`, each end's `delivery`, `number`, `expires_at`, `owed`, `confirmed` and `own`, the waiting move, the hold's words, stalled, the role address, the made lines and the host's `expired`, and an answer lacking one fails the suite (61)
