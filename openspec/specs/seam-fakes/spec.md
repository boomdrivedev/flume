# seam-fakes Specification

## Purpose
One scriptable fake per seam, and for git's history and the host, so
the engine and every scenario of the suite run without a tool, and each
fake is held to its seam's contract as a profile is (106).

## Requirements

### Requirement: One scriptable fake per seam

There SHALL be one fake for each seam, the drive store among them,
and one each for git's history and the host. A test SHALL
set what each fake answers, including each refusal and each unknown its
seam may give, and SHALL read back every call the core made of it, in
order.

#### Scenario: A scripted refusal

- **WHEN** a test scripts the fake place to refuse `remove` naming a teardown step
- **THEN** the core's tidy keeps the place naming that step (66), and the fake's log shows the one `remove` call

#### Scenario: An unknown answer

- **WHEN** a test scripts the fake agent to answer own-work as unknown
- **THEN** the core reads the agent as not quiet and status names what it cannot read (31)

#### Scenario: A scripted refused commit

- **WHEN** a test scripts the fake drive store to refuse its next commit
- **THEN** the core's answer names the refusal, and the fake's log shows the one commit it refused

### Requirement: Each fake passes its seam's scenarios

Each fake SHALL pass every scenario of its seam in the suite, the same
scenarios a profile unit runs against its real tool, so a fake never
admits what a profile may not (106).

#### Scenario: The fake place's guarantee

- **WHEN** the place scenarios run against the fake place
- **THEN** make refuses an existing branch and an existing location and touches neither, and every operation is all or nothing (83)

#### Scenario: The fake store's compare-and-set

- **WHEN** the store scenarios run against the fake store
- **THEN** a write at a version that has moved is refused, and a first write for a place that has held state is refused (103)

### Requirement: The fake clock moves only when told

The fake host's clock SHALL move only when a test advances it or the
core waits on it, so a bound of 60 seconds, ten minutes or a stage's
quiet limit runs in a test without real time passing.

#### Scenario: A quiet limit passes

- **WHEN** a test advances the fake clock past a stage's limit with its agent quiet and nothing delivered
- **THEN** the next settle reads the stage stuck and ends it short, with no real wait (44)

### Requirement: The fake terminal holds recipients' sessions

The fake terminal SHALL hold sessions by name, each with a settable
state, SHALL record every text sent to each in order, and SHALL answer a
name it holds no session for as not found, so the suite can script a
recipient away, asking, or restarted (43, 95).

#### Scenario: A recipient scripted away and back

- **WHEN** a test removes the session `ops` from the fake terminal, settles a place whose end is for `ops`, then adds `ops` back and settles again
- **THEN** the fake records no notice to `ops` from the first settle and one from the second

### Requirement: The fakes script streams, pools, spent accounts and unsettled starts

The fake host SHALL script streams, pools and their accounts; the fake agent a usage limit with or without a reset and a start that began without its settings; and the fake store of the host the host's own records; each passing its seam's scenarios, and no fake SHALL reach a real account or configuration directory (106).

#### Scenario: A scripted usage limit

- **WHEN** a test scripts the fake agent's start to stop at a usage limit resetting at 15:00
- **THEN** the core records its account spent until 15:00 and the fake's log shows the `spent` reading (146, 151)

### Requirement: The fake agent scripts a map of modes

The fake agent SHALL script its map of flume's four modes and the own
values it names, whether it reads the mode back, in its word that it
started or at its start's first prompt, and a start that began in
another mode than its record names, each passing the agent seam's
scenarios; its command SHALL pass the value mapped, so a test
reads what the profile was given (106, 161, 169).

#### Scenario: A scripted start in another mode

- **WHEN** a test scripts the fake agent to map `full` to `all` and its code start to begin in `ask-each`
- **THEN** the core records the start's mode `all`, reads it started without its settings naming both modes, and the fake's log shows the command passing `all` (161, 169)

#### Scenario: A scripted start naming its mode at its first prompt

- **WHEN** a test scripts the fake agent to name its mode at its start's first prompt, to map `full` to `all`, and its code start to begin in `ask-each`
- **THEN** its word that it started is taken, its first prompt is sent once and not received, and the core reads the start started without its settings while started, naming both modes (161)

### Requirement: The fake agent scripts carry and a carried start

The fake agent SHALL script, for each account by its environment,
whether it carries a stopped start's conversation, with the session or
the words; the session a start's word names; and a carried start that
ends before its word that it started; its log naming each `carry` it
answers (106, 179).

#### Scenario: A scripted carry

- **WHEN** a test scripts the fake agent to carry to work-2 with the session `s-1`, and a start stops at its account's limit with work-2 chosen next
- **THEN** the core starts the stage resuming `s-1`, and the fake's log shows the `carry` reading for work-2 (146, 179)

#### Scenario: A scripted carried start that ends first

- **WHEN** a test scripts the fake agent's carried start to end before it says it started
- **THEN** the core starts the stage afresh carrying nothing, and the fake's log shows the second start's command with no session (146, S79)

### Requirement: The fakes script sessions, labels and the layers

The fake host SHALL script each stream's session and labels' shares,
its selectors, read in the host's one order, and its configuration's
values with their layers; the fake kinds SHALL script a kind's label;
and the fake terminal SHALL log where each agent was asked to open;
none SHALL read a configuration file of the host's (106).

#### Scenario: A scripted session

- **WHEN** a test scripts the fake host's `work` with the session `office` and a fix is launched on `work`
- **THEN** the fake terminal's log names the fix's agent opened in `office` (107)

#### Scenario: A scripted label

- **WHEN** a test scripts the fake kinds' `deploy` with the label `operation`
- **THEN** a deploy place's label is `operation` from `kind` where the fake host gives none (180)

#### Scenario: Scripted selectors in the host's order

- **WHEN** the fakes test `the_fake_hosts_selectors_in_the_hosts_order` scripts selectors giving `personal` for the kind `chore`, `work` and the label `planning` for the repository `/r`, and the label `construction` for `/r`'s `fix`
- **THEN** the fake host gives a chore of `/r` `personal` from `host-kind` and `planning` from `host-repository`, and a fix of `/r` `work` from `host-repository` and `construction` from `host-repository-kind`, each with the selector that gave it (180)

### Requirement: The fake terminal scripts attach by view

The fake terminal SHALL answer attach with a command of its own for the
session it is asked for a window, and shown for its app, or as scripted
for either view, logging each asking with its view (106, 187).

#### Scenario: A scripted attach

- **WHEN** a test scripts the fake terminal to refuse attach for its app with `no app`, and asks it to attach `work` for a window and then for its app
- **THEN** it answers `fake-terminal attach work` and then the refusal, its log naming `attach work for terminal` and `attach work for app` (187)

### Requirement: The fake window scripts a show

A fake window SHALL log each show with its command and title and
answer opened, printed or refused as scripted, keeping the windows it
opened, and reading no display (106, 188).

#### Scenario: A scripted window

- **WHEN** a test scripts the fake window to answer printed with the line `attach work` and asks the core to open `work`
- **THEN** the core's answer gives that line, and the fake window's log names one show under the stream's title (188)

