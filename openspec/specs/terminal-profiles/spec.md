# terminal-profiles Specification

## Purpose
The terminal seam, Part B.5, through herdr and the printed command: an
agent opened in a pane of a workspace per repository and base and a tab
per place, or printed for its caller to run; its state, its screen and
its question read; what it made tidied; and a place's clues shown.

## Requirements

### Requirement: The terminal through herdr

The herdr profile SHALL open, send to, read and close agents through
herdr, and arm a watch on each one's exit (94 to 98, 122, C.5). Every
herdr command, state name, error code and field it reads SHALL be checked against the pinned herdr, and
every herdr call SHALL run under a bound, ten seconds where the call
states none, with the caller's `HERDR_*` stripped and the recorded
server's socket passed; a call past its bound SHALL read unknown or
refused in herdr's words (98, core.29; record 0016).

#### Scenario: Seam scenarios against herdr

- **WHEN** the terminal seam's scenarios run against the profile on a herdr server the test starts
- **THEN** each passes: no second agent under a live identity, no close reported that did not happen, and each watch hears its agent's exit (98)

#### Scenario: A herdr call that never answers

- **WHEN** herdr's server answers no call of a send within its bound
- **THEN** the send is refused in words naming the bound, and nothing waits on herdr (98, core.29)

#### Scenario: A quiet pane with nothing delivered

- **WHEN** a stage's agent under herdr goes idle with no deliverable and no stop-short
- **THEN** no settle ends the stage or its agent (39, I1)

### Requirement: Where herdr opens an agent

