## ADDED Requirements

### Requirement: A start begun before the host booted is exited by the reboot

A start whose terminal named its agent, whose record holds no exit, and that began before the host's last boot SHALL be observed exited, with the why `rebooted`, whatever its terminal answers for its identity, and no watch SHALL be armed for it. A host that gives no boot time SHALL leave the observation to the start's watch (`flume-stopping-loses-nothing-and-a-bare-agent-is-never-the-stages`, `one-observation-says-whether-a-starts-agent-lives`).

#### Scenario: A terminal that still answers for the agent after a reboot

- **WHEN** the engine scenario `observations: a start begun before the host's reboot is exited whatever its terminal answers` begins a fix's code start, reboots the fake host, keeps the fake terminal's agent running under the start's identity, and asks status before any settle
- **THEN** status gives the agent exited, the host rebooted, the room count holds no agent for it, and the fake terminal's log holds no arm of a watch for it after the reboot

#### Scenario: A start begun after the boot

- **WHEN** the unit test `observe_a_start_begun_after_the_hosts_boot_by_its_watch` reboots the fake host, then begins a fix's code start
- **THEN** the start is observed living, by the watch its terminal armed

### Requirement: Every step of a start observes its agent before it acts

Each step of a settle that acts on a start SHALL take whether its agent lives from the observation of the stage's own agent before it acts, in every state of the start, a start closed never begun or lost among them. What else stands under the start's identity in its terminal SHALL never answer whether the stage's agent lives (`every-step-of-a-start-reads-whether-its-agent-lives-first`).

#### Scenario: A never-begun start's agent that speaks after its exit

- **WHEN** the engine scenario `observations: a never-begun start whose exit is heard never goes on as begun` closes a fix's code start never begun at its limit, the fake terminal sends its agent's exit, and the fake agent's record then says it started and received its prompt
- **THEN** the next settle observes the start exited, and the stage stays never begun with its room free

#### Scenario: A lost stage whose pane holds a bare agent

- **WHEN** the engine scenario `observations: a lost stage observes its own agent, never the bare one in its pane` closes a fix's code start lost at its agent's exit, and the fake terminal then brings an agent back bare under its identity, working
- **THEN** status and each settle observe the start exited, the room count holds no agent for it, and the bare agent is ended by the first settle that reads it quiet
