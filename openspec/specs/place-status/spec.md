# place-status Specification

## Purpose
Status of one place or every place on the host, each fact read where it
lives when asked, and every answer of flume's in one JSON form a program
reads, from one core, that only ever gains fields (43, 56 to 62, 69).

## Requirements

### Requirement: Status gives every fact of a place

Status SHALL give, for one place or every place, what clause 56 lists of
it: the place's repository, kind at its version with its declaration,
name, branch, base, mark, priority and recipients; each stage's state,
end and start count; whether the deliverable exists; the submission, how
often flume submitted and how often the place went back; the change's
tasks; refused acts; and a refused stage's part, the host's part being
the host queue's (56, 70).

#### Scenario: A stage's end with what it delivered

- **WHEN** status is asked of a place whose code stage delivered
- **THEN** the stage's end carries the head it delivered at, and a stage that ended short carries the agent's words and its kind (43, 56)

### Requirement: Status gives a place's current agent

Status SHALL give a place's current agent with its identity, its
settings each with the layer it came from and its variables each from
its account, each value as written but a variable's, which status names
with the value `<set>` and never gives, its state, its observation beside
its record where they differ, whether it works past its limit, and the command to run under a terminal that prints it,
which names the file holding its environment and holds no value of it
(32, 56; records 0017, 0020).

#### Scenario: Each setting with its layer

- **WHEN** status is asked of a change whose code agent took its model from the repository and `CLAUDE_CONFIG_DIR = "~/.claude-work"` from its account
- **THEN** the agent's settings give the model from `repository` and the variable `CLAUDE_CONFIG_DIR` from `account` as `<set>` (32, 56, S44)

#### Scenario: A token in no answer and no record

- **WHEN** the stage's account gives `CLAUDE_CODE_OAUTH_TOKEN`, and the launch, status as text and as JSON, and a settle are asked
- **THEN** no answer holds the token's value, and it is in no file of flume's state but the printed command's environment file, which the host's user alone may read (32, 56)

#### Scenario: An observation in both forms

- **WHEN** the unit test `status_gives_an_agents_observation` renders an agent observed living and working with its record the same, and one observed exited with code 3 whose record holds it living since 09:41
- **THEN** the JSON form gives the first's `observation` and no `recorded`, and the second's `observation` exited with its code and `recorded` living with its time; the person's form gives `lives, working` and `exited with code 3; recorded living at 09:41`

### Requirement: Status says where a place is not set up

Status SHALL say of a place whose kind has no stage of an agent that it is not set up, and that its commands use the computer's own tools; it SHALL say nothing of it for any other place, a base place among them (`a-place-is-made-ready-only-by-its-merge-queues-equipping`).

#### Scenario: A place that is not set up

- **WHEN** status is read of a place whose kind's stages all run commands, and of one with a stage of an agent
- **THEN** the first holds `not_set_up`, which the text prints on a line of its own, and the second does not

### Requirement: Status says what a waiting place waits on

Status SHALL give a stop-short's words and whether it needs an answer or found work, or a failed submission's words, or a held submission's with the forge's words as the merge queue's record gives them, and, for a place waiting on its caller, the move it waits on and since when, and, for an answer, whether its agent is kept open for it and until when, or when and why it was let go and whether it is ended (56, 112, 130, 198).

#### Scenario: A place waiting on an answer

- **WHEN** status is asked of a place whose construct ended short needing an answer at a time t, its agent kept open
- **THEN** it gives the move waited on as a retry of construct, since t, the question whole, and its agent kept open until t plus its `keep_open`, in the JSON form and the person's (56, 130)

#### Scenario: Its agent let go

- **WHEN** status is asked of that place once its agent was let go by its time and ended
- **THEN** it gives the same move since t, and its agent let go with when, `time`, and when it was ended (130, 198, S104)

#### Scenario: A submission whose landing the forge refused

- **WHEN** status is asked of a fix whose submission a settle at a time t read held, the fake merge queue's record holding the forge's words
- **THEN** it gives the submission held with the record's words, and the move waited on as a retry of code for `forge_refused`, since t, with the words the wait was written with, in the JSON form and the person's (56, 99, 112, 130)

### Requirement: Status says which commit was sent and which landed

The person's form SHALL give under the submission the commit that its entry holds and, once it landed, the commit that the merge queue made of it. Where the place is still live after the landing, it SHALL say on a line of its own what comes yet: the branch's head where that is another commit, which has not landed, and when it is sent. It SHALL say none of this of an entry that names no head.

#### Scenario: The commit sent and the commit landed

- **WHEN** the unit test `a_submissions_lines_name_the_commit_sent_and_the_one_landed` prints an entry waiting, one landed with the place over, and one landed with the place live, its branch at another commit and at the same one
- **THEN** each names the commit sent, the landed ones the landed commit too, and the live ones what is sent once the stages are over

### Requirement: Status reads where each fact lives and writes nothing

Status SHALL read each fact of a deliverable, a change or a submission
from its seam when asked, at one head per place, keeping none between
asks but a base's records with their version until it moves, the merge
queue's part as last read and the parts `flume host` keeps, and SHALL start, send and write
nothing (flume-reads-sluices-records-on-sluice-hosts-socket).
It SHALL read its places side by side, ask each repository's merge
queue once for all its places, and read each live agent once.

#### Scenario: A change ticked between two asks

- **WHEN** status is asked, the fake change then ticks a task at a new head, and status is asked again
- **THEN** the second answer gives the new count, and neither ask wrote to the fake store or called the fake terminal's open or send

#### Scenario: Three places of one repository

- **WHEN** status is asked of every place while three fixes of one repository each run a live agent, and a hand has submitted the second's branch
- **THEN** the fake merge queue is read once, naming the three branches, the second place gives the hand's submission and the others none, and the fake terminal reads each agent's state once (58, 99, 139)

### Requirement: One status takes one reading of the places

One whole read of status SHALL read every place of this host once for the whole answer, whatever the count of base places, and SHALL keep that reading for no other ask but in the parts that `flume host` keeps (flume-host-answers-status-from-the-status-it-keeps, status-reads-each-fact-where-it-lives-and-changes-nothing).

#### Scenario: Several base places in one status

- **WHEN** status is asked of three base places together, one with a fix on its branch, then of that one alone, then of it again once another fix was launched on its branch, then of a landed place kept for its pending end
- **THEN** each ask reads every place once, and the third gives both fixes on the branch (56, 58, 203)

#### Scenario: The history of one of many

- **WHEN** the engine scenario "status: a status of one of many places reads the history of that place once, and of no other" asks the status of one of three fixes, which holds a commit
- **THEN** the head of its branch is read once, the heads of the other two are not read, and it reads delivered (56, 57)

### Requirement: One status takes one reading of each terminal

One read of status SHALL read each terminal once for all that it gives of it:
what the terminal keeps, wherever the answer names it, and where it shows
each place's clues and each base's count, whatever the count of places and
of bases. It SHALL keep that reading for no other ask
but in the parts that `flume host` keeps
(status-reads-each-fact-where-it-lives-and-changes-nothing).

#### Scenario: Many bases in one status

- **WHEN** status is asked while 20 live places stand on 20 bases, each base with a workspace on five herdr servers, under the herdr profile
- **THEN** each record of a tab and each record of a workspace is read once, and the host's part gives each of the 100 workspaces with its base's count

### Requirement: One answer from one core

Every act's answer SHALL come from the one core, the same for the same
question about the same places whoever asks, and no surface SHALL
compute a stage's end, a status, a submission or a tidy of its own (60,
69).

#### Scenario: Asked three times

- **WHEN** status of one place is asked three times over the same fakes
- **THEN** the three answers are equal and none starts or tells an agent (S14)

### Requirement: One JSON form that only gains fields

Every answer SHALL serialize to one JSON form, the same through every
surface, and the suite SHALL hold each answer's field list so that an
answer losing a field fails the suite (61).

#### Scenario: A field removed

- **WHEN** an answer's form drops a field the suite's list holds
- **THEN** the suite fails naming the answer and the field

#### Scenario: A refusal is an answer

- **WHEN** a launch is refused
- **THEN** its answer is the same JSON form with the refusal and its reason, not an error of another shape (2, 61)

### Requirement: Status gives a repeating stage's group

Status SHALL give a repeating stage with its current group's place among
the change's groups at the head and how many there are, with the group's
number and title, read from the change when asked and never from the
notes; the person's form SHALL print it as `code 3/7` (56, 58, 142).

#### Scenario: Status mid-stage

- **WHEN** status is asked while a repeating code stage's repetition works on the second of three groups
- **THEN** the JSON form gives the group's place 2 of 3 with its number and title, and the person's form prints `code 2/3`

#### Scenario: A group added mid-stage

- **WHEN** a repetition adds a fourth group to a change of three and status is asked
- **THEN** status gives the count as 4, read at the head

### Requirement: Status gives the host's pools

Status SHALL give, for the host, each pool with its strategy and
threshold, and each account with its agents running, its bound, the time
it stops being spent, the words in which no reset was read for the hour
146 gives, its reading, its age and whether it is the host's, or why it
has none, why the host's reading was not read, and the window that holds
it past its threshold and until when; and no value of its environment
and no path but its configuration home (56, 144 to 146, 184, 185;
core.14).

#### Scenario: A pool with a spent account

- **WHEN** status is asked while work-1 runs two agents under a bound of four and work-2 is spent until 15:00
- **THEN** the pool `work` gives fill-first, work-1 with two running and a bound of four, and work-2 spent until 15:00 (56, 146)

#### Scenario: An account spent for an hour

- **WHEN** status is asked while work-3 is spent for an hour because no reset was read in "You've hit your limit" and its reading gives no window at its limit
- **THEN** work-3 gives its spent time and `spent_unread` with those words, and the person's form gives them under its line (56, 146)

#### Scenario: A pool with readings

