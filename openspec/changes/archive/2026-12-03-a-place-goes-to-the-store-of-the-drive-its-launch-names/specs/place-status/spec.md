## MODIFIED Requirements

### Requirement: Status gives each place's id in flume's store

Status SHALL give each place's id in flume's store as `store_id`: its trace's id, so a reader joins a place of status to the same place of the store. Status SHALL give each place's `drive`, the drive whose store holds it, `local` for a place whose launch named no attached drive. Status SHALL give no `store_id` for a place whose document names no trace (`a-place-is-named-in-flumes-store-by-its-trace`, `a-places-drive-is-the-one-its-launch-names`).

#### Scenario: A launched place's id

- **WHEN** status is asked of a place launched over the fakes
- **THEN** its `store_id` is the trace that its document names, its `drive` is `local`, and the fake drive store of `local` holds the place under the same id once the core brings it into line

#### Scenario: A place of an attached drive

- **WHEN** status is asked of a place launched over the fakes naming a drive that the fake host's attachments name
- **THEN** its `drive` is that drive, and the fake store of that drive holds the place under its `store_id`

#### Scenario: A document from before traces

- **WHEN** status is asked of a place whose document names no trace, as only a document from before traces does
- **THEN** it gives no `store_id` for the place
