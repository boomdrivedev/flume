## ADDED Requirements

### Requirement: Rex hands a text over as one paste where its program takes pastes

Where the block's `modes` read bracketed paste on, the Rex profile's send and send_to SHALL hand the text over as Rex's paste, one `block.event` of type `paste` where one request holds it. A longer text SHALL go as few pastes as requests hold, each at most 60,000 bytes as JSON writes it, cut after its last whitespace (`a-terminal-hands-an-agent-its-prompt-as-one-paste`).

#### Scenario: A prompt past one read

- **WHEN** the tools test `a_prompt_past_one_read_reaches_an_agent_that_takes_pastes_as_one_paste` sends a prompt of about 4,000 bytes, line feeds among them, to a stand-in under the pinned Rex that turned bracketed paste on
- **THEN** the stand-in takes the prompt as one paste, whole and in order, and as one prompt

#### Scenario: The calls of a paste

- **WHEN** the unit test `a_prompt_goes_as_one_paste_where_the_program_takes_pastes` sends a prompt of 4,200 bytes to a waiting agent whose recorded `modes` read bracketed paste on, then `go` to one whose `modes` read it off
- **THEN** the first is the block's state, its `modes`, `send-key ctrl+c`, one `block.event` pasting the whole prompt in the block's Rex session, and `send-key enter`; the second types `go` by `send`

#### Scenario: A text past what one request holds

- **WHEN** the unit test `a_paste_is_the_whole_text_or_cut_after_a_whitespace_within_a_request` cuts a text of more than 60,000 bytes, quotes, controls and non-ASCII among them
- **THEN** each paste is at most 60,000 bytes as JSON writes it, each but the last ends in a whitespace, and together they are the text in order

## MODIFIED Requirements

### Requirement: Rex's send leaves nothing typed

The Rex profile's send SHALL clear held input with one `send-key ctrl+c`, and only where the agent reads waiting. It SHALL then hand the text over, as one paste where the program takes pastes, else by `send` in pieces of at most 60,000 bytes cut between characters, and then press Enter by `send-key enter`. It SHALL never interrupt a working agent (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: A prompt left typed

- **WHEN** text is left typed in a waiting agent's block and a prompt is then sent
- **THEN** the agent takes the prompt alone, the text left typed cleared first (S43)

#### Scenario: A working agent sent a tell

- **WHEN** a tell is sent to an agent that reads working
- **THEN** no ctrl+c is pressed, and the agent takes the tell as its next input

#### Scenario: A text past sixty thousand bytes

- **WHEN** the profile sends a prompt of 150,000 bytes, non-ASCII among them, to an agent that reads its terminal three seconds after it reports idle, with bracketed paste off
- **THEN** the agent takes the whole prompt in order as one prompt, within a minute on a busy host
