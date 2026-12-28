# repository-rules Specification

## Purpose
How every rule of a repository reaches the agent of a stage that plans, designs or judges: whole, in its standing prompt, at each start, and what such a stage does while the rules cannot be read.

## Requirements

### Requirement: Only a stage that asks gets its repository's rules

An agent SHALL start with its repository's rules only where its stage's kind declares `repository_rules = true`. For any other stage Flume SHALL run no command for them, SHALL wait on none, and SHALL start the agent as in a repository that names no command (`a-stage-that-plans-designs-or-judges-starts-with-every-rule-of-its-repository`).

#### Scenario: A stage that asks and one that does not

- **WHEN** the engine scenario "repository rules: only a stage that asks gets them" launches a statechart kind whose first and last stage ask and whose middle stage does not, and the command fails while the middle stage starts
- **THEN** the first and the last agent's standing prompts hold the text, the middle agent starts with none, and no command is run for it

#### Scenario: A simple kind's stage

- **WHEN** the engine scenario "repository rules: a simple kind's stage asks" launches a simple kind whose one stage asks
- **THEN** its agent's standing prompt holds the text

### Requirement: The rules stand whole in the standing prompt

The standing prompt SHALL hold the rules byte for byte as the command printed them, ahead of the settings' instructions, with the separator `\n\n---\n\n` between the two and nothing else. Flume SHALL cut nothing, fill no part in the text and add no name, time, number or location to it (`an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order`).

#### Scenario: The text and the instructions

- **WHEN** the engine scenario "repository rules: the text stands whole ahead of the instructions" has the command print 200,000 characters of several lines that hold `{{brief}}` and end with a line break, for a stage whose settings give instructions
- **THEN** the standing prompt is that text, the separator and the instructions, and no word of the text is in the prompt

#### Scenario: Two places alike

- **WHEN** the engine scenario "repository rules: two places start alike" launches two places of one kind with two names and briefs
- **THEN** their agents' standing prompts are equal, and neither holds a place's name, branch or location

#### Scenario: One layer, and none

- **WHEN** the unit test `the_layers_stand_in_their_order` joins a first and a last text, then one alone, then none
- **THEN** the first holds one separator, the second is that text and no more, and the third is no standing prompt

### Requirement: Claude Code gets the rules by the start's own file

The Claude Code profile SHALL write the standing prompt as given to a file of the start's own and name that file by `--append-system-prompt-file`, so no argument holds a newline (`claude-codes-standing-prompt-goes-by-a-file-of-the-starts-own`).

#### Scenario: The file

- **WHEN** the test `the_standing_prompt_goes_whole_by_the_starts_file` gives the profile a standing prompt of several lines beside settings that hold instructions
- **THEN** the file named holds the standing prompt byte for byte, and no argument holds a newline

### Requirement: A program with no standing prompt gets the rules first

An agent whose program has no way to take a standing prompt SHALL get it at the head of the first prompt of its conversation, followed by the same separator. A start that goes on with that conversation SHALL NOT repeat it, and Flume SHALL read no rules for such a start.

#### Scenario: Such a program

- **WHEN** the engine scenario "repository rules: a program with no standing prompt" starts a stage that asks on a program that takes none, and the next start carries its conversation while the command fails
- **THEN** the first prompt begins with the text and the separator, and the second start opens with no text of the rules and no command run

### Requirement: The rules are read at each start

Flume SHALL run the command at each start of an agent of a stage that asks, a retry, a resume and a start that carries a conversation among them, and SHALL use what that run printed. The command SHALL be the one that the default branch names at that start. A session that runs SHALL keep the text that it started with.

#### Scenario: A retry gets the newest

- **WHEN** the engine scenario "repository rules: each start takes the newest" starts a stage, changes the text, and has the caller retry the stage
- **THEN** the first agent's standing prompt holds the first text and the second's the second, and the command ran once for each

#### Scenario: A conversation that goes on

- **WHEN** the engine scenario "repository rules: a resume takes the newest" resumes a hibernated stage after the text changed, on a program that takes a standing prompt
- **THEN** the resumed agent's standing prompt holds the new text

### Requirement: The command runs in the place

