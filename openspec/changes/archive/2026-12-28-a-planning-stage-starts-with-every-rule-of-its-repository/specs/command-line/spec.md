# Spec Delta

## MODIFIED Requirements

### Requirement: flume prompt shows what a stage's agent would start with

`flume prompt` SHALL ask the sources of the stage's context as a start does and give the standing prompt that holds them, apart from the prompt, in JSON as `standing` and for a person ahead of the prompt. Where a source cannot be asked it SHALL be refused, naming the source, with why. It SHALL keep nothing of what it asked, and a stage that waits SHALL wait as before.

#### Scenario: Both prompts

- **WHEN** the engine scenario "stage context: flume prompt shows it" asks for the prompt of a stage that asks a source, then again while the command fails
- **THEN** the first gives the standing prompt as the stage's agent then gets it, and the second is refused with the command's words

#### Scenario: For a person

- **WHEN** the unit test `the_standing_prompt_in_the_persons_form` forms an answer with a standing prompt and one with none
- **THEN** the first gives `the standing prompt <place>'s <stage> would start with:` and the text ahead of the prompt, and the second the prompt alone
