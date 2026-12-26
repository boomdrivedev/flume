# Spec Delta

## ADDED Requirements

### Requirement: The hold of a start no longer live is ended once

Each settle of a place SHALL ask the host to end the hold of each start that is not live and whose hold the place does not record ended, an agent that stopped by itself and a start its stage's next start replaced among them, and SHALL record each that the host answers ended.

#### Scenario: An agent that stopped by itself

- **WHEN** the fake terminal reads a fix's code agent stopped with nothing delivered, and the place is settled
- **THEN** the stage is lost, the fake host was asked once to end the start's hold, and the place records it ended at the fake clock's time

#### Scenario: The next settle

- **WHEN** the place is settled again
- **THEN** the fake host is asked to end no hold

## REMOVED Requirements

### Requirement: A start no longer live has its hold ended once

**Reason**: Every place records its starts' holds from its launch.

**Migration**: The requirement "The hold of a start no longer live is ended once".
