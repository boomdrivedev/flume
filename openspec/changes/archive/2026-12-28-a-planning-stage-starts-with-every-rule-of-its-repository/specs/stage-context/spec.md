# Spec Delta

## MODIFIED Requirements

### Requirement: An agent starts with its stage's list and nothing else

An agent's standing prompt SHALL hold the text of each entry of its stage's `context`, in the list's order, each byte for byte as its source gives it, with the separator `\n\n---\n\n` between two and nothing else. Flume SHALL cut nothing, fill no part in a text and add no name, time, number or location. Flume SHALL decide nothing by the name of a kind, a stage, a tool or a source (`a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name`).

#### Scenario: The lists of the family's kinds

- **WHEN** the engine scenario "stage context: each list of the family's kinds, read whole" launches a kind with each list that a kind of the family gives, with goals, an intent's words, a brief and a rule, over a stand-in command
- **THEN** each agent's standing prompt is exactly its list's texts in order, and that of the empty list is none

#### Scenario: A long text

- **WHEN** the engine scenario "stage context: a long text stands byte for byte" has the command print 200,000 characters that hold `{{brief}}` and end with a line break
- **THEN** the standing prompt is that text

### Requirement: A stage with an empty list, or with none, is given no text

The agent of a stage whose list is empty, or that gives none, SHALL start with its instructions, its prompt and the repository's own instructions alone. No command SHALL be run for it, and it SHALL wait on none.

#### Scenario: No list

- **WHEN** the engine scenario "stage context: no list gives what an empty one does" launches a kind whose stage gives no list, with goals, an intent and a brief
- **THEN** its agent starts with no standing prompt and no command is run

#### Scenario: Each stage has its own

- **WHEN** the engine scenario "stage context: each stage of a statechart gets its own list" carries a place through three stages, the middle one's list empty, and the command fails while the middle one starts
- **THEN** the first and the last start with their own lists' texts, and the middle one starts with none and runs no command

### Requirement: A source's command runs in the place

Flume SHALL run a source's command through no shell in the place's folder, or in the checkout of the place's own repository where the place holds several checkouts. It SHALL get the host user's login environment and the stage's drive variables set to the place's drive, and no variable of an account or of Flume's caller. One run SHALL have 30 seconds, after which Flume ends it with its process group (`flume-runs-in-a-place-only-its-readiness-teardown-agents-and-commands`).

#### Scenario: Where and with what it runs

- **WHEN** the engine scenario "stage context: a command runs in the place" starts a stage with `BOOM_DRIVE` among its drive variables and an account that gives a variable, and then a standing role's stage with two checkouts
- **THEN** the command ran in the first place's folder with `BOOM_DRIVE` set to its drive and without the account's variable, and for the role in the folder of the first checkout

### Requirement: A stage waits while a source cannot be asked

While a source that its list asks cannot be asked, no agent of the stage SHALL start. The stage SHALL wait, holding no room of the host, its stream or an account, and keeping back no other stage. A source cannot be asked where its command exits other than 0, cannot run, does not end in time or prints no whole UTF-8 text, or where the default branch's sources cannot be read. A launch of a kind that lists an entry SHALL be refused where the sources cannot be read.

#### Scenario: A source that fails

- **WHEN** the engine scenario "stage context: a source that fails and comes back" launches a stage on a host bounded at one, the command failing with `no store for the drive`, and then launches a fix that asks no source
- **THEN** the first waits with no agent and no account, status gives those words, and the fix's agent starts

#### Scenario: Sources that cannot be read

- **WHEN** the engine scenario "stage context: sources that cannot be read hold a stage that lists one" retries a stage that lists an entry once the default branch's `[context.boom]` cannot be read, and launches a kind with an empty list
- **THEN** the first waits naming the key, and the second starts

#### Scenario: A slow command holds up nothing

- **WHEN** the engine scenario "stage context: a slow command holds up no other start" holds the command of one stage's start and launches a fix
- **THEN** the fix's agent starts before the command answers

### Requirement: A waiting stage asks again each minute