The herdr profile SHALL open an agent in herdr's session the core
names, its server started headless where none runs, or in flume's own,
`flume`, where the core names the terminal's own: in that session's
workspace of the place's repository and base, labelled `<repository>
<base>`, made when first needed, one tab per place named
`<kind>--<name>`, each recorded with its server; or in a split beside
the pane the settings name (94, 107, C.5; records 0018, 0031).

#### Scenario: A conversation beside the operator's pane

- **WHEN** a stage's settings name the pane `operator`
- **THEN** the agent opens in a split beside that pane, held by its pane and socket, under a herdr name made from its identity

#### Scenario: Places on two bases

- **WHEN** places on `main` and on `bolt/the-surfaces` of one repository open under herdr in flume's own session
- **THEN** each base's places are tabs of a workspace of its own, labelled `<repository> main` and `<repository> bolt/the-surfaces`

#### Scenario: Two streams' sessions under herdr

- **WHEN** under the pinned herdr, with herdr's sessions under a scratch home, a fix's agent opens in the session `work` and another's in `personal`
- **THEN** herdr lists `work` and `personal` running, `work`'s server holds the workspace `<repository> main` with the first fix's tab `fix--<name>` and its agent's pane, and `personal`'s the other's (107, S82)

#### Scenario: A session herdr refuses

- **WHEN** the core names a session the pinned herdr refuses to start, as under a home whose path leaves no session's sockets room
- **THEN** the open is refused in herdr's words, and nothing of flume's is left open (98; core.29)

### Requirement: Any session's name gives one that herdr takes

The herdr profile SHALL give herdr a session's name as it is where herdr takes it. For any other, and for a longer one whose sockets have no room under herdr's home, it SHALL make one: as many as fit, to 16, of its letters that herdr takes, and 12 hex digits of the SHA-256 of the whole. Open, attach, runs and agents_in SHALL each use it, and the profile's `session_name` SHALL give it (`an-agent-runs-in-its-streams-session-unless-its-settings-name-another-place`).

#### Scenario: Each kind of name

- **WHEN** the unit test `a_name_that_herdr_takes_stays_and_every_other_gives_one_of_its_own` gives names that herdr takes, and names with a space, signs alone, an emoji, no letter and 300 letters
- **THEN** each of the first stays, and each other gives a name that herdr takes, the same each time and no other's

#### Scenario: A long name under a long home

- **WHEN** a session's name has 60 letters, and herdr's home leaves its client's socket no room
- **THEN** the name given is shorter, and that of the session `work` under the same home stays

#### Scenario: Drives beside each other under herdr

- **WHEN** under the pinned herdr agents open in the sessions `Test bakery`, `Test-bakery`, an emoji, `!?` and 300 letters
- **THEN** herdr lists five sessions running, `Test-bakery` by its own name, and attach, runs and agents_in each find an agent's session by the name that the core gives

### Requirement: herdr starts the agent by agent start

The herdr profile SHALL make the pane with `--cwd <place>` and an
`--env` for each variable of the agent's environment and flume's own,
and start the agent by `herdr agent start <name> --kind <kind> --pane
<id> --timeout <ms> -- <arguments>`, the timeout what is left of the
start's 120 seconds, bounded ten seconds past it, typing nothing into
the pane's shell; herdr's ready SHALL never count as the start (35, 94,
C.5; record 0018; core.29).

#### Scenario: The environment from the pane

- **WHEN** the host's configuration gives the agent a variable
- **THEN** the started program sees it, set on the pane by `--env`, and nothing of it is typed

### Requirement: herdr starts the agent once the pane's shell is at its prompt

Before agent start, the herdr profile SHALL wait within the start's 120
seconds for the pane's shell's first output, `pane wait-output <id>
--source visible --regex '\S'`; SHALL read `agent_start_input_failed`
as the shell not yet taking the line and ask agent start again within
those seconds; and SHALL read a shell that shows nothing within them,
or a start still so answered at their end, as not come up with the
screen and herdr's words, never refused (35, C.5; record 0018).

#### Scenario: Instructions of 20,000 characters

- **WHEN** a stage's instructions run to 20,000 characters with quotes, `$`, backticks and non-ASCII, and the pane's shell is slow to come to its prompt, its terminal taking no line past its canonical limit
- **THEN** the profile waits for the prompt, `agent start` hands them over whole, and nothing is typed into the shell

#### Scenario: A shell that speaks before it takes the line

- **WHEN** the pane's shell says something as it starts, and herdr answers `agent_start_input_failed` until its line editor takes the terminal
- **THEN** the profile asks agent start again, and the agent starts once the shell takes the line

#### Scenario: A shell never at its prompt

- **WHEN** the pane's shell does not take the line within the start's bound
- **THEN** the core reads the start never begun with the pane's visible lines and herdr's words, and the open is not refused

### Requirement: herdr reads a start held or never come up

The herdr profile SHALL read the folder-trust question off the pane's
screen whatever `agent start` answered, and SHALL read
`agent_name_not_found` from it as `timeout`. After `agent_not_ready` it
SHALL wait within its bound until herdr reads the agent idle, a screen
with no folder-trust question by ten seconds held with the screen; a
`timeout` with no question SHALL be not come up with the screen (34, 35,
94, C.5; record 0018).

#### Scenario: The folder-trust question at the start

- **WHEN** `agent start` answers `agent_not_ready` and the pane shows the folder-trust question
- **THEN** the profile moves the focus to the yes choice, confirms it, waits within its bound until herdr reads the agent idle, and the prompt is sent only after the started ack (S39)

#### Scenario: The folder-trust question drawn late

- **WHEN** `agent start` answers `agent_not_ready` while the pane shows only the dialog's first line, and the choices are drawn a second later
- **THEN** the profile waits for the choices, answers yes from the screen, and the agent comes up (S39)

#### Scenario: herdr reads the dialog ready

- **WHEN** `agent start` answers `agent_started` while the pane still shows the shell's line, and the folder-trust question is drawn after it
- **THEN** the profile waits for the program's screen, answers yes from it, and the start is opened, its started ack deciding it (S39)

#### Scenario: The dialog drawn after the open returned

- **WHEN** the folder-trust question is drawn only after open has returned, and a settle reads the start, whose agent has not said it started
- **THEN** the settle answers it yes from the screen through the terminal's `answer_trust`, as open would have (S39)

#### Scenario: A folder-trust dialog herdr does not see

- **WHEN** the program shows the folder-trust question and herdr reads it neither ready nor held, so `agent start` answers `timeout`, or `agent_name_not_found` where its server dropped the pending name first
- **THEN** the profile answers yes from the screen and the start is opened, its started ack deciding it (S39)

#### Scenario: The bypass warning at the start

- **WHEN** `agent start` answers `agent_not_ready` and the pane shows the warning about bypassing permissions
- **THEN** nothing is answered, and the core reads the start never begun with the warning's lines (S40)

#### Scenario: A program that never comes up

- **WHEN** the program the stage names is not on the pane's `PATH` and `agent start` answers `timeout`
- **THEN** the core reads the start never begun with the pane's visible lines, and sends no prompt (S45)

### Requirement: herdr answers the folder-trust question from the screen

Where the screen shows the folder-trust question, the herdr profile
SHALL send the next key by `pane send-keys` while another choice holds
the focus and the confirming key only while the yes choice holds it,
each once the screen shows the last, until the question is gone, within
30 seconds, and the same at a settle of a start not yet said started. After `agent_started` it SHALL read the screen until
it shows the question or holds still a second, up to ten seconds (34,
35, C.5; record 0018).

#### Scenario: The question answered key by key

- **WHEN** the pane shows the folder-trust question with "No, exit" holding the focus
- **THEN** the profile sends the next key, reads the screen until the yes choice holds the focus, and only then sends the confirming key (S39)

### Requirement: A question flume does not answer is a person's

A terminal profile SHALL answer the folder-trust question only where a
form's title and yes choice each stand as a whole line, less the focus mark
and the spaces around it, and each path named is, links resolved, one the
command names. At any other list of choices with the focus mark on one it
SHALL send no key, and SHALL hold the start with why and the screen, at the
open or by `answer_trust` at a settle
(`flume-answers-for-an-agent-only-whether-it-may-work-in-the-place`).

#### Scenario: A form that asks for more, or another path

- **WHEN** the program asks to trust the home folder or every worktree too, or names a repository that is not the place's
- **THEN** no key is sent, and the start is held with why and the question's words

#### Scenario: A first question flume does not know

- **WHEN** the program's first screen is a question flume does not know, and herdr reads the program ready, or neither ready nor held
- **THEN** within a minute the profile answers the question's words, and no key is sent

### Requirement: herdr's start is read at a question it does not see

Where herdr has not answered `agent start` within 15 seconds and a question
holds still on the pane's screen, the herdr profile SHALL read the start as
one herdr answered `timeout`, and wait no longer (34, 35).

#### Scenario: A question before herdr's own bound

- **WHEN** the program stands at a question herdr reads neither ready nor held, in a start bound at two minutes
- **THEN** the start is held with the question's words within a minute

### Requirement: herdr runs the program the settings name

The herdr profile SHALL lead the pane's `PATH` with a folder of the start's own linking the kind's name to the program the settings name, or to flume's launcher where the command carries its words. It SHALL give the pane the host user's login environment under the agent's and a shell of the start's own that reads no startup file, and SHALL close and refuse, naming what ran, a start whose pane runs any other program (`a-start-opens-only-where-the-terminal-runs-the-program-the-settings-name`).

#### Scenario: Startup files that put another program first

- **WHEN** the host user's login shell is zsh, bash or sh, and its every startup file puts another `claude` ahead of the start's own folder on `PATH`
- **THEN** the pane's shell reads none of them, and the program the settings name starts

#### Scenario: A program that runs another in its place

- **WHEN** the program the settings name execs another `claude`
- **THEN** the start is closed and refused, naming the program that ran

### Requirement: herdr's panes by id and socket, found again by name

The herdr profile SHALL hold each pane by its id and its server's
socket, give its agent a herdr name of at most 32 of herdr's legal
characters made from the identity and ending in its digest, and, where
the pane's id no longer answers, find the pane again by `agent get
<name>`, taking it only once herdr lists it under that name and
recording its new id before anything is sent to it (30, 95, 96, 98;
record 0018).

#### Scenario: A pane moved to another workspace

- **WHEN** the operator moves a working agent's pane into another workspace, and its id no longer answers
- **THEN** the profile finds it by the agent's name, records its new id, and reads and sends there (S46)

#### Scenario: A name already taken

- **WHEN** `agent start` answers `agent_name_taken`
- **THEN** open is refused, an agent being live under the identity (98)

### Requirement: herdr tidies what it made

The herdr profile SHALL close a place's recorded tab when the place
goes, and its base's recorded workspace once it holds no tab of a live
place and no pane flume did not open, keeping and naming either
where a pane flume did not open stands, and never closing what flume did
not make (137, 138, C.5; record 0018).

#### Scenario: The last place on a base

- **WHEN** the last place on a repository's base lands and is tidied
- **THEN** its tab and the base's workspace are closed (S47)

#### Scenario: A person's pane in flume's workspace

- **WHEN** a person has opened a pane in a base's workspace and the last place on that base is dropped
- **THEN** the place's tab is closed, the workspace left open, and status names it with the person's pane (S48)

### Requirement: herdr shows clues

The herdr profile SHALL show, by `pane report-metadata` and `workspace
report-metadata` with `--source flume`, the pane's stage and state as
its title and the short form of its place's line as its `flume` token,
the row herdr's sidebar shows, and the count of the places on its base
as the workspace's `flume` token, a failure logged and failing nothing
(139, C.5; record 0018). A recorded workspace that herdr answers
`workspace_not_found` SHALL have its record dropped, failing nothing.

#### Scenario: Titles follow a stage

- **WHEN** a stage's agent goes from starting to waiting to working to asking
- **THEN** its pane's title follows each settle that changes it, and a report that fails is logged while the settle goes on (S49)

#### Scenario: The row follows the line

- **WHEN** a change place's code stage keeps working while the change at its head goes from 2 tasks ticked of 5 to 3, and a settle runs against the pinned herdr's server
- **THEN** that settle reports the pane's title and its token `flume=code 1/2 · run 1 · tasks 3/5 · working`, and the next settle, with nothing changed, reports nothing (139)

#### Scenario: A workspace herdr no longer has

- **WHEN** the unit test `a_show_that_herdr_answers_a_workspace_gone_drops_its_record` shows a place's clues over a stand-in herdr that logs each call and answers `workspace_not_found` for one of the base's two recorded workspaces, and then shows new clues and asks `kept` and a tidy of another place on that base
- **THEN** the first show answers shown with nothing failed and drops that workspace's record, and the stand-in logs no later call that names that workspace (139)

### Requirement: What herdr reads of an agent

The herdr profile SHALL read herdr's working as working, idle and done
as waiting, blocked as asking, which the core SHALL take as asking only
where the agent seam's asking reads yes and as unknown otherwise, and
herdr's unknown as unknown; it SHALL read an agent stopped only when its
pane is gone, herdr lists no agent in it with the shell in its
foreground, or herdr lists it with a `restore_error`, and report a
close only once the pane is gone (90, 96, 97; record 0016).

#### Scenario: Blocked with no mark

- **WHEN** herdr reads a pane blocked and the agent profile holds no asking mark
- **THEN** the core reads the agent's state unknown, neither asking nor waiting, and types nothing into the pane (90, core.2)

#### Scenario: A finished turn nobody looked at

- **WHEN** a code stage's agent commits, ends its turn, and herdr reads it done
- **THEN** the profile reads it waiting, and the stage delivers and the next starts (S42, 96)

#### Scenario: A pane herdr could not bring back

- **WHEN** after herdr's server restarts it lists a place's pane with a `restore_error`
- **THEN** the profile reads the agent stopped, its watch answers the process it watched gone, and the core reads the stage lost (45, 77)

### Requirement: herdr's send leaves nothing typed, and its screen

The herdr profile SHALL clear the pane's held input before each send and
after a send the core reads not received, so no text is left typed, and
SHALL give `screen` from the pane's visible lines (38, 95, 136; record
0016).

#### Scenario: A prompt left typed

- **WHEN** herdr's prompt leaves the text typed and unsubmitted, and no received word comes within 60 seconds
- **THEN** the input is cleared before the second sending, and nothing is left typed whatever the second comes to (S43, 38, 95)

#### Scenario: The screen of a start held at a dialog

- **WHEN** a start's agent shows the warning about bypassing permissions
- **THEN** `screen` gives the warning's visible lines (136, S40)

### Requirement: The caller's session as the terminal names it

Each terminal profile SHALL name the session a command of flume's runs
in, for a launch's default recipient: under herdr the pane it runs in,
under Rex the block it runs in, from the command's `REX_BLOCK` and
`REX_SERVER`, both set, with no call made, and under the printed command
none (7).

#### Scenario: A launch from a herdr pane

- **WHEN** a launch names no recipient and `FLUME_RECIPIENT` is unset, run from a herdr pane
- **THEN** the place's recipient is `herdr:<pane>@<8 hex>`, that pane on its server

#### Scenario: A launch from a Rex block

- **WHEN** a launch names no recipient and `FLUME_RECIPIENT` is unset, run with `REX_BLOCK` and `REX_SERVER` set on a host that declares a stream under Rex, no Rex server running
- **THEN** the place's recipient is `rex:<block>@<8 hex>`, and no Rex server is started

### Requirement: A session's address holds no path

A session's address SHALL be `<terminal>:<id>@<8 hex>`, the first eight hex digits of the SHA-256 of its server's socket's path, and hold no path. Flume SHALL keep the socket that an address stands for on the computer before it first uses the address, and take an address with no such record as a session that is gone. A recipient, or a pane to open beside, given as `<terminal>:<id>@<socket>` SHALL be made into that address where it enters.

#### Scenario: An address and its socket

- **WHEN** the test `an_address_holds_no_path_and_its_socket_is_kept_under_it` gives a session by its id and its server's socket
- **THEN** its address holds eight hex digits and no path, and the computer's record under that address gives the socket

### Requirement: The printed command

The printed-command profile SHALL answer open with the command, its prompt carried in it, for a person to run in the place, flume's lease leading the launcher's words, the program and its arguments; refuse send and close; tidy nothing and show nothing; read every agent's state unknown, its exit heard from its lease alone; give no screen (136); and settle nothing (32, 38, 122, C.5).

#### Scenario: A tell under the printed command

- **WHEN** a caller tells a place's agent under the printed command
- **THEN** the tell is refused with nothing typed (53)

#### Scenario: Seam scenarios over the printed command

- **WHEN** the terminal seam's scenarios run against the profile
- **THEN** each passes, its refusals among them

#### Scenario: The launcher's line

- **WHEN** the profile test `the_printed_command_prints_the_launchers_line` opens a command of `amp` naming the launcher `/opt/flume/bin/flume` with `ack launched --`, the profile built with flume at `/opt/flume/bin/flume`
- **THEN** its line runs `/opt/flume/bin/flume ack leased -- /opt/flume/bin/flume ack launched -- amp` in the place under the command's environment file

### Requirement: The printed command's environment

The printed-command profile SHALL keep the command's environment in a
file beside its mark in the place's folder that the host's user alone
may read and that the command names, so the command holds no value of
it (32, C.5; record 0017).

#### Scenario: The environment beside the command

- **WHEN** the host's configuration gives the agent a variable and the command is printed
- **THEN** the command names its environment file and not the variable, and the file, readable by the host's user alone, holds the variable read

### Requirement: herdr reaches a recipient by pane and socket

The herdr terminal profile SHALL name a session `herdr:<pane>@<8 hex>`
and send to, and read the state of, a recipient by that pane on that
server; a role run's session SHALL be the pane its live start holds,
found again by that start's herdr name where the id no longer answers
and taken only once herdr lists it under that name; and each call SHALL
run under the profile's bound with the caller's `HERDR_*` stripped and
the socket passed (43, 95, 96, 98, 132, C.5; records 0016, 0018;
core.29).

#### Scenario: A recipient whose agent herdr renamed

- **WHEN** a recipient's session `/clear`s, so herdr drops its agent's name, and an end is delivered to it
- **THEN** the notice reaches the pane by its id on its server

#### Scenario: A recipient on another server

- **WHEN** a settle runs from a pane of one herdr server and the recipient's pane is on another
- **THEN** the notice is sent through the recipient's own socket, none of the settle's `HERDR_*` reaching herdr

#### Scenario: A role run's pane moved to another workspace

- **WHEN** a role run's pane is moved into another workspace, so its id no longer answers, and an end is delivered to the role
- **THEN** the profile finds the pane by the run's herdr name, records its new id, and the notice reaches it there

### Requirement: The base's count on each of its workspaces

Status's `bases` SHALL give a repository's base once for each workspace
the terminal holds for it, each with the base's count and where that
workspace is, so the herdr plugin refreshes the count on the workspace
on its own server (139, C.5).

#### Scenario: One base in two sessions

- **WHEN** a repository's base has places in `work` and in `personal`, each session holding a workspace for it
- **THEN** `bases` gives the base twice with one count, each with its own workspace's `herdr:<id>@<socket>` (139)

### Requirement: herdr's attach

The herdr profile's attach for a window SHALL answer `<herdr> session
attach <name>`, `<herdr>` the full path of the herdr its calls run,
`flume` for its own session; SHALL first find or start the session's
server as open does; SHALL give `XDG_CONFIG_HOME` where its calls run
under one and no `HERDR_*`; and SHALL refuse a session herdr refuses in
herdr's words. Its attach for its app SHALL refuse, herdr 0.9.5 having
no app of its own (107, 187, C.5; core.29).

#### Scenario: A stream's session not yet running

- **WHEN** the profile, under a scratch session home, is asked to attach the session `w` for a window, which `herdr session list --json` lists not running
- **THEN** herdr lists `w` running, and the command is the pinned herdr's full path with `session attach w` and `XDG_CONFIG_HOME` the scratch home (187, S90)

#### Scenario: A client the command runs

- **WHEN** the command attach gave for `w` is run under a pseudo-terminal for two seconds
- **THEN** it is still running at their end, and `herdr session list --json` lists `w` running at the socket attach started, no other server of `w` started (187)

#### Scenario: The own session

- **WHEN** a profile whose own server is the session `flume` is asked to attach its own for a window, and a profile whose own server is held by its socket alone is asked the same
- **THEN** the first answers `session attach flume`, and the second refuses, saying herdr attaches by a session's name (187)

#### Scenario: A session herdr refuses to attach

- **WHEN** the profile is asked to attach a session that the pinned herdr refuses to start
- **THEN** attach is refused with herdr's words, as open is for it (187; core.29)

#### Scenario: herdr's app

- **WHEN** the profile is asked to attach `w` for its app
- **THEN** it refuses, saying herdr 0.9.5 has no app of its own and the Herdr app runs on herdr-core, and starts no server (187, C.5, S90)

### Requirement: The printed command refuses attach

The printed command's attach SHALL refuse for either view, saying it
holds no session a person can be shown, since its agents run in the
commands it printed (187).

#### Scenario: Attach under the printed command

- **WHEN** the printed command is asked to attach `work` for a window and then for its app
- **THEN** it refuses each with those words, and runs nothing (187, S91)

### Requirement: herdr's runs reads one session listing

The herdr profile's runs SHALL read one `herdr session list --json` for
every part asked, with the caller's `HERDR_*` stripped, and find each
session by its `name`, its own being `flume`: listed running, it runs;
listed not running or not listed, it does not. It SHALL start no server
(201, C.5; core.13).

#### Scenario: A session not listed stays so

- **WHEN** the profile, under a scratch session home, is asked runs of `w`, which `herdr session list --json` does not list
- **THEN** it answers `w` not running, and `herdr session list --json` still lists no `w` (201)

#### Scenario: A running session and the own session

- **WHEN** the profile has started its own session `flume` and the session `w` by opening an agent in each, and is asked runs of `w` and of its own
- **THEN** it answers `w` running and its own running as `flume` (107, 201)

#### Scenario: Several sessions in one listing

- **WHEN** the profile, its herdr a stand-in of the test's own that logs each call and runs the pinned herdr, has started its own session `flume` and the session `w`, and is asked runs of `w`, of `x`, which no listing names, and of its own in one call
- **THEN** it answers `w` running, `x` not running and its own running as `flume`, in that order, the stand-in logging the one `session list --json`, and `x` is still not listed (200, 201)

### Requirement: herdr's runs is bounded at one second

The herdr profile's runs SHALL bound its listing at one second, a
listing not read within it, refused or not parsed being unread in
herdr's words; and a profile whose own server is held by its socket
alone SHALL find its own part by `socket_path`, unread naming the
socket where none lists it (201, C.5; core.29).

#### Scenario: A herdr that does not answer

- **WHEN** the profile's herdr is a stand-in of the test's own that sleeps ten seconds before it answers, and the profile is asked runs of `w`
- **THEN** it answers unread within two seconds, saying herdr did not answer within its bound (201; core.29)

#### Scenario: An own server held by its socket

- **WHEN** a profile whose own server is held by the socket of the session `w` it started is asked runs of its own part, and then one held by a socket no session lists
- **THEN** the first answers running as `w`, and the second unread naming the socket (201)

### Requirement: The printed command's runs

The printed command's runs SHALL answer, for every part asked, that it
holds no part, saying it holds no session a person can be shown, since
its agents run in the commands it printed, and run nothing (187, 201).

#### Scenario: Runs under the printed command

- **WHEN** the printed command is asked runs of `work` and of its own part
- **THEN** it answers each that it holds no part, with those words, and runs nothing (201)

#### Scenario: Several parts under the printed command

- **WHEN** the printed command is asked runs of `work`, `work-design` and its own part in one call
- **THEN** it answers each of the three that it holds no part, with those words, in that order (201)

### Requirement: herdr gives a session's agents by name

The herdr profile SHALL find the session's socket by one bounded
`session list --json`, starting none, a session not running holding no
agent; then read `agent list` there, each agent with a string `name` by
its `pane_id` and `agent_status`, the status read as state reads it, at
`herdr:<pane_id>@<8 hex>`; and answer a call refused or unanswered as
not read, in herdr's words (132, C.5; core.29).

#### Scenario: A standing agent found and reached

- **WHEN** under the pinned herdr on a scratch server, a stand-in is started in the session `w` by `herdr agent start w-planner`, and the profile is asked for `w`'s agents
- **THEN** it lists `w-planner` waiting at `herdr:<pane>@<8 hex>`, and `send_to` that name delivers a notice the stand-in receives (95, 132, C.5)

#### Scenario: A session that does not run

- **WHEN** the profile is asked for the agents of `x`, which `herdr session list --json` does not list running
- **THEN** it lists none, and `x` is still not listed running (132; core.13)

#### Scenario: An agent with no name

- **WHEN** a session holds an agent herdr lists with no name beside `w-planner`
- **THEN** only `w-planner` is listed (C.5)

#### Scenario: The agent gone

- **WHEN** the stand-in under `w-planner` is closed and the profile is asked again
- **THEN** it lists no `w-planner` (132)

### Requirement: The printed command finds no named agent

The printed command SHALL answer a part's agents as not read, saying it
holds no agent a name finds, and run nothing (132, C.5).

#### Scenario: Agents under the printed command

- **WHEN** the printed command is asked for the agents of `madswan` and of its own part
- **THEN** it answers each not read, with those words, and runs nothing (132)

### Requirement: herdr's setup read for each running server

The herdr profile SHALL give as the terminal's setup the words in the
plugin's `setup.json` of each herdr server whose socket the file names
is still present, in order and once each, and nothing for a server
gone, calling no herdr command and reading no lease (122, C.5;
core.29).

#### Scenario: A running server and a gone one

- **WHEN** one server's state directory holds a `setup.json` naming its present socket and the popup's missing key, and another's names a socket now gone and the missing `$flume` rows
- **THEN** the profile's setup is the first server's words alone, and no herdr command was run

### Requirement: herdr settles nothing

The herdr profile SHALL start no settle, keep no watch over the host
and say nothing of whether flume runs attended, and nothing its plugin
runs SHALL either: flume reads attended from the host's watch alone,
running no herdr command for it (119, 122, 208, C.5).

#### Scenario: Unattended by the host's watch alone

- **WHEN** the herdr profile is bound against the pinned herdr's server, whatever the plugin's state there, and a caller settles every place with a bound of a minute, then three minutes pass with no such settle
- **THEN** flume runs unattended after the first, and attended after the three minutes, and no herdr command was run to decide either (119, 122, 208)

### Requirement: The terminal through Rex

The Rex profile SHALL open, send to, read and close agents through Rex,
keep no watch over the host, arm one watch on each agent's exit, and
settle nothing; every command, field, event and refusal it reads SHALL
be checked against the pinned Rex, 1.0.1 or later at API revision 12
(94 to 98, 119, 122, C.5; core.22).

#### Scenario: Seam scenarios against Rex

- **WHEN** the terminal seam's scenarios run against the profile, its servers under a state folder the test makes
- **THEN** each passes: no second agent under a live identity, no close reported that did not happen, and each watch hears its agent's exit (98)

#### Scenario: A quiet block with nothing delivered

- **WHEN** a stage's agent under Rex reports `done` with no deliverable and no stop-short
- **THEN** its state reads waiting, and no settle ends the stage or its agent (39, I1; core.9)

### Requirement: Every Rex call is bounded and names its server

Every Rex call SHALL be `rex --autostart=false -S unix://<socket>
<words>`, with the calling process's `REX_*` stripped, under a bound,
ten seconds where the call states none; a call past its bound SHALL
read unknown or refused in words naming the bound, and a nonzero exit
SHALL be a refusal in Rex's words (98, C.5; core.29).

#### Scenario: A Rex call that never answers

- **WHEN** an agent's server is stopped so that it answers nothing, and the agent is sent a prompt and read
- **THEN** the send is refused in words naming the bound and the state reads unknown, each within its bound, and nothing waits on Rex (98; core.29)

#### Scenario: A call from inside a Rex block

- **WHEN** the profile reads an agent on one server from a process whose `REX_SERVER`, `REX_SESSION` and `REX_BLOCK` name a block of another
- **THEN** the call reaches the agent's server alone, and nothing of the other server is read or changed

### Requirement: Rex's servers are flume's own

Each of the host's terminal sessions under Rex SHALL be a Rex server at
`<state>/terminal/rex/<session>.sock`, its state folder beside it,
flume's own session named `flume`, started by `server start --state-dir
<folder> --restore=false --json` where `server.status` finds none at its
socket; a server whose `api_revision` is below 12 SHALL be refused in
Rex's words, and the profile SHALL never stop a server or name the one
the Rex app runs for its user (107, 143, C.5; core.13).

#### Scenario: A session's server started where none answers

- **WHEN** an agent opens in the session `work`, no server running at its socket
- **THEN** a server runs at `<state>/terminal/rex/work.sock`, and the agent's block is in it

#### Scenario: A server stopped and started again

- **WHEN** a session's server holding an agent is stopped, and another agent then opens in that session
- **THEN** the server is started again with none of the sessions it saved, the first agent reads stopped, and the second opens in a new Rex session of its base (77)

### Requirement: A session's name Rex cannot hold is refused

The Rex profile SHALL refuse a session's name, naming it, where it makes
the socket's path longer than 104 bytes, or where it is empty, `.` or
`..`, or holds `/` or a NUL, and SHALL start no server for it (107,
C.5).

#### Scenario: A session name the socket cannot hold

- **WHEN** the core names a session whose socket's path would pass 104 bytes, or the session `../x`
- **THEN** the open is refused naming the session, and no server is started

### Requirement: Where Rex opens an agent

The Rex profile SHALL open an agent in the server of the session the
core names, or flume's own where it names the terminal's own: in that
server's Rex session of the place's repository and base, labelled
`<repository> <base>`, in the place's window labelled `<kind>--<name>`,
a further agent of the place splitting that window, each made when
first needed and recorded by id and server (94, 107, 199, C.5).

#### Scenario: Places on two bases

- **WHEN** places on `main` and on `bolt/the-surfaces` of one repository open under Rex in flume's own session
- **THEN** flume's own server holds the Rex sessions `<repository> main` and `<repository> bolt/the-surfaces`, each holding its place's window and its agent's block

#### Scenario: A stage of two agents

- **WHEN** a second agent of a place opens while its first runs
- **THEN** its block is a split of the place's window, and no second window is made

### Requirement: A block is labelled its agent's Rex name

The Rex profile SHALL label an agent's block its Rex name,
`f-<place>-<stage>-<start>` lowercased with each character outside
`[a-z0-9_-]` made `-`, cut to 119 characters, then `-` and the first
eight hex digits of the identity's SHA-256 (98, C.5).

#### Scenario: A long place's Rex name

- **WHEN** an agent of a place whose name runs past 119 characters, upper case and `/` among them, opens under Rex
- **THEN** its block's label is 128 characters of `[a-z0-9_-]`, ending in `-` and eight hex digits of its identity's digest

### Requirement: Rex opens beside a named block

Where the settings name a block `rex:<block>@<socket>`, the Rex profile
SHALL open the agent in a split beside it, recording no window, and
SHALL refuse a block named in another terminal's form, naming it (107,
C.5).

#### Scenario: Beside a named block

- **WHEN** a stage's settings name the block `rex:<block>@<socket>`
- **THEN** the agent opens in a split beside that block, and the profile records no window for it; a block named `herdr:w1-p2@/tmp/s` refuses the open naming it

### Requirement: Rex starts the agent by a script of the start's own

The Rex profile SHALL start the block, with no shell and not as a
login, so nothing runs between Rex and it, by a script of the start's
own, mode 0700, that removes itself and execs `/usr/bin/env -i` with
Rex's terminal variables, the login environment, the agent's
environment and flume's own, `PATH` led by a folder of the start's own
linking the program's kind to the program, then that link and the
arguments, so no variable stands in any process's arguments (29, 32,
94, C.5; core.30).

#### Scenario: No variable in any process's arguments

- **WHEN** an agent is given the variable `A_SECRET` and opens under Rex
- **THEN** the program sees `A_SECRET` and Rex's `REX_BLOCK`, no process under the block or of the server holds its value among its arguments, and the start's script is gone

#### Scenario: Nothing between Rex and the script

- **WHEN** the profile makes the block for an agent's start
- **THEN** its options give `"shell": "none"` and `"login": false`, so no `/usr/bin/login`, which a sandbox refuses to start, runs between Rex and the start's script (94, C.5)

### Requirement: Rex's ready is the program's first report

Until 120 seconds have passed, every 250 milliseconds, the Rex profile
SHALL read the block's process and its Program Status: a record whose
owner is the block's child is Rex's ready, never the start; the program
exited, or the bound passed with no record, SHALL be the start never
begun with the screen (35, C.5).

#### Scenario: A program that never reports

- **WHEN** the program the stage names writes no Program Status report within the start's bound
- **THEN** the core reads the start never begun with the block's screen, and no prompt is sent (35, S45)

#### Scenario: A program that exits as it starts

- **WHEN** the program the stage names exits before it reports
- **THEN** the start is never begun with the screen, at once rather than at the bound (35)

### Requirement: Rex claims the identity before it makes a block

The Rex profile SHALL write the agent's record only where none stands before it makes the block, and SHALL refuse an open whose identity's record names an agent that does not read stopped, or whose session name a live agent carries; a failed open SHALL close the block it made and remove the record and the start's folder (98, 132, C.5).

#### Scenario: Two opens of one identity

- **WHEN** an identity's agent is live under Rex and another open is asked under that identity
- **THEN** the second is refused naming the identity, and the server holds one block of that Rex name (98)

### Requirement: Rex runs only a program that reports its state to it

The Rex profile SHALL refuse an open whose command names a kind whose
program the pinned Rex was not read to take Program Status reports
from, naming the program and the kinds it runs, `claude` among them
(32, C.5).

#### Scenario: A program that reports nothing to Rex

- **WHEN** a stage's command names the kind `codex`
- **THEN** the open is refused naming `codex` and `claude`, and nothing is made in Rex

### Requirement: Rex runs the program the settings name

Once Rex reads the program ready, the Rex profile SHALL read the host's
process table for the block's program, the block's child, which SHALL
be the program the settings name by its path or, for a program a
script starts, the script's path among its arguments; anything else
SHALL close the block and refuse the open naming what ran (32, C.5).

#### Scenario: A program that runs another in its place

- **WHEN** the program the settings name execs another program that reports Program Status
- **THEN** the block is closed and the open refused naming what ran

### Requirement: Rex answers the folder-trust question from the screen

While a start waits for Rex's ready, and at a settle of a start whose
agent has not said it started, the Rex profile SHALL read the block's
screen for the command's folder-trust question and answer it yes by
`send-key`, the focus moved to the yes choice with the command's next
key and confirmed only there, read again until it is gone within 30
seconds; it SHALL answer nothing else on a screen, and SHALL hold the start
at any other question that holds still there three seconds (34, C.5;
core.12).

#### Scenario: The folder-trust question at the start

- **WHEN** the program shows the folder-trust question before it reports
- **THEN** the profile moves the focus to the yes choice, confirms it, the program reports, and the agent opens (S39)

#### Scenario: The question drawn after the open returned

- **WHEN** the folder-trust question is drawn only after open has returned, and a settle reads the start, whose agent has not said it started
- **THEN** `answer_trust` answers it yes from the screen as open would have (S39)

### Requirement: Rex's send leaves nothing typed

The Rex profile's send SHALL clear held input with one `send-key ctrl+c`, and only where the agent reads waiting. It SHALL then hand the text over, as one paste where the program takes pastes, else by `send` in pieces of at most 60,000 bytes as Rex's request writes them, and press Enter by `send-key enter`. It SHALL never interrupt a working agent, and SHALL read through the agent whether the agent received the text (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: A prompt left typed

- **WHEN** text is left typed in a waiting agent's block and a prompt is then sent
- **THEN** the agent takes the prompt alone, the text left typed cleared first (S43)

#### Scenario: A working agent sent a tell

- **WHEN** a tell is sent to an agent that reads working
- **THEN** no ctrl+c is pressed, and the agent takes the tell as its next input

#### Scenario: A text past sixty thousand bytes

- **WHEN** the profile sends a prompt of 150,000 bytes, non-ASCII among them, to an agent that reads its terminal three seconds after it reports idle, with bracketed paste off
- **THEN** the agent takes the whole prompt in order as one prompt, within a minute on a busy host

#### Scenario: A piece that one request holds

- **WHEN** the unit test `a_piece_is_what_one_rex_request_holds_and_a_paste_spaces_rexs_controls` cuts a text of tags, ampersands, quotes, separators, controls, line feeds and non-ASCII into pieces
- **THEN** each piece is at most 60,000 bytes as Go's JSON writes it, `<`, `>`, `&` and the separators 6 bytes each, and together the pieces are the text in order

### Requirement: What Rex reads of an agent

The Rex profile SHALL read an agent stopped where `process` answers its
block not found, no server runs at its socket, or `last_exit` is set;
and otherwise from `program_status`'s newest record by `updated_at`
whose owner is the block's child: `working` as working, `idle` and
`done` as waiting, `blocked` as asking, `error` as waiting, none as
unknown. Its screen SHALL be the block's last lines, as many as it has
rows (96, 136, C.5).

#### Scenario: Rex's readings as the profile reads them

- **WHEN** an agent reports `idle`, then `working`, `blocked`, `done` and `error`, then exits
- **THEN** the profile reads waiting, working, asking, waiting, waiting, then stopped

#### Scenario: The screen

- **WHEN** an agent's block has printed more lines than it has rows
- **THEN** the screen is its last lines, as many as its rows

### Requirement: Rex's close reads that the block is gone

The Rex profile's close SHALL `block close` the agent's block, a block
not found read as already closed, and report it closed only once
`process` answers it not found or no server runs (97, 98, C.5).

#### Scenario: A close that does not happen

- **WHEN** an agent's server is stopped so that its block cannot be closed, and the agent is closed
- **THEN** the close is refused, and is not reported (98)

### Requirement: Rex tidies what it made

A place's tidy SHALL close the place's recorded window in each server
the Rex profile made one in, and the base's recorded Rex session once it
holds no window but those of live places the profile made and no block
it did not open; a block it did not open SHALL keep its window or Rex
session, named by `kept`, and nothing it did not make SHALL be closed
(137, 138, C.5; core.18).

#### Scenario: The last place on a base

- **WHEN** the last place on a base under Rex is tidied
- **THEN** its window and its base's Rex session are closed, and the server still runs (S47)

#### Scenario: A person's block keeps the Rex session

- **WHEN** a person opens a block of their own in a base's Rex session, and the base's last place is tidied
- **THEN** the place's window is closed, the Rex session is kept, and `kept` names it with the person's block (S48)

### Requirement: Rex reaches a session by its name

The Rex profile SHALL name a recipient's session `rex:<block>@<8 hex>`
and reach that block on that server: a block that waits has its held
input cleared first, one working, asking or unread is refused with
nothing typed, and one gone is not found. A role run's address given to
open SHALL reach the block its live start holds. A name in any other
form SHALL be no session of Rex's, `send_to` answering not found and
`session_state` none (7, 43, 54, 132, 190, 214, C.5).

#### Scenario: A recipient's block

- **WHEN** a block the test opened, running no agent of flume's and waiting, is sent a notice by `rex:<block>@<socket>`
- **THEN** it takes the notice, and `session_state` reads it waiting

#### Scenario: A recipient's block at work

- **WHEN** a block the test opened reports working, and a notice is sent to it by `rex:<block>@<socket>`
- **THEN** it is refused naming that the session works, and nothing is typed into the block (54, 214)

#### Scenario: A role run's address

- **WHEN** a role run opens under the address `east/ops`, and a notice is sent to `east/ops`
- **THEN** the notice reaches the run's block, and no second open carries `east/ops` while it lives (132)

#### Scenario: A herdr session's name

- **WHEN** `send_to` and `session_state` are asked of `herdr:w1-p2@/tmp/s`
- **THEN** the first answers not found and the second none, and no Rex call is made

### Requirement: Rex gives a session's agents by name

The Rex profile's agents in a part SHALL read `server.status` at the
part's socket, a server not running holding no agent and nothing
started, then `session.list` and `session.view` of each of its Rex
sessions, giving each block by its `label`, at `rex:<block>@<socket>`,
with its state as state reads it, two of one label both given; a
listing refused or not answered within its bound SHALL be not read, in
Rex's words (132, 193, C.5).

#### Scenario: A standing agent by its label

- **WHEN** a block labelled `ops` runs a program that reports `idle` in the server of the session `east`, and the agents of `east` are asked
- **THEN** `ops` is given waiting at `rex:<block>@<socket>`, which `send_to` reaches, and a part whose server does not run gives none and starts nothing

### Requirement: Rex's runs asks each server

The Rex profile's runs SHALL call `server.status` at each part's socket,
every part at once and each call bounded at one second: a server that
answers runs, under the part's name, `flume` for the terminal's own; one
with no server at its socket does not; anything else, or a name the
profile refuses, is not read, in its words; and nothing SHALL be started
(200, 201, C.5).

#### Scenario: Three parts in one reading

- **WHEN** runs is asked of `work`, whose server runs, `desk`, whose server does not, and the terminal's own, whose server is stopped so it answers nothing
- **THEN** it gives `work` running, `desk` not running and `flume` not read within about a second, and no server is started at `desk`'s socket

### Requirement: Rex's attach for a window is refused

The Rex profile's attach for a window SHALL refuse before any call,
naming that the pinned Rex has no terminal client and only its app shows
a session (187, C.5).

#### Scenario: A window of Rex

- **WHEN** attach is asked of a session under Rex for a window
- **THEN** it is refused naming that Rex has no terminal client and only its app shows a session, and no Rex call is made

### Requirement: Rex's attach tells the app to show the newest Rex session flume made

The Rex profile's attach for the app SHALL find or start the part's
server as its server row does, take as the app the last client
`client.list` lists there whose `info.kind` is `app` and whose
`connection_state` is not `lost`, and tell it, by `-C <client_id> do
session.select session_id=<id>`, to show the newest Rex session the
profile's records hold for that server that `session.list` still lists,
answering shown once that call answers and recording nothing (107, 187,
C.5; core.29, core.48).

#### Scenario: The app shows the newest Rex session flume made

- **WHEN** the profile's records hold two Rex sessions on the server of `w`, the newer one made last, `session.list` lists both, and `client.list` lists a command line's client, an app whose connection is `lost` and an app connected after it
- **THEN** attach of `w` for the app answers shown, having run `-C <the connected app's client_id> do session.select session_id=<the newer session>` at `w`'s socket, and records nothing (187)

