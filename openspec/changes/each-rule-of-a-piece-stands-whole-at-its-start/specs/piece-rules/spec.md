# Spec Delta

## Purpose

The rules that a launch names for its work: how the full text of each reaches the agent of a stage that asks for them at each start, and what such a stage does while one cannot be read.

## ADDED Requirements

### Requirement: A stage asks for the rules of the work

Only a stage whose kind declares `work_rules = true` SHALL get the rules that the launch named. A stage that does not SHALL start as it does in a place with no rule: its prompt holds no word of them, no command is run for it, and it never waits on one (`a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name`).

#### Scenario: A change's proposal and its verify hold them, and its apply does not

- **WHEN** the engine scenario "piece rules: only a stage that asks gets them" launches a place with two rules, of a kind whose first and last stage ask and whose middle stage does not, and the command fails while the middle stage starts
- **THEN** the first stage's prompt holds both rules whole after the brief, the middle stage starts with no word on rules and no command run for it, and the last, whose prompt has no brief, starts with both rules whole

#### Scenario: A statechart's stages

- **WHEN** the engine scenario "piece rules: a statechart's stage asks" launches a place with a rule, of a statechart kind whose first stage asks and whose second does not
- **THEN** the first stage's agent holds the rule whole, and the second's prompt holds no word on rules

### Requirement: Each rule of the work stands whole after the brief

The prompt of each fresh start of an agent of a stage that asks for them SHALL hold the text of each rule that the launch named, in the launch's order, directly after the brief. Each text SHALL stand byte for byte as the repository's command printed it, under a line that names the rule and its version. Where the stage's prompt does not ask for the brief, the rules SHALL stand before the prompt's first word (`a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name`).

#### Scenario: Two rules after the brief

- **WHEN** the engine scenario "piece rules: each text stands whole after the brief" launches a fix with a brief and the rules `b-rule@2` and `a-rule@1`, whose texts hold several lines, `{{words}}` and no last line break
- **THEN** the code agent's prompt holds the brief, then `b-rule@2` with its text, then `a-rule@1` with its text, each byte for byte, and then what the stage's prompt holds after the brief

#### Scenario: A stage that does not ask for the brief

- **WHEN** the engine scenario "piece rules: a stage with no brief starts with them" starts a stage that asks for them and whose prompt has no `{{brief}}`, in a place whose launch named a rule
- **THEN** its prompt starts with the rules, and the whole of the stage's own prompt follows

#### Scenario: A launch that names none

- **WHEN** the engine scenario "piece rules: a launch with none starts as before" launches a fix with a brief and no rule
- **THEN** its prompt holds no word on rules, and no command is run in the place

### Requirement: The rules are read at each fresh start

Flume SHALL run the repository's command for one rule in the place, once for each rule, at each fresh start of an agent of a stage that asks for them, with the rule's `<name>@<version>` as its last word. The command SHALL be the one that the default branch names at that start. A start that goes on with its agent's conversation, and a command stage's run, SHALL read none.

#### Scenario: A retry reads them again

- **WHEN** the engine scenario "piece rules: each fresh start reads them again" starts a code stage, the command's text for the rule then changes, and the caller retries the stage
- **THEN** the second agent's prompt holds the new text and not the first, and the command ran once for each start

#### Scenario: A conversation that goes on

- **WHEN** the engine scenario "piece rules: a carried start reads none" has an agent stop at its account's usage limit, and the next start carries its conversation while the command fails
- **THEN** the start opens, its prompt holds no rule, and the command is not run for it

### Requirement: A stage waits while a rule cannot be read

Where one rule of a fresh start that asks for them cannot be read, no agent SHALL start and the stage SHALL wait, holding no room of the host, its stream or an account and keeping back no other stage. A rule is not read where the command exits other than 0, prints nothing or no whole UTF-8 text, or does not end in 30 seconds, or where the default branch names no command. No prompt SHALL go out with a rule missing or cut.

#### Scenario: A rule that fails

- **WHEN** the engine scenario "piece rules: a stage waits while one cannot be read" launches a fix with two rules on a host bounded at one, the command failing for the second with `no claim has the name b-rule`, and then launches another fix with no rule
- **THEN** the first fix's code stage waits with no agent, status gives the rule `b-rule@2` and those words, and the second fix's code stage starts

#### Scenario: A command that prints nothing

- **WHEN** the engine scenario "piece rules: an empty text is no rule" has the command exit 0 and print only white space
- **THEN** the stage waits, and its reason says that the command printed nothing for the rule

### Requirement: A stage that waits on a rule starts by itself

Flume SHALL read the rules again at the first settle of the host that finds room for the stage a minute or more after a read that failed, and SHALL start the stage once each rule is read, with the words that it waited with. It SHALL NOT read them sooner. A read SHALL hold no lock that another place's start waits on.

#### Scenario: The rule can be read again

- **WHEN** the engine scenario "piece rules: the stage starts once each is read" settles the host 30 seconds after a failed read, then has the command answer and settles again at 60 seconds
- **THEN** the first settle runs no command, and the second starts one agent, whose prompt holds each rule whole

#### Scenario: Another place starts while a rule is read

- **WHEN** the engine scenario "piece rules: a slow read holds up no other start" launches a fix whose rule's command has not answered yet, and another fix with no rule on a host with room for two
- **THEN** the second fix's agent opens before the command answers, and the first's opens once it does

#### Scenario: flume host starts again

- **WHEN** the engine scenario "piece rules: a restart reads them again" builds the core anew over the same stores while a stage waits on a rule that can now be read, and settles
- **THEN** the stage starts, and its prompt holds the rule whole

### Requirement: flume prompt shows the rules

`flume prompt` SHALL read the rules as a fresh start would and give the prompt of a stage that asks for them with each text in its place, starting and writing nothing. Where a rule cannot be read, it SHALL be refused, naming the rule and why.

#### Scenario: The prompt of a place with rules

- **WHEN** the engine scenario "piece rules: flume prompt shows them" asks for the prompt of a stage that asks for the rules, of a place whose launch named one, then again while the command fails
- **THEN** the first answer holds the rule's text after the brief, the second is refused naming the rule with the command's words, and no event is written by either
