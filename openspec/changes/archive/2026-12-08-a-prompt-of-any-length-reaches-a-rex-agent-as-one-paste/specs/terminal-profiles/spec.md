## MODIFIED Requirements

### Requirement: Rex's send leaves nothing typed

The Rex profile's send SHALL clear held input with one `send-key ctrl+c`, and only where the agent reads waiting. It SHALL then hand the text over, as one paste where the program takes pastes, else by `send` in pieces of at most 60,000 bytes as Rex's request writes them, and press Enter by `send-key enter`. It SHALL never interrupt a working agent, and SHALL read through the agent whether the agent received the text (`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: A prompt left typed

- **WHEN** text is left typed in a waiting agent's block and a prompt is then sent
- **THEN** the agent takes the prompt alone, the text left typed cleared first (S43)

#### Scenario: A working agent sent a tell

- **WHEN** a tell is sent to an agent that reads working
- **THEN** no ctrl+c is pressed, and the agent takes the tell as its next input

#### Scenario: A text past sixty thousand bytes

- **WHEN** the profile sends a prompt of 150,000 bytes, non-ASCII among them, to an agent that reads its terminal three seconds after it reports idle, with bracketed paste off
- **THEN** the agent takes the whole prompt in order as one prompt, within a minute on a busy host

#### Scenario: A piece that one request holds

- **WHEN** the unit test `a_piece_is_what_one_rex_request_holds_and_a_paste_spaces_rexs_controls` cuts a text of tags, ampersands, quotes, separators, controls, line feeds and non-ASCII into pieces
- **THEN** each piece is at most 60,000 bytes as Go's JSON writes it, `<`, `>`, `&` and the separators 6 bytes each, and together the pieces are the text in order

### Requirement: Rex hands a text over as one paste where its program takes pastes

Where the block's `modes` read bracketed paste on, the Rex profile's send and send_to SHALL hand the text over as one paste, whatever its length: by `send`, the paste's start, the text and the paste's end, in pieces as Rex's send cuts a text, each bracket whole. The text SHALL go as Rex's paste writes it, a space for each control that Rex's paste spaces. Where Rex refuses a piece after the first, the profile SHALL write the paste's end alone (`a-terminal-hands-an-agent-its-prompt-as-one-paste`).

#### Scenario: A prompt past one read

- **WHEN** the tools test `a_prompt_past_one_read_reaches_an_agent_that_takes_pastes_as_one_paste` sends a prompt of about 4,000 bytes, line feeds among them, to a stand-in under the pinned Rex that turned bracketed paste on
- **THEN** the stand-in takes the prompt as one paste, whole and in order, and as one prompt

#### Scenario: A prompt past what one request holds

- **WHEN** the tools test `a_prompt_past_sixty_thousand_bytes_reaches_an_agent_that_takes_pastes_as_one_paste` sends a prompt of 150,000 bytes, tags, ampersands, quotes, non-ASCII and line feeds among them, to a stand-in under the pinned Rex that turned bracketed paste on
- **THEN** the stand-in takes the prompt as one paste, whole and in order, and as one prompt

#### Scenario: The calls of a paste

- **WHEN** the unit test `a_prompt_goes_as_one_paste_where_the_program_takes_pastes` sends a prompt of 4,200 bytes to a waiting agent whose recorded `modes` read bracketed paste on, then `go` to one whose `modes` read it off
- **THEN** the first is the block's state, its `modes`, `send-key ctrl+c`, one `send` of the whole prompt between the paste's start and end, and `send-key enter`; the second types `go` by `send`

#### Scenario: A text past what one request holds

- **WHEN** the same unit test sends a prompt of 150,000 bytes, escapes, ctrl+c, tags and ampersands among them, to the agent whose `modes` read bracketed paste on
- **THEN** three `send` calls or more carry it, each within a request, the paste's start whole in the first and its end whole in the last, and together they are the paste's start, the prompt with its escapes and ctrl+c as spaces, and the paste's end

#### Scenario: A piece refused inside a paste

- **WHEN** the same unit test has Rex refuse the second piece of the 150,000-byte paste, then its first
- **THEN** the first send is refused in Rex's words, its pieces the first, the refused one and the paste's end alone; the second is refused at its first piece, and nothing follows that piece

#### Scenario: Rex's paste and flume's write the same

- **WHEN** the tools test `flumes_paste_writes_each_control_as_rexs_own_paste_writes_it` pastes every control by Rex's own `block.event` into a program of the pinned Rex that turned bracketed paste on
- **THEN** the program reads the paste's start, the text as flume's paste writes it, and the paste's end
