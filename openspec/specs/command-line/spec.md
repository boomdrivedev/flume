# command-line Specification

## Purpose
flume's commands, each answering from the one core in one JSON form or
its printed text: launch, settle, status, the caller's acts on a place,
tidy, and the commands the plugin's hooks and an agent call.

## Requirements

### Requirement: Every command answers from the one core

The binary SHALL offer `launch`, `status`, `list`, `prompt`, `message`,
`hibernate`, `resume`, `stop`, `retry`, `finish`, `drop`, `done`,
`tidy`, `settle`, `needs`, `priority` and `open`, each building the
core over the host's profiles and answering the core's answer, printed
for a person or as its JSON with `--json`, exiting non-zero on a
refusal; no command SHALL compute a stage's end, a status, a submission
or a tidy of its own (56 to 61, 186, 200, 212, 213, section 9,
core.14).

#### Scenario: The same answer through the command line and the core

- **WHEN** `flume status <place> --json` runs over a scratch repository and the core is asked the same in a test over the same state
- **THEN** the two answers are equal (S14, 60)

#### Scenario: A refusal

- **WHEN** `flume done` names a fix place
- **THEN** the JSON is a refusal naming the place and the exit is non-zero (S26, 61)

#### Scenario: The list through the command line and the core

- **WHEN** `flume list --json` runs over a scratch host and the core is asked the list in a test over the same state
- **THEN** the two answers are equal (60, 200)

### Requirement: needs takes the agent's identity and secret from its environment

`flume needs "<words>"` and `flume needs --found "<words>"` SHALL send a
stop-short that needs an answer or found work, with the identity and the
secret from `FLUME_AGENT` and `FLUME_SECRET`, refused when either is
missing or not the current start's (41, C.4).

#### Scenario: needs from outside an agent

- **WHEN** `flume needs "which design?"` runs with no `FLUME_AGENT`
- **THEN** it is refused and nothing changes

### Requirement: answered records what a person typed

`flume answered <question> --prompt <key>` SHALL record a typed answer to an open question, with the identity and the secret from `FLUME_AGENT` and `FLUME_SECRET`, refused when either is missing or not the current start's. `--prompt` SHALL be taken once for each prompt, one at least, and `--answers <file>` SHALL give the answers to a set by its parts, `-` reading standard input (`words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them`).

#### Scenario: The forms of answered

- **WHEN** the test `a_typed_answer_names_its_prompts` reads `flume answered` with one prompt, with two and a file, and with none
- **THEN** the first two are taken, and the last is a usage error

### Requirement: answered's help gives the form of the answers

`flume answered --help` SHALL give the form of the answers to a set, with answers that flume takes, and SHALL say that an accept, a send back, a drop, a plan's yes and a start are never taken there (`words-typed-to-an-agent-answer-its-question-only-once-the-agent-records-them`).

#### Scenario: The help's answers

- **WHEN** the test `answered_help_gives_answers_that_flume_takes` reads the answers that `flume answered --help` shows
- **THEN** the set that `flume needs --help` shows takes them

### Requirement: needs takes a question as a set

`flume needs --set <file>` SHALL ask a set of questions in place of the
words, the file its JSON in the form that each tool's store has, and
`--set -` SHALL read it from standard input. It SHALL be refused with
words, and with `--found`. `flume needs --help` SHALL give the form, with
a set that flume takes
(`a-question-has-one-form-in-each-store-and-on-each-page`).

#### Scenario: A set in place of the words

- **WHEN** the test `a_set_is_asked_in_place_of_words` reads `flume needs` with a set's file, with `-`, with a set and words, with a set and `--found`, and with neither
- **THEN** the first two are taken, and the others are usage errors

#### Scenario: The help's set

- **WHEN** the test `needs_help_gives_a_set_that_flume_takes` reads the set that `flume needs --help` shows
- **THEN** flume takes it as a set to ask

#### Scenario: A set from standard input

- **WHEN** the end-to-end test `a_set_asked_from_a_file_or_standard_input_takes_picks` has the agents of two fixes ask a set, one from a file of its folder and one from standard input, and a member answers each by picks
- **THEN** each question holds the set, `flume status` gives its parts in plain words, and the store's answer holds the picks and their text

### Requirement: A launch naming no base is cut from the default branch

`flume launch` with no `--base` SHALL take the repository's default
branch as its base, the remote's as the host's copy names it, recorded
by the launch's fetch where the copy names none, and SHALL be refused,
naming why and the command that records it, where the repository names
no default branch and none can be recorded (2, 20).

#### Scenario: A bare repository's HEAD on a branch never made

- **WHEN** a repository made by `git init --bare`, its `HEAD` naming `master`, a branch never made, with `origin` fetched and no `origin/HEAD` set, launches fix twice naming no base
- **THEN** each place's base is `main` and its branch is cut from `origin`'s `main`

#### Scenario: A repository made by git init and a push

- **WHEN** `flume launch` runs fix naming no base in a repository made by `git init`, its `main` pushed to `origin`, with no `origin/HEAD`
- **THEN** the place's base is `main`, its branch is cut from `origin`'s `main`, and `origin/HEAD` names `origin/main` (2, 20)

#### Scenario: A default branch that cannot be recorded

- **WHEN** `flume launch` runs fix naming no base in such a repository whose `origin` is out of reach
- **THEN** the launch is refused naming git's words and `git -C <its git directory> remote set-head origin <branch>`, and nothing is made (2, 20)

### Requirement: launch takes a stream and an intent

`flume launch` SHALL take `--stream <stream>` and `--intent <name>`, and
the launch's JSON form the same two fields, each passed to the core as
the launch's; the binary SHALL choose neither itself (7, 143, 147).

#### Scenario: A stream and an intent named

- **WHEN** `flume launch` runs with `--stream personal --intent the-surfaces` over a scratch repository on a host declaring `personal`
- **THEN** the place's status names `personal` from `launch` and the intent `the-surfaces` from `launch` (143, 147)

### Requirement: launch gives a mode by --agent

`flume launch --agent [<stage>.]mode=<mode>` SHALL give one of flume's
four for every stage or for one, and `--agent
[<stage>.]mode.<program>=<value>` one entry of a table of programs,
several building one table; a word and a table for the same stage, or
for every stage, SHALL be refused naming both, and a bare value that is
not one of the four SHALL be refused naming it (7, 162, 169, C.2).

#### Scenario: A mode and a table at the launch

- **WHEN** `flume launch --kind fix --agent mode=edits --agent code.mode.claude=auto --agent code.mode.other=ask` runs over a scratch repository
- **THEN** the launch's settings give every stage `edits` and code the table `{ claude = "auto", other = "ask" }`, each at the `launch` layer (7, 32)

#### Scenario: A word and a table for one stage

- **WHEN** `flume launch --kind fix --agent code.mode=edits --agent code.mode.claude=auto` runs
- **THEN** it is refused naming both, and nothing is launched (7, 169)

#### Scenario: A program's own value given bare

- **WHEN** `flume launch --kind fix --agent mode=auto` runs
- **THEN** it is refused naming `auto` and saying it goes under its program's name, as `--agent mode.<program>=auto`, and nothing is launched (169)

### Requirement: launch names a session by --agent

`flume launch --agent [<stage>.]session=<name>` SHALL name the session
its place's agents open in, for every stage or for one, at the
`launch` layer, and `--agent`'s help and its refusals SHALL name
`session` among the settings it gives (7, 32, 107).

#### Scenario: A session for every stage and for one

- **WHEN** `flume launch --kind change --agent session=review --agent verify.session=late` runs over a scratch repository
- **THEN** the launch's settings give every stage `review` and verify `late`, each at the `launch` layer (7, 107)

#### Scenario: The settings named in a refusal

- **WHEN** `flume launch --kind fix --agent colour=blue` runs
- **THEN** it is refused naming `colour`, and its words name `session` among the settings `--agent` gives, and nothing is launched (7, 32)

### Requirement: status --line gives each place's line

`flume status [<place>] --line` SHALL give the line of the place named, or of every place on the host, each line's full form on a line of its own for a person and the lines as JSON with `--json`, reading only what a line holds and settling nothing, whether or not a caller keeps watch (57, 60, 61, 208).

#### Scenario: One place's line under the printed command

- **WHEN** `flume status fix--one --line` runs over a scratch repository whose place's code stage was started under the printed command, no caller keeping watch
- **THEN** it prints `fix--one · fix@1 · code · run 1 · starting` alone, `--json` gives the same line in `lines`, the place's held state is at the version it was before, and no agent was started (57)

### Requirement: open names a stream or none

`flume open [<session>]` SHALL show the session of that name in its
stream's view, the default stream's own where it names none, needing no
repository, its stream's multiplexer and terminal app bound through the
resolver for that stream alone, and printing the printed window's line
on a line of its own; its help SHALL say the name is a session's, a
stream's own or one a stream names for a kind or a stage (61, 105, 186,
190, 199, C.8).

#### Scenario: open under the printed command

- **WHEN** `flume open work --json` runs on a host declaring `work` whose multiplexer is the printed command
- **THEN** the JSON is a refusal saying the printed command holds no session, and the exit is non-zero (187)

#### Scenario: open of an undeclared stream

- **WHEN** `flume open nightly` runs outside any repository on a host that declares no `nightly`
- **THEN** it is refused naming `nightly`, and the exit is non-zero (4, 186)

#### Scenario: A stream's view through the binary

- **WHEN** `flume open w` runs on a host whose multiplexer is herdr under a scratch session home, its terminal app `ghostty` over a stand-in, `[streams.w]` titled `Work Herdr`; then a fix is launched on `w` and `flume open w` runs again; then `flume open o` runs for `[streams.o]` naming the terminal app `terminal` and the title `Office Herdr`
- **THEN** the stand-in records two windows titled `Work Herdr`, each running the pinned herdr's `session attach w`, the fix's agent opens in the session `w`, and on macOS the stand-in `osascript` records `exec <herdr> session attach o` under `Office Herdr`, and elsewhere `o`'s open is refused saying Terminal.app runs only on macOS (186 to 189, S90)

#### Scenario: The printed window through the binary

- **WHEN** `flume open w` runs on the same host naming no terminal app
- **THEN** it prints the line `<herdr> session attach w` preceded by `XDG_CONFIG_HOME=<set>`, the exit is zero, and nothing is run (188, S90)

#### Scenario: Two streams under two multiplexers through the binary

- **WHEN** the host's multiplexer is herdr, `[streams.t]` names the printed command, and a fix is launched on `w` and one on `t`, and then `flume status --json` runs
- **THEN** the `w` fix's agent opens in herdr's session `w`, the `t` fix's command is printed, and status gives each agent's terminal and each stream's multiplexer with where it came from (190, S91)

#### Scenario: A design session through the binary

