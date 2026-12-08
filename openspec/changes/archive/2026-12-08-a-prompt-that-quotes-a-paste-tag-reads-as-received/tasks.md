# Tasks

The groups are headings for reading. Each task names the narrowest
check that shows it done, run as written.

## 1. The escape

- [x] 1.1 `paste::escaped` follows the release's pattern with its classes, `paste/classes.rs` for 2.1.322, and each form a paste into 2.1.322 and 2.1.327 delivered on 2026-12-08 is pinned in a unit test. Check: `sluice exec main -- cargo test -p flume --lib paste`.

## 2. The receipt

- [x] 2.1 `received` and `holds_prompt` read the sent prompt by `as_sent`; a prompt that quotes the tag's forms reads received at its first delivery, the deneb brief reads received, and a prompt that differs does not. Check: `sluice exec main -- cargo test -p flume --test profiles agent_claude::`.
- [x] 2.2 The hook acks a prompt that quotes the tag by the digest flume reads it by. Check: `sluice exec main -- cargo test -p flume --test profiles hooks::a_prompt`.

## 3. The tools layer

- [x] 3.1 The pinned release holds the escape's fragments, and its own builder, run by Bun, gives the shape and classes flume holds. Check: `sluice exec main -- cargo test -p flume --features tools --test tools claude_words::`.
- [x] 3.2 The stand-in escapes each prompt it takes, and a fix whose brief quotes the tag is begun at its first sending under herdr. Check: `sluice exec main -- cargo test -p flume --features tools --test tools walkthroughs::a_brief_that_quotes_a_paste_tag_is_received_at_its_first_sending_under_herdr`.

## 4. The words

- [x] 4.1 The Claude Code guide's received ack and its release checks name the escape. Check: `devenv shell -- sh -c 'cd site && vale src/content/docs/guides/claude-code.mdx'`.
- [x] 4.2 The change's delta validates and archives cleanly. Check: `sluice exec main -- moon run root:changes`.
