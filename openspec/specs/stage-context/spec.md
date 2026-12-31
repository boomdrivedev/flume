# stage-context Specification

## Purpose
What an agent starts with ahead of its prompt: the ordered list that its stage gives as `context`, where the text of each entry comes from, and what a stage does while a source cannot be asked.

## Requirements

### Requirement: An agent starts with the texts of its stage's list and no other

The texts that an agent starts with beside its instructions SHALL be those of the entries of its stage's `context`, each byte for byte as its source gives it: Flume SHALL cut nothing and fill no part in one. They SHALL stand as "The layers stand in one order" says, and the separator there SHALL be `\n\n---\n\n`. Flume SHALL decide nothing by the name of a kind, a stage, a tool or a source (`a-launched-session-starts-with-what-its-stage-its-repository-and-its-work-name`).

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

### Requirement: The instructions stand where the list places them

The stage's standing instructions and its settings' instructions SHALL stand, in that order, where the list names `instructions`, and after every text of the list where it does not (`an-agents-standing-prompt-holds-the-goals-intent-standing-instructions-and-settings-in-that-order`).

#### Scenario: Placed, and not

- **WHEN** the engine scenario "stage context: the entry instructions places them" starts a stage that lists the goals, `instructions` and the brief, and one that lists the goals and the brief alone, each with both instructions
- **THEN** the first's stand between the goals and the brief, and the second's after the brief

### Requirement: A name is a text of the launch or a source

`goals`, `intent` and `brief` SHALL be the texts that the place keeps from its launch under those names. Where it keeps none, and for any other name, the entry SHALL be the source of that name, `[context.<name>]`: a file, or a command. A source of the repository SHALL stand over the host's of the same name (`the-goals-and-briefs-are-the-callers-or-the-repositorys-and-never-a-kinds`).

#### Scenario: Which gives an entry

- **WHEN** the engine scenario "stage context: the launch stands over the repository and it over the host" starts a stage that lists `goals` and `style` where the host alone names `style`, then where the repository names both, with the launch's goals and without
- **THEN** the launch's goals stand over the repository's, and the repository's `style` over the host's

### Requirement: A source's command gets the entry and the work's rules

An entry that is a table SHALL ask the source that its `from` names. Flume SHALL hand the source's command, on its standard input, one JSON object: `entry`, the entry as the kind gives it, and `rules`, the names that "The names of the work's rules go to each source" says. It SHALL read no word of the entry but `from`.

#### Scenario: What a command reads

- **WHEN** the engine scenario "stage context: a source gets its entry and the work's rules" starts a stage with two tables and a name that ask one command, one table with a word that flume does not know, in a place launched with two rules
- **THEN** the command runs once for each entry, in order, and each reads its entry as written and both rules

### Requirement: A source's command runs in the place

Flume SHALL run a source's command through no shell in the place's folder, or in the checkout of the place's own repository where the place holds several checkouts. It SHALL get the host user's login environment and the stage's drive variables set to the place's drive, and no variable of an account or of Flume's caller. One run SHALL have 30 seconds, after which Flume ends it with its process group (`flume-runs-in-a-place-only-its-readiness-teardown-agents-and-commands`).

#### Scenario: Where and with what it runs

- **WHEN** the engine scenario "stage context: a command runs in the place" starts a stage with `BOOM_DRIVE` among its drive variables and an account that gives a variable, and then a standing role's stage with two checkouts
- **THEN** the command ran in the first place's folder with `BOOM_DRIVE` set to its drive and without the account's variable, and for the role in the folder of the first checkout

### Requirement: The sources are read at the head of the default branch

A repository's `[context.<name>]`, its command's words and its file's text SHALL be read at the head of the default branch, and never from the place.

#### Scenario: Another branch's sources

- **WHEN** the tests `a_repositorys_file_of_context_is_read_at_its_default_branch` and `a_repositorys_sources_of_context_are_read` read a repository whose other branch gives another file's text and another command
- **THEN** each gives the default branch's

#### Scenario: A worktree on another branch