- **WHEN** the same host's `[streams.w.kinds.research]` gives `session = "w-design"`, a research place and a fix are launched on `w`, `flume open w-design --json` runs, then `flume open w`, each place's agent is read by `flume status --json` and the places are tidied
- **THEN** the pinned herdr lists the sessions `w-design` and `w` running, the research agent's pane on `w-design`'s server in its place's tab and the fix's on `w`'s; the open's JSON gives the stream `w`, the session `w-design` from `stream-kind` named for research and the title `w-design`, and the stand-in records a window titled `w-design` running `session attach w-design` and one titled `Work Herdr` running `session attach w`; status gives each agent's session with its origin; and after the tidies no server holds a tab or a workspace of flume's (107, 137, 138, 186, 190, 199, S106, S107)

#### Scenario: A name no stream's word gives

- **WHEN** `flume open nightly` runs over a scratch host whose `work` names `work-design` for research
- **THEN** it exits refused naming `nightly`, `work` and `work-design`, and starts no session (186, 199)

### Requirement: list needs no repository and runs no tool

`flume list` SHALL take no argument but `--all`, need no repository and ask the core's list, of every place where `--all` is given and otherwise leaving out a place that landed or was dropped, settling nothing first, running no tool but each stream's terminal's runs, writing nothing and exiting 0 (57, 63, 200; core.52).

#### Scenario: A fix under the printed command, outside any repository

- **WHEN** a fix named one is launched over a scratch repository under the printed command, its code agent not yet said started, and `flume list` then runs outside any repository with `PATH` set to an empty scratch folder
- **THEN** it exits 0 having printed the fix's line, and writes nothing (57, 200, 201)

#### Scenario: Fifty places within a second

- **WHEN** a scratch host holds fifty places in three repositories and `flume list --json` runs
- **THEN** it answers fifty places' lines within a second of its start and exits 0 (200, S108)

#### Scenario: A dropped place listed only with --all

- **WHEN** a scratch host holds the fix named one, launched under the printed command, and the fix named gone, dropped, and `flume list --json` and then `flume list --all --json` run outside any repository
- **THEN** the first gives `fix--one · code · starting` alone, the second `fix--gone · dropped` and then `fix--one · code · starting`, and each exits 0 (63, 200)

### Requirement: list prints each repository's places, then the streams

`flume list` SHALL print each repository's path on a line of its own
with its places' lines under it, then `streams` with each stream's line
under it, each line indented by two spaces, and `no places` before
`streams` where the host holds none; or the answer as JSON with
`--json` (61, 200).

#### Scenario: The person's form under the printed command

- **WHEN** `flume list` runs over the scratch host holding the fix named one, and over a scratch host holding no place
- **THEN** the first prints the repository's path, then `  fix--one · code · starting`, then `streams` and `  default · no session`; the second prints `no places`, then `streams` and `  default · no session` (200, 201)

### Requirement: list prints a place's title beside its name

`flume list` SHALL print a place's title after its name, in its line. On a terminal too narrow for the whole line it SHALL cut the title to the room there, ending it with `…`, and SHALL leave it out where fewer than 12 characters fit. It SHALL cut no other part, the name least of all. Where standard output is no terminal, the title SHALL stand whole.

#### Scenario: A title beside the name

- **WHEN** the unit test `a_listed_places_title_stands_beside_its_name_where_there_is_room` forms a titled place's line at its own width, at 10 characters less, at 19 less, and with no terminal, and a line of a place with no title
- **THEN** the title stands whole at its own width and with no terminal, is cut at 10 less and gone at 19 less, the name whole in each, and the place with no title has its line as it was

### Requirement: list's help names status for a place's every fact

`flume list --help` SHALL say the list gives a line for each place and
each stream, reading only what flume keeps, that a place that landed or
was dropped is left out unless `--all` is given, that `--all` gives
every place, and that `flume status <place>` gives a place's every fact
(63, 200; core.35).

#### Scenario: The list's help

- **WHEN** `flume list --help` runs
- **THEN** it says the list gives a line for each place and each stream, reading only what flume keeps, a place that landed or was dropped left out unless `--all` is given, names `--all` for every place, those that landed or were dropped among them, and names `flume status <place>` for a place's every fact (63, 200)

### Requirement: launch gives own settings by --agent

`flume launch --agent [<stage>.]programs.<program>.settings.<key>=<value>`
SHALL give one key of a program's own settings for every stage or for
one, its value read as JSON where it parses and as the text written
otherwise, several building one entry; one key given twice for the
same stage SHALL be refused naming it, and `programs` SHALL be named
among the settings in every refusal (7, 195, C.2).

#### Scenario: Own settings at the launch

- **WHEN** `flume launch --kind fix --agent 'programs.claude.settings.statusLine={"type":"command","command":"line"}' --agent code.programs.claude.settings.tui=fullscreen` runs over a scratch repository
- **THEN** the launch's settings give every stage `statusLine` the table and code `tui` the string `fullscreen`, each at the `launch` layer (7, 32, 195)

#### Scenario: A key given twice

- **WHEN** `flume launch --kind fix --agent programs.claude.settings.tui=fullscreen --agent programs.claude.settings.tui=default` runs
- **THEN** it is refused naming `programs.claude.settings.tui`, and nothing is launched (7)

### Requirement: launch names a settings file by --agent

`flume launch --agent [<stage>.]programs.<program>.file=<path>` SHALL
name a program's settings file for every stage or for one, made
absolute against the command's working directory and read at the
launch (7, 21, 195, C.2).

#### Scenario: A file at the launch

- **WHEN** `flume launch --kind fix --agent programs.claude.file=claude.json` runs in a scratch directory holding `claude.json`, which gives `tui = "fullscreen"`
- **THEN** the launch's settings name the file by its absolute path with `tui` as read at the launch, at the `launch` layer (7, 21, 195)

### Requirement: needs' help says what a found is

`flume needs --help` SHALL say that `--found` is for work a stage before
the agent's own must do again (41, C.4).

#### Scenario: needs' help

- **WHEN** `flume needs --help` runs
- **THEN** its words for `--found` name work a stage before its own must do again, and none says "cannot deliver past"

### Requirement: launch gives an effort by --agent

`flume launch --agent [<stage>.]effort=<word>` SHALL give the effort for
every stage or for one, at the `launch` layer, kept as written, and
`--agent`'s help and its refusals SHALL name `effort` among the
settings it gives (7, 32, 197).

#### Scenario: An effort for every stage and for one

- **WHEN** `flume launch --kind change --agent effort=high --agent verify.effort=max` runs over a scratch repository
- **THEN** the launch's settings give every stage `high` and verify `max`, each at the `launch` layer (7, 197)

#### Scenario: The settings named in a refusal

- **WHEN** `flume launch --kind fix --agent colour=blue` runs
- **THEN** it is refused naming `colour`, and its words name `effort` among the settings `--agent` gives, and nothing is launched (7, 32)

### Requirement: launch gives keep_open by --agent

`flume launch --agent [<stage>.]keep_open=<time>` SHALL give the
setting in the forms `--stall-after` takes, `<n>`, `<n>s`, `<n>m` or
`<n>h`, and SHALL refuse a value of any other form, naming the field
and the forms (7, 32, 198).

#### Scenario: A stage's time

- **WHEN** a caller launches with `--agent code.keep_open=15m`
- **THEN** the launch's settings give code `keep_open` `15m` (7, 32)

#### Scenario: A time in another form

- **WHEN** a caller launches with `--agent keep_open=soon`
- **THEN** the launch is refused naming `keep_open` and the forms it takes, and nothing is made (7)

#### Scenario: A program's time

- **WHEN** a caller launches with `--agent keep_open.claude=1h`
- **THEN** the launch is refused naming `keep_open` and that it is one time for every program, and nothing is made (7, 198)

### Requirement: settle --every keeps the host's watch

`flume settle --every <bound>` SHALL settle the places on the host
where something is pending, recording first the host's watch with its
bound and the command running it, and when its settle ended once it
has, the bound a duration as `flume wait --timeout` takes it; it SHALL
be refused, naming why, beside a place's name or with a bound that is
not a positive duration (61, 119, 208, 225).

#### Scenario: A watch over a scratch repository

- **WHEN** `flume settle --every 2m` runs on a scratch host holding one submitted place, and `flume status --json` runs after it
- **THEN** the settle stepped the place's base once, and status gives the host's `watch` with a bound of 120 seconds, `watch_settled` when the settle began and `watch_ended` when it ended (56, 208, 225)

#### Scenario: A watch with a place named

- **WHEN** `flume settle fix--one --every 2m` runs
- **THEN** it is refused naming `--every` and the place, nothing is settled, and no watch is recorded (208)

### Requirement: wake names an address of a stream

`flume wake <address>`'s help and its refusal of a name of another form
SHALL give the address as `<stream>/<role>` (61, 132; core.35).

#### Scenario: The help

- **WHEN** `flume wake --help` runs
- **THEN** it names the address `<stream>/<role>`, and the word partition nowhere

### Requirement: inbox takes a place

`flume inbox` SHALL take a place, named as `flume status` names one,
beside `--recipient`, `--confirm`, `--after <number>` and `--drive
<drive>`, refusing `--after` beside a place or `--confirm`, or with no
`--drive` where the host serves more than one drive. Its help SHALL say
that an inbox naming a place collects its ends alone, that an end stays
owed until confirmed, and that `--after` reads past a reader's position
in a drive's store. `flume launch` SHALL take no `--caller` (7, 43, 61).

#### Scenario: A reader's place collected

- **WHEN** `flume launch --recipient boomdrive --recipient ops` runs over a scratch repository, the place is dropped, `flume inbox <the place> --recipient boomdrive --json` runs, then `flume inbox <the place> --recipient boomdrive --confirm --json`
- **THEN** status gave the recipients `boomdrive` and `ops` before the drop; the first inbox gives the end `over/dropped` among the place's ends, each handed to `boomdrive` by the inbox and owed to it; the second gives them again, `boomdrive`'s position moved to the last one's number; and a third gives nothing (7, 43, 52)

#### Scenario: The helps

- **WHEN** `flume launch --help` and `flume inbox --help` run, and `flume launch` runs with `--caller boomdrive`
- **THEN** the first names no `--caller`, the second names the place it may be given, `--confirm` and `--after`, and the launch is refused naming the argument, nothing made

#### Scenario: A read after a position through the binary

- **WHEN** the managed layer names `runner` a reader with storage of its own, a fix launched with `--recipient runner` over a scratch repository is dropped, and `flume inbox --recipient runner --after 0 --json` runs twice on the host, which serves `local` alone
- **THEN** each answer gives the end `over/dropped` with its number in `local`'s store and the last number read, and exits 0, and status gives no hand-over to `runner`

#### Scenario: --after refused beside a place or --confirm