- **WHEN** status is asked of a most-left pool stating no threshold, whose work-1 reads `five_hour` 42% used resetting at 17:00, taken two minutes ago from a fix's code agent in the session `s-1`, whose work-2's reading is twenty minutes old, and for whose work-3 no session has reported
- **THEN** the pool gives most-left and a threshold of 100, work-1 its window with 42, 17:00 and fresh, `read_at` when flume took it and `age` 120, the code agent's identity as `agent` and `s-1` as `session`, the JSON form keeping every field it gave before, work-2 its reading stale and `age` 1200, and work-3 no reading with `no session flume started has reported its windows`, in the JSON form and the person's, and neither gives a path (56, 184, 185)

#### Scenario: An account past its threshold

- **WHEN** status is asked while work-1's reading, taken now, gives `seven_day` 95% used, resetting Monday at 08:00, its pool stating a threshold of 90
- **THEN** work-1 gives `past` with `seven_day` and Monday at 08:00, and its window `past` (56, 185)

#### Scenario: The host's reading in the person's form

- **WHEN** the person's form is given of a pool whose work-6 reads `7-day` 100% from the host's reading, taken five minutes ago, and whose work-7's host's reading was not read because its file is missing
- **THEN** work-6's line gives `7-day 100% (resets <its reset>) · taken at <when> from the host's reading, 5m ago` and `past its threshold in 7-day until <its reset>`, and work-7's gives `the host's reading not read: the file is missing` (56, 184)

### Requirement: Status gives an agent's mode

Status SHALL give the current agent's mode as its layer wrote it, with
the layer it came from, the program whose entry of a table of programs
the agent took, the value its profile passed, and whether its profile
read the mode back; an agent whose settings give no mode SHALL be given
none. A start that began in another mode, and a never-begun end of
one, SHALL name the mode asked and the mode it began in, in the JSON
form and the person's (56, 161, 162, 169).

#### Scenario: A mode from the host's table

- **WHEN** status is asked of a fix whose agent took `edits` from the host's `[kinds.fix.agents]`
- **THEN** the agent's settings give the mode `edits` from `host-kind`, the value its profile passed and that it was read back, in the JSON and the person's form (S66, 56)

#### Scenario: A table's entry

- **WHEN** status is asked of a place whose agent took the `agent` entry of `{ agent = "careful", other = "edits" }` from `launch`
- **THEN** the agent's mode reads the table as written from `launch`, the entry `agent` and the value `careful` passed (56, 169)

#### Scenario: A mode not read back

- **WHEN** status is asked of a place whose agent's profile reads no mode back
- **THEN** the agent's mode says it was not read back (169)

#### Scenario: A start in another mode

- **WHEN** status is asked of a place whose code start began in `ask-each` where its record named `all`
- **THEN** it names the start, the mode asked `all` and the mode begun `ask-each`, and no variable (56, 161)

### Requirement: Status gives a start's conversation

Status SHALL give, with the current agent of a start after a spent one
or of a lost conversation's retry, the start whose conversation it
carries with whether that start stopped at its account's limit or was
lost, and whether the agent carries its conversation or, where it does
not, why; with a stage's move, whether its conversation went with it;
and each carried start that did not begin, with why; and never a
configuration home's path (49, 56, 146, 179; core.30).

#### Scenario: A carried agent

- **WHEN** status is asked of a place whose code start 2 carries the conversation of start 1 under work-2
- **THEN** the agent's conversation gives start 1, spent, and carried, and the move of code from work-1 to work-2 gives carried, in the JSON and the person's form (56, 146, S78)

#### Scenario: A conversation that stayed

- **WHEN** status is asked of a place whose code start 2 started afresh because work-2's `CLAUDE_CONFIG_DIR` does not reach start 1's conversation
- **THEN** the agent's conversation gives start 1, not carried, and why, naming `CLAUDE_CONFIG_DIR` and no path, and the move gives not carried (56, S55; core.30)

#### Scenario: A carried start that did not begin

- **WHEN** status is asked of a place whose carried start 2 ended before it said it started and whose start 3 started afresh
- **THEN** the place lists start 2 as carried and not begun with why, and the agent of start 3 gives start 1, not carried, and why (56, S79)

#### Scenario: A lost talk carried

- **WHEN** status is asked of a place whose talk start 2 carries the conversation of start 1, lost, under work-1
- **THEN** the agent's conversation gives start 1, lost, and carried, and the person's form reads that it carries the conversation of start 1, lost (49, 56, S113)

### Requirement: Status gives where a place's base was read

Status SHALL give, for each place, where its launch read the base's
revision: `merge-queue`, `origin`, `no-origin` or `origin-lacks`, as
`base_from` in the JSON form and beside the base in the person's form
(56, C.1).

#### Scenario: Where the base was read

