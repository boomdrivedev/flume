# seam-contracts Specification

## Purpose
The seven seams of Part B as one interface each, with the types they
pass, so every profile of Part C codes against them and the core reaches
no tool but through them (core.1, core.2).

## Requirements

### Requirement: One interface per seam

There SHALL be exactly one interface for each of the ten seams of
Part B: the place (78 to 83), the kinds (84, 85), the change (86, 87,
127), the agent (88 to 93, 115, 116, 121, 134, 135), the terminal (94
to 98, 122, 136 to 139, 187), the merge queue (99, 101, 117, 125, 126,
133), the store (102 to 104, 128), the window (188, 189), the drive
store and the host's fetcher. Each SHALL offer the operations its
section names and no operation of the core's, and no interface SHALL
name a tool.

#### Scenario: Each seam's operations

- **WHEN** each seam's scenarios run against its fake
- **THEN** each operation its section of Part B names is exercised, and each scenario cites the clause of its operation

#### Scenario: No tool named outside a profile

- **WHEN** the seams', core's, fakes', suite's and commands' sources are searched for `wt`, `worktrunk`, `openspec`, `claude`, `herdr`, `sluice`, `ghostty` and `osascript` as words
- **THEN** none is found outside a `profiles` directory

### Requirement: The merge queue's submit holds no wait

The merge queue's submit SHALL answer once the merge queue holds the
submission, with no wait on its verdict, and its inbox SHALL give each
pending outcome of the place with the submission it decides, again at
every inbox until the place confirms it by the key it gives, and never
after; a merge queue that keeps nothing to confirm SHALL give no key and
each outcome once (117, 133).

#### Scenario: Submit holds no wait

- **WHEN** the fake merge queue holds a submission undecided
- **THEN** submit answers with the submission at once, and once it is decided an inbox gives its outcome with that submission, again until the place confirms it by its key, and then nothing (117, 133)

### Requirement: What the agent and terminal seams read

The agent seam SHALL say whether the agent has said it started under its
start's identity (135); the terminal seam SHALL name the session a
command runs in, for a launch's default recipient (7), give what it
shows of an agent (136), and arm a watch on its exit. No seam SHALL say
from the agent's own record whether its session ended.

#### Scenario: Started and screen

- **WHEN** the fake agent holds no started word for a start, and the fake terminal shows lines for its agent
- **THEN** `started` reads no and `screen` gives those lines (135, 136)

### Requirement: The terminal seam's open, tidy and show

The terminal seam's open SHALL take where the agent runs, beside a
pane, in a session by its name or in the terminal's own, and SHALL
answer, beside opened and refused, a start held at a question
its program asks before it starts and a program that did not come up
within its bound, each with the screen (94, 107); it SHALL tidy what it
made for a place gone (138) and show a place's clues (139); and every
terminal operation SHALL answer within a bound the profile states (98).

#### Scenario: Held, tidied and shown

- **WHEN** the fake terminal holds a start at a question, makes a place's tab in its base's workspace, and has a person's pane in that workspace
- **THEN** open answers held with the screen, tidy closes the place's tab and keeps the workspace naming the person's pane, and show takes the place's clues (94, 138, 139)

#### Scenario: Where an agent opens

- **WHEN** the fake terminal is asked to open one agent beside the pane `operator`, one in the session `work` and one in its own
- **THEN** its log names each where it was asked, and the open's answer is the same for each (94, 107)

### Requirement: The base, a change's location and a place's folder

The merge queue seam SHALL answer where the base lives, read from the
host's copy with no call to a remote: on a remote it names, in the
host's own branch, or that the merge queue lands no such base, which
the core then reads at origin, or a refusal naming why (126; 9, C.1,
core.7); the change seam where a change lies in a place, for a prompt's
change part (127); and the store the place's own folder beside its held
state, for a report kept there (128, 123).

#### Scenario: The base where the merge queue says it lives

- **WHEN** the fake merge queue says the base lives on its remote, where the fake fetcher holds it at a revision other than the local base's
- **THEN** the place is cut at that revision

#### Scenario: No base revision readable

- **WHEN** the fake fetcher refuses the head of the base on the merge queue's remote, naming a failed fetch
- **THEN** the launch is refused naming the fetch, and nothing is made

#### Scenario: A base the merge queue lands not

- **WHEN** the fake merge queue is asked for a base it lands nothing on
- **THEN** it answers that it lands no such base, and the place's own base where it lives (126)

### Requirement: The place seam says where a place is made

The place seam SHALL answer where a place of a repository, named
`<kind>--<name>`, is made, the same at every ask, its own, and outside
the repository's directory, or why it cannot say; a launch SHALL make
its place there, its id that location, and a launch whose location
cannot be found SHALL be refused naming why; a place made where the
seam no longer gives SHALL be read, submitted and tidied where it
stands (2, 3, 8, 76, 78, C.1; record 0027).

#### Scenario: The launch makes its place where the seam says

- **WHEN** a fix is launched over the fake place, which gives `/host/data/flume/places/<an id of the repository>/<kind>--<name>`
- **THEN** the place is made at that location, and its held state's id is that location

#### Scenario: A location outside the repository's directory

- **WHEN** the place seam is asked where a place of a repository goes
- **THEN** the location lies outside the repository's directory

#### Scenario: A place made where the seam no longer gives

- **WHEN** a fix is launched over the fake place giving `<repository>/places/fix--one`, the fake then gives its data directory's, a fix of the same name is launched, and the first's code delivers
- **THEN** the second launch is refused naming `fix/one`, and the first place is submitted, lands and is removed at `<repository>/places/fix--one`

### Requirement: The types the seams pass

The seams SHALL pass one type for each of: a launch with its priority and its recipients (2, 3, 7, 8, 70, 130); a place and its held state, its priority and each stage's wait for room among it (62, 70, 73 to 76, 102 to 104); a kind with its stages as read-kinds returns them (18, 23); a deliverable in one of the six forms (24); and a prompt and its parts (27, 28). Each SHALL serialize to JSON and back unchanged.

#### Scenario: A type round-trips

- **WHEN** a value of each type is written to JSON and read back
- **THEN** it equals the value written

#### Scenario: A kind with two agents or two deliverables

- **WHEN** a kind's stage carries two agents or two deliverables as read-kinds returns them
- **THEN** the type keeps both, so the core can refuse the kind (4, 23)

### Requirement: The types of an agent, the terminal and a submission

The seams SHALL pass one type for each of: an agent's identity, its start's secret and a stop-short that needs an answer or found work (29, 30, 33, 41, 92); an agent's command with the program's folder-trust question, its answer and the program's kind (34, 88, C.4); the terminal's clues and what its tidy closed and kept (138, 139); and a submission with its outcomes, landed, failed, in conflict, held or withdrawn (99, 111 to 113, 117, 125, 133). Each SHALL serialize to JSON and back unchanged.

#### Scenario: An agent's command and a withdrawn submission round-trip

- **WHEN** an agent's command carrying its folder-trust question, its answer and its kind, and a submission withdrawn, are each written to JSON and read back
- **THEN** each equals the value written (34, 88, 125)

#### Scenario: A held submission and its outcome round-trip

- **WHEN** a submission held with the forge's words, a held outcome, a place's wait on a held landing and a held state whose submission's landing was refused are each written to JSON and read back
- **THEN** each equals the value written, and the held submission is not open (99, 112, 133)

### Requirement: Git's history and the host's facts beside the seams

The core SHALL read git's history and the host's facts through two
interfaces of their own, which are no seam of Part B (section 9): a
branch's head, whether a head holds commits another does not, the
newest commit at a head touching a path, whether a branch name is
valid; and the host's clock, a new secret, a file's write time, whether
a command of flume's is still live, the bound on agents the host's
configuration states, and a host-wide lock over the room (70).

#### Scenario: A commit since the stage started

- **WHEN** the fake history holds a head that reaches a commit the stage's start head does not
- **THEN** the history answers that the head holds a commit since the start (25)

#### Scenario: An agent reset to an older commit

- **WHEN** the head is moved back to an ancestor of the start head
- **THEN** the history answers that the head holds no commit since the start

#### Scenario: The fake host's bound

- **WHEN** a test sets the fake host's bound to two
- **THEN** the core reads a bound of two, and none where the test sets none

### Requirement: The terminal reaches a recipient's session by its name

The terminal seam SHALL send a text to, and read the state of, a
recipient's session named as the terminal names sessions, the same
guarantee as a send to an agent: delivered as input or refused, never
left typed; a session that reads working SHALL be refused with nothing
typed; and a recipient the terminal cannot find SHALL be answered as
not found, never guessed (43, 54, 95, 96, 98, 214).

#### Scenario: A session by its name

- **WHEN** the terminal scenarios send a notice to a recipient's session by its name, then to a name no session holds
- **THEN** the first is sent and the session's state is read, and the second is answered not found with nothing sent

#### Scenario: A session at work

- **WHEN** the terminal scenarios send a notice to a recipient's session that reads working
- **THEN** it is refused naming that the session works, and nothing is typed into it (54, 214)

### Requirement: An agent opened under a session name

The terminal seam's open SHALL take the session name the agent is to
carry, a role run's address where the place is one, and a send or a
state read by that name SHALL reach that agent (94, 107, 132).

#### Scenario: A role run's agent

- **WHEN** an agent is opened under the session name `madswan/planner`
- **THEN** a send to the recipient `madswan/planner` reaches that agent, and a second open under that name while it is live is refused (98)

### Requirement: The agent seam reads a spent account and a start without its settings

The agent seam SHALL say whether the agent's own record shows that its
latest turn stopped at its account's usage limit, with the reset it
names, or unknown (151), whether its agent began without the settings
its start recorded, naming each variable that differs, whether its
program did, and, where its profile reads the mode back, the mode asked
and the mode begun (135, 161, 162), and which variables its program
keeps from every process it starts, none by default (161).

#### Scenario: Spent and without its settings over the fake

- **WHEN** the fake agent scripts a usage limit with a reset for one start and a missing variable for another
- **THEN** `spent` reads yes with that reset for the first and `started_without` names the variable for the second (135, 151, 161)

#### Scenario: Begun without its settings and no turn taken

- **WHEN** an agent's word at its start shows a variable missing and it has taken no turn
- **THEN** `started_without` names the variable, and `own_work` and `asking` read no (31, 91, 161)

#### Scenario: Begun in another mode over the fake

- **WHEN** the fake agent scripts a start that began in `ask-each` where its record named `all`
- **THEN** `started_without` names the mode asked `all` and the mode begun `ask-each`, and no variable (135, 161, 162)

### Requirement: The agent seam maps a mode and says whether it reads one back

The agent seam SHALL map an agent's entry of a mode, one of flume's
four or a value of its program's own, to the value of its program's
that it passes, or refuse it with words naming the mode and the
program, refusing every entry by default; SHALL say whether its
program's word at its start, its word that it started or at its start's
first prompt, reads back the mode it began in, not by default; and its
command SHALL pass the value mapped, and none where
the settings give no mode (88, 161, 169).

#### Scenario: A profile that maps no mode

- **WHEN** an agent profile that keeps the seam's defaults is asked to map `edits`
- **THEN** it refuses with words naming `edits`, and says it reads no mode back (169)

#### Scenario: The fake's map over the seam's scenarios

- **WHEN** the agent seam's scenarios run against the fake agent scripted with a map of the four and the own value `careful`
- **THEN** each of the four and `careful` maps as scripted, any other own value is refused naming it, and the fake's command passes the value mapped (88, 169)

### Requirement: The types of a mode

The seams SHALL pass one type each for flume's four modes, a mode as a layer gives it, one of the four or a table of programs, an agent's entry of it, a start's record of its mode, and a mode a start began in beside the mode asked; each SHALL serialize to JSON and back unchanged, and a bare word that is not one of the four SHALL be refused naming it (161, 162, 169).

#### Scenario: A held state with a mode

- **WHEN** a held state whose launch gives a table of programs, whose kind gives `edits`, and whose start records a mode and began in another is written and read
- **THEN** it reads back unchanged, and the same state written without any mode reads with none (161, 162)

#### Scenario: A bare word of a program's own

- **WHEN** a mode is read from the JSON word `"auto"`
- **THEN** it is refused naming `auto` and saying a program's own value goes under its program's name (169)

### Requirement: The agent seam carries a conversation or says why not

The agent seam SHALL answer, given the start whose conversation a start
carries, one whose agent stopped at its account's usage limit or a
conversation's start reported lost, and the environment of the account
the next start takes, an empty one under no pool, whether its program
can carry that agent's conversation there, with the session to resume,
or why not, or that it offers no carry, the default; and its command
SHALL take the session a start resumes (49, 88, 179).

#### Scenario: A profile that offers no carry

- **WHEN** the seam's scenarios run against a profile that implements no carry
- **THEN** carry answers that it is not offered, for any start and account (179)

#### Scenario: The fake's carry over the seam's scenarios

- **WHEN** the seam's scenarios run against the fake agent scripted to carry to one account and not to another
- **THEN** carry answers yes with the scripted session for the first, and no with the scripted words for the second (179)

### Requirement: The host's facts give sessions, labels and the layers

The host's facts SHALL give, as its configuration stands when asked,
each stream's `session`, the sessions it names for its kinds and their
stages, and its labels' shares with their `owed` and `reserved`;
the label the configuration
gives a repository's kind or a kind, with where from; and every value
of the configuration with its layer, whether its local layer was taken,
and each key passed over with its pin (143, 180, 181, 199, C.7).

#### Scenario: The fake host's sessions, labels and layers

- **WHEN** a test scripts the fake host's `work` with the session `office` and `operation` owed two, one of them reserved, `[kinds.research] label = "inception"`, and `streams.work.max_agents` from the local layer
- **THEN** the core reads `office` for `work`, `operation`'s share, `inception` from `host-kind` for research in any repository, and `streams.work.max_agents` from `local` (143, 180, 181, C.7)

#### Scenario: The fake host's sessions for its kinds and stages

- **WHEN** a test scripts the fake host's `work` naming `work-design` for research and for release's review, and `work-plan` for plan
- **THEN** the core reads `work-design` for research, `work-design` for release's review, and `work-plan` for plan (199, C.7)

### Requirement: The types of a session, a label and the layers

The seams SHALL pass one type each for where an agent opens, a session and where it came from, `launch`, `stream-stage`, `stream-kind`, `stream`, `stream-name` or `own`, a stream's sessions for its kinds and stages, a label, where it came from and its share of its stream, and the configuration's values with their layers; each SHALL serialize to JSON and back unchanged, and a kind, a stream or settings that leave them out SHALL read with none (107, 143, 180, 181, 199, C.7).

#### Scenario: A held state with a session and a label

- **WHEN** a held state whose kind declares a label, whose launch's settings name a session, and whose live start holds its session and label, is written and read
- **THEN** it reads back unchanged (107, 180)

#### Scenario: A start's session from its stream's word for its stage

- **WHEN** a held state whose live start holds the session `work-review` from `stream-stage`, and a stream naming `work-design` for research and `work-review` for release's review, are written and read
- **THEN** each reads back unchanged, and a stream that names none reads with no session for any kind or stage (199)

### Requirement: The terminal seam gives what its configuration lacks for flume's plugin

The terminal seam SHALL offer `setup`, what the terminal's own configuration lacks for flume's plugin there, each in words a person acts on, none by default, and the fake terminal SHALL script it (122).

#### Scenario: A terminal with no plugin

- **WHEN** a terminal profile that has no plugin, as the printed command, is asked its setup
- **THEN** it gives none

#### Scenario: The fake's scripted setup

- **WHEN** the fake terminal is scripted with one missing entry and status is asked
- **THEN** status gives that entry, and the fake recorded no open, send or close (57)

### Requirement: The terminal seam's attach by view

The terminal seam SHALL offer attach: given a session by its name or
the terminal's own, and a view, for a window the command that shows it,
its program by its full path, its arguments and the variables it needs
with their values, the session started first where it does not run; for
the terminal's own app, the app told to show it; or a refusal where the
terminal holds no such part or offers no such view (187).

#### Scenario: Attach over the fake

- **WHEN** the fake terminal is asked to attach `work` for a window, then its own session for a window, then `work` for its app, then is scripted to refuse its app
- **THEN** it answers a command for `work`, one for its own session, shown, then the refusal, and logs each asking with its view (187)

### Requirement: The window seam's show

The window seam SHALL offer show: given a command and a title, a window
running the command under that title, opened; the line a person runs,
printed, where no window program is named; or a refusal in the window
program's words; within a bound the profile states, opening at most one
window at each asking (188, 189).

#### Scenario: Show over the fake

- **WHEN** the fake window is asked to show a command under `Work Agents` twice, then is scripted to answer printed and then refused
- **THEN** it answers opened twice, logging two shows with the command and the title, then the printed line, then the refusal (188, 189)

### Requirement: The resolver gives a terminal and a window by name

The resolver SHALL give a terminal profile and a window profile by
name, none for a name it carries none for, and list the names it
carries, the one the host's multiplexer names being the terminal the
core is built with (105, 190).

#### Scenario: Named terminals and windows