- **WHEN** `flume inbox <a place> --after 0` runs, and `flume inbox --after 0 --confirm` runs
- **THEN** each is refused naming `--after`, exits non-zero and hands nothing over; and over the fakes, on a host that serves `local` and an attached drive, `flume inbox --recipient runner --after 0` is refused naming `--drive` and each drive

### Requirement: confirm, and wait --confirm

`flume confirm <KEY>...` SHALL confirm each delivery key as the
recipient it names by `--recipient`, else as `flume inbox`'s default,
answering in the JSON form each key with whether it moved the
recipient's position, and the position after the call with when it
moved there, and exiting non-zero on a refusal; `flume wait` SHALL take
`--confirm`. Each help SHALL say that a hand-over delivers nothing, and
that a confirm delivers each delivery up to the key's (43, 61; core.35).

#### Scenario: A key confirmed through the binary

- **WHEN** a fix launched with `--recipient boomdrive` over a scratch repository is dropped, `flume inbox <the place> --recipient boomdrive --json` gives its end's delivery key, and `flume confirm <the key> --recipient boomdrive --json` runs twice
- **THEN** the first answer gives the key moving `boomdrive`'s position to its number, with when, and exits 0; the second gives the key at the position, writing nothing, with the position and when it moved there; and the next `flume inbox` gives nothing

#### Scenario: A key refused through the binary

- **WHEN** `flume confirm no/such/key --recipient boomdrive --json` runs
- **THEN** it is refused naming the key, in the JSON form, and exits non-zero

#### Scenario: The helps of confirm and wait

- **WHEN** `flume confirm --help` and `flume wait --help` run
- **THEN** the first names the keys and `--recipient`, the second names `--confirm`, and each says a hand-over delivers nothing and a confirm delivers each delivery up to the key's

### Requirement: tell is message's alias

`flume tell <place> <words>`, with any flag `flume message` takes, SHALL
run as `flume message` and answer as it does; `flume --help` SHALL list
`message` and not `tell` (53; record 0069).

#### Scenario: A caller not yet moved

- **WHEN** `flume tell change--x "go on" --json` runs against the fakes, the place's agent waiting
- **THEN** the message waits at the place's agent's address, the answer is the one `flume message change--x "go on" --json` gives, its `act` `message`, and `flume --help` names `message` alone

### Requirement: message to an address answers with its key

`flume message <stream>/<role> "<words>"` SHALL answer, in the JSON form
and the person's, the delivery's key, the address and what the act
found of the address: its run woken, live or waiting for room, its
standing agent, carried, or its notice posted (53, 61, 214).

#### Scenario: Through the binary

- **WHEN** `flume message east/planner "look at the nightly job" --json` runs against the fakes, the address's run live and working
- **THEN** the JSON gives the key `message/east/planner/<token>`, the address `east/planner` and its run live, and the exit is 0

### Requirement: hibernate and resume name a place

