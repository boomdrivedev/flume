## ADDED Requirements

### Requirement: QuestionAsked holds a question's id, its time and its moves

`QuestionAsked` SHALL hold `id`, `place`, `lease`, `question`, `stage`, `words`, `addressee`, `asked_at` and `moves`, and no other field. `id` SHALL be a UUID version 7 in its hyphenated lower-case form, `asked_at` a time in RFC 3339, and `moves` at most four of `answer`, `retry`, `hold` and `drop`, or none (`a-rail-item-is-ordered-by-its-questions-time-ordered-id`).

#### Scenario: A question's id, time and moves

- **WHEN** the test `question_asked_holds_its_id_its_time_and_its_moves` reads `QuestionAsked`'s schema and holds its examples to it
- **THEN** it requires exactly those nine fields, each example passes, an instance whose `id` is a UUID version 4 is refused, one whose `moves` hold `restart` is refused, and one whose `moves` are empty is taken

### Requirement: Version 1 holds a member's move and its answer

Version 1 SHALL hold `MoveMade`, naming the permission `boomdrive.rail.answer`, and `MoveAnswered`, naming `boomdrive.host.report`, each carrying `place` and `lease` (`a-members-move-on-a-places-question-is-an-event-in-flumes-store`).

#### Scenario: The move's events and their permissions

- **WHEN** the test `version_one_holds_each_event_with_its_permission` reads version 1
- **THEN** `MoveMade` names `boomdrive.rail.answer` and requires `id`, `place`, `lease` and `question`, and `MoveAnswered` names `boomdrive.host.report` and requires `id`, `place` and `lease`

### Requirement: MoveMade holds a member's move

`MoveMade` SHALL hold `id`, `place`, `lease`, `question`, `move`, `words`, `by` and `made_at`, and no other field. `id` and `question` SHALL be UUIDs version 7, `move` one of `answer`, `retry`, `hold` and `drop`, `words` 1 to 8,000 characters or null, `by` the member's id in 1 to 200 characters, and `made_at` a time in RFC 3339.

#### Scenario: A member's move

- **WHEN** the test `move_made_holds_a_members_move` reads `MoveMade`'s schema and holds its examples to it
- **THEN** it requires exactly those eight fields, each example passes, and an instance whose words are empty, one whose words are 8,001 characters, one whose move is `resume`, and one whose `by` is empty are each refused

### Requirement: MoveAnswered holds flume's answer to a move

`MoveAnswered` SHALL hold `id`, `place`, `lease`, `done`, `words`, `host` and `at`, and no other field. `id` SHALL be the move's, `done` whether flume did the move, `words` why not in at most 8,000 characters or null, `host` the host's id in at most 200 characters or null, and `at` a time in RFC 3339.

#### Scenario: A move's answer

- **WHEN** the test `move_answered_holds_the_moves_answer` reads `MoveAnswered`'s schema and holds its examples to it
- **THEN** it requires exactly those seven fields, each example passes, an instance whose `done` is `"yes"` is refused, and one that names a `question` is refused
