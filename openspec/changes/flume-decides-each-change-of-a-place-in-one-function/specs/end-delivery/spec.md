# Spec Delta

## ADDED Requirements

### Requirement: The inbox gives each place that waits on its recipient

`flume inbox` SHALL also give, as `waiting`, every place that waits on
its caller and that the recipient is a recipient of, was named by the
stop-short the place waits on, or was given a stall of as the answerer,
pending or not, with its kind, name, stream and brief's first line,
the move and since when, and a stop-short's words, needs, key and the
address it named. It SHALL confirm
nothing for them (43, 130, 193; core.25).

#### Scenario: A question collected, then a restart

- **WHEN** `ops` collected a construct's stop-short by `flume inbox --confirm`, did nothing with it, and its restarted session runs `flume inbox` again
- **THEN** `ends` is empty, and `waiting` gives the place with the retry of construct as its move, since the stop-short, the agent's words and the key `stage/construct/1/ended-short`

#### Scenario: A question addressed to a role

- **WHEN** a place whose recipient is `east/planner` waits on a stop-short that named `east/ops`, and `east/ops`'s run runs `flume inbox`
- **THEN** `waiting` gives that place, naming `east/ops` as the stop-short's addressee

#### Scenario: The answerer's waiting places

- **WHEN** a pane-launched place stalled and its stall was handed to the answerer `east/operator`, and the answerer's run runs `flume inbox`
- **THEN** `waiting` gives that place, though `east/operator` is not among its recipients (193)

## REMOVED Requirements

### Requirement: The inbox gives what waits on its recipient

**Reason**: It names a hold, and work has none.
**Migration**: Its text with no hold is the requirement "The inbox gives each place that waits on its recipient".
