# Spec Delta

## MODIFIED Requirements

### Requirement: A stream whose labels are at fault starts no stage

A stream whose labels are owed more together than its bound, or whose
label holds more reserved than it is owed, SHALL start no stage, each
refused naming the stream and why, until the configuration is mended.
A label's table that holds any key but `owed` and `reserved` SHALL
refuse the configuration; and a label SHALL have no pool, account,
points bound or pace of its own (4, 181, 182).

#### Scenario: A pool in a label's table

- **WHEN** the unit test `known_keys_a_labels_other_key` reads `[streams.work.labels.operation]` giving `pool = "ops"`
- **THEN** the configuration is refused naming `streams.work.labels.operation` and `pool` (182, S85)

#### Scenario: A label's table naming reserve

- **WHEN** the same test reads `[streams.work.labels.operation]` giving `reserve = 2`
- **THEN** the configuration is refused naming the table and `reserve`, and `reserve` is read as no other key (181, 182)

#### Scenario: A label's table naming keep_free

- **WHEN** the same test reads `[streams.work.labels.operation]` giving `owed = 2` and `keep_free = 1`
- **THEN** the configuration is refused naming the table and `keep_free`, and the keys that a label's table takes (181, 182)

#### Scenario: Owed past the bound

- **WHEN** `work` has five agents, owes `operation` three and `construction` three, and a fix is launched on `work`
- **THEN** its start is refused naming `work`, what its labels are owed, six in all, and its bound of five (4, 181)

#### Scenario: More reserved than owed

- **WHEN** `[streams.work.labels.operation]` gives `owed = 1` and `reserved = 2`, and a fix is launched on `work`
- **THEN** its start is refused naming `operation`'s two reserved of the one it is owed (4, 181)

#### Scenario: The configuration mended

- **WHEN** the configuration of a refused start is mended and its stage retried
- **THEN** it starts (4, 181)
