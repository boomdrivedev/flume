# command-stages Specification

## Purpose
A statechart kind's command stage: a stage that runs one command its kind declares in place of an agent, filled from the launch's parameters, run through the terminal by flume's launcher, ended by its recorded exit and the place's branch, its failure taken on as the kind says or waited on, and run again by a retry.

## Requirements

### Requirement: flume binds the command template

flume SHALL bind a second template, `command`, beside `stage`, a statechart of flume's own in weir's format. Its region `run` SHALL start at `working`, plan `start_sessions` there until `stage.started` proves it, and move to the final state `passed` or `failed` that `stage.end` names. A state whose `machine` is `command` SHALL be a command stage (`a-statechart-kind-composes-the-templates-rules-and-atoms-flume-binds`, `each-atom-is-bound-to-one-operation-of-one-seam`).

#### Scenario: The command template's ends

- **WHEN** a command stage's `stage.end` reads `passed`, and in another place `failed`
- **THEN** each stage's region `run` moves to the final state of that name at that settle's tick, and the kind's `{ final = "<end>" }` transition reads it at the next tick, which the same settle takes

### Requirement: A command stage declares its command

A command stage's `params` SHALL give `command`, its program and then its arguments, as a list of words, and MAY give `max_send_backs`. A program word that holds `/` SHALL name a file relative to the declaration's own folder, as a prompt's path does. Any other program word SHALL name a program that the host user's login environment finds by its name (`a-command-stage-runs-one-declared-command-in-place-of-an-agent`).

#### Scenario: A program beside the repository's declaration

- **WHEN** a repository's `.config/flume.toml` declares update@1, whose state `main.move` runs `command = ["bin/move", "--level", "{{params}}"]`, and the repository holds `.config/bin/move`
- **THEN** the launch is taken, and the run's program is `.config/bin/move` within the place, its arguments `--level` and the path of the place's parameters

### Requirement: A command stage flume cannot run is refused

A launch SHALL be refused, naming the command stage and making nothing, where the stage gives no command or an empty one, names a program by an absolute path or a path through `..`, names a program file that is not where its declaration's folder puts it, names a part other than `{{params}}`, or gives `agents`, `join`, `deliverables`, `prompt` or `on_fail` (`flume-refuses-a-launch-that-asks-for-more-than-it-runs`, `a-launch-makes-one-place-whole-or-leaves-nothing`).

#### Scenario: A program outside the declaration's folder

- **WHEN** update@1's `main.move` runs `/usr/local/bin/move`, then in another launch `../bin/move`, then in a third `bin/gone`, which the repository does not hold
- **THEN** each launch is refused naming `main.move` and the program, and nothing is made

#### Scenario: A part or a parameter a command does not take

- **WHEN** update@1's `main.move` runs `bin/move {{brief}}`, and in another launch gives `prompt = "prompts/move.md"` beside its command
- **THEN** the first is refused naming `main.move` and `{{brief}}`, the second naming `main.move` and `prompt`, and nothing is made

#### Scenario: No command

- **WHEN** a state whose `machine` is `command` gives no `command`
- **THEN** its launch is refused naming the state and `command`, and nothing is made

### Requirement: A command is filled from the launch's parameters alone

Each word of a command SHALL have `{{params}}` filled with the absolute path of the place's own `params` file, and nothing else filled. flume SHALL put no word of the parameters in a command's words, a prompt or an event, and SHALL run no word of a command through a shell's reading (`a-launch-carries-parameters-that-flume-never-reads`).

#### Scenario: The run's words

- **WHEN** update@1 is launched with a parameters file
- **THEN** the run's words are the program's path, `--level` and the path of the place's `params`, and neither the run's prompt nor any event committed holds the parameters' text

### Requirement: A command's run takes no room, no account and no prompt

A command stage's one session SHALL start at the settle that records it, whatever the host's bound and its stream's. It SHALL take no room, no account and no points, and SHALL have no prompt and no agent's settings. It SHALL count against no bound of agents, and no agent's start SHALL wait for it (`how-many-agents-run-at-once-is-the-hosts-fact-and-flume-keeps-to-it`).

#### Scenario: A host whose bound is spent

- **WHEN** update@1 is launched with parameters on a host whose bound of one is spent by another place's working agent
- **THEN** the move's run starts at that launch, takes no account, sends no prompt and opens no agent, and the host's queue counts one agent running

### Requirement: A command's run is a start of its own

