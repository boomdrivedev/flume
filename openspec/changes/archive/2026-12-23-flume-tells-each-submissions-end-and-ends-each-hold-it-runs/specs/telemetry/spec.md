# Spec Delta

## ADDED Requirements

### Requirement: The wait on the merge queue is recorded only while it has the submission

flume SHALL record a place's wait on the merge queue exactly while its line would say `submitted` for its submission, by the same reading (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: The wait passes to the caller

- **WHEN** the unit test `a_wait_on_the_merge_queue_ends_where_it_holds_nothing` reads the changes of a submitted place that a settle has wait on its caller
- **THEN** the merge queue's wait ends and the caller's wait begins at that settle
