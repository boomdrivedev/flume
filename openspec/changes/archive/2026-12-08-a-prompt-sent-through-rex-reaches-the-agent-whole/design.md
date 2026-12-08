# Design

## Context

The core hands a stage's prompt, a message or a notice to the terminal
seam's send or send_to. The Rex profile implements both
(`rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is`). It cleared
the held input with `send-key ctrl+c`, typed the text by `rex send` in
pieces of at most 60,000 bytes, and pressed Enter.

`rex send` is Rex's `com.superlogical.terminal.write`: it writes the text
into the terminal as typed. The kernel hands the program the text a read at
a time, 1,022 bytes a read on macOS. Claude Code 2.1.327 turns bracketed
paste on, and without its brackets it reads each large read as a paste of
its own. Against the pinned Rex and Claude Code 2.1.327, a prompt of 4,075
bytes by `rex send` reached the UserPromptSubmit hook as three pastes cut
mid-word and the last read's tail, most of that read lost. The same prompt
by `block.event` of type `paste` reached the hook as one paste, byte for
byte the prompt sent.

Rex's paste, read against the pinned Rex: where the program turned
bracketed paste on, the text is wrapped in `ESC [200~` and `ESC [201~`,
each line feed kept and each escape written as a space; where bracketed
paste is off, each line feed is written as a carriage return, as a
terminal pastes. A request over 65,536 bytes is refused.

The claims this design relies on:
`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`,
`rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is`,
`the-terminal-seam-opens-one-agent-per-identity-and-answers-within-its-bound`,
`a-roles-deliveries-wait-at-its-address-and-reach-its-session-as-one-batch`,
`code-outside-a-profile-names-no-tool`, and the claim this change proposes,
`a-terminal-hands-an-agent-its-prompt-as-one-paste`.

## Goals / Non-Goals

**Goals:**

- A prompt sent through Rex reaches the agent as one paste, as herdr gives
  it, so the agent reads it whole and its receipt matches.

**Non-Goals:**

- The received check: it does not forgive split pastes, since the agent
  would still read cut words.
- The relay, which types a person's keys as typed.
- herdr, whose `agent prompt` already gives Claude Code one paste.

## Decisions

- **Rex's own paste, not brackets flume writes.** `block.event` brackets
  the text only where the program asked for brackets, and writes an escape
  in the text as a space, so no text ends a paste early. Brackets written
  by `send` would hold a paste past one request, but flume would then build
  escape sequences and repeat what Rex does.
- **The block's `modes` decide.** Where bracketed paste is off, Rex's paste
  turns each line feed into Enter, and a program would take each line as a
  prompt. So the profile reads `modes` before it types, and types by `send`
  where bracketed paste is off. The read is one more call, under the same
  bound, before anything is typed; a refusal of it types nothing.
- **A long text is cut after a whitespace.** One paste holds at most 60,000
  bytes as JSON writes it, below Rex's 65,536-byte request. A longer text
  goes as several pastes, each cut after its last whitespace. Claude Code
  then puts its paste tags where a whitespace stood, and the received
  check, which turns each tag into a space and collapses whitespace, reads
  the prompt sent.

## Risks / Trade-offs

- A text past 60,000 bytes still reaches Claude Code as more than one
  paste, each whole and with no word cut.
- An escape in a text reaches the program as a space, as Rex's paste
  writes it.