### Requirement: The fake host and resolver script a stream's display and named terminals

The fake host SHALL script a stream's title, multiplexer, view and
terminal app and the host's own, and the fake resolver SHALL hold
terminals and windows by name, each with a log of its own (106, 143,
190).

#### Scenario: A scripted title

- **WHEN** a test scripts the fake host's `work` with the title `Work Agents`
- **THEN** status gives `work`'s title `Work Agents` from `stream` (143)

#### Scenario: A scripted display

- **WHEN** a test scripts the fake host's own view as `app` and its `trial` with the multiplexer `other`, and asks the fake host for each stream's display
- **THEN** `trial` gives `other` from `stream`, every stream the view `app` from `host`, and every other stream the multiplexer `fake` and the terminal app `fake-window` from `neither` (143, 190)

### Requirement: The fake kinds scripts sources, packages and locks

The fake kinds SHALL script flume's own kinds as packages with hashes; a
source's packages by identity, each with its hash, or a package's or a
listing's refusal; the repository's lock at each revision; a lock on
disk; and a lock written, which it records; the fake host SHALL script
the sources declared; each passing its seam's scenarios, and none
reaching a real configuration directory (106).

#### Scenario: A scripted package edited after a launch

- **WHEN** a test scripts acme's review@1 at one hash, the host's lock records it, a place is launched, and the test then scripts review@1 at another hash
- **THEN** the next launch of `acme/review@1` is refused naming both hashes, the first place's held kind is unchanged, and the fake's log shows one `read_package` call for each launch (21, 156)

### Requirement: The fake terminal scripts runs

The fake terminal SHALL answer runs as scripted for each part asked,
and otherwise that the part does not run, its own part named `own`,
logging each asking as one `runs <part> <part>…`, the parts in the
order asked, and starting nothing (106, 201).

#### Scenario: A scripted runs

- **WHEN** a test scripts the fake terminal to read `work` running, and asks it runs of `work` and then of `office`
- **THEN** it answers `work` running and `office` not running, its log naming `runs work` and `runs office` and no open (201)

#### Scenario: Several parts in one runs

- **WHEN** a test scripts the fake terminal to read `work` running, and asks it runs of `work`, `office` and its own part in one call
- **THEN** it answers `work` running, `office` not running and `own` not running, in that order, its log naming the one `runs work office own` (201)

### Requirement: The fake agent scripts its own settings

The fake agent SHALL script whether it takes own settings, the keys it
reserves with their owners, nested keys by their path among them, and
its way, a file under the start's folder its command names by `--own
<file>`, each passing the agent seam's scenarios; its log SHALL name
the keys it was given, so a test reads what the core passed (106, 195,
196).

#### Scenario: A scripted way and a reserved key

- **WHEN** a test scripts the fake agent to take own settings by a file and to reserve `env`, and a fix's layers give `line` and `tips` inline and `env` by a named file
- **THEN** the core writes the file the fake's command lists before the open, the fake's log names `line` and `tips` and not `env`, and a launch giving `env` inline is refused naming the fake's owner (195, 196)

### Requirement: The fakes bring an agent back bare

The fake terminal and the fake agent SHALL together bring a start's
agent back bare, as a terminal's restore does: its pane holding an
agent again, waiting, whose started ack reads no, at a test's word, by
one helper that logs `bring back bare <identity>`; and the fake terminal
SHALL read it working, waiting or stopped as the test scripts (77, 106).

#### Scenario: A bare agent brought back

- **WHEN** a test brings a talk start's agent back bare and settles the place
- **THEN** the core reads the start's agent waiting with its started ack no, talk reads lost, and the fakes' log shows `bring back bare` for that identity (77)

### Requirement: The fake agent scripts a live session

The fake agent SHALL script, per session, the processes live answers
that run it, or that it cannot read it with words, answering none
otherwise; its log SHALL name each `live` it answers (106, 207).

#### Scenario: A scripted live session that ends

- **WHEN** a test scripts the session `s-1` live as process 4242, asks live, then scripts it ended and asks again
- **THEN** live answers runs with process 4242, then none, and the fake's log shows both readings (207)

### Requirement: The fake host scripts standing agents

The fake host SHALL give each address a test gives a standing agent, as
the test sets it at the time of each call, and none for an address a
test takes it from (132).

#### Scenario: An entry set and taken away

- **WHEN** a test gives `madswan/planner` a standing agent, reads the host's standing entries, takes it away and reads them again
- **THEN** the first read holds it and the second does not

### Requirement: The fake terminal scripts named agents in a part

The fake terminal SHALL hold agents a test adds by name in a part, each
under a session key of its own that its sends and state reach, two of
one name among them, give them to the seam's operation, record what is
sent to each, and answer a part a test refuses as not read (132).

#### Scenario: An agent added, removed and refused

- **WHEN** a test adds `w-planner` waiting in `w`, sends to its key, removes it, then refuses `w` with words
- **THEN** the first read lists it waiting, its key holds the notice, the second read lists none, and the third answers not read with those words

#### Scenario: Two of one name

- **WHEN** a test adds `w-planner` twice in `w`
- **THEN** the part's agents list two named `w-planner`, each under its own key

### Requirement: The fake agent scripts the efforts it takes

The fake agent SHALL script the words it takes as an effort and the
variable it names as read over them, each passing the agent seam's
scenarios; its command SHALL pass `--effort <word>` where the settings
give one, and its log SHALL name each `effort` it is asked, so a test
reads what the profile was given (106, 197).

#### Scenario: A scripted effort taken and passed

- **WHEN** a test scripts the fake agent to take `low` and `high`, and a fix launches with `--agent effort=high`
- **THEN** the fake's log shows `effort` asked of `high` at the launch and at the start, and the start's command passing `--effort high` (88, 197)

### Requirement: The fake terminal scripts whether it hands words

The fake terminal SHALL script whether it can type into a running
agent, and the fake agent SHALL script a session that ends after a
stop-short, so the engine's scenarios read each (53, 96, 134, 198).

#### Scenario: A fake terminal that hands no words

- **WHEN** the fake terminal is scripted to hand no words to a running agent
- **THEN** it says it cannot, and a send to it is refused with nothing typed (53)

#### Scenario: A fake agent's session ended after its stop-short

- **WHEN** the fake agent is scripted to end its session after a stop-short
- **THEN** the fake reads the agent stopped and its session ended from then on (96, 134)

### Requirement: The fake host runs another process while a command sleeps

The fake host SHALL take what another process does while a command of
flume's sleeps on its clock, and run it once, at the next sleep, after
the clock moves, so the engine's scenarios place a settle an agent's
quiet started inside an act's wait (121, 198).

#### Scenario: Another process at the next sleep

- **WHEN** a test gives the fake host what another process does, advances its clock, then a command sleeps twice
- **THEN** it runs once, at the first sleep, after that sleep moved the clock, and not before

### Requirement: The fakes script a base place's branch

The fake merge queue SHALL answer open and close as scripted, by
default making the branch at its base's revision and removing it, and
log each as `open <branch> from <base>` and `close <branch> into
<base>`; a branch it opened SHALL be one it lands on. It SHALL log a
submit by name as `submit <branch> named`, and decide such a
submission in its record alone, its inbox giving nothing for it (106,
133, 202, 205, 206).

#### Scenario: Scripted open and close

- **WHEN** a test scripts the fake merge queue to refuse `open train/x from main` with words, and to keep `train/y` at its close with words
- **THEN** open of `train/x` answers refused with them, close of `train/y` answers kept with them, and the log names each ask (205, 206)

#### Scenario: A submission by name decided in the record

- **WHEN** a test submits `train/z` by name and scripts the fake merge queue to land it
- **THEN** read-submission of `train/z` gives it landed, and the inbox gives nothing for any place (133, 203)

### Requirement: The fakes keep the host's watch and settle nothing

The fake store of the host SHALL hold the host's watch as any record, so a test makes flume watched by settling with a bound and lets the watch lapse by the fake clock; the fake terminal SHALL settle nothing and answer nothing of a watch, and SHALL log the clues show gives it, the line's short form among them (106, 122, 139, 208).

#### Scenario: A watch the clock lets lapse

- **WHEN** a test settles every place with a bound of thirty seconds and moves the fake clock past a minute
- **THEN** the engine reads attended, and reads unattended again after the test's next settle with a bound (119, 208)

#### Scenario: Show's clues in the log

- **WHEN** a settle shows a place's clues to the fake terminal
- **THEN** its log names the place, its stage and state, its line's short form and its base's count (139)

### Requirement: The fake merge queue scripts a forecast

The fake merge queue SHALL answer forecast as a test scripts it for a
repository and a branch, clear at the base's revision where nothing is
scripted, a scripted answer standing at every ask until scripted again,
and log each ask as `forecast <branch> onto <base>`; a forecast SHALL
add no submission to its record (106, 210).

#### Scenario: Scripted, then cleared

- **WHEN** a test asks the fake merge queue to forecast `train/x` onto `main`, then scripts it in conflict on `README.md` with `#7` ahead and asks twice, then scripts it clear and asks again
- **THEN** the answers are clear at `main`'s revision, in conflict on `README.md` with `#7` twice, then clear; the log names four forecasts; and the record holds no submission of `train/x` (210)

