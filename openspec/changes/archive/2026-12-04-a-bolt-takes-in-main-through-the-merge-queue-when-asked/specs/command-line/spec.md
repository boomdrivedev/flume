## ADDED Requirements

### Requirement: take names a place

`flume take <place>` SHALL ask the core that the place take its base in
through the merge queue, the place named as every command names one,
and answer the take, or the refusal, as every act answers (61, 212).

#### Scenario: A take refused through the command line

- **WHEN** `flume take <place> --json` names a change place on a scratch host
- **THEN** the JSON is a refusal naming the place and that only a base place takes its base in, and the exit is non-zero (61, 212)

#### Scenario: take's help

- **WHEN** `flume take --help` is asked
- **THEN** it says the place takes its base in through the merge queue, with the base place's checks and no agent, and that only a conflict or a failure launches its fix (212)