- **WHEN** status is asked of a place cut at origin's base, and of one cut at the host's own where origin holds none
- **THEN** the JSON form gives `base_from` `origin` and `origin-lacks`, and the person's form `from main (at origin)` and `from trial (the host's own, origin holding none)` (56, C.1)

### Requirement: Status gives every place's line

Status SHALL give, for every place it gives, the place's line with each of its parts, its full form and its short form, made from the facts status read, in its JSON form, and the person's form SHALL print the line's full form under the place's heading (56, 61; core.14).

#### Scenario: A line in the JSON and the person's form

- **WHEN** status is asked of a fix place whose code agent works
- **THEN** its JSON gives `line` with `name`, `kind`, `stage`, `run`, `tasks`, `state`, `full` and `short`, and the person's form prints `fix--<name> · fix@1 · code · run 1 · working` under the place's heading (56, 61)

#### Scenario: The field list holds the line

- **WHEN** the place's answer's form drops `line` or one of its fields
- **THEN** the suite fails naming the answer and the field (61)

### Requirement: Status gives what the host's terminal lacks for flume's plugin

Status SHALL give, for the host, what the terminal's own configuration lacks for flume's plugin, each in the terminal profile's words, and the person's form SHALL print each under the line naming the watch; flume SHALL say it to no person but when asked (72, 122).

#### Scenario: A popup with no key

- **WHEN** the fake terminal says its configuration binds no key to flume's popup, and status is asked of one place
- **THEN** the host's `terminal_setup` gives those words, the person's form prints them under the watch's line, and nothing was sent to any pane (72)

### Requirement: Status gives the host's sources

The host's part of status SHALL give each source the host declares, its
file, its `kinds_dir`, the identity of every package that directory
holds, and why the file or the directory cannot be read where either
cannot, each read when asked (56, 159, 191; core.15).

#### Scenario: A source and a fault

- **WHEN** the host's sources directory holds `acme.toml`, whose `kinds_dir` holds `review@1/` and `review@2/`, and `bad.toml` with no `kinds_dir`
- **THEN** status's host part gives `acme` with its file, its `kinds_dir`, acme/review@1 and acme/review@2, and `bad` with the fault naming `kinds_dir` (S96, 56, 159, 191)

### Requirement: Status says which kinds the host takes

Status's host part SHALL say once which kinds the host's settings take, in the words that a refusal gives. Where they take every kind, the text for a person SHALL say so, and the JSON's `kinds_taken` SHALL be left out. A repository's part SHALL give each kind that the settings do not take as refused, with those words (`a-launch-is-offered-only-to-hosts-that-can-take-it`).

#### Scenario: The kinds in status

- **WHEN** the engine scenario `status_says_once_which_kinds_the_host_takes` and the unit test `the_kinds_the_host_takes_are_said_once` read status with no `[host] kinds`, with `only` and with `except`
- **THEN** the first prints "this computer's settings take every kind" and gives no `kinds_taken`, the others say theirs once, and a repository's kind that is not taken is refused with the same words

### Requirement: Status says the host's name

Status's host part SHALL give the name that the host goes by as `computer`, its `name` and whether an attach `kept` it, printed for a person in the line above the kinds that it takes. Where no attach kept it, the line SHALL say so, and that the first attach can give another with `--name`. flume host SHALL say both lines once at each start, before it takes any offer (`a-host-is-named-once-at-its-first-attach`).

#### Scenario: The name in status

- **WHEN** the engine scenario `status_says_the_hosts_name` and the unit test `the_hosts_name_is_said_above_the_kinds_it_takes` read status of a host whose system names it, and of one whose attach kept its name
- **THEN** each gives the name and whether it was kept, and only the first's line names `--name`

#### Scenario: The name at flume host's start

- **WHEN** the end-to-end test `the_name_that_an_attach_kept_is_the_computers` starts flume host with `[host] kinds` of two kinds alone
- **THEN** it says the computer's name and "this computer's settings take only timber/publish and timber/apply", once each

### Requirement: Status gives an agent's own settings

Status SHALL give the current agent's own settings, its program's entry
alone, each key with its value as its layer or its file gave it, its
layer and its file where it came from one, as
`programs.<program>.settings.<key>`; each file a layer named for the
program, with the keys left out of it and their owners; how its profile
passed them; and that they were not read back. An agent given none
SHALL be given no own settings, in the JSON form and the person's (56,
195).

#### Scenario: Keys from three layers

- **WHEN** status is asked of a fix in `work` whose agent took `line` from the host's `[agents.streams.work.programs.agent.settings]`, `tips` from the file `[agents.programs.agent]` names and `style` from the repository
- **THEN** its own settings give `programs.agent.settings.line` from `host-stream`, `programs.agent.settings.tips` from `host` with the file, and `programs.agent.settings.style` from `repository`, how they were passed, and that they were not read back (S100, 56)

#### Scenario: Keys left out of a file

- **WHEN** the host's file gave `env` and `perms.mode`, which the fake agent's profile reserves
- **THEN** the agent's own settings name the file with `env` and `perms.mode` left out and their owners, and no value of either (S100, 195)

#### Scenario: Another program's entry

- **WHEN** the host also gives `[agents.programs.other.settings] line = "b"`
- **THEN** the agent's own settings name nothing of `other` (195)

### Requirement: Status gives an account taken for its conversation

Status SHALL give the account of a start that took its lost start's
account for the conversation it carries as from the conversation,
beside the strategy, in the JSON and the person's form (56, 145).

#### Scenario: The conversation's account

- **WHEN** status is asked of a place whose talk start 2 took work-2, the account its lost start 1 ran under, while the strategy would choose work-1
- **THEN** the agent's account reads work-2 from the conversation, and the person's form says it is its conversation's (56, 145, S113)

### Requirement: Status names each process running a waiting conversation

Status SHALL give, with a place whose stage waits to carry a
conversation a process runs, each process as live last read it, by its
id and when it started, or what could not be read, and since when the
stage waits; and, with a conversation's stage reported lost whose last
start's pane holds an agent the terminal brought back, that flume left
it there (49, 56, 77, 207; core.30).

#### Scenario: A talk waiting on its session

- **WHEN** status is asked of a place whose lost talk waits while the fake agent reads its session live as process 4242
- **THEN** it gives process 4242 with when it started and since when talk waits, in the JSON and the person's form (49, 56, 207, S117)

#### Scenario: A bare agent left

- **WHEN** status is asked of a place whose talk reads lost while the fake terminal holds its agent brought back bare
- **THEN** the agent gives `left_in_pane`, and the person's form says the terminal brought it back and flume left it in its pane (56, 77, S113)

### Requirement: Status says where each standing address lives

The host's status SHALL give every address a source gives a standing
agent, pending or not, with its agent, stream, session and where that
came from, the stream's terminal, and what the terminal found at the
ask: one agent with its state, none, more than one, or why it could not
read; each terminal and session read once per status, and nothing kept
(56, 132, 190, 193; core.14, core.15).

#### Scenario: An agent found

- **WHEN** the host's status is asked while `madswan/planner`'s standing agent waits in `madswan` and two ends are pending for it
- **THEN** the address gives `madswan-planner`, the stream `madswan` from its address, the session `madswan` from `role`, the agent found waiting, and the two pending ends (56, 132)

#### Scenario: None of the name

- **WHEN** the fake terminal holds no `madswan-planner` in `madswan`
- **THEN** the address's standing says none found, and its pending ends stand beneath (132)

#### Scenario: More than one

- **WHEN** the fake terminal holds two `madswan-planner` in `madswan`
- **THEN** the address's standing says two found (132)

#### Scenario: A part not read

- **WHEN** the fake terminal refuses to read `madswan`'s agents with its words
- **THEN** the address's standing says it could not read, with those words (132)

#### Scenario: Nothing pending

- **WHEN** a source gives `madswan/ops` a standing agent and no end is pending for it
- **THEN** the host's status still gives `madswan/ops` with its standing (56)

#### Scenario: Two addresses in one session

- **WHEN** `madswan/planner` and `madswan/ops` each name an agent in `madswan`, and the host's status is asked
- **THEN** the fake terminal is asked for `madswan`'s agents once (core.15)

#### Scenario: The fields kept

- **WHEN** the suite's field list is read after this change
- **THEN** it holds each address's standing with its agent, stream, session and its `from`, terminal and what was found, and the wake's held answer, and an answer lacking one fails the suite (61; core.14)

### Requirement: Status gives an agent's effort

Status SHALL give the current agent's effort as its layer wrote it, with its layer, the program whose table entry it took, the value passed, and that it was not read back; none where its settings give none. Where the agent's account's environment names the variable its program reads over the effort, status SHALL name that variable as outranking it, never its value, in the JSON form and the person's (`status-gives-each-fact-of-each-place-with-where-it-came-from`).

#### Scenario: An effort from the launch

- **WHEN** status is asked of a place whose agent took `xhigh` from `--agent effort=xhigh`
- **THEN** the agent's settings give the effort `xhigh` from `launch`, passed and not read back, in the JSON and the person's form (S103, 56)

#### Scenario: An effort's table entry

- **WHEN** status is asked of a place whose agent took the `agent` entry of `{ agent = "high", other = "max" }` from `kind`
- **THEN** the agent's effort reads the table as written from `kind`, the entry `agent` and `high` passed, and the person's form names the entry

#### Scenario: An account's variable that outranks it

- **WHEN** status is asked of a place whose agent took `high` from `host-kind` and whose account's `env` names the variable the fake names as read over its effort
- **THEN** the agent's effort names that variable as outranking it, and no value of it (56, 197)

#### Scenario: No effort

- **WHEN** status is asked of a place whose agent's settings give no effort
- **THEN** the agent's settings give no effort, and the JSON form holds no `effort` for it (197)

### Requirement: Status gives each answer a session took

Status SHALL give, with each stage, every answer its current start took
in its session, in order, with its question, the act it came by, and
when it was sent and received, in the JSON form and the person's (42,
56).

#### Scenario: Two answers in one session

- **WHEN** status is asked of a fix whose code took one answer by a retry and one by a message in its first start's session
- **THEN** code gives both in order, each with its question, its answer, `retry` or `message`, and when it was sent and received (42, 56)

### Requirement: Status gives keep_open with its layer

Status SHALL give an agent's `keep_open` with its settings, as written,
with the layer it came from, flume's own one hour named `default`
(32, 56, 198).

#### Scenario: From the host's table for every agent

- **WHEN** the host gives `[agents] keep_open = "20m"` and no other layer gives one
- **THEN** status gives the agent's `keep_open` `20m` from `host` (32, 56)

### Requirement: Status gives the host's watch

Status SHALL give, for the host, the watch a caller keeps: its bound in
the host's `watch`, a bound or none, when its newest settle began as
`watch_settled`, when that settle ended as `watch_ended`, none while it
runs, and, while flume runs attended after a watch lapsed, when it
lapsed as `watch_lapsed`. The person's form SHALL say whether a caller
keeps watch, with its bound and when it last settled, or since when
none has (56, 61, 119, 208, 225; core.14).

#### Scenario: A watched host and an unwatched one

- **WHEN** a caller settled with a bound of two minutes one minute ago, and status is asked; then five minutes pass with no such settle, and status is asked again
- **THEN** the first gives `watch` with 120 seconds, `watch_settled` and `watch_ended`, and the person's form prints `a caller keeps watch: the places where something is pending settle every 2m, last at <time>`; the second gives `watch_lapsed` four minutes after that settle ended, and prints `no caller keeps watch since <time>: the places where something is pending settle at each command of flume's that acts` (119, 208, 225, S118)

### Requirement: Status gives no terminal a watch

Each terminal's answer in status SHALL keep its `watch` field, given
none for every terminal, and nothing of a terminal SHALL decide the
host's `watch` (61, 122, 208; core.14).

#### Scenario: The terminals' answers in status

- **WHEN** a caller keeps watch, the host binds the fake terminal and `trial` names `other`, and status is asked
- **THEN** each terminal's answer gives `watch` none, and the host's `watch` gives the caller's bound (61, 122, 208)

### Requirement: Status gives who answers a place

Status SHALL give each place's recipients, each with where it came from, a recipient a standing agent's launch gave with that agent and the source that declares it; the role a stop-short named; each end's key, and a stop-short's answer with who gave it and when (56, 130, 132, 193).

#### Scenario: Recipients and their sources

- **WHEN** one place names `ops` at its launch and another took its stream's answerer `east/operator`
- **THEN** status gives the first `ops` from the launch and the second `east/operator` from the stream's answerer, declared by the source `acme`, in the JSON form and the person's

#### Scenario: A recipient from a standing agent's launch

- **WHEN** a place was launched naming no recipient from the pane of `east-planner`, which `acme` gives `east/planner`
- **THEN** status gives `east/planner` from the standing agent `east-planner`, declared by `acme`: in the JSON form `recipients_from` with `from` `standing`, `agent` and `source`, and in the person's as `east/planner, from the standing agent east-planner that launched it, declared by acme` (56, 132)

#### Scenario: An answered question

- **WHEN** a construct's stop-short in `east`, naming `ops`, was answered by a retry naming its key from the run of `east/ops`
- **THEN** status gives the end's key, `east/ops` as its addressee, and the answer's words with `east/ops` and when

### Requirement: Status gives the roles a host wakes

Status SHALL give, for each stream, its answerer with the source that
declares it; each source's roles, or why they cannot be read; and for
each address an end or a message stands pending for, or a place whose
work is not over reports to, its run, or that it is carried or wakes
nothing and why (56, 132, 191, 193, 214).

#### Scenario: An address that wakes nothing

- **WHEN** an end stands pending for `east/planner`, which no source declares, on a place whose stream's answerer is `east/operator`
- **THEN** status gives the address with no run and that no source declares it, and the stream's answerer `east/operator`

### Requirement: Status gives a base place's fixes

Status SHALL give a base place whose kind names a fix its `fix_kind`,
with where it came from; its `fix_limit`; its `forecast`, the newest a
settle held, with when, its head, the base's revision, and clear, in
conflict with its files and entries ahead, or unread with why; and its
`fixes`, each with its number, place, cause, launch time and end: live,
landed with its commit, dropped, or refused with its words. Status SHALL
form no forecast of its own (56, 58, 203; core.15).

#### Scenario: A base place whose first fix is live

- **WHEN** `train--spring`'s kind names `mend` with a bound of 2, a forecast conflict on `README.md` at `c0ffee` launched `mend--spring-1`, which works, and status is asked
- **THEN** `train--spring` gives `fix_kind` `repo/mend@1` from the repository, `fix_limit` 2, its forecast in conflict on `README.md` at `c0ffee` with when it was read, and `fixes` holding fix 1, `mend--spring-1`, its cause the forecast, live; it waits on its places with `on_branch` naming `mend--spring-1`; and the fake merge queue logged no forecast for the status (56, 203)

#### Scenario: A fix landed, in the person's form

- **WHEN** `mend--spring-1` has landed with commit `abc123` and the next forecast was clear, and the person's form of status is asked of `train--spring`
- **THEN** it gives the kind of its fixes with where it came from and `1 of 2 fixes`, `forecast clear` with the base's revision, and fix 1 landed as `abc123`; the JSON gives the same fix with `ended` landed and `commit` `abc123` (56, 61)

### Requirement: Status gives a fix's base place

Status SHALL give a fix flume launched its `fix_of`, naming the base
place, the fix's number and its cause, and its recipients' source as
`base-place`. Every field of a base place's fixes and `fix_of` SHALL be
left out of every place it does not apply to, the JSON form only gaining
fields (56, 61, 203; core.14).

