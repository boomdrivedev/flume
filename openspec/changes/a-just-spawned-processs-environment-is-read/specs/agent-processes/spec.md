## MODIFIED Requirements

### Requirement: The real host reads a process's environment

The real host SHALL read the environment a process of the host's user started with, as the host's process table gives it, and SHALL read none for a process it may not read or that has ended.

#### Scenario: A child's environment read

- **WHEN** the host test `a_processs_environment_is_read` starts `sleep` with `FLUME_TEST_MARK=here`, waits until the child runs a program other than the test's, and reads its environment, then reads the environment of a process ID that names no process
- **THEN** the first holds `FLUME_TEST_MARK=here`, and the second is none

## ADDED Requirements

### Requirement: The real host reads a process caught in its exec once the exec lays out its environment

On Linux, where the host's process table shows a process caught in its exec, with memory but no code yet and an empty environment, the real host SHALL read the process again until the exec has laid out its environment, for up to one second, and SHALL read none for it after that (`every-process-of-a-stages-agent-ends-with-the-agent`).

#### Scenario: A process caught in its exec

- **WHEN** the unit test `a_process_caught_in_its_exec_is_read_once_its_exec_lays_out_its_environment` reads a process from a scratch table whose `stat` shows memory and no code and whose `environ` is empty until the read's first pause, and its code and environment after the pause
- **THEN** the read pauses once and holds the environment, and a process whose environment is empty, one with no memory, one not in the table, and one still caught in its exec when the bound passes are read as none
