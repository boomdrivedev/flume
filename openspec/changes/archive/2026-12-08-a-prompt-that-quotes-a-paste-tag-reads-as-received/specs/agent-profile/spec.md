## MODIFIED Requirements

### Requirement: A prompt submitted inside paste tags is received as sent

The Claude Code agent profile SHALL compare a submitted prompt, its
paste tags taken off, with the prompt sent as Claude Code delivers it,
the pinned release's escape of a prompt's text applied, both with their
whitespace collapsed, in the received ack and the transcript alike. It
SHALL NOT undo the escape in the received text, and SHALL forgive
nothing else
(`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

#### Scenario: A prompt submitted inside paste tags

- **WHEN** a terminal pastes the prompt and Claude Code submits it inside `<pasted_content id="fad0">` and `</pasted_content id="fad0">`, newlines around them
- **THEN** the received ack carries the digest of the prompt as sent, `received` reads yes, and the stage begins

#### Scenario: Text that only looks like a paste tag

- **WHEN** a prompt quotes `<pasted_content id="ab12">` and `</pasted_content id="ab12">` as text, and the herdr terminal sends it to a Claude Code agent
- **THEN** the agent receives them as `<\pasted_content id="ab12">` and `<\/pasted_content id="ab12">`, inside Claude Code's paste tags where it pasted the prompt, the received ack carries the digest of the prompt with that escape applied, `received` reads yes at the first sending, and the stage begins with no second sending

#### Scenario: Each form the release escapes

- **WHEN** a prompt holds `<PASTED_CONTENT>`, `<Pasted_Content id="FAD0">`, `<pasted-content>`, `< pasted_content`, `<//pasted_content`, `＜pasted_content`, `‹pasted_content` or `<pаsted_content`, its `а` Cyrillic
- **THEN** flume reads each as the pinned release delivered it on 2026-12-08: `<\` in place of the open bracket, the rest as written

#### Scenario: A form the release leaves

- **WHEN** a prompt holds `<\pasted_content`, `<\/pasted_content`, `<pasted_contents`, `<pasted__content` or `<a pasted_content`
- **THEN** flume reads it as written, as the release delivers it

#### Scenario: A prompt that differs

- **WHEN** the agent received `see <\pasted_content id="ab12"> here` and the prompt sent quotes `<pasted_content id="ab13">`, or holds `pasted_content` with no open bracket
- **THEN** `received` reads no

#### Scenario: The escape held to the pinned release

- **WHEN** the tools layer runs the pinned release's own code that builds the pattern for its paste tag, under the devenv shell's Bun
- **THEN** the pattern's shape is the one flume's escape follows, each of its character classes matches the code points flume's does, and the release holds the escape's source fragments byte for byte
