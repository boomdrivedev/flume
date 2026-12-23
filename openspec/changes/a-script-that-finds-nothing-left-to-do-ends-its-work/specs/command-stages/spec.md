# Spec Delta

## ADDED Requirements

### Requirement: A command stage may name the exit that says nothing was left to do

A command stage's `params` MAY give `nothing_exit`, the exit code by which its command says that nothing was left to do. A launch SHALL be refused, naming the stage and `nothing_exit` and making nothing, where the code lies outside 3 to 123, or where a stage of agents gives it (`flume-refuses-a-launch-that-asks-for-more-than-it-runs`).

#### Scenario: An exit a failure can give

- **WHEN** update@1's `main.move` gives `nothing_exit = 0`, then in other launches 2, 124 and -1
- **THEN** each launch is refused naming `main.move`, `nothing_exit` and the codes it may be, and nothing is made

#### Scenario: A stage of agents that names an exit

- **WHEN** update@1's `main.fix`, a stage of one agent, gives `nothing_exit = 3`
- **THEN** the launch is refused naming `main.fix` and `nothing_exit`, and nothing is made

#### Scenario: The codes at the bounds

- **WHEN** update@1's `main.move` gives `nothing_exit = 3`, and in another launch 123
- **THEN** each launch is taken

### Requirement: A script that finds nothing left to do ends its place's work

Where a command stage's run began as recorded and exits with its `nothing_exit`, and the place's branch holds no commit of its own, flume SHALL make the place's work over as `done`, whether or not its kind lands, in the write that ends the run. It SHALL submit nothing, start nothing more in the place, and tidy it as any place whose work is over (`a-bump-holds-one-version-and-its-script-makes-it-again-on-a-conflict`).

#### Scenario: A move with nothing to move

- **WHEN** update@1, a kind that lands, gives its move `nothing_exit = 3`, takes its failures to `main.fix`, and the move's run exits 3 with nothing committed
- **THEN** the place's work is over as `done` with no caller's act, no agent opens, the merge queue is asked for no submission, the store holds `PlaceEnded` `done`, and the place's worktree and branch are removed

#### Scenario: A kind that does not land

- **WHEN** a kind that does not land, whose one stage is a command with `nothing_exit = 3`, runs it and it exits 3 with nothing committed
- **THEN** the place's work is over as `done` with no caller's act

#### Scenario: A settle repeated

- **WHEN** the place is settled again after its work ended so
- **THEN** no second end is recorded and nothing more is committed to the store

#### Scenario: A store that refuses the end

- **WHEN** the fake drive store refuses the place's end while the move's exit 3 is read, and then takes events again
- **THEN** the place stays live with no agent opened and nothing submitted, and the next settle makes its work over as `done`

### Requirement: Whoever launched the place reads that nothing was left to do

The end of a run that found nothing left to do SHALL read `finished`, be recorded once before the end of the place's work, and be delivered to the place's recipients as any stage's end is, a role's address among them. Its words SHALL name the session, its exit and its output's path, and say that nothing was left to do. A notice of it SHALL say so too (`each-end-is-a-delivery-owed-to-each-recipient-until-it-confirms-it`).

#### Scenario: A launcher in a pane

- **WHEN** update@1 is launched with the recipient `ops`, which waits in the fake terminal, and its move exits 3, its `nothing_exit`, with nothing committed
- **THEN** `ops` gets one notice, which says that `main.move#1/1` finished with nothing left to do; its inbox gives the run's end `finished` with the exit 3, the output's path and words that say nothing was left to do, and then `over/done`; and the store holds the run's `StageEnded` `finished`

#### Scenario: A launcher that waits

- **WHEN** a caller waits on the place while its move exits 3 so
- **THEN** the wait answers with the run's end `finished` and exits 0

#### Scenario: A role alone

- **WHEN** the place's one recipient is a role's address
- **THEN** the run's end is pending for that address, and the tidied place's record stays until it is confirmed

### Requirement: Work that holds a change of its own is never ended by its script

Where the place's branch holds a commit that the base's revision it was cut from does not, a run that exits with its `nothing_exit` SHALL fail, as on any other exit that is not 0. The failure's words SHALL also say that the exit stands for nothing left to do and that the branch holds a change of its own (`a-command-stages-failure-goes-on-only-where-its-kind-reads-it`).

#### Scenario: A move that committed

- **WHEN** update@1's move, whose `nothing_exit` is 3, commits on the place's branch and exits 3
- **THEN** the run reads `failed`, `main.fix`'s agent starts with words that give the exit 3 and the change of its own, and the place's work is not over