### Requirement: The fake agent scripts the windows its program reports

The fake agent SHALL keep, for a start a test names, the windows its
program reports with when they were taken, read by `windows` in the
folder the start recorded with the session the test gave the start, the
later of two reports standing, log each `windows` read, and report no
windows where the test says its profile builds none; it SHALL pass the
agent seam's windows scenarios both ways (106, 211).

#### Scenario: A scripted report

- **WHEN** a test scripts a start's program to report `five_hour` 42% used taken at 14:02, then 50% used taken at 14:05
- **THEN** `windows` reads the 14:05 report with the start's session, and the fake's log shows each `windows` read (211)

#### Scenario: A profile scripted to report none

- **WHEN** a test scripts the fake agent's profile to build no windows
- **THEN** `reports_windows` answers not offered, and `windows` reads unknown for every start (171, 174)

### Requirement: The fake terminal relays an open agent

The fake terminal SHALL relay an open agent every 250 milliseconds: its
screen the one `set_screen` gives the agent followed by what the agent
holds typed, text added to what it holds typed with nothing cleared,
`enter` submitting what it holds typed, and a closed or killed agent
read gone; and SHALL log each relay call, never what was typed (106,
221, 222).

#### Scenario: A relay of the fake

- **WHEN** a test sets an open agent's screen to `ready`, relays it, reads, types the text `hi`, reads, types the key `enter` and reads
- **THEN** the first read gives `ready`, the second holds `hi`, the agent's submitted inputs end with `hi`, and the fake's log names `relay`, each read and `relay text` and `relay keys enter` without `hi` (222)

### Requirement: The fake terminal scripts its relay

The fake terminal SHALL script a refusal of relay, a sequence of
screens an agent's reads give, a read unread with words, and the next
input refused with words (106, 222).

#### Scenario: Scripted refusals

- **WHEN** a test scripts the fake terminal to refuse relay with `no relay here`, then to answer it, its reads with the screens `one` and `two`, its next read unread with `slow` and its next input refused with `no such key`
- **THEN** the first relay is refused with `no relay here`, the second's reads give `unread` with `slow`, `one` and `two` in turn, and its first input is refused with `no such key` and its second typed (222)

### Requirement: The fake terminal takes a relay's size

The fake terminal SHALL give each screen of a relay the columns and the rows that a test or a relay set last, none until then, SHALL log each size asked for, and SHALL refuse every size with the words a test scripts.

#### Scenario: A size refused

- **WHEN** a test scripts the fake terminal to refuse sizes, and a relay of 120 columns and 40 rows asks for 60 and 30
- **THEN** the next screen has 120 columns and 40 rows, and the log names the size asked for

### Requirement: The fake telemetry keeps every signal

There SHALL be a fake of the telemetry the core hands its signals to: a
test SHALL set which signals it sends, none by default, and SHALL read
back every signal the core handed it, in order; and the fake host SHALL
script the managed layer's `[telemetry]` (216, 217).

#### Scenario: A fake that sends nothing

- **WHEN** a place runs to its landing over fakes whose telemetry sends nothing
- **THEN** the fake keeps the signals the core handed it, and the fake terminal's opens carry no `OTEL_RESOURCE_ATTRIBUTES` or `TRACEPARENT` of flume's (216, 219)

#### Scenario: A fake that sends traces

- **WHEN** a stage starts over fakes whose telemetry sends traces
- **THEN** the fake terminal's open carries a `TRACEPARENT` naming the span the fake telemetry was later handed for that start (217, 219)

### Requirement: The fake merge queue holds a landing the forge refused

The fake merge queue SHALL take a plan whose round holds the
submission, its record held with the forge's words or with none, and a
held outcome left in its place's inbox. It SHALL land a held submission
a test pushes again, queue one whose landing a test drops, and withdraw
one whose branch is submitted again (106, 112, 124; sluice 67, 152).

#### Scenario: Held, pushed again, dropped and replaced

- **WHEN** a test plans a held landing for a submission of `fix/x` and runs a round, collects the inbox, runs another round, pushes it again; then holds a second submission, drops its landing, holds a third, and submits `fix/x` again
- **THEN** the first reads held with the words and the inbox gives it held under `<id>:held` until it is confirmed, the second round leaves it held, and the push lands it; the second reads waiting once dropped; the third reads withdrawn once the branch is submitted again (112, 124)

### Requirement: The fake merge queue keeps an outcome until it is confirmed

The fake merge queue SHALL give each outcome it holds for a place with
the submission it decides under the key `<id>:<state>` at every inbox
until a confirm of that key, logged as `confirm <key>`; SHALL keep a
conflict it answers at submit owed to the place under its key; SHALL
leave an outcome of a named submission pending when told; and SHALL
answer every confirm unread while told to refuse confirms (133).

#### Scenario: A landing given until it is confirmed

