## MODIFIED Requirements

### Requirement: A place waiting under no hold's words is stalled

A place waiting on its caller under no hold's words for five minutes, or
for the launch's bound where it sets one, SHALL be stalled: status SHALL
say so, and the settle that reads it SHALL deliver to each recipient, to
the role the stop-short it waits on named, of whichever stream, and to
the answerer behind the place's own stream where it is none of them,
once each, that it is stalled,
which move is theirs, and the words, key and addressee of the
stop-short it waits on (43, 130, 193).

#### Scenario: Stalled after five minutes

- **WHEN** a construct ends short needing an answer and no retry comes for five minutes of the fake clock under a watch, in a stream no role stands behind, each recipient's inbox having read the stop-short
- **THEN** the watch's settle reads the place stalled, status says so, and each recipient gets one notice of the stall, whose inbox names the retry of construct as the move, and no second notice once its inbox read it

#### Scenario: The stall reaches the answerer

- **WHEN** the same place, launched from the pane `ops`, stalls in the stream `east`, behind which the scratch source `acme` declares `east/operator` with a run, and no run of it stands
- **THEN** the stall is delivered once to `ops` and stands pending for `east/operator`, whose run the settle wakes, and the run's `flume inbox` gives the stall with the stop-short's words and its key (193, S94)

#### Scenario: The role a question named

- **WHEN** a construct of a place in `east` whose recipient is `east/planner` stopped short naming `ops`, and no one holds or answers it for five minutes
- **THEN** the stall is delivered to `east/planner`, to `east/ops` and to `east/operator`, the answerer, once each

#### Scenario: Another stream's role named

- **WHEN** the same construct stopped short naming `west/design` instead, and `west/operator` stands behind `west`
- **THEN** the stall is delivered to `east/planner`, to `west/design` and to `east/operator`, the answerer behind the place's own stream, once each, and not to `west/operator` (S98)

#### Scenario: The answerer is the recipient

- **WHEN** a place whose one recipient is its stream's answerer stalls
- **THEN** the stall is delivered to the answerer once

#### Scenario: The launch's bound

- **WHEN** a launch sets a bound of thirty minutes and its place waits on its caller under no hold's words
- **THEN** it is not stalled at five minutes, and is at thirty

#### Scenario: A held place is not stalled

- **WHEN** a place waits for a day on a hold with its caller's words
- **THEN** status gives the hold and since when, never says it stalled, and no recipient and no answerer is delivered a stall