#### Scenario: A Rex session gone with its server

- **WHEN** the newest Rex session the records hold for `w`'s server is one `session.list` no longer lists, and an older one it lists
- **THEN** attach selects the older one it still lists

### Requirement: Rex's attach for the app refuses naming why

The Rex profile's attach for the app SHALL refuse, naming the part and
its socket: where no app is a client of the server, saying to add the
socket under the Rex app's Remote Hosts; where every app listed is
`lost`, saying its connection is lost; where no Rex session the profile
made stands in the server; and where the app refuses, in Rex's words
(187, C.5).

#### Scenario: A server no app is a client of

- **WHEN** attach of `w` for the app is asked against the pinned Rex while no server runs at `w`'s socket and no app is a client of it
- **THEN** it refuses, naming `<state>/terminal/rex/w.sock` and the Rex app's Remote Hosts, `w`'s server then runs, and no select is made (187, C.5)

#### Scenario: No Rex session of flume's in the server

- **WHEN** an app is a client of `w`'s server and `session.list` lists none of the Rex sessions the records hold for it
- **THEN** attach refuses saying the server holds no Rex session of flume's yet, naming its socket, and no select is made

#### Scenario: The app refuses

- **WHEN** the app's `do session.select` exits nonzero with `Error: client is not accepting actions`
- **THEN** attach refuses with `client is not accepting actions`, naming the Rex session it would have shown (187, C.5)