A command's run SHALL start under a fresh identity that names its session and its start's number, with a fresh secret. Its start's record SHALL be marked a command's, and SHALL name its program and no account. flume SHALL commit the run's `StageStarted` before the terminal runs it, as for any start (`each-agent-carries-an-identity-that-no-other-live-agent-carries`, `an-act-is-done-only-after-its-event-is-committed`).

#### Scenario: The run's start

- **WHEN** update@1 is launched with parameters over the fakes
- **THEN** the session `main.move#1/1` holds start 1, marked a command's with no account, and the fake drive store's log holds its `StageStarted` before the fake terminal's run

### Requirement: The stream's terminal runs a command as a program

flume SHALL ask the stream's terminal to run the start's run script in the place, as a program of a pane or a block, and never to open it as an agent. The script SHALL run flume's launcher with the command's words, keep the command's output whole in `ran/<identity>/output.log` of the place's own folder, and then tell flume the command's exit (`a-command-stage-runs-one-declared-command-in-place-of-an-agent`, `each-stream-runs-its-agents-in-its-own-terminal-and-an-agent-stays-where-it-opened`).

#### Scenario: One run, no agent

- **WHEN** update@1 is launched with parameters over the fakes
- **THEN** the fake terminal logs one run and no open, and the run's command is `/bin/sh` and the start's run script, which holds flume's launcher by its absolute path, the program's path and the path of the place's `params`, each quoted whole

### Requirement: A run delivers on its exit and its commit

A run SHALL be begun once its launcher's word that the start matched stands, and delivered once its recorded exit is 0 and the place's branch holds a commit made since it started (`a-deliverable-counts-only-when-made-since-its-stage-started`).

#### Scenario: A move that commits

- **WHEN** update@1's move runs, its launcher's word stands, it commits on the place's branch and its exit 0 is recorded
- **THEN** the move's session is delivered, `main.move` passes, and the place goes on to its next state

### Requirement: A run that commits nothing delivers where its kind takes its exit 0

A run that exited 0 with nothing committed SHALL be delivered where a transition of its state reads the exit 0 and takes it: its kind says by that transition that the command makes no commit. It SHALL count as no failure taken (`a-command-stage-runs-one-declared-command-in-place-of-an-agent`, `a-command-stages-failure-goes-on-only-where-its-kind-reads-it`).

#### Scenario: A command that makes no commit

- **WHEN** the move of a kind that lands nothing reads exit 0 to its final state, and its run exits 0 with nothing committed
- **THEN** the move's session is delivered, and the place's work is over as `done` with no caller's word

### Requirement: A run fails on its exit, an empty run, a start that differs or a stop

A run SHALL fail where its recorded exit is not 0, it exited 0 with nothing committed and no transition of its state takes that exit, its launcher's word says it began otherwise than recorded, or the terminal reads it stopped with no exit recorded. A reading the terminal cannot make SHALL fail nothing (`flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`).

#### Scenario: A move that commits nothing

- **WHEN** update@1's move, whose state reads no exit, exits 0 with nothing committed since it started
- **THEN** the move's session is failed, its words saying it exited 0 and committed nothing

#### Scenario: A run that began otherwise, and one that stopped with no exit

- **WHEN** update@1's move's launcher records that the start began otherwise than recorded, and in another place the terminal reads the move's run stopped with its launcher's word standing and no exit recorded
- **THEN** each move's session is failed, its words saying why

#### Scenario: A terminal that reads nothing

- **WHEN** update@1's move runs through a terminal that reads its run's state as unknown, and no exit is recorded
- **THEN** the move's session stays begun, and nothing fails it

### Requirement: A run that a stop cut off fails with the stop's words

A run that the computer's stop or its user's sign-out ended with no exit told, or with the exit of a signal that a stop sends, SHALL fail with words that say so in place of how it exited. Its end SHALL keep its output's path. An exit that the kind takes SHALL be taken as any other.

#### Scenario: A command cut off by a restart

- **WHEN** the engine scenario `cut off: a command that the computer's stop or a sign-out cut off, in the middle of its run, before it began or just before flume host ended, says so in status and in the question, and one that failed by itself does not` reboots the fake host while update@1's move runs
- **THEN** the move's session is failed, its words saying "The computer restarted while the command ran."

### Requirement: A run's exit is read again once its program is gone

