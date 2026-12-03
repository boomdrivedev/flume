## ADDED Requirements

### Requirement: QuestionAsked holds a question's id, its time and its moves

`QuestionAsked` SHALL hold `id`, `place`, `lease`, `question`, `stage`, `words`, `addressee`, `asked_at` and `moves`, and no other field. `id` SHALL be a UUID version 7 in its hyphenated lower-case form, `asked_at` a time in RFC 3339, and `moves` the moves the question takes when asked, at most four of `answer`, `retry`, `hold` and `drop`, or none (`a-rail-item-is-ordered-by-its-questions-time-ordered-id`).

#### Scenario: A question's id, time and moves

- **WHEN** the test `question_asked_holds_its_id_its_time_and_its_moves` reads `QuestionAsked`'s schema and holds its examples to it
- **THEN** it requires exactly those nine fields, each example passes, an instance whose `id` is a UUID version 4 is refused, one whose `moves` hold `restart` is refused, and one whose `moves` are empty is taken

### Requirement: Each later act on a question names it by its id

`QuestionAnswered`, `QuestionHeld`, `QuestionHoldEnded`, `QuestionWordsChanged` and `QuestionMovesChanged` SHALL each name their question by its id, and repeat none of its stage or addressee (`each-event-of-a-place-holds-its-own-facts`). `QuestionHeld` SHALL hold `place`, `lease`, `question`, `words` of 1 to 8,000 characters, `by` and `at`; `QuestionHoldEnded` `place`, `lease`, `question` and `at`; and `QuestionWordsChanged` the question's words now, of 1 to 8,000 characters, and `at`.

#### Scenario: A later event of a question

- **WHEN** the test `a_later_event_of_a_question_names_it_by_its_id` reads the five events' schemas and holds their examples to them
- **THEN** each requires exactly its fields, each example passes, an instance that names its question by a key is refused, one that holds a `stage`, an `addressee` or an `asked_at` is refused, a hold or a change of words whose words are empty, null or 8,001 characters is refused, a hold's end that holds `words` or `by` is refused, and a change of moves that holds `restart` is refused

### Requirement: Version 1 holds a member's move, its answer, and a question's later acts

Version 1 SHALL hold `MoveMade`, naming the permission `boomdrive.rail.answer`, and `MoveAnswered`, `QuestionHeld`, `QuestionHoldEnded`, `QuestionWordsChanged` and `QuestionMovesChanged`, each naming `boomdrive.host.report`, each carrying `place` and `lease` (`a-members-move-on-a-places-question-is-an-event-in-flumes-store`).

#### Scenario: The events and their permissions

- **WHEN** the test `version_one_holds_each_event_with_its_permission` reads version 1
- **THEN** `MoveMade` names `boomdrive.rail.answer` and requires `id`, `place`, `lease` and `question`; `MoveAnswered` names `boomdrive.host.report` and requires `id`, `place` and `lease`; and `QuestionAnswered`, `QuestionHeld`, `QuestionHoldEnded`, `QuestionWordsChanged` and `QuestionMovesChanged` name `boomdrive.host.report` and require `place`, `lease` and `question`

### Requirement: MoveMade holds a member's move

`MoveMade` SHALL hold `id`, `place`, `lease`, `question`, `move`, `words`, `by` and `made_at`, and no other field. `id` and `question` SHALL be UUIDs version 7, `move` one of `answer`, `retry`, `hold` and `drop`, `words` 1 to 8,000 characters or null, `by` the member's id in 1 to 200 characters, and `made_at` a time in RFC 3339.

#### Scenario: A member's move

- **WHEN** the test `move_made_holds_a_members_move` reads `MoveMade`'s schema and holds its examples to it
- **THEN** it requires exactly those eight fields, each example passes, and an instance whose words are empty, one whose words are 8,001 characters, one whose move is `resume`, and one whose `by` is empty are each refused

### Requirement: MoveAnswered holds flume's answer to a move

`MoveAnswered` SHALL hold `id`, `place`, `lease`, `done`, `words`, `host` and `at`, and no other field. `id` SHALL be the move's, `done` whether flume did the move, `words` what flume says of the move in at most 8,000 characters or null, `host` the host's own id for the store's drive in at most 200 characters or null, and `at` a time in RFC 3339.

#### Scenario: A move's answer

- **WHEN** the test `move_answered_holds_the_moves_answer` reads `MoveAnswered`'s schema and holds its examples to it
- **THEN** it requires exactly those seven fields, each example passes, an instance whose `done` is `"yes"` is refused, and one that names a `question` is refused

## MODIFIED Requirements

### Requirement: Version 1 holds a place's events

Version 1 SHALL hold `PlaceLaunched`, `PlaceEnded`, `StageStarted`, `StageEnded`, `QuestionAsked`, `QuestionAnswered`, `QuestionHeld`, `QuestionHoldEnded`, `QuestionWordsChanged` and `QuestionMovesChanged`, each naming the permission `boomdrive.host.report` and carrying `lease`, a launch's id with a lease's number of at least 1, or null. Each but `StageEnded` SHALL carry `place`, a place's id of 32 hexadecimal digits. `StageEnded` SHALL name its run by `run_id`.

#### Scenario: A place's events and their permission

- **WHEN** the test `version_one_holds_each_event_with_its_permission` reads version 1
- **THEN** each of the ten events is there, each names `boomdrive.host.report` and requires `lease`, each but `StageEnded` requires `place`, `StageEnded` requires `run_id`, and none of `PlacePhaseChanged`, `PlaceRemoved`, `StageChanged` and `EndRecorded` is there