- **WHEN** the fake resolver is given a terminal `other` and a window `other-window`, and asked for `fake`, `other`, `cmux`, `fake-window` and `kitty`
- **THEN** it gives the core's own terminal, `other`, none, the fake window and none, and lists `fake` and `other`, and `fake-window` and `other-window` (105, 190)

#### Scenario: The terminals built in

- **WHEN** the built-in resolver is asked for `herdr` twice, `rex` and `cmux`
- **THEN** it gives one herdr for the command, the Rex profile, and none for `cmux`, and lists `printed`, `herdr` and `rex`, building each without starting a server (105, 190)

### Requirement: The types of a view, a window and a stream's terminal

The seams SHALL pass one type each for a view's command, attach's answer, show's answer, a view, where a stream's multiplexer, view and terminal app came from, and a start's terminal; each SHALL serialize to JSON and back unchanged, a stream that names none reading with no multiplexer, view, terminal app or title, and a start that records none with no terminal (143, 187, 188, 190).

#### Scenario: A view, a window and a stream round-trip

- **WHEN** a command needing `XDG_CONFIG_HOME`, each of attach's and show's answers, each view, a stream's display from each of `stream`, `host` and `neither`, a stream with all four keys, and a start with its terminal are written to JSON and read back, and a stream and a start written with none of those keys are read
- **THEN** each equals the value written, the stream with none of the four keys reads so, and the start with no terminal (143, 187, 188, 190)

### Requirement: The kinds seam reads sources, packages and locks

The kinds seam SHALL offer read-named, a kind's parts as a launch writes
it; read-source, the identities a source's directory holds; read-package,
a package's kind, identity and hash; the repository's lock at a revision;
a lock on disk; and a lock written whole; flume's own SHALL be packages
with their hashes; the same input SHALL give the same answer, and no read
SHALL change anything (85, 154 to 157, 160, 192).

#### Scenario: Each operation over the fake

- **WHEN** the kinds seam's scenarios run against the fake kinds
- **THEN** each new operation is exercised twice with one input, each answering the same both times and leaving the fake's scripted packages and locks as they were, and each scenario cites its clause (85, 160)

#### Scenario: A kind's text read by the seam

- **WHEN** launches name `review`, `acme/review` and `acme/review@2` over the fakes
- **THEN** the fake kinds' log shows `read_named` given each text whole, and each place's identity is the spelling the fake gave, the core parsing and spelling none (core.4)

### Requirement: The types of a source, a package and a lock

The seams SHALL pass one type for each of: a kind's identity with its
parts and weir's spelling; a kind as named, its source and version each
optional; a package read or why not; a source the host declares or its
fault; a lock's entry and a lock read, none, or why not; and where a
place's kind came from, beside the place's `declared`, which gains
`host`. Each SHALL serialize to JSON and back unchanged (19, 154, 155).

#### Scenario: A held state with where its kind came from

- **WHEN** a held state whose `kind_from` names a host's source, its file, its kind's directory, its hash and the host's lock is written to JSON and read back, and one with no `kind_from` is read
- **THEN** the first equals the value written, and the second reads with none (21, core.14)

### Requirement: The host gives its sources

The host's facts SHALL give the core the sources the host declares, each
by its name with its file and its `kinds_dir`, or with why its file
cannot be read, as they stand when asked; the core SHALL read a source's
packages only through the kinds seam (159, C.7; core.2).

#### Scenario: Sources scripted on the fake host

- **WHEN** a test scripts the fake host with the source `acme` and the faulty source `bad`
- **THEN** the core's resolution of `acme/review@1` reads acme's `kinds_dir` through the fake kinds, and one of `bad/x@1` is refused naming bad's fault with no call to the fake kinds (4, 159)

### Requirement: The terminal seam's runs

The terminal seam SHALL offer runs: given one or more parts, each by
its name or the terminal's own, read together in one reading of the
terminal, for each in the order asked, that it runs or does not, with
the name the terminal knows it by; or that the terminal holds no part a
person can be shown, or that it could not read the part, in the
terminal's words; starting nothing, within a bound the profile states.
No terminal SHALL take a default answer for it (98, 200, 201; core.2).

#### Scenario: Runs over the fake

- **WHEN** the fake terminal is scripted to read `work` running and `desk` unread with `no listing`, and is asked runs of `work`, `desk`, `office` and its own part, one at a time
- **THEN** it answers `work` running, `desk` unread with `no listing`, `office` not running and its own part not running as `own`, logs `runs work`, `runs desk`, `runs office` and `runs own`, and opens nothing (201)

#### Scenario: Runs of several parts over the fake

- **WHEN** the same fake terminal is asked runs of `work`, `desk`, `office` and its own part in one call
- **THEN** it answers each as it answered alone, in that order, and logs the one `runs work desk office own` (201)

### Requirement: The type of a session's running

The seams SHALL pass one type for runs' answer, `SessionRuns`, each of
its four answers serializing to JSON and back unchanged (61, 201).

#### Scenario: Each answer round-trips

- **WHEN** `runs`, `not_running`, `no_part` and `unread`, each with its name or its reason, are written to JSON and read back
- **THEN** each equals the value written (201)

### Requirement: The agent seam takes a program's own settings

The agent seam SHALL name the keys of its program's settings another
setting or the account owns, each with its owner, none by default; and
SHALL say whether its profile takes its program's keys as resolved,
refusing every non-empty entry by default. Its command SHALL be given
the agent's resolved keys alone and the start's folder, and SHALL pass
the keys, listing each file it is to be started with under that folder,
and none where they are empty (88, 195, 196).

#### Scenario: A profile that keeps the seam's defaults

- **WHEN** an agent profile that keeps the seam's defaults is asked its reserved keys, and to take `{ line = "a" }` and then an empty entry
- **THEN** it names no reserved key, refuses the first, saying its profile passes no settings of its program's own, and takes the second (170, 195)

#### Scenario: The fake's way over the seam's scenarios

- **WHEN** the agent seam's scenarios run against the fake agent scripted to take own settings by a file and to reserve `env`
- **THEN** it names `env` with its owner, takes `{ line = "a" }`, and its command lists one file under the start's folder holding the entry (196)

### Requirement: The core writes a command's files before the terminal opens it

The core SHALL write each file an agent's command lists, written beside
and renamed over, readable by the host user alone, before the terminal
opens the agent, and SHALL read a start whose command lists a file
outside the start's folder as not opened, naming the file (16, 17,
196).

#### Scenario: A file written before the open

- **WHEN** a stage starts whose command lists one file under its start's folder
- **THEN** the file holds the command's text when the fake terminal opens the agent, and only the host's user may read it (196)

#### Scenario: A file outside the folder

- **WHEN** a command lists a file outside its start's folder
- **THEN** the start is not opened, naming the file, and nothing is written (196)

### Requirement: The types of own settings

The seams SHALL pass `programs`, a table of programs each giving a named file, with its path as written and as read, its keys and the keys left out of it, and `settings`, a table of JSON values, in an agent's settings; the layers `host-stream` and `host` beside the others; a profile's reserved keys; and a command's files. Each SHALL serialize to JSON and back unchanged, and settings that hold none SHALL read with none (32, 195, 196).

#### Scenario: A held state with own settings

- **WHEN** a held state whose launch gives `programs` for two programs, one with a named file whose `env` was left out, and whose start took a key from `host-stream`, is written and read
- **THEN** it reads back unchanged, holding `env` by name alone, and the same state written with no `programs` reads with none (195)

### Requirement: The seams carry a repository's settings for every kind

The kinds read SHALL carry a repository's settings for every kind apart from its settings for each kind, and a place SHALL keep them as the launch read them; each SHALL serialize to JSON and back unchanged, and a read with none SHALL read with none (21, 32, 195, C.2).

#### Scenario: A held state with a repository's settings for every kind

- **WHEN** a kinds read and a held state whose repository gave `attribution` for every kind are written and read
- **THEN** each reads back unchanged, and the same written with none reads with none (195)

### Requirement: The types of an account taken for its conversation and an agent left

The seams SHALL pass an account's choice from the conversation beside the strategy, and a lost end's and a status agent's `left_in_pane`; each SHALL serialize to JSON and back unchanged, and an end or a status that names none SHALL read with no agent left (43, 56, 77, 145).

#### Scenario: An account from the conversation and an agent left

- **WHEN** a held state whose talk start runs under work-2 chosen from its conversation, and whose earlier talk end gives `left_in_pane`, is written and read
- **THEN** it reads back unchanged (43, 145)

### Requirement: The agent seam reads whether a conversation runs

The agent seam SHALL answer, given the start whose conversation a start
would carry and the environments of the host's accounts for its
program, whether a process runs that conversation, naming each by its
id and when it started, or that none does, or unknown with what could
not be read; the default SHALL answer unknown, saying its profile reads
no running session (171, 207).

#### Scenario: A profile that reads no running session

- **WHEN** the seam's scenarios run against a profile that implements no live
- **THEN** live answers unknown, saying the profile reads no running session (207)

#### Scenario: The fake's live over the seam's scenarios

- **WHEN** the seam's scenarios run against the fake agent scripted live for one session and unknown for another
- **THEN** live answers runs with the scripted processes for the first, unknown with the scripted words for the second, and none for a third (207)

### Requirement: The types of a live session

The seams SHALL pass one type for live's answer and one for a process it names; a stage's wait SHALL hold the processes or what could not be read as last read, and a place kept SHALL hold the processes that keep it. Each SHALL serialize to JSON and back unchanged (49, 64, 207).

#### Scenario: A wait on a live session

- **WHEN** a held state whose talk waits on process 4242, and a place kept while its session runs, are written and read
- **THEN** each reads back unchanged (49, 64, 207)

### Requirement: The host gives the addresses standing agents hold

The host SHALL give, as its sources stand at each call, each address a
source gives a standing agent, with the source, the agent's name, the
`session` the entry gives where it gives one, the words of what the
role answers and whether it stands behind its address's stream; its
stream SHALL be its address's; and it SHALL give no run for such an
address (132, 193, C.7).

#### Scenario: Standing and run apart

- **WHEN** the fake host is given a standing agent for `madswan/planner` and a run for `madswan/ops`
- **THEN** its standing entries hold `madswan/planner` alone, and its role for `madswan/planner` is none (132)

### Requirement: The terminal seam gives a session's agents by name

The terminal seam SHALL give the agents a part holds, by part name or
its own, each carrying a name, with that name, the session name a send
reaches it by, and its state; a part that does not run holds none and
is not started; a part it cannot read is answered so, in its words
(132, C.5; core.13).

#### Scenario: An agent by its name

- **WHEN** the terminal scenarios start an agent under a name in a part, then ask for that part's agents
- **THEN** the agent is listed by its name with its state, a send to its session name reaches it, and a name no agent carries is not listed (95, 132)

### Requirement: The types of a standing agent

The seams SHALL pass one type each for a standing agent's entry, a part's named agents, and an address's standing as status gives it with what was found, and `SessionFrom` SHALL take `role`; each SHALL serialize to JSON and back unchanged (56, 132; core.14).

#### Scenario: A standing address round-trips

- **WHEN** a standing entry, a part's agents, and an address's standing found one, none, several and unread, with a session from `role`, are written and read
- **THEN** each reads back unchanged, and an address that holds no standing reads with none (core.14)

### Requirement: The agent seam takes an effort or refuses it

The agent seam SHALL say whether its program takes an effort's word,
with words naming the effort, the program and the words it takes where
it does not, refusing every word by default; SHALL name the variable
its program reads over the effort, none by default; and its command
SHALL pass the settings' effort as its profile's way gives it, and none
where the settings give none (88, 170, 197).

#### Scenario: A profile that names no way to give an effort

- **WHEN** an agent profile that keeps the seam's defaults is asked of `high`
- **THEN** it refuses with words naming `high`, and names no variable read over it (197)

#### Scenario: The fake's efforts over the seam's scenarios

- **WHEN** the agent seam's scenarios run against the fake agent scripted to take `low` and `high` and to name `FAKE_EFFORT` as read over them
- **THEN** `low` and `high` are taken, any other word is refused naming it and both words, the variable read is `FAKE_EFFORT`, and the fake's command passes the effort taken (88, 197)

### Requirement: The settings carry an effort

`Settings` SHALL carry an optional effort, taken whole by `Settings::under` as the model is, serialized to JSON and back unchanged, and settings that name none SHALL read with none (32, 197).

#### Scenario: A held state with an effort

- **WHEN** a held state whose launch gives verify the effort `max` and whose kind gives every stage `high` is written and read
- **THEN** it reads back unchanged, and the same state written without any effort reads with none (32, 197)

### Requirement: The terminal says whether it hands a running agent words

The terminal seam SHALL say whether it can type words into a running
agent's input: the herdr profile SHALL say it can, the printed command
SHALL say it cannot, and the core SHALL keep no agent open for an
answer under a terminal that cannot (53, 95, 198, C.5).

#### Scenario: The printed command

- **WHEN** the printed command's profile is asked whether it hands a running agent words
- **THEN** it says it cannot, and its send is refused with nothing typed (53, C.5)

#### Scenario: herdr

- **WHEN** the herdr profile is asked whether it hands a running agent words
- **THEN** it says it can (53, C.5)

### Requirement: The types of an agent kept open

The held state SHALL hold a stage end's `open_until` and `closed`, with when, why, one of `time`, `stopped`, `agent_ended` and `account_spent`, when its agent was ended and whether a bare agent was left in its pane, and a setting's `keep_open` as written, each left out while there is none (56, 75, 77, 198).

#### Scenario: An agent let go

- **WHEN** held state with an agent let go by `account_spent` and ended is written and read back
- **THEN** it reads back equal, each field as written (75)

### Requirement: The merge queue's open and close

The merge-queue seam SHALL give open, a branch made at its base's
current revision as one the merge queue lands on, answering the
revision, or refused with its words; and close, a branch it lands on
removed into the branch its work landed in, or kept with its words, or
gone (205, 206; core.2).

#### Scenario: Open, then close

- **WHEN** the seam's scenarios ask a profile to open `train/a` from `main`, then to close `train/a` into `main` with nothing landed on it
- **THEN** open answers the revision `main` stood at, and close answers the branch removed; a second close answers it gone (205, 206)

#### Scenario: Open refused

- **WHEN** a profile is asked to open a branch already present
- **THEN** it answers refused with the merge queue's words, and the branch is as it was (205)

### Requirement: A submit by name

Submit SHALL take what it sends as the place's worktree head, from the
place, or a branch the merge queue lands on named with its revision,
from the repository with no worktree as its submitter, and answer
either as it answers a submission today; read-submission SHALL give a
submission by name's outcome with its words (99, 117, 203; core.2).

#### Scenario: A submit by name

- **WHEN** a base place submits the branch `train/a`, named, at its revision, to `main`
- **THEN** the seam answers the submission it made with `train/a` as its branch, held with no wait, and read-submission of `train/a` gives it (99, 117, 203)

### Requirement: The terminal seam starts no settle

The terminal seam SHALL offer no operation that settles, keeps watch
over the host, nudges a settle at an agent's change, or answers a
bound on which the terminal settles; whether flume runs attended SHALL
be read from the host's watch alone, whatever terminal is bound (119,
122, 208; core.2, core.13).

#### Scenario: The same reading under every terminal

- **WHEN** the engine is asked whether it runs attended under the fake terminal, then under each terminal profile the tree carries, with the same host's watch held
- **THEN** it answers the same under each, and no terminal operation was called to answer it (122, 208)

### Requirement: The types of a base place and the watch

`flume-seams` SHALL hold `SubmitHead`, `BranchOpened`, `BranchClosed`, `BranchRemoved::Refused`, `HostKey::Watch`, `Watched` and the line `Clues` carries, each written and read back by its round trip (61, 139, 202 to 206 and 208).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes each new type and each new variant and reads it back
- **THEN** each reads as written (61)

### Requirement: The clues a terminal shows

The clues the terminal seam's show takes SHALL be a place's current
stage and that stage's state, the short form of its line and the count
of the places of its repository on its base; a terminal that shows no
clues SHALL answer so, and no terminal SHALL read them back (139).

#### Scenario: A place's clues shown

- **WHEN** the terminal seam is asked to show a place whose code stage is working, its line's short form `code · run 1 · tasks 2/5 · working`, with one place of its repository running on its base
- **THEN** a terminal that shows clues answers shown, one that shows none answers so, and nothing is read back (139)

### Requirement: The host gives what its sources declare of roles

The host SHALL give, as its sources stand at each call and keeping nothing between calls, each address one entry declares with that entry, a run's, a standing agent's or a carried one's; each entry that declares nothing for its address, with its source and why; and each source whose roles file cannot be read, with the file and why (132, 191, 193, C.7).

#### Scenario: What a source declares round-trips

- **WHEN** a run's entry with every key and with none it may leave out, a standing agent's, a carried address's, an entry refused and a roles file not read are written and read
- **THEN** each reads back unchanged, and a run that names no source reads with none (core.14)

### Requirement: The host answers from what its sources declare

From what its sources declare, the host SHALL give what is declared for
an address or why nothing is, the answerer behind a stream, and the
answering roles, each type serializing to JSON and back unchanged (28,
132, 143, 193; core.14).

#### Scenario: An address's answer, a stream's answerer and the answering roles

