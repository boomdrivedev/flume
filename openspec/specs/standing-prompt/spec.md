# standing-prompt Specification

## Purpose
What an agent starts with ahead of its prompt: the goals, the words of its intent, its stage's standing instructions and its settings' instructions, where each comes from, and how the agent reads its intent again.

## Requirements

### Requirement: The layers stand in one order

An agent's standing prompt SHALL hold the texts of its stage's `context` in the list's order, with its stage's standing instructions and its settings' instructions, each as written, one fixed separator between two and nothing else. A text that nobody gives, or that the stage does not list, SHALL be left out with its separator. An agent with no text SHALL get no standing prompt (`an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order`).

#### Scenario: Four layers

- **WHEN** the unit test `the_layers_stand_in_their_order` joins four texts, one of which ends with a line break and one of which holds `{{brief}}`
- **THEN** the standing prompt is the four as written, in order, with the separator between each two

#### Scenario: Fewer layers

- **WHEN** the same test joins the second and the fourth alone, then one alone, then none
- **THEN** the first holds one separator, the second is that text and no more, and the third is no standing prompt

### Requirement: Agents of one intent and stage get the same bytes

The standing prompts of two agents of one stage and settings, to which each entry of the stage's `context` gives the same text, SHALL be the same, byte for byte, in whatever place, start or account each runs. So a stage that lists the goals and the intent alone starts each agent of one repository and intent alike. Flume SHALL put no name, branch, location, time, number or secret of its own in one (`a-sessions-context-comes-in-layers-from-the-drive-to-the-piece-of-work`).

#### Scenario: Two places of one intent

- **WHEN** the engine scenario "standing prompt: two places of one intent start alike" launches two places of one kind with two names and briefs, the same goals and the same intent's words, and retries the first's stage
- **THEN** the three agents' standing prompts are equal, and none holds a place's name, branch, location or secret

### Requirement: The goals are the launch's, else the repository's

A place's goals SHALL be those its launch gives, else, where its kind lists an entry in a `context`, the text of the file that `[context.goals]` of its repository names, at the head of the default branch, else none. A file of white space alone SHALL give none (`the-goals-and-briefs-are-the-callers-or-the-repositorys-and-never-a-kinds`).

#### Scenario: The launch's goals over the repository's

- **WHEN** the engine scenario "standing prompt: the goals are the launch's, else the repository's" launches one place with goals and one without, in a repository that names goals
- **THEN** the first's agent starts with the launch's alone, and the second's with the repository's

### Requirement: A place keeps the goals that its launch read

A place SHALL keep its goals as read at its launch, and no later stage SHALL read the repository's file again, where the launch found no goals in it too. Goals that a command of that name or a host's source gives SHALL be asked at each fresh start, as each other source is.

#### Scenario: Goals changed after the launch

- **WHEN** the engine scenario "standing prompt: the goals are the launch's, else the repository's" changes the repository's goals and builds the core anew over the same stores before the second place's next stage starts
- **THEN** that stage's agent starts with the goals as the launch read them

#### Scenario: Goals that the launch did not find

- **WHEN** the same scenario launches a place in a repository that names no goals, and one where the goals' file holds white space alone, and the repository names goals before each place's next stage starts
- **THEN** no agent of either place starts with goals

### Requirement: The intent's words are the launch's, else the claims store's

A place that serves a named intent SHALL keep the words that its launch gives for it. Where the launch gives none, it SHALL keep the words that the claims store its repository binds holds for that name, read once as the place is made, and the version of the intent that they are. Where no store is bound, holds the intent or can be read, the launch SHALL go on without them (`an-agent-that-works-for-an-intent-starts-from-it-and-asks-for-it-again`).

#### Scenario: Words from the launch and from the store

- **WHEN** the engine scenario "standing prompt: an intent's words are the launch's, else the store's" launches a place with an intent and its words, and one with the name alone, over a claims store that holds other words for that name
- **THEN** the first's agent starts with the launch's words, and the second's with the store's, whose version the second place keeps

#### Scenario: Words that nobody gives

- **WHEN** the same scenario launches with a name that the store does not hold, then with a store that cannot be read, then in a repository that binds none
- **THEN** each place is made, and its agent's standing prompt has no layer of the intent

#### Scenario: An offer's intent

