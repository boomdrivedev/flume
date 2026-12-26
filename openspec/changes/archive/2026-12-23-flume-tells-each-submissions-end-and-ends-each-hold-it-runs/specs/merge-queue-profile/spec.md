# Spec Delta

## ADDED Requirements

### Requirement: sluice's submit ask carries the priority

The sluice profile SHALL name the priority it is given as `priority` in the `submit` ask of a place, of a base place by name and of a take, zero included, and SHALL change none (`a-submission-carries-its-places-priority`).

#### Scenario: Three submits

- **WHEN** the unit test `a_submit_names_its_places_priority` submits a place at 5, a base place by name at 0 and a take at -3 through a stand-in sluice host that logs every ask
- **THEN** the asks hold `priority` 5, 0 and -3

### Requirement: An entry's head and priority are read from sluice's record

The sluice profile SHALL give a submission's head and priority from its record's `head` and `priority`, wherever it reads one, and none for each that the record does not hold (`a-submission-carries-its-places-priority`).

#### Scenario: A record with both, and an old one

- **WHEN** the unit test `a_record_gives_its_head_and_priority` reads a record with `head` and `priority` 4, and one with neither
- **THEN** the first gives both, and the second gives none of either

### Requirement: A pull request is read by sluice's status of it

The sluice profile SHALL read a request by one `submit` ask with `status` and `json`, which submits nothing. A state of `closed`, `landed`, `failed` or `conflict`, a `draft` of true, or a `not_found` error SHALL be not held, with words naming it. Any other state SHALL be held, and any other answer SHALL be one that could not be read (`residents-ask-each-other-by-socket`).

#### Scenario: Each answer

- **WHEN** the unit test `a_request_is_read_by_sluices_status_of_it` has a stand-in sluice host answer the ask with an open request, a draft, a closed one, a `not_found` error and an internal error
- **THEN** the first is held, the next three are not held with words naming the pull request and why, the last could not be read, and each ask held `status` true and no `no_wait`

#### Scenario: Another pull request

- **WHEN** the same test has the stand-in answer with another pull request's number
- **THEN** the request asked for is not held, with words naming both