A run SHALL be read stopped with no exit recorded only where no exit stands at a read made after the settle heard its program gone, with what the run left taken in first (`a-commands-run-script-keeps-its-output-and-tells-its-exit`).

#### Scenario: An exit told in each order with the program's end

- **WHEN** update@1's move commits and its program ends just after a settle's first read of its exit, 0, which is told before that read, between it and the program's end, after the program is heard gone, after the second read, once the run is judged, and in another place never
- **THEN** the first three are delivered with exit 0; the next two are failed once, and status gives their exit 0 with words saying it was told only once the run was judged; and the last is failed with no exit at that same settle

#### Scenario: An exit left as a message

- **WHEN** the test `a_commands_exit_and_its_programs_end_in_each_order` leaves a run's exit and has it taken in before its program's end is heard, leaves it to stand as that end is judged, and leaves it once the run was judged
- **THEN** the first two runs are delivered with exit 0, the last stays failed with status giving exit 0, and no message stands

#### Scenario: A command that ends at once

- **WHEN** the test `a_command_that_ends_at_once_is_delivered_each_time` has a run that committed leave its exit and end at once while settles read it, forty times over
- **THEN** each run is delivered with exit 0

### Requirement: An exit told once its run was judged is given and judges nothing

`flume host` SHALL keep in the run's folder an exit told once its run was judged stopped with no exit recorded, and status SHALL give it. It SHALL judge nothing again, and an exit of a run that is over in any other way SHALL be refused (`status-reads-each-fact-where-it-lives-and-changes-nothing`).

#### Scenario: An exit told after the judgement

- **WHEN** update@1's move is judged stopped with no exit recorded, its exit 0 is then told, and the place settles again
- **THEN** the move stays failed with its one end, and status gives exit 0, its words saying it was told only once the run was judged

### Requirement: A program that is missing is named with where it was looked for

Where a command's program is not found, its run SHALL end with exit 127 and words that name the program and where it was looked for: the folders of the start's `PATH`, or the program's own path where its command gives one. A kind that takes the exit SHALL have the same words. They SHALL say nothing of a setup (`a-command-stage-runs-one-declared-command-in-place-of-an-agent`).

#### Scenario: A program that is missing

- **WHEN** the engine scenario `command stages: a_program_that_is_missing` has a launcher that did not find its program, for a kind that takes the exit and one that does not
- **THEN** each end names the program and the folders of the `PATH`

### Requirement: A failed run is an end that status gives

A failed run SHALL be an end, `failed`, recorded once and delivered to the place's recipients as any end is. Its words SHALL name the session, how its command exited and its output's path, and never what the output holds. Status SHALL give the run's state, its exit and its output's path (`status-reads-each-fact-where-it-lives-and-changes-nothing`).

#### Scenario: A move that exits 2

- **WHEN** update@1's move exits 2 with nothing committed
- **THEN** the move's session reads `failed`, status gives its exit 2 and its `output.log`'s path, its end is pending for the place's recipients, and its words say that `main.move#1/1` exited with 2 and where its output lies

### Requirement: An exit that a kind takes is no failure

A run whose exit a transition of its state reads and takes SHALL be `exited`, or `delivered` for an exit 0, never `failed`, in status, its JSON, its end and the words its recipients get: `exited with <code>, went to <the state>`. Its `ran` SHALL give that state as `went_to`. A run that no such transition takes, as one taken by `failed`, SHALL be `failed`, with its words (`a-command-stages-failure-goes-on-only-where-its-kind-reads-it`).

#### Scenario: An exit that its kind takes

- **WHEN** update@1's `main.move` reads exit 4 to its final state `passed`, and its run exits 4
- **THEN** status gives the run `exited`, its `went_to` `passed`, its end's words and its delivery say `exited with 4, went to passed`, and none of them says `failed`

#### Scenario: An exit 0 that its kind takes

- **WHEN** update@1's `main.move` reads exit 0 to `passed`, and its run exits 0 with nothing committed
- **THEN** its run is `delivered`, and its end says `exited with 0, went to passed`

#### Scenario: In the person's form

- **WHEN** the unit test `an_exit_that_its_kind_took_reads_as_no_failure` renders a run that exited with 4 and went to `passed`
- **THEN** its line gives `exited with 4, went to passed` and no line says `failed`

### Requirement: The store holds an exit taken as a failed run's end