#### Scenario: A change from an earlier stage

- **WHEN** a kind's stage of agents delivers a commit, and the command stage after it, which takes no failure on, exits with its `nothing_exit` and commits nothing
- **THEN** the run reads `failed`, the place waits on its caller for the failed command stage, and the branch keeps the commit

#### Scenario: A move run again after a conflict

- **WHEN** update@1's state `passed` sends a conflict to `main.move`, the place's first submission conflicts, and the move run again exits with its `nothing_exit`
- **THEN** the run reads `failed` and the place's work is not over

### Requirement: The work ends once nothing else of the place runs

While another session of the place has a live start, a run that exited with its `nothing_exit` and whose place holds no commit of its own SHALL stay begun, and flume SHALL read it again once that start ended. Another command's run that recorded its exit SHALL hold nothing back (`flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: An agent works side by side

- **WHEN** a kind runs a command stage and a stage of one agent side by side, and the command exits with its `nothing_exit` while the agent works
- **THEN** the place's work is not over and the agent is not ended; once the agent stopped with nothing committed, the next settle makes the work over as `done`

#### Scenario: The agent commits first

- **WHEN** in such a place the agent commits on the branch before it ends
- **THEN** the command's run reads `failed` and the place's work is not over

#### Scenario: Two commands side by side

- **WHEN** a kind runs two command stages side by side, and both exit with their `nothing_exit` before the place is settled
- **THEN** one settle makes the work over as `done`

### Requirement: Any other end of a command stays as it was

A run that exits with a code other than its `nothing_exit`, exits 0 with nothing committed, began otherwise than recorded or stopped with no exit recorded SHALL end as it does for a kind that names no `nothing_exit`. A kind that names none SHALL end no place's work by an exit.

#### Scenario: Other ends beside the parameter

- **WHEN** update@1's move names `nothing_exit = 3` and, in one place each, exits 2, exits 0 with nothing committed, and exits 0 with a commit
- **THEN** the first two read `failed` and go to `main.fix`, and the third is delivered and submitted

#### Scenario: A kind that says nothing of it

- **WHEN** update@1's move names no `nothing_exit` and exits 3 with nothing committed
- **THEN** the run reads `failed`, and `main.fix`'s agent starts with the failure

#### Scenario: A start that differed

- **WHEN** the launcher's word says that the move began otherwise than recorded, and its recorded exit is its `nothing_exit`
- **THEN** the run reads `failed`, and the place's work is not over

## MODIFIED Requirements

### Requirement: A command stage declares its command

A command stage's `params` SHALL give `command`, its program and then its arguments, as a list of words, and MAY give `max_send_backs` and `nothing_exit`. A program word that holds `/` SHALL name a file relative to the declaration's own folder, as a prompt's path does. Any other program word SHALL name a program that the host user's login environment finds by its name (`a-command-stage-runs-one-declared-command-in-place-of-an-agent`).

#### Scenario: A program beside the repository's declaration

- **WHEN** a repository's `.config/flume.toml` declares update@1, whose state `main.move` runs `command = ["bin/move", "--level", "{{params}}"]`, and the repository holds `.config/bin/move`
- **THEN** the launch is taken, and the run's program is `.config/bin/move` within the place, its arguments `--level` and the path of the place's parameters

### Requirement: A run fails on its exit, an empty run, a start that differs or a stop

A run SHALL fail where its recorded exit is not 0 and does not end its place's work as its kind's `nothing_exit`, it exited 0 with nothing committed, its launcher's word says it began otherwise than recorded, or the terminal reads it stopped with no exit recorded. A reading the terminal cannot make SHALL fail nothing (`flume-judges-a-start-by-the-agents-own-word-never-by-what-started-it`).

#### Scenario: A move that commits nothing

- **WHEN** update@1's move exits 0 with nothing committed since it started
- **THEN** the move's session is failed, its words saying it exited 0 and committed nothing

#### Scenario: A run that began otherwise, and one that stopped with no exit

- **WHEN** update@1's move's launcher records that the start began otherwise than recorded, and in another place the terminal reads the move's run stopped with its launcher's word standing and no exit recorded
- **THEN** each move's session is failed, its words saying why

#### Scenario: A terminal that reads nothing

- **WHEN** update@1's move runs through a terminal that reads its run's state as unknown, and no exit is recorded
- **THEN** the move's session stays begun, and nothing fails it