#### Scenario: The fix names its base place

- **WHEN** a forecast conflict launched `mend--spring-1` for `train--spring`, and status is asked of it
- **THEN** it gives `fix_of` naming `train--spring`, fix 1 and the forecast, and its recipients `ops` from `base-place` (43, 56, 203)

#### Scenario: Fields left out of other places

- **WHEN** status is asked of a change no base place launched, and of a base place whose kind names no fix
- **THEN** the change gives no `fix_of`, `fix_kind`, `forecast` or `fixes`, and the base place gives none of them either (61)

### Requirement: Status gives every end expired on the host

Status SHALL give, for the host, each end expired for a recipient, of every place, tidied ones among them, with its place, its key, its delivery's key and drive, the recipient, whether its name is known and when it expired, reading each store's delivery events once for the ask, and the person's form SHALL print each (43, 56; weir 104, 106; core.15).

#### Scenario: Two expired ends

- **WHEN** two tidied fixes' landings are pending for `bomdrive` past the host's span, and status is asked of the host
- **THEN** the JSON form's `expired` gives both, each naming `bomdrive`, `known` false, its place, its delivery's key and its drive, and the person's form prints a line for each saying `never confirmed`

### Requirement: Status gives a statechart place's statechart

Status SHALL give a place of a statechart kind each region with the
state it holds, since when and whether it is final, its counters,
whether its run is over, each decision standing with its region, kind,
answers and shows, each answer given with who gave it, when and whether
it was applied, and each stage entered with its entry, join, send-backs
and sessions (56, 175, 176).

#### Scenario: Persona at its test stage

- **WHEN** persona's test stage runs two sessions, one delivered and one working
- **THEN** status gives region `stages` at `test` since its entry, region `stages.test.run` at `working`, the stage `stages.test` at entry 1 joined by all with its two sessions, each session as a stage with its state, and the run not over (56, 175)

#### Scenario: A decision standing

- **WHEN** persona's region `stages` reaches `stopped`, whose decision answers `retry` and `drop`
- **THEN** status gives the decision at region `stages` with its kind `stalled` and its two answers, and says the place waits on its caller for it, since when (56, 130, 176)

### Requirement: Status gives each live session's agent

Status SHALL give, for a place of a statechart kind, each live
session's agent as it gives a simple kind's current stage's agent, in a
list of the place's agents, and its JSON SHALL only gain fields (56,
core.14).

#### Scenario: Two agents

- **WHEN** two sessions of a statechart place run
- **THEN** status gives both agents, each with its identity naming its session, its account and its settings with where each came from, and a simple kind's place gives the same JSON it gave before with an empty list (56, core.14)

### Requirement: Status gives each account's configuration home

Status SHALL give each account of a pool its configuration home: the
value of the variable its program's profile names, its `~` and each
`$VAR` read against the host user's login environment as a start reads
the account's `env`; and none where the profile names no variable, the
account's variables give none or give it empty. The JSON form SHALL
give `home` on every account, a path or `null` (56, 144, C.4; core.14).

#### Scenario: Each account's home

- **WHEN** the agent profile names `FAKE_HOME` as its home's variable, the login environment's `HOME` is `/home/op`, and status is asked of a pool whose work-1 gives `FAKE_HOME = "~/.agent-work-1"` and a token, work-2 gives no `FAKE_HOME`, work-3 gives it empty, and other-1, of a program whose profile names no variable, gives `FAKE_HOME = "~/.other"`
- **THEN** work-1 gives `home` `/home/op/.agent-work-1`, and work-2, work-3 and other-1 give `home` `null`, in the JSON form; the person's form gives `configuration home /home/op/.agent-work-1` under work-1's line and no home under the others; and neither form gives the token (56, C.4; core.30)

#### Scenario: The home among the fields the form holds

- **WHEN** the answers' suite reads a status whose pool holds an account with a home and one with `home_unread`
- **THEN** `status.host.pools[].accounts[].home` and `status.host.pools[].accounts[].home_unread` are among the fields it holds, so a form that drops either fails naming it (61; core.14)

### Requirement: Status says why it cannot read an account's home

Where the value of an account's home's variable names a variable the
host user's login environment lacks, status SHALL give the account no
home and `home_unread`, words naming the account's variable and the
one the login environment lacks and no value, in the JSON form and the
person's; and SHALL leave `home_unread` out of the JSON form while it
holds no words (56, C.4; core.14, core.30).

#### Scenario: A home the login environment cannot read

- **WHEN** status is asked of a pool whose work-4 gives `FAKE_HOME = "$WORK_HOMES/four"`, the agent profile naming `FAKE_HOME`, and the login environment gives no `WORK_HOMES`
- **THEN** work-4 gives `home` `null` and `home_unread` reading `env.FAKE_HOME names $WORK_HOMES, which the host user's login environment lacks`, the person's form gives `no configuration home:` with those words under its line, and no account that has a home or none gives `home_unread` (56, C.4)

### Requirement: An account's variables stay masked beside its home

Status SHALL give an account's configuration home with its account
among the host's pools alone, and SHALL give the variable that names
it as `<set>` wherever it gives an account's variables: in an agent's
settings and in the host's configuration values (56, C.4; core.30).

#### Scenario: The home given and its variable masked

- **WHEN** status is asked of a place whose code agent runs on work-1, whose `FAKE_HOME = "~/.agent-work-1"` names its home
- **THEN** the host's pools give work-1's home `/home/op/.agent-work-1`, and the agent's settings give the variable `FAKE_HOME` from `account` as `<set>`, and no other part of the answer gives its value as written or read (56; core.30)

### Requirement: Status gives a role's messages and the places reporting to it

For each address it gives, status SHALL give each message pending at it with its key, who sent it, when, its words' first line, whether it is waiting or noticed and since when, its last notice, each hand-over and whether it is expired, and each place whose work is not over that names it among its recipients, each read at the ask (56, 214; core.15).

#### Scenario: A role's messages and the places reporting to it

- **WHEN** the run of `east/ops` launched two places naming no recipient, both still working, and a message from `ops` is pending at `east/ops`, handed to it by nothing
- **THEN** status gives `east/ops` with its run, `messages` holding the message's key, `ops`, when and its first line, waiting, handed to none, and `reporting` naming both places; the person's form gives the same under the address (56, 214, S128)

#### Scenario: A place whose work is over

- **WHEN** one of those places lands and is tidied
- **THEN** status gives `reporting` naming the other alone

### Requirement: Status gives a stage's hibernation and its resumes

Status SHALL give, of a place's current stage, whether its kind
hibernates it; its agent's `hibernate_after`, as written, with the
layer it came from, flume's own one hour named `default`; of one
hibernating, since when and why, `idle`, `caller` or `kept_open`; and
each resume of its current start: when, what started it, `caller`,
`message` or `answer`, its agent's identity, and whether it carried
its conversation or why not. The form SHALL gain these fields and lose
none (56, 61, 212, 213).

#### Scenario: A hibernating conversation

- **WHEN** status is asked of a place whose talk hibernated idle at t under the host's `[agents] hibernate_after = "30m"`
- **THEN** it gives talk hibernating since t, why `idle`, `hibernate_after` `30m` from `host`, and no live agent, in the JSON and the person's form (56, 212, S124)

#### Scenario: A resumed stage

- **WHEN** status is asked of a place whose talk was resumed by a message and carried its conversation
- **THEN** it gives talk's one resume, by `message`, its agent's identity ending `talk:1.1`, carried (56, 213)

#### Scenario: A resume not carried

- **WHEN** status is asked of a place whose talk's resume found its transcript gone
- **THEN** it gives the resume not carried with the profile's words why, naming no path, and talk's second start fresh (56, 213, S127; core.30)

### Requirement: Status gives a standing role's address and place

Status SHALL give every address whose standing role's place stands,
with that place and since when it hibernates where it does; and of a
standing role's place, its branch empty and each checkout with its
repository, folder, base, revision, when it was moved, where its base
was read, its last move not made with when and why, and what it holds,
read at the ask, in the JSON and the person's form (56, 80, 193, 214;
core.14, core.15).

#### Scenario: A hibernating standing role with nothing pending

- **WHEN** `east/ops`'s place hibernates and nothing is pending at `east/ops`
- **THEN** status gives `east/ops` among the host's addresses, with `standing_role` naming its place and since when it hibernates, and the person's form gives the same under the address

#### Scenario: Its checkouts

- **WHEN** status of `east/ops`'s place is asked, its `blueprints` checkout holding an untracked file and its last move not made
- **THEN** it gives two checkouts, `blueprints`'s holding the file and its move not made with when, the tip and the words, and the person's form gives no branch line for the place

#### Scenario: A place of a run

- **WHEN** status of a fix's place is asked
- **THEN** it gives no checkouts, and its JSON's other fields are as before

### Requirement: Status gives each repository its ask names

A status ask SHALL be able to name repositories by their folders. For
each one, status SHALL give the binding at the default branch as the
repository holds it, and the merge queue that the binding names. It
SHALL give each kind that flume can run there, whether it lands, and the
words of the binding's refusal of it (20, 105, core.3). It SHALL give no
`repositories` field where the ask names no repository (core.14).

#### Scenario: A merge queue that lands the default branch

- **WHEN** status names a repository that binds a merge queue which lands its default branch, and a change profile
- **THEN** the merge queue is ready, and no kind is refused

#### Scenario: A kind that reads a change

- **WHEN** status names a repository that binds a ready merge queue and no change profile
- **THEN** each kind that reads a change is refused with words that say that the repository binds no change profile

#### Scenario: No repository named

- **WHEN** status is asked with no repository
- **THEN** its JSON has no `repositories` field

### Requirement: Status names what a repository lacks and fetches nothing for it

Where the merge queue of a repository is not ready, status SHALL give
words that name the file or the table that is missing. Status SHALL
read a repository as the host's copy holds it, and make no call to a
remote and no head ask (`sluice-host-alone-fetches-and-only-when-an-act-asks`;
core.15).

