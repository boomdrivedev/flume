## MODIFIED Requirements

### Requirement: herdr runs the program the settings name

The herdr profile SHALL lead the pane's `PATH` with a folder of the start's own linking the kind's name to the program the settings name, or to flume's launcher where the command carries its words. It SHALL give the pane the host user's login environment under the agent's and a shell of the start's own that reads no startup file, and SHALL close and refuse, naming what ran, a start whose pane runs any other program (`a-start-opens-only-where-the-terminal-runs-the-program-the-settings-name`).

#### Scenario: Startup files that put another program first

- **WHEN** the host user's login shell is zsh, bash or sh, and its every startup file puts another `claude` ahead of the start's own folder on `PATH`
- **THEN** the pane's shell reads none of them, and the program the settings name starts

#### Scenario: A program that runs another in its place

- **WHEN** the program the settings name execs another `claude`
- **THEN** the start is closed and refused, naming the program that ran

### Requirement: The printed command

The printed-command profile SHALL answer open with the command, its prompt carried in it, for a person to run in the place, the launcher's words leading the program and its arguments where the command carries them; refuse send and close; tidy nothing and show nothing; read the agent stopped only once the agent's own record says its session ended (134); give no screen (136); and settle nothing (32, 38, 122, C.5).

#### Scenario: A tell under the printed command

- **WHEN** a caller tells a place's agent under the printed command
- **THEN** the tell is refused with nothing typed (53)

#### Scenario: Seam scenarios over the printed command

- **WHEN** the terminal seam's scenarios run against the profile
- **THEN** each passes, its refusals among them

#### Scenario: The launcher's line

- **WHEN** the profile test `the_printed_command_prints_the_launchers_line` opens a command of `amp` naming the launcher `/opt/flume/bin/flume` with `ack launched --`
- **THEN** its line runs `/opt/flume/bin/flume ack launched -- amp` in the place under the command's environment file

## ADDED Requirements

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

The herdr profile SHALL read, by `pane process-info` within its bound, the process in the agent's pane's foreground that runs the program its open checked, by its id. It SHALL read nothing where no foreground process runs it or the pane is gone, and unknown, in herdr's words, where herdr does not answer or where the agent's record, written before, names no program (`the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`).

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

herdr's watched send SHALL answer the turn seen on herdr's answer; the turn not seen, in herdr's words, on `agent_prompt_stalled` or `timeout`; and a refusal, in herdr's words, on any other refusal, on a pane gone, or on no answer within its bound (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: No turn seen

- **WHEN** the tools test `herdrs_watched_send_reads_no_turn` sends `go` by the watched send to a stand-in reported to herdr as `amp` that reads a line and tells herdr nothing, and then `again`
- **THEN** each answers the turn not seen, naming `agent_prompt_stalled`, the held input is cleared before the second, and nothing is left typed
