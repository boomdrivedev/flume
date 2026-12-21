# Spec Delta

## ADDED Requirements

### Requirement: A read gives each store's live controls

flume host's answer to a `read` ask SHALL give, for each open store, each live control that the store holds with each answer of it, as the drive store gives them, beside the store's places and its sync. `flume store` SHALL print them.

#### Scenario: A read with a control

- **WHEN** the unit test `a_read_gives_the_stores_document` asks `read` of flume host's socket, served in the kit over the store of `local` that holds one place and a `pause` of `work` answered done
- **THEN** the document's store of `local` gives the place, and the control with its answer
