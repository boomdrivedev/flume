# Spec Delta

## MODIFIED Requirements

### Requirement: Each agent is given its correlation id

Each start of an agent of a place that keeps an origin of its claims SHALL be given the variables that its repository's claim store gives for it, for Boom `BOOM_CORRELATION`: the id of the elaboration that its place runs, or the place's own id where no elaboration started it. A store that takes no such id gives none. The start's record SHALL hold the variable's digest (`a-version-carries-the-correlation-id-of-the-place-that-proposed-it`).

#### Scenario: An elaboration's agent, and another's

- **WHEN** the engine scenario `an_agent_is_given_its_elaboration` launches a place from an offer that names an elaboration, and one from an offer that names none, in a repository that binds a claims profile
- **THEN** the first's agent is given the elaboration's id and the second's the place's own `store_id`, and each `PlaceLaunched` names what its offer named