#### Scenario: No declaration

- **WHEN** status names a repository whose default branch holds no `.config/flume.toml`
- **THEN** its merge queue is not ready, and its words say that the branch holds no `.config/flume.toml`. Each of flume's own kinds lands, and the binding refuses it with those words

#### Scenario: A declaration that names no merge queue

- **WHEN** status names a repository whose `.config/flume.toml` has a `[profiles]` table with no `merge_queue`
- **THEN** the merge queue's words say that the declaration names no `merge_queue` in its `[profiles]`

#### Scenario: Nothing fetched

- **WHEN** status names a repository that binds a merge queue
- **THEN** the kinds seam's read of the binding is the held one, and the merge queue is asked only whether it lands the default branch and for its copies

### Requirement: Status gives a base place's take

Status SHALL give a base place that was asked a take its `take`: the
take's number, its submission by the merge queue's id, the base's
revision it took, when it was asked, and its state, open, held, landed
with its commit, failed, in conflict with its files, refused or
withdrawn, with the merge queue's words. `take` SHALL be left out of
every place asked none, the JSON form only gaining fields (56, 61,
212).

#### Scenario: A take open, then landed

- **WHEN** the caller asked `train--spring` to take `main` in at `d00d`, the fake merge queue holds the take under test as `#4`, and status is asked, then the take lands as `e1e1` and status is asked again
- **THEN** the first gives `take` 1, submission `4`, revision `d00d`, when it was asked, and open; the second gives it landed with commit `e1e1`; the person's form says `take 1 of main landed as e1e1` (56, 212)

#### Scenario: Left out of other places

- **WHEN** status is asked of a change and of a base place asked no take
- **THEN** neither gives `take` (61)

### Requirement: Status gives a place's recipients, what waits, what was made and the ends owed to no role

Status SHALL give, beside clause 56's other facts, each place's recipients and its ends; for a place waiting on its caller, the move, since when and whether it is stalled; for a place whose stop-short's answer is being taken, the take, its stop-short's key, in place of the move; a role run's address; each stage's made lines; and the ends owed to an address the host names no role for (43, 56, 75, 129, 130, 132).

#### Scenario: The fields kept

- **WHEN** the suite's field list is read after this change
- **THEN** it holds each address's standing with its agent, stream, session and its `from`, terminal and what was found, and the wake's held answer, and an answer lacking one fails the suite (61; core.14)

#### Scenario: An answer being taken

- **WHEN** the suite's field list is read
- **THEN** it holds a place's `answer_take`, its `stop_short` and each field of its `take`, and an answer lacking one fails the suite (61, 75)

### Requirement: Status gives each end's delivery and where it stands for each recipient

Status SHALL give each end with its delivery's key, drive, number and
expiry, its hand-overs, and per recipient whether it is owed, expired,
delivered by its position in that store with when the position passed
it, or keeping its own position, and whether its name is known (43, 56,
129, 130, 132).

#### Scenario: A stalled place with a pending end

- **WHEN** status is asked of a place stalled on a retry of construct whose end was handed to `ops` by notice and confirmed by it, and is owed to `madswan/planner`
- **THEN** the answer gives the move, since when, stalled, the end's drive and number, its hand-over to `ops` with when, its delivery to `ops` by `ops`'s position with when, and owed to `madswan/planner`, a name never confirmed under

### Requirement: Status gives an agent's model

Status SHALL give the current agent's model as its layer wrote it, a table of programs as written, with the layer it came from, the program whose table entry the agent took, none for a name given whole, and the name its command passed. An agent whose settings give no model SHALL be given none, in the JSON form and the person's (`status-gives-each-fact-of-each-place-with-where-it-came-from`).

#### Scenario: A model given whole

- **WHEN** status is asked of a place whose agent took `large` from `--agent model=large`
- **THEN** the agent gives the model `large` from `launch`, no entry and `large` passed, in the JSON and the person's form

#### Scenario: A model's table entry

- **WHEN** status is asked of a place whose agent took the `agent` entry of `{ agent = "large", other = "small" }` from `host-kind`
- **THEN** the agent's model reads the table as written from `host-kind`, the entry `agent` and `large` passed, and the person's form names the entry and the name passed

#### Scenario: No model

- **WHEN** status is asked of a place whose agent's settings give no model
- **THEN** the JSON form holds no `model` for the agent beyond its settings', and the person's form names none

### Requirement: Status names each degraded part of an agent

Status SHALL give, with the current agent, each part of the agent seam that its program's profile does not build, in the parts' order, with how flume reads it: in the JSON form as `degraded`, each with its `part` and `read`, left out where none is, and in the person's form as a line for each. It SHALL name no part degraded that the profile builds (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: A profile that offers no hooks

- **WHEN** status is asked of a place whose fake agent offers no send-back, guard or on-quiet and builds every other part
- **THEN** the agent's `degraded` gives `send_back`, `guard` and `on_quiet` in that order, each with how flume reads it, and the person's form a line for each, as `send-back degraded: not offered, so it may go quiet with its deliverable missing`

#### Scenario: A profile that builds every part

- **WHEN** status is asked of a place whose agent's profile builds every part
- **THEN** the agent's JSON holds no `degraded`, and the person's form names no part degraded

#### Scenario: A profile that reads the five from its terminal

- **WHEN** status is asked of a place whose fake agent reads received, asking, own work and last words from its terminal and builds every other part
- **THEN** the agent's `degraded` gives `received`, `asking`, `own_work` and `last_words` in that order, each with how flume reads it from the terminal, and the person's form a line for each, as `own work degraded: read from the terminal, none once two settles a minute or more apart read the agent waiting, and running until then`

### Requirement: Status names an agent the host held in no scope

Status SHALL give, with each live agent whose start the host, which holds its starts in scopes, could hold in no scope of its own, why, as the place recorded it: in the JSON form as `unscoped`, left out otherwise, and in the person's form as the line `no scope, so it runs in its terminal's cgroup: <why>` (`a-memory-kill-ends-only-the-work-it-kills-in`).

#### Scenario: An agent the host held in no scope

- **WHEN** the fake host is scripted to make no scope, saying `no user manager`, and status is asked of a fix whose code stage started
- **THEN** the place records the start's hold with no scope and `no user manager`, the agent's `unscoped` is `no user manager`, and the person's form gives the line `no scope, so it runs in its terminal's cgroup: no user manager`

#### Scenario: An agent held in its scope

- **WHEN** the fake host is scripted with a scope, and status is asked of a fix whose code stage started
- **THEN** the agent's JSON holds no `unscoped`, and the person's form names no scope missing

### Requirement: Status gives the program an account named

Status SHALL give the current agent of a stage whose layers name no program, run on a pool, with its program from `account`, beside the account and where it came from, in the JSON form and the person's (`status-gives-each-fact-of-each-place-with-where-it-came-from`).

#### Scenario: A review on the account's program

- **WHEN** status is asked of a place whose review names no program and started on other-1 of `other` from the strategy
- **THEN** the agent's program reads `other` with its layer `account`, its account other-1 from the strategy, and the person's form says the program came from the account

### Requirement: Status gives an agent's drive variables with their layer

Status SHALL give an agent's `drive_variables` with its settings, the names as written in their order, with the layer they came from, in the JSON form and the person's. An agent whose layers give none SHALL be given no `drive_variables` (`an-agents-settings-give-it-its-places-drive`).

#### Scenario: From the host's kind

- **WHEN** the host gives `[kinds.fix.agents] drive_variables = ["TOOL_DRIVE", "OTHER_DRIVE"]`, and status is asked of a fix of the drive `drv-a` whose code agent started
- **THEN** status gives the agent's `drive_variables` `["TOOL_DRIVE", "OTHER_DRIVE"]` from `host-kind`, the place's drive `drv-a`, and no value of either variable among its account's variables

### Requirement: Status words a stop-short's role by what it says

Where a stop-short named a role, status's person's form, the inbox and a session's words SHALL give a stop-short that found work as handed to that role, and one that needs an answer as asking it; a stop-short that says neither SHALL read as needing an answer. The JSON form SHALL give the role as the stop-short's `addressee` beside its `needs`, whichever it says (a-question-for-the-caller-needs-an-answer-and-found-work-is-what-a-stage-before-settles).

#### Scenario: A stage that found work for a role

- **WHEN** a construct stopped short having found work for `west/ops`, saying "The plan misreads the queue."
- **THEN** its stage's line gives `handed to west/ops, saying: The plan misreads the queue.`, and no `asking`

#### Scenario: A stage that needs an answer from a role

- **WHEN** a construct stopped short needing an answer from `west/ops`, saying "Which queue is deployed?"
- **THEN** its stage's line gives `asking west/ops, saying: Which queue is deployed?`

#### Scenario: A place waiting on found work in the inbox and a stall

- **WHEN** a place waits on its caller on a construct's stop-short that found work for `east/ops`, and a stall of it reached `east/planner`
- **THEN** the inbox gives its stop-short as `found work, handed to east/ops`, the stall's end line as `its stop-short found work, handed to east/ops`, and a session's words as `found work, handed to east/ops:`, none of them `asking`

### Requirement: Status gives the age of the copy

Status SHALL give `copies` beside each place's base and head, each
checkout of a standing role and each repository's binding: each copy
its merge queue keeps, or the host's fetcher where it binds none, with
its remote, when its last answered fetch began and ended, a refusal
that stands, and its `age` in seconds at the ask; or why they could not
be read. It SHALL read each repository's merge queue once, its
submissions and copies together
(`sluice-host-alone-fetches-and-only-when-an-act-asks`).

#### Scenario: A bolt's copy and its age

- **WHEN** the fake merge queue keeps `origin`'s copy of the repository begun at 1,000 seconds and ended at 1,002, two bolts of it are live, and status of every place is asked at 1,060 seconds
- **THEN** each bolt gives one copy of `origin` begun at 1,000, ended at 1,002, with no refusal and an `age` of 60, and the fake merge queue was asked for its copies once and for its submissions once

