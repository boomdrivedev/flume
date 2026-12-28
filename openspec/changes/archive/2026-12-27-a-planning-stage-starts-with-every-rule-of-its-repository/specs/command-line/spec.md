# Spec Delta

## ADDED Requirements

### Requirement: flume prompt shows the rules of the repository

For a stage that asks for its repository's rules, `flume prompt` SHALL read them as a start does and give the standing prompt that holds them, apart from the prompt, in JSON as `standing` and for a person ahead of the prompt. Where the rules cannot be read it SHALL be refused with why. It SHALL keep nothing of the read, and a stage that waits SHALL wait as before.

#### Scenario: Both prompts

- **WHEN** the engine scenario "repository rules: flume prompt shows them" asks for the prompt of a stage that asks, then again while the command fails
- **THEN** the first gives the standing prompt as the stage's agent then gets it, and the second is refused with the command's words

#### Scenario: For a person

- **WHEN** the unit test `the_standing_prompt_in_the_persons_form` forms an answer with a standing prompt and one with none
- **THEN** the first gives `the standing prompt <place>'s <stage> would start with:` and the text ahead of the prompt, and the second the prompt alone