- **WHEN** a submission lands and the inbox is read twice, the landing confirmed by its key, and the inbox read again
- **THEN** both reads give the landing under `<id>:landed`, the confirm answers confirmed, and the last read gives nothing

### Requirement: The fake store refuses every write of a place while told

The fake store SHALL refuse every write of a place it is told to, as
moved, writing nothing, until it is told to take them again (75, 102).

#### Scenario: A place's writes refused

- **WHEN** every write of a place is refused and a settle acts on a failed submission
- **THEN** nothing of the place is written, and once its writes are taken again the next settle acts on it

### Requirement: The fake kinds reads a held statechart kind

The fake kinds SHALL take a statechart kind scripted as the seam's kind
with its text, and SHALL read a held statechart kind's text and the
stage template's through weir's crate as the kinds profile does, so the
engine's scenarios tick the statechart a kind's text declares (106,
176).

#### Scenario: A scripted statechart kind read back

- **WHEN** the fake kinds is scripted with a statechart kind's text and asked to read it back with the stage template's
- **THEN** it gives the statechart that text declares and the template `stage` (106, 176)

### Requirement: The fake git gives a revision's files

The fake git SHALL give, at a revision, the path of every file a commit
at or before it on its branch touched (106, 178).

#### Scenario: Files at two revisions

- **WHEN** the fake git commits `personas/a.md`, then `personas/b.md`
- **THEN** the first revision's files name `personas/a.md` alone, and the second's name both (178)

### Requirement: The fake agent scripts its home's variable

The fake agent SHALL name no variable as an account's configuration
home until a test scripts one, and then SHALL name the variable
scripted, so the engine's scenarios read a home through the seam as a
profile gives it (56, 106, C.4).

#### Scenario: A scripted home's variable

- **WHEN** a test asks the fake agent which variable names an account's home, scripts it to name `FAKE_HOME`, and asks again
- **THEN** the first asking names none and the second names `FAKE_HOME` (56, 106)

### Requirement: The fake drive store holds each event to its schema

The fake drive store SHALL hold each event of a commit to its version's JSON Schema, as flume's store's schema gives it, before it takes the commit, and SHALL refuse the whole commit where one event fails, naming the event and the place in it where it failed.

#### Scenario: An event its schema refuses

- **WHEN** a test commits to the fake drive store a `PlaceLaunched` and then a `StageStarted` whose place is `abc`
- **THEN** the fake refuses the commit, naming `v8.StageStarted` and `/place`, and takes neither event

### Requirement: The fake stores keep each drive's events apart

The fakes SHALL give a fake drive store for each drive a test opens, each one the fake drive store, which keeps its own events and holds each to its schema. The fake for `local` and the fake store of the host, `flume_host`, SHALL be open in every world, the fake store of the host listed as no drive. The fake host SHALL script the drives its attachments name, none unless a test sets them.

#### Scenario: Two drives' fakes

- **WHEN** a test opens the fake store of `drv-a` beside that of `local`, and commits a place's `PlaceLaunched` to each under two ids
- **THEN** each fake gives its own place alone, and its commits hold its own event alone

#### Scenario: A world's stores

- **WHEN** a test builds the conformance suite's world and opens no store
- **THEN** the core reads one drive, `local`, the fake store of the host `flume_host` is open beside it, and the fake host names no attached drive

### Requirement: The fake merge queue scripts a take

The fake merge queue SHALL answer take as a test scripts it, landing it
where nothing is scripted, and log each take as `take <base> into
<branch>`. A take it lands SHALL move the branch to a merge of the
base's revision, and read-taken SHALL give the newest take of the base
into the branch, never a submission of the branch itself. read-take SHALL
give one take by its id the same way, where read-entry gives a conflict
with no revision of the base (106, 212).

#### Scenario: Scripted takes

- **WHEN** a test opens `train/x` from `main`, moves `main`, scripts a take refused, then one held under test, asks take twice, then lands the one held
- **THEN** the first answer is refused, the second is under test, read-taken then gives the second landed, `train/x` holds `main`'s new revision, read-submission of `train/x` gives none, and the log names two takes (212)

### Requirement: The fake terminal runs a command

The fake terminal SHALL take a run as it takes an open, logging `run <identity> <location>` in place of `open`, keeping the run's command for a scenario to read, and reading and closing the run by the states a scenario scripts for its identity, as for an agent. The fake host SHALL name a fixed launcher, `/host/bin/flume`.

#### Scenario: A run kept and scripted

- **WHEN** the unit test `the_fake_terminal_keeps_a_run_and_scripts_its_state` runs a command under an identity, scripts its state stopped, and closes it
- **THEN** the log holds one `run` and no `open`, the run's command reads back whole, its state reads stopped, and a second run under the identity while it was live was refused

### Requirement: The fake store reads back the files of a place's folder

The fake store SHALL give, by `read_file`, the text of each file that `write_file` wrote or a scenario put under a place's folder, and none for any other path, logging `read_file <place> <path>`.

#### Scenario: A file put by a scenario

- **WHEN** the unit test `the_fake_store_reads_back_a_file_put_under_a_folder` puts `ran/<identity>/exit.json` under a place's folder of the fake store, as a run's script would write it
- **THEN** `read_file` gives its text, and a path the scenario put nothing at gives none

### Requirement: The fake agent's parts follow its scripts

The fake agent SHALL build each part its scripts give it and degrade each other. Started, instructions, received, asking, own work, last words, send-back, guard, on-quiet and windows SHALL be built unless a script degrades them, spent always, and the notice, the mode, carry and own settings once scripted. Each part it degrades SHALL then be answered the lesser way. It SHALL pass the agent seam's parts scenarios under each of its harnesses (`a-fake-is-proved-by-its-seams-suite-alone`).

#### Scenario: The fake scripted as each harness scripts it

- **WHEN** the agent seam's scenarios run against the fake agent scripted as its harness does by default, then to carry none, take no own settings, report no windows, offer no hooks, pass no instructions, start through the launcher, read asking alone from its terminal, and read the four from its terminal
- **THEN** its parts build every part by default, and each script degrades its own parts alone: carry; own settings; windows; send-back, guard and on-quiet together; instructions; started; asking alone; and received, asking, own work and last words together

#### Scenario: The fake as a new fake makes it

- **WHEN** the test `a_new_fake_agent_builds_its_default_parts` asks a fake agent that no test has scripted for its parts
- **THEN** started, instructions, received, asking, own work, last words, send-back, guard, on-quiet, windows and spent are built, and the notice, the mode, carry and own settings are degraded

### Requirement: The fake agent scripts the models it takes

The fake agent SHALL take every model by default, and SHALL script taking none, refusing each name in the seam's default words. Its command SHALL pass `--model <name>` where the settings hand it one, its log SHALL name each `model` it is asked, and its kind SHALL be `agent` (`a-fake-is-proved-by-its-seams-suite-alone`).

#### Scenario: A model taken, then none

- **WHEN** a fix launches with `--agent model=large`; then the fake agent is scripted to take no model, and a second fix launches the same way
- **THEN** the fake's log shows `model` asked of `large` at the first's launch and at its start, its start's command passing `--model large`, and the second launch is refused in the seam's default words