`flume hibernate <place> [--force]` SHALL ask the core to hibernate the
place's current stage, forced only with `--force`, and `flume resume
<place>` SHALL ask it to resume the place's hibernating stage with no
words, each place named as every command names one (31, 47, 212, 213).

#### Scenario: A hibernate refused through the command line

- **WHEN** `flume hibernate <place> --json` names a fix place on a scratch host
- **THEN** the JSON is a refusal naming the place and that its kind does not hibernate its stage, and the exit is non-zero (61, 212)

#### Scenario: A resume of nothing hibernating through the command line

- **WHEN** `flume resume <place> --json` names a place with no hibernating stage on a scratch host
- **THEN** the JSON is a refusal naming the place, and the exit is non-zero (61, 213)

### Requirement: launch gives hibernate_after by --agent

`flume launch --agent [<stage>.]hibernate_after=<time>` SHALL give the
setting in the forms `keep_open` takes, `<n>`, `<n>s`, `<n>m` or
`<n>h`, and SHALL refuse a value of any other form, or one given for a
program, naming the field and the forms (7, 32, 198, 212).

#### Scenario: A stage's time

- **WHEN** a caller launches with `--agent talk.hibernate_after=20m`
- **THEN** the launch's settings give talk `hibernate_after` `20m` (7, 32)

#### Scenario: A time in another form

- **WHEN** a caller launches with `--agent hibernate_after=later`
- **THEN** the launch is refused naming `hibernate_after` and the forms it takes, and nothing is made (7)

### Requirement: relay writes JSON lines

`flume relay <place>` SHALL name its place as status does and relay
that place's live agent through the core, writing one JSON object a
line to standard output whatever `--json` says: `{"screen": …}`,
`{"unread": …}` and `{"untyped": …}` for each line the core gives, and,
last, the core's answer as `--json` gives it, exiting 0 for a relay
ended and 1 for a refusal, which is then the only line (61, 221;
core.14).

#### Scenario: Lines out and in

- **WHEN** `flume relay fix--one` is served over the fakes, the place's code agent live, with the input lines `{"text":"yes"}` and `{"keys":["ctrl+c","enter"]}` and then the input's close
- **THEN** the first line written is `{"screen": …}` with the agent's screen, the fake terminal's relay typed the text `yes` and then the keys `ctrl+c` and `enter`, and the last line is the relayed answer ended by the caller, with exit 0 (221, 222)

#### Scenario: A refusal is the only line

- **WHEN** `flume relay` names a place whose first stage waits for room
- **THEN** the only line written is the refusal's JSON, naming the place, and the exit is 1 (4, 221)

### Requirement: relay's screen lines give the terminal's size and cursor

A `{"screen": …}` line SHALL hold `columns`, `rows` and `cursor`, its
`column` and its `row` each from 0, beside `screen`, each of the three only
where the terminal gives it.

#### Scenario: A terminal that gives them all

- **WHEN** a screen of `> ` in 120 columns and 40 rows, its cursor at column 2 of row 0, is written as a line
- **THEN** the line is `{"screen":"> ","columns":120,"rows":40,"cursor":{"column":2,"row":0}}`, and a screen alone is `{"screen":…}`

### Requirement: relay reads JSON lines

`flume relay` SHALL read standard input one line at a time on a thread
of the command's own, typing each `{"text": …}` and `{"keys": [ … ]}` as
it comes, giving the core each ask `{"size": …}`, passing over an empty
line, and writing `{"untyped": …}` for
a line that is none of these or names a key flume does not name; it SHALL take
the input's close, or an output no longer read, as the caller's close
(120, 221, 222; core.13).

#### Scenario: Input flume cannot read

- **WHEN** the input holds the line `hello`, the line `{"keys":["hyper+x"]}`, an empty line and then `{"text":"ok"}`
- **THEN** an `untyped` line is written for each of the first two, the second naming `hyper+x` and flume's key names, nothing for the empty line, and `ok` is typed (222)

### Requirement: relay's help says what it speaks

`flume relay --help` SHALL say that it relays the place's live agent's
terminal for a caller carrying a person's screen and keys, that it
writes and reads JSON lines, the input forms `text` and `keys`, and that
it ends when its input closes or the agent's terminal goes; it SHALL
name no caller of flume's (221; core.35).

#### Scenario: The help

- **WHEN** `flume relay --help` runs
- **THEN** it names the input forms `text` and `keys`, says it ends when its input closes, and names no caller of flume's such as Boomdrive (core.35)

### Requirement: answer answers a statechart kind's decision

`flume answer <place> <region> <answer>` SHALL give the core the answer
to the decision standing at that region of the place's statechart, as
its caller, and print the core's answer: the answer taken, or the
refusal naming the region or the answer taken before (176, section 9).

#### Scenario: An answer over a scratch repository

- **WHEN** a statechart kind is launched on a scratch repository and `flume answer` names a region whose state carries no decision
- **THEN** it exits non-zero naming the region, and status of the place gives no answer (176)

### Requirement: host runs the host's resident

`flume host --every <bound>` SHALL run flume's resident until a SIGTERM
or a SIGINT, its bound a minute by default, serving status on its
socket meanwhile and removing the socket when it stops; it SHALL be
refused, naming why, with a bound that is not a positive duration, and
while another `flume host` runs on the host (208; record 0082;
flume-host-serves-status-and-its-subscription-on-its-socket).

#### Scenario: No bound

- **WHEN** `flume host --every 0` or `flume host --every soon` runs
- **THEN** it is refused, building no core

#### Scenario: A second resident

- **WHEN** a resident holds the host's lock in flume's state folder and a second takes it
- **THEN** the second is refused saying flume host already runs, and takes it once the first ended

### Requirement: status asks flume host

`flume status`, with or without `--json` and `--line`, and the MCP tool
`status`, SHALL ask the host's `flume host` on its socket and print its
document as `flume --json status` prints an answer, building no core and
starting no process. Where no `flume host` answers, they SHALL be
refused, naming the socket and the host's service manager
(flume-host-serves-status-and-its-subscription-on-its-socket;
the-service-manager-starts-each-resident).

#### Scenario: Asked through the resident

- **WHEN** a place is launched on a scratch host whose `flume host` runs, and `flume status <place> --json` is asked
- **THEN** the answer equals the core's own status of that place over the same state

#### Scenario: No flume host

- **WHEN** `flume status` is asked where nothing answers on flume host's socket
- **THEN** it is refused, its words naming the socket and the service manager

### Requirement: status --binding names the repository

`flume status --binding` SHALL ask `flume host` for the binding of the
repository that the command runs in, or of the one that `--repository`
names, beside the places, and print it. It SHALL refuse `--binding`
with `--line`. `flume host` SHALL refuse an ask that names repositories
and asks lines.

#### Scenario: Asked in a repository

- **WHEN** `flume status --binding --json` runs in a repository that binds no merge queue, with `flume host` running
- **THEN** `status.repositories[0]` names the repository's folder, its merge queue is not ready, and flume/fix@1 lands and is refused

#### Scenario: With a line

- **WHEN** `flume status --binding --line` runs
- **THEN** it is refused

### Requirement: store asks flume host for flume's store

`flume store`, with or without `--json`, SHALL ask the host's `flume host` on its socket to read flume's stores and print their document: for each drive's store, in order of the drive's id, its id, its drive and each place that it holds, and for each store that is not open, its id, its drive and why. The command SHALL build no core and open no store. Where no `flume host` answers, it SHALL be refused, naming the socket and the host's service manager (`reads-go-through-the-resident`).

#### Scenario: Asked through the resident

- **WHEN** a place is launched on a scratch host whose `flume host` the kit serves, and `flume store --json` is asked
- **THEN** the answer's stores name the store `flume_local` of the drive `local` alone, which holds the place under the `store_id` that `flume status --json` gives it, and the answer's `host` names `flume_host` with the sync `{"backend": "none"}`

#### Scenario: No flume host

- **WHEN** `flume store` is asked where nothing answers on flume host's socket
- **THEN** it is refused, its words naming the socket and the service manager

### Requirement: flume host answers a read ask

flume host's socket SHALL take `{"ask":"read"}`, open each store that its drives name, answer one `{"document": {"stores": [...], "closed": [...]}}` line, each open store with its id, its drive and its places, in order of its drive's id, and each store that is not open with its id, its drive and why, and close the connection. A store that is not open SHALL hold back no other store's places (`reads-go-through-the-resident`, `flume-host-serves-status-and-its-subscription-on-its-socket`).

#### Scenario: A read

- **WHEN** the unit test `a_read_gives_the_stores_document` asks `read` of flume host's socket, served in the kit over the store of `local` that holds one place and the empty store of one attached drive
- **THEN** it reads one document line with both stores in order of their drives' ids, the place in the store of `local`, and the connection closes

#### Scenario: A store that is not open

- **WHEN** `read` is asked of flume host's lead while a store does not open
- **THEN** the answer is the stores' document, which names the store that is not open and why

### Requirement: A command reaches flume host before it acts

Each command that builds flume's core SHALL first reach the host's `flume host` on its socket, before it builds the core. Where none answers, the command SHALL be refused before it acts, naming the socket and the host's service manager. It SHALL write nothing and start no process. `flume host` builds its own core and reaches no socket (`each-command-of-flume-asks-flume-host`, `reads-go-through-the-resident`).

#### Scenario: A launch with no flume host

- **WHEN** the end-to-end test `a_launch_with_no_flume_host_is_refused_before_it_acts` runs `flume launch` on a scratch host where nothing answers on flume host's socket
- **THEN** it is refused, its words naming the socket and the service manager, and no place, worktree or branch is made

### Requirement: A hook that finds no flume host acts on nothing

A hook of flume's plugin that finds no `flume host` on its socket SHALL do nothing but leave its message in the place's folder, where it has one. It SHALL say the refusal on its error stream, naming the socket and the host's service manager, and SHALL exit 0, so it never holds up the agent (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

#### Scenario: A stop with no flume host

- **WHEN** the end-to-end test `with_no_flume_host_the_stop_leaves_no_process` runs `flume hook stop` in an agent that flume started, where nothing answers on flume host's socket
- **THEN** it exits 0, its error stream names the socket and the service manager, it leaves no process, and the place's state is as it was

### Requirement: A client that closes after its hello asked nothing

flume host SHALL take a connection whose client closes after the hello as a reach that asked nothing, and SHALL say nothing of it.

#### Scenario: A reach

- **WHEN** the unit test `a_reach_is_said_nothing_of` says a hello to flume host's socket, served in the kit, and closes the connection
- **THEN** flume host answers its hello, says no line of its own, and still answers the next client

### Requirement: flume host says a panic in its core and goes on

A panic in a call of flume host's core SHALL end that call alone. flume host SHALL say the panic's words where it says that call's refusal, and SHALL go on: its watch settles again, its lead runs again, and a client is answered a refusal. One run of the lead SHALL say the same words once, whichever of its calls end with them (`a-residents-core-stays-synchronous-behind-a-tokio-edge`).

#### Scenario: A settle that panics

- **WHEN** the unit test `a_panic_in_the_core_is_said_and_the_watch_goes_on` runs flume host's watch over a core whose build panics, until its backstop's settle
- **THEN** each settle is said not asked, naming the panic, and the watch ends only at its stop

#### Scenario: A run of the lead that panics

- **WHEN** the unit test `a_panic_in_the_lead_is_said_and_the_lead_goes_on` runs flume host's lead over a core whose build panics
- **THEN** the run tries the moves, the live controls, the requests to merge, the requests to close and the members' messages, says the one panic once, and the lead still answers a read ask and ends only at its stop

### Requirement: flume host answers a read of one place

flume host's socket SHALL take `{"ask":"place","drive":<id>,"place":<id>}`, whose `drive` its form requires, and answer one `{"place": <facts>|null}` line with that place's facts alone from the store of that drive, or none where the store does not hold it, read from the store's tables with no run of the lead first, and close the connection. Where the drive's store is not open, it SHALL answer one `error` line naming the drive and why (`reads-go-through-the-resident`).

#### Scenario: A read of one place

- **WHEN** the unit test `a_read_of_a_place_gives_its_facts_alone` asks `place` naming `local` and a place of flume host's socket, served in the kit over a store that holds two places, and then names an id the store does not hold
- **THEN** the first answer holds that place alone, the second holds none, and the lead ran no run for either

#### Scenario: A read with no drive

- **WHEN** the same unit test asks `place` naming a place and no drive
- **THEN** flume host does not read the line, the answer is one `error` line, and the connection closes

### Requirement: flume host answers a read of every place

flume host's socket SHALL take `{"ask":"places","drive":<id>}`, whose `drive` its form requires, and answer one `{"places": [...]}` line with every place the store of that drive holds, read from the store's tables with no run of the lead first, and close the connection. Where the drive's store is not open, it SHALL answer one `error` line naming the drive and why. A command's read of every place of a store SHALL be this ask (`reads-go-through-the-resident`).

#### Scenario: A read of every place

- **WHEN** the unit test `a_read_of_every_place_runs_no_lead` asks `places` naming the drive `local` of flume host's socket, served in the kit over a store that holds two places, and the unit test `the_socket_drive_reads_and_commits_through_flume_host` reads the places through the socket's store of `local`
- **THEN** each answer holds both places, and the lead ran no run for either

### Requirement: flume host answers a read of the places of some ids

flume host's socket SHALL take `{"ask":"places-of","drive":<id>,"places":[<id>, ...]}`, whose `drive` its form requires, and answer one `{"places": [...]}` line with those places of that drive's store that the ids name, in order of id, none for an id the store does not hold, by the store's own read of some ids and with no run of the lead first, and close the connection. Where the store is not open, it SHALL answer one `error` line naming the drive and why (`reads-go-through-the-resident`).

#### Scenario: Two of three places

- **WHEN** the unit test `the_places_of_some_ids_through_the_socket_are_the_stores` reads, through the socket's store of `local` over a store that holds three places, two of them, one beside an id that the store does not hold, and none
- **THEN** each answer is what the store itself gives, and the store is asked for every place no time

### Requirement: flume host answers a read of the moves with no answer

flume host's socket SHALL take `{"ask":"unanswered","drive":<id>}`, whose `drive` its form requires, and answer one `{"moves": [...]}` line with each move of that drive's store that has no answer, in order of its id, by the store's own read of them and with no run of the lead first, and close the connection. Where the store is not open, it SHALL answer one `error` line naming the drive and why (`reads-go-through-the-resident`).

#### Scenario: One move answered and one not

- **WHEN** the unit test `the_unanswered_moves_through_the_socket_are_the_stores` reads the moves with no answer through the socket's store of `local`, over a store that holds one move answered and one with no answer
- **THEN** the answer is what the store itself gives, the one move, and the store is asked for every place no time

### Requirement: Every process reaches flume's store through flume host

Each process of flume's but flume host SHALL read a place's launch and end through flume host's `place`, `places`, `places-of` and `unanswered` asks, and commit a message through its `commit` ask, each naming the place's drive. flume host SHALL read and commit through the open store of that drive, and while that store is not open, its reads and commits SHALL be refused, naming why.

#### Scenario: A launch and a drop through flume host

- **WHEN** the end-to-end test `a_place_launches_and_ends_from_its_own_events` launches a place on a scratch host whose flume host the kit serves, drops it, and asks `flume store --json`
- **THEN** the store `flume_local` gives the place with its launch's name, kind, branch and base and its end `dropped`, and no file of the place's state stood

### Requirement: launch takes a drive

`flume launch` SHALL take `--drive <id>`, and the launch's JSON form and the `launch` tool over MCP the field `drive`, each passed to the core as the drive the launch names. The binary SHALL choose no drive itself (`a-places-drive-is-the-one-its-launch-names`).

#### Scenario: A drive named on the command line

- **WHEN** the command-line test `launch_passes_its_drive_to_the_core` parses `flume launch --kind fix --name one --drive drv-a`
- **THEN** the launch the core is given names the drive `drv-a`, and a launch parsed with no `--drive` names none

#### Scenario: A drive named over MCP

- **WHEN** a scripted MCP session lists the tools of `flume mcp` and reads the `launch` tool's input
- **THEN** the input takes `drive`, a string, and the tool turns it into `--drive`

### Requirement: flume host answers a drives ask

flume host's socket SHALL take `{"ask":"drives"}`, answer one `{"drives": [...]}` line with the id of each drive whose store is open, in order of the id, and close the connection.

#### Scenario: The drives

- **WHEN** the unit test `a_drives_ask_gives_each_open_store` asks `drives` of flume host's socket, served in the kit over the stores of `local` and one attached drive
- **THEN** the answer holds the attached drive and `local`, in order of their ids

### Requirement: take names a place

`flume take <place>` SHALL ask the core that the place take its base in
through the merge queue, the place named as every command names one,
and answer the take, or the refusal, as every act answers (61, 212).

#### Scenario: A take refused through the command line

- **WHEN** `flume take <place> --json` names a change place on a scratch host
- **THEN** the JSON is a refusal naming the place and that only a base place takes its base in, and the exit is non-zero (61, 212)

#### Scenario: take's help

- **WHEN** `flume take --help` is asked
- **THEN** it says the place takes its base in through the merge queue, with the base place's checks and no agent, and that only a conflict or a failure launches its fix (212)

### Requirement: launch takes a parameters file

`flume launch --params-file <file>` SHALL read the file whole as the launch's parameters. A file that cannot be read, or that is not UTF-8 text, SHALL refuse the launch naming the file, before anything is made (`a-launch-carries-parameters-that-flume-never-reads`).

#### Scenario: A parameters file kept whole

- **WHEN** the end-to-end test `a_launch_keeps_its_params_file_whole` launches a statechart kind with a command stage on a scratch host, giving `--params-file` a file of JSON with a trailing line, and then a file that does not exist
- **THEN** the first place's own folder holds `params` with the file's bytes, and the second launch is refused naming the file, with no place, worktree or branch made

### Requirement: ack launched checks a command's start and becomes its command

`flume ack launched -- <program> [<argument>...]` SHALL take the start's identity and secret from its environment, compare the start's record with its environment, and write its word once in `ran/<identity>/launched.json`. Where they agree it SHALL become the program, unsetting `FLUME_AGENT` and `FLUME_SECRET` for a command; else it SHALL run nothing and exit non-zero, its word naming each variable that differed by name alone (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: The launcher becomes the command

- **WHEN** the end-to-end test `the_launcher_becomes_the_command_once_its_start_matches` launches a kind whose command stage's program writes its own environment and its process id and exits 3, on a scratch host whose flume host the kit serves and whose terminal is the printed command, and runs the printed line as a person would
- **THEN** the program runs as the launcher's own process, sees no `FLUME_AGENT` and no `FLUME_SECRET`, and exits 3, and the word says the start matched

#### Scenario: A program that is not there

- **WHEN** the end-to-end test `a_command_whose_program_is_missing_ends_with_its_name_and_where_it_was_looked_for` runs the printed line of a command whose program the host lacks
- **THEN** the launcher exits 127, its word's `missing` names the program and where it looked, and its output and status say the same

#### Scenario: A start that differs

- **WHEN** the same test runs the printed line again for a second place, with a variable of the start's record changed in its environment
- **THEN** no program runs, the launcher exits non-zero, and its word names the variable and holds none of its value

#### Scenario: launched from outside a start

- **WHEN** the end-to-end test `launched_outside_a_start_runs_nothing` runs `flume ack launched -- /bin/echo hello` with no `FLUME_AGENT`
- **THEN** it is refused naming `FLUME_AGENT`, nothing prints `hello`, and the exit is non-zero

### Requirement: ack exited records a command's exit

`flume ack exited <code>` SHALL take the start's identity and secret from its environment, write `ran/<identity>/exit.json` of the place's own folder holding the code, and ask flume host to settle the place, as an agent's quiet does. One whose secret is not its start's SHALL be refused, writing nothing (`flume-runs-every-program-its-terminal-can-start-under-a-profile`, `no-terminal-settles-a-place`).

#### Scenario: An exit recorded

- **WHEN** the end-to-end test `an_exit_is_recorded_and_the_place_settled` runs the printed line of a command start whose program commits on the place's branch and exits 0, then runs `flume ack exited 2` in that start's environment with another secret
- **THEN** the place's own folder holds the command's output whole in `output.log` and `exit.json` holding 0, flume host settled the place, whose status reads the run delivered, and the second ack is refused and writes nothing

### Requirement: A client waits on a busy flume host

Each command that asks the host's `flume host` on its socket SHALL wait while the socket would block, `EAGAIN` or `EWOULDBLOCK`, as for any read that is not ready yet, and SHALL NOT refuse on it. It SHALL refuse only where flume host does not take or give a line within the client's bound of 60 seconds, naming that bound, or where the socket fails (`each-command-of-flume-asks-flume-host`).

#### Scenario: A busy flume host

- **WHEN** the unit test `a_busy_flume_host_gives_its_whole_answer` asks a status of flume host's socket, served in the test, whose read holds its answer for a moment after the ask came
- **THEN** the client gives the whole document, with no refusal

#### Scenario: An answer in parts

- **WHEN** the unit test `an_answer_in_parts_is_read_whole` reads an answer that flume host writes in two parts, a moment apart
- **THEN** the client reads the one whole line

#### Scenario: No answer within the bound

- **WHEN** the unit test `no_answer_within_the_bound_is_refused_naming_it` reads from a flume host that writes part of a line and nothing more, with the client's bound cut to 50 milliseconds
- **THEN** the client refuses, its words naming the bound, `50ms`

#### Scenario: An ask that flume host does not take

- **WHEN** the unit test `a_host_that_takes_no_ask_within_the_bound_is_refused_naming_it` sends an ask larger than the socket's buffers to a flume host that reads none of it, with the client's bound cut to 50 milliseconds
- **THEN** the client refuses, its words naming the bound, `50ms`

#### Scenario: A socket that fails

- **WHEN** the unit test `a_socket_that_fails_is_refused_with_its_error` sends its hello after flume host's end of the socket has closed
- **THEN** the client refuses with the socket's error, and names no bound

### Requirement: launch gives a model and an effort per program by --agent

`flume launch --agent [<stage>.]model.<program>=<name>` SHALL give one entry of a model's table of programs, and `--agent [<stage>.]effort.<program>=<word>` one entry of an effort's; the entries for one stage, or for every stage, SHALL build one table. A name and a table for one stage's model or effort SHALL be refused naming both, and an entry naming no program SHALL be refused naming the form (`an-agents-settings-are-resolved-at-its-start-from-the-layers-in-order`).

#### Scenario: A model's table and an effort's at the launch

- **WHEN** the unit test `agent_settings_build_a_models_table_and_an_efforts` reads `--agent model.claude=opus --agent model.codex=gpt-5.5 --agent code.effort.claude=xhigh`
- **THEN** the launch's settings give every stage the model `{ claude = "opus", codex = "gpt-5.5" }` and code the effort `{ claude = "xhigh" }`

#### Scenario: A name and a table for one stage

- **WHEN** the same test reads `--agent code.model=opus --agent code.model.claude=sonnet`, then `--agent effort=high --agent effort.claude=max`, then `--agent model.=opus`
- **THEN** the first two are each refused naming both, and the third is refused naming the form

### Requirement: The stores' document gives each open store's sync

Each open store in the document that flume host answers to a `read` ask, and that `flume store` prints, SHALL hold its `sync`, read at the ask: `{"backend": "none"}` for a store with no backend, else `{"backend": "cloud"}` with `connected`, `waiting`, `last_error` as `{"words", "at"}` or null, and `token_refusal` as words or null. A store that is not open SHALL stay in `closed` with why (`flume-store-gives-each-open-stores-sync-read-at-the-ask`, proposed).

#### Scenario: A store with no backend and a synced store

- **WHEN** the unit test `a_read_gives_each_stores_sync` asks `read` of flume host's socket, served in the kit over the fake store of `local` and the fake store of `drv-a` set to sync with the cloud, not connected, with 2 events that wait, a last error at 2026-12-07T10:00:00Z and a token refusal
- **THEN** the document gives `flume_local` the sync `{"backend": "none"}`, and `flume_drv-a` the cloud's sync with each part as set, its last error at `2026-12-07T10:00:00Z`

#### Scenario: Asked through the resident

- **WHEN** the end-to-end test `store_asks_flume_host` asks `flume store --json` on a scratch host that is not attached, whose `flume host` runs
- **THEN** the store `flume_local` holds the sync `{"backend": "none"}`

### Requirement: launch gives no drive variables by --agent

`flume launch --agent [<stage>.]drive_variables=<value>` SHALL be refused, naming `drive_variables` and saying that the host's configuration gives it, and nothing SHALL be launched (`an-agents-settings-give-it-its-places-drive`; `an-agent-gets-only-its-prompts-settings-identity-and-place-in-its-login-environment`).

#### Scenario: A launch that names a drive variable

- **WHEN** `flume launch --kind fix --agent drive_variables=TOOL_DRIVE` runs, and then with `--agent code.drive_variables=TOOL_DRIVE`
- **THEN** each is refused naming `drive_variables` and saying that the host's configuration gives it, and nothing is launched

### Requirement: A read gives each store's live controls

flume host's answer to a `read` ask SHALL give, for each open store, each live control that the store holds with each answer of it, as the drive store gives them, beside the store's places and its sync. `flume store` SHALL print them.

#### Scenario: A read with a control

- **WHEN** the unit test `a_read_gives_the_stores_document` asks `read` of flume host's socket, served in the kit over the store of `local` that holds one place and a `pause` of `work` answered done
- **THEN** the document's store of `local` gives the place, and the control with its answer

### Requirement: flume host owns the children of its cores

Before it serves, `flume host` SHALL own the children of flume's state
folder: it ends each leftover group whose owner ended, runs at most
512 children at one time, the bound of its blocking pool, and ends each
child with its stop. Each core that it builds SHALL run its git through
these children
(`a-resident-ends-its-leftover-worker-groups-when-it-starts`,
`workers-end-with-their-owner`).

#### Scenario: flume host's git

- **WHEN** the unit test `flume_hosts_cores_run_git_through_its_children` owns flume host's children in weir-resident's kit, and a core built as flume host builds it reads a branch at origin from a remote whose `upload-pack` waits on the test
- **THEN** the children's count is 1 while the `upload-pack` waits, and the state folder's record names the test's process, and once the test lets it go, the count is 0 and the folder holds no record

#### Scenario: A leftover group

- **WHEN** the unit test `flume_host_ends_a_leftover_group_when_it_starts` writes a record in the kit's `children/` for a `sleep 600` that leads its own group, naming an owner that ended, and owns flume host's children
- **THEN** the `sleep` no longer runs and its record is gone

### Requirement: Every other command runs its git through a child call of its own

A command, a hook and `flume mcp` SHALL each build their core over a
child call on flume's state folder, which they make where it does not
stand. Each git process that they start SHALL run in a group of its
own, with a record that names the command's process
(`each-process-a-tool-starts-goes-through-weir-residents-child-call`).

#### Scenario: A command's git

- **WHEN** the unit test `a_commands_core_runs_git_through_its_child_call` builds a command's core with a scratch state folder that does not stand, and the core reads a branch at origin from a remote whose `upload-pack` waits on the test
- **THEN** the state folder stands, and its `children/` holds one record, which names the test's process, while the `upload-pack` waits, and none once the test lets it go

### Requirement: launches reads past a reader's position

`flume launches` SHALL take `--after <number>`, which it requires, and `--drive <drive>`, and answer in the JSON form `launches`: the drive it read, the number given, each launch and end read, each with its `number`, its `place` and either `launch` or `end` holding its event's facts, and `last`. Its help SHALL say that it reads each launch and end past a reader's own position in a drive's store, and records nothing (`a-reader-keeps-its-own-position`).

#### Scenario: A read of launches and ends through the binary

- **WHEN** a fix launched over a scratch repository is dropped, and `flume launches --after 0 --json` runs twice on the host, which serves `local` alone
- **THEN** each answer gives the drive `local`, the fix's launch with its kind, branch and base, then its end `dropped` with no commit, each with its number in `local`'s store, the end's number as `last`, and exits 0; and the second answer is the first's

#### Scenario: The help, and no --after

- **WHEN** `flume launches --help` runs, and `flume launches` runs with no `--after`
- **THEN** the help names `--after` and `--drive` and says that the read records nothing; the second is refused naming `--after`, exits non-zero and reads nothing

### Requirement: The stores' document gives the store of the host apart

flume host's answer to a `read` ask, which `flume store` prints, SHALL give its store of the host under `host`, with its id, `flume_host`, and its sync read at the ask, apart from `stores` and `closed`, which SHALL never hold it (`a-hosts-own-bookkeeping-stays-apart-from-every-drive`, `flume-store-gives-each-open-stores-sync-read-at-the-ask`).

#### Scenario: A read of a host's stores

- **WHEN** the unit test `a_read_gives_the_store_of_the_host_apart` asks `read` of flume host's socket, served in the kit over the store of `local` that holds one place and the store of the host that holds one message
- **THEN** the document's `host` is `{"store": "flume_host", "sync": {"backend": "none"}}`, its `stores` hold `flume_local` alone with the place, and its `closed` is empty

### Requirement: launch takes up a kept branch by its head

`flume launch` SHALL take `--take-up <head>`, and the launch's JSON form and the `launch` tool over MCP the field `take_up`, each passed to the core whole as the head of the kept branch that the launch takes up. The binary SHALL read no branch itself. `flume launch --help` SHALL say that the flag takes up the branch flume kept for the launch's name at that head (`one-live-place-for-each-repository-kind-and-name`).

#### Scenario: A head named on the command line

- **WHEN** the command-line test `launch_passes_its_head_to_take_up_to_the_core` parses `flume launch --kind fix --name one --take-up 5598233e9f0c2b3a5598233e9f0c2b3a5598233e`
- **THEN** the launch the core is given names that head to take up, and a launch parsed with no `--take-up` names none

#### Scenario: A head named over MCP

- **WHEN** the unit test `the_launch_tools_input_takes_a_head_to_take_up` reads the `launch` tool's input of `flume mcp` and calls the tool with `take_up`
- **THEN** the input takes `take_up`, a string, and the tool turns it into `--take-up`

#### Scenario: A kept branch refused and then taken up

- **WHEN** the command-line test `a_launch_takes_up_the_branch_flume_kept_by_its_head` launches a fix with its stage held, commits on its branch, drops it and tidies it, then runs `flume launch` of the same fix with no `--take-up`, and then with `--take-up` and the branch's head
- **THEN** the tidy prints the kept branch, the first launch prints a refusal naming the branch and its head and exits non-zero with nothing made, and the second answers the place on that branch at that head

### Requirement: clone gives the host's clone of a repository

`flume clone <owner/name>` SHALL ask the core for the host's clone of the repository at that address, and answer in the JSON form `clone`: `repository`, `folder`, `fetched` and `copies`, each written, `null` where it is none. It SHALL exit 0 whether or not the host keeps a clone, and SHALL need no repository to run in (`each-surface-answers-from-one-core-in-one-form-that-only-gains-fields`).

#### Scenario: The clone through the command line and the core

- **WHEN** the command-line test `the_clone_through_the_command_line_and_the_core` names a scratch root of clones in the host's managed layer, holding a bare clone of a scratch remote at `acme/atlas/atlas.git`, and runs `flume clone acme/atlas --json` outside any repository
- **THEN** it exits 0, its answer is the core's own read of the clone of `acme/atlas` over the same state, and its `folder` is `<root>/acme/atlas`

#### Scenario: A repository the host keeps no clone of

- **WHEN** the same test runs `flume clone acme/gone --json`
- **THEN** it exits 0 with `{"clone": {"repository": "acme/gone", "folder": null, "fetched": null, "copies": null}}`

### Requirement: clone prints the folder and each copy for a person

`flume clone` with no `--json` SHALL print `<owner/name>: <folder>`, then each copy's line as status prints it, indented by two spaces; or `<owner/name>: no clone on this host` where the host keeps none.

#### Scenario: The person's form

- **WHEN** the unit test `a_clone_is_printed_with_its_copies` prints the clone of `acme/atlas` at `/clones/acme/atlas`, whose copy of `origin` began at `2026-12-12T10:00:00Z` and is 180 seconds old, and then the clone of `acme/gone`, which the host keeps none of
- **THEN** the first prints `acme/atlas: /clones/acme/atlas` and `  copy of origin: fetched 3m ago, at 2026-12-12T10:00:00Z`, and the second prints `acme/gone: no clone on this host`

### Requirement: clone's help says that it fetches nothing

`flume clone --help` SHALL say that the command gives the folder of the host's clone of the repository at the address, and when that clone was last fetched, read from the clone and the fetcher's record, and that it fetches nothing.

#### Scenario: The clone's help

- **WHEN** the command-line test `each_commands_help_says_its_words` runs `flume clone --help`
- **THEN** it names `<REPOSITORY>`, says the command gives the folder of the host's clone of the repository and when it was last fetched, and says it fetches nothing

### Requirement: ack leased holds a printed start's lease while its command runs

`flume ack leased -- <command> [<argument>...]`, run with a start's `FLUME_AGENT` and `FLUME_SECRET`, SHALL write the start's lease in the place's own folder, run its command as its one child, renew the lease each twenty seconds for sixty while the child runs, and at the child's exit end the lease with its code, ask flume host to settle the place, and exit with that code. One whose secret is not its start's SHALL be refused, running nothing (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: A lease held and ended

- **WHEN** the end-to-end test `a_leased_command_holds_and_ends_its_lease` runs `flume ack leased --` over a shell command, in a printed start's environment, that copies the start's lease and exits 4
- **THEN** the copy holds the lease renewed with sixty seconds to run, the lease then holds its end with code 4, flume host settled the place, and `ack leased` exits 4

#### Scenario: A lease renewed while its command runs

- **WHEN** the unit test `a_lease_is_renewed_while_its_command_runs` holds a lease over a command that sleeps for five of the lease's renewals, renewing each fifty milliseconds
- **THEN** the lease's renewal moves at each, and its end follows the last

#### Scenario: Another start's secret

- **WHEN** the end-to-end test `a_leased_command_with_another_secret_runs_nothing` runs `flume ack leased -- touch ran` in a start's environment with another secret
- **THEN** it exits non-zero naming the secret, writes no lease, and `ran` is not made

### Requirement: ack leased ends its lease only at its command's exit

A SIGINT or a SIGQUIT, which a Ctrl-C or a Ctrl-\ in the agent's terminal sends to its whole foreground group, SHALL NOT end `flume ack leased`: its child SHALL hear each with the action the child sets, and the lease SHALL be held until the child exits. A command that cannot be run SHALL end the lease with code 127, so its start is heard exited rather than lapsing (`an-agent-lives-until-its-machine-sends-its-exit`).

#### Scenario: An interrupt to the agent's turn

- **WHEN** the end-to-end test `a_leased_command_holds_its_lease_through_an_interrupt` runs `flume ack leased --` in its own process group over a shell command that traps SIGINT and SIGQUIT, sends each to that group, and then lets the command exit 5
- **THEN** the command heard both, `ack leased` still runs and its lease is held after them, and once the command exits the lease holds its end with code 5 and `ack leased` exits 5

#### Scenario: A command that cannot be run

- **WHEN** the unit test `a_lease_whose_command_cannot_run_ends_at_once` holds a lease over a program that does not exist
- **THEN** it answers why the command could not run, and the lease reads the exit with code 127

### Requirement: flume host writes why it ends

A `flume host` that started SHALL write one line to its log before it
ends: its time in UTC, `flume host: ends: ` and why, the signal on a
SIGTERM or a SIGINT, or `error: ` and the words of what ended it, such
as a store of the host that did not open. It SHALL then remove the mark
of its run, `resident/run` in flume's state folder, and write no
`stopped` line (`a-resident-writes-why-it-ends`).

#### Scenario: Ended by its service manager

- **WHEN** the end-to-end test `flume_host_writes_why_it_ends` serves flume host through the kit and the kit ends it with a SIGTERM to its group
- **THEN** its log's last line is its time in UTC, then `flume host: ends: signal SIGTERM`, no line says `stopped`, and flume's state folder holds no `resident/run` (`crates/flume/tests/end_to_end/commands.rs`)

#### Scenario: Ended by an error

- **WHEN** the same test runs `flume host` where flume's data folder is a file, so flume's store of the host does not open
- **THEN** it exits non-zero, its log's last line names `flume host: ends: error: ` and the store `flume_host`, and flume's state folder holds no `resident/run`

### Requirement: flume host says how the last run ended where it wrote no line

Where the mark of the last run, `resident/run` in flume's state folder,
is still there when `flume host` starts, as a run killed by SIGKILL
leaves it, the start SHALL write one line to its log first: that the
last run ended with no line, naming its version or no version, its
process id and its start time (`a-resident-writes-why-it-ends`).

#### Scenario: A run killed with no line

- **WHEN** the end-to-end test `flume_host_writes_why_it_ends` serves flume host, kills its group with SIGKILL, and serves flume host again
- **THEN** the second run's log names `the last run, of no version, pid <pid>`, the first run's process id, and `ended with no line`, before the line that says it serves status (`crates/flume/tests/end_to_end/commands.rs`)

### Requirement: A message takes no bound

`flume message` SHALL take no `--within`, refused as an option it does not know, and `flume hook` SHALL know no `deliver`. Its help SHALL say that a message to a place waits at its agent's address, that a notice tells the agent, and that status gives it (`a-message-reaches-its-agent-or-waits-and-never-answers-its-question`).

#### Scenario: The option refused

- **WHEN** the test `message_takes_no_bound` in `crates/flume/tests/end_to_end/command_line.rs` runs `flume message fix--one "words" --within 1m`, then `flume message --help`
- **THEN** the first exits with a usage error that names `--within` and records nothing, and the help names `flume inbox` and no bound

### Requirement: A hook leaves its message whether or not flume host answers

A hook of flume's plugin that has something to say, and the wrapper of a command's run, SHALL write it as a message in the place's folder whether or not a `flume host` answers. It SHALL find the folder by the file that `FLUME_RECORD` names, and SHALL write only where that file is its own start's (`each-command-of-flume-asks-flume-host`).

#### Scenario: Each message with no flume host

- **WHEN** the test `a_hook_leaves_its_message_with_no_flume_host` runs each hook that has something to say, and the wrapper as its command exits with 3, where nothing answers on flume host's socket
- **THEN** each leaves one message in the place's folder that only the host's user can read, the hooks exit 0 naming the socket on their error stream, and the wrapper exits with 3

#### Scenario: Another start's file

- **WHEN** the same test runs a hook whose secret is not that of the file that `FLUME_RECORD` names
- **THEN** it writes nothing and exits 0

### Requirement: No command takes a hold

Flume SHALL have no command, option, tool or move that puts work on hold (`each-wait-names-whom-or-what-it-waits-on`).

#### Scenario: Each old spelling
- **WHEN** the test `no_command_takes_a_hold` runs `flume hold`, `flume launch` with `--hold` and with `--hold-submission`, and the MCP tool `launch` with `hold` and with `hold_submission`
- **THEN** each is refused as unknown, and no fake records a call

### Requirement: A command names a place by its location or by its kind and name

A command SHALL name a place by its location or by `<kind>--<name>` of the repository it runs in, the repository being the directory holding a bare repository and its worktrees, or the main worktree; a place named by `<kind>--<name>` SHALL be the one at the location the place profile gives it, or, where the host's store holds none there and holds one at `<repository>/places/<kind>--<name>`, as an earlier flume made it, that one (C.1; record 0027).

#### Scenario: Recipients at the launch

- **WHEN** `flume launch` runs with `--recipient madswan/planner` and then with neither, `FLUME_RECIPIENT` set
- **THEN** the first place's recipient is `madswan/planner`, and the second's recipient is the variable's (7)

#### Scenario: Agent settings at the launch

- **WHEN** `flume launch --kind change --agent model=opus --agent verify.model=sonnet` runs, and then with `--agent env.A=1`
- **THEN** the first's construct and code start with `opus` and verify with `sonnet`, each at the `launch` layer, and the second is refused naming `env` as no setting `--agent` gives (7, 32)

#### Scenario: A place named from inside it

- **WHEN** `flume status fix--one --json` runs inside the place `fix--one` of a clone, and `flume status ./fix--one --json` in the directory holding it
- **THEN** each answers that place's status

#### Scenario: Every place under flume's data directory

- **WHEN** `flume launch --kind fix --name one` runs in a clone, and in the main worktree of a bare repository beside its worktrees
- **THEN** each place is under `$XDG_DATA_HOME/flume/places/<id>/`, the two at two locations, nothing in either repository's directory and neither's status showing one, and `flume status fix--one` in the main worktree and in the place answers the bare repository's

#### Scenario: A place made in the repository's directory, named by its kind and name

- **WHEN** a place stands at `<repository>/places/fix--one`, as an earlier flume made it inside a clone's main worktree or beside a bare repository's worktrees, and `flume status fix--one`, `flume launch --kind fix --name one`, `flume drop fix--one` and `flume tidy` run in the repository
- **THEN** status answers that place, the launch is refused naming `fix/one` and makes nothing, and the drop and the tidy remove its worktree and its branch, nothing moved under flume's data directory

### Requirement: needs --to, retry --answers and message --answers

The command line SHALL take `flume needs [--found] --to <role or address> "<words>"`, `flume retry <place> --answers <key>` and `flume message <place> --answers <key> "<words>"`, each answering from the one core in the JSON form and the person's, and each key as the inbox and status give it (41, 42, 49, 53, 61, 130).

#### Scenario: The forms

- **WHEN** `flume retry change--x --stage construct --answers stage/construct/1/ended-short --words "yes" --json` runs against the fakes
- **THEN** it answers in the JSON form with the place's status

#### Scenario: A stop-short addressed by its role

- **WHEN** a stage's agent of a place in `east` runs `flume needs --to ops "which queue's settings are live?"` against the fakes, with `ops` in its list
- **THEN** the stop-short is taken naming `east/ops`, and its answer says so

#### Scenario: A stop-short addressed to another stream

- **WHEN** the same agent runs `flume needs --to west/ops "which queue's settings are live?"`, with `west/ops` in its list
- **THEN** the stop-short is taken naming `west/ops`, and its answer says so

#### Scenario: A tell's key

- **WHEN** `flume tell change--x --answers stage/construct/1/ended-short "yes" --json` runs against the fakes, the place's construct agent kept open for that stop-short
- **THEN** it answers in the JSON form as `flume message` does, the words delivered as the answer to that stop-short

#### Scenario: A message's key

- **WHEN** `flume message change--x --answers stage/construct/1/ended-short "yes" --json` runs against the fakes, the place's construct agent kept open for that stop-short
- **THEN** it answers in the JSON form, its `act` `message`, the message delivered as the answer to that stop-short

#### Scenario: A key in a wrong form

- **WHEN** `flume retry change--x --answers construct` runs
- **THEN** it is refused naming the forms a key takes, and no agent is ended

### Requirement: A launch takes the id that its caller gives

`flume launch --id <id>` SHALL give the launch its caller's id, 1 to 64 letters, digits, `_` or `-`, and SHALL refuse any other, naming the form. The answer SHALL say where the launch was made before, with its place (`every-act-of-flume-is-safe-to-repeat`).

#### Scenario: An id the store cannot hold

- **WHEN** the engine scenario `an_id_the_store_cannot_hold_is_refused` launches with an id of another form
- **THEN** the launch is refused naming the form, and nothing is made

### Requirement: A commit ask commits what no queue decides, in one batch

flume host's socket SHALL take `{"ask":"commit","drive":<id>,"events":[...]}`, whose `drive` its form requires, each event as `{"name": "v<N>.<Name>", "args": {...}}` of a version flume's store's schema holds, commit them through that drive's store in one batch, answer one `{"committed": <n>}` line with the number of events the store took, and close the connection (`each-command-of-flume-asks-flume-host`).

#### Scenario: A commit

- **WHEN** the unit test `a_commit_ask_commits_through_the_open_store` asks `commit` naming `local` of flume host's socket with this host's answer of a control that the store holds asked, served in the kit over an open store, and asks the same again
- **THEN** the first answer is `{"committed": 1}`, the second `{"committed": 0}`, and the store holds the answer once

### Requirement: A commit ask that holds a place's event, or that the store refuses, commits nothing

Where the drive's store refuses a commit ask's events, or is not open, flume host's socket SHALL answer one `error` line naming why, and SHALL commit nothing (`each-command-of-flume-asks-flume-host`). So SHALL it for an ask that holds an event of a place other than a member's `MoveMade`, since the place's queue alone writes them (`flume-host-decides-each-places-events-in-turn`).

#### Scenario: An event of a place

- **WHEN** the unit test `a_commit_ask_takes_no_event_that_a_places_queue_writes` asks `commit` naming `local` with a message's delivery and a place's `PlaceLaunched`
- **THEN** the answer is one `error` line naming the place, and the store is asked for no commit

### Requirement: launch takes a title

`flume launch` SHALL take `--title <title>`, and the `launch` tool over MCP the field `title`, each passed to the core as given. The help of each SHALL say that the title is the line that the work lands under, that a title with a type of its own keeps it, and that where none is given a place lands under its name in words, and a base place under the merge queue's own line (`flume-lands-a-place-under-its-title-and-its-kinds-type`).

#### Scenario: A title on the command line

- **WHEN** the unit test `launch_passes_its_title_to_the_core` parses `flume launch --kind fix --name one --title "A settle reads each place once"`
- **THEN** the launch that the core is given carries that title, and a launch parsed with no `--title` carries none

#### Scenario: A title over MCP

- **WHEN** the unit test `the_launch_tools_input_takes_a_title` reads the `launch` tool's input of `flume mcp` and calls the tool with `title`
- **THEN** the input takes `title`, a string, and the tool turns it into `--title`

#### Scenario: What the help says of a base place

- **WHEN** the unit test `a_titles_help_says_what_a_base_place_lands_under` reads the help of `--title` and the description of the `launch` tool's `title`
- **THEN** each names `chore(bolt)` as the type of a base place's title that has none, and says that a base place with no title lands under the merge queue's own line

### Requirement: merge asks for a base place's merge and takes the ask back

`flume merge <launch> --number <n>` SHALL take exactly one of `--head <commit>` and `--cancel`, and `--drive <drive>` as `flume launches` takes it. It SHALL commit the request or its cancel to that drive's store through flume host, do the store's requests, and answer in the JSON form `merge`: the drive and the request with its statuses. It SHALL exit 0 once the store holds its event, whatever the status, and be refused where the store does not take it.

#### Scenario: A cancel of a request that flume never took

- **WHEN** the end-to-end test `a_merge_is_asked_for_and_taken_back_through_flume_host` runs `flume merge lch-none --number 1 --cancel --json` twice on a scratch host that serves `local` alone
- **THEN** each answer exits 0 and gives the drive `local` and the request 1 of `lch-none`, canceled, with one status, `canceled`, whose reason says that flume took no such request

#### Scenario: A request of a launch that the store does not hold

- **WHEN** the same test runs `flume merge lch-none --number 2 --head <commit> --json` with a full commit id
- **THEN** it exits 0, and the request's one status is `rejected`, its reason naming `lch-none`

#### Scenario: Words that do not parse

- **WHEN** the same test runs `flume merge lch-none --number 3` with neither option, with both, with the number 0, and with a `--head` that is no full commit id
- **THEN** each is refused naming the option, exits non-zero, and `flume store --json` gives no request 3

#### Scenario: The help

- **WHEN** the test `each_commands_help_says_its_words` reads `flume merge --help`
- **THEN** it names `--number`, `--head`, `--cancel` and `--drive`, and says that the same number asked again is the same request

### Requirement: A read gives each store's requests to merge

flume host's answer to a `read` ask SHALL give, for each open store, each request to merge that the store holds with its statuses under `merge_requests`, as the drive store gives them, beside the store's live controls. `flume store` SHALL print them.

#### Scenario: A read with a request

- **WHEN** the unit test `a_read_gives_the_stores_document` asks `read` of flume host's socket, served in the kit over the store of `local` that also holds a request and its status `queued`
- **THEN** the document's store of `local` gives the request under `merge_requests`, with its launch, number, head and that status

### Requirement: flume prompt shows what a stage's agent would start with

`flume prompt` SHALL ask the sources of the stage's context as a start does and give the standing prompt that holds them, apart from the prompt, in JSON as `standing` and for a person ahead of the prompt. Where a source cannot be asked it SHALL be refused, naming the source, with why. It SHALL keep nothing of what it asked, and a stage that waits SHALL wait as before.

#### Scenario: Both prompts

- **WHEN** the engine scenario "stage context: flume prompt shows it" asks for the prompt of a stage that asks a source, then again while the command fails
- **THEN** the first gives the standing prompt as the stage's agent then gets it, and the second is refused with the command's words

#### Scenario: For a person

- **WHEN** the unit test `the_standing_prompt_in_the_persons_form` forms an answer with a standing prompt and one with none
- **THEN** the first gives `the standing prompt <place>'s <stage> would start with:` and the text ahead of the prompt, and the second the prompt alone

