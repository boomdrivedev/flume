## MODIFIED Requirements

### Requirement: Whom a drop's or a done's end is pending for

A drop's or a done's end SHALL have as its recipients each recipient of
the place that is no role's address, no notice SHALL carry it, and no
wake SHALL be owed for it. Every other end SHALL have its recipients as
before. An end SHALL stand pending for each of its recipients with no
storage of its own whose position does not reach its delivery's number
(43, 132;
`a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position`).

#### Scenario: Whom each end is pending for

- **WHEN** a place's recipients are `east/planner` and `boomdrive`, and it holds a code delivered, a landing and a drop, none confirmed
- **THEN** code's end and the landing stand pending for `east/planner` and `boomdrive`, the drop for `boomdrive` alone, and the drop is the one end no notice carries (43)

#### Scenario: The drop confirmed

- **WHEN** `boomdrive` then confirms the drop's delivery, numbered after code's and the landing's
- **THEN** no end of the place stands pending for `boomdrive`, and code's end and the landing stand pending for `east/planner`
