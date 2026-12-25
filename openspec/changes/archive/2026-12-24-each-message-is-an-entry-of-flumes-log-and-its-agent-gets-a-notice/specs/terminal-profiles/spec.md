## ADDED Requirements

### Requirement: herdr's send to a session reads a line it does not answer as unknown

herdr's send to a recipient's session SHALL answer unknown, in words naming the bound, where herdr gave its `agent prompt` no answer within its bound, as herdr may have typed the line, and SHALL not make the prompt again. A clearing of held input refused or not answered, and a prompt that herdr refused or could not be run for, SHALL be a refusal (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: A line herdr does not answer

- **WHEN** the unit test `a_line_herdr_does_not_answer_for_a_session_is_unknown_and_its_clearing_a_refusal` sends `go` to a waiting session over herdr's recorded answers that give the prompt no answer, then its clearing none, then refuse the prompt, and then cannot be run for it
- **THEN** the first is unknown naming 10 seconds with the prompt made once, and each other is refused in its words, the second with no prompt made

### Requirement: Rex's send to a session reads a line it does not answer as unknown

Rex's send to a recipient's session SHALL answer unknown, in words naming the call, where Rex gave a call that types the text, or the Enter after it, no answer within its bound, as the line may stand in the block, and SHALL type nothing after that call but the end of a paste begun. A call before the text that Rex refused or did not answer, a refusal, and a call that Rex could not be run for SHALL be a refusal (`each-message-is-an-entry-of-flumes-log-and-its-agent-gets-a-notice`).

#### Scenario: A line Rex does not answer

- **WHEN** the unit test `a_line_rex_does_not_answer_for_a_session_is_unknown_and_its_clearing_a_refusal` sends `go` to a waiting session, with bracketed paste on and then off, over Rex's recorded answers that give in turn the text, the Enter and the clearing no answer, and then cannot be run for the text
- **THEN** the first two are unknown in the call's words, with no Enter after the text not answered, and the last two are refused, the clearing's with no text typed
