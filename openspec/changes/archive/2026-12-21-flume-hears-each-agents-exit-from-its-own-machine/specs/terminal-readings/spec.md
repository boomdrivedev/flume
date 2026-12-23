# Spec Delta

## MODIFIED Requirements

### Requirement: A part its profile does not build is read from the terminal

Where an agent's profile does not build received, asking, own work or last words, the core SHALL read that part from the terminal its start recorded, and SHALL ask the profile nothing of it. Where the profile builds the part, the core SHALL read it from the profile alone, and never from the terminal (`flume-runs-every-program-its-terminal-can-start-under-a-profile`, `the-agent-seam-answers-from-the-programs-own-record-or-says-unknown`).

#### Scenario: Nothing of the five asked of a profile that does not build them

- **WHEN** a fix runs over a fake agent scripted to read the four from its terminal: the fake terminal sees its prompt's turn, then reads it asking, then waiting at two settles a minute apart with its deliverable committed, and status is asked at each settle
- **THEN** the stage delivers, and the fake agent's log holds no `received`, `asking`, `own_work` or `last_words` read of its start

#### Scenario: A profile that builds them reads no question from the terminal

- **WHEN** a begun fix's fake agent, as a new fake makes it, holds no asking mark while the fake terminal reads it asking
- **THEN** its state reads unknown and its asking no, and a message to it is refused with nothing typed

### Requirement: An agent's end and last words are read from its terminal

The core SHALL read every agent's end from the watch its terminal armed, whatever parts its profile builds, and never from the agent's own record (`one-observation-says-whether-a-starts-agent-lives`). Where the profile does not build last words, an end that carries the agent's last words SHALL carry what the terminal shows of the agent, none where it shows nothing (`a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended`, `a-lost-stage-waits-for-its-caller`).

#### Scenario: Lost with its screen

- **WHEN** a begun fix's agent reads last words from its terminal, the fake terminal shows `amp: out of credits` and then sends its program's exit, with nothing delivered
- **THEN** code is reported lost, its end's last words `amp: out of credits`

#### Scenario: Stuck with its screen

- **WHEN** such an agent is read waiting with nothing delivered past the stage's limit, the terminal showing `nothing to do`
- **THEN** code is reported stuck, its end's last words `nothing to do`

### Requirement: A stage of a program read from its terminal runs through

A stage whose agent's profile builds none of the agent seam's parts SHALL start once the terminal reads the launcher's process, take its prompt on the turn the terminal sees, and deliver once its agent is quiet. Status SHALL name each part degraded with how it is read (`flume-runs-every-program-its-terminal-can-start-under-a-profile`).

#### Scenario: S73 over the fakes

- **WHEN** a fix runs over a fake agent scripted to start through the launcher, to read the four from its terminal and to offer no hooks; the fake terminal reads its program in the launcher's process 41 and sees the prompt's turn; and its agent commits and is read waiting at two settles a minute apart
- **THEN** code starts and begins; status names started, received, asking, own work, last words, send-back, guard and on-quiet degraded with the agent, each with how it is read; and code delivers

#### Scenario: amp under the pinned herdr

- **WHEN** the walkthrough `a_fix_runs_through_on_amp` under the pinned herdr launches a fix with `--agent program=amp`, its `amp` a stand-in that tells herdr it works as soon as it reads a line, commits, and tells herdr it is idle, and settles as a caller would, two of its settles a minute or more apart once amp is idle; and then launches a fix with `--agent program=amp --agent model=opus`
- **THEN** amp runs in the launcher's process, its prompt is received on herdr's word, status names started, received, asking and own work degraded, the first fix delivers its stage, and the second launch is refused naming `amp`, with nothing made