Flume SHALL run the command's words through no shell in the place's folder, or in the checkout of the place's own repository where the place holds several checkouts. The command SHALL get the host user's login environment and the stage's drive variables set to the place's drive, and no variable of an account or of Flume's caller. One run SHALL have 30 seconds, after which Flume ends it with its process group.

#### Scenario: Where and with what it runs

- **WHEN** the engine scenario "repository rules: the command runs in the place" starts a stage that asks, with `BOOM_DRIVE` among its drive variables and an account that gives a variable, and then a standing role's stage that asks with two checkouts
- **THEN** the command ran in the first place's folder with `BOOM_DRIVE` set to its drive and without the account's variable, and for the role in the folder of the first checkout

#### Scenario: No shell and a bound

- **WHEN** the test `a_command_of_the_repository_answers_in_its_place` runs a stand-in with a word that holds spaces and `$HOME`, and one past its time
- **THEN** the first gets the word as given and its output is answered whole, and the second is answered as failed with no process of it left

### Requirement: A stage waits while its rules cannot be read

While the rules cannot be read, no agent of the stage SHALL start. The stage SHALL wait, holding no room of the host, its stream or an account, and keeping back no other stage. The rules are not read where the command exits other than 0, cannot run, does not end in time, or prints nothing or no whole UTF-8 text, or where the repository's declaration cannot be read.

#### Scenario: A command that fails

- **WHEN** the engine scenario "repository rules: a stage waits while they cannot be read" launches a stage that asks on a host bounded at one, the command failing with `no store for the drive`, and then launches a fix
- **THEN** the first waits with no agent and no account, status gives those words, and the fix's agent starts

#### Scenario: An empty text

- **WHEN** the engine scenario "repository rules: an empty text is no rules" has the command exit 0 and print only white space
- **THEN** the stage waits, and its reason says that the command printed nothing

#### Scenario: A slow command holds up nothing

- **WHEN** the engine scenario "repository rules: a slow read holds up no other start" holds the command of one stage's start and launches a fix
- **THEN** the fix's agent starts before the command answers

### Requirement: A waiting stage reads the rules again each minute

Flume host SHALL read the rules again at its first settle, 60 seconds or more after the read that failed, that finds room for the stage, and SHALL have such a settle due when the 60 seconds end. It SHALL start the stage once they are read, with the words that it waited with. No caller's act SHALL be needed. After a restart of Flume host the next settle SHALL read them.

#### Scenario: The command answers again

- **WHEN** the engine scenario "repository rules: the stage starts once they are read" has a stage wait with a retry's words, settles 30 seconds after the failed read, mends the command, and settles again 30 seconds later
- **THEN** the first settle runs no command, and the second starts the stage with the text and the retry's words

#### Scenario: A restart

- **WHEN** the engine scenario "repository rules: a restart reads them again" restarts flume host while a stage waits, with the command mended
- **THEN** the next settle starts the stage

#### Scenario: When the next settle is due

- **WHEN** the unit test `a_wait_on_rules_is_due_a_minute_after_its_read` asks 45 seconds after a failed read, and again 75 seconds after it
- **THEN** the first answers 15 seconds, and the second asks for no settle sooner than the usual one

### Requirement: A repository with no command starts with no rules

Where the default branch names no command, a stage that asks SHALL start at once with no rules, and SHALL wait on nothing for them. Flume SHALL guess no command from another tool's files.

#### Scenario: No command

- **WHEN** the engine scenario "repository rules: a repository with no command" launches a stage that asks in a repository with no `[rules]`
- **THEN** its agent starts, no command is run, its standing prompt holds the settings' instructions alone, and its prompt says nothing on rules

### Requirement: The prompt says that a subagent holds no rule

The prompt of a fresh start whose agent got the rules SHALL say, just before the way to stop short, that a subagent gets none of them, and that the agent judges against them itself or names to the subagent each rule that it must apply. No other prompt SHALL say it.

#### Scenario: The words

- **WHEN** the engine scenario "repository rules: the prompt speaks of subagents" starts a stage that asks and one that does not
- **THEN** the first's prompt holds those words once, directly before the way to stop short, and the second's holds none of them
