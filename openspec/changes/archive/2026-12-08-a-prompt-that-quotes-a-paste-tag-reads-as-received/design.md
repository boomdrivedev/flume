# Design

## Context

A Claude Code start's receipt is a digest. The plugin's UserPromptSubmit
hook writes the digest of the prompt Claude Code submitted, its paste
tags taken off and its whitespace collapsed (`as_received`), and the
profile's `received` looks for the digest of the prompt flume sent, read
the same way. The two meet only when Claude Code submits the text flume
sent.

Claude Code does not, where the text quotes its paste tag. Its function
that escapes a prompt's text, `Uye` in 2.1.322 and `nfe` in 2.1.327, is
`e.replace(pattern, "<\\")`, the pattern built once for the tag's name,
`pasted_content`. The proof, on 2026-12-08:

- A paste of twenty forms into each release in a terminal, read back
  from the UserPromptSubmit hook's input and the transcript, which held
  the same text. Both releases gave the same text for each form.
- One line typed key by key, and one prompt passed as the command's
  argument, into 2.1.327: each escaped too, with no paste tags around
  it.
- The release's own code that builds the pattern, run under Node and
  under Bun, gave the same classes for 2.1.322. They differ from
  2.1.327's in one code point, U+1107F, which 2.1.327 also passes over
  between the name's characters.
- The deneb brief, rebuilt from its transcript, reads `92c356a8…` as
  flume read it and `9e9398ae…` with the escape applied, the digests
  the incident recorded.

## Goals / Non-Goals

**Goals:**

- A prompt that quotes the paste tag in any form the release escapes is
  read received at its first sending.
- The digest stays exact: a prompt that differs from the one the agent
  received reads not received.
- The escape is the pinned release's, and a release that escapes
  otherwise fails the tools layer.

**Non-Goals:**

- Characters that Claude Code takes out of a prompt by a step of its
  own. A zero-width space in the paste reached the agent removed, by a
  step that is not the escape, and a prompt holding one still reads not
  received. That is another fix.
- The paste tags themselves: taking them off the received text stays as
  it was.

## Decisions

- **The sent prompt is read forward, as Claude Code delivers it.**
  `as_sent(text)` is `as_received(escaped(text))`. The received text is
  read as before. The escape is its own fixed point: what it delivers,
  it delivers again unchanged.
  - Not the received text read back, the escape undone: the escape
    maps `<pasted_content` and `<\pasted_content` to one text, and every
    bracket the release reads as `<` to `<`. Read back, a brief that
    quotes the escaped form, as a brief about this fix would, reads not
    received though the agent got what Claude Code makes of it.
  - Not the escape applied to the received text too: a prompt typed,
    pasted or passed as the argument reached the agent escaped, so it
    would change nothing there, and only forgive a text that reached
    the agent unescaped.
- **The release's pattern, followed step by step.** `paste::escaped`
  scans each character. At a character of the open-bracket class, not
  followed by a backslash, it takes the run of filler, then each of
  the name's fourteen characters by its class with any run of the
  invisible class between two of them, then needs a character of the
  tail class or the end. Each run is taken whole and never given back,
  as the pattern's `(?=(x*))\1` takes it. A match writes `<\` in place
  of the bracket. flume holds no regex engine for it: the pattern needs
  look-ahead and Unicode case folding, and the classes as ranges carry
  both.
  - Not the two forms the incident showed: the release escapes any
    case, `-` for `_`, letters it reads as Latin ones and filler before
    the name, and each would read never begun.
- **The classes are the release's, read by its own code.**
  `tools/paste_classes.ts` finds the module that escapes a prompt in the
  release's program, writes it and the modules it imports to a scratch
  folder, runs its builder under Bun, and tests every code point against
  each class under the pattern's flags. `paste/classes.rs` holds its
  output for 2.1.322. The tools layer runs it against the pinned
  release and compares the shape and each class, and checks the source
  fragments of the escape, the tag's name, the spelling, the builder and
  the tail, byte for byte. A release that changes any of them fails
  there until the classes are written again.
- **The stand-in escapes each prompt it takes.** Its argument's, one
  typed into its terminal and one the plugin's module submits, so the
  walkthrough under herdr proves the whole path. It wraps none in paste
  tags: herdr types into a program that has not turned bracketed paste
  on.
