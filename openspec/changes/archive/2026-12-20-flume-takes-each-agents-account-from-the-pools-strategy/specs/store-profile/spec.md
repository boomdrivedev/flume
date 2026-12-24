# Spec Delta

## MODIFIED Requirements

### Requirement: The host's own documents

The store profile SHALL keep each account's spent time and reading in
one document at `accounts/<pool>/<account>.json` under
`$XDG_STATE_HOME/flume/`, with its version, written whole by
compare-and-set under the store's lock and readable by the host's user
alone, and reached by every flume process on the host; a document an
earlier release wrote SHALL read as written. It SHALL read and write
nothing under `intents/` (146, 147, 153, 184, C.7; `affinity`).

#### Scenario: Two processes record one account spent

- **WHEN** two engines over one state directory each write an account's spent time at the version both read
- **THEN** one write lands and the other reads the version moved and writes again on what it reads (153)

#### Scenario: A spent time seen by another process

- **WHEN** one engine records work-1 spent until 15:00
- **THEN** a second engine built over the same state directory reads work-1 spent until 15:00, and the file's mode is 0600 (146, 153)

#### Scenario: An intent's document an earlier release wrote

- **WHEN** `intents/<digest>.json` holds an affinity as an earlier release wrote it, and a store over the state directory writes and reads an account's document and the host's watch
- **THEN** each reads back as written, and the intent's file stays as it stood, byte for byte (147, 153)

#### Scenario: A reading beside a spent time

- **WHEN** a document of work-1 holding a spent time until 15:00 and a reading is written over the state directory
- **THEN** `accounts/work/work-1.json` holds `until` and `reading`, the reading's `taken_at` and each reset RFC 3339's with their offset and each window's `used` a share from 0 to 100, its mode 0600, and a second store over the same state directory reads both (153, 184, C.7)

#### Scenario: An account's document an earlier release wrote

- **WHEN** `accounts/work/work-1.json` holds `until`, `words` and `recorded_at` alone, as an earlier release wrote it, and a document holding those and a reading is then written over it at its version
- **THEN** the first reads spent with no reading, and the file then holds the spent keys as they stood and the reading (153)