### Requirement: Rex labels a place's window and its base's Rex session

The Rex profile's show SHALL label each window the records hold for the
place, but one a tidy kept for a block flume did not open,
`<kind>--<name> · <line>` by `session.set_window_label`, `<kind>--<name>`
alone where the clues hold no line, and each Rex session the records
hold for its repository and base `<repository> <base> · <count>` by
`session.set_label`, each on its recorded id and each label cut to at
most 128 characters between characters; it SHALL relabel no block (139,
C.5; core.18).

#### Scenario: The labels follow the clues

- **WHEN** an agent of the place `fix--one` on `main` opens under Rex, and show is given the line `code · run 1 · working` and a count of 1 running
- **THEN** `session.view` gives its window the label `fix--one · code · run 1 · working`, `session.list` gives its base's Rex session `<repository> main · 1 running · 0 asking · 0 waiting on caller · 0 stalled`, and its block keeps its Rex name (139)

#### Scenario: A long label

- **WHEN** show is given a line that makes the window's label longer than 128 characters, non-ASCII characters among them
- **THEN** the label set is the first 128 characters of it, cut between characters

### Requirement: What Rex's show answers

The Rex profile's show SHALL answer shown where it set a label, shows
none where the records hold no window of the place and no Rex session of
its base, and failed, naming each not labelled with Rex's words or the
bound, where any was not; a window or Rex session Rex answers not found,
or whose server does not run, SHALL be passed over (139; core.29), and
the record of one Rex answers not found SHALL be dropped.

#### Scenario: A window Rex closed

- **WHEN** the place's agent is closed, so Rex closes the window with its last block, and show runs
- **THEN** the window is passed over with nothing failed, the base's Rex session is labelled, and show answers shown

#### Scenario: A server that does not answer

- **WHEN** the place's server is stopped so that it answers nothing, and show runs
- **THEN** show answers failed within its bound, naming the window and the Rex session not labelled, and nothing waits on Rex (139; core.29)

#### Scenario: Nothing recorded

- **WHEN** show is asked of a place for which the records hold no window and its base no Rex session
- **THEN** it answers shows none, and no Rex call is made

#### Scenario: A window Rex answers not found

- **WHEN** the unit test `a_rex_show_that_rex_answers_a_window_gone_drops_its_record` shows a place's clues over a stand-in Rex that logs each call and answers not found for the place's recorded window, and then shows new clues
- **THEN** the first show passes the window over with nothing failed and drops its record, the base's Rex session is labelled, and the stand-in logs no later call that names that window (139)

### Requirement: Where Rex shows a place's clues

The Rex profile's shown_at SHALL give, from its records alone and with
no Rex call, the place's window on its live agent's server, else its
newest, as `rex:<window_id>@<socket>`; the live agent's block as
`rex:<block>@<socket>`; the base's Rex session on that window's server,
else its newest, as `rex:<session_id>@<socket>`; and each of the base's
Rex sessions on every server; each none where the records hold none
(139).

#### Scenario: A place on two servers

- **WHEN** a place's first agent opened in flume's own server, its live agent in `w`'s, and its base has a Rex session in each
- **THEN** shown_at gives its window and its base's Rex session in `w`'s server, its live agent's block, and both of its base's Rex sessions, each by its id and socket (139)

#### Scenario: Nothing recorded for the place

- **WHEN** shown_at is asked of a place for which the records hold nothing
- **THEN** it gives none of each, and no Rex call is made

### Requirement: Rex carries no plugin

The Rex profile's setup SHALL give nothing, flume carrying no plugin for
Rex (122).

#### Scenario: Rex's setup

- **WHEN** status asks the Rex profile what its terminal's configuration lacks
- **THEN** it gives nothing, and no Rex call is made

### Requirement: herdr types only into a pane that waits

The herdr terminal profile SHALL type into a recipient's pane only
while herdr reads it waiting, its held input cleared first, and SHALL
refuse one it reads working, asking or unknown with nothing typed,
calling neither `agent send-keys` nor `agent prompt` (54, 214, C.5;
core.11).

#### Scenario: A recipient at work

- **WHEN** `send_to` names a pane whose agent herdr reads working
- **THEN** it is refused naming that the session works, and no `agent send-keys` and no `agent prompt` is called (54, 214)

### Requirement: A command's pane is named as its agents are given

A terminal profile that gives a part's agents by name SHALL name the
session a command of flume's runs in in the form its `agents_in` gives
an agent's session name, so a command in an agent's pane names that
agent's: `herdr:<pane>@<8 hex>` under herdr and `rex:<block>@<8 hex>`
under Rex, each by the socket its `agents_in` gives the part's agents
at, checked against the pinned release (7, 132, C.5; core.29).

#### Scenario: A command in a herdr session's pane

- **WHEN** under the pinned herdr, the session `w` runs the agent `w-planner`, and a command of the test's own runs in another pane of `w`'s server
- **THEN** the session the profile names for that command is `herdr:<that pane>@<8 hex>`, by the socket the profile's `agents_in` of `w` gives `w-planner` at (132, C.5)

#### Scenario: A command in a labelled Rex block

- **WHEN** under the pinned Rex, a block labelled `ops` in the session `east` runs the stand-in, and the profile is given the `REX_BLOCK` and `REX_SERVER` that block's program ran under
- **THEN** the session the profile names for a command run there is the session name its `agents_in` of `east` gives `ops` at (132, C.5)

### Requirement: herdr relays an agent's pane

The herdr profile's relay SHALL find the agent's pane as its other
operations do, refusing where herdr holds none of the agent. Its handle
SHALL state 100 milliseconds, read by `pane read <pane> --source
visible --format ansi`, type text by `pane send-text <pane> <text>` and
keys by `pane send-keys <pane> <key>…`, each call with
`HERDR_SOCKET_PATH` the pane's server and the caller's `HERDR_*`
stripped (107, 221, 222, C.5; core.29).

#### Scenario: Reads and types over a stand-in herdr

- **WHEN** the profile relays an agent whose pane is `w1:p2` at the socket `S`, over a stand-in `herdr` that logs its arguments and environment, reads twice, types the text `yes`, then the keys `ctrl+c` and `enter`
- **THEN** the handle states 100 milliseconds, each read gives the pane's rows, and the stand-in ran `pane read w1:p2 --source visible --format ansi` twice, `pane send-text w1:p2 yes` and `pane send-keys w1:p2 ctrl+c enter`, each with `HERDR_SOCKET_PATH=S` (222, C.5)

#### Scenario: The terminal's scenarios against the pinned herdr

- **WHEN** the terminal seam's scenarios run against the herdr profile and the pinned herdr, its harness saying it relays
- **THEN** each passes, the relay's among them (221, 222, C.5)

### Requirement: herdr's relay refuses the keys herdr 0.9.5 cannot type

The herdr profile's relay SHALL refuse each of `delete`, `insert`,
`home`, `end`, `pageup` and `pagedown`, bare or led, which herdr 0.9.5
names none of, naming it as a key herdr 0.9.5 cannot type, sending
nothing for it and typing the keys after it, each run of keys between
them one `pane send-keys` (222, C.5; core.29).

#### Scenario: Every key name against the pinned herdr

- **WHEN** each of flume's key names, bare and led by `ctrl+`, `alt+` and `shift+`, is typed by the profile's relay into a pane of the pinned herdr running `cat`, and then the keys `a`, `home` and `b` together
- **THEN** herdr takes every name but `delete`, `insert`, `home`, `end`, `pageup` and `pagedown`; the relay refuses each of those six, bare or led, naming it as a key herdr 0.9.5 cannot type, and the pinned herdr's own `pane send-keys` still refuses each; and of `a`, `home` and `b`, `home` is refused, named, and `cat` reads `a` and then `b` (222, C.5; core.29)

#### Scenario: A key herdr cannot type among keys it can

- **WHEN** the profile's relay types the keys `ctrl+c`, `home` and `enter` over a stand-in `herdr` that logs its arguments
- **THEN** the stand-in ran `pane send-keys w1:p2 ctrl+c` and then `pane send-keys w1:p2 enter`, nothing for `home`, and the input is refused naming `home` as a key herdr 0.9.5 cannot type (222, C.5)

