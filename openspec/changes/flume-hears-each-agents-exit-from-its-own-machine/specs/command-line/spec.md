# Spec Delta

## ADDED Requirements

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