### Requirement: flume prompt --start shows what a start was given

`flume prompt <place> <stage> --start <n>` SHALL give the standing prompt and the first prompt of the stage's start `n` as they were sent, for its first session and for each resume, each with its times. It SHALL read the files that the start's own events name, ask no source and write nothing. Its help SHALL say that the agent program's own instructions and tools aren't in it.

#### Scenario: A source that changed between two starts

- **WHEN** the engine scenario "given starts: each of two starts shows the source as its agent got it" changes what a source prints between two starts of a stage, and asks for each start and for a third
- **THEN** each start gives its own standing prompt and its own prompt byte for byte, no source is asked and nothing is written, and the third is refused naming the last

#### Scenario: The start's number and the help

- **WHEN** the unit test `prompt_takes_a_starts_number_and_its_help_says_what_it_is_not` parses `flume prompt` with no `--start`, with `--start 2` and with `--start 0`, and reads the command's help
- **THEN** the first two are taken and the last is refused, and the help says that the agent program's own instructions and tools aren't in it

#### Scenario: A start for a person

- **WHEN** the unit test `what_a_start_was_given_in_the_persons_form` forms an answer with two sessions and two messages, once with a secret hidden and once with none
- **THEN** each text stands whole under a line that says what it is, and the line on hidden secrets stands first in the one alone

