# Spec Delta

## ADDED Requirements

### Requirement: An agent stays in the terminal that its start recorded

Every call on an agent after its open, a send, a state, a screen, an answer and a close, SHALL go to the terminal its start recorded, a start recording none going to the host's; a stream's multiplexer changed between starts SHALL leave a live agent where it opened and open the next start in the new one (32, 107, 190).

#### Scenario: A multiplexer changed while a change runs

- **WHEN** a change on `trial` runs its construct stage in `other`, and the fake host's `trial` is then set to the multiplexer `fake`
- **THEN** the construct agent's state, its tell and its end are read and sent through `other`, and the code stage opens in `fake` (190, S91)

#### Scenario: A start that records no terminal

- **WHEN** a place holds a start that records no terminal, its agent live
- **THEN** its agent is read and closed through the host's terminal, and status gives its terminal as the host's (190)

## REMOVED Requirements

### Requirement: An agent stays in the terminal it opened in

**Reason**: No store holds a place of an older flume, so no reader meets one.

**Migration**: The requirement "An agent stays in the terminal that its start recorded".