flume's store SHALL hold the end of a run whose exit its kind took with the outcome `failed`, as any run that exits so, or `delivered` for an exit 0, and the end's words there SHALL say where the exit went (`a-failed-command-run-ends-in-version-two-of-flumes-store`).

#### Scenario: The outcome stored

- **WHEN** update@1's `main.move` reads exit 4 to `passed`, and its run exits 4
- **THEN** the store holds its `StageEnded` with the outcome `failed`, and status, read from the store, gives `exited with 4, went to passed`

### Requirement: The kind takes a failure on within its bound

`stage.end` SHALL read `failed` for a command stage whose run failed only where its state has a transition reading that end and the stage's failures taken are fewer than its `max_send_backs`, flume's own where it names none. The stage the kind enters next that runs agents SHALL start its sessions with the failure's words.

#### Scenario: The fix starts with the failure

- **WHEN** update@1's move exits 2, its state reads `{ final = "failed" }` to `main.fix`, a stage of one agent, and no failure was taken before
- **THEN** `main.fix`'s session starts with a prompt that holds the brief and the move's failure, and the fix's delivery passes the place on to its submission

### Requirement: A failure no stage takes waits on its caller

Where a command stage's run failed, no transition of its state reads `failed` or its failures taken reached its bound, and no transition takes its exit within the bound or to an end of the kind, the stage SHALL keep working and the place SHALL wait on its caller for a failed command stage, with the failure's words, and stall after five minutes as any wait does (`a-place-that-waits-on-its-caller-says-which-move-and-stalls-after-five-minutes`).

#### Scenario: Past its bound

- **WHEN** update@1's `main.move` gives `max_send_backs = 1`, its first failure is taken to the fix, and its run fails again
- **THEN** `main.move`'s template region stays `working`, the place waits on its caller for the failed command stage with the second failure's words, and is stalled five minutes later

#### Scenario: A kind that takes no failure

- **WHEN** a kind's command stage has no transition reading `failed`, and its run fails
- **THEN** the place waits on its caller for the failed command stage at once

### Requirement: A retry runs a command again

A retry naming a command stage by its path or its session SHALL run its command again from the place's head under the session's next start, ending a run that works first with no force. A retry with words SHALL be refused, naming the stage as a command stage, since a command takes no prompt (`a-retry-runs-the-stage-it-names-afresh-with-its-words`).

#### Scenario: A retry with words, then without

- **WHEN** update@1's move failed past its bound, and its caller retries `main.move` with words, then with none
- **THEN** the first is refused naming `main.move#1/1` as a command stage, and the second runs the command again under start 2, which commits its own `StageStarted`

### Requirement: A caller's stop ends a command's run

A caller's stop SHALL end a command stage's run whether or not it works, with no force, since it is no agent. The run SHALL read stopped, and the stage SHALL neither end nor move on, its place waiting on its caller for a retry or a drop (`a-stop-ends-the-agent-and-nothing-else`).

#### Scenario: A stop and a retry

- **WHEN** update@1's move runs, its launcher's word standing, and its caller stops the place with no force
- **THEN** the stop is taken, the terminal closes the run, the move's session reads stopped, its template region stays `working`, and a retry naming `main.move` runs the command again

### Requirement: A command's run is given its place's id

flume SHALL give each command stage's run `FLUME_PLACE_ID` in its environment, beside `FLUME_AGENT`, `FLUME_PLACE` and `FLUME_STAGE`: the place's id in flume's store, which status gives as the place's `store_id` and the run's `StageStarted` names as its place. The run's start's record SHALL hold the digest of `FLUME_PLACE_ID` beside theirs, and no value (`a-place-is-named-in-flumes-store-by-its-trace`, `a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`).

#### Scenario: The run's place id

- **WHEN** update@1 is launched with parameters over the fakes
- **THEN** the fake terminal's run of `main.move#1/1` gives `FLUME_PLACE_ID` the place's `store_id` as status gives it, which the place's `StageStarted` in the fake drive store's log names as its place, and the start's record names `FLUME_AGENT`, `FLUME_PLACE`, `FLUME_PLACE_ID` and `FLUME_STAGE`, each by a digest

### Requirement: The command reads its place's id

flume's launcher SHALL keep `FLUME_PLACE_ID` in the environment of the command it becomes, removing only `FLUME_AGENT` and `FLUME_SECRET`, so the command and each process it starts read the place's id. A run whose `FLUME_PLACE_ID` is missing or differs from its record SHALL have begun otherwise, run nothing, and name the variable and none of its value (`flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`).

