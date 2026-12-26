## MODIFIED Requirements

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