### Requirement: The fake agent scripts its way to stop short

The fake agent SHALL give the way to stop short scripted for it, and its own fixed words where none is scripted, so two fake programs give two ways (`each-prompt-gives-its-agent-the-one-way-to-stop-short`).

#### Scenario: Two fake programs' ways

- **WHEN** the test `two_fake_programs_give_two_ways_to_stop_short` has the fake resolver bind `agent` to a fake agent scripted with no way to stop short, and `other` to one scripted with its own words
- **THEN** `agent`'s profile gives the fixed words and `other`'s the scripted words, each the same for every start

### Requirement: The fake terminal scripts a kind it cannot start

The fake terminal SHALL start every kind by default, and SHALL script a kind it refuses, with words, until the script is lifted. Its log SHALL name each kind it is asked of, with the environment's variables by name alone (`a-fake-is-proved-by-its-seams-suite-alone`).

#### Scenario: A kind refused, then started

- **WHEN** the test `the_fake_terminal_scripts_a_kind_it_cannot_start` scripts the fake terminal to refuse `agent` with words, asks it of `agent` and `other`, lifts the script, and asks of `agent` again
- **THEN** the first is refused in those words, `other` and the last are started, and the log names each ask

### Requirement: The fake terminal scripts the process it reads

The fake terminal SHALL answer, for an agent a test names, the process its program is scripted to run in, that nothing runs it, or unknown with words. Where nothing is scripted it SHALL answer unknown, saying it reads no process. Each asking SHALL be logged `process <identity>` (`a-fake-is-proved-by-its-seams-suite-alone`).

#### Scenario: A process read, then another

- **WHEN** the test `the_fake_terminal_scripts_the_process_it_reads` scripts the fake terminal to read an agent's program running in 41, then in 42, asking between, and asks for an agent nothing was scripted for
- **THEN** it answers 41, then 42, then unknown, logging each asking

### Requirement: The fake terminal scripts a watched send's turn

The fake terminal SHALL deliver a watched send as its send delivers text, and refuse it where its send refuses. It SHALL answer that it saw the turn begin, unless a test scripted another answer for that agent: a turn not seen with words, or a refusal. Each asking SHALL be logged `send-watching <identity>` (`a-fake-is-proved-by-its-seams-suite-alone`).

#### Scenario: A turn seen, then not

- **WHEN** the test `the_fake_terminal_scripts_a_watched_sends_turn` sends an agent `go` by the fake terminal's watched send, scripts that agent's turn not seen with words and sends `again`, and sends to a stopped agent
- **THEN** the first answers the turn seen, the second the turn not seen in those words, both texts are delivered and logged, and the third is refused with nothing delivered

### Requirement: The fake drive store speaks the versions a test gives it

The fake drive store SHALL speak the versions of flume's store that a test gives it, and every version flume-events gives where a test gives none. It SHALL refuse the whole commit where an event is of a version it does not speak, naming the event, and take none of its events, as weir-resident's commit refuses it.

#### Scenario: An event of a version the fake does not speak

- **WHEN** the test `the_fake_drive_store_speaks_the_versions_a_test_gives_it` commits a place's `v3.PlaceLaunched` to a fake drive store given every version but 3, then to one as it opens
- **THEN** the first commit is refused naming `v3.PlaceLaunched`, the fake gives no place, and the second commit is taken

### Requirement: The fake drive store numbers each event it takes

The fake drive store SHALL number each event it takes by its place among every event it took, from 1, and SHALL give the events of version 4 after a number with those numbers. A test SHALL be able to commit events as another host's copy, which the fake keeps in its order and never gives (`a-reader-keeps-its-own-position`).

#### Scenario: Numbers among every event

- **WHEN** the test `the_fake_drive_store_numbers_each_event_it_takes` commits a place's launch, a `v4.Delivery`, a `v4.Delivery` as another host's copy and a `v4.Confirmation`, the fake as it opens, and reads the delivery events after 0
- **THEN** it gives the first delivery numbered 2 and the confirmation numbered 4, and not the other host's delivery

### Requirement: The fake drive store gives what a place is built from

The fake drive store SHALL give of a place the same events as the store that LiveStore keeps: those of version 10, flume's answers of its moves and of its live controls, and a question's new words. It SHALL count the same ones (`each-place-is-a-state-machine-built-from-its-events`).

#### Scenario: A question's new words

- **WHEN** the test `the_fake_drive_store_gives_a_questions_new_words_of_its_place` puts a launch and a question of version 1, a `QuestionMovesChanged` and a `QuestionWordsChanged` of one place in the fake
- **THEN** it gives and counts the last alone of that place, and nothing of another

### Requirement: The fake claims hold each claim in memory

The fakes SHALL give the claims seam over a list in memory, shared by every engine built over the same fakes, refusing a claim of a delivery and recipient that stands, as flume host's claims do (75).

#### Scenario: Two engines over one fake

- **WHEN** the test `the_fake_claims_refuse_a_claim_that_stands` claims a delivery for `ops` through one engine and then through a second engine over the same fakes
- **THEN** the second claim is refused, and once the first lets it go the second's claim is taken

### Requirement: The fake claim store scripts origins and rounds

The fake claim store SHALL serve each repository, or refuse one with words it is given. It SHALL answer each origin's reads in turn with the rounds a test scripts, the last answered again, and could not read while told. It SHALL give the entry a test gives a version, else one past every entry. It SHALL keep the kinds of claims a test gives it, and SHALL record each call with its origin and drive, in order.

#### Scenario: Rounds in turn

- **WHEN** a test scripts the fake claim store to answer the origin `elb-1` waiting on `a@1`, then ended accepted, and reads it three times on the drive `local`
- **THEN** the reads give waiting on `a@1`, ended accepted, and ended accepted again, and the fake's log holds the three reads with that origin and `local`

#### Scenario: A read that cannot run while told

- **WHEN** a test tells the fake claim store that it cannot read with "the store cannot be opened", reads, then lets it read again and reads
- **THEN** the first read could not run with those words, and the second gives the scripted round

#### Scenario: The fake passes the claim store scenarios

- **WHEN** the claim store's scenarios run against the fake claim store
- **THEN** each passes

### Requirement: The fake host scripts a hold and its end

The fake host SHALL give, where a test scripts a scope, the hold words `/host/bin/hold <secret> --` and the scope `hold-<secret>`, and none of either otherwise, with the words a test scripts for why it made no scope. It SHALL log each hold asked and each end, with its secret; answer each end ended, or the words a test scripts for its next end; and run what a test gives it during its next end, once.

#### Scenario: A scope, an end that leaves a process, and what runs during an end

- **WHEN** the unit test `the_fake_host_scripts_a_hold_and_its_end` asks the fake host for a hold of `s1`, scripts `no user manager` for why it makes no scope and asks for a hold of `s1` again, scripts a scope and asks for a hold of `s2`, scripts `41 sleep` and what runs during the next end, then ends the hold of `s2` twice
- **THEN** the first hold has no words, no scope and no why, the second has none of the first two and `no user manager`, the third has `/host/bin/hold s2 --` and `hold-s2` and no why, the first end left `41 sleep` and ran what was given during it, the second answered ended and ran nothing, and the log holds the three holds and both ends in order