### Requirement: herdr's relay finds a moved pane again and reads a gone one gone

The herdr profile's relay handle SHALL, where a call answers
`pane_not_found`, find the pane again by the agent's herdr name, as its
other operations do, and read or type there, and SHALL read gone where
the pane is not found again or herdr answers `server_not_running`
(222, C.5; record 0018).

#### Scenario: A pane moved, then gone

- **WHEN** the stand-in `herdr` answers the relay's read of `w1:p2` with `pane_not_found` and `agent get` with the pane `w3:p1`, then answers a read of `w3:p1` with `pane_not_found` and `agent get` with `agent_not_found`
- **THEN** the first read gives the screen read at `w3:p1`, and the second reads gone (222)

#### Scenario: A server not running

- **WHEN** the stand-in `herdr` answers the relay's read with `server_not_running`
- **THEN** the read is gone (222)

### Requirement: herdr's relay calls are bounded at one second

Each call of the herdr profile's relay handle SHALL be bounded at one
second, a read past it unread and an input past it refused, each naming
the bound (98, 222; core.29).

#### Scenario: A read that does not answer

- **WHEN** the stand-in `herdr` sleeps five seconds before answering a relay's read
- **THEN** the read is unread naming one second, within two seconds of being asked (98)

### Requirement: The printed command refuses relay

The printed command's relay SHALL be refused, saying it holds no part of
a terminal a person can be shown, with nothing run (222, C.5).

#### Scenario: A relay under the printed command

- **WHEN** the printed command's profile is asked to relay an agent it printed
- **THEN** it is refused saying it holds no part of a terminal a person can be shown, and nothing is run or written (222, C.5)

### Requirement: herdr's relay gives the pane's rows

The herdr profile's relay SHALL give the pane's rows with each screen, as
`pane get <pane>` gives them in `scroll.viewport_rows`, read once a second
at most; its columns too while a control of the pane that flume holds
says them, and never a cursor, which herdr 0.9.5 does not tell.

#### Scenario: The rows over a stand-in herdr

- **WHEN** the stand-in `herdr` answers `pane get w1:p2` with 41 `viewport_rows`, and the relay reads
- **THEN** the screen has 41 rows, no columns and no cursor

### Requirement: herdr's relay sizes a pane by one held control

The herdr profile's relay SHALL set a pane's size by `terminal session control <pane> --cols <n> --rows <n>`, held, and a later size by its `terminal.resize`. The relays of a pane in one process SHALL share one control, which ends with the last of them. It SHALL never pass `--takeover`, so a pane that another program controls keeps its size.

#### Scenario: Two relays of one pane

- **WHEN** the unit test `two_relays_of_a_pane_share_one_control_and_the_last_to_ask_sizes_it` has one relay ask for 120 columns and 40 rows and another for 60 and 30, and then drops both
- **THEN** one control is made and resized once, each relay's screen says the size asked for last, and the control ends with the second

#### Scenario: A pane that another program controls

- **WHEN** herdr answers the control that the pane already has an attached client
- **THEN** the size is refused in herdr's words, and the pane is read as before

### Requirement: herdr's relay sizes no pane under a client at the computer

Before each size, and each second while it holds a control, the herdr profile's relay SHALL ask the pane's server by `terminal title clear` whether a client is attached, since herdr 0.9.5 lists none. On any answer but the reason `no_foreground_client` it SHALL ask for no size and let go of the control, and herdr then gives the pane the size of who is attached.

#### Scenario: A client attached before the ask and during the hold

- **WHEN** the unit test `a_pane_is_never_sized_under_a_client_at_the_computer` asks for a size while a client is attached, again once it left, and a client attaches later
- **THEN** the first makes no control, the second is given, and the control ends within about a second of the attach

### Requirement: Rex's relay sizes a block that no client owns

The Rex profile's relay SHALL read `block call size`, and SHALL ask `block call resize` for the columns and the rows only where its `owner` is null. Where a client owns the block's size, or Rex does not say, it SHALL refuse and call nothing more. It SHALL read a block's columns from `columns`, or from `cols` where Rex gives that.

#### Scenario: A block with no owner, with one, and one that is not told

- **WHEN** the unit test `a_block_is_sized_only_where_no_client_owns_it` asks for 120 columns and 40 rows of each
- **THEN** `resize` is called for the first alone

### Requirement: Rex relays an agent's block

The Rex profile's relay SHALL find the agent's block from its record,
making no Rex call, and refuse with `no agent runs under <agent>` where
no record names a block. Its handle SHALL state 100 milliseconds and
read by `capture -s <session> -b <block> --format vt --trim` and `block
call size`, giving the capture's last `rows` lines as Rex wrote them,
never read as JSON (136, 221, 222, C.5).

#### Scenario: Reads over a stand-in rex

- **WHEN** the profile relays an agent whose record names the block `block:b1` in the Rex session `s1`, over a stand-in `rex` that logs its arguments, answers `size` with 3 rows and `capture` with five lines, each opening with `ESC[0m` and `ESC[38;5;1m` and ending `\r\n`, and the handle reads twice
- **THEN** the handle states 100 milliseconds, the stand-in ran `capture -s s1 -b block:b1 --format vt --trim` and `block call -s s1 -b block:b1 size` at each read, each read gave the last three lines exactly as the stand-in wrote them, their `\r\n` and colours kept, and dropping the handle called nothing (136, 222, C.5)

#### Scenario: The block's size

- **WHEN** the stand-in answers `size` with 3 rows and 80 columns
- **THEN** each screen has 80 columns and 3 rows, and no cursor, which Rex 1.0.1 does not tell

#### Scenario: A screen that reads as JSON

- **WHEN** the stand-in `rex` answers the relay's `capture` with `{"a": 1}` and a newline
- **THEN** the read gives `{"a": 1}` and the newline, as written (222)

#### Scenario: No record of the agent

- **WHEN** the profile is asked to relay an agent no record names
- **THEN** it is refused with `no agent runs under` and the agent's identity, and no Rex call is made (4, 222)

#### Scenario: The terminal's scenarios against the pinned Rex

- **WHEN** the terminal seam's scenarios run against the Rex profile and the pinned Rex, its harness saying it relays, its stand-in showing what it holds typed
- **THEN** each passes, the relay's among them (221, 222, C.5)

#### Scenario: A block's screen and not its scrollback against the pinned Rex

- **WHEN** a block of the pinned Rex with 24 rows has printed 60 numbered lines, each in colour, and the profile's relay reads it
- **THEN** the read holds line 60, no more lines than the block has rows and not line 1, and each line it holds keeps its colour (136, 222, C.5)

### Requirement: Rex's relay types as a person typed

The Rex profile's relay handle SHALL type text by `send -s <session> -b
<block> -- <text>`, in pieces of at most 60,000 bytes cut between
characters, and each run of keys `send-key` takes by one `send-key -s
<session> -b <block> <key>…` by flume's names. It SHALL clear nothing,
press no Enter of its own and read no receipt (95, 107, 221, 222, C.5).

#### Scenario: Types over a stand-in rex

- **WHEN** the relay of the block `block:b1` in the Rex session `s1` types the text `yes`, then the keys `ctrl+c` and `enter`, over the stand-in `rex`
- **THEN** the stand-in ran `send -s s1 -b block:b1 -- yes` and then `send-key -s s1 -b block:b1 ctrl+c enter`, and nothing else (95, 222, C.5)

#### Scenario: A long text

- **WHEN** the relay types a text of 150,000 bytes, non-ASCII among them, over the stand-in `rex`
- **THEN** the stand-in ran three `send` calls, each piece at most 60,000 bytes and cut between characters, their text together the whole text in order, and no `send-key` (95, 222, C.5)

### Requirement: Rex's relay types a character send-key does not type as itself as text, and refuses it led

The Rex profile's relay SHALL type a character the pinned Rex's
`send-key` names none of, the nineteen of design section 4 and every
character outside ASCII, or types as another, each capital, as the text
it is by `send` where it is bare. Where it is led, the relay SHALL
refuse it, named as a key Rex 1.0.1 cannot type, sending nothing for it.
The keys around either SHALL go in, in order (222, C.5's Rex relay row
at blueprints bf9e16f; core.29).

#### Scenario: Keys and characters among keys over a stand-in rex

- **WHEN** the relay types the keys `a`, `!`, `?`, `b`, `ctrl+é` and `enter` over the stand-in `rex`
- **THEN** the stand-in ran, in that order, `send-key -s s1 -b block:b1 a`, `send -s s1 -b block:b1 -- !?`, `send-key -s s1 -b block:b1 b` and `send-key -s s1 -b block:b1 enter`, nothing for `ctrl+é`, and the input is refused naming `ctrl+é` as a key Rex 1.0.1 cannot type (222, C.5)

#### Scenario: Every key name against the pinned Rex

- **WHEN** the relay types alone into a block of the pinned Rex running `cat` in raw mode, its extended input off, each of flume's named keys, `f1` to `f12`, every printable character of ASCII and `é`, each bare and under each of `ctrl+`, `alt+` and `shift+`, their pairs and all three, then the keys `a`, `?` and `b` together, then `a`, `ctrl+?` and `b`, then `A`, `ctrl+shift+a` and `b`
- **THEN** each key the relay hands `send-key` types something, a bare character types itself, `alt+` and a character or `space` types ESC before what the key without `alt+` types, and `shift+` and a small letter types its capital. Each key the relay refuses is named as a key Rex 1.0.1 cannot type and types nothing. The pinned Rex's own `send-key` still refuses each of the nineteen and `é`, still types each capital as its small letter under the same leads, and still types each other key the relay refuses as nothing or as that key with a lead dropped. `cat` reads `a?b` for the first three keys, `ab` for the next, `ctrl+?` refused, named, and `Ab` for the last, `ctrl+shift+a` refused, named (222, C.5; core.29)

### Requirement: Rex's relay refuses a led key the pinned Rex types otherwise than typed

The Rex profile's relay SHALL hand `send-key` only a key the pinned Rex
was read to type as the person typed it. It SHALL refuse each other led
key, named as a key Rex 1.0.1 cannot type, sending nothing and building
no escape sequence for it, and the keys around it SHALL go in, in order
(222, C.5's Rex relay row at blueprints bf9e16f; core.29).

#### Scenario: Capitals and keys Rex types otherwise over a stand-in rex

- **WHEN** the relay types the keys `A`, `b`, `ctrl+shift+a`, `alt+shift+a`, `ctrl+i`, `shift+A` and `enter` over the stand-in `rex`
- **THEN** the stand-in ran, in that order, `send -s s1 -b block:b1 -- A`, `send-key -s s1 -b block:b1 b` and `send-key -s s1 -b block:b1 enter`, nothing for the four led keys, and the input is refused naming each of `ctrl+shift+a`, `alt+shift+a`, `ctrl+i` and `shift+A` as a key Rex 1.0.1 cannot type (222, C.5)

### Requirement: Rex's relay reads a gone block gone

The Rex profile's relay handle SHALL read gone where Rex answers that
it holds no such block, `block target "<block>" not found`, or that no
Rex server runs at the block's socket. It SHALL read unread, in Rex's
words, where Rex refuses otherwise (96, 222, C.5).

#### Scenario: A block not found

- **WHEN** the stand-in `rex` answers the relay's `capture` with `Error: block target "block:b1" not found` and exit 3
- **THEN** the read is gone (222)

#### Scenario: A server not running

- **WHEN** the stand-in `rex` answers the relay's `capture` with `Error: no Rex server is running at` the socket
- **THEN** the read is gone (222)

#### Scenario: Another refusal

- **WHEN** the stand-in `rex` answers the relay's `capture` with `Error: busy` and exit 1
- **THEN** the read is unread with `busy` in its words (98, 222)

### Requirement: Rex's relay calls are bounded, name their server and repeat nothing typed

Each call of the Rex profile's relay handle SHALL be `rex
--autostart=false -S unix://<socket>` to the block's own server, with
the caller's `REX_*` stripped, and bounded at one second. A call past
the bound SHALL be killed, a read unread and an input refused, each
naming the bound. No words of the profile SHALL repeat a `send`'s text,
which they name `<typed>` (98, 221, 222; core.29, core.57).

#### Scenario: Each call names the block's server

- **WHEN** the relay of a block at the socket `S` reads once and types the text `yes`, over a stand-in `rex` that logs its arguments and environment, the calling process's `REX_BLOCK` and `REX_SERVER` set
- **THEN** each call the stand-in ran is led by `--autostart=false -S unix://S` and its environment holds no `REX_` variable (core.29)

#### Scenario: A read that does not answer

- **WHEN** the stand-in `rex` sleeps five seconds before answering a relay's read
- **THEN** the read is unread naming one second, within two seconds of being asked (98)

#### Scenario: A text that does not answer

- **WHEN** the stand-in `rex` sleeps five seconds before answering a relay's `send` of `secret-typed`
- **THEN** the input is refused naming one second and `<typed>`, within two seconds, and its words do not hold `secret-typed` (98, 221)

### Requirement: herdr reads the folder-trust question with the reading it is given

After `agent_started` the herdr profile SHALL read a screen still as it
was when herdr answered as drawn only after three seconds, and SHALL
read the screen for the folder-trust question for at most ten; a
profile given a draw and a settle of its own, for a program known to
draw at once, SHALL read with those in their place (34, 35, C.5; record
0018).

#### Scenario: flume's own starts

- **WHEN** flume's commands open an agent under herdr
- **THEN** the profile reads the folder-trust question with a draw of three seconds and a settle of ten (34; record 0018)

