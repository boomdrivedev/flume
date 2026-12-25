# Spec Delta

## ADDED Requirements

### Requirement: The line gives a place's state in one word

The state SHALL be the first of: being made; landed, dropped or done; stalled; hibernating; waiting for a retry; waiting on an answer; asking; lost; never begun; not ready; refused; stopped; past its bound; submission refused; landing refused; waiting on done; waiting for room; starting; asking, as its agent's profile reads it; stuck; in conversation; agent unread; working; submitted; else the current stage's state (12, 27, 34, 38, 42, 45, 47, 48, 51, 63, 70, 90, 112, 114, 75, 118, 130, 212).

#### Scenario: A stage that its kind has wait, then a stall

- **WHEN** a place's kind has its code stage wait for its caller, and five minutes later the place is stalled
- **THEN** its line's state is `waiting for a retry`, and then `stalled` (47, 130)

#### Scenario: A stop-short that needs an answer

- **WHEN** a place's construct stage stopped short needing an answer
- **THEN** its line's state is `waiting on an answer` (42)

#### Scenario: An agent asking a person

- **WHEN** a place's code agent has started and its profile's asking mark stands
- **THEN** its line's state is `asking`, and once the mark is cleared, `working` (90)

#### Scenario: Starting and waiting for room

- **WHEN** one place's code agent is opened and has not said it started, and another place's first stage waits for room on the host
- **THEN** the first's line's state is `starting` and the second's `waiting for room` (35, 70)

#### Scenario: Submitted, then landed

- **WHEN** a fix place's last stage delivered and flume submitted it, and a later settle reads its landing
- **THEN** its line's state is `submitted`, and after that settle `landed` (48, 63)

#### Scenario: A landing the forge refused

- **WHEN** a place's submission is read held, the forge having refused its landing, and five minutes pass
- **THEN** its line's state is `landing refused`, and then `stalled` (112, 130)

#### Scenario: Hibernating, then resumed

- **WHEN** a place's talk conversation hibernates, and its caller resumes it on a host with room
- **THEN** its line's state is `hibernating`, and once the resumed agent has its prompt, `in conversation` (109, 212, 213)

#### Scenario: Hibernated waiting on its answer

- **WHEN** a place's code agent, kept open for its answer, hibernated at the end of its time, and the place's stall bound has not passed
- **THEN** its line's state is `waiting on an answer` (42, 212)

#### Scenario: An agent flume cannot read

- **WHEN** a place's begun code agent's state cannot be read at the settles of an hour, and a later settle reads it waiting
- **THEN** its line's state is `agent unread`, and after that settle `working` (31, 90)

## REMOVED Requirements

### Requirement: A place's state in one word

**Reason**: It names a hold, and work has none.
**Migration**: Its text with no hold is the requirement "The line gives a place's state in one word".
