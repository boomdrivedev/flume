# Spec Delta

## ADDED Requirements

### Requirement: A person asks back

`flume retry <place> <stage> --ask-back --words "<words>"` SHALL end the open question of a stop-short under its id and give the words to the agent's session as a message. The words SHALL say that nothing was answered, give the question's id and ask for the same set again with a reply. It SHALL record a `QuestionAskedBack` and no answer (`a-question-has-one-form-in-each-store-and-on-each-page`).

#### Scenario: Asked back

- **WHEN** the scenario `question moves: a person asks back` has conclude stop short with a set, and ada asks back "what does the second one cost"
- **THEN** conclude's session resumes with those words and the question's id, the store holds one `QuestionAskedBack` and no answer, and the question takes no move

#### Scenario: What was picked

- **WHEN** the same command gives `--picked` with one option of the set, and in another run an option that the set does not have
- **THEN** the event holds what was picked, and the second is refused naming the option, the question standing

#### Scenario: A question of flume's own

- **WHEN** a person asks back on the question of a stage that flume ended short itself
- **THEN** it is refused, since no agent asked anything

### Requirement: Asking back is no answer to count from

What a stage made SHALL count from the ask or the answer before the question that was asked back.

#### Scenario: Proposed before it was asked back

- **WHEN** the scenario `question moves: asking back moves no count` has draft propose `a@1`, stop short, be asked back, and go quiet with nothing more
- **THEN** `a@1` counts, and draft waits on its round

### Requirement: A set asked again names the question before it

A set MAY hold `replies` and `follows`, both or neither. flume SHALL refuse to ask a set that holds one alone, or whose `follows` names no question of the place that was asked back, naming what to mend. Status SHALL give the replies with the question.

#### Scenario: Asked again with a reply

- **WHEN** the scenario `question moves: a set is asked again` has conclude, asked back, ask the set again with a reply and the id of the question before
- **THEN** the new question stands under an id of its own, with the reply and the id, and takes `answer`

#### Scenario: A question that nobody asked back

- **WHEN** a set names in `follows` a question that was answered
- **THEN** the ask is refused, naming `follows`

### Requirement: flume does each move of version 10

flume host SHALL do each `v10.MoveMade` with no answer as it does one of version 1, and answer it by `v1.MoveAnswered`. An `ask` SHALL ask back in the member's name, with what they had picked. A question SHALL take `ask` only where an agent asked it (`flume-host-does-a-members-move-once-while-its-question-takes-it`).

#### Scenario: Each move

- **WHEN** the scenario `question moves: each move of version 10` makes an answer, a retry, a drop and an ask, each on a question that takes it, and reads them twice
- **THEN** each is done once and answered done, and the ask leaves a `QuestionAskedBack` by the member with what was picked

#### Scenario: No agent asked

- **WHEN** a member asks back on a decision, on a wait, or on a stage that flume ended short in its own words
- **THEN** the question's moves hold no `ask`, and the move is answered not done

### Requirement: An answer holds steps and files

An answer MAY give, for a part that is answered by steps, each step that is done and the one that failed with words, and for any part one to four files. flume SHALL refuse a step that the part does not have, one that stands twice, a failed step without words, and more than four files in one answer. The agent's text SHALL say of each step whether it is done, what failed with the words, and each file with its name, type and digest.

#### Scenario: A step that failed

- **WHEN** the test `an_answer_with_steps_and_files_reads_as_text` answers a part of three steps with the first done, the second failed with "It prints nothing." and one picture
- **THEN** the text names the first as done, the second as failed with those words, the third as not done, and the picture by its name

### Requirement: New words go along with a move

The new words that a move carries SHALL reach the agent after the answer or the ask, each with its signal. A move that no agent would hear of, a retry, a drop or an answer to a decision, SHALL be answered not done where it carries any.

#### Scenario: With an answer

- **WHEN** the scenario `question moves: new words go along` answers a question with the words of one signal, and in another run drops the place with them
- **THEN** the agent gets the answer and then the words with their signal, and the drop is answered not done and the place goes on
