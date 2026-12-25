# Spec Delta

## ADDED Requirements

### Requirement: The gate refuses a schema file of flume's own

`root:fence` SHALL fail, naming the file and the line, where a tracked JSON file holds the key `x-permission`, which weir requires of each event's and each message's file, whatever the file's name or folder. So no schema of a store or of a socket stands in flume's repository (`a-tool-builds-each-schema-only-from-its-pinned-set`).

#### Scenario: An event's file added

- **WHEN** a JSON file that holds the key `x-permission` stands anywhere in the tree and `root:fence` runs
- **THEN** it fails, naming that file and line and the pinned set that flume builds from

#### Scenario: The rule's cases

- **WHEN** `root:fence` runs the cases of the rule `own-schema`
- **THEN** an object with the key `x-permission` is refused whatever its value, and JSON that holds the words as a value or in a list alone is not