### Requirement: flume prompt --start names the parts of each prompt

Each prompt that `flume prompt --start` gives SHALL have its parts in their order: each with its source, that source's version where it has one, and the bytes of the text where it stands, and no copy of its words. The place's own files SHALL hold them beside the prompt, and no event SHALL. A prompt of a flume that kept no parts SHALL be given whole with none, and SHALL count as signed by nobody.

#### Scenario: The parts of a prompt

- **WHEN** the engine scenario "given starts: each part of a prompt says where it came from" retries with words a stage that starts with the goals, the brief, its kind's instructions and its settings', and the unit tests `a_part_is_a_place_in_the_text` and `an_answer_in_the_words_is_a_part` join such parts
- **THEN** each part names its source, the kind's with the kind's version, and its bytes are that source's words as they were sent

#### Scenario: A signed part of a prompt

- **WHEN** the unit tests `a_signed_part_of_a_text_lets_only_its_own_run_through` and `what_looks_like_a_secret_stands_in_a_signed_part_alone` show a prompt in which a member's answer and another part each hold a run that only looks like a secret
- **THEN** the run stands in the answer and is hidden in the other part, and each part keeps its place in what is shown

#### Scenario: The parts of a prompt and an older flume

- **WHEN** the unit test `an_older_flume_reads_a_starts_file_with_parts_as_before` reads a start's file with parts and one without by the form that an older flume has
- **THEN** the older form reads both alike, and a file with no parts reads back with none

