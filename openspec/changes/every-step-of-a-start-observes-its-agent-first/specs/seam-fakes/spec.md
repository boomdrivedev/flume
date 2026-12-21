## ADDED Requirements

### Requirement: The fake host reboots

The fake host SHALL give no boot time until a test reboots it, and a reboot SHALL move its clock on a second and give that time as the host's boot, so a start begun before it began before the boot; the fake terminal's agents SHALL stand as the test leaves them, so a test scripts whatever the terminal brings back (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`).

#### Scenario: A reboot

- **WHEN** the test `the_fake_host_reboots` asks a new fake host its boot time, reboots it, and asks again
- **THEN** it gives none, then the time a second after the clock stood before the reboot, which the clock now reads
