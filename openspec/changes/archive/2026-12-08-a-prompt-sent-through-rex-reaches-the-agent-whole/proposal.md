# A prompt sent through Rex reaches the agent whole

## Why

On 2026-12-08, on deneb, flume read the code stage of madswan-dev/paymaster's
fix `httpx-never-answers-flake` never begun under Rex 0.1.0-preview.14, though
its Claude Code took the prompt and did the work. flume sent the prompt a
second time, and recorded `stage/code/2/never-begun`.

The Rex profile typed the 4,026-byte prompt by one `rex send`. `send` writes
its text into the terminal as typed, with no bracketed paste. The program
reads its terminal about a kilobyte at a time, and Claude Code reads each
read as a paste of its own. So the prompt reached Claude Code as four pastes
of 1,022 bytes, cut mid-word, each in its own paste tags. The agent read
words cut in half, and the digest of what it received was not the digest of
the prompt sent. Every prompt over about 1 KB that flume sends through Rex
breaks this way
(`flume-sends-a-prompt-only-to-a-waiting-agent-and-reads-its-receipt`).

Rex has a paste of its own: `block.event` of type `paste`. Where the
program turned bracketed paste on, as Claude Code does, Rex brackets the
text, and Claude Code reads it as one paste however many reads it takes.
herdr gives Claude Code its prompt the same way, as one paste.

## What Changes

- **Rex's send hands a text over as one paste where the program takes
  pastes.** Before it types, the Rex profile reads the block's `modes`.
  Where bracketed paste is on, it sends the text as Rex's paste, one
  `block.event` for each paste, then presses Enter.
- **One paste where one request holds it.** A text longer than one Rex
  request holds goes as few pastes as the requests hold, each at most
  60,000 bytes as JSON writes it, each cut after its last whitespace, so
  no word is cut.
- **A program without bracketed paste is typed to as before.** Rex's
  paste turns each line feed into Enter where bracketed paste is off, so
  the profile types the text by `send` in pieces, as it did.
- The received check stays as it is: one paste's tags are what it
  already takes off.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `terminal-profiles`: Rex's send hands a text over as Rex's paste where
  the block's program turned bracketed paste on.

## Impact

- `crates/flume/src/profiles/terminal/rex/mod.rs`: the send's typing,
  `paste_pieces`, the module's doc, and the unit tests.
- `crates/flume/tests/profiles/tools/terminal_rex.rs`: the stand-in turns
  bracketed paste on where asked and keeps each paste it took, and a tools
  test sends it a prompt past one read.
- `site/src/content/docs/guides/places-and-herdr.mdx`: how a prompt is
  typed into a Rex block.