- **WHEN** the seams' roles hold a standing agent, a carried address and a run standing behind `east`, and an entry refused for `east/ops`
- **THEN** `east/ops` is answered with the entry's reason, an address no entry names with no source declaring it, `east`'s answerer is the run's address with its source, `north` has none, and the answering roles give each address with words and its stream

#### Scenario: An address's stream

- **WHEN** the seams read `madswan/planner` and `slc-2/ops.1`
- **THEN** each is an address, its stream `madswan` and `slc-2` and its role `planner` and `ops.1`, and a name of any other form is a session's (132, 143, 193)

### Requirement: A stop-short's end holds the answer being taken

A stop-short's end SHALL hold the answer being taken for it, while one is: who gives it and the key it named, when it was claimed and until when it holds; the host and the command of flume's that took it; the answer's words and act; whether they are handed to the agent kept open; and when they were last sent there. An end with no claim SHALL read as claimed by none (42, 75).

#### Scenario: A claim read back

- **WHEN** held state whose stop-short's end is claimed by an answer of `east/ops` naming its key, taken on `deneb` by the command `4242@100.000000` with its words, handed and sent, is written and read back, and an end with no claim is read
- **THEN** it reads back equal, the claim's `by`, `key`, `at`, `until`, `host`, `process`, `words`, `act`, `handed` and `sent` as written, and the other end reads claimed by none (42, 75)

### Requirement: The host gives its machine's name

The host SHALL give the name its machine gives it, empty by default; a
take is read as this host's only where its host's name and this one
match and are not empty (75).

#### Scenario: The fake host's name

- **WHEN** the fake host is asked its name, then set to `deneb` and asked again
- **THEN** it gives `fake-host`, then `deneb`

### Requirement: The type of a drop's or a done's end

The held state SHALL hold an end of `of` `over` for a drop or a done,
holding the over it records, keyed `over/dropped` or `over/done`; it
SHALL serialize to JSON and back unchanged, and its key SHALL be read
back from its token alone. A place's record SHALL hold no caller, and
held state that holds one SHALL read with it ignored (43, 52, 61, 75,
114).

#### Scenario: A drop round-trips

- **WHEN** held state holding the end of a drop is written and read back
- **THEN** it reads back equal, and the drop's end keys `over/dropped`, which reads back to the same key, while `over/landed` is refused naming the key's forms (43, 61, 75)

#### Scenario: State written with a caller

- **WHEN** held state whose place holds a `caller` field is read
- **THEN** it reads with the field ignored, and is written back without it (75)

### Requirement: Whom a drop's or a done's end is pending for

A drop's or a done's end SHALL have as its recipients each recipient of
the place that is no role's address, no notice SHALL carry it, and no
wake SHALL be owed for it. Every other end SHALL have its recipients as
before. An end SHALL stand pending for each of its recipients with no
storage of its own whose position does not reach its delivery's number
(43, 132;
`a-delivery-is-owed-to-a-reader-while-it-lies-past-the-readers-position`).

#### Scenario: Whom each end is pending for

- **WHEN** a place's recipients are `east/planner` and `boomdrive`, and it holds a code delivered, a landing and a drop, none confirmed
- **THEN** code's end and the landing stand pending for `east/planner` and `boomdrive`, the drop for `boomdrive` alone, and the drop is the one end no notice carries (43)

#### Scenario: The drop confirmed

- **WHEN** `boomdrive` then confirms the drop's delivery, numbered after code's and the landing's
- **THEN** no end of the place stands pending for `boomdrive`, and code's end and the landing stand pending for `east/planner`

### Requirement: The merge queue's forecast

The merge-queue seam SHALL give forecast: given a repository, a branch
it lands on and its base, the conflicts the branch's head would meet
were it submitted now behind every entry already submitted: clear, with
the head and the base's revision; in conflict, with those, the files,
each entry ahead it meets, none where it meets the base itself, and the
merge queue's words; or could not read, with why. A forecast SHALL
create no entry and move no branch (203, 210; core.2).

#### Scenario: Clear, then in conflict

- **WHEN** the seam's scenarios ask a profile to forecast `train/a` onto `main` while the two merge, then move `main` with a change to the file `train/a` also changed, and ask again
- **THEN** the first answers clear with `train/a`'s head and `main`'s revision; the second answers in conflict on that file with `main`'s new revision and no entry ahead; and read-submission of `train/a` gives no submission after either (210)

### Requirement: The types of a forecast and a base place's fixes

`flume-seams` SHALL hold `Forecast`, the kind's fix kind and its bound on `Kind`, `FixKind` and `FixOf` on `PlaceRecord`, `ForecastHeld` and `BaseFix` with `FixCause` and `FixEnded` on `HeldState`, and `RecipientsFrom::BasePlace`, each written and read back by its round trip, and left out while there is none (21, 61, 203, 210).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes each new type and each new variant and reads it back
- **THEN** each reads as written (61)

### Requirement: The types of a hibernation

The seams SHALL pass a kind's stage saying whether it hibernates; a stage state `hibernating`; a start's hibernation, since when and why; and each resume of a start, when, by what, its identity and its conversation. Each SHALL serialize to JSON and back unchanged, each left out while there is none (56, 61, 74, 212, 213).

#### Scenario: A hibernated start round-trips

- **WHEN** a held state whose talk start hibernated idle, was resumed once by a message and carried its conversation, is written to JSON and read back
- **THEN** it equals the value written, and its JSON gives the stage's state `hibernating`, the hibernation's `why` `idle` and the resume's `by` `message` (61)

### Requirement: The place seam lets go of a place

The place seam SHALL remove a place by let-go as by remove, but with no command of its repository run: its merge queue only lets go of what it holds for the place. It SHALL keep a place that holds work, and one whose hold the merge queue does not let go, naming the step (`a-place-is-made-ready-only-by-its-merge-queues-equipping`).

#### Scenario: Let go of over each place profile

- **WHEN** a place whose repository's teardown fails is let go of
- **THEN** the place is gone, with no teardown run

### Requirement: The place seam makes, moves and removes a standing role's checkouts

The place seam SHALL make a standing role's checkouts under a location,
each detached at its revision, refusing where anything stands there and
undoing every one made where one is refused; move a checkout to a
revision, keeping it where it stands with the profile's words where the
move would overwrite a change; and remove the checkouts and what stands
at the location, running no teardown (78, 80, 81, 83, 193, C.1).

#### Scenario: Made under the location

- **WHEN** the place seam is asked to make two checkouts of two repositories at their revisions under a free location
- **THEN** each stands at `<location>/<folder>`, its head the revision, on no branch, and read gives what it holds

#### Scenario: Something stands at the location

- **WHEN** something already stands at the location
- **THEN** make is refused as an existing location, and no checkout is made

#### Scenario: A move kept over a change

- **WHEN** a checkout holds an uncommitted change to a file the revision it is moved to changes
- **THEN** the move answers kept with the profile's words, and the checkout's head and its change are as they were

#### Scenario: Removed with no teardown

- **WHEN** the checkouts are removed
- **THEN** no checkout and nothing at the location stands, no teardown step ran, and no branch was removed

### Requirement: The agent seam reads the windows its program reported

The agent seam SHALL give, for an agent read in the place's own folder,
the usage windows its program last reported for the account it runs
under, with when flume's own part of the program took them and the
session they came from where its record names one, or none yet, or
unknown; and SHALL say whether its profile builds that part. Both
SHALL be unknown and not offered by default, so a program whose profile
builds none is degraded there (171, 174, 211).

#### Scenario: Windows over the seam's scenarios

- **WHEN** the agent seam's scenarios run against a profile that reports windows, for an agent that has reported none, then a report taken at 14:02, then one taken at 14:05
- **THEN** `reports_windows` answers offered, and `windows` reads none yet, then the 14:02 report, then the 14:05 one, each with the agent's session, and unknown read in another place's folder (211)

#### Scenario: A profile that reports no windows

- **WHEN** the seam's scenarios run against a profile that builds no windows
- **THEN** `reports_windows` answers not offered, and `windows` reads unknown for any agent (171, 174)

### Requirement: The type of a recipient a standing agent's launch gave

`flume-seams` SHALL hold `RecipientsFrom::Standing`, with the standing agent's name, `agent`, and the source that declares it, `source`, serialized with `from` `standing`, written and read back by its round trip beside the variants before it (7, 61, 132; core.14).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes a held state whose recipients came from the standing agent `east-planner`, declared by `acme`, and reads it back, beside each variant before it
- **THEN** each reads as written, the standing one's JSON giving `from` `standing`, `agent` `east-planner` and `source` `acme` (61)

### Requirement: The terminal seam's relay

The terminal seam SHALL offer relay: given an agent, a handle, or a
refusal in the terminal's words. The handle SHALL state the bound within
which what the terminal shows is read again; read what the terminal
shows of the agent as a person's view would, or that it holds the agent
no more, or its words where it did not answer; and type a person's
input with nothing cleared first and no wait for receipt. Dropping it
SHALL end nothing in the terminal (107, 221, 222).

#### Scenario: The relay among the terminal's scenarios

- **WHEN** the terminal seam's scenarios run against a terminal that relays
- **THEN** the relay of an open agent gives a screen; text typed onto what the agent holds typed is not cleared first and `enter` submits both together; typed text shows on a screen read within ten seconds; and once the agent is closed a read answers that the terminal holds it no more (107, 136, 221, 222)

#### Scenario: The relay refused among the terminal's scenarios

- **WHEN** the terminal seam's scenarios run against a terminal that offers no relay
- **THEN** its relay of an open agent is refused with words (222)

### Requirement: A relay's screen gives the terminal's own size and cursor

A relay's screen SHALL give the terminal's own columns and rows and where
its cursor stands, each only where the terminal gives it.

#### Scenario: A screen with its size and cursor

- **WHEN** `round_trip.rs` writes a screen alone, and one with its columns, its rows and its cursor, and reads each back
- **THEN** each reads as written, the first naming none of the three

### Requirement: A relay sets its terminal's size where nobody has it open at the computer

A relay's handle SHALL give the agent's terminal the columns and the rows asked for only where nobody has that terminal open at the computer, and SHALL otherwise say why it keeps its size. Of two relays of one terminal the last to ask SHALL get its size. A terminal that builds no such way SHALL refuse with `the terminal offers no way to set its size`, the seam's default (`a-page-asks-for-a-terminals-size-and-its-computer-decides`).

#### Scenario: A terminal that sets no size

- **WHEN** the unit test `a_relay_that_sets_no_size_says_so` asks a relay that builds no size for 120 columns and 40 rows
- **THEN** it is refused with `the terminal offers no way to set its size`

### Requirement: A relay refuses a key its terminal cannot type

A relay's handle SHALL refuse a key its terminal cannot type, naming
it, with nothing typed for it, and SHALL type the keys after it (222).

#### Scenario: A key the terminal cannot type

- **WHEN** a relay is given keys one of which its terminal cannot type
- **THEN** the input is refused naming that key, nothing is typed for it, and the keys before and after it are typed in order (222)

### Requirement: A terminal that builds no relay refuses it

A terminal that builds no relay SHALL refuse every relay with `the
terminal offers no relay`, the seam's default (222).

#### Scenario: A terminal that builds no relay

- **WHEN** a terminal implementing every other operation of the seam is asked to relay an agent
- **THEN** it is refused with `the terminal offers no relay` (222)

### Requirement: A person's input is text or keys

The seams SHALL carry a person's input as `Typed`, text or keys, read
from and written as `{"text": …}` and `{"keys": [ … ]}`, each key by
flume's name (222).

#### Scenario: Input read and written back

- **WHEN** `{"text":"yes"}` and `{"keys":["ctrl+c","enter"]}` are read as `Typed` and written back
- **THEN** each is written as it was read (222)

### Requirement: flume names a person's keys

The seams SHALL carry a key as `Key`, read from and written as flume's
name for it: `enter`, `tab`, `esc`, `backspace`, `delete`, `insert`,
`home`, `end`, `pageup`, `pagedown`, `up`, `down`, `left`, `right`,
`space`, `f1` to `f12`, or one printable character, each led by any of
`ctrl+`, `alt+` and `shift+` in that order; any other name SHALL be
refused, naming it and flume's names (222).

#### Scenario: Key names

- **WHEN** `ctrl+c`, `shift+tab`, `esc`, `f12`, `ctrl+alt+x`, `é` and `space` are read as keys, and then `escape`, `alt+ctrl+x`, `f13` and `hyper+x`
- **THEN** the first seven are read and written back as `ctrl+c`, `shift+tab`, `esc`, `f12`, `ctrl+alt+x`, `é` and `space`, and each of the last four is refused naming it and flume's names (222)

### Requirement: A held submission is neither decided nor moved

A submission held where the forge refused its landing SHALL carry the
forge's words, or words saying the merge queue's record gives none, and
SHALL be neither decided nor one a round of its base's queue moves,
staying the place's open submission until it lands, goes back to the
queue, is withdrawn or is replaced; a held outcome SHALL decide nothing
(99, 112, 124, 125, 133; core.58).

#### Scenario: A round moves no held landing

- **WHEN** a submission's state is held with the forge's words
- **THEN** it is not open, so no round of its base's queue moves it, and it is none of the decided states, landed, failed, in conflict or withdrawn (112, 125)

### Requirement: The merge queue reads several branches at once

The merge queue seam SHALL answer read-submission for several branches
of one repository at once, each branch's newest submission in the
order the branches were asked, from one read of the merge queue; and
read-submission of one branch SHALL be that read of the one branch (99,
C.6).

#### Scenario: Two branches and one with nothing

- **WHEN** the fake merge queue holds a submission of `fix/one` and none of `fix/two`, and both are asked at once
- **THEN** the answer gives `fix/one` its submission and `fix/two` none, in that order, from one read (99)

### Requirement: The kinds seam reads a held statechart kind

The kinds seam SHALL read a statechart kind's held text and the stage
template's text into the engine's statechart and templates, and SHALL
refuse, naming why, a text it cannot read; a kinds profile that reads no
statechart kind SHALL refuse every one (84, 85, 176, core.2).

#### Scenario: A kinds seam that reads none

- **WHEN** a kinds seam that gives no reading of its own is asked to read a held statechart kind
- **THEN** it refuses, naming the kind (84, core.2)

### Requirement: Git's history gives a revision's files

Git's history SHALL give the path of every file a revision of a
repository holds, the same revision always giving the same files, and
nothing for a revision it does not hold (176, 178, section 9).

#### Scenario: Files at two revisions

- **WHEN** a branch's first commit adds `personas/a.md` and its second adds `personas/b.md`
- **THEN** the first revision's files name `personas/a.md` alone, and the second's name both (178)

### Requirement: The types of a statechart kind and its place

The seams SHALL pass a kind's statechart, each stage parameter of it, a session held as a stage of its place, and a statechart place's held engine state, answers and stage entries as types that round-trip through JSON, each field left out while empty (21, 103, 177).

#### Scenario: Round trips

- **WHEN** a statechart kind, a held session and a statechart place's held state are written and read back, and a kind and a held state that hold none are read
- **THEN** each reads back equal, and the last two read with no statechart, no session and no engine state (21, 177)

### Requirement: The agent seam names an account's home's variable

The agent seam SHALL name the variable of an account's environment
whose value is its program's configuration home, the folder the program
keeps its settings in under that account, and none by default, so a
profile that names none gives its accounts no home (56, 171, C.4).

#### Scenario: A profile that keeps the seam's defaults

- **WHEN** an agent profile that keeps the seam's defaults is asked which variable names an account's configuration home
- **THEN** it names none (56, C.4)

### Requirement: The drive store's operations

The drive store seam (`each-tool-keeps-its-own-store-for-each-drive`) SHALL give its store's id, `<store>_<drive>`; SHALL give each place that its events make and that is not removed, in order of its id, or why it cannot be read; SHALL give each move that it holds with no answer, in order of its id, or why it cannot be read; and SHALL commit a list of events in order, all or none, or say why not. It SHALL name no tool.

#### Scenario: A commit read back

- **WHEN** the drive store scenarios commit a place's `PlaceLaunched`, a `StageStarted` of its code stage and a `StageEnded` of that run
- **THEN** `places` gives the place with the code stage, its run under its id and number, and the run's end with its outcome

#### Scenario: A commit refused whole

- **WHEN** the scenarios' harness makes the store refuse commits, and a commit of two events is asked
- **THEN** the commit is refused with words, and once the store takes commits again, `places` gives neither event's change

#### Scenario: A move and its answer read back

- **WHEN** the drive store scenarios commit a place's `PlaceLaunched`, a `QuestionAsked` and a `MoveMade` of that question, and then the move's `MoveAnswered`
- **THEN** after the move, `places` gives the question with its id, its time and its moves and the place's move with no answer, and the moves with no answer give it; after its answer, `places` gives the move with its answer, and the moves with no answer give none

### Requirement: The drive store gives the places of some ids

The drive store seam SHALL give, by a set of ids, those of its places that the ids name, in order of id and with the facts that `places` gives, and none for an id that it does not hold, or why they cannot be read.

#### Scenario: Some places read by their ids

