## ADDED Requirements

### Requirement: The fake merge queue gives its refresh

The fake merge queue SHALL give a place's refresh as `queue-refresh`, naming no tool, and none once a test sets it to keep no copy. It SHALL log no call for either, since forming a command is no act of the merge queue (`code-outside-a-profile-names-no-tool`).

#### Scenario: The fake's refresh asked

- **WHEN** the unit test `the_fake_gives_its_refresh_unless_it_keeps_no_copy` asks the fake merge queue for the refresh of a place on `main`, then sets it to keep no copy and asks again
- **THEN** the first answer is `queue-refresh`, the second is none, and the fake's log holds no call