#### Scenario: Copies that could not be read

- **WHEN** the fake merge queue cannot give its copies, saying why
- **THEN** each of its places gives `copies` as could not read, with the merge queue's words, and its other facts as before

#### Scenario: A repository's copy

- **WHEN** status names a repository that binds the fake merge queue, which keeps `origin`'s copy fetched once
- **THEN** the repository gives that copy beside its binding, with its age

#### Scenario: A repository that binds no merge queue

- **WHEN** a fix is launched at 1,000 seconds in a repository whose binding names no merge queue, the fake fetcher keeping `origin`'s copy from that launch, and status of the place and of the repository is asked at 1,030 seconds
- **THEN** each gives one copy of `origin` begun at 1,000 with an `age` of 30, and the fake fetcher was asked for its copies with no call to a remote

### Requirement: Status names an agent's own work

Status SHALL give a place's current agent's `own_tasks`: each task of its own work its profile names, with `id`, `description`, `since` and `running`, how long it had run when status read the place. The person's form SHALL say `its own work running` after the state of an agent read waiting whose own work runs, and SHALL give a line `own work: the task <id> (<description>), running <age>` for each task (`the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said`).

#### Scenario: An agent waiting on a background task

- **WHEN** status is asked of a fix whose code agent delivered and is read waiting with its own work running, the task `b1` described `run the suite` since 16 hours and 8 minutes before
- **THEN** the agent's `own_tasks` gives `b1` with its description, its `since` and `running` 58 080, and the person's form gives `waiting, its own work running` and `own work: the task b1 (run the suite), running 16h 8m`

#### Scenario: An agent with no own work

- **WHEN** status is asked of a place whose agent is read waiting with no own work
- **THEN** `own_tasks` is empty, and the person's form gives no own-work line

### Requirement: Status gives the reading's window that holds an account spent

Where an account is spent until its reading's reset because its words
named none, status SHALL give `spent_window`, with that window and the
words, and no `spent_unread`, and the person's form SHALL say so under
the account's line (56, 146, 184).

#### Scenario: An account held to its reading's reset

- **WHEN** status is asked while work-4 is spent until Monday because no reset was read in "You've hit your weekly limit" and its host's reading gives its `7-day` window 100% used resetting Monday
- **THEN** work-4 gives its spent time, Monday, and `spent_window` with `7-day` and those words, and no `spent_unread`, and the person's form gives `spent until its reading's reset in 7-day: no reset read in "You've hit your weekly limit"` under its line (56, 146, 184)

### Requirement: Status gives a place's input

Status SHALL give a place's brief whole, as its launch kept it, and the
file that holds its launch's parameters, each none where the launch
gave none. The person's form SHALL give the brief's first line and the
parameters' file (56).

#### Scenario: A brief and parameters

- **WHEN** the engine scenario `status_gives_the_input` launches a fix with a brief of two lines and parameters, and a second fix with neither
- **THEN** status gives the first fix's `brief` whole, both lines, and its `params` as the file in the place's own folder, and gives the second fix neither (56)

#### Scenario: The input in the person's form

- **WHEN** the unit test `a_places_input_lines` forms a place whose brief has two lines and whose parameters lie in a file
- **THEN** the place's lines give `brief:` with the brief's first line, and `parameters:` with the file (56)

### Requirement: Status gives a base place's wait on the entries its conflict named

Status SHALL give a base place that waits on the entries its conflict
named its `contested`: what found the conflict, each entry by its id and
what submitted it, the branch whose queue holds them, the base's
revision tested against, and since when. Its `waits_on` SHALL be
`merge_queue`, never stalled for it, and the person's form SHALL say
`waits on #<id> (<from>), queued on <branch>, since <time>`. `contested`
SHALL be left out of every other place (56, 61, 130, 203).

#### Scenario: Waiting on an entry ahead

- **WHEN** `train--spring`'s submission conflicted with the waiting entry of `bolt/ahead` on `main`, six minutes pass, and status is asked
- **THEN** it gives `contested` naming the conflicting submission, the entry's id with `bolt/ahead`, `main` as the queue, the base's revision tested against and since when; `waits_on` `merge_queue`; no stall, and none delivered (56, 130, 203)

#### Scenario: The wait in the person's form

- **WHEN** the unit test `a_base_place_waiting_on_an_entry_in_the_persons_form` prints a base place whose `contested` names `#1205` from `bolt/x`, queued on `main`, since a time
- **THEN** it prints `waits on #1205 (bolt/x), queued on main, since` that time (56)

#### Scenario: Left out of other places

- **WHEN** status is asked of a change, and of a base place whose conflict named no entry
- **THEN** neither gives `contested` (61)

### Requirement: Status gives each fix's revision of the base

Status SHALL give each fix of a base place the base's revision it was
launched against as its `onto`, left out where none is held, and the
person's form SHALL count, beside the kind's bound, the fixes launched
against the revision of the newest fix (56, 61, 203).

#### Scenario: A fix's revision

- **WHEN** a forecast conflict at `c0ffee` launched `mend--spring-1`, status is asked, and the unit test `a_fix_landed_in_the_persons_form` prints it
- **THEN** the fix gives `onto` `c0ffee`, and the person's form gives `1 of 2 fixes at c0ffee` (56, 203)

### Requirement: A status answer gives the merge queue ten seconds in all

One status answer SHALL wait for the merge queue 10 seconds at most in all: for every repository, every checkout and every line of its answers together, the host's fetcher's copies among them. Once they pass, it SHALL wait for no more of it, so flume host answers each status ask within its client's 60 seconds, an ask that waits for a second read among them (`no-wait-on-another-tool-holds-a-resident-past-its-bounds`).

#### Scenario: Every read of one answer shares the bound

- **WHEN** the unit test `every_read_of_a_status_shares_one_bound` asks status of three places of two repositories, a standing role's place with a checkout, and a repository by its folder, over a fake merge queue and a fake fetcher that log each read's bound
- **THEN** every read logged names one and the same moment, 10 seconds after the status was asked

### Requirement: Status gives the merge queue's part as last read, with its age

Where the merge queue does not answer within a status answer's bound, status SHALL give each submission, and the copies of each place, checkout and repository, as flume host last read them, with `last_read`: when, its `age` in seconds at the ask, and words saying why none is newer. With no such read, they SHALL be could not read, with those words. A part read in time SHALL have no `last_read` (`a-read-holds-each-change-before-its-ask-and-waits-for-no-pass`).

#### Scenario: A silent merge queue after a read

- **WHEN** the engine scenario `status: a merge queue that does not answer leaves its part as last read, with its age` reads the status of a submitted fix and of its repository at 1,000 seconds, has the fake merge queue go silent with its words, and reads both again at 1,060
- **THEN** the first answer has no `last_read`, and the second gives the fix's submission and copies and the repository's copies as the first did, each with a `last_read` at 1,000 with an `age` of 60 and those words, and names nothing in `cannot_read`

#### Scenario: A silent merge queue never read

- **WHEN** the same scenario reads the status of a fix whose fake merge queue was silent from the start
- **THEN** its submission and its copies are could not read with the merge queue's words, it has no `last_read`, and every other fact of the fix is given

#### Scenario: Printed for a person

- **WHEN** the unit test `a_part_last_read_is_printed_with_its_age` prints a place whose `last_read` is 60 seconds old
- **THEN** the lines say that the merge queue's part is as last read 60 seconds ago, with the words saying why

### Requirement: Status says since when a place's facts were not read anew

Where another tool has not answered about a place, status SHALL give what flume holds of the place as it stands, and its head, its change and whether its stage delivered as flume host read them last. `cannot_read` SHALL say so with the time of that read, or that they are not known yet, and the place's line SHALL end `as read at` that time or `not read yet` (`a-read-holds-each-change-before-its-ask-and-waits-for-no-pass`).

#### Scenario: A silent claim store

- **WHEN** the unit test `a_status_answers_while_the_claim_store_stays_silent` asks the status of a place whose claim store answers nothing, after a change of the place's priority
- **THEN** the place has the new priority, and its `cannot_read` says that a tool has not answered

### Requirement: Status says when a finished place was read

Status SHALL give a place whose work is over, with no agent, question or submission of it open, `read_at`: when its git was read, in seconds since 1970. A person SHALL read it as `as read at` with the time of day in the computer's zone, and the day where that is not today. Every other place SHALL have no `read_at` (`flume-host-answers-status-from-the-status-it-keeps`).

#### Scenario: The time in the status

- **WHEN** the unit test `a_place_whose_work_is_over_is_read_again_only_by_its_name` asks the status of every place, and that of a landed place by its name 600 seconds later
- **THEN** the first gives that place the time of its read and a delivered place none, and the second gives the time of the ask

#### Scenario: The time printed for a person

- **WHEN** the unit test `a_finished_places_status_says_when_it_was_read` prints a place read at ten past two in the afternoon, on that day and on the next
- **THEN** the lines say `as read at 2:10 PM`, and on the next day the day too

### Requirement: Status says since when a place's merge queue cannot be reached

While flume host cannot reach the merge queue, status SHALL give each place that
waits on it, its `waits_on` `merge_queue`, a `merge_queue_unreached_since`: when
the first try did not reach it. The person's form SHALL say so in a line. A place
that waits on anything else SHALL have none, and a merge queue whose subscription
alone ended SHALL count as reached (`each-wait-names-whom-or-what-it-waits-on`).

#### Scenario: A submission whose merge queue is away

- **WHEN** the engine scenario `a_merge_queue_that_cannot_be_reached` reads the status of a submitted fix and of one that waits on its caller, as the subscription ends, after three tries that reach nothing, and once the queue is reached again
- **THEN** only the submitted fix gives it, only while the queue is away, and as the time of the first of the three tries

#### Scenario: Told once

- **WHEN** the unit test `a_settle_and_a_heard_change_name_their_places` has the merge queue go away, stay away and come back
- **THEN** flume host tells a change of the host as it goes and as it is back, and none for a further try

#### Scenario: The person's form of a queue that is away

