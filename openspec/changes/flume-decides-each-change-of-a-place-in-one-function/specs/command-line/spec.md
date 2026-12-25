# Spec Delta

## ADDED Requirements

### Requirement: A hook leaves its message whether or not flume host answers

A hook of flume's plugin that has something to say, and the wrapper of a command's run, SHALL write it as a message in the place's folder whether or not a `flume host` answers. It SHALL find the folder by the file that `FLUME_RECORD` names, and SHALL write only where that file is its own start's (`each-command-of-flume-asks-flume-host`).

#### Scenario: Each message with no flume host

- **WHEN** the test `a_hook_leaves_its_message_with_no_flume_host` runs each hook that has something to say, and the wrapper as its command exits with 3, where nothing answers on flume host's socket
- **THEN** each leaves one message in the place's folder that only the host's user can read, the hooks exit 0 naming the socket on their error stream, and the wrapper exits with 3

#### Scenario: Another start's file

- **WHEN** the same test runs a hook whose secret is not that of the file that `FLUME_RECORD` names
- **THEN** it writes nothing and exits 0

## MODIFIED Requirements

### Requirement: A hook that finds no flume host acts on nothing

A hook of flume's plugin that finds no `flume host` on its socket SHALL do nothing but leave its message in the place's folder, where it has one. It SHALL say the refusal on its error stream, naming the socket and the host's service manager, and SHALL exit 0, so it never holds up the agent (`each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up`).

#### Scenario: A stop with no flume host

- **WHEN** the end-to-end test `with_no_flume_host_the_stop_leaves_no_process` runs `flume hook stop` in an agent that flume started, where nothing answers on flume host's socket
- **THEN** it exits 0, its error stream names the socket and the service manager, it leaves no process, and the place's held state is as it was