- **WHEN** the test `a_repositorys_context_is_read_at_its_default_branch_from_each_worktree` reads a repository with no remote by its own folder and by the folder of a worktree whose branch holds another goals file, another command and another binding
- **THEN** both reads give the default branch's

#### Scenario: A clone on another branch

- **WHEN** the same test reads a clone that has that other branch checked out itself, while `origin/HEAD` names `origin/main`
- **THEN** it reads what `origin`'s `main` holds

### Requirement: A stage waits while a source cannot be asked

While a source that its list asks cannot be asked, no agent of the stage SHALL start. The stage SHALL wait, holding no room of the host, its stream or an account, and keeping back no other stage. A source cannot be asked where its command exits other than 0, cannot run, does not end in time or prints no whole UTF-8 text, or where the default branch's sources cannot be read. A launch of a kind that lists an entry SHALL be refused where the sources cannot be read.

#### Scenario: A source that fails

- **WHEN** the engine scenario "stage context: a source that fails and comes back" launches a stage on a host bounded at one, the command failing with `no store for the drive`, and then launches a fix that asks no source
- **THEN** the first waits with no agent and no account, status gives those words, and the fix's agent starts

### Requirement: An unread source has the place wait on its caller

While a source of its context cannot be read, the stage SHALL wait on the place's caller for a retry, `why` `context`, and on no room (`each-wait-names-whom-or-what-it-waits-on`). The wait's words SHALL name the source, the file that sets it, the program by its full path and its own last words, and say that flume asks again by itself. The caller SHALL get one notice of it, the wait's stall. The wait SHALL end once each source answers. The drive's store SHALL hold it with its words.

#### Scenario: Whom the stage waits on

- **WHEN** the engine scenario "stage context: a source that cannot be read waits on the caller, told once" has a stage's source fail, restarts flume host, and settles each minute for twelve minutes before the source answers
- **THEN** status gives the place waiting on its caller for a retry of the stage for `context` with those words, before and after the restart, its line names no room, the caller gets one notice, and the wait is over once the agent starts

#### Scenario: An unread source that stays silent

- **WHEN** the engine scenario "stage context: a source that is asked again and stays silent leaves the place waiting on its caller, and status says both" has a source fail, and holds its next answer a minute after
- **THEN** the place still waits on its caller for `context`, and the stage's wait and the queue's reason each give why the source could not be read and since when it has not answered

#### Scenario: The program that failed

- **WHEN** the test `a_command_of_the_repository_answers_in_its_place` runs a failing command by its name alone, and one that no folder of the `PATH` holds
- **THEN** the first's words begin with the full path of the file that the name finds and hold its last words, and the second's say that no folder holds it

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

### Requirement: Each waiting stage asks its source for itself

Where several stages wait on one source, Flume host SHALL ask it for each of them, each by its own 60 seconds, and SHALL give no stage another's answer or failure. The command runs in each place's own folder, under that place's drive, with the stage's entry and the rules that its launch named, so its answer can differ by stage and by place.

#### Scenario: Three stages wait on one source

- **WHEN** the engine scenario "stage context: each waiting stage asks its source for itself" has the stages of three places of one repository, each launched with a rule of its own, wait on one failing source, and settles 30 seconds and a minute after
- **THEN** the first settle runs no command, and the second runs one for each place, in its folder and with its rule

### Requirement: What could mend a source has it asked at once

A stage that waits on a source SHALL have it asked again before its 60 seconds end, at the seats' next wake, where the sources of its repository or its host read other than at the ask that failed, or a message came for the place. A retry SHALL ask at once. No other settle SHALL ask it before then.

#### Scenario: What could mend a source

- **WHEN** the engine scenario "stage context: what could mend a source asks it at once" settles five times in five seconds, then names another command for the source, then sends the place a message, then retries it, settling as often after each
- **THEN** each of the four gives one ask and no more, and a retry with words once the source answers starts the agent with them

#### Scenario: Only the stages that it could mend

- **WHEN** the unit test `a_source_is_due_at_once_where_something_could_mend_it` changes the sources of one of two repositories, and has a message come for a place of the other
- **THEN** the change has the first alone asked again, and the message the second