#### Scenario: A stand-in that draws at once

- **WHEN** the herdr tests' profile, given no draw and a settle of four seconds, opens the stand-in, which draws nothing and asks no question
- **THEN** the open answers once the screen has held still a second, not three seconds after herdr answered (34; record 0018)

### Requirement: herdr reads an empty foreground again

Once herdr answers the agent's start, the herdr profile SHALL read the
pane's foreground for the program the settings name. While herdr shows
nothing in the foreground, the profile SHALL read it again until the
start's own bound. It SHALL refuse at once a pane that runs another
program (32, 35, C.5, record 0018).

#### Scenario: A shell slow to run the program

- **WHEN** herdr answers the start, and the pane's foreground stays empty for some seconds before the program runs
- **THEN** the start opens, and the profile refuses nothing

### Requirement: herdr runs a command in a pane

The herdr profile SHALL make a run's pane as it makes an agent's: in the place, with the run's environment and the pane shell that sets flume's `PATH`. Once the shell is at its prompt, it SHALL run the start's words by `herdr pane run <id> <line>`, each word quoted so the shell reads none of it, never by `agent start`. The run SHALL read working while the pane runs it, and stopped once the pane is gone or its shell is foreground again.

#### Scenario: A line the shell reads none of

- **WHEN** the unit test `a_runs_line_quotes_each_word` builds herdr's run line for words holding a space, a quote, `$HOME`, a backtick and `;`
- **THEN** the line holds each word quoted whole, and a POSIX shell reading it gives back the words as given

#### Scenario: A command in a pane

- **WHEN** the tools test `a_command_runs_in_a_herdr_pane` runs a script that prints a line, waits, and exits 3, on a herdr server the test starts
- **THEN** the run's state reads working while the script waits and stopped once it ended, the pane showed its line, and herdr started no agent

### Requirement: Rex runs a command in a block

The Rex profile SHALL run a run's words in a block as any program, its start script running them in the place under the run's environment, with no agent kind checked, and SHALL read the block's state as it reads an agent's (`a-command-stage-runs-one-declared-command-in-place-of-an-agent`).

#### Scenario: A command in a block

- **WHEN** the tools test `a_command_runs_in_a_rex_block` runs a script that prints a line, waits, and exits 3, on a Rex server the test starts
- **THEN** the run's state reads working while the script waits and stopped once it ended, and Rex was asked for no agent

### Requirement: The printed command prints a run

The printed-command profile SHALL answer a run with its line for a person to run in the place, its environment kept in the file beside it, as for an agent's command, and SHALL read the run's state as unknown (`flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`).

#### Scenario: A run printed

- **WHEN** the profile test `the_printed_command_prints_a_run` runs a command start's words
- **THEN** the answer is a printed line that names its environment file and runs the words in the place, the file holds `FLUME_AGENT` and `FLUME_SECRET`, and the run's state reads unknown

### Requirement: herdr starts a program it reads through its integration only once it is installed

herdr's profile SHALL start `omp` and `mastracode`, whose state the pinned herdr reads only through its integration, only while `herdr integration status`, run under the login environment with the given one over it, reports the kind's integration in a state other than `not installed`. A kind whose integration is not installed SHALL be refused naming `herdr integration install <kind>` (`flume-refuses-a-launch-that-asks-for-more-than-it-runs`, `tools-at-their-pinned-versions`).

#### Scenario: omp's integration not installed, then installed

- **WHEN** the tools test `herdr_starts_omp_once_its_integration_is_installed` asks herdr's profile whether it starts `omp` under a scratch home where the pinned herdr reports omp's integration not installed, and again after `herdr integration install omp` there with the home's `.omp/agent/extensions` made
- **THEN** the first is refused naming `herdr integration install omp`, and the second starts it

### Requirement: herdr's integration status is read within its bound

herdr's profile SHALL run `herdr integration status` within its bound, and SHALL refuse a status that does not answer within it, or that names no line for the kind, naming what herdr gave. It SHALL start every kind that herdr reads on its own with no call to herdr (`the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: herdr's status lines read

- **WHEN** the unit test `herdrs_integration_lines_are_read` reads `omp: not installed (<path>)`, `omp: current (v10) (<path>)`, `omp: outdated (v8 < v10) (<path>)`, and a status naming only `mastracode`, each for `omp`
- **THEN** the first is refused naming the install, the second and third start it, and the fourth is refused naming what herdr gave

#### Scenario: A kind herdr reads on its own

- **WHEN** the unit test `herdr_starts_a_kind_it_reads_on_its_own_unasked` asks herdr's profile whether it starts `amp` and `claude` with no `herdr` it can run
- **THEN** it starts each

### Requirement: herdr runs the launcher in the program's place

Where an agent's command carries the launcher's words, the herdr profile SHALL link the kind's name in the start's own folder to the launcher's program. Its agent start SHALL pass the launcher's arguments, then the program's absolute path, then the command's arguments. The pane's foreground SHALL then run the program the settings name, as for any program (`a-start-opens-only-where-the-terminal-runs-the-program-the-settings-name`).

#### Scenario: A program started through the launcher

- **WHEN** the tools test `herdr_runs_the_launcher_in_the_programs_place` opens a command of the kind `amp` whose launcher is a scratch script that writes its process id and its arguments and then execs what follows them, under the pinned herdr
- **THEN** the kind's link in the start's folder leads to the script, the script is given the program's absolute path and the command's arguments, the program the settings name runs in the script's process, and the open is taken

### Requirement: herdr reads the process its agent's program runs in

