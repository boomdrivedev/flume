# Spec Delta

## ADDED Requirements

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