### Requirement: The fake claim store holds its asks

The fake claim store SHALL hold each ask at a gate from when a test says so until the test opens the gate or halts it, as a store whose host takes the connection and stays silent does. The gate SHALL give how many asks wait at it.

#### Scenario: An ask held

- **WHEN** the unit test `a_silent_claim_store_holds_no_message_and_no_other_place` has the fake claim store hold its asks, settles a place that delivers claims, and opens the gate
- **THEN** one ask waits at the gate and the settle with it, and the settle ends once the gate is open

### Requirement: The fake claim store scripts a person's notes

The fake claim store SHALL hold a note on a version where a test gives it one that was not sent, or a send that notes the version. It SHALL give words while told that it cannot read, and SHALL record each read with its version and drive.

#### Scenario: Notes on the fake

- **WHEN** the claim store scenario `whether a person noted a version` runs against the fake claim store
- **THEN** it passes

### Requirement: The fake claim store scripts the round on one version

The fake claim store SHALL answer the round on one version with the round a test gives it, else with what its origin's scripted round says of it. It SHALL give words for a version that nothing names, and while told that it cannot read. It SHALL record each read with its version and drive.

#### Scenario: The reads pass the seam's scenario

- **WHEN** the claim store scenario `the round on one version` runs against the fake claim store
- **THEN** it passes

### Requirement: The fake claim store withdraws what a round waits on

The fake claim store SHALL withdraw a version that a scripted round waits on, and a round left with none SHALL end withdrawn by its author. It SHALL withdraw no other version, none that a test says a person proposed, and none while told that it cannot read.

#### Scenario: The withdrawals pass the seam's scenarios

- **WHEN** the claim store scenarios `a version withdrawn for its author` and `a version that is no agent's to withdraw` run against the fake claim store
- **THEN** each passes

### Requirement: The fake claim store scripts the sends of each drive

The fake claim store SHALL keep the sends a test gives it for each drive, each with its entry, and a last entry. A read SHALL give each send after the position, the oldest first, with the last entry, or could not read while told for that drive. It SHALL record each read with its drive and position, in order.

#### Scenario: Sends after a position

- **WHEN** a test gives the fake claim store sends in entries 3712 and 3800 on `local`, with the last entry 3820, and reads after 0 and then after 3712
- **THEN** the first read gives both sends and 3820, the second the send of 3800 and 3820, and the fake's log holds both reads with `local` and their positions

#### Scenario: One drive that cannot be read

- **WHEN** a test tells the fake claim store that it cannot read the sends of `drv-a` with "the store cannot be opened", and reads `drv-a` and then `local`
- **THEN** the read of `drv-a` could not run with those words, and the read of `local` gives its sends

### Requirement: The fake merge queue keeps each worktree's claim until its release

The fake merge queue SHALL keep each worktree's claim, with its branch, until its release, give the claims it holds, and log each claim and release. A test SHALL script it to refuse each claim, or each release, with its words, and to offer no claim, as a merge queue that holds none (`a-worktree-names-its-one-submitter`).

#### Scenario: Kept until released, and refused when scripted

- **WHEN** the test `the_fake_merge_queue_keeps_each_claim_until_its_release` claims a worktree on `fix/one` and releases it, then scripts each claim refused with words and claims again, then scripts no claim offered and claims again
- **THEN** the fake holds the claim until the release and none after, the scripted claim is refused in those words and held nowhere, the last is answered not offered, and the log gives the four calls in order

### Requirement: The fake submitter records each act

The fakes SHALL give a submitter that records each act it is asked, the act, the place and whether a submit is a retry, in order, and answers each made unless a test scripts its words (`a-worktree-names-its-one-submitter`).

#### Scenario: Acts recorded in order

- **WHEN** the test `the_fake_submitter_records_each_act` asks a fake submitter to claim a place's worktree, to submit it as a retry and to release it, then scripts its words and asks it to take a base
- **THEN** the first three are answered made, the take is answered with the scripted words, and the fake gives the four acts in order with their places and the retry

### Requirement: The fake drive store settles its own commits when a test lets it

The fake drive store SHALL give offers, takes and declines of its own and another writer's events in its settled order. While a test holds its settling, it SHALL keep each of its own commits unsettled, in its copy and out of its offers, and SHALL settle them after the other writers' events taken meanwhile once the test lets it, as a sync's rebase orders them.

#### Scenario: Another writer's take settles first

- **WHEN** the test `the_fake_drive_store_settles_its_commits_after_another_writers` holds the fake's settling, commits an offer's take, takes another host's take of the same lease as another writer, reads the offers, then lets the fake settle and reads them again
- **THEN** the first read gives the other host's take alone, and the second gives the other host's take first and the fake's own second

### Requirement: The fake host gives the clones a test sets

The fake host SHALL give the folder of its clone of a repository that a test sets by its `owner/name`, and none for any other.

#### Scenario: A clone set and one not set

- **WHEN** the test `the_fake_host_gives_the_clones_a_test_sets` sets the fake host's clone of `acme/atlas` and asks it for `acme/atlas` and `acme/other`
- **THEN** it gives the folder set for the first and none for the second

### Requirement: The fake merge queue gives its checks