Flume host SHALL ask again as the seats first wake with room for the stage, 60 seconds or more after the ask that failed, and its clock SHALL wake them when the 60 seconds end. It SHALL start the stage once each source has answered, with the words that it waited with, and with no caller's act. After a restart of Flume host the seats' first wake SHALL ask.

#### Scenario: The source answers again

- **WHEN** the engine scenario "stage context: a source that fails and comes back" settles 30 seconds after the failed ask, then at 60, then once the command is mended, and has a retry with words wait and start the same way
- **THEN** the first settle runs no command, the second runs it and the stage still waits, the third starts the stage with the text, and the retry's prompt holds its words

#### Scenario: A restart

- **WHEN** the engine scenario "stage context: a restart asks again" restarts flume host while a stage waits, with the command mended
- **THEN** the next settle starts the stage

#### Scenario: When the source is asked again

- **WHEN** the unit test `a_wait_on_a_source_is_due_a_minute_after_its_read` asks 45 seconds after a failed ask, and again 75 seconds after it
- **THEN** the first answers 15 seconds, and the second rings the clock at once, and only once

### Requirement: An entry that nobody gives is left out and named

An entry whose text the launch does not give and whose source nobody names, or whose command exits 0 and prints white space alone, SHALL be left out with its separator, and the start SHALL go on. The launch's answer and status SHALL name each entry that nobody gives, and status each that was left out of a start, with why.

#### Scenario: An entry that nobody gives

- **WHEN** the engine scenario "stage context: an entry that nobody gives" launches a stage that lists the goals, a table and the brief with a brief alone, in a repository that names no source, and then has a source print white space
- **THEN** the first agent starts with the brief alone, the launch's answer and status name the other two, and the second starts without the entry, which status says

### Requirement: A session keeps the texts that it started with

Each fresh start SHALL ask its sources anew. A start that goes on with a session SHALL give the session the texts that it started with, asking no source, after a restart of Flume host too. Flume SHALL give a session nothing again once it compacts.

#### Scenario: A retry

- **WHEN** the engine scenario "stage context: each fresh start asks again" starts a stage, changes what the command prints, and has the caller retry the stage
- **THEN** the first agent holds the first text and the second the second, and the command ran once for each

#### Scenario: A resumed session

- **WHEN** the engine scenario "stage context: a resumed session keeps its texts" hibernates a stage, restarts flume host and resumes the stage while the command fails
- **THEN** the resumed agent's standing prompt holds the first text, and the command ran once

### Requirement: A program with no standing prompt gets the texts first

An agent whose program has no way to take a standing prompt SHALL get it at the head of the first prompt of its conversation, followed by the same separator. A start that goes on with that conversation SHALL NOT repeat it. Status SHALL give for that start the entries that the conversation began with.

#### Scenario: Such a program

- **WHEN** the engine scenario "stage context: a program with no standing prompt" starts a stage on a program that takes none, and the next start carries its conversation while the command fails
- **THEN** the first prompt begins with the text and the separator, the second start opens with no such text and no command run, and status gives for it the entry that it gave for the first

### Requirement: Claude Code gets the texts by the start's own file

The Claude Code profile SHALL write the standing prompt as given to a file of the start's own and name that file by `--append-system-prompt-file`, so no argument holds a newline (`claude-codes-standing-prompt-goes-by-a-file-of-the-starts-own`). It SHALL pass `--exclude-dynamic-system-prompt-sections` at each start, so that what Claude Code says of the machine and the folder stands after the standing prompt, and two starts of one stage share their first tokens.

#### Scenario: The file and the option

- **WHEN** the tests of the Claude Code profile give it a standing prompt of several lines beside settings that hold instructions
- **THEN** the file named holds the standing prompt byte for byte, no argument holds a newline, and the option stands among the arguments

#### Scenario: A person's own instruction file

- **WHEN** the test `the_persons_file_comes_whole` starts a session held to its list under an account whose home has a `CLAUDE.md`, with a standing prompt
- **THEN** the file named holds that file's text once, the separator, and then the standing prompt byte for byte