- **WHEN** the engine scenario "standing prompt: an offered launch reads its intent's words when it is taken" decides an offer that names an intent, then takes it
- **THEN** the decision reads no intent from the store, and the taken place's agent starts with the store's words

### Requirement: Words of an intent need its name

A launch that gives an intent's words and names no intent SHALL be refused before anything is made, naming what is missing. Goals or words of white space alone SHALL count as none. Goals or words that hold the secret of a start SHALL refuse the launch, as a brief does.

#### Scenario: Words with no name

- **WHEN** the engine scenario "standing prompt: a launch whose words cannot stand is refused" launches with an intent's words and no intent, and then with goals that hold a live start's secret
- **THEN** each is refused saying why, and no place, branch or record is made

### Requirement: Standing instructions ask for no part

A launch SHALL be refused, naming the kind, the stage and the part, where the standing instructions of a stage of its kind, or of the kind its fixes run as, ask for a part that Flume fills in a prompt. Flume SHALL fill none in them.

#### Scenario: Standing instructions that ask for the branch

- **WHEN** the engine scenario "standing prompt: standing instructions that ask for a part refuse the launch" launches a simple kind and a statechart kind whose stage's standing instructions hold `{{branch}}`, and one that hold `{{other}}`
- **THEN** the first two are refused naming the stage and `branch`, and the third's agent starts with `{{other}}` as written

### Requirement: Each start and each resume gives the standing prompt

Each start of an agent, a retry's and a resumed session's among them, SHALL give the agent its standing prompt by its program's own way. Where the agent profile has no such way, a fresh agent's first prompt SHALL begin with it. Instructions that settings give for such a program SHALL still be refused.

#### Scenario: A resumed session

- **WHEN** the engine scenario "stage context: a resumed session keeps its texts" resumes a hibernated stage in its own session
- **THEN** the command of the resume carries the same standing prompt as the first start's

#### Scenario: A program with no standing prompt

- **WHEN** the engine scenario "standing prompt: a program with no way to take it gets it first in its prompt" launches a place with goals on a fake agent that passes no instructions
- **THEN** its prompt begins with the goals and the separator, then the stage's prompt, and its command carries no standing prompt

### Requirement: An agent can read its intent again

Flume SHALL give, for a place that serves a named intent, the intent's name, the words the place keeps, or the claims store's where it keeps none, and each claim accepted under it as the store holds them at the asking, by name and version. Words that the store gave SHALL come with their version. Where the claims cannot be given it SHALL give the words and say why. A place that serves no named intent SHALL be refused saying so.

#### Scenario: Asked again

- **WHEN** the engine scenario "standing prompt: an agent asks for its intent again" asks for the intent of a place whose store gives one claim accepted under it
- **THEN** the answer gives the name, the words as launched and that claim with its version

#### Scenario: No store to ask

- **WHEN** the same scenario asks in a repository that binds no claims store, and for a place that serves no named intent
- **THEN** the first gives the words and says that no claims store is bound, and the second is refused

### Requirement: A stage that lists neither goals nor intent starts with neither

An agent SHALL start with the goals and with its intent's words only where its stage's `context` lists each (`a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name`). The place SHALL keep both texts for its other stages.

#### Scenario: Stages that take both, one and none

- **WHEN** the engine scenario "standing prompt: a stage may leave out the goals and the intent" carries a place with goals and an intent's words through four stages, which list both, the intent, the goals and neither
- **THEN** the first's agent starts with both, the second's with the intent's words alone, the third's with the goals alone, and the fourth's with no standing prompt

### Requirement: The prompt says how to read the intent again

The prompt of an agent that starts with its intent's words SHALL say, just before the way to stop short, that an agent unsure what its work is for runs `flume intent` and decides from what it reads. The prompt of any other agent SHALL not say it.

#### Scenario: With and without an intent's words

- **WHEN** the engine scenario "standing prompt: the prompt names flume intent" reads the prompts of a place with its intent's words and of one with none
- **THEN** the first holds that paragraph once, directly before the way to stop short, and the second does not hold `flume intent`

#### Scenario: A stage that does not list the intent

- **WHEN** the engine scenario "standing prompt: a stage may leave out the goals and the intent" reads the prompts of its four stages
- **THEN** those of the stages that list the intent hold that paragraph, and the others do not