- **WHEN** the drive store scenarios commit two places, and read them by both ids, by one of their ids beside an id that the store does not hold, and by no id
- **THEN** the first read equals `places`, the second gives the one place, and the third gives none

### Requirement: The types of the drive store

The seam SHALL pass flume's events, each of one version of flume's store's schema, and a place as the store gives it: its id, its lease, the facts it was launched with, its end with its outcome and commit, its stages by their names, each with its runs and each run's ends, its questions with their ids, times, moves, holds and answers, and each move made on its questions with its answer. The place seam's reference to a place SHALL carry the place's drive.

#### Scenario: A place launched twice

- **WHEN** the drive store scenarios commit two `PlaceLaunched` events for one place, the second at another time
- **THEN** `places` gives the place once, launched at the first's time

#### Scenario: A place removed

- **WHEN** the drive store scenarios commit a place's `PlaceEnded`
- **THEN** `places` still gives the place, with its end

#### Scenario: A submission's place names its drive

- **WHEN** a place of an attached drive delivers its last stage over the fakes, and the fake merge queue takes its submission
- **THEN** the place the fake merge queue was given names that drive

### Requirement: The stores of the host's drives

The core SHALL reach the store of each drive through one interface, beside the drive store seam: the store of a drive by its id, which refuses each read and commit, naming the drive and why, where none is open for it; the store of the host by `host`; and the id of each drive whose store is open, in order of the id, never `host`, or why they cannot be read. It SHALL name no tool (`each-tool-keeps-its-own-store-for-each-drive`).

#### Scenario: A drive with no store

- **WHEN** the core asks the fake stores for the store of a drive that a test opened no store of, and reads its places
- **THEN** the read is refused, its words naming the drive

#### Scenario: Each drive's store

- **WHEN** a test opens the fake stores of `local` and `drv-a`, and the core asks for the drives
- **THEN** it reads `drv-a` and `local`, in that order, and each store's id is `flume_<drive>`

#### Scenario: The store of the host

- **WHEN** the test `the_fake_store_of_the_host_is_no_drive` asks the fake stores for the store of `host`, commits a message's `v4.Delivery` to it, and asks for the drives
- **THEN** the store's id is `flume_host`, it gives the delivery, the store of `local` gives none, and the drives read `local` alone

### Requirement: The host gives the drives that its attachments name

The host's facts SHALL give each drive that an attachment of the host names, by its id with its name where the attachment gives one, in order of the id, and none on a host that is not attached or whose attachments cannot be read. A drive that two attachments name SHALL take the name that the first gives, in the order of the accounts' ids.

#### Scenario: The fake host's drives

- **WHEN** the test `the_fake_host_scripts_its_attached_drives` sets the fake host's attached drives to `drv-b` and `drv-a`, and names `drv-a` `vpp`
- **THEN** the core reads `drv-a`, named `vpp`, and `drv-b`, with no name, and none where the test sets none

#### Scenario: The host's attachments

- **WHEN** the unit test `the_attached_drives_are_each_drive_an_accounts_host_toml_names` gives two accounts' `host.toml` files in a scratch accounts folder, naming `drv-b`, and `drv-a`, named `vpp`, and `drv-c`, then a third account's file naming `drv-a` and `drv-b`, each named `atlas`
- **THEN** the drives read are `drv-a`, named `vpp`, `drv-b` and `drv-c`, each with no name, before the third file and after it, and none from an accounts folder that does not exist

### Requirement: The merge queue's take

The merge-queue seam SHALL give take: given a place whose branch the
merge queue lands on and the revision its base stands at, the base,
named by its branch, submitted to the place's branch from the
repository with no worktree as its submitter, answered as a submit is
answered, with no wait on its verdict (117, 212; core.2).

#### Scenario: A take answered with no wait

- **WHEN** the seam's scenarios open `train/a` from `main`, move `main` on, and ask a profile to take `main` at its revision into `train/a`
- **THEN** the seam answers the submission it made with `main` as its branch and `train/a` as its target, undecided or decided, with no wait on its verdict (117, 212)

### Requirement: The merge queue's read-taken

The merge-queue seam SHALL give read-taken: given a repository, a
branch it lands on and that branch's base, the newest submission of the
base into the branch, whoever made it, with its state and the merge
queue's words, or none, or that it could not be read, never a
submission of the branch itself (99, 212; core.2).

#### Scenario: A take read until it lands

- **WHEN** a profile took `main` into `train/a`, and the seam's scenarios read-taken `train/a` from `main` until it is decided
- **THEN** each read gives that submission, its target `train/a`, until it reads landed with the commit `train/a` then stands at; and read-submission of `train/a` gives no submission of the take (99, 212)

#### Scenario: Nothing taken

- **WHEN** a profile opened `train/b` from `main` and took nothing into it
- **THEN** read-taken of `train/b` from `main` gives none (99, 212)

### Requirement: The merge queue's read-take

The merge-queue seam SHALL give read-take: given a repository, a branch
it lands on, that branch's base and an entry's id, that take as
read-taken gives the newest, a conflict at the base's revision taken; or
that it could not be read. It SHALL give none only where the merge queue
no longer holds the entry, and could not read where the records read may
be older than the entry. A profile that cannot read a take by its id
SHALL say it could not (99, 203, 212; core.2).

#### Scenario: A landed take read by its id

- **WHEN** the seam's scenario that reads a take until it lands reads it by its id once it landed
- **THEN** read-take gives the submission that read-taken gives (99, 212)

### Requirement: The types of a take

`flume-seams` SHALL hold `TakeHeld` on `HeldState`, `FixCause`'s take causes and `EndOf::Take`, each written and read back by its round trip (61, 203, 212).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes a held state with an open take, one with a landed take, a fix caused by a take's conflict and one by a take's failure, and an end of a take, and reads each back
- **THEN** each reads as written (61)

### Requirement: The terminal seam runs a command

