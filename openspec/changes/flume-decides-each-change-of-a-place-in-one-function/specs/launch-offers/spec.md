# Spec Delta

## ADDED Requirements

### Requirement: An offer that asks for a hold is refused

flume SHALL refuse an offer whose `hold_submission` is true, with the words that work has no hold.

#### Scenario: An offer that asks for a hold
- **WHEN** the test `no_command_takes_a_hold` brings an offer whose `hold_submission` is true
- **THEN** no place is made, and the refusal says that work has no hold

## MODIFIED Requirements

### Requirement: A place from an offer runs the offer's launch under its lease

A place launched from a take SHALL have the take's place id and run in the host's clone of the offer's repository, in the offer's drive, with the offer's kind, name, brief, base, stream, priority and intent, where the offer gives each. Its `PlaceLaunched` and each later event of the place SHALL name the lease (`each-leased-event-names-its-lease-and-each-act-runs-once`, `a-places-drive-is-the-one-its-launch-names`).

#### Scenario: The offer's launch

- **WHEN** the engine scenario `a_place_runs_the_offers_launch_under_its_lease` launches a place from a settled take of an offer of `acme/atlas`, the kind `flume/fix@2`, the name `store-drives` and a brief, and the place's code stage starts
- **THEN** status gives the place in the fake host's clone of `acme/atlas`, of that kind, name and brief, in the store's drive, and its `PlaceLaunched` and its `StageStarted` each name the launch and the lease's number
