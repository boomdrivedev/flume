# Spec Delta

## ADDED Requirements

### Requirement: The fake merge queue hears, and logs what it was asked apart

The fake merge queue SHALL hear each repository's records as they stand, unless a test has it hear nothing. It SHALL log a read of what was heard as `heard <branch>`, apart from each ask, so a test counts the asks of one settle. A read of what was heard SHALL count as an ask only where the records of the branch's base moved since the last read of them.

#### Scenario: A test's count of the asks

- **WHEN** the unit test `the_fake_queue_counts_what_it_is_asked` reads what was heard of an open entry twice, moves its base's records, reads it again, reads a branch submitted nowhere, and has the fake hear nothing
- **THEN** the count of asks is one after the first two reads, two after the third and after the fourth, and the last read says that nothing is heard
