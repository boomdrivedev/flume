# A prompt of any length reaches a Rex agent as one paste

## Why

The Rex profile handed a prompt to a program that turned bracketed paste
on by Rex's paste, `block.event` of type `paste`. Rex brackets each
request it takes, and one request holds at most 65,536 bytes. So a prompt
past 60,000 bytes reached Claude Code as several pastes, each in its own
paste tags. The fix's brief of 2026-12-08 says: "flume's Rex terminal
profile must hand the agent its whole prompt as one paste, whatever its
length, as the herdr terminal does, and it must not make the
received-text check lenient"
(`a-terminal-hands-an-agent-its-prompt-as-one-paste`).

Rex counts a request as Go's JSON writes it. Against the pinned Rex
0.1.0-preview.14, `<`, `>`, `&`, the line and paragraph separators and
each control other than a tab, a line feed, a carriage return, a
backspace and a form feed take 6 bytes. A tab, a line feed, a quote and
a backslash take 2. The paste's cut counted as `serde_json` writes, which
gives `<`, `>` and `&` 1 byte, and a typed text's pieces counted raw
bytes. So a piece full of tags or line feeds went past 65,536 bytes, Rex
refused it, and the text before it stood typed.

The requirement "Rex's send leaves nothing typed" lost its sentence that
the profile reads through the agent whether the agent received the text
(`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

## What Changes

- **One paste, whatever its length.** Where the block's `modes` read
  bracketed paste on, the Rex profile writes the paste by `send`: the
  paste's start, the text, and the paste's end, in pieces that one
  request holds. The first piece holds the start and the last holds the
  end, so the program reads one paste however many requests carry it.
- **The text as Rex's paste writes it.** Each control that Rex's paste
  writes as a space, the escape among them, goes as a space. No text
  ends the paste early, and the program reads what Rex's paste gives it.
- **No paste left open.** Where Rex refuses a piece after the first, the
  profile writes the paste's end alone.
- **A piece that one request holds.** Each piece by `send`, of a paste, a
  typed text or the relay, holds at most 60,000 bytes as Rex's request
  writes it.
- The received check stays as it is.
- "Rex's send leaves nothing typed" says again that the profile reads
  the receipt through the agent.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `terminal-profiles`: Rex's send hands a text of any length over as one
  paste where the program takes pastes, and cuts each piece by what one
  Rex request holds.

## Impact

- `crates/flume/src/profiles/terminal/rex/mod.rs`: the send's paste,
  `pieces`, `encoded_len`, `pasted_text`, `PASTE_START`, `PASTE_END`,
  `PASTE_SPACED`, the module's doc, and the unit tests.
- `crates/flume/tests/profiles/tools/terminal_rex.rs`: the stand-in reads
  a long paste in one pass, and two tools tests: a prompt of 150,000
  bytes taken as one paste, and Rex's own paste of each control read as
  flume's paste writes it.
- `site/src/content/docs/guides/places-and-herdr.mdx`: how a prompt goes
  into a Rex block.
