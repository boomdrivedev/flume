## MODIFIED Requirements

### Requirement: The fake stores keep each drive's events apart

The fakes SHALL give a fake drive store for each drive a test opens, each one the fake drive store, which keeps its own events and holds each to its schema. The fake for `local` and the fake store of the host, `flume_host`, SHALL be open in every world, the fake store of the host listed as no drive. The fake host SHALL script the drives its attachments name, none unless a test sets them.

#### Scenario: Two drives' fakes

- **WHEN** a test opens the fake store of `drv-a` beside that of `local`, and commits a place's `PlaceLaunched` to each under two ids
- **THEN** each fake gives its own place alone, and its commits hold its own event alone

#### Scenario: A world's stores

- **WHEN** a test builds the conformance suite's world and opens no store
- **THEN** the core reads one drive, `local`, the fake store of the host `flume_host` is open beside it, and the fake host names no attached drive
