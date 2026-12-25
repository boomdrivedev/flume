# Spec Delta

## ADDED Requirements

### Requirement: A line says submitted only while the merge queue has the submission

A place's line SHALL say `submitted` only while its submit is unanswered, or while it has a submission with no verdict and no wait on its caller (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: Submitted, and not

- **WHEN** the unit test `a_line_says_submitted_only_while_the_merge_queue_has_it` reads the line of a place being submitted, of one with an open entry, of one with an open request, of one with a verdict and of one the merge queue holds nothing of
- **THEN** the first three say `submitted` and neither of the others does