The terminal seam SHALL offer `run`, which runs a command start's program in the place under its identity, as a program of a pane or a block and never as an agent of the terminal. `state`, `screen`, `close` and `tidy` SHALL reach a run as they reach an agent. A terminal that runs no command SHALL refuse a run with its words, as the seam's default does (`a-command-stage-runs-one-declared-command-in-place-of-an-agent`, `the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: A terminal that keeps the seam's default

- **WHEN** the unit test `a_terminal_that_keeps_the_seams_default_runs_no_command` asks a terminal that implements no `run` to run a command
- **THEN** the run is refused with words saying the terminal runs no command, and nothing is opened

#### Scenario: A run read and closed

- **WHEN** the terminal scenario "a run is read and closed as an agent is" runs a command under an identity over a terminal profile or the fake, runs it again under that identity, reads its state, and closes it
- **THEN** the second run is refused while the first is live, the state reads stopped only once the program no longer runs, and a close that the terminal refuses reports no end that did not happen

### Requirement: The store reads a file of a place's own folder

The store seam SHALL offer `read_file`, which gives the text of a file under a place's own folder by its absolute path, and none where the file is absent or the path lies outside the folder (`a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`).

#### Scenario: A file of the folder read back

- **WHEN** the store scenario "a file of a place's folder is read back as written" writes a file under a place's folder, reads it, reads a path the folder does not hold, and reads a path outside the folder
- **THEN** the first read gives the text as written, and the other two give none

### Requirement: The host names flume's launcher

The host SHALL give `launcher`, flume's own executable by its absolute path, which a command start's run script runs as flume's launcher and to tell flume its exit (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: The launcher by its path

- **WHEN** the unit test `the_real_host_names_its_own_executable` asks the real host for its launcher
- **THEN** it answers an absolute path to the running executable

### Requirement: The types of a command stage

The seams SHALL pass a command stage's command and its program, a launch's and a place's parameters, a start marked a command's, a run's exit, output and the state its kind took the exit to, the stage states `failed` and `exited`, and the wait for a failed command stage as types that round-trip through JSON, each field left out while empty (`a-place-keeps-its-kind-and-binding-as-its-launch-resolved-them`).

#### Scenario: Round trips

- **WHEN** the unit test `a_held_state_with_a_command_stage` writes a statechart kind with a command stage, a place with parameters, a command's start, a failed run's end and a place waiting on a failed command stage, and reads each back
- **THEN** each reads back equal

### Requirement: The agent seam says which parts its profile builds

The agent seam SHALL give, for its program, which of the parts a profile may degrade its profile builds from the program's own record; every other part is degraded, read as its part says. None SHALL be built by default. Whether a profile offers send-back and on-quiet, gives a channel, reports windows and reads its mode back SHALL be read from its parts, and a part not built SHALL be answered the lesser way where it is asked (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: A profile that builds no part

- **WHEN** the unit test `a_profile_that_keeps_the_seams_defaults_builds_no_part` asks an agent profile that keeps the seam's defaults for its parts
- **THEN** each of the fifteen is degraded, in their order, each with how flume reads it; and it offers neither send-back nor on-quiet, gives no channel, reports no windows and reads no mode back

#### Scenario: A profile's answers agree with its parts

- **WHEN** the agent seam's scenarios run against a profile: the fake agent building every part, starting through the launcher, reading the four from its terminal, carrying none, taking no own settings, passing no instructions, reporting no windows and offering no hooks
- **THEN** its parts name each of the fifteen once; send-back, on-quiet, the notice, windows and the mode's read-back are offered exactly where its parts build them; and each part it does not build answers the lesser way: started, received, asking, own work, spent and windows unknown, last words none, guard and carry not offered, own settings given refused and no key reserved

### Requirement: The type of a part

The seams SHALL pass one type for a part a profile may degrade, which SHALL serialize to its word and back unchanged: `started`, `received`, `asking`, `own_work`, `last_words`, `spent`, `windows`, `send_back`, `guard`, `on_quiet`, `notice`, `mode`, `instructions`, `carry` or `own_settings`. A word that is no part SHALL be refused naming it. Each part SHALL give its name and how flume reads it where its profile does not build it, naming no tool (`code-outside-a-profile-names-no-tool`).

#### Scenario: Each part written and read

- **WHEN** the unit test `each_part_reads_back_from_its_word` writes each of the fifteen parts to JSON and reads it back, and reads the words `colour`, `ended` and `deliver` as parts
- **THEN** each reads back unchanged from its word, and `colour`, `ended` and `deliver` are each refused naming it

#### Scenario: A part's name and its lesser reading

- **WHEN** the same test reads the names of `send_back`, `own_work` and `own_settings`, and how flume reads `carry`, `own_work`, `started` and `notice` where a profile does not build them
- **THEN** the names are `send-back`, `own work` and `own settings`; carry reads as not offered, a stage whose agent stopped at its account's usage limit starting afresh; own work as read from the terminal, none once two settles a minute or more apart read the agent waiting; the notice as typed by the terminal once the agent waits; and started as read from flume's launcher, once the terminal reads the program running in the process its word names

### Requirement: The agent seam takes a model or refuses it, and names its program's kind

The agent seam SHALL say whether its program takes a name as its model, refusing every name by default in words saying its profile names no way to give a model. It SHALL name its program's kind, by which a terminal that starts a known agent program names it, none by default. Its command SHALL pass the model the settings hand it as its profile's way gives it, and none where they give none (`a-model-and-an-effort-are-the-programs-own-words-passed-as-written`).

#### Scenario: A profile that keeps the seam's defaults

- **WHEN** the unit test `a_profile_that_keeps_the_seams_defaults_takes_no_model` asks an agent profile that keeps the seam's defaults of the model `large` and its kind
- **THEN** it refuses `large` in words naming it, and names no kind

#### Scenario: The fake's models over the seam's scenarios

- **WHEN** the agent seam's scenarios run against the fake agent, once taking every model and once scripted to take none
- **THEN** the first takes `large` and its command passes `--model large`, the second refuses `large` in the seam's default words, and each names the kind `agent`

### Requirement: The settings carry a model and an effort per program

`Settings` SHALL carry its model and its effort each as one value or a table of programs, each taken whole by `Settings::under`, the agent's entry its program's. Each SHALL serialize to JSON as the string or the object it was written as, and read back unchanged. A table that names no program SHALL be refused where it is read (`an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order`).

#### Scenario: A held state with a model's table and an effort's

- **WHEN** the unit test `a_held_state_with_a_models_table_and_an_efforts` writes and reads a held state whose launch gives the model `{ agent = "large", other = "small" }` and the effort `{ agent = "high" }`, and whose kind gives the model `medium`
- **THEN** it reads back unchanged, the entry for `agent` is `large` and for `nonesuch` none, and a state written with the model `"medium"` alone reads it as one value

#### Scenario: A table that names no program

- **WHEN** the same test reads a model from the JSON object `{}`
- **THEN** it is refused, saying the table names no program

### Requirement: The terminal seam says whether it starts a kind

The terminal seam SHALL say whether it can start a program of a kind now, under the login environment with a given environment over it, starting every kind by default, a refusal in its tool's words (`flume-refuses-a-launch-that-asks-for-more-than-it-runs`).

#### Scenario: A terminal that keeps the seam's default

- **WHEN** the unit test `a_terminal_that_keeps_the_seams_default_starts_every_kind` asks a terminal profile that keeps the seam's default whether it starts `agent` and `amp`
- **THEN** it starts each

### Requirement: An agent's command carries the launcher's words

An agent's command SHALL carry the words that run its program through flume's launcher: the launcher's program and its arguments, after which a terminal puts the program and its arguments. It SHALL carry none by default, and left out of the JSON while none (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: A command with the launcher's words and one without

- **WHEN** the unit test `a_command_carries_the_launchers_words` writes and reads a command naming the launcher `/opt/flume/bin/flume` with `ack launched --`, and one naming none
- **THEN** each reads back unchanged, and the second's JSON holds no launcher

### Requirement: The terminal seam reads the process an agent's program runs in

The terminal seam SHALL give the process the terminal reads running an agent's program, by its id; that nothing runs it, where the agent's part holds no such process or is gone; or unknown, in the terminal's words. A terminal that reads no process SHALL answer unknown, saying so: the seam's default (`the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: A terminal that keeps the seam's default reads no process

- **WHEN** the unit test `a_terminal_that_keeps_the_seams_default_reads_no_process` asks a terminal that answers only the seam's required operations for the process of an agent
- **THEN** it answers unknown, saying the terminal reads no process

#### Scenario: The process's answers in JSON

- **WHEN** the unit test `a_programs_process_reads_back` writes and reads a process read running as 41, nothing running, and unknown with words
- **THEN** each reads back unchanged

### Requirement: The terminal seam sends and watches the turn

The terminal seam SHALL send text to an agent as its send does, its held input cleared first, and answer that it saw the turn the sending began, the agent working or asking, within a bound it is given; that it saw none, with its words; or a refusal. A terminal that reads no turn SHALL refuse it, saying so, with nothing typed: the seam's default (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: A terminal that keeps the seam's default reads no turn

- **WHEN** the unit test `a_terminal_that_keeps_the_seams_default_reads_no_turn` asks a terminal that answers only the seam's required operations to send `go` to an agent and watch its turn
- **THEN** it refuses, saying it reads no turn a sending began

#### Scenario: A watched send's answers in JSON

- **WHEN** the unit test `a_watched_sends_answers_read_back` writes and reads a turn seen, a turn not seen with words, and a refusal with words
- **THEN** each reads back unchanged

### Requirement: The store writes a file of a place's own folder once

The store seam SHALL write a file under a place's own folder only where none stands, whole, and SHALL give the text that stands where one does, writing nothing. A path outside the folder SHALL be refused (`a-places-own-folder-holds-what-its-stages-write-for-flume-and-goes-with-it`, `every-act-of-flume-is-safe-to-repeat`).

#### Scenario: A file written once

- **WHEN** the store scenario "a file of a place's folder is written once" writes a file under a place's folder once, writes it again with other text, and writes a path outside the folder
- **THEN** the first writes it; the second writes nothing and gives the first text, which a read gives back; and the third is refused

### Requirement: The drive store gives its sync

The drive store seam SHALL give its store's sync, read with no call to the network: none, where the store has no backend and nothing of it leaves the host; or the cloud's, with whether its socket to the cloud is open, how many of its events wait to go, its sync's last error with its words and when it happened, and the cloud's refusal that stops its asks for a sync token. A store that cannot give its sync SHALL say why. The seam SHALL name no tool.

#### Scenario: A store with no backend

- **WHEN** the drive store scenario `a store with no backend syncs with nothing` reads the sync of the store that its harness opens with no backend, before and after a commit, against the fake drive store and against the LiveStore profile
- **THEN** each read gives none

### Requirement: The drive store says which versions it speaks

The drive store seam SHALL say whether its store's commit takes events of a version of flume's store. A store SHALL speak each version that flume-events gives, and no other, unless a test opens it speaking fewer. The seam SHALL name no tool (`flume-events-lists-the-versions-the-cloud-speaks-apart-from-those-its-schema-holds`).

#### Scenario: A store as the cloud speaks it

- **WHEN** the drive store scenario `a store speaks the versions it was opened with` asks the store as the harness opens it which versions it speaks, and commits to it a `v4.Delivery`, a `v10.LaunchDeclined`, a `v3.PlaceLaunched` and a `v8.StageStarted` of that place
- **THEN** it speaks each version flume-events gives and not the next, takes all four, gives the delivery among its delivery events after 0, and gives the one place, with its stream, its priority and its run

### Requirement: The types of an unread report

The held state SHALL hold an end `of` `unread`, with its stage, its start's number, `since`, when its agent was first read unread, and `unread`, what flume could not read of it. Its key SHALL be `unread/<stage>/<start>`, a stage name that holds `/` among them, read back from that token alone (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: An unread report

- **WHEN** the unit test `an_unread_report_reads_back` writes and reads an unread report of `code`'s start 2 and a held state holding it, and reads the keys `unread/code/2` and `unread/talk/east/3`
- **THEN** each reads back unchanged, the end keys as `unread/code/2`, and the second key names the stage `talk/east` and start 3

#### Scenario: A key in another form

- **WHEN** the unit test `a_key_in_another_form_is_refused` reads `unread/construct`, `unread//1`, `unread/construct/one` and `unread/construct/01`
- **THEN** each is refused, naming the forms

### Requirement: The drive store gives its host's delivery events after a number

The drive store seam SHALL give the events of version 4 that the host's copy of the store committed after a number, each with its number in the store's settled order, the numbers rising, or why the store cannot be read. A store that wraps another SHALL forward it, and the socket's client SHALL ask flume host for it (`a-reader-keeps-its-own-position`, `each-command-of-flume-asks-flume-host`).

#### Scenario: The drive store's delivery events over the fake and the profile

- **WHEN** the drive store scenario `delivery_events_after_a_number` commits a place's launch, two `v4.Delivery` events and a `v4.Handover`, and reads the delivery events after 0, then after the first delivery's number
- **THEN** the first read gives the three in order with rising numbers and no event of version 1, and the second gives the second delivery and the hand-over alone

#### Scenario: Through flume host's socket

- **WHEN** the unit test `a_deliveries_ask_gives_the_stores_delivery_events` commits a `v4.Delivery` to `local` through flume host's socket and asks `deliveries` naming `local` after 0
- **THEN** the answer gives the delivery with the number the store gave it, as the open store gives it

### Requirement: The claims of hand-overs in flight are a seam that flume host holds

`flume-seams` SHALL hold the claims seam: claim a delivery for a recipient, refused where a claim of it stands; read the claims that stand; mark a claim's send answered; and let go of a claim. flume host SHALL implement it in its memory, the socket's client SHALL ask flume host for each call, and the fakes SHALL hold their claims in memory (75; core.4).

#### Scenario: A claim through the seam

- **WHEN** the claims scenario `a_claim_stands_until_it_is_let_go` claims a delivery for `ops` twice, marks the first answered, reads the claims and lets go of it, over the fake and over flume host's socket
- **THEN** the second claim is refused, the read gives one claim answered, and after the let-go no claim stands

### Requirement: The type of a place's token and an end's recorded delivery

`flume-seams` SHALL hold `PlaceRecord::token`, and on each end whether its delivery is recorded, each written and read back by its round trip; an end SHALL hold no deliveries of an earlier form and no notice claim (43, C.7; core.4).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes a place's record with a token and an end whose delivery is recorded, and reads each back
- **THEN** each reads as written

### Requirement: The claim store names an origin and reads a round

The claim store SHALL be one interface beside the nine of Part B, apart from the claims of hand-overs in flight. It SHALL say whether it serves a repository's folder on a drive, or refuse with its words, and SHALL read the person's round on an origin once, on a drive, waiting for nothing. It SHALL give the kinds of claims its store keeps. It SHALL name no tool (`code-outside-a-profile-names-no-tool`).

#### Scenario: An origin named and refused

- **WHEN** the claim store scenarios `a repository is served` and `a repository is refused` run
- **THEN** the first is served, and the second gives the store's words

#### Scenario: A round read once

- **WHEN** the claim store scenarios `a round that waits`, `a round accepted`, `a round sent back with its notes`, `a round dropped` and `a read that cannot run` run, each over an origin its harness sets
- **THEN** each reads the round once and gives, in turn, the versions that wait, an end accepted with its act, an end sent back with its notes, an end dropped with its act, and the words of the read that could not run

#### Scenario: The kinds of claims

- **WHEN** the claim store scenario `the kinds of claims` runs
- **THEN** the seam gives the kinds its harness's store keeps, each once

### Requirement: The claim store says whether a person noted a version

The claims seam SHALL say whether a person wrote a note on a version, sent or not, on a drive, or give the words of a read that could not run. A store that says nothing of notes SHALL count as one that holds a note on the version.

#### Scenario: A version noted, and one that is not

- **WHEN** the claim store scenario `whether a person noted a version` reads a version that waits with no note, one that ada noted, and then one where the store cannot be read
- **THEN** the first has none, the second has one, and the third gives the words

### Requirement: The claim store reads the round on one version

The claim store SHALL read the person's round on one version once, on a drive, waiting for nothing. It SHALL give the act that closed the version also while others of its origin wait. Where a newer draft took the version's place, it SHALL give the round on that draft.

#### Scenario: The round on one version

- **WHEN** the claim store scenario `the round on one version` reads a version sent back while another of its origin waits, the one that waits, and then a version where the store cannot be read
- **THEN** the first reads ended sent back with its act, the second reads waiting, and the third gives words

### Requirement: The claim store gives the entry that proposed a version

The claim store SHALL give the entry of its log on a drive that proposed a version, or the words of a read that could not run (`a-deliverable-counts-only-when-made-since-its-stages-last-ask`).

#### Scenario: The entry of a version

- **WHEN** the claim store scenario `the entry that proposed a version` runs
- **THEN** the seam gives an entry past the log's last before the version was proposed, and words where the read cannot run

### Requirement: The claim store withdraws a version for its author

The claim store SHALL withdraw a version on a drive, with a reason, in the name of the agent that proposed it (`the-author-of-a-proposal-withdraws-it`). It SHALL answer that it withdrew it; that the version was closed already; that a person proposed it; or, in words, why it could not. It SHALL change nothing but in the first case.

#### Scenario: A version withdrawn

- **WHEN** the claim store scenario `a version withdrawn for its author` withdraws a version that waits, withdraws it again, and then withdraws where the store cannot be read
- **THEN** the round reads ended dropped by one act `withdrawn` of no person with the reason, the second answers that it was closed and adds no act, and the third gives words

#### Scenario: A version that no agent withdraws

- **WHEN** the claim store scenario `a version that is no agent's to withdraw` withdraws a version that ada proposed, and one that ada accepted
- **THEN** the first answers that a person proposed it and it waits still, and the second that it was closed, its accept as it was

### Requirement: The claim store names the files that move with it

The claim store SHALL name the files that change with each entry of its store on a drive, and with no read of it, or none (`news-from-outside-wakes-a-tool-and-decides-nothing`).

#### Scenario: A store that names its files

- **WHEN** the unit test `an_answer_in_the_claim_store_wakes_the_stage_that_waits_on_it` runs over a claim store that names its log
- **THEN** flume host watches that file, and its change wakes the stage

### Requirement: The types of a round

A round's read SHALL be waiting, with each version that waits; ended, with its end and its acts; or could not read, with its words. An end SHALL be accepted, sent back or dropped. An act SHALL give its word, entry, person, time, reason, versions and notes. A note SHALL give its name, claim, version, paragraph and words, and its selected words with the words before and after them, or none.

#### Scenario: A send back with a note on selected words

- **WHEN** the claim store scenario `a round sent back with its notes` reads the send back its harness made by ada, closing one version, with a note on paragraph 3 of it holding the words "say what a drive is" and the selected words "a drive"
- **THEN** the read is ended sent back, with one act `sent_back` by ada, its entry and its time as the harness made them, the one version, and the note with its name, its claim, that version, paragraph 3, its words, and its selected words "a drive" with the words before and after them

### Requirement: The host gives a start's hold and ends it

The host SHALL give a start's hold by the start's secret: the words a terminal starts its program after, and the scope they make, none of either where the host has no scope, and, where the host holds its starts in scopes and could make none, why (`a-memory-kill-ends-only-the-work-it-kills-in`). It SHALL end a start's hold by the start's secret, answering ended, or the processes it left in its words (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: The types of a hold

- **WHEN** the unit test `a_hold_round_trips` writes and reads a hold with words and a scope, one with neither, and one with neither and why the host made no scope, an end answered ended and one that left `41 sleep`
- **THEN** each reads back unchanged, and the hold with neither writes no words, no scope and no why

### Requirement: An agent's command carries its hold's words

An agent's command, and a run's, SHALL carry its hold's words, which a terminal puts before the launcher's words and the program. It SHALL carry none by default, and left out of the JSON while none (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A command with its hold's words and one without

- **WHEN** the unit test `a_command_carries_its_holds_words` writes and reads a command whose hold's words are `/usr/bin/systemd-run --user --scope --` beside the launcher's words, and one with none
- **THEN** each reads back unchanged, and the second's JSON holds no hold

### Requirement: A place records its starts' holds

A place's held state SHALL record each start's hold: the start's identity, its secret, the scope its hold made, why the host made none where its hold says why, and when the host answered its end ended. None SHALL be written while there is none (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: Round trips of a place's holds

- **WHEN** the unit test `a_places_holds_round_trip` writes and reads a place holding one hold with a scope that is ended and one with no scope, with why the host made none, that is not
- **THEN** each reads back unchanged, and the hold with a scope writes no why

### Requirement: The claim store reads the sends after a position

The claim store SHALL read, once on a drive and waiting for nothing, each send of the person's notes after a position, the oldest first, with its store's last entry, which a reader keeps as its next position (`a-reader-keeps-its-own-position`). It SHALL name no tool (`code-outside-a-profile-names-no-tool`).

#### Scenario: The sends after a position

- **WHEN** the claim store scenario `the sends after a position` runs, its harness having made a send of two notes after a first send, and reads after the first send's entry
- **THEN** the read gives the second send alone, and a last entry at or after its entry

#### Scenario: No send

- **WHEN** the claim store scenario `no send after the last entry` reads after the last entry a first read gave
- **THEN** the read gives no send, and the same last entry

#### Scenario: A read of the sends that cannot run

- **WHEN** the claim store scenario `a read of the sends that cannot run` runs, its harness making the store unreadable
- **THEN** the read gives the words of the read that could not run

### Requirement: The types of a send

A read of the sends SHALL be read, with the last entry and each send; or could not read, with its words. A send SHALL give its entry, person, time and notes. A sent note SHALL give its name, claim, version, paragraph, words, person, its selected words with the words before and after them or none, and the origin of the version it is on or none.

#### Scenario: A sent note on selected words

- **WHEN** the claim store scenario `the sends after a position` reads ada's send of a note on paragraph 3 of a version its harness proposed under an origin, holding the selected words "a drive"
- **THEN** the note gives its name, claim, version, paragraph 3, its words, ada, "a drive" with the words before and after them, and that origin

### Requirement: The merge queue's claim of a worktree and its release

The merge-queue seam SHALL give claim-worktree: a place's worktree claimed, with its branch, for flume host as its one submitter, answered taken, or refused with the merge queue's words. It SHALL give release-worktree: that claim ended, answered released, or refused with its words. A profile that offers neither SHALL answer each not offered, and the core SHALL then ask that place's claim no more while flume host runs (`a-worktree-names-its-one-submitter`).

#### Scenario: A claim stands until its release

- **WHEN** the seam's claim scenario `a claim stands until its release` claims a place's worktree on `fix/one`, claims it again, and then releases it
- **THEN** each claim is answered taken, the release is answered released, and a submit of the place after the release is taken as one from a worktree no claim names

#### Scenario: A profile that offers no claim

- **WHEN** the engine scenario `submitters: a merge queue that offers no claim is asked once` launches a fix over a fake merge queue scripted to offer no claim, and settles it twice
- **THEN** the launch is taken, its first stage starts, and the fake logged one claim, at the launch, and none at the settles

### Requirement: The submitter is a seam that flume host holds

`flume-seams` SHALL hold the submitter seam: one act of a place's submitter, a claim of its worktree, a submit with whether it is a caller's retry, a take or the release of its claim, named by the act and the place, answered once made or with the words why not. flume host's client SHALL ask flume host's socket for each act, and the fakes SHALL record each act (`a-worktree-names-its-one-submitter`).

#### Scenario: Each act through the seam

- **WHEN** the unit test `a_commands_retry_is_submitted_by_flume_host` retries a delivered place's submission through an engine whose submitter is flume host's client
- **THEN** flume host's engine made the submit, and the command's engine made no call of the merge-queue seam's submit

### Requirement: The types of a worktree's claim and a submitter's act

`flume-seams` SHALL hold a claim's answer, taken, refused with its words or not offered; a release's answer, released, refused with its words or not offered; and a submitter's act, its act and its place, a submit's with whether it is a retry. Each SHALL be written and read back by its round trip (`a-worktree-names-its-one-submitter`).

#### Scenario: Round trips

- **WHEN** `round_trip.rs` writes each answer of a claim and of a release, and each act of a submitter, and reads each back
- **THEN** each reads as written

### Requirement: The drive store gives its live controls

The drive store seam SHALL give each live control that its store holds, in the store's settled order, each with its id, its act and its time, and each answer of it with whether it was done, its words, its host and its time; or why the controls cannot be read. A live control SHALL change no place that it gives, but a move's first answer, where done, SHALL give its place the move's stream, its launch keeping its own. It SHALL name no tool.

#### Scenario: A control and its answers read back

- **WHEN** the drive store scenario `a_control_and_its_answers` commits a place's `v3.PlaceLaunched` in `work`, a `move` of it to `personal` and the move's answer not done naming `hst-a`, then a second `move` of it to `personal` and that move's answer done naming `hst-a`, then that move's answer not done naming `hst-b`
- **THEN** after the first move and after its answer, `places` gives the place in `work`, as its launch made it; after the second move's answer, the controls give it answered done by `hst-a` alone, and `places` gives the place the stream `personal`, its launch's stream `work`; and the last commit takes nothing

### Requirement: The drive store gives each launch's offers, takes and declines

The drive store seam SHALL give, for each launch that its settled events offer: its newest offer's facts, its newest lease's number and the newest expiry offered at it, each settled take of each lease in the store's order with its place, host and time, and each settled decline with its host, reason and words; or why the store cannot be read. A store that wraps another SHALL forward it, and the socket's client SHALL refuse it, since flume host alone reads offers.

#### Scenario: Offers, takes and declines over the fake and the profile

- **WHEN** the drive store scenario `offers_takes_and_declines_in_settled_order` commits planning's offer at lease 1, an offer at lease 1 with a later expiry, the takes of lease 1 by the hosts `b` and then `a`, an offer at lease 2 and the host `a`'s decline of lease 2, and reads the offers
- **THEN** the launch's newest lease is 2 with its expiry, lease 1 holds the takes of `b` and `a` in that order, lease 2 holds `a`'s decline, and the offer's facts are lease 2's

### Requirement: The drive store gives apart the offers that do not read

The drive store seam SHALL give each settled offer, take and decline that does not read, and that no later offer of its launch stands in for, with why. A store that takes only events that read SHALL give none, the default, and a store that wraps another SHALL forward it.

#### Scenario: A store that holds a refused offer

- **WHEN** the unit test `an_offer_that_its_schema_refuses_holds_up_no_other` asks the drive store's profile for them, through the store that flume host wraps it in, once it holds a refused offer and once a good one of the same launch followed
- **THEN** the first answer names the refused offer's launch, and the second is none

### Requirement: The drive store gives one launch's offer by its id

The drive store seam SHALL give the offers, takes and declines of one launch by its id, as it gives them among every launch's, or none where no settled event offers it. The drive store's profile SHALL read no other launch's events for it, so what a place's lease costs does not grow with the launches beside it.

#### Scenario: One launch by its id

- **WHEN** the test `the_profile_reads_offers_takes_and_declines_in_settled_order` asks the profile for the launch by its id, and for an id that no event offers
- **THEN** the first answer is what the offers give of the launch, and the second is none

### Requirement: The host gives its clone of a repository

The host seam SHALL give the folder of the host's one clone of a repository by its `owner/name`, the folder that holds the clone's bare repository under the root of clones that the host's configuration names, or none where there is no clone there. It SHALL name no tool (`flume-hosts-clone-is-the-hosts-one-clone-of-a-repository`).

#### Scenario: The fake host's clones

- **WHEN** a test sets the fake host's clone of `acme/atlas` to a scratch folder
- **THEN** the core reads that folder for `acme/atlas`, and none for `acme/other`

### Requirement: The merge queue's checks

The merge-queue seam SHALL give checks: for a place, the command that
runs in its worktree the checks its merge queue names for what the
place's head touched against its base, with nothing after it. Forming it
SHALL create no entry, move no branch and run nothing, and flume SHALL
run none of it and read nothing it reports
(`an-agent-checks-its-places-changes-with-the-merge-queues-own-command`,
`flume-runs-in-a-place-only-its-readiness-teardown-agents-and-commands`).

#### Scenario: Checks formed for two bases

- **WHEN** the seam's scenarios ask a profile for the checks of a place on `main`, then of a place on `train/a`
- **THEN** each answer is one command naming the place's own base, the two differ only in the base, and read-submission of either branch gives no submission after them

### Requirement: The merge queue seam reads the copy

The merge queue seam SHALL give `base_held`, a base where its profile
says it lives as the host's copy holds it, and `copies`, the age of
each remote's copy of a repository as the merge queue keeps it, each
with no call to a remote. It SHALL read no head where a remote holds
it: an act alone, a launch's base, a launch from a take, a move, a
submit and a take, asks the host's fetcher for that head, never an
offer's decision
(`sluice-host-alone-fetches-and-only-when-an-act-asks`; 126).

#### Scenario: The calls of reads under load

- **WHEN** 100 rounds of a settle, a status of every place, a status of each of five live bolts, a status of the repository, a wake of a live role's address and a decision of a drive's offers, with one offer into a stream with no room, run over the fakes, six seconds of the fake host's clock apart
- **THEN** the fake fetcher logs no `head` and no `record_default_branch` for them, the offer's base is read with `base_held` at each decision, and the offer is declined once, naming `room`

### Requirement: The merge queue seam reads a repository once

The merge queue seam SHALL give `read_repository`: the newest
submission of each branch asked, as read-submission gives them, and
the copies of the repository, as copies gives them, in one read, so a
status reads each repository's merge queue once. With no branch asked,
it SHALL read no submission
(`sluice-host-alone-fetches-and-only-when-an-act-asks`; 58).

#### Scenario: A repository's read with no branch

- **WHEN** the unit test `a_repository_is_read_with_its_copies_and_only_the_branches_asked` asks the fake merge queue, which keeps the seam's own `read_repository`, with no branch, then with two
- **THEN** the first gives no submission and the repository's copies, reading no submission, and the second gives one submission for each branch, read once

### Requirement: The drive store gives its launch and end events after a number

The drive store seam SHALL give the `PlaceLaunched` and `PlaceEnded` events that the store's settled order holds after a number, every writer's, each with its number in that order, the numbers rising, or why the store cannot be read. A store that wraps another SHALL forward it, and the socket's client SHALL ask flume host for it (`a-reader-keeps-its-own-position`, `each-command-of-flume-asks-flume-host`).

#### Scenario: The drive store's launch and end events over the fake and the profile

- **WHEN** the drive store scenario `launch_and_end_events_after_a_number` commits a place's launch, a run's start, a `v4.Delivery`, the place's end and a second place's launch, and reads the launch and end events after 0, then after the end's number
- **THEN** the first read gives the two launches and the end in the order they were committed, with rising numbers, and no run and no delivery; the second gives the second place's launch alone

#### Scenario: Through flume host's socket

- **WHEN** the unit test `a_launches_ask_gives_the_stores_launch_and_end_events` has a place's launch and its end in the store of `local`, and asks `launches` of flume host's socket naming `local` after 0, then after the launch's number
- **THEN** the first answer gives the launch and the end with the numbers the store gave them, as the open store gives them, and the second gives the end alone

### Requirement: The agent seam names the tasks of its own work

The agent seam SHALL give each task of an agent's own work that runs, with its id, its description and since when it runs by the host's clock, written `{"id", "description", "since"}`, the last two left out while none. A profile that names no task SHALL give none, and the core SHALL ask for the tasks only where the profile builds own work and reads it running (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: A task of own work

- **WHEN** the unit test `an_own_task_reads_back` writes and reads a task `b1` described `run the suite` since 1 000, and a task `b2` with neither
- **THEN** each reads back unchanged, the second written `{"id":"b2"}`

### Requirement: The types of an own-work report

The held state SHALL hold an end `of` `own_work`, with its stage, its start's number, `since`, when its agent was first read waiting on its own work, and `tasks`, each task its profile named. Its key SHALL be `own-work/<stage>/<start>`, a stage name that holds `/` among them, read back from that token alone (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: An own-work report

- **WHEN** the unit test `an_own_work_report_reads_back` writes and reads an own-work report of `code`'s start 2 and a held state holding it, and reads the keys `own-work/code/2` and `own-work/talk/east/3`
- **THEN** each reads back unchanged, the end keys as `own-work/code/2`, and the second key names the stage `talk/east` and start 3

#### Scenario: An own-work key in another form

- **WHEN** the unit test `a_key_in_another_form_is_refused` reads `own-work/construct`, `own-work//1` and `own-work/construct/one`
- **THEN** each is refused, naming the forms

### Requirement: A start holds since when its agent waits on its own work

A start's held record SHALL carry since when the settles have read its agent waiting, asking no one, with its own work running; none while they read it otherwise. It SHALL be left out of the JSON while none (`flume-keeps-its-held-state-on-its-host-outside-every-repository`).

#### Scenario: A start whose agent waits on its own work

- **WHEN** the unit test `a_start_on_its_own_work_reads_back` writes and reads a start whose agent a settle first read waiting on its own work at 100, and a start with none
- **THEN** the first reads back with `own_work_since` 100, and the second reads none and is written without the field

### Requirement: Git's history names a branch the copy holds

Git's history SHALL give a branch the host's copy names, with no call to a remote and no git process: the branch the repository's own `HEAD` names where it or origin's copy of it holds a commit, else the first by name of origin's branches the copy holds, else the first of its own, and none where it holds no branch (`flumes-reads-start-no-git-process`; 20).

#### Scenario: The history scenarios of a named branch

- **WHEN** the history scenario "a branch the copy names" runs over the fakes and over git, reading a repository whose copy names no default branch of `origin`
- **THEN** the default branch is none and the named branch is the one the repository was made with, `main`

#### Scenario: A bare clone whose HEAD names no branch it holds

- **WHEN** the unit test `a_named_branch_is_heads_else_origins_first` reads a bare clone made by `git init --bare` and a fetch of `main` and `train`, its `HEAD` naming `master`, then names `train` as its `HEAD`, then reads a bare repository that holds no branch
- **THEN** the clone names `main`, then `train`, and the empty repository names none

### Requirement: The kinds seam reads a binding at a named branch

The kinds seam SHALL give a repository's binding at a named branch as the host's copy holds it, `origin/<branch>` as the last fetch left it, else the repository's own branch, with no call to a remote; a profile that reads none SHALL refuse (`flumes-reads-start-no-git-process`; 20).

#### Scenario: A binding at a branch the copy names

- **WHEN** the test `the_binding_is_read_at_a_branch_the_copy_names` reads the binding of a clone whose copy names no default branch of `origin`, which is out of reach, at its default branch, then at `main`
- **THEN** the first read is refused naming no default branch, the second gives origin's `main`'s binding as the copy holds it, and the tracking ref does not move

### Requirement: The merge queue's refresh

The merge-queue seam SHALL give refresh: for a place, the one-line command that has the merge queue's resident bring the host's copy of the place's repository up from its remotes, which a refusal of a call to a remote quotes; or none where its profile names none. Forming it SHALL ask the merge queue nothing and run nothing. It SHALL NOT say whether flume fetches for itself: the host's fetcher says that (`flume-reads-whether-a-host-runs-sluice-from-one-fact`).

#### Scenario: A profile that names no refresh

- **WHEN** the unit test `a_merge_queue_names_no_refresh_unless_its_profile_does` asks a merge queue that gives only the seam's required parts for the refresh of a place
- **THEN** it gives none

### Requirement: The fetcher seam reads a head for an act

The fetcher seam SHALL answer the head of a branch on a remote now, for a launch, a move, a submit or a take: its revision, that the remote lacks the branch, that the repository has no such remote, or a refusal naming why. It SHALL record a default branch that the copy lacks, at a launch's ask, and give the age of each copy it keeps, with no call (`sluice-host-alone-fetches-and-only-when-an-act-asks`, points 7 and 10).

#### Scenario: The fetcher's scenarios over the fake

- **WHEN** the fetcher seam's scenarios run against the fake fetcher: a head on `origin` the fake git holds, one it lacks, one on a remote the repository lacks, one the fake refuses, a record of a default branch, and the copies after a launch
- **THEN** each answers as its scenario says, and the fake's log gives each ask with its act in order

### Requirement: The place seam takes up a kept branch

The place seam's take-up SHALL make a worktree at a place's location on
a branch that stands, with no hook run, only where the branch's head is
the head it is given. It SHALL refuse where the branch stands at another
head or stands not, naming the head it stands at or that none stands,
and where something stands at the location. A refused take-up SHALL
leave the branch where it stood and nothing of its own at the location
(78, 83; `one-live-place-for-each-repository-kind-and-name`).

#### Scenario: Take-up over each place profile

- **WHEN** the place seam's scenario `place: take-up makes a worktree on a branch that stands at the head named, and refuses another head, a branch that stands not and an occupied location` runs against the fake and against the git worktree profile
- **THEN** the worktree reads the branch at the head named, a take-up naming another head is refused naming the branch's head, one of a branch that stands not is refused, one over an occupied location is refused, and after each refusal the branch's head and the location are as they stood (78, 83)

### Requirement: The place seam moves a kept branch aside

The place seam's set-aside SHALL move a branch to another name with every commit it holds, and answer its head there. It SHALL refuse where a branch of the new name stands or the branch stands not, and leave each branch where it stood (`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: Set-aside over each place profile

- **WHEN** the place seam's scenario `place: set-aside moves a branch to another name at its head, and refuses a name that is taken and a branch that stands not` runs against the fake and against the git worktree profile
- **THEN** the branch stands under its new name at the head it had and no more under its old one, and after each refusal both branches stand at the heads they had

### Requirement: The fetcher's refresh

The fetcher seam SHALL give refresh: the one-line command that has the host's fetcher bring the host's copy of a repository up from its remotes, run in a place's worktree, where the host's fetcher is a resident other than flume; or none where flume fetches for itself. Each profile SHALL give it, with no default. Forming it SHALL ask nothing and run nothing (`flume-reads-whether-a-host-runs-sluice-from-one-fact`).

#### Scenario: The fake fetcher's refresh

- **WHEN** the unit test `the_fake_fetcher_gives_its_refresh_unless_flume_fetches_for_itself` asks the fake fetcher for its refresh, sets it to fetch for flume itself, and asks again
- **THEN** the first answer is `fetcher-refresh`, the second is none, and the fake fetcher's log holds no ask

### Requirement: The host's inbox is one seam that names no tool

There SHALL be one interface for the host's inbox, beside the seams that "One interface per seam" names, offering the one operation that "The inbox seam keeps a drive's follows as its sources" names and no operation of the core's. No interface SHALL name a tool, and `millpond` and `headwater` SHALL be found as words in no source outside a `profiles` directory (`code-outside-a-profile-names-no-tool`).

#### Scenario: No inbox's tool named outside a profile

- **WHEN** the test `no_tool_is_named_outside_a_profile` in `crates/flume-conformance/tests/conformance/no_tool.rs` searches the seams', core's, fakes', suite's and commands' sources for `millpond` and `headwater` as words, beside the words it searches for already
- **THEN** none is found outside a `profiles` directory

### Requirement: The inbox seam keeps a drive's follows as its sources

The inbox seam SHALL take a drive and its whole set of follows that stand, each with its id, its channel and each repository it reads with its packages, and SHALL make the drive's sources name each follow and no other. It SHALL answer `Recorded` where it recorded the drive's settings anew, `Alike` where they already named the set, and a refusal naming why, recording nothing then.

#### Scenario: The inbox's scenarios over the fake

- **WHEN** the inbox seam's scenarios run against the fake inbox: a drive's first follow, the same set again, a second follow, a follow that ends, the last follow ending, and a refusal the fake scripts
- **THEN** the answers are `Recorded`, `Alike`, `Recorded`, `Recorded`, `Recorded` and the refusal's words, and the fake's log gives each ask with its drive and its follows in order

### Requirement: The types of a follow

The seams SHALL pass a follow as its id, its channel and its repositories in order, a followed repository as its `<owner>/<name>` and its packages in order, and the inbox's answer as `Recorded` or `Alike`. None SHALL name a tool.

#### Scenario: A follow carried whole

- **WHEN** the unit test `a_follow_is_carried_whole` in `crates/flume-seams` makes a follow on `stable` reading `madswan/web` with `pkg:github/madswan/web`, serializes it and reads it back
- **THEN** it reads back equal, its repositories and packages in their order

### Requirement: The drive store names a place's launch and end events by their generated names

The drive store seam SHALL take the names of the events that its read of launches and ends gives, a place's launch of each version and its end, from their generated types, and a test SHALL hold them to the definition with flume-events' check, so a new version of a launch or an end fails that test until the seam reads it or passes it over (`a-reader-names-each-event-by-its-stores-generated-definition`).

#### Scenario: The launch and end events held to the definition

- **WHEN** the unit test `the_launch_and_end_events_are_held_to_the_definition` checks the seam's launch and end events as read, with `v9.PlaceLaunched` and `v9.PlaceEnded` passed over
- **THEN** they are `v1.PlaceLaunched`, `v3.PlaceLaunched`, `v10.PlaceLaunched`, `v1.PlaceEnded` and `v10.PlaceEnded`, and the check names nothing

### Requirement: The types of streams, pools, an account's choice and a start's record

The seams SHALL pass one type each for a stream, a pool, its strategy and its accounts, an account chosen and where from, a move between accounts, and a start's record of what its agent runs under, held as the start's `start_record` and holding digests and no value; each SHALL serialize to JSON and back unchanged (143 to 147, 153, 161).

#### Scenario: A held state with a stream, an account and a record

- **WHEN** a held state whose place has a stream with `from`, an intent, and a start with an account and a start's record is written and read
- **THEN** it reads back unchanged, and the record holds each variable's digest and no value (143 to 147, 161)

#### Scenario: A stage's move

- **WHEN** a held state whose moves hold code's move from agent-1 to agent-2, spent, is written and read
- **THEN** it reads back unchanged (146, 147)

### Requirement: A conflict names the entries it was contested with

The merge-queue seam SHALL give a submission's or a take's conflict, on
its record and its outcome, with each entry it was contested with, by
its id and what submitted it, none where it met its base itself; and a
forecast's conflict SHALL give each entry ahead it meets the same way,
beside the words that name them (112, 203, 210; sluice 65).

#### Scenario: A conflict with an entry ahead

- **WHEN** the merge queue seam's scenario "a conflict's outcome names the entries it was contested with" submits a place behind another branch's entry, held open ahead of it, that changes a file the place's branch changes too, and the scenario "a conflict's outcome names the files contested and the base tested against" submits a place whose work meets the base itself
- **THEN** the first outcome and its record name that entry by its id and what submitted it, and the second names none (112, 203)

### Requirement: The merge queue's read-entry

The merge-queue seam SHALL give read-entry: given a repository, a
branch and the id of an entry of that branch's queue, the entry with
its state, whoever made it, or none where the merge queue holds no such
entry, or that it could not be read. It SHALL read that entry alone and
move nothing. A profile that cannot read an entry by its id SHALL say
it could not (203; core.2; sluice 65).

#### Scenario: An entry read by its id

- **WHEN** the merge queue seam's scenario "read-entry gives an entry by its id until it is decided" submits a branch to its base, reads it by its id, lands it and reads it again, then reads an id no entry holds
- **THEN** the first read gives the entry waiting or under test, the second gives it landed with its commit, and the third gives none (203)

#### Scenario: A profile that keeps the seam's default

- **WHEN** the unit test `a_merge_queue_that_keeps_the_seams_default_reads_no_entry` asks read-entry of a merge queue that implements none
- **THEN** it answers could not read, naming the entry and that its profile cannot read an entry by its id (203)

### Requirement: The types of a conflict's entries and a base place's wait on them

`flume-seams` SHALL hold the entry a conflict names, the entries on a conflict's state, outcome and forecast, the base place's wait on its contested entries on `HeldState`, each fix's revision of the base on `BaseFix`, each written and read back by its round trip. (61, 203, 212).

#### Scenario: Round trips

- **WHEN** `round_trip.rs`'s test `a_conflicts_entries_round_trip` writes a conflict's state and outcome naming two entries and a forecast naming one, and its test `a_base_places_wait_on_its_entries_round_trips` a held state waiting on an entry and a fix holding its revision, each reading them back
- **THEN** each reads as written (61)

### Requirement: The terminal seam arms one watch on an agent's exit

The terminal seam SHALL arm, for an agent or a run by its identity, one watch that answers what it heard: nothing, no sender yet, the exit with why, or its sender out of reach with why. Arming SHALL be one read within the terminal's bound, so an agent already gone is heard exited at once, and the watch SHALL call the wake it is given once when it hears the exit or loses its sender. It SHALL settle nothing (`an-agent-lives-until-its-machine-sends-its-exit`, `no-terminal-settles-a-place`).

#### Scenario: A watch hears its agent's exit

- **WHEN** the terminal seam's scenario `a watch hears its agent's exit` opens an agent, arms its watch, and its harness ends the agent's program
- **THEN** the watch answered nothing before the end, calls its wake once, and then answers the exit

#### Scenario: A watch armed on an agent already gone

- **WHEN** the terminal seam's scenario `a watch armed on an agent already gone hears its exit at once` opens an agent, its harness ends its program, and a watch is armed only then
- **THEN** the watch answers the exit at its first answer, gone or with its code

#### Scenario: A watch armed on an identity never opened

- **WHEN** the terminal seam's scenario `a watch on an identity never opened hears it gone` arms a watch on an identity the terminal never opened
- **THEN** the watch answers it exited, gone

### Requirement: A terminal that builds no watch keeps none

A terminal that builds no watch SHALL answer each watch's sender out of reach, saying the terminal keeps no watch: the seam's default, which no terminal profile of flume's keeps, so a start under it is observed unknown and holds room (`one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: The seam's default

- **WHEN** the unit test `a_terminal_that_keeps_the_seams_default_keeps_no_watch` arms a watch on a terminal that answers only the seam's required operations
- **THEN** the watch answers its sender out of reach, saying the terminal keeps no watch, and never calls its wake

### Requirement: The types of an exit and an observation

The seams SHALL pass one type for an agent's exit, its code, ended with no code read, gone when its watch was armed, lapsed, never opened, or never renewed; one for what a watch heard; and one for an observation, coming up, living with its doing and what it said, unknown with why, or exited with its exit. Each SHALL serialize to JSON and back unchanged.

#### Scenario: Round trips

- **WHEN** the unit test `an_observation_round_trips` writes and reads each exit, each answer of a watch, and each observation, a living one working with its start's word, its receipt and its asking read
- **THEN** each reads back unchanged

### Requirement: The host gives when it booted

The host seam SHALL give the time of the host's last boot by the host's clock, none by default, for a host that gives none. An exit's why SHALL include `rebooted`, serialized in snake case, which a held state and status give as any other exit (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: The real host's boot

- **WHEN** the unit test `the_real_host_booted_before_this_process_started` asks the real host for its boot time
- **THEN** it answers a time before the start of the test's own process and before now

#### Scenario: An exit by a reboot round trips

- **WHEN** the unit test `an_observation_round_trips` writes and reads an observation exited with the why `rebooted`
- **THEN** it reads the same, written as `"rebooted"`

### Requirement: The host gives when its user signed in

The host seam SHALL give the time its user last signed in, by the host's clock, none by default. The real host SHALL read it anew at each ask: on macOS from the console's entry of that user in the system's record of sign-ins, on Linux as the start of the user's manager under systemd. Where the system gives no such time it SHALL give none.

#### Scenario: The real host's sign-in

- **WHEN** the unit test `the_real_host_signs_in_after_its_boot` asks the real host when its user signed in
- **THEN** it answers a time from its boot on and not past now, and none only while that user is not signed in

### Requirement: The host gives whether the system recorded a stop

The host seam SHALL say whether the system recorded its shutdown, or a sign-out of the process's user, between two times, false by default. The real host SHALL read both on macOS from the system's history of sign-ins, where a sign-out is the end of the session of that user's sign-in at the console, and shutdowns alone on Linux from `/var/log/wtmp`. Where the system keeps no such record it SHALL say no.

#### Scenario: Sign-outs and shutdowns of a history

- **WHEN** the unit test `the_stops_of_a_history` reads a history with this user's sign-out, another user's, a terminal's end and a shutdown
- **THEN** it gives the first and the last alone

#### Scenario: The real history of a Mac

- **WHEN** the unit test `the_real_history_holds_the_boot_and_the_sign_in` reads the history of the computer that it runs on
- **THEN** it holds a boot, and the sign-in at the console that the host gives

#### Scenario: Shutdowns of a Linux record

- **WHEN** the unit test `the_shutdowns_of_a_wtmp` reads records of either layout, a boot and another change of run level among them
- **THEN** it gives the time of the shutdown alone

#### Scenario: What cut a stage off round trips

- **WHEN** the unit test `what_cut_a_stage_off_is_read_from_its_words` writes each cause and reads it back from the words that a stage's end closes with
- **THEN** each is written in snake case and reads the same, and other words read as no cause

### Requirement: The terminal seam says whether it holds its agents

The terminal seam SHALL say whether it holds what it opened, true by default, asking the terminal nothing: the printed command SHALL say it does not, its agents running where a person ran them. The core SHALL read nothing standing under an exited start's identity in a terminal that holds no agent, whatever state it answers, and SHALL read any state but stopped as something standing in one that does (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: A terminal that keeps the seam's default holds its agents

- **WHEN** the unit test `a_terminal_that_keeps_the_seams_default_holds_its_agents` asks a terminal that answers only the seam's required operations
- **THEN** it says it holds them

#### Scenario: The printed command holds no agent

- **WHEN** the profile test `the_printed_command_holds_no_agent` asks the printed command's profile
- **THEN** it says it holds none

### Requirement: The seams' reads for status answer within the bound they are given

The merge queue seam's `read_repository` and the fetcher seam's read of a repository's copies for status SHALL take the moment by which status needs their answer, and SHALL answer by it. An answer that the merge queue did not give in time SHALL be the last one that the profile read whole, with when it read it and the words saying why none is newer, or could not read where it holds none. A profile whose reads wait on no other process SHALL answer them as it reads them, with no such time.

#### Scenario: The seam's own read

- **WHEN** the unit test `a_read_that_waits_on_no_other_process_is_never_a_last_read` reads a repository through the fake merge queue and the fake fetcher, which keep the seams' own forms, with a bound already past
- **THEN** each answers what it holds, with no last read's time

### Requirement: A halted call of a seam ends its caller's call

A merge queue's or a fetcher's call that its process's halt ends SHALL give its caller no answer. It SHALL end the core's whole call there, by an unwinding that names what was asked, and flume host SHALL take that end as the call's refusal and serve on. So nothing after the halted call runs, and no answer that the merge queue did not give is written (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: A halted call's end is words

- **WHEN** the unit test `a_halted_call_ends_its_core_call_with_its_words` runs two calls of the core whose fake merge queue halts them: a settle at its submit, on the call's own thread, and a status at its reads of two repositories, side by side
- **THEN** each call ends with the halt's words, which name no panic, no step after the submit ran, so the place holds the submit's claim and no answer, and the panic hook was not called

### Requirement: The terminal seam's kept answers from what its tidies recorded

The terminal seam's `kept` SHALL name each thing the terminal made and keeps for what flume did not make, with what holds it, as the terminal's tidies recorded it, and SHALL ask the terminal's program nothing. A record SHALL go once the terminal answers its thing gone, so nothing asks about it again (138; `when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there`, `one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: What a tidy kept

- **WHEN** the terminal seam's scenario `terminal: tidy keeps what a person's pane holds, named, and closes nothing it did not make` runs against the fake terminal in `the_fake_terminal_passes_the_terminal_scenarios`
- **THEN** after the tidy keeps the workspace a person's pane holds, `kept` names it with that pane (138)

#### Scenario: A profile's kept asks nothing

- **WHEN** the unit tests `herdrs_kept_reads_its_records_and_asks_herdr_nothing` and `rexs_kept_reads_its_records_and_asks_rex_nothing` ask each profile's `kept` over a stand-in that logs each call
- **THEN** each names what its tidy recorded, and its stand-in logs no call (138)

### Requirement: The terminal's open answers unanswered where a call of it went unanswered

The terminal seam's open and run SHALL answer unanswered, with the call and its bound in words, where the terminal gave a call of it no answer in time, and SHALL NOT answer refused then. After it, the seam's state, close and watch for that identity SHALL answer for what the open left: unknown until the terminal answers, what was found once it is found, and gone once nothing of it runs (`the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: An open with no answer

- **WHEN** the terminal seam's scenario `terminal: an open with no answer is unanswered and answers for what it left` runs against the fake terminal, scripted to give an open no answer and to bring its agent up later
- **THEN** the open answers unanswered with words, the state reads unknown and the watch is out of reach before the agent is up, and after it the state reads the agent, the close ends it and the watch hears its exit

### Requirement: The held start keeps its unanswered open

A held start whose open went unanswered SHALL hold `unanswered`, the terminal's words of it, left out while there is none (`each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one`).

#### Scenario: A start with an unanswered open

- **WHEN** the unit test `a_start_whose_open_went_unanswered_round_trips` writes and reads a start with `unanswered` and one without
- **THEN** each reads back unchanged, and the second holds no `unanswered` in its JSON

### Requirement: The type of an end for an agent that outlives its start

The held state SHALL hold an end `of` `outlives`, with its stage, its start's number and `since`, when a settle first read the agent not quiet past its start's close. It SHALL key as `outlives/<stage>/<start>`, a stage's path kept whole in it (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: An outlives end and its key

- **WHEN** the unit test `an_outlives_end_reads_back` writes and reads such an end of `code`'s start 2 and one of the stage `talk/ease`, and the unit test `a_key_in_another_form_is_refused` reads `outlives/construct`, `outlives//1` and `outlives/construct/01`
- **THEN** each end reads back unchanged, the first keys as `outlives/code/2`, the second key names the stage `talk/ease`, and each of the three other keys is refused naming the forms a key takes

### Requirement: Git's history gives the refs of many branches in one read

Git's history SHALL give, for each branch asked, the repository's own ref and each remote's as the host's copy holds them, with their commits, from one read of the repository. A branch with no ref SHALL have none, and a ref that cannot be read SHALL say why beside those that can. The read SHALL call no remote and start no git process (`flumes-reads-start-no-git-process`).

#### Scenario: The refs of three branches

- **WHEN** a repository holds a branch that its fetched `origin` holds two commits on, and another cut from it, and both and a branch that it lacks are asked
- **THEN** the first has its own ref and origin's, each at its commit, the second its own alone, and the third none

#### Scenario: A torn ref

- **WHEN** the unit test `the_refs_of_each_branch_from_one_read` asks a clone for a branch whose own ref names no commit and whose ref of origin's reads, beside a branch that reads
- **THEN** the torn ref says why it does not read, and each other ref is given with its commit

### Requirement: Git's history compares two revisions' files

Git's history SHALL give the newest commit that two revisions both hold, and whether two revisions hold the same files, each file's path, content and mode. Each SHALL answer none where it cannot be read, call no remote and start no git process (`flumes-reads-start-no-git-process`).

#### Scenario: The newest commit that both hold

- **WHEN** a branch is cut from a base, the base gains two commits, and the branch merges the first of them
- **THEN** the newest commit that both heads hold is that first commit

#### Scenario: A merge that takes the base's side

- **WHEN** a branch and its base each change one file, and the branch commits a merge of the base that holds the base's files
- **THEN** the merge and the base's revision hold the same files, and the branch's commit before the merge and that revision do not

#### Scenario: A revision the repository lacks

- **WHEN** either revision is one the repository does not hold
- **THEN** both reads answer none

### Requirement: The place seam removes a branch at the commit its work ended at

The place seam's remove-branch SHALL take the commit that a place's work ended at with nothing left to do, or none. Where the branch's head is that commit, it SHALL remove the branch, whatever commits the branch holds. Where the head is another, or no commit is given, it SHALL keep a branch that holds a commit whose change the base lacks, naming the commits (`the-place-seam-makes-and-removes-a-worktree-all-or-nothing`).

#### Scenario: Remove-branch over each place profile

- **WHEN** the place seam's scenario `place: remove-branch removes a branch holding a change its base lacks at the commit its work ended at, and keeps one whose head moved past it, naming its commits` runs against the fake and against the git worktree profile
- **THEN** a branch at the commit given is removed and reads gone after, and one with a commit past it is kept naming that commit, its head as it stood

### Requirement: The merge queue's submit and take are given a priority

The merge queue seam's submit and take SHALL each be given a priority, a whole number, and a submission SHALL carry the head and the priority that the merge queue's record gives, each none where it gives none (`a-submission-carries-its-places-priority`).

#### Scenario: The record gives back what was sent

- **WHEN** the merge queue seam's scenario "submit carries its priority, and the record gives it with the head" submits a branch at priority 7 and reads it by its branch and by its id
- **THEN** each read gives the entry with priority 7 and the head submitted

### Requirement: The merge queue's read of a request

The merge queue seam SHALL give the read of a request the place's submit opened: held, not held with words saying why, or that it could not be read. A profile that opens no requests SHALL keep the seam's default, which says that it could not (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: A profile that keeps the seam's default

- **WHEN** the unit test `a_merge_queue_that_keeps_the_seams_default_reads_no_request` asks the read of a merge queue that implements none
- **THEN** it answers could not read, naming the request and that its profile reads none

### Requirement: The submitter tells a refusal from no answer

The submitter seam SHALL answer an act that was not made as refused, with the words, and an act with no answer as unanswered, with the words, so that no caller takes one for the other (`a-worktree-names-its-one-submitter`).

#### Scenario: Scripted by the fake

- **WHEN** the test `the_fake_submitter_scripts_a_refusal_and_no_answer` scripts each and asks a submit
- **THEN** the first is answered refused and the second unanswered, each with its words

### Requirement: A submission's record gives the hold it waits on

The merge queue seam SHALL give, with each submission that it reads, the hold on its target that keeps it waiting: the check, the file, and since when by the host's clock. It SHALL give none where no hold keeps it. The field SHALL be left out of the JSON while none, and SHALL read as none where it is absent (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: With a hold and without

- **WHEN** the unit test `a_submissions_branch_hold_round_trips` writes and reads a submission with a hold and one with none
- **THEN** both read back unchanged, the second written with no `branch_hold`

### Requirement: The inbox gives the notice of a hold as no outcome

The merge queue seam's inbox SHALL give the notice of a hold that keeps a place's submission waiting, with the submission, the hold and the key to confirm it by, again until it is confirmed or the hold ends. The submission SHALL stay undecided, and a merge queue that sends no such notice SHALL give none (`a-key-the-tree-does-not-bear-out-holds-the-branch`, `flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: Given until confirmed

- **WHEN** the test `the_fake_merge_queue_holds_a_branch` holds `main` with one place's submission, reads the place's inbox twice, confirms the notice by its key and reads the inbox again
- **THEN** the first two give the notice with the check and the file, the third gives nothing, and read-submission gives the submission waiting with the hold throughout

### Requirement: The type and the key of a held branch's end

The held state SHALL hold an end `of` `branch_held`, with its branch, its check, its file and since when the hold began. Its key SHALL be `branch-held/<branch>/<since>`, a branch name that holds `/` among them, read back from that token alone (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: A held branch's end

- **WHEN** the unit test `a_held_branchs_end_reads_back` writes and reads the end of a hold of `train/spring` since 1793288141, and reads its key
- **THEN** each reads back unchanged, the key as `branch-held/train/spring/1793288141`, naming the branch `train/spring`

#### Scenario: A key in another form

- **WHEN** the unit test `a_key_in_another_form_is_refused` reads `branch-held/main`, `branch-held//1` and `branch-held/main/one`
- **THEN** each is refused, naming the forms

### Requirement: The agent seam's notice part

The agent seam SHALL post one line to a start's live agent by its program's own channel, read from the program's own record, and answer posted once the channel took it, or not reached with why, within its bound, never typing into its terminal. A profile that says nothing of it SHALL answer not reached, its program giving no channel (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: A profile that keeps the seam's default

- **WHEN** the unit test `a_profile_that_keeps_the_seams_default_gives_no_channel` asks an agent profile that keeps the seam's defaults to post a line
- **THEN** it answers not reached, saying its program gives no channel, and its parts name `notice` degraded

#### Scenario: The seam's scenario

- **WHEN** the agent seam's scenario `a notice reaches the channel its session last reported` runs against a profile that builds `notice`, its harness reporting one channel, then another, and then closing it
- **THEN** the line is read once at the second channel, with nothing at the first, and the post after the close answers not reached

### Requirement: A recipient taken from the launching place

The seams SHALL give, among where a launch took its recipients from, the place whose agent launched it, written `place-agent` and read back unchanged (`a-launch-carries-its-callers-settings-holds-recipients-and-mark`).

#### Scenario: Written and read

- **WHEN** the unit test `a_recipient_from_the_launching_place_round_trips` writes it to JSON and reads it back
- **THEN** its `from` is `place-agent`, and it equals the value written

### Requirement: A send to a session given no answer is unknown

A send to a recipient's session SHALL be answered as unknown, in the terminal's words, where the terminal gave it no answer within its bound once the text was handed over, since the text may stand in the session: a sending whose outcome is unknown, never a refused one (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: A send to a session with no answer

- **WHEN** the unit test `a_send_to_a_session_with_no_answer_round_trips` writes the unknown answer of a send to a session to JSON and reads it back
- **THEN** it is `unknown` with why, and equals the value written

### Requirement: The core keeps the host's own records

The core SHALL read and write the host's own records by key: each account's spent time and reading as one record, each kept branch by its repository and branch, the host's watch, each drive's notes and each drive's live controls. A write SHALL name the version that it read, the count of the record's events, and SHALL be refused as moved where that version moved (102 to 104, 153; `one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A record written at a moved version

- **WHEN** two writers write one key at the version both read
- **THEN** one write lands and the other is refused as moved (103, 153)

#### Scenario: A kept branch's record

- **WHEN** the unit test `a_kept_branch_reads_back_until_it_is_released` writes the record of a kept branch, reads it by its repository and branch, and releases it
- **THEN** it reads as written until its release, and then none

#### Scenario: The host's watch

- **WHEN** the unit test `a_watch_reads_back_and_its_settles_write_nothing` writes a watch, settles under it and reads it
- **THEN** the watch reads back, and its settles write nothing

### Requirement: The times of a recipient's notices stand in memory

`flume host` SHALL hold, by recipient and in memory alone, when its last notice was posted, how often it was posted again since one covered something new, and when its agent last ended a turn since. No store and no file SHALL hold them (`a-hosts-own-bookkeeping-stays-apart-from-every-drive`).

#### Scenario: The times

- **WHEN** the unit test `the_times_of_notices_stand_in_memory_alone` writes the times of a notice and reads them
- **THEN** they read as written, and the store of the host holds no new event

### Requirement: The types of a start that carries a conversation

The seams SHALL pass one type each for a stage's wait to carry a conversation, naming the start it carries and its cause, spent or lost; a start's conversation with that cause; a start carried that did not begin; the session in a start's record; and an unsettled start's other session. Each SHALL serialize to JSON and back unchanged (49, 146, 161, 179).

#### Scenario: A held state with a carried start

- **WHEN** a held state whose stage waits after a spent agent, whose start carries a conversation with its record's session, whose move says carried and which lists a start carried that did not begin is written and read
- **THEN** it reads back unchanged (146, 161, 179)

#### Scenario: A lost conversation's wait and conversation

- **WHEN** a held state whose talk waits to carry a lost start's conversation, and whose talk start 2 carries it, is written and read, and one whose wait and conversation name no cause is read
- **THEN** the first reads back unchanged with the cause lost, and the second reads with the cause spent (49, 179)

### Requirement: The types of an account's reading and of a move past a threshold

The seams SHALL pass one type each for a reading, with when flume took it, the agent and session it came from and its windows, for an account's record of its spent time and its reading, for a pool's threshold, the strategy `most-left`, and a move whose `why` is `threshold` with its window and end; each SHALL serialize to JSON in C.7's form and back unchanged (147, 153, 184, 185, C.7; core.14).

#### Scenario: A pool and a reading

- **WHEN** a most-left pool with a threshold of 85, and a reading taken from an agent's session of two windows, one 23.5% used with no reset, are written and read
- **THEN** each reads back unchanged, the strategy spelled `most-left`, the reading's `taken_at` RFC 3339's with its offset and the window's `used` 23.5, a share from 0 to 100 (184, 185, C.7)

#### Scenario: An account's record

- **WHEN** an account's record holding a spent time and a reading is written and read, and then one with a spent time alone
- **THEN** the first reads back unchanged, and the second reads spent with no reading (153, C.7)

#### Scenario: A move past a threshold

- **WHEN** a stage's move with `why` `threshold`, `window` `5-hour` and `until` 17:00 is written and read, and a move of another `why` with neither
- **THEN** the first reads back unchanged and the second with no window and no end (147, 185)

### Requirement: The agent seam reads a session's prompts and what its channel took

The agent seam SHALL say whether a start's session has a channel, whether the agent took a line given to it, the key of a text as a prompt, and each prompt that the session took, with its key, words and time and whether a person typed it. A profile that says nothing of them SHALL answer no channel, unknown, no key and no prompts. A prompt written out for a log SHALL show none of its words (`words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them`).

#### Scenario: Claude Code's

- **WHEN** the profile tests `the_prompts_of_a_session_say_who_sent_each_and_when` and `a_session_posts_once_it_reported_an_inbox` ask the Claude Code profile
- **THEN** it answers each from the session's transcript and its reported inbox

### Requirement: The types of a typed answer

The held state SHALL hold with an answer that a person typed in the agent's terminal the computer, left out where it has no name, and each prompt that it was taken from, with its words and its time (`words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them`).

#### Scenario: A typed answer is read back

- **WHEN** held state with an ended-short end whose answer was typed is written and read back
- **THEN** it reads back equal, each prompt as written

### Requirement: The types of an answer that a session took

The held state SHALL hold an end's `answer`, with its words, the act it came by, when it was taken and, where it was handed to a session, when it was sent and received; each start's count of the answers it took in its session; and an end's count of the answers its start took before it, each left out while there is none. An end's key SHALL count the answers only where there are some. (42, 43, 53, 75).

#### Scenario: Two answers

- **WHEN** held state with a start whose two ended-short ends each hold an answer, one by `retry` and one by `message`, is written and read back
- **THEN** it reads back equal, each field as written, and the two ends key apart (43, 75)

### Requirement: An identity names the resume it is of

An agent's identity SHALL name, beside its repository, place, stage and start, the resume it is of that start, none for a start; it SHALL be written `flume:<repository>:<place>:<stage>:<start>` for a start and `flume:<repository>:<place>:<stage>:<start>.<resume>` for a resume, and one that names no resume SHALL read as a start's (30, 33, 213; core.10).

#### Scenario: A resume's identity round-trips

- **WHEN** the identity of the second resume of talk's first start is written, as JSON and as flume spells it, and read back
- **THEN** each equals the identity written, and its spelling ends `:talk:1.2` (33, 213)

#### Scenario: An identity with no resume

- **WHEN** an identity's JSON holds no resume
- **THEN** it reads as a start's (33, 74)

### Requirement: The types that surround a hibernation

The seams SHALL pass a conversation carried from a hibernated start, an agent kept open closed by its hibernation, the acts `hibernate` and `resume`, a start's mark that an answer is being handed to it, and the setting `hibernate_after`, each serialized to JSON and back unchanged (54, 56, 61, 198, 212, 213).

#### Scenario: Each round-trips

- **WHEN** a conversation whose cause is `hibernated`, a close by `hibernated`, the acts `hibernate` and `resume`, a start marked handing, and settings giving `hibernate_after` `20m` are each written to JSON and read back
- **THEN** each equals the value written (61)

### Requirement: The types of a place's checkouts

The seams SHALL pass a checkout to make as its repository, its folder and its revision; a move's outcome as moved, kept with its words, or gone; a standing role's place's held checkouts with its repository, its address, its folder, its base, its binding, its revision, where its base was read, when it was moved and its last move not made; and a resume by `delivery` (56, 193, 213, 214).

#### Scenario: Round-trip

- **WHEN** a held state with two checkouts, one with a move not made, and a start with a resume by `delivery`, is written and read again
- **THEN** each reads as written

### Requirement: A start says whether it began in another process

How a start began otherwise SHALL carry whether its program runs in another process than the one its start's launcher became: false by default, and left out of the JSON while false. Its words SHALL say so, naming no process's id (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: Begun in another process

- **WHEN** the unit test `a_start_begun_in_another_process_says_so` writes and reads a start begun in another process, and reads its words
- **THEN** it reads back unchanged, and its words say it began in another process than the one its start's launcher became

### Requirement: A start holds when its agent was read waiting

A start's held record SHALL carry when a settle first read its agent waiting and when one last did; none while none has, or once a settle read it otherwise. It SHALL be left out of the JSON while none (`flume-keeps-its-held-state-on-its-host-outside-every-repository`).

#### Scenario: A start read waiting

- **WHEN** the unit test `a_start_read_waiting_reads_back` writes and reads a start whose agent a settle first read waiting at 100 and last at 160
- **THEN** it reads back unchanged with both times

### Requirement: A start holds since when its agent could not be read

A start's held record SHALL carry since when the settles have read its agent neither quiet nor working, asking or waiting on its own work, a part of it unread; none while they read it otherwise. It SHALL be left out of the JSON while none (`flume-keeps-its-held-state-on-its-host-outside-every-repository`).

#### Scenario: A start whose agent was read unread

- **WHEN** the unit test `a_start_read_unread_reads_back` writes and reads a start whose agent a settle first read unread at 100
- **THEN** it reads back unchanged with that time

### Requirement: The type of an end that left nothing to do

The held state SHALL hold the end of a place with nothing left to do with its words and the commit at the branch's head that flume compared, keyed `over/nothing`. An end written with no commit SHALL read back with none. It SHALL serialize to JSON and back unchanged, its key SHALL be read back from its token alone, its recipients SHALL be each of the place's, and a notice SHALL carry it.

#### Scenario: The end round-trips

- **WHEN** held state that holds the end, for the recipients `east/planner` and `boomdrive`, is written and read back
- **THEN** it reads back equal, `over/nothing` reads back to its key, and the end is noticed and owed to both

### Requirement: The types of a place's earlier submissions

A place's held submission SHALL carry the earlier submissions whose ends are not known, each with its number, its id and whether flume's own submit replaced it, and a submission's end SHALL carry whether it is an earlier one's. (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: Round trips

- **WHEN** the unit test `an_earlier_submission_round_trips` writes to JSON and reads back a held state with two earlier submissions and an earlier submission's end
- **THEN** each equals the value written

### Requirement: The types of the address of a place's agent

The seams SHALL give a place's agent's address, `place/<kind>--<name>/<token>`, read back to its short name and token and never read as a role's address, none where the place holds no token (`a-message-is-a-delivery-of-flumes-store-of-the-host`).

#### Scenario: The address

- **WHEN** the unit test `a_places_address_is_never_a_roles` gives the address of a place `fix--one` whose token is `0a1b2c3d`, reads it back, and asks the same of `east/planner` and of a place with no token
- **THEN** it is `place/fix--one/0a1b2c3d`, read back to its two parts and not read as a role's; `east/planner` reads as no place's address, and the last gives none

### Requirement: A make that was cut off is said with its way out

The place seam SHALL say of a location whether what stands there was left by a make that was cut off, and then in words how a person clears it. It SHALL say nothing of anything else there, since a forced removal would throw away somebody's work. The refusal of a launch at that location, or over the branch that the make left, SHALL hold these words, and so SHALL status where the place that was being made still stands. (`a-launch-makes-one-place-whole-or-leaves-nothing`).

#### Scenario: A worktree that git was adding

- **WHEN** the test `a_make_that_was_cut_off_says_how_to_clear_it` kills `git worktree add` as it writes the files, runs the commands that the words name, and asks the same of a worktree that a person locked and of one that a person repaired, on which git's lock stays
- **THEN** the two commands clear the worktree and its branch, the name can be made again, nothing is said of the others, and no command removes a branch that holds changes its base lacks

### Requirement: What a cut off make left is cleared by flume itself

The removal of a place SHALL clear what its own make left on its own branch, by force, and SHALL refuse it on another branch. A launch that finds it SHALL clear it, then make its worktree anew or be undone whole (`a-launch-makes-one-place-whole-or-leaves-nothing`).

#### Scenario: The removal of a half made worktree

- **WHEN** the test `a_make_that_was_cut_off_says_how_to_clear_it` removes a place whose `git worktree add` was killed, by its own branch and by another, and one whose worktree was whole but still locked
- **THEN** each goes by its own branch, and the first is refused by the other

#### Scenario: The launch whose make was cut off

- **WHEN** the test `a_make_that_a_stop_cut_off_is_no_made_place` launches a name whose make was cut off, with an id and with none, and one whose location holds somebody else's worktree
- **THEN** the launch with an id makes its worktree anew and goes on, the one with none leaves nothing and its name can be launched again, and somebody else's worktree stays and the launch ends refused

### Requirement: The merge queue's withdraw

The merge queue seam SHALL give withdraw: given a repository, a base and the id of an entry of that base's queue, the entry taken out of the queue. It SHALL answer withdrawn, also where the entry was withdrawn before; asked, where the merge queue takes it out later; decided, where the entry left the queue by landing or failing first; or refused, with the words. It SHALL hold no wait. A profile that cannot withdraw SHALL be refused, saying so (203).

#### Scenario: An open entry withdrawn

- **WHEN** the merge queue seam's scenario "withdraw takes an open entry out, and again changes nothing" submits a branch that the queue holds, withdraws its entry by its id twice, and reads it by its id
- **THEN** both answers are withdrawn, and the entry reads withdrawn (203)

#### Scenario: A landed entry

- **WHEN** the merge queue seam's scenario "withdraw of a landed entry says it was decided" lands a submission and then withdraws its entry
- **THEN** the answer is decided, and the entry reads landed with its commit (203)

#### Scenario: A profile that keeps the seam's default

- **WHEN** the unit test `a_merge_queue_that_keeps_the_seams_default_withdraws_nothing` asks withdraw of a merge queue that implements none
- **THEN** it is refused, naming the entry and that its profile cannot withdraw it (203)

### Requirement: The drive store gives its requests to merge

The drive store seam SHALL give each request to merge that its store holds, by its launch and number, in the order of its first event: the `head` and the time of the request that stands, or none for a cancel alone; whether it is canceled; whether it is open; and each status in the store's order. It SHALL count a request and a cancel only once settled. A store that wraps another SHALL forward it.

#### Scenario: Requests, cancels and statuses read back

- **WHEN** the drive store scenario `merge_requests_and_their_statuses` commits request 1 of a launch, its status `blocked`, request 1 again at another head, its status `queued`, its cancel, and a cancel of request 2, reading the requests after each
- **THEN** request 1 is open at its first head, then not open, then open at the second head, then not open, then open and canceled; and request 2 is open, canceled and holds no head

### Requirement: The drive store takes each status of a request once

The drive store seam's commit SHALL drop a `v9.MergeStatusChanged` that says what the newest status of its request says, whatever its time, and one that follows `canceled` or `merged`. It SHALL refuse the whole commit where a status names a request that the store holds neither a request nor a cancel of, naming the launch and the number.

#### Scenario: A repeated and a stray status

- **WHEN** the drive store scenario `a_status_of_a_merge_request_is_taken_once` commits request 1, its `queued` twice, its `canceled`, a late `queued`, and a `queued` of request 9, which nobody made
- **THEN** the store takes one `queued` and one `canceled`, and the last commit is refused naming the launch and 9

### Requirement: The merge queue seam gives what was heard of a branch

The merge queue seam SHALL give what its profile heard of a branch, on a base, by the subscription of flume host: the newest entry as read-submission gives it, none, or that nothing is heard. For a branch that nothing heard names, it SHALL ask the merge queue nothing. A profile with no subscription SHALL hear nothing (`flume-host-keeps-watch-and-hears-the-merge-queue-by-one-subscription`).

#### Scenario: The seam's scenarios

- **WHEN** the seam's scenarios run "merge queue: what was heard of a branch is what read-submission gives" over the fake, for a branch with an open entry, one landed by a hand and one submitted nowhere, and then with nothing heard
- **THEN** the first two equal read-submission's answers, the third is none, and the last says that nothing is heard

### Requirement: The store seams give the count of a place's events

The drive store seam and the seam of the store of the host SHALL each give the count of a place's events, equal to the count of the events that they give of that place at that moment. A read of a place whose counts did not move SHALL take none of its events.

#### Scenario: A place that did not move

- **WHEN** the unit test `a_place_that_did_not_move_is_read_by_its_count` reads every place of a fake drive store twice, commits one event of one place, and reads every place again
- **THEN** the second read takes the events of no place, the third those of that one place alone, and each read gives the states that the events give

### Requirement: The claim store reads an intent

The claim store SHALL read an intent by its name, once on a drive and waiting for nothing. It SHALL give its accepted words with their version, none where no version is accepted, with each claim accepted under it by name and version; or that it holds no intent of that name; or the words of a read that could not run. It SHALL name no tool (`code-outside-a-profile-names-no-tool`).

#### Scenario: An intent read

- **WHEN** the claim store scenario `an intent and its accepted claims` runs, its harness having made an intent accepted by ada with one claim accepted under it and one proposed
- **THEN** the read gives the intent's words and the accepted claim alone

#### Scenario: An intent that cannot be given

- **WHEN** the claim store scenarios `an intent with no accepted version`, `no intent of that name` and `a read of an intent that cannot run` run
- **THEN** the first gives no words, the second says that no intent has the name, and the third gives the words of the read

### Requirement: The agent seam's command takes the standing prompt

The agent seam's command SHALL take the start's standing prompt apart from its settings, or none. A profile that builds the instructions part SHALL pass it whole by its program's own way, and pass the settings' instructions in no other way. A profile that does not build that part SHALL be given none.

#### Scenario: A standing prompt passed whole

- **WHEN** the agent seam's scenario `the command carries the standing prompt whole` gives a profile that builds the part a standing prompt of many lines, beside settings with other instructions, and then none
- **THEN** the first command carries the standing prompt as given and not the settings' instructions, and the second carries neither

### Requirement: The claim store says what names the versions of an id

The claim store SHALL give the variables of an agent whose claims carry an id, and none where it takes no such id. It SHALL make the origin that names a version of that id in a store that takes none: none where it does not serve the repository, or words where it could not be asked. A round SHALL be read by both (`a-version-names-the-intents-it-serves-beside-its-correlation-id`).

#### Scenario: The variable and the origin of an id

- **WHEN** the claim store scenarios `a repository is served` and `a repository is refused` ask for both, of `elb-1`
- **THEN** each variable holds `elb-1`, the origin that the served repository gives ends with it, and the refused one gives no origin

### Requirement: No profile is guessed from another tool's files

Each seam SHALL be bound by naming its profile, and no profile is guessed from another tool's files. A seam that nothing names a profile for SHALL take flume's own default where it has one, and be unbound otherwise.

#### Scenario: A repository that holds other tools' files

- **WHEN** a repository holds `.config/sluice.toml` and a folder `openspec/`, and its `[profiles]` table names no profile
- **THEN** its binding names no merge queue and no change profile, and its places are plain git worktrees
