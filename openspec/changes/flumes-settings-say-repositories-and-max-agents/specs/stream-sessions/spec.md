# Spec Delta

## REMOVED Requirements

### Requirement: A table's other key refuses the starts that read it

**Reason**: a key that flume does not know refuses the whole file, in a stream's table for a kind or a stage as in every other table.
**Migration**: take the key out of the table; the refusal names the table and the key (`host-configuration`, "A key flume does not know is refused").