### Requirement: flume prompt --start gives each message that came after the prompt

`flume prompt --start` SHALL give each message and amendment that the start's agent was told of, each answer handed to its session, and each prompt typed in its terminal that the agent took as its answer. Each SHALL have its time, its sender where that is known, and when the agent read it. An amendment SHALL stand with the words that the agent's inbox gives: its new words, its claims and what to change, whole. What a prompt carried SHALL stand in the prompt and among no messages.

#### Scenario: What came after the start

- **WHEN** the engine scenarios "given starts: a message and an answer after the start" and "given starts: an amendment is a message of one start and in the prompt of the next" send an agent a message, an answer and an amendment
- **THEN** each stands among the start's messages, the message with its time, its sender and when it was read and the amendment with its new words, and the next start's prompt holds the amendment, which is none of its messages

### Requirement: flume prompt --start says what it does not hold

Where a start of an older flume kept nothing of its standing prompt, `flume prompt --start` SHALL say so. It SHALL be refused, with why, for a start that the stage has not had or that flume holds nothing of, for a command's run, and for a place that was let go of.

#### Scenario: A start of an older flume, and a place let go of

- **WHEN** the engine scenarios "given starts: a start of an older flume says that its standing prompt was not kept" and "given starts: a place let go of gives nothing" ask for such a start
- **THEN** the first gives the prompt and says that the standing prompt was not kept, and the second is refused

