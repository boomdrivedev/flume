# Spec Delta

## ADDED Requirements

### Requirement: A start goes on from a word written while flume host was silent

Where an agent said that it is up while flume host was slow or away, flume host SHALL read that word at its next look at the place, within its watch's bound once it answers again. It SHALL move the start on with no act of a caller, and SHALL NOT wait for the stage's limit (`flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`, `flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: flume host is silent for longer than the hook may take

- **WHEN** a fix's code agent starts while flume host answers nothing, its SessionStart and UserPromptSubmit hooks run, and flume host answers again only after more than the 20 seconds that Claude Code gives each hook
- **THEN** the code stage reads begun within a few of the watch's bounds, with no settle, retry or other act asked and nothing said by the agent again

#### Scenario: flume host is away

- **WHEN** a fix's code agent starts while no flume host runs, its SessionStart hook runs, and flume host is then started
- **THEN** the code stage reads started within a few of the watch's bounds, with no act asked, and it is not closed never begun

#### Scenario: The prompt is typed once the word is read

- **WHEN** a fix's fake agent waits at its empty prompt with no started word through a settle, its word is then written, and the host is settled at its watch's bound
- **THEN** the first settle sends nothing, the next sends the prompt once, and the stage reads begun once the prompt is received