#### Scenario: The command's environment

- **WHEN** a command stage's program writes its environment to a file and exits, and its run's printed line is run as a person runs it
- **THEN** the file gives `FLUME_PLACE_ID` the place's `store_id` as `flume status --json` gives it, and neither `FLUME_AGENT` nor `FLUME_SECRET`

#### Scenario: Another place's id

- **WHEN** a command stage's run's environment file gives `FLUME_PLACE_ID` another id before its printed line is run
- **THEN** the program does not run, the launcher exits non-zero, and its word in `launched.json` reads not matched, naming `FLUME_PLACE_ID` as the variable that differed and holding none of either id

### Requirement: A command's run whose open went unanswered holds its stage

A command's run whose open went unanswered SHALL fail its stage in words that say the terminal did not answer, and SHALL count in no room. flume SHALL end what the open left as soon as it is found, with no force and no quiet to wait for, and SHALL start no other run of the stage before the terminal has answered that nothing of it runs (`a-command-stage-runs-one-declared-command-in-place-of-an-agent`).

#### Scenario: A run that comes up late

- **WHEN** the engine scenario `late opens: a command's late run is ended before another runs` starts a command stage whose run goes unanswered, its kind taking the failure back to the same stage, and the fake terminal then brings the run up
- **THEN** the stage fails naming the terminal's words, no second run starts while the first is unread, a settle closes the late run once found, and the second run starts only after its exit

### Requirement: A command's run after a conflict is given the revision tested against

While the place's newest submission stands in conflict, flume SHALL give each command stage's run, a retry's among them, `FLUME_CONFLICT_REVISION` in its environment: the base's revision that the merge queue tested against. A run started at any other time SHALL be given no such variable. flume SHALL merge, rebase and commit nothing itself (`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`, `flume-never-keeps-a-place-current-with-its-base`).

#### Scenario: A conflict runs the move again

- **WHEN** update@1's state `passed` sends a conflict to `main.move`, its first move commits, and the merge queue finds the place's first submission in conflict
- **THEN** the fake terminal's run of `main.move#1/1` gives no `FLUME_CONFLICT_REVISION`, its run of `main.move#2/1` gives it the base's revision that the merge queue tested against, no agent opens, and the fakes record no merge, rebase or commit of flume's

#### Scenario: The move made again is submitted again

- **WHEN** the run of `main.move#2/1` commits on the place's branch and exits 0
- **THEN** the place is submitted a second time with no caller's act and no agent opened, and its goings-back are one

#### Scenario: A failed submission gives no revision

- **WHEN** update@1's state `passed` sends a failed submission and a conflict to `main.move`, the first submission conflicts and the second fails
- **THEN** the run of `main.move#2/1` gives `FLUME_CONFLICT_REVISION` and the run of `main.move#3/1` gives none

#### Scenario: A retry after a conflict

- **WHEN** the run of `main.move#2/1` failed past the move's bound, and the caller retries `main.move`
- **THEN** its command runs again under start 2, and that run gives `FLUME_CONFLICT_REVISION` the same revision

### Requirement: The start's record holds the conflict's revision by its digest

The start's record of a run that is given `FLUME_CONFLICT_REVISION` SHALL hold the variable's digest beside those of the run's other variables, and no value. A run that begins without it, or with another revision, SHALL have begun otherwise and run nothing (`a-start-records-what-its-agent-runs-under-and-takes-only-a-matching-word`).

#### Scenario: A run that lost its revision

- **WHEN** flume's launcher asks for the start of `main.move#2/1`, run after a conflict, with every variable of the run but `FLUME_CONFLICT_REVISION`
- **THEN** its word reads not matched, names `FLUME_CONFLICT_REVISION` alone as the variable that differed, and holds no revision

### Requirement: The kind's agent takes over a conflict its command failed on

Where a command stage's run fails while the place's newest submission stands in conflict, and no agent was given the conflict's words, the next stage that runs agents SHALL start with those words, the files contested and the revision tested against among them, and then the command's failure.

#### Scenario: The move fails after a conflict

- **WHEN** the run of `main.move#2/1`, run after a conflict, exits 2, and `main.move` sends its failure to `main.fix`
- **THEN** `main.fix`'s one agent starts with a prompt that holds the merge queue's words, the files contested, the base's revision tested against, and then that `main.move#2/1` exited with 2 and where its output lies