The fake merge queue SHALL give a place's checks as `queue-checks
<base>`, the place's base after it, naming no tool, and SHALL log no
call for them, since forming a command is no act of the merge queue
(`code-outside-a-profile-names-no-tool`).

#### Scenario: The fake's checks asked

- **WHEN** a test asks the fake merge queue for the checks of a place on `main`
- **THEN** the answer is `queue-checks main`, the fake's log holds no call, and its record holds no submission

### Requirement: The fake merge queue gives its refresh

The fake merge queue SHALL give a place's refresh as `queue-refresh`, naming no tool, and none once a test sets it to keep no copy. It SHALL log no call for either, since forming a command is no act of the merge queue (`code-outside-a-profile-names-no-tool`).

#### Scenario: The fake's refresh asked

- **WHEN** the unit test `the_fake_gives_its_refresh_unless_it_keeps_no_copy` asks the fake merge queue for the refresh of a place on `main`, then sets it to keep no copy and asks again
- **THEN** the first answer is `queue-refresh`, the second is none, and the fake's log holds no call

### Requirement: The fake fetcher answers from the fake git and logs each ask

The fake fetcher SHALL answer each head from the fake git's state of the remote, bringing the copy to it as a fetch would, and each record by setting the default branch the fake git was made with. A test SHALL script a remote's refusal, and read back each ask, `head <repository> <remote> <branch> <act>` or `record_default_branch <repository>`, in order. The fake merge queue's base scripted at a revision SHALL live on a remote of the fake git.

#### Scenario: A head, a refusal and a record

- **WHEN** a test sets the fake git's `origin` `main` at `R2`, reads its head for a launch, scripts `origin` to refuse, reads it for a take, and records the default branch of a repository whose copy names none
- **THEN** the first head is `R2` and the copy's `origin/main` is `R2`, the second is refused in the scripted words, the record sets the default branch, and the log gives `head /r origin main launch`, `head /r origin main take` and `record_default_branch /r` in order

#### Scenario: A base the fake merge queue scripts

- **WHEN** a test scripts the fake merge queue's base `main` at `d00d`
- **THEN** the merge queue says `main` lives on its remote, and the fake fetcher's head of `main` there is `d00d`

### Requirement: The fake host scripts the host's reading of an account

The fake host SHALL give the host's reading of an account, or why there
is none, by the path a test scripts it at, a path no test scripted
answering that the file is missing, and SHALL log each read with its
path; it reads no file (106, 184).

#### Scenario: A scripted reading

- **WHEN** a test scripts a reading at one path and a refusal at another, and the fake host is asked for those and a third
- **THEN** it gives the reading, the refusal's words and `the file is missing`, and its log gives `usage` and each path in order (106, 184)

### Requirement: The fake inbox keeps each drive's follows and logs each ask

The fake inbox SHALL keep each drive's last set of follows in memory, answer `Alike` to a set equal to the drive's kept set, taken as a set, and `Recorded` to any other, keeping it. A test SHALL script a drive's refusal, hold a drive's ask until the test lets it go, and read back each ask, its drive and its follows, in order.

#### Scenario: Recorded, alike and refused

- **WHEN** the unit test `the_fake_inbox_keeps_each_drives_follows` asks the fake inbox to keep one follow of `atlas`, the same follow again, scripts `atlas` to refuse with `held`, and asks a second follow
- **THEN** the answers are `Recorded`, `Alike` and the refusal `held`, the kept set of `atlas` is the first follow alone, and the log gives three asks naming `atlas` in order

#### Scenario: A held ask

- **WHEN** the same test holds `boreas`'s asks, asks to keep a follow of `boreas` on another thread, and then lets it go
- **THEN** the ask answers only after the test lets it go, and answers `Recorded`

### Requirement: The fake merge queue names a conflict's entries and reads an entry by its id

The fake merge queue SHALL take a plan of a conflict contested by the
entries a test names, giving them on the record and the outcome, and a
plan for a submission by its id, a hand's among them, and SHALL answer
read-entry from its record of the branch by the entry's
id, whoever made it, none where no submission to that branch holds the
id, logging each as `read_entry #<id> of <branch>`. It SHALL pass the
merge queue seam's scenarios of a conflict's entries and read-entry
(106, 203; sluice 65).

#### Scenario: A conflict contested by an entry ahead

- **WHEN** the unit test `the_fake_merge_queue_names_a_conflicts_entries_and_reads_one_by_its_id` hands a submission of `bolt/a` to `main` waiting, planned to stay open through every round, plans a submission of `bolt/b` in conflict on `README.md` with that entry, submits `bolt/b` and runs a round, reads the entry of `bolt/a` by its id, lands it and reads it again, then reads an id no submission holds
- **THEN** `bolt/b`'s record and outcome name `README.md` and the entry of `bolt/a`; the reads give it waiting, then landed with its commit, then none; and the log names each `read_entry` (203)

### Requirement: The fake terminal sends each watched agent's exit

The fake terminal SHALL arm a watch on each identity it is asked, logging each arm, and hear an agent's exit when its program ends by a test's kill, its close or a scheduled stop, calling the watch's wake then. A test SHALL be able to hold an exit back and send it later, script a watch with no sender yet, and put a watch's sender out of reach and bring it back. An agent brought back bare SHALL be another run, so a watch hears the start's run gone (`a-fake-is-proved-by-its-seams-suite-alone`).

#### Scenario: Each way an exit is heard

- **WHEN** the test `the_fake_terminal_sends_each_watched_exit` arms watches on agents it then kills, closes, schedules stopped, holds back and sends, scripts with no sender, puts out of reach and brings back, and brings back bare
- **THEN** each watch answers as scripted, each wake is called once at the exit or the loss, a held exit is heard only when sent, and the watch armed after the bare bring-back answers gone

#### Scenario: The seam's scenarios

- **WHEN** the terminal seam's scenarios run against the fake terminal in `the_fake_terminal_passes_the_terminal_scenarios`
- **THEN** the watch's scenarios pass with the others

### Requirement: The fake host reboots