### Requirement: An entry that nobody gives is left out and named

An entry whose text the launch does not give and whose source nobody names, or whose command exits 0 and prints white space alone, SHALL be left out, and the start SHALL go on. The launch's answer and status SHALL name each entry that nobody gives, and status each that was left out of a start, with why.

#### Scenario: An entry that nobody gives

- **WHEN** the engine scenario "stage context: an entry that nobody gives" launches a stage that lists the goals, a table and the brief with a brief alone, in a repository that names no source, and then has a source print white space
- **THEN** the first agent starts with the brief alone, the launch's answer and status name the other two, and the second starts without the entry, which status says

### Requirement: A list that cannot stand refuses the launch

A launch SHALL be refused before anything is made, naming the kind, the stage and the entry, where a stage of its kind lists one entry twice, or lists a name that is none of `goals`, `intent`, `brief` and `instructions` and that no source has. It SHALL be refused too where the prompt of a stage with a list asks for `{{brief}}`. Two tables that differ in a word SHALL be two entries.

#### Scenario: A misspelt list

- **WHEN** the engine scenario "stage context: a list that cannot stand refuses the launch" launches with the brief listed twice, one table listed twice, the name `goal`, and a list beside a prompt that holds `{{brief}}`
- **THEN** each launch is refused saying which, no place is made and no command is run

### Requirement: A session keeps the texts that it started with

Each fresh start SHALL ask its sources anew, but for the repository's file of goals, as "A place keeps the goals that its launch read" says. A start that goes on with a session SHALL give the session the texts that it started with, asking no source, after a restart of Flume host too. Flume SHALL give a session nothing again once it compacts.

#### Scenario: A retry

- **WHEN** the engine scenario "stage context: each fresh start asks again" starts a stage, changes what the command prints, and has the caller retry the stage
- **THEN** the first agent holds the first text and the second the second, and the command ran once for each

#### Scenario: A resumed session

- **WHEN** the engine scenario "stage context: a resumed session keeps its texts" hibernates a stage, restarts flume host and resumes the stage while the command fails
- **THEN** the resumed agent's standing prompt holds the first text, and the command ran once

### Requirement: A program with no standing prompt gets the texts first

An agent whose program has no way to take a standing prompt SHALL get it at the head of the first prompt of its conversation, followed by the layers' separator. A start that goes on with that conversation SHALL NOT repeat it. Status SHALL give for that start the entries that the conversation began with.

#### Scenario: Such a program

- **WHEN** the engine scenario "stage context: a program with no standing prompt" starts a stage on a program that takes none, and the next start carries its conversation while the command fails
- **THEN** the first prompt begins with the text and the separator, the second start opens with no such text and no command run, and status gives for it the entry that it gave for the first

#### Scenario: Goals on such a program

- **WHEN** the engine scenario "standing prompt: a program with no way to take it gets it first in its prompt" launches a place with goals on a fake agent that passes no instructions
- **THEN** its prompt begins with the goals and the separator, then the stage's prompt, and its command carries no standing prompt

### Requirement: Claude Code gets the texts by the start's own file

The Claude Code profile SHALL write the standing prompt as given to a file of the start's own and name that file by `--append-system-prompt-file`, so no argument holds a newline (`claude-codes-standing-prompt-goes-by-a-file-of-the-starts-own`). It SHALL pass `--exclude-dynamic-system-prompt-sections` at each start, so that what Claude Code says of the machine and the folder stands after the standing prompt, and two starts of one stage share their first tokens.

#### Scenario: The file and the option

- **WHEN** the tests of the Claude Code profile give it a standing prompt of several lines beside settings that hold instructions
- **THEN** the file named holds the standing prompt byte for byte, no argument holds a newline, and the option stands among the arguments

#### Scenario: A person's own instruction file

- **WHEN** the test `the_persons_file_comes_whole` starts a session held to its list under an account whose home has a `CLAUDE.md`, with a standing prompt
- **THEN** the file named holds that file's text once, the separator, and then the standing prompt byte for byte
