# Spec Delta

## ADDED Requirements

### Requirement: Status gives each place's id in flume's store

Status SHALL give each place's id in flume's store as `store_id`: its trace's id, or for a document that names no trace, the first 32 hexadecimal digits of the SHA-256 of its document's id, so a reader joins a place of status to the same place of the store.

#### Scenario: A launched place's id

- **WHEN** status is asked of a place launched over the fakes
- **THEN** its `store_id` is the trace that its document names, and the fake drive store holds the place under the same id once the core brings it into line

#### Scenario: A document from before traces

- **WHEN** status is asked of a tidied document that names no trace
- **THEN** its `store_id` is the first 32 hexadecimal digits of the SHA-256 of its document's id
