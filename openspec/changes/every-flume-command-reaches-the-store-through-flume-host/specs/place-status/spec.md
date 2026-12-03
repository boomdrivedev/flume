## MODIFIED Requirements

### Requirement: Status gives each place's id in flume's store

Status SHALL give each place's id in flume's store as `store_id`: its trace's id, so a reader joins a place of status to the same place of the store. Status SHALL give no `store_id` for a place whose document names no trace (`a-place-is-named-in-flumes-store-by-its-trace`).

#### Scenario: A launched place's id

- **WHEN** status is asked of a place launched over the fakes
- **THEN** its `store_id` is the trace that its document names, and the fake drive store holds the place under the same id, as the launch's writes committed it

#### Scenario: A document from before traces

- **WHEN** status is asked of a place whose document names no trace, as only a document from before traces does
- **THEN** it gives no `store_id` for the place
