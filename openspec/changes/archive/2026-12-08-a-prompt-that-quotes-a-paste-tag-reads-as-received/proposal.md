# A prompt that quotes a paste tag reads as received

## Why

On deneb, on 2026-12-08, under flume 0.48.0, Claude Code 2.1.327 and the
herdr terminal, the place fix--main--a-prompt-sent-through-rex-reaches-the-agent-whole
got its brief as one paste. Its agent did the work (commit 7f301b0cd),
but the place's start shows `prompt.received_at` null after two
sendings, and flume recorded `stage/code/1/never-begun`. Both receipts
in the agent's received record carry the digest `9e9398ae…`, while flume
looked for `92c356a8…`.

The brief quoted the opening and closing forms of Claude Code's paste
tag as text. Claude Code escapes every prompt's text, typed, pasted or
passed as its argument, so that none of it opens or closes a paste tag
of its own: it writes a backslash after each open bracket that starts
the tag's name. The opening form reached the agent as
`<\pasted_content`, the closing form as `<\/pasted_content`.
`as_received` took the real paste tags off but read the sent prompt as
written, so the two digests never met. The brief's prompt with the
release's escape applied, its whitespace collapsed, gives `9e9398ae…`.

Read from the release itself, the escape is wider than those two forms.
The release builds a pattern for its tag's name: the name in either
case, `-` for `_`, each letter or bracket also as a character it reads
as one (`＜`, a Cyrillic `а`), any run of characters that are not
letters between the bracket and the name (`< `, `<//`), and whatever
shows nothing between the name's characters. It replaces the bracket
with `<\`. The escape cannot be undone: `<pasted_content` and
`<\pasted_content` both reach the agent as `<\pasted_content`, and `＜`
is gone.

## What Changes

- **The sent prompt is read as Claude Code delivers it.** The Claude
  Code profile applies the pinned release's escape to the prompt it
  sent, then reads it as it reads what the agent received: paste tags
  taken off, whitespace collapsed. The received ack, the start's
  receipt and the transcript's reading all compare so. The received
  text is never read back to the text sent, and nothing else is
  forgiven: a prompt that differs from the one the agent received
  reads not received.
- **The escape follows the release's own pattern.** flume's escape
  follows the pattern's shape step by step, with the release's own
  character classes, read from its program by running its code under
  Bun and kept in the profile as ranges of code points.
- **The tools layer holds the escape to the pinned release.** The
  release must hold the escape's source fragments byte for byte, and
  the release's own builder, run by the devenv shell's Bun, must give
  the shape and the classes flume holds.
- **The stand-in escapes as the release does.** Each prompt the stand-in
  for Claude Code takes, it takes escaped, so a walkthrough under herdr
  reads a quoted tag as a real agent gives it.
- **The guide says so.** The Claude Code guide's received ack says that
  flume reads its own prompt with Claude Code's escape, and that the
  escape is checked against the release.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `agent-profile`: a prompt that quotes Claude Code's paste tag is read
  as Claude Code delivers it, escaped, and received at its first
  sending; the scenario "Text that only looks like a paste tag" says
  what the agent receives and how flume reads it.

## Impact

- `crates/flume/src/profiles/agent/claude/`: `paste.rs` and its
  `paste/classes.rs`, new; `as_sent` in `mod.rs`, which `received`
  reads by; `transcript.rs`'s `holds_prompt`.
- `crates/flume/tests/profiles/`: the profile's and the hook's tests,
  two fixtures of the deneb brief, the stand-in, a walkthrough under
  herdr, and `tools/paste_classes.ts` with its checks in
  `tools/claude_words.rs`.
- `site/src/content/docs/guides/claude-code.mdx`.
- No new crate, dependency or tool: Bun is already in the devenv shell.