#### Scenario: A move that fails before any conflict

- **WHEN** the run of `main.move#1/1` exits 2 before the place was ever submitted
- **THEN** `main.fix`'s prompt holds the move's failure and no word of a conflict

### Requirement: A conflict its command took in is told to no later agent

Once a command stage's run that was given a conflict's revision delivers and its stage passes, flume SHALL give the conflict's words to no stage entered after it.

#### Scenario: A stage of agents after the move

- **WHEN** a kind sends a conflict to `main.move`, whose pass goes on to `main.check`, a stage of one agent, and the move run after the conflict delivers
- **THEN** `main.check`'s agent starts with a prompt that holds no word of the conflict

### Requirement: A command's tries after a conflict keep to the kind's limit

A conflict that a kind sends to a command stage SHALL count as one going-back of the submission, as one sent to an agent does. Where the kind's transitions take a conflict no further, the place SHALL wait on its caller with the merge queue's words. A kind that sends a conflict to a stage of agents SHALL run that stage as before (`a-failed-submission-sends-the-place-back-to-its-kinds-fix-stage-within-its-bound`).

#### Scenario: Conflicts past the kind's limit

- **WHEN** update@1's state `passed` sends a conflict to `main.move` while `place.submissions` is at most 2, and the merge queue finds the place's first three submissions in conflict
- **THEN** the move runs three times, no fourth run starts, the place's goings-back are two, and the place waits on its caller with the third conflict's words

#### Scenario: A kind that sends a conflict to its agent

- **WHEN** update@1's state `passed` sends a conflict to `main.fix`, and the merge queue finds the place's first submission in conflict
- **THEN** `main.fix`'s agent starts with the merge queue's words, the files contested and the revision, and `main.move` does not run again

### Requirement: A kind takes a failure on by its exit

A failed run's exit SHALL be read by its state's transitions within the stage's bound, while its failures taken are fewer than it, or once its failure was taken. A failure taken by its exit SHALL count once as one taken by `failed` does, and its words SHALL go to the stage that runs agents next (`a-command-stages-failure-goes-on-only-where-its-kind-reads-it`).

#### Scenario: An exit sent to an agent

- **WHEN** a kind's `main.move` reads only `{ ev = "stage.exit", is = 2 }`, to `main.fix`, and its run exits 2
- **THEN** `main.fix`'s agent starts with the failure's words, and status gives one failure of `main.move` taken

#### Scenario: Past the bound by its exit

- **WHEN** that kind gives `max_send_backs = 1`, its fix leads back to `main.move`, and the move exits 2 again
- **THEN** no agent starts, and the place waits on its caller for the failed command stage

#### Scenario: An exit that nothing takes

- **WHEN** that kind's move exits 5
- **THEN** the place waits on its caller for the failed command stage at once

### Requirement: An exit that ends the work has no bound

Past the stage's bound, a failed run's exit SHALL be read where the tick that reads it takes the stage to a final state of a top region of the kind, since such an exit asks for no other try. A transition on `failed`, and one to the final state of a nested region, SHALL keep the bound (`a-command-stages-failure-goes-on-only-where-its-kind-reads-it`).

#### Scenario: Nothing left to do past the bound

- **WHEN** update@1's `main.move` gives `max_send_backs = 1`, reads exit 4 to its final state `passed` and any other failure to `main.fix`, `passed` sends a conflict to `main.move`, the move's first run fails and is fixed, the submission conflicts, and the move's next run takes the conflict in, leaves no change and exits 4
- **THEN** the place's work is over as `done`, and nothing more is submitted

#### Scenario: Two exits past the bound

- **WHEN** a kind's `main.move` gives `max_send_backs = 1`, reads exit 4 to its final state `passed` and exit 2 to `main.fix`, its one failure was taken, and its run exits 2
- **THEN** no agent starts, and the place waits on its caller for the failed command stage

#### Scenario: A failure to a final state past the bound

- **WHEN** a kind's `main.move` gives `max_send_backs = 1`, reads `{ final = "failed" }` to a final state, its one failure was taken, and its run fails again
- **THEN** the place waits on its caller for the failed command stage

#### Scenario: A nested region's final state past the bound

- **WHEN** a command stage in a region nested in a state gives `max_send_backs = 1`, reads exit 4 to that region's final state, its one failure was taken, and its run exits 4
- **THEN** the stage keeps working, and the place waits on its caller for the failed command stage