### Requirement: What a start was given is shown with its secrets hidden

What `flume prompt --start` gives SHALL have `<secret>` in place of each secret that flume finds, and all else byte for byte as the agent got it. In words that no member signed, a run that only looks like a secret SHALL be hidden too. In words that a member signed, as a message or as a part of a prompt, a sure secret alone SHALL be hidden. Where one is hidden, the answer SHALL say so, for a person as `Secrets are hidden here. The agent got the whole text.`. The files SHALL keep each text whole.

#### Scenario: A secret in what an agent was given

- **WHEN** the engine scenario "given starts: a secret is hidden in what is shown and the agent got it whole" has a source print a token of a known form and a run that looks like one, and the unit test `what_is_shown_hides_each_secret_and_keeps_the_rest` shows such words as signed and as unsigned
- **THEN** the agent's standing prompt holds both whole, what is shown holds neither and says that secrets are hidden, and the path and the words beside them stand

#### Scenario: A member's signed words

- **WHEN** the engine scenario "given starts: a member's signed words stand where they only look like a secret" has a member answer with words that only look like a secret
- **THEN** the answer stands whole among the start's messages, with the member as who gave it

### Requirement: launch takes the rules of the work

`flume launch` SHALL take `--rule <name>@<version>`, once for each rule, and the `launch` tool over MCP the field `rule`, a list of them, each passed to the core as given and in the order given. The help of each SHALL say that Flume hands the names to the command of each source that a stage's `context` asks, and that the stage waits while a command fails.

#### Scenario: Rules on the command line

- **WHEN** the unit test `launch_passes_its_rules_to_the_core` parses `flume launch --kind fix --name one --rule b-rule@2 --rule a-rule@1`
- **THEN** the launch that the core is given names `b-rule@2` and `a-rule@1`, in that order, and a launch parsed with no `--rule` names none

#### Scenario: Rules over MCP

- **WHEN** the unit test `the_launch_tools_input_takes_rules` reads the `launch` tool's input of `flume mcp` and calls the tool with `rule` as a list of two
- **THEN** the input takes `rule`, a list of strings, and the tool turns it into two `--rule`, in order

#### Scenario: What the help says of a rule

- **WHEN** the unit test `a_rules_help_says_who_gets_its_name` reads the help of `--rule` and the description of the `launch` tool's `rule`
- **THEN** each says that the names go to the command of each source that a stage's `context` asks, and that the stage waits while a command fails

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

### Requirement: flume amend takes a whole amendment from a file

`flume amend <place> --amendment <file> --json` SHALL have flume host keep the `unit_amendment` of the file, or of standard input for `-`, whole and unchanged. It SHALL print the published answer alone: `{"answer":"kept","queued":<bool>}` with exit 0, or `"refused"` or `"not_kept"` with its published `reason` and exit 1. The same id again SHALL get the same answer. The argument SHALL stand with none of a person's own words, claims or id.

#### Scenario: Kept, and asked again

- **WHEN** the end-to-end test `amend_keeps_a_whole_amendment_and_answers_in_the_published_form` amends a running place two times with one file whose `made_by` and `follows` name ids
- **THEN** both print `{"answer":"kept","queued":false}` and exit 0, and `flume status <place> --json` gives in `amendments` the file's object once, equal to it

#### Scenario: Work in the merge queue

- **WHEN** the end-to-end test `amend_says_that_queued_work_can_land_without_it` amends a place whose submission the merge queue holds open, once with `--json` and once without
- **THEN** the first prints `{"answer":"kept","queued":true}`, the second says that no agent has the amendment and that the work is in the merge queue and can land without it, and each exits 0

#### Scenario: Work that ended

- **WHEN** the test `amend_keeps_a_whole_amendment_and_answers_in_the_published_form` amends a place that was dropped and is still held
- **THEN** it prints `{"answer":"refused","reason":"ended"}` and exits 1

#### Scenario: A place with no unit

- **WHEN** the same test amends a base place
- **THEN** it prints `{"answer":"not_kept","reason":"no_agent"}` and exits 1, and without `--json` says that a base place runs no agent of a unit

### Requirement: A person gives an amendment of their own by flume amend

`flume amend <place> --claim <name>@<version> --replaces <name>@<version> --change <words> <words>` SHALL keep an amendment that the command makes, the last argument the unit's new words whole. `--claim` and `--replaces` SHALL repeat in pairs. `made_by` SHALL be null, and `follows` the place's newest amendment or null. Flume SHALL draw the id unless `--id` gives it. Without `--json` the answer SHALL give the id, that it is kept, and which agent gets it next.

#### Scenario: A person's amendment

- **WHEN** the end-to-end test `a_person_amends_a_place_and_status_gives_it` amends a place that waits for room, with two claims, and then once more
- **THEN** each exits 0 with its id and says that the first agent gets it in its prompt; status gives both with `made_by` null, the first with `follows` null and the second with the first's id

#### Scenario: The same command with its id again

- **WHEN** the same test runs the second command again with `--id` and the id that it gave
- **THEN** it exits 0 with the same id, and status gives two amendments

### Requirement: flume amend holds its amendment to the published form

The command SHALL refuse, before it asks flume host, an amendment that the published form does not take: a file with a field missing, unknown or past its form, words or a change that are empty or longer than 8000 characters, no claim, a claim that is no name with a version of 12 hexadecimal characters, and a `--claim` without its `--replaces`. The refusal SHALL name the field or the argument and its limit, and SHALL NOT repeat the value.

#### Scenario: Values past the form

- **WHEN** the test `an_amendment_past_its_form_is_refused_at_the_command` gives a file with a field `signed`, a file with no `follows`, empty words, a change of 8001 characters, a claim with no version, and two claims with one replaced version
- **THEN** each is refused naming its field or its argument, and flume host is asked for nothing

### Requirement: A refusal of flume amend that the published answer cannot give is flume's own

Where flume cannot take an amendment for a reason that is no fault of the amendment, such as a place that it does not hold or a store that is behind, `flume amend --json` SHALL print flume's own `refused` answer, with its reason, and exit 1. It SHALL never print such a refusal as one of the published answers.

#### Scenario: A place that flume does not hold

- **WHEN** the end-to-end test `a_refusal_with_no_published_reason_is_flumes_own_answer` amends a place that flume does not hold
- **THEN** it prints an object whose one key is `refused` with the reason, and exits 1

### Requirement: flume store gives each place's amendments

flume host's answer to a `read` ask, which `flume store` prints, SHALL give under `amendments`, for each place of each open store, each amendment that the store keeps for it, whole and in the order kept, as status gives them. It SHALL give them also for a place that was removed, for as long as the store keeps its events.

#### Scenario: A place that was removed

- **WHEN** the end-to-end test `store_gives_the_amendments_of_a_removed_place` amends a place two times, drops it and has flume remove it, and asks `flume store --json`
- **THEN** the place's `amendments` holds the two objects in their order, each equal to the object that came in

### Requirement: kinds check reads a working copy's kinds and starts nothing

`flume kinds check` SHALL read the `.config/flume.toml` of the working copy it runs in, or of `--repository`'s, and each package named, from the files as they stand, by the reader that a launch uses. It SHALL answer with each kind's identity, or refuse with every fault and exit 1. It SHALL ask no flume host, start nothing and write nothing (`each-command-of-flume-asks-flume-host`).

#### Scenario: A working copy's kinds

- **WHEN** a working copy holds the package `kinds/review@2`, not committed, and `flume kinds check kinds` or `flume kinds check kinds/review@2` runs in it
- **THEN** it answers `repo/review@2` and exits 0

#### Scenario: Each fault at once

- **WHEN** the declaration of a working copy and a package named each hold a key that flume does not know
- **THEN** it is refused naming both files and both keys, and exits 1

#### Scenario: No flume host

- **WHEN** it runs on a computer where no flume host answers
- **THEN** it answers as it does beside one, and no file is written
