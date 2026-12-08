# Design

## Context

The core hands a stage's prompt, a message or a notice to the terminal
seam's send or send_to. Where the block's `modes` read bracketed paste
on, the Rex profile sent the text as Rex's paste, one `block.event` of
type `paste` for each 60,000 bytes, each cut after a whitespace.

Read against the pinned Rex 0.1.0-preview.14 on a scratch server:

- `block.event` brackets each paste it takes in `ESC [200~` and
  `ESC [201~`. It refuses a request past 65,536 bytes, so one paste holds
  a little under 64 KiB.
- `send` writes its text into the terminal byte for byte, an escape
  among them.
- Rex encodes a request as Go's JSON writes it. `<`, `>`, `&`, U+2028,
  U+2029 and each control but a tab, a line feed, a carriage return, a
  backspace and a form feed take 6 bytes; those five, a quote and a
  backslash take 2. A request of `send` adds about 220 bytes to its text.
- Rex's paste writes 16 controls as a space: NUL, ctrl+c, ctrl+d, ctrl+e,
  backspace, ctrl+o, ctrl+q, ctrl+r, ctrl+s, ctrl+u, ctrl+v, ctrl+w,
  ctrl+z, the escape, ctrl+\ and delete. It writes every other character
  as it is.

The claims this design relies on:
`a-terminal-hands-an-agent-its-prompt-as-one-paste`,
`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`,
`rex-is-flumes-second-terminal-bound-and-checked-as-herdr-is` and
`code-outside-a-profile-names-no-tool`.

## Goals / Non-Goals

**Goals:**

- A prompt of any length sent through Rex reaches a program that takes
  pastes as one paste, as herdr gives it.
- Every piece by `send` is one that Rex takes.

**Non-Goals:**

- The received check: it does not forgive split pastes.
- herdr, whose `agent prompt` already gives Claude Code one paste.

## Decisions

- **flume writes the paste's brackets by `send`.** Rex's paste brackets
  each request, so a text past one request would be several pastes.
  Rex's paste where one request holds the text and flume's brackets past
  it would be two ways to write the same bytes. So one way serves every
  length: the start in the first piece and the end in the last, the text
  between them by `send`.
- **The text as Rex's paste writes it.** flume writes as a space each of
  the 16 controls that Rex's paste writes as a space, so the program
  reads the same bytes either way, and no escape in the text ends the
  paste. A tools test pastes each control by Rex's own paste into a
  program that turned bracketed paste on, and reads it as flume's paste
  writes it. A Rex that changes its paste fails that test.
- **The start and the end are never cut.** A program can read a lone
  escape at the end of a read as the Escape key. The pieces of the text
  leave room for both brackets, and each bracket stays whole in its
  piece.
- **A refused later piece closes the paste.** Once Rex took the start, a
  refusal leaves the program inside a paste, where it reads every later
  key as pasted text. The profile writes the end alone and gives the
  refusal. Where Rex refuses the first piece, it took nothing, and
  nothing follows.
- **Each piece by Rex's count.** `pieces` counts each character as Rex's
  request writes it, and the paste, a typed text and the relay all cut
  by it. A text full of tags or line feeds is cut into more pieces, and
  Rex takes each one.

## Risks / Trade-offs

- A paste past 60,000 bytes reaches the program over several requests.
  The program reads one paste until the end bracket, as it reads a paste
  that the kernel hands it over many reads.
- The 16 controls follow the pinned Rex. The tools test reads them again
  at each Rex pin.