The fake host SHALL give no boot time until a test reboots it, and a reboot SHALL move its clock on a second and give that time as the host's boot, so a start begun before it began before the boot; the fake terminal's agents SHALL stand as the test leaves them, so a test scripts whatever the terminal brings back (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: A reboot

- **WHEN** the test `the_fake_host_reboots` asks a new fake host its boot time, reboots it, and asks again
- **THEN** it gives none, then the time a second after the clock stood before the reboot, which the clock now reads

### Requirement: The fake host's user signs in again

The fake host SHALL give no sign-in time until a test signs its user in again, which SHALL move its clock on a second and give that time as the sign-in, and SHALL be no boot; the fake terminal's agents SHALL stand as the test leaves them.

#### Scenario: A sign-in

- **WHEN** the test `the_fake_hosts_user_signs_in_again` asks a new fake host when its user signed in, signs them in again, and asks again
- **THEN** it gives none, then the time a second after the clock stood before, and still no boot time

### Requirement: The fake host records when it stopped

The fake host SHALL record its shutdown at each reboot, however long it then stands off, and its user's sign-out at each sign-in again, and SHALL record nothing where a test has it lose its power.

#### Scenario: What the fake host recorded

- **WHEN** the test `the_fake_host_records_when_it_stopped` has it lose its power, reboot a quarter of an hour later and sign its user in again
- **THEN** it says that nothing stopped it at the first, and gives the times of the other two alone

### Requirement: The fake terminal scripts that it holds no agent

The fake terminal SHALL hold its agents until a test scripts that it holds none, and then SHALL say so, read every agent's state unknown and refuse every close, while each watch still hears its agent's exit (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: A fake terminal that holds no agent

- **WHEN** the test `the_fake_terminal_scripts_that_it_holds_no_agent` opens an agent, arms its watch, scripts the terminal to hold none, and ends the agent
- **THEN** the terminal says it holds none, reads the agent unknown before and after its end and refuses its close, and the watch hears nothing and then the exit

### Requirement: The fake merge queue goes silent

A test SHALL set the fake merge queue silent with words, and answering again. While it is silent, each read of a repository for status SHALL give the last read that the fake gave of that repository whole, with the time it gave it at and the words, or could not read with the words where it gave none. It SHALL log each read with the bound it was given. The fake fetcher SHALL log the bound of each read of copies for status.

#### Scenario: Silent, then answering

- **WHEN** the test `the_fake_merge_queue_goes_silent` reads a repository, sets the fake silent, changes its copies, reads that repository and another, and sets the fake answering again
- **THEN** the silent read gives the first read's copies with its time and the words, the other repository's is could not read with the words, and the last read gives the changed copies with no last read's time

### Requirement: The fake merge queue's held call can be halted

A gate that a test holds the fake merge queue's submit, take, confirm or read of a repository for status at SHALL be able to halt the calls that wait at it and each that reaches it after, which end as the seam's halted call does. A test SHALL choose whether the fake makes the halted submit's or take's entry all the same.

#### Scenario: Halted, its entry made or not

- **WHEN** the test `a_gate_halts_the_calls_held_at_it` halts a submit held at the fake's gate once with its entry to be made and once without, and a take, a confirm and a read for status that reach a halted gate
- **THEN** each call ends halted, and the fake holds one submission, the first submit's

### Requirement: The fake merge queue gives an open entry back

A test SHALL set the fake merge queue to answer a submit of a branch whose newest entry is open and at the same head with that entry, making none.

#### Scenario: Given back

- **WHEN** the test `the_fake_merge_queue_gives_an_open_entry_back` sets it so and submits a branch twice at one head and once at another
- **THEN** the first two submits answer one entry, and the third a new one

### Requirement: The fake terminal logs each read of a watch

The fake terminal SHALL log each read of a watch it armed as `heard <identity>`, beside the log line of each arm, so a test counts how many times one act read a start's watch (`a-fake-is-proved-by-its-seams-suite-alone`).

#### Scenario: Reads counted

- **WHEN** the test `the_fake_terminal_sends_each_watched_exit` arms a watch on an agent and reads it three times
- **THEN** the fake terminal's log holds one `watch <identity>` line and three `heard <identity>` lines for that agent

#### Scenario: The seam's scenarios

- **WHEN** the terminal seam's scenarios run against the fake terminal in `the_fake_terminal_passes_the_terminal_scenarios`
- **THEN** the watch's scenarios pass with the others

### Requirement: The fake terminal scripts an open with no answer

A test SHALL be able to have the fake terminal's next open or run answer unanswered with words, and then, for that identity, bring up what the open made with no program in it, bring up its agent in a state, or answer that nothing of it runs. Before any of these the state SHALL read unknown and the watch SHALL be out of reach (`a-fake-is-proved-by-its-seams-suite-alone`).

#### Scenario: Each thing an open leaves

- **WHEN** the test `the_fake_terminal_scripts_an_open_with_no_answer` opens three agents unanswered, brings up for the first its place with no program, for the second its agent working, and for the third answers that nothing runs
- **THEN** each open answers unanswered, each state reads unknown and each watch out of reach before its script; after it the first reads stopped with its watch hearing no exit, the second working, and the third's watch hears it gone

### Requirement: The fake merge queue keeps each submission's priority and head

The fake merge queue SHALL log each submit and each take with the priority it was given, and its records SHALL give each entry's priority and head. A submit of a live entry's head at another priority SHALL make a new entry and withdraw that one, as sluice does (`a-submission-carries-its-places-priority`).

#### Scenario: Another priority at the same head

- **WHEN** the test `the_fake_merge_queue_keeps_each_priority` submits a branch at 5, again at 5, and again at 9
- **THEN** the second gives the entry back, the third makes a new one and withdraws the first, and the log holds each priority

### Requirement: The fake merge queue scripts how an entry ends

The fake merge queue SHALL let a test decide an entry by its id, take an entry off its records, decide the open entry between the read before a submit and the submit's answer, lose a submit's answer after it made the entry, and make its read by an id fail (`flume-confirms-an-outcome-only-once-it-acted-on-it`).

#### Scenario: Each scripted

- **WHEN** the test `the_fake_merge_queue_scripts_how_an_entry_ends` scripts each in turn and reads the records
- **THEN** each read gives what was scripted, and the lost answer is a refusal whose entry the records hold

### Requirement: The fake merge queue scripts a request's state

The fake merge queue SHALL answer the read of a request as a test sets it, open, closed, gone, a draft or unreadable, and log each read (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: Each state

- **WHEN** the test `the_fake_merge_queue_scripts_a_requests_state` sets each state and reads the request
- **THEN** the open one is held, the closed, the gone and the draft are not held with words naming which, the last could not be read, and the log holds five reads

### Requirement: The fake merge queue holds a branch

The fake merge queue SHALL let a test hold a branch on a check and a file since a time, naming the entries that it keeps, and end that hold. While it stands, those entries SHALL wait through every round, their records SHALL give the hold, and the inbox of each place that submitted one from its worktree SHALL give one notice until it is confirmed. An entry by name or of a request SHALL have no notice (`a-key-the-tree-does-not-bear-out-holds-the-branch`).

#### Scenario: Held and let go

- **WHEN** the test `the_fake_merge_queue_holds_a_branch` holds `main` with a worktree's entry and one by name, runs a round, ends the hold and runs another
- **THEN** both wait through the first round with the hold on their records, only the worktree's inbox gives a notice, and after the hold ends no inbox gives it, no record has a hold and the second round moves them

### Requirement: The fake agent scripts its channel

The fake agent SHALL script whether its program gives a channel and, for each agent, that the channel is not reached and why. It SHALL keep each line posted to an agent, log each `post <identity> <line>`, and pass the agent seam's notice scenario (`a-fake-is-proved-by-its-seams-suite-alone`).

#### Scenario: A channel scripted

- **WHEN** the test `the_fake_agent_scripts_its_channel` posts to a new fake agent, scripts a channel and posts, then scripts it not reached and posts
- **THEN** the first answers not reached with no channel given, the second is posted and kept, and the third answers not reached with the scripted words, each logged

### Requirement: The fakes stop flume host beside an act

The fakes SHALL stop flume host, in a test, before the event of an act is written, before the act runs and before its end is written, and SHALL start it again over the same stores, each kind of act alike.

#### Scenario: Each stop

- **WHEN** the engine scenario "stops: each act of a place that a stop of flume host cuts off is looked at when it comes back, done once, or again where a repeat changes nothing, and leaves the place as the act with no stop does" stops flume host at each of the three
- **THEN** the fakes count how often the outside had the act done

### Requirement: The fake merge queue hears, and logs what it was asked apart

The fake merge queue SHALL hear each repository's records as they stand, unless a test has it hear nothing. It SHALL log a read of what was heard as `heard <branch>`, apart from each ask, so a test counts the asks of one settle. A read of what was heard SHALL count as an ask only where the records of the branch's base moved since the last read of them.

#### Scenario: A test's count of the asks

- **WHEN** the unit test `the_fake_queue_counts_what_it_is_asked` reads what was heard of an open entry twice, moves its base's records, reads it again, reads a branch submitted nowhere, and has the fake hear nothing
- **THEN** the count of asks is one after the first two reads, two after the third and after the fourth, and the last read says that nothing is heard

### Requirement: The fake claim store is made an older one

The fake claim store SHALL give an agent the variable of its id, and answer a read with the round scripted under that id, else under its origin. Once a test makes it an older store, it SHALL give no variable and read by the origin alone.

#### Scenario: Before and after

- **WHEN** the test `the_fake_claim_store_scripts_rounds_in_turn` scripts one round under `elb-1` and another under its origin, reads both, and then makes the fake an older store and reads again
- **THEN** the first read gives the round of `elb-1`, and the second that of its origin
