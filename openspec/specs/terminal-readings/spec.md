# terminal-readings Specification

## Purpose
What the core reads from an agent's terminal for a part its profile does not build: whether it received a prompt, whether it asks, whether its own work runs, whether it ended, and its last words. Each is read from the terminal and never asked of the profile, so a stage of a program with no profile of its own runs through.

## Requirements

### Requirement: A part its profile does not build is read from the terminal

Where an agent's profile does not build received, asking, own work or last words, the core SHALL read that part from the terminal its start recorded, and SHALL ask the profile nothing of it. Where the profile builds the part, the core SHALL read it from the profile alone, and never from the terminal (`flume-runs-every-program-its-terminal-can-start-under-a-profile`, `the-agent-seam-answers-from-the-programs-own-record-or-says-unknown`).

#### Scenario: Nothing of the five asked of a profile that does not build them

- **WHEN** a fix runs over a fake agent scripted to read the four from its terminal: the fake terminal sees its prompt's turn, then reads it asking, then waiting at two settles a minute apart with its deliverable committed, and status is asked at each settle
- **THEN** the stage delivers, and the fake agent's log holds no `received`, `asking`, `own_work` or `last_words` read of its start

#### Scenario: A profile that builds them reads no question from the terminal

- **WHEN** a begun fix's fake agent, as a new fake makes it, holds no asking mark while the fake terminal reads it asking
- **THEN** its state reads unknown and its asking no, and a message to it is refused with nothing typed

### Requirement: A prompt is sent by the send that watches its turn

Where the agent's profile does not build received, the core SHALL send the prompt, and an answer to an agent kept open, by the terminal's send that watches the turn, within 60 seconds. Such a start SHALL name no record of its agent's. A notice's receipt SHALL be watched for by nothing (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`, `each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: A terminal that reads no turn

- **WHEN** the fake terminal refuses the watched send, saying it reads no turn a sending began
- **THEN** code is reported never begun, its failure naming the terminal's words, and nothing is typed

#### Scenario: A message handed on the turn

- **WHEN** a caller messages `look again` to a begun fix's agent that waits, reads received and asking from its terminal and gives no channel, and its place settles
- **THEN** the settle types the one line of the notice by a plain send, watches no turn for it, and the message is noticed

#### Scenario: An answer handed on the turn

- **WHEN** a retry answers `notes.md` to such an agent kept open, and the fake terminal answers that it saw the turn begin
- **THEN** the question and the answer are sent once by the watched send, and the answer is recorded received

### Requirement: A prompt is received on the terminal's word that its turn began

Where the agent's profile does not build received, the core SHALL read its prompt received where the terminal answers that it saw the turn begin, or where a reading within 60 seconds of the sending reads the agent working or asking. Otherwise the prompt is not received: it SHALL be sent once more after the 60 seconds, and a second sending not received SHALL be reported never begun with what the terminal shows (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: The turn seen

- **WHEN** a fix's fake agent reads received and asking from its terminal, and the fake terminal answers that it saw the turn its prompt began
- **THEN** code is begun after one sending, made by the watched send and by no plain send, its prompt received at the time the terminal answered and its start naming no record

#### Scenario: The turn not seen, then read working

- **WHEN** the fake terminal answers that it saw no turn, and reads the agent working ten seconds after the sending
- **THEN** code is begun at that reading, with one sending made

#### Scenario: The turn never seen

- **WHEN** the fake terminal answers each sending that it saw no turn, and reads the agent waiting throughout
- **THEN** the prompt is sent once more 60 seconds after the first, its held input cleared first, and once 60 seconds pass after the second, code is reported never begun with what the terminal shows

### Requirement: An agent asks where its terminal reads it waiting on a question

Where the agent's profile does not build asking, the core SHALL read the agent asking, and its state asking, where its terminal reads it waiting on a question. It SHALL read it not asking where the terminal reads it working, waiting or stopped. Nothing SHALL be typed into it while it asks (`flume-answers-for-an-agent-only-whether-it-may-work-in-the-place`, `a-message-reaches-a-waiting-agent-or-nothing-at-all`).

#### Scenario: Asking as the terminal shows it

- **WHEN** a begun fix's agent reads asking from its terminal, the fake terminal reads it asking, a settle runs and a caller messages it `go on`; then the terminal reads it waiting and a settle runs
- **THEN** after the first settle status reads it asking and its state asking, and the message is refused with nothing typed; after the second settle status reads it neither

### Requirement: Each settle records when it read the agent waiting

Where the agent's profile does not build own work, each settle of a place, a wait's while no caller keeps watch among them, SHALL record for its live start when it first and last read the agent waiting, clearing it at any other reading and every sending to the agent. Status, the list and a wait's own readings SHALL write nothing of it (`status-reads-each-fact-where-it-lives-and-changes-nothing`, `flumes-list-answers-at-once-from-the-held-state`).

#### Scenario: Status counts no settle

- **WHEN** a settle reads the agent waiting, and status is asked 90 seconds later with no settle between
- **THEN** status reads its own work running, and the place's held state is unchanged by the ask

#### Scenario: A wait records only by its settles

- **WHEN** a fix's agent that reads the five from its terminal, its deliverable committed, is read waiting, and a wait on code runs, once while a caller keeps watch and once while none does
- **THEN** the watched wait ends at its timeout with the place's held state unchanged, and the unwatched wait's settles record the reading, code delivering at the settle a minute after the first, which the wait answers

### Requirement: Own work is none once two settles a minute apart read the agent waiting

Where the agent's profile does not build own work, the core SHALL read its own work none where the terminal reads it waiting and the settles' first and last readings of it waiting lie a minute or more apart, or where the terminal reads it stopped. Own work SHALL run while the terminal reads it working, asking, or waiting short of the minute, and be unknown where its state is unknown (`flume-never-ends-an-agent-that-is-not-quiet-unless-forced`).

#### Scenario: Quiet after a minute's waiting

- **WHEN** a begun fix's agent reads the five from its terminal, its deliverable is committed and the terminal reads it waiting, and the place is settled now, 30 seconds later and 60 seconds later
- **THEN** after the first two settles code is begun and status reads its own work running; at the third it is quiet and code delivers

#### Scenario: A reading between starts the minute again

- **WHEN** the terminal reads the agent waiting at a settle, working at a settle 30 seconds later, and waiting at settles 60, 90 and 120 seconds later
- **THEN** code delivers at the settle 120 seconds later and at none before it

#### Scenario: A stopped agent runs no own work

- **WHEN** a fix's agent, whose start was read begun in another process than its launcher became, reads the five from its terminal, and the terminal reads it stopped
- **THEN** that settle reads it quiet and starts code afresh, with no minute's wait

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