- **WHEN** the unit test `a_place_says_since_when_its_merge_queue_cannot_be_reached` prints a place with it and one without
- **THEN** the first has a line that says it waits on the merge queue and since when that cannot be reached, and the second has none

### Requirement: Status shows the hold that a submission waits on

Where the merge queue's record gives a hold that keeps the place's submission waiting, status SHALL give it with the submission, `branch_hold` with its check, file and since when in the JSON form, and one line naming the branch, the check and the file in the person's form. The place's state SHALL stay `submitted` (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: The JSON form

- **WHEN** the engine scenario "branch held: status shows the hold while it stands" reads the status of a fix whose base is held, and again once the hold ended
- **THEN** the first gives the submission with the hold's check, file and since when and the place's line `submitted`, and the second gives no hold

#### Scenario: The person's form

- **WHEN** the unit test `a_submissions_line_names_the_hold_it_waits_on` prints a submission held on `root:format` and `src/lib.rs` on `main`, and one with no hold
- **THEN** the first has a line naming `main`, `root:format` and `src/lib.rs`, and the second has none

### Requirement: Status gives each message at a place's agent's address

With a place, status SHALL give its agent's address and each message there in the order recorded: its key, first line, sender and time, whether waiting, noticed or confirmed and since when, its last notice's time, when and by what it was read, whether expired, and what a waiting one waits on, the next settle from its agent's hibernation begun to its exit recorded. The person's form SHALL give the same (`a-message-reaches-its-agent-or-waits-and-never-answers-its-question`).

#### Scenario: A message in each state

- **WHEN** the engine scenario `place status: status gives each message at a place's address` asks status of a begun fix, its agent working and giving no channel, with one message confirmed, one noticed twice and unread, and one waiting
- **THEN** status gives the three in that order, each with when it was sent, the second with the later notice's time, the third waiting on its agent's work, and the last two alone waiting until their agent confirms them

#### Scenario: A message behind a standing notice

- **WHEN** the same scenario records a fourth message while the second's notice stands
- **THEN** status gives the fourth waiting, and what it waits on is the next notice, with when that is due

#### Scenario: The person's form

- **WHEN** the unit test `status_gives_a_places_messages` writes the person's form of a place with a message from `ops` noticed at 14:02 and one waiting on its stage's answer
- **THEN** the form gives, under the place, the first noticed at 14:02 with its first line, and the second naming that the stage waits on an answer, each with when it was sent and that it waits until its agent confirms it

### Requirement: Status says when a message was sent and until when it waits

Status SHALL give each unconfirmed message at an address with when it was sent and that it waits until its agent confirms it, `at` and `waits_until`, `confirmed`, in the machine's form. The person's form SHALL say both, and give each time of a message in the reader's local time (`a-message-reaches-its-agent-or-waits-and-never-answers-its-question`).

#### Scenario: The reader's local time

- **WHEN** the unit test `a_messages_times_are_in_the_readers_zone` writes a message sent at 14:02 UTC for a reader five hours west of UTC
- **THEN** the line says that it was sent at 09:02 with its day, and that it waits until its agent confirms it

### Requirement: Status gives each message left at a place that ended

Status of the host SHALL give, as `undelivered`, each message unconfirmed, but of an amendment, at the address of a place that ended, with the address, its key, first line, sender and time, whether it is expired, whether its sender was told and the command that confirms it, read from the log once the host let go of the place (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`, `flumes-store-keeps-each-place-after-its-document-goes`).

#### Scenario: A fix that landed unread

- **WHEN** the engine scenario `place status: status gives a message left at a place that ended` lands a fix with `ops`'s message unconfirmed, its other ends confirmed, and asks status of the host
- **THEN** the fix is gone from the host, `undelivered` gives the message at the fix's address, `ops` told, and once the command it gives runs `undelivered` gives none

#### Scenario: An amendment's message left behind

- **WHEN** the engine scenario `amendments: a message of one left at a place that ended is no undelivered message` lands a place with an amendment's message unconfirmed
- **THEN** `undelivered` does not give it, no sender is told, and the store still gives the amendment with the agents that had it

### Requirement: Status gives what each stage that waits to start waits on

Status SHALL give each stage of a place that waits to start its `waits`, the one reason that holds it, with since when: on its caller, where its kind has it wait; on its place's readiness, with the step that failed; or on the host, with the want that its entry in the host's queue gives, the same as that entry. No other stage SHALL give one. The person's form SHALL give it under the stage as `waits:` and its reason (56, 70, 130).

#### Scenario: A stage that its kind has wait

- **WHEN** the engine scenario `a_stage_its_kind_has_wait_waits_on_its_caller` reaches a code stage that its kind has wait for its caller
- **THEN** status gives code's `waits` on `caller`, with since when, and gives no other stage a `waits` (56, 130)

#### Scenario: A failed readiness

- **WHEN** the engine scenario `a_failed_readiness_waits_on_its_step` launches a change whose readiness step `toolchain` fails with the words `no devenv`
- **THEN** status gives its first stage's `waits` on `readiness`, with `toolchain: no devenv` and since when the stage waited (56, 130)

#### Scenario: A stage waiting for room

- **WHEN** the engine scenario `a_waiting_stage_gives_its_queues_want` has the host bounded at one with one agent running, and a second fix's code stage comes to wait
- **THEN** status gives that code stage's `waits` on `host`, its want the host's room at its bound of one, equal to the want of its entry in the host's queue, and since the time its entry gives (56, 70)

#### Scenario: A stage's reason in the person's form

- **WHEN** the unit test `a_stages_waits_in_the_persons_form` forms a place whose code stage its kind has wait for its caller, and another whose code stage waits its turn with two stages ahead of it
- **THEN** each stage's lines give `waits:` with its reason, `its caller's retry, as its kind says` and `its turn, 2 stages ahead of it can start` (56)

### Requirement: Status gives a place's stream and intent, and each agent's account and moves

Status SHALL give a place's stream and intent, each with where it came from, its current agent's account with whether its conversation or the strategy chose it, each stage's move between accounts with from, to, why, when and that the cache was lost, and each start that began without its settings, naming its variables alone (56, 143, 145 to 147, 161).

#### Scenario: A stage that moved

- **WHEN** status is asked of a place whose code stage moved from work-1 to work-2 when work-1 was spent
- **THEN** the agent's account reads work-2 from the strategy, and the place's moves give code, work-1, work-2, spent, when, and the cache lost, in the JSON and the person's form (56, 146)

#### Scenario: Two programs of one place

- **WHEN** status is asked of a place whose code started on agent-2 from the strategy while agent-1 was spent, and whose review started on other-1 from the strategy
- **THEN** the place's moves are empty, the review's agent reads other-1 from the strategy, and its line says from the strategy (56, 147, S80)

#### Scenario: A start without its settings

- **WHEN** status is asked of a place whose code start began without `CLAUDE_CONFIG_DIR`
- **THEN** it names the start and `CLAUDE_CONFIG_DIR` as missing, and no value (56, 161)

### Requirement: Status says that a stage moved off an account past its threshold

A move of a stage off an account past its threshold SHALL give `why` `threshold`, with the window that held the account and when that window resets; a move of another `why` SHALL give neither (56, 147, 185; core.14).

#### Scenario: A stage's move past a threshold

- **WHEN** a place's code ran on work-1, work-1 is then past its threshold in `5-hour` until 17:00, and code starts again on work-2
- **THEN** the place's moves give code's move from work-1 to work-2 with `why` `threshold`, `window` `5-hour` and `until` 17:00, and the person's form says work-1 was past its threshold in `5-hour` until 17:00 (56, 147, 185)

### Requirement: Status gives a place's priority and where it came from

Status SHALL give a place's priority with where it came from: `launch` for its launch's, zero where it gave none; `offer` for an offer's; `origin` for a fix's base place's or the earlier place's of a place for notes; `role` for a role's entry's; `caller` for a caller's change; or `control`, with the live control's id. The person's form SHALL give the source beside a priority it names (56, 70).

#### Scenario: Each source of a priority

- **WHEN** the engine scenario `a_priority_from_each_source` launches a fix at priority 5, changes a second fix's priority to 7 by a caller, reprioritises a third to 9 by a live control, and has a base place at priority 3 launch its fix
- **THEN** status gives the first 5 from `launch`, the second 7 from `caller`, the third 9 from `control` with the control's id, and the base place's fix 3 from `origin` (56, 70, 180)

#### Scenario: An offer's priority and a role's

- **WHEN** the engine scenarios `an_offers_priority_from_the_offer` and `a_roles_run_priority_from_its_entry` take an offer at priority 4, and wake a role whose entry gives priority 6
- **THEN** status gives the offer's place 4 from `offer`, and the role's run 6 from `role` (56, 70)

#### Scenario: A priority's source in the person's form

- **WHEN** the unit test `a_priority_with_its_source` forms a place at priority 7 from `caller`, one at 9 from `control` with the id `c-1`, and one at zero from `launch`
- **THEN** the first's facts give `priority 7 (from a caller's change)`, the second's `priority 9 (from the live control c-1)`, and the third's no priority (56)

### Requirement: Status gives a place's kind with its source

Status SHALL give a place's kind's `identity` and `kind_from`: its source, and for a host's source the source's file and the kind's directory, for the repository's the declaration's file and the base's revision, for a launch's the declaration's file, and for a package its hash and the lock that recorded it; `declared` SHALL take `host` for a host's source, each as the launch read it (19, 21, 56).

#### Scenario: A kind of a host's source

- **WHEN** status is asked of a place of acme/review@1, locked in the host's lock
- **THEN** it gives the identity `acme/review@1`, `declared` `host`, and `kind_from` with the source `acme`, the source's file, the kind's directory, its hash and the host's lock's file, and the person's form gives them on the kind's line (19, 56)

#### Scenario: The repository's, a launch's and flume's own

- **WHEN** status is asked of places of the repository's bump@2, a launch's `--kinds` kind and flume's own change@2
- **THEN** the first gives `repo/bump@2` with `.config/flume.toml` and the base's revision, the second `launch/<name>@<version>` with the file's path, and the third `flume/change@2` with its hash and no lock (19, 56)

### Requirement: Status gives each pool and where it came from

Status SHALL give the pool of a place's current agent, and of each stream of the host, with where it came from: `stream` for the stream's own `pool`, or `host` for the host's. A start whose pool has no source SHALL give none. The person's form SHALL name the agent's pool as the stream's or the host's (56, 144).

#### Scenario: The stream's pool and the host's

- **WHEN** the engine scenario `each_pool_with_its_source` has `[streams.work] pool = "work"` and `[host] pool = "personal"`, and fixes start in `work` and in `default`
- **THEN** the agent in `work` gives its account's pool `work` from `stream`, the agent in `default` gives `personal` from `host`, and the host's `streams` give `work` its pool from `stream` and `default` its pool from `host` (56, 144)

#### Scenario: A pool with no source

- **WHEN** the round trip `a_start_whose_pool_has_no_source` reads a held state whose start's account names its pool with no source
- **THEN** it reads the pool with no source, and writes it again leaving the source out (56)

#### Scenario: The pool's source in the person's form

- **WHEN** the unit test `an_agents_pool_with_its_source` forms an agent on work-2 of `work` from `stream` by the strategy, one on personal-1 of `personal` from `host`, and one on work-3 of `work` with no source
- **THEN** their lines give `on the account work-2 of the stream's pool work (from the strategy)`, `on the account personal-1 of the host's pool personal (from the strategy)` and `on the account work-3 of work (from the strategy)` (56, 144)

### Requirement: Status gives each place's id and drive in flume's store

Status SHALL give each place's id in flume's store as `store_id`: its trace's id, so a reader joins a place of status to the same place of the store. Status SHALL give each place's `drive`, the drive whose store holds it, `local` for a place whose launch named no attached drive (`a-place-is-named-in-flumes-store-by-its-trace`, `a-places-drive-is-the-one-its-launch-names`).

#### Scenario: A launched place's id

- **WHEN** status is asked of a place launched over the fakes
- **THEN** its `store_id` is its trace's id, its `drive` is `local`, and the fake drive store of `local` holds the place under the same id

#### Scenario: A place of an attached drive

- **WHEN** status is asked of a place launched over the fakes naming a drive that the fake host's attachments name
- **THEN** its `drive` is that drive, and the fake store of that drive holds the place under its `store_id`

### Requirement: Status gives the size of each text that a start was given

For each entry of its stage's context, status SHALL give among a start's settings `context.<n>`, by its place in the list and from the layer that gives it: the entry, the command where one gave it, the number of characters of the text and its SHA-256. For an entry that was left out it SHALL say so and why. Status SHALL run no command, and SHALL give nothing of a text.

#### Scenario: What arrived

- **WHEN** the engine scenario "stage context: status gives each entry's size" starts a stage that lists the launch's goals and a source whose command prints a known text
- **THEN** the first gives `goals, <n> characters, sha256:<digest>` from the launch, the second `boom: rules print, <n> characters, sha256:<digest>` from the repository, and no command is run for status

#### Scenario: The person's form

- **WHEN** the unit test `a_starts_context_line` forms an agent's settings with such an entry
- **THEN** a line gives `context.2 = ` with those words and `(from repository)`

### Requirement: Status gives where each source of context comes from

For each source that a place's stages ask, status SHALL give its name, the file that sets it, the layer that does, and the command with the file that its program's name finds in the login environment, or that it finds none, or the text file it reads. For a repository that its ask names it SHALL give the same for every source of the repository and its host, and the host's file that a source stands over, or why they could not be read. It SHALL run no source's command.

#### Scenario: Where each source comes from

- **WHEN** the engine scenario "stage context: status gives each source's file and program" gives a source of the repository's over the host's of its name, and another of the host's whose program no name finds
- **THEN** the place gives the one that its stage asks, with both files and the program's full path, the repository gives both, the second with no program, and once the repository's sources cannot be read it says why

#### Scenario: The person's form of the sources

- **WHEN** the unit test `a_repositorys_binding_its_merge_queue_and_its_kinds` forms a repository with three sources
- **THEN** a line for each gives what runs or which file it reads, that a program was not found, and the file that sets it

#### Scenario: The host's two files

- **WHEN** the unit test `a_hosts_source_names_the_file_that_sets_it` reads a managed file, and then a local file over it that sets one source again and adds another
- **THEN** each source names the file that sets it

### Requirement: Status names each entry of a context that nobody gives

Status and a launch's answer SHALL name, for each stage of a place, each entry of its context that nobody gives, with why. The person's form SHALL give each on a line `starts without <stage>: <entry>, since <why>`.

#### Scenario: An entry nobody gives

- **WHEN** the engine scenario "stage context: an entry that nobody gives" launches a kind that lists goals and a source, where nobody gives either
- **THEN** the launch's answer and status name both

#### Scenario: Three places of one repository

- **WHEN** the engine scenario "stage context: a status reads a repository's sources once" asks for the status of a place whose stage lists nothing, and then of three more whose stage lists a source
- **THEN** the first ask reads no sources, and the second reads them once

### Requirement: Status gives a place's title and what it lands under

Status SHALL give the title that a place's launch gave as `title`, and the subject that its submission gives as `subject`. A place with no title SHALL have no `title`. A place whose kind lands nothing, and a base place with no title, SHALL have no `subject`. One status SHALL read each repository's default branch once at most, and only where a subject turns on it (`flume-lands-a-place-under-its-title-and-its-kinds-type`).

#### Scenario: What each place lands under

- **WHEN** the scenario "titles: status gives each place's title and the subject it lands under, and the list its title" asks for the status of a fix onto the default branch, a fix onto `bolt/spring` and a base place, each titled, of a fix and a base place with no title, and of a titled place of a kind that lands nothing
- **THEN** the subjects are the title after `fix: `, `chore: ` and `chore(bolt): `, `fix: a word kept`, none and none, each title is given as the launch gave it, and the default branch is read once

### Requirement: Status prints a place's title near its top

The person's form of status SHALL give one line under the place's own: `Title: ` with its subject, or with its title alone where it lands nothing; and with no title, what it lands under instead, its name or the merge queue's own words. A place that lands nothing and has no title SHALL have no such line (`flume-lands-a-place-under-its-title-and-its-kinds-type`).

#### Scenario: The title in the person's form

- **WHEN** the unit test `a_places_title_line` forms a titled place, a place that lands under its name, a base place with no title, and a titled place that lands nothing
- **THEN** the line under each one's own is `Title: feat: Release notes name each piece`, `No title: lands under its name, as fix: one`, `No title: lands under the merge queue's own words` and `Title: Release notes name each piece`

### Requirement: Status gives the rules of a place

Status SHALL give the rules that a place's launch named, each as `<name>@<version>` in the launch's order, and none where it named none. The person's form SHALL give them on one line, `rules:`. Status SHALL run no command of the repository's.

#### Scenario: Rules in status

- **WHEN** the engine scenario "piece rules: status names them" launches a place with two rules and one with none, of a kind whose stage asks a command, and asks status
- **THEN** status gives the first place's two rules in order and the second none, and status runs no command

#### Scenario: Rules in the person's form

- **WHEN** the unit test `a_places_rules_line` forms a place with the rules `b-rule@2` and `a-rule@1`, and one with none
- **THEN** the first's lines give `rules: b-rule@2, a-rule@1`, and the second's give no such line

### Requirement: Status says where a place's goals and its intent's words came from

Status SHALL give, for a place's goals and for its intent's words, where each came from, the launch, the repository or the claims store, and the SHA-256 of its text, and neither where the place has none. For words that the claims store gave it SHALL give the version of the intent that they are.

#### Scenario: The sources

- **WHEN** the engine scenario "standing prompt: status names each source" reads the status of a place with the repository's goals and the launch's words, and of one with neither whose launch named an intent
- **THEN** the first gives `repository` and `launch`, each with its text's digest, and the second gives neither

### Requirement: Status tells a person where the goals and the intent's words came from

The person's form of status SHALL name the sources of a place's goals and of its intent's words. It SHALL say of the store's words that they are without the intent's signals, which the store does not hold. It SHALL say so where a place serves a named intent and holds no words of it.

#### Scenario: The person's form

- **WHEN** the unit test `a_places_goals_and_intent_lines` forms the lines of both places
- **THEN** the first's name both sources, and the second's say that there are no words of its intent

#### Scenario: Words from the claims store

- **WHEN** the same test forms the lines of a place whose intent's words the claims store gave
- **THEN** they name the store and the words' version, and say that the words are without the intent's signals

### Requirement: Status gives what a session was started with

Status SHALL give with an agent what its session was started with, as its start recorded it: the skills, tools, sub-agents, plugins and servers, each with the layer that named it, each name that was not found, and each server dropped for another of its name; or `account` where it holds its person's setup. The JSON form SHALL hold it as `session_contents`, and the person's form SHALL say it in a few lines.

#### Scenario: A name not found

- **WHEN** status is asked of a place whose code agent was started with the skill `one`, while the skill `two` was named by the repository and not found
- **THEN** `session_contents` gives `one` from `kind` and `two` as not found, and the person's form names both

#### Scenario: A server dropped

- **WHEN** the repository gives a server of the name of flume's own
- **THEN** `session_contents` gives flume's server and names the repository's as dropped

#### Scenario: A start of an older flume

- **WHEN** status is asked of an agent whose start recorded nothing of this
- **THEN** its JSON holds no `session_contents`

### Requirement: Status gives an agent's memories

Status SHALL give with an agent its `memories` and the layer that gave it, in both forms. Where its program saves no such notes, or flume knows no way to turn them on and off for it, status SHALL say which.

#### Scenario: Off by default

- **WHEN** status is asked of a place whose code agent was started where no layer gives `memories`
- **THEN** it gives `memories` `"off"` from `default`

#### Scenario: A program that flume knows no way for

- **WHEN** `memories` is `"off"`, and the agent's profile knows no way to turn its program's notes off
- **THEN** status says that the session may use its program's notes, since flume cannot turn them off
