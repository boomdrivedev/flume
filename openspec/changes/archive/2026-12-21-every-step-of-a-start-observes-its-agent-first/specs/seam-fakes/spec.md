## ADDED Requirements

### Requirement: The fake host reboots

The fake host SHALL give no boot time until a test reboots it, and a reboot SHALL move its clock on a second and give that time as the host's boot, so a start begun before it began before the boot; the fake terminal's agents SHALL stand as the test leaves them, so a test scripts whatever the terminal brings back (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: A reboot

- **WHEN** the test `the_fake_host_reboots` asks a new fake host its boot time, reboots it, and asks again
- **THEN** it gives none, then the time a second after the clock stood before the reboot, which the clock now reads

### Requirement: The fake terminal scripts that it holds no agent

The fake terminal SHALL hold its agents until a test scripts that it holds none, and then SHALL say so, read every agent's state unknown and refuse every close, while each watch still hears its agent's exit (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: A fake terminal that holds no agent

- **WHEN** the test `the_fake_terminal_scripts_that_it_holds_no_agent` opens an agent, arms its watch, scripts the terminal to hold none, and ends the agent
- **THEN** the terminal says it holds none, reads the agent unknown before and after its end and refuses its close, and the watch hears nothing and then the exit