The herdr profile SHALL read, by `pane process-info` within its bound, the process in the agent's pane's foreground that runs the program its open checked, by its id. It SHALL read nothing where no foreground process runs it or the pane is gone, and unknown, in herdr's words, where herdr does not answer or where the agent's record names no program (`the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: The launcher's process, then one started by hand

- **WHEN** the tools test `herdr_reads_the_process_its_program_runs_in` opens an agent of the kind `amp` through a scratch launcher under the pinned herdr, then ends its program and runs it again by its path in the same pane
- **THEN** its process reads as the one the launcher wrote, then as another, the one run by hand

#### Scenario: A pane that is gone

- **WHEN** the same test closes the agent's pane
- **THEN** its process reads as nothing running its program

### Requirement: The core reads herdr's blocked as asking for a profile that does not build asking

Where the agent's profile does not build asking, the core SHALL read herdr's blocked, which the herdr profile reads as asking, as the agent asking, with no mark of its profile's, and type nothing into the pane (`flume-answers-for-an-agent-only-whether-it-may-work-in-the-place`).

#### Scenario: Blocked for a profile that does not build asking

- **WHEN** the walkthrough `a_fix_runs_through_on_amp` reads its stand-in `amp` blocked under the pinned herdr
- **THEN** the core reads the agent asking, and types nothing into the pane

### Requirement: herdr's watched send waits on the turn

herdr's watched send SHALL clear the pane's held input with `agent send-keys <pane> ctrl+c`, then send `agent prompt <pane> <text> --wait --until working --until blocked --timeout <ms>`, the bound it is given in milliseconds, within that bound and the profile's own past it (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`, `the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: A turn seen

- **WHEN** the tools test `herdrs_watched_send_sees_the_turn` sends `go` by the watched send to an agent opened through a scratch launcher under the pinned herdr, a stand-in reported to herdr as `amp` that tells herdr it works as soon as it reads a line
- **THEN** it answers the turn seen, and the stand-in read `go`

### Requirement: herdr reads the turn from its answer

herdr's watched send SHALL answer the turn seen on herdr's answer; the turn not seen, in herdr's words, on `agent_prompt_stalled` or `timeout`, or on no answer to its prompt within its bound, naming the bound; its call made again on `agent_not_ready`, as herdr's hand-off makes it while its agent is not ready; and a refusal, in herdr's words, on any other refusal, on a pane gone, or on a hand-off that ends before its prompt (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: No turn seen

- **WHEN** the tools test `herdrs_watched_send_reads_no_turn` sends `go` by the watched send to a stand-in reported to herdr as `amp` that reads a line and tells herdr nothing, and then `again`
- **THEN** each answers the turn not seen, naming `agent_prompt_stalled`, the held input is cleared before the second, and nothing is left typed

#### Scenario: Every other answer as before

- **WHEN** the unit test `every_other_answer_of_the_hand_off_reads_as_before` hands `go` off by the watched send to herdr's recorded answers, which answer the prompt `agent_prompt_stalled`, `timeout` or `agent_pane_busy`
- **THEN** the first two answer the turn not seen and the third a refusal, each in herdr's words, with the prompt made once

### Requirement: herdr hands a prompt off again while its agent is not ready

herdr's send and watched send SHALL read herdr's `agent_not_ready`, to the `agent send-keys` that clears the held input or to the `agent prompt`, as no sending, nothing typed. While the agent still runs in its pane, found again first, each SHALL make that call again a second later, within the start's bound from the hand-off's first call. Each SHALL clear the held input once in a hand-off (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: Not ready once

- **WHEN** the unit test `a_prompt_herdr_reads_not_ready_once_is_handed_off_again_and_taken` hands `go` off by the watched send, and then by the send, to herdr's recorded answers, which answer the first `agent prompt` `agent_not_ready` and take the second
- **THEN** the watched send answers the turn seen and the send answers sent, each having made the prompt twice and cleared the held input once

#### Scenario: The clearing not ready once

- **WHEN** the unit test `a_clearing_herdr_reads_not_ready_is_made_again_before_the_prompt` sends `go` to herdr's recorded answers, which answer the first `agent send-keys` `agent_not_ready`
- **THEN** the send answers sent, having made the clearing twice and the prompt once

#### Scenario: A stage begins after a not-ready answer

- **WHEN** the unit test `a_stage_whose_prompt_herdr_reads_not_ready_once_begins` settles a fix's code stage through the core, its agent reading received from its terminal, with the herdr profile handing its prompt off to herdr's recorded answers, which answer the first `agent prompt` `agent_not_ready` and take the second
- **THEN** code begins on one sending, and herdr was given the prompt twice

### Requirement: herdr refuses a not-ready hand-off past its bound or once its agent ended

Past the start's bound from the hand-off's first call, the time a start gives its agent to come up, or once the agent has ended, herdr's send and watched send SHALL refuse a hand-off that herdr answers `agent_not_ready` in herdr's words, naming which (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`, `the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: Not ready past the bound

- **WHEN** the unit test `a_prompt_herdr_reads_not_ready_past_the_start_bound_is_refused_in_its_words` hands `go` off by the watched send and by the send to herdr's recorded answers, which answer every `agent prompt` `agent_not_ready`, with the start's bound cut to 10 milliseconds
- **THEN** each is refused, its words herdr's refusal in herdr's words and the bound, `10ms`

#### Scenario: The agent ends while not ready

- **WHEN** the unit test `a_prompt_to_an_agent_that_ended_while_not_ready_is_refused_naming_it` hands `go` off by the watched send to herdr's recorded answers, which answer the prompt `agent_not_ready` and then find neither the pane nor the agent
- **THEN** it is refused in herdr's words, naming that the agent has since ended, with the prompt made once

#### Scenario: A stage not ready past the bound

- **WHEN** the unit test `a_stage_whose_prompt_herdr_reads_not_ready_past_the_start_bound_is_never_begun` settles the same stage with herdr's recorded answers answering every `agent prompt` `agent_not_ready`, and the start's bound cut to 10 milliseconds
- **THEN** code is never begun, its failure naming herdr's refusal in herdr's words, and nothing is typed

### Requirement: herdr's send reads a prompt it does not answer as unknown

herdr's send SHALL answer unknown, in words naming the bound, where herdr gave its `agent prompt` no answer within its bound, as herdr may have typed the prompt; its watched send SHALL answer the turn not seen in those words. Neither SHALL make the prompt again for that answer (`the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`, `flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: A prompt herdr does not answer

- **WHEN** the unit test `a_prompt_herdr_does_not_answer_within_its_bound_is_unknown_naming_it` hands `go` off by the send, and then by the watched send, to herdr's recorded answers, which give `agent prompt` no answer within its bound
- **THEN** the send answers unknown naming 10 seconds and the watched send the turn not seen naming 70, each with the prompt made once

### Requirement: herdr refuses a hand-off that ends before its prompt

herdr's send SHALL refuse, in its words, a hand-off that ends before its prompt: its pane not found, its held input's clearing refused or not answered within its bound, or herdr not run for its prompt, as nothing of the prompt was typed (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: A hand-off that ends before its prompt

- **WHEN** the unit test `a_hand_off_that_ends_before_its_prompt_is_refused` sends `go` to herdr's recorded answers, which give the clearing no answer within its bound, and then to answers whose `agent prompt` herdr could not be run for
- **THEN** each send is refused in its words, the first with no prompt made

### Requirement: Rex hands a text over as one paste where its program takes pastes

Where the block's `modes` read bracketed paste on, the Rex profile's send and send_to SHALL hand the text over as one paste, whatever its length: by `send`, the paste's start, the text and the paste's end, in pieces as Rex's send cuts a text, each bracket whole. The text SHALL go as Rex's paste writes it, a space for each control that Rex's paste spaces. Where Rex refuses a piece after the first, the profile SHALL write the paste's end alone (`a-terminal-hands-an-agent-its-prompt-as-one-paste`).

#### Scenario: A prompt past one read

- **WHEN** the tools test `a_prompt_past_one_read_reaches_an_agent_that_takes_pastes_as_one_paste` sends a prompt of about 4,000 bytes, line feeds among them, to a stand-in under the pinned Rex that turned bracketed paste on
- **THEN** the stand-in takes the prompt as one paste, whole and in order, and as one prompt

#### Scenario: A prompt past what one request holds

- **WHEN** the tools test `a_prompt_past_sixty_thousand_bytes_reaches_an_agent_that_takes_pastes_as_one_paste` sends a prompt of 150,000 bytes, tags, ampersands, quotes, non-ASCII and line feeds among them, to a stand-in under the pinned Rex that turned bracketed paste on
- **THEN** the stand-in takes the prompt as one paste, whole and in order, and as one prompt

#### Scenario: The calls of a paste

- **WHEN** the unit test `a_prompt_goes_as_one_paste_where_the_program_takes_pastes` sends a prompt of 4,200 bytes to a waiting agent whose recorded `modes` read bracketed paste on, then `go` to one whose `modes` read it off
- **THEN** the first is the block's state, its `modes`, `send-key ctrl+c`, one `send` of the whole prompt between the paste's start and end, and `send-key enter`; the second types `go` by `send`

#### Scenario: A text past what one request holds

- **WHEN** the same unit test sends a prompt of 150,000 bytes, escapes, ctrl+c, tags and ampersands among them, to the agent whose `modes` read bracketed paste on
- **THEN** three `send` calls or more carry it, each within a request, the paste's start whole in the first and its end whole in the last, and together they are the paste's start, the prompt with its escapes and ctrl+c as spaces, and the paste's end

#### Scenario: A piece refused inside a paste

- **WHEN** the same unit test has Rex refuse the second piece of the 150,000-byte paste, then its first
- **THEN** the first send is refused in Rex's words, its pieces the first, the refused one and the paste's end alone; the second is refused at its first piece, and nothing follows that piece

#### Scenario: Rex's paste and flume's write the same

- **WHEN** the tools test `flumes_paste_writes_each_control_as_rexs_own_paste_writes_it` pastes every control by Rex's own `block.event` into a program of the pinned Rex that turned bracketed paste on
- **THEN** the program reads the paste's start, the text as flume's paste writes it, and the paste's end

### Requirement: herdr starts a program in its hold

Where an agent's command carries hold words, the herdr profile SHALL link the kind's name to the hold's program in a second folder of the start's own, which leads the pane's `PATH`. Its agent start SHALL pass the hold's other words, then `/usr/bin/env` with the agent's `PATH`, then the start's own link of the kind's name, then the words that follow that name in a start with no hold. The pane's foreground SHALL then run the program (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A program started in its hold

- **WHEN** the tools test `herdr_starts_a_program_in_its_hold` opens a command of the kind `amp` whose hold's words are a scratch script that writes its process id and its arguments and then execs what follows them, under the pinned herdr
- **THEN** the kind's link in the hold's folder leads to the script, the script is given `/usr/bin/env`, the agent's `PATH`, the start's link and the command's arguments, the program the settings name runs in the script's process, and the open is taken

### Requirement: herdr runs a command in its hold

The herdr profile's line for a run SHALL give the run's hold words, then its program and its arguments, each word quoted whole, so the shell reads none of it (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A run's line led by its hold

- **WHEN** the unit test `a_runs_line_leads_with_its_holds_words` builds herdr's run line for a command whose hold's words are `/usr/bin/systemd-run --user --scope --` and whose program is `/bin/sh` with a script's path
- **THEN** the line holds the hold's words, then `/bin/sh`, then the path, each quoted whole

### Requirement: Rex starts a program in its hold

The Rex profile's start script SHALL exec `/usr/bin/env -i` with its variables, then the command's hold words, then the link or the run's program, then the arguments, so the hold's program runs in the block's own process and becomes the program (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A start script led by its hold

- **WHEN** the unit test `the_start_script_runs_the_program_in_its_hold` writes the start script of a command whose hold's words are `/usr/bin/systemd-run --user --scope --`
- **THEN** the script execs `/usr/bin/env -i` with its variables, then those words, then the link and the arguments, each quoted whole

### Requirement: The printed command prints the hold's words first

The printed-command profile's line SHALL give the command's hold words before the launcher's words and the program, for an agent's command and a run's alike (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A line led by its hold

- **WHEN** the profile test `the_printed_command_prints_the_holds_words_first` opens a command of `amp` whose hold's words are `/usr/bin/systemd-run --user --scope --`, naming the launcher `/opt/flume/bin/flume` with `ack launched --`, and runs a run's words under the same hold
- **THEN** the agent's line runs `/usr/bin/systemd-run --user --scope -- /opt/flume/bin/flume ack launched -- amp` in the place, and the run's line runs the hold's words before the run's program

### Requirement: herdr runs a held program under the PATH of a start with no hold

The herdr profile SHALL give a held start's program the `PATH` of a start with no hold: the start's own folder, whose link of the kind's name leads to the program or to flume's launcher, then the command's `PATH`. So the first of the kind's name on the program's `PATH` is the program that the start's record names (`a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`).

#### Scenario: A held program's PATH

- **WHEN** the tools test `herdr_starts_a_program_in_its_hold` reads the `PATH` that the stand-in program kept
- **THEN** the `PATH` is the start's folder, then the command's `PATH`, the kind's link in the start's folder leads to the program, and the first `amp` on the `PATH` is the program

### Requirement: herdr types only into flume's pane shell

The herdr profile's pane shell SHALL mark its start in the start's own folder before it runs the shell. Where the pane shows its first output and there is no mark, herdr ran a shell of its own choosing. The profile SHALL then close the pane and refuse the open or the run, typing nothing. Its words SHALL name `[terminal] shell_mode = "login"` and `herdr server reload-config` (`a-zsh-pane-shell-starts-as-sh-so-no-global-zshenv-sets-its-path`).

#### Scenario: A shell herdr chose that asks a question as it starts

- **WHEN** the tools test `a_shell_herdr_chose_is_refused_with_nothing_typed` opens an agent, and then a run, on a herdr server in herdr's non-login mode whose own `SHELL` asks a question as it starts and takes one key
- **THEN** each is refused in words naming `shell_mode = "login"` and `herdr server reload-config`, the shell took no key, and no pane of the start is kept

#### Scenario: The same server in herdr's login mode

- **WHEN** the same test opens an agent on a server whose own `SHELL` is that shell, in herdr's login mode
- **THEN** the agent opens and comes up waiting

#### Scenario: A refusal over herdr's answers

- **WHEN** the unit test `a_pane_herdr_ran_its_own_shell_in_is_refused` opens an agent and a run where herdr answers every call but runs no shell of flume's, and `pane process-info` names `/bin/zsh`
- **THEN** each is refused naming `/bin/zsh`, `shell_mode = "login"` and `herdr server reload-config`, no `agent start` and no `pane run` is called, and each pane is closed

### Requirement: herdr's watch is its agent's process exit

The herdr profile's open SHALL keep in its record the process it checked running the agent's program, by id and start time, before it answers opened, and the watch SHALL arm the operating system's exit notice, kqueue on macOS and a pidfd on Linux, on that process alone. A process gone, or one of that id started at another time, SHALL be heard gone at once, so neither a reused id nor a program run again, herdr's restore among them, is watched (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: An agent's program exits

- **WHEN** the tools test `herdrs_watch_hears_its_agents_exit` opens an agent of the kind `amp` under the pinned herdr, arms its watch, and ends its program in its pane
- **THEN** the watch answers nothing while the program runs, and within a second of its end calls its wake and answers it ended

#### Scenario: The open keeps the agent's process

- **WHEN** the tools test `herdrs_open_keeps_its_agents_process` opens an agent of the kind `amp` under the pinned herdr and reads its record before any watch is armed
- **THEN** the record holds the id and the start time of the process that runs the agent's program in its pane

#### Scenario: A program run again in the agent's pane

- **WHEN** the tools test `herdrs_watch_never_takes_a_process_its_open_did_not_keep` opens an agent of the kind `amp` under the pinned herdr, ends its program, runs the same program again in its pane, and then arms its watch
- **THEN** the watch answers gone at once, and the record still holds the process its open kept

#### Scenario: A process of another start time

- **WHEN** the unit test `an_exit_notice_on_another_start_time_is_gone` arms an exit notice on the id of a process that runs, naming a start time other than its own
- **THEN** the notice answers gone at once, and arms nothing

#### Scenario: A process that ended before its notice

- **WHEN** the unit test `an_exit_notice_on_an_ended_process_is_gone` arms an exit notice on a child process that has ended and been reaped
- **THEN** the notice answers gone at once

#### Scenario: A notice that no file is left for

- **WHEN** the unit test `a_notice_that_no_file_is_left_for_is_lost` arms an exit notice on a process that runs, where its own process may open no more files
- **THEN** the notice answers that its sender is out of reach, never gone, and one armed once files are free is armed

### Requirement: herdr's watch hears its pane where it reads no process

Where the herdr profile's record of an agent keeps no process, as after an open that read no start time, its watch SHALL be herdr 0.9.5's `pane.exited` and `pane.closed` for the agent's pane, by one subscription to each server's socket, reading and keeping no process; a pane gone when armed SHALL be heard gone, and a subscription that does not answer within its bound or ends, its sender out of reach (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: A pane closed

- **WHEN** the tools test `herdrs_watch_hears_its_pane_where_it_reads_no_process` opens an agent under the pinned herdr, writes its record with no program, arms its watch, and closes its pane
- **THEN** the watch calls its wake and answers the agent ended

#### Scenario: A pane already gone

- **WHEN** the same test arms a watch on that agent's record again once its pane is gone
- **THEN** the watch answers gone at once

### Requirement: Rex's watch is its block's exit from its server

The Rex profile SHALL arm an agent's watch by reading its block's `process`: not found or no server at its socket gone, and `last_exit` set its code, at once; else by `rex wait` on the block, naming its server with the caller's `REX_*` stripped and its connection bounded, whose payload, the block's `child_exited`, gives the exit code. A wait ending with no payload, or a call past its bound, SHALL leave its sender out of reach (`rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is`).

#### Scenario: A block's exit code

- **WHEN** the tools test `rexs_watch_hears_its_blocks_exit_code` opens an agent under the pinned Rex, arms its watch, and its program exits with code 7
- **THEN** the watch calls its wake and answers the exit with code 7

#### Scenario: A block that exited before its watch

- **WHEN** the tools test `rexs_watch_on_an_exited_block_hears_its_code_at_once` arms a watch on an agent whose program already exited with code 2
- **THEN** the watch answers the exit with code 2 at its first answer, and no wait runs

#### Scenario: A server that does not answer

- **WHEN** the tools test `rexs_watch_is_out_of_reach_while_its_server_does_not_answer` stops an agent's server so it answers nothing, and arms the agent's watch
- **THEN** within its bound the watch answers its sender out of reach, naming the bound

### Requirement: Rex's watch ends its wait only while the wait runs

Dropping a Rex watch SHALL end a `rex wait` that still runs, with its process group, and SHALL signal nothing once the wait has been reaped, since its group's id may then be another process's (`rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is`).

#### Scenario: A watch dropped after its wait ended

- **WHEN** the unit test `a_rex_watch_signals_its_waits_group_only_while_its_wait_is_unreaped` arms a watch over a stand-in `rex wait` that prints its payload and exits, then one over a stand-in that runs on, and drops each
- **THEN** the first answers the exit with its code, its wait reaped before the drop, which signals nothing, and the drop of the second ends its wait's group

### Requirement: Each watch reaches only its own machine

Each terminal profile's watch SHALL reach only the terminal's server on flume host's own machine, by its local socket: no herdr call SHALL name `--remote` or `--machine`, and the Rex profile SHALL leave out of reach, naming it, a block whose record names a server by an address that is no local socket, so no exit crosses machines (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: A Rex record naming another machine

- **WHEN** the unit test `a_rex_watch_on_another_machines_server_is_out_of_reach` arms a watch on a record whose socket is `tcp://host:7777`
- **THEN** the watch answers its sender out of reach, naming that address, and runs no Rex command

#### Scenario: herdr's calls

- **WHEN** the unit test `no_herdr_call_names_another_machine` builds each call the herdr profile makes, its watch's subscription among them
- **THEN** none names `--remote` or `--machine`, and each names the recorded server's local socket

### Requirement: The printed command runs its agent under flume's lease

The printed-command profile SHALL lead each line it prints with flume's lease, `<flume> ack leased --`, before the hold's and the launcher's words, and SHALL arm a start's watch on the lease that this keeps in the place's own folder: gone for an identity it never printed, no sender before the first renewal, the exit with its code once the lease ends, lapsed once its time passes unrenewed, and nothing otherwise, calling its wake at the lapse (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: The lease's answers

- **WHEN** the profile test `the_printed_commands_watch_reads_its_lease` arms a watch on a start with no lease, then writes its lease renewed, then lets its time pass on the clock it is given, and arms another on a lease ended with code 0
- **THEN** the first answers no sender, then nothing, then lapsed, its wake called once at the lapse, and the second the exit with code 0

### Requirement: herdr's kept names what its tidies recorded

The herdr profile's tidy SHALL record each tab and each workspace it
keeps with what holds it, and drop a workspace's words where it finds a
live place's tab there. A tab a tidy kept SHALL count as no live place's.
`kept` SHALL name each tab so recorded, and each workspace so recorded
that no live place's tab is recorded in, from the records alone, asking
herdr nothing (138; `an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: kept asks herdr nothing

- **WHEN** the unit test `herdrs_kept_reads_its_records_and_asks_herdr_nothing` records, over a stand-in herdr that logs each call, one workspace a tidy kept for a person's pane, one recorded with no tidy's words, and one a tidy kept in which a live place's tab is now recorded, and asks `kept`
- **THEN** `kept` names the first with the person's pane and neither other, and the stand-in logs no call (138)

#### Scenario: One status of 60 workspaces on each of two servers

- **WHEN** the unit test `one_status_names_what_tidies_kept_of_60_workspaces_and_lists_nothing` records 60 workspaces on each of two servers, one on each kept by a tidy for a person's pane, and asks status over a stand-in herdr that logs each call
- **THEN** status names the two with the person's panes, and the stand-in logs no `tab list` and no `pane list` (138)

### Requirement: The record of a tab that herdr's tidy kept goes with the tab

The record of a tab that a tidy kept SHALL go once a later tidy finds
that herdr no longer lists the tab, or once herdr answers its workspace
gone (138; `an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: A tab a person's pane holds

- **WHEN** the unit test `a_tab_a_persons_pane_holds_is_named_until_herdr_lists_it_no_more` tidies a place, over a stand-in herdr that logs each call and lists a person's pane in the place's own tab, and asks `kept`, and then has herdr list that tab no more and tidies another place on the base
- **THEN** the tidy closes nothing, and `kept` names the tab and its workspace, each with the person's pane, with no call; after the second tidy it names that tab no more (138)

### Requirement: herdr's tidy closes no workspace whose panes it cannot read

The herdr profile's tidy SHALL close no workspace whose panes herdr gives
no answer for, and SHALL name it kept (138;
`when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there`).

#### Scenario: Panes herdr gives no answer for

- **WHEN** the unit test `a_workspace_whose_panes_are_unread_is_not_closed` tidies a place over a stand-in herdr that lists the workspace's tabs and refuses its panes
- **THEN** the tidy names the workspace kept, with herdr's words, and closes nothing (138)

### Requirement: Rex's kept names what its tidies recorded

The Rex profile's tidy SHALL record each window and Rex session it keeps
with what holds it. `kept` SHALL name each window a tidy kept, and each
Rex session so recorded in which no live place's window is recorded,
from the records alone, asking Rex nothing. A kept window's record SHALL
go once a tidy finds its Rex session no longer lists the window, or once
Rex answers that Rex session gone (138;
`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: kept asks Rex nothing

- **WHEN** the unit test `rexs_kept_reads_its_records_and_asks_rex_nothing` records, over a stand-in Rex that logs each call, one window and one Rex session a tidy kept for a person's block, and one Rex session in which a live place's window is now recorded, and asks `kept`
- **THEN** `kept` names the window and the first Rex session with the person's block and not the other, and the stand-in logs no call (138)

#### Scenario: A window a person's block held

- **WHEN** the unit test `a_window_a_tidy_kept_is_named_until_rex_lists_it_no_more` records two windows a tidy kept in the base's Rex session, over a stand-in Rex that lists one of them, tidies another place on the base, and asks `kept`
- **THEN** `kept` names the window still listed and not the other (138)

### Requirement: herdr's open answers unanswered where herdr gave no answer

The herdr profile's open and run SHALL answer unanswered, naming the call and its bound, where herdr gave any call of it no answer within its bound, and SHALL then ask herdr nothing more, close nothing and keep its record of the start. A call that never ran before herdr was asked to make anything SHALL stay a refusal (`the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: Each call of an open that goes unanswered

- **WHEN** the unit test `an_open_herdr_does_not_answer_is_unanswered_and_keeps_its_record` opens over herdr's recorded answers that give in turn `workspace create`, `tab create`, `pane split` and `agent start` no answer, and runs a command over answers that give its `tab create` none
- **THEN** each open, and the run, answers unanswered naming that call and its bound, no call follows it, and the start's record stands

#### Scenario: herdr could not be run

- **WHEN** the unit test `an_open_that_never_ran_herdr_is_refused` opens where no herdr program can be run
- **THEN** the open answers refused in those words, and no record stands

### Requirement: herdr's record of an unanswered open names the start

The record that the herdr profile writes before it asks herdr to make anything SHALL name the start's identity, its server, its place, a digest of its secret and, once known, its pane. It SHALL hold no secret. It SHALL outlive flume host, and SHALL go only once the start is closed or herdr has answered that nothing of it runs (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: A record read by another flume host

- **WHEN** the unit test `an_unanswered_opens_record_is_found_by_another_profile` leaves a `workspace create` unanswered, makes the profile again over the same records, and has herdr list the workspace's pane
- **THEN** the second profile finds the pane under the start's identity, and no record's text holds the secret

### Requirement: herdr finds what an unanswered open left

For a start whose open went unanswered, the herdr profile SHALL look by its recorded pane, then by its agent's herdr name, then for a pane of its server whose process carries the start's secret. It SHALL record the pane it finds, with its tab and its workspace, so the place's tidy closes them, and SHALL take no pane by its label or its folder alone (`when-a-place-goes-what-the-terminal-made-for-it-goes-and-nothing-a-person-put-there`).

#### Scenario: A workspace that came up late

- **WHEN** the unit test `a_workspace_that_came_up_late_is_found_by_its_starts_secret` leaves a `workspace create` unanswered, then has herdr list two panes in workspaces of the base's label, one of a stand-in process that carries the start's secret and one of a process that does not
- **THEN** the state reads stopped and the watch hears no exit, the first pane, its tab and its workspace are recorded, the close closes that pane alone, and the next open in the base makes no second workspace

#### Scenario: An agent that started late

- **WHEN** the unit test `an_agent_that_started_late_is_found_by_its_name` leaves an `agent start` unanswered, then has herdr answer `agent get` with the agent working
- **THEN** the state reads working, and the close closes its pane

#### Scenario: The pinned herdr answers late

- **WHEN** the tools test `herdr_finds_what_an_unanswered_open_left` freezes the pinned herdr's server while an agent is opened with a short bound, and lets it run again once the open has answered
- **THEN** the open answers unanswered, the profile finds what came up under the start's identity, its close ends it, and herdr then lists no pane that carries the start's secret

### Requirement: herdr tells a pane whose environment the system hides by its shell's mark

flume's pane shell SHALL write its process id into the start's own folder before it does anything else. Where the system hides the environment of a pane's process, the herdr profile SHALL take the pane as the start's only where that file names the process, or one it runs. It SHALL never take a pane whose process began before the open was asked (`the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

#### Scenario: A pane whose shell's environment the system hides

- **WHEN** the unit test `a_shell_whose_environment_is_hidden_is_told_by_its_mark` leaves a `workspace create` unanswered, then has herdr list a pane whose process is a `/bin/sh` that named itself in the start's own folder
- **THEN** the watch hears no exit, and that pane is recorded as the start's

### Requirement: herdr answers nothing left only on two reads a bound apart

The herdr profile SHALL hear a start whose open went unanswered gone only where two answered reads find nothing of it, the second begun at least one call's bound after the first, or where no server listens at its socket. An unanswered read, or a pane in a workspace of the base's label whose process it cannot read, SHALL leave the start's watch out of reach (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: Nothing found, then nothing again

- **WHEN** the unit test `nothing_left_is_heard_only_on_two_reads_a_bound_apart` arms the watch of an unanswered start over answers that list no pane of it, again at once, and again a bound later
- **THEN** the first two watches are out of reach, and the third hears the start gone and its record goes

#### Scenario: A pane that comes up between the reads

- **WHEN** the same test has the pane listed at the read a bound later
- **THEN** the watch hears no exit, and the start is found in that pane

#### Scenario: A read with no answer

- **WHEN** the unit test `an_unread_pane_or_an_unanswered_read_is_never_nothing_left` gives `pane list` no answer, and then lists a pane of the base's workspace whose process cannot be read
- **THEN** the watch is out of reach each time, naming why, and the record stands

### Requirement: Rex's open answers unanswered where Rex gave no answer

The Rex profile's open and run SHALL answer unanswered, naming the call and its bound, where Rex gave any call of it no answer within its bound, and SHALL then ask Rex nothing more, close nothing and keep the start's record, which holds a digest of its secret and never the secret. A call that never ran before Rex was asked to make anything SHALL stay a refusal (`rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is`).

#### Scenario: Each call of a Rex open that goes unanswered

- **WHEN** the unit test `an_open_rex_does_not_answer_is_unanswered_and_keeps_its_record` opens over Rex's recorded answers that give in turn `session.create`, `session.new_window` and `session.new_split` no answer, and runs a command over answers that give its `session.new_window` none
- **THEN** each open, and the run, answers unanswered naming that call and its bound, no call follows it, and the start's record stands

#### Scenario: Rex could not be run

- **WHEN** the unit test `an_open_that_never_ran_rex_is_refused` opens where no Rex program can be run
- **THEN** the open answers refused in those words, and no record stands

### Requirement: Rex finds what an unanswered open left

For a start whose open went unanswered, the Rex profile SHALL look in each Rex session of its server for the block labelled the start's Rex name, and SHALL refuse one whose child it reads without the start's secret. It SHALL record the block with its window and its Rex session, and SHALL hear the start gone only where two answered reads a call's bound apart find none, or no server listens at its socket (`rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is`).

#### Scenario: A block that came up late

- **WHEN** the unit test `a_block_that_came_up_late_is_found_by_its_label` leaves a `session.create` unanswered, then has Rex list a session whose block carries the start's Rex name
- **THEN** the state reads the block's program, the block, its window and its Rex session are recorded, and the close ends that block

#### Scenario: No block of the start

- **WHEN** the unit test `rex_hears_nothing_left_only_on_two_reads_a_bound_apart` arms the watch over answers with no such block, again at once, and again a bound later
- **THEN** the first two watches are out of reach, and the third hears the start gone and its record goes

### Requirement: herdr's send to a session reads a line it does not answer as unknown

herdr's send to a recipient's session SHALL answer unknown, in words naming the bound, where herdr gave its `agent prompt` no answer within its bound, as herdr may have typed the line, and SHALL not make the prompt again. A clearing of held input refused or not answered, and a prompt that herdr refused or could not be run for, SHALL be a refusal (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: A line herdr does not answer

- **WHEN** the unit test `a_line_herdr_does_not_answer_for_a_session_is_unknown_and_its_clearing_a_refusal` sends `go` to a waiting session over herdr's recorded answers that give the prompt no answer, then its clearing none, then refuse the prompt, and then cannot be run for it
- **THEN** the first is unknown naming 10 seconds with the prompt made once, and each other is refused in its words, the second with no prompt made

### Requirement: Rex's send to a session reads a line it does not answer as unknown

Rex's send to a recipient's session SHALL answer unknown, in words naming the call, where Rex gave a call that types the text, or the Enter after it, no answer within its bound, as the line may stand in the block, and SHALL type nothing after that call but the end of a paste begun. A call before the text that Rex refused or did not answer, a refusal, and a call that Rex could not be run for SHALL be a refusal (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: A line Rex does not answer

- **WHEN** the unit test `a_line_rex_does_not_answer_for_a_session_is_unknown_and_its_clearing_a_refusal` sends `go` to a waiting session, with bracketed paste on and then off, over Rex's recorded answers that give in turn the text, the Enter and the clearing no answer, and then cannot be run for the text
- **THEN** the first two are unknown in the call's words, with no Enter after the text not answered, and the last two are refused, the clearing's with no text typed

### Requirement: A terminal profile's records are events of the store of the host

What a terminal profile records of an agent, a tab, a workspace or a window SHALL be events of the store of the host, committed by `flume host` alone, and SHALL read as they were after a start. A record that the store refuses SHALL stand as it was before, and the profile SHALL say why (`a-hosts-own-bookkeeping-stays-apart-from-every-drive`).

#### Scenario: A record after a restart

- **WHEN** the unit test `a_record_reads_back_here_and_after_a_restart` writes a record and reads it through a core built anew
- **THEN** it reads as written

#### Scenario: The same record again

- **WHEN** the unit test `a_text_that_stands_is_written_no_second_time` writes a record as it stands
- **THEN** the store holds no new event

#### Scenario: A write the store refuses

- **WHEN** the unit test `a_write_that_the_store_refuses_leaves_the_record_as_it_was` writes while the store refuses
- **THEN** the record reads as before

### Requirement: herdr tidies a place in each session that it opened in

The herdr profile SHALL close a place's tab in every session it made one in when the place goes, and each of its base's workspaces once it holds no tab of a live place and no pane flume did not open (137, 138, C.5).

#### Scenario: A place whose agents opened in two sessions

- **WHEN** a place's first stage opened in flume's own session, its stream then names `work`, its next stage opens in `work`, and the place lands and is tidied
- **THEN** its tab in each session is closed, and each base's workspace it was the last place of (137, 138)

### Requirement: A terminal gives the hook that tells it its agent's state

The terminal seam SHALL give, for a program's kind and an agent's environment, the command that the program runs at its session's start to tell the terminal its state, or none where the terminal needs none. The herdr profile SHALL give the one that its integration wrote under the program's configuration home, and refuse where it is not there. Rex and the printed command SHALL give none.

#### Scenario: herdr's integration stands

- **WHEN** herdr's profile is asked for the hook of `claude` under an account whose configuration home holds `hooks/herdr-agent-state.sh`
- **THEN** it gives the command that runs that file with `session`

#### Scenario: herdr's integration is missing

- **WHEN** the account's configuration home holds no such file
- **THEN** the stage is refused in words naming herdr's hook, the file and `herdr integration install claude`, and no pane opens

#### Scenario: A terminal with no hook

- **WHEN** the printed command and Rex are asked for the hook of `claude`
- **THEN** each gives none, and the start goes on
