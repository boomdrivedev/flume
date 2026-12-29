# Spec Delta

## ADDED Requirements

### Requirement: launch takes goals and an intent's words

`flume launch` SHALL take `--goals <text>` or `--goals-file <file>`, and `--intent-brief <text>` or `--intent-brief-file <file>`, each text passed to the core as given and each file read once, at the launch. A text beside its file SHALL be refused. The `launch` tool over MCP SHALL take `goals` and `intent_brief`, as text. The help SHALL say that the goals are the repository's where none are given.

#### Scenario: Goals and words on the command line

- **WHEN** the unit test `launch_passes_its_goals_and_its_intents_words` parses a launch with both texts, one with both files, one with neither, and one with `--goals` beside `--goals-file`
- **THEN** the core is given the texts, the files' texts and none, and the last is refused

#### Scenario: A file that cannot be read

- **WHEN** the same test parses `--goals-file` and `--intent-brief-file` naming no file
- **THEN** each is refused, naming the goals or the intent's words and the file

#### Scenario: Goals and words over MCP

- **WHEN** the unit test `the_launch_tools_input_takes_goals_and_an_intents_words` calls the `launch` tool with `goals` and `intent_brief`
- **THEN** its input takes both, and the tool turns them into `--goals` and `--intent-brief`

### Requirement: intent gives a place's intent

`flume intent [<place>]` SHALL print the intent of the place named, else of the place that `FLUME_PLACE` names: its name, its words and the claims accepted under it. With `--json` it SHALL print the answer as JSON. With neither place it SHALL be refused, saying so. It SHALL change nothing.

#### Scenario: From an agent's own shell

- **WHEN** the end-to-end test `an_agent_reads_its_intent_again` launches a place with an intent and its words, and runs `flume intent` with the place's `FLUME_PLACE`, then with no such variable
- **THEN** the first prints the name and the words as launched, and the second is refused naming `FLUME_PLACE`

### Requirement: prompt gives the standing prompt

`flume prompt` SHALL give the standing prompt that the stage's agent would start with, apart from the prompt, and none where there is none.

#### Scenario: Both prompts

- **WHEN** the engine scenario "standing prompt: flume prompt gives both" asks for the prompt of a stage whose place has goals, and of one with no layer
- **THEN** the first gives the standing prompt byte for byte as the agent then gets it, and the second gives none
