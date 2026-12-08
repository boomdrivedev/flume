# Tasks

The group is a heading for reading. Each task names the narrowest check
that shows it done, run as written.

## 1. The Rex profile

- [x] 1.1 The send and send_to read the block's `modes` before they type, and refuse with nothing typed where Rex refuses that read. Where bracketed paste is on, they hand the text over as Rex's paste, one `block.event` for each of `paste_pieces`, in the block's Rex session, found by its view where the record names none; else they type it by `send` in pieces as before. The unit tests `a_prompt_goes_as_one_paste_where_the_program_takes_pastes` and `a_paste_is_the_whole_text_or_cut_after_a_whitespace_within_a_request` hold "The calls of a paste" and "A text past what one request holds". Check: `devenv shell -- cargo test -p flume --lib profiles::terminal::rex::tests::a_p`.
- [x] 1.2 The tools test's stand-in turns bracketed paste on under `STAND_IN_PASTE`, takes a paste's text as typed and keeps each paste it took. The tools test `a_prompt_past_one_read_reaches_an_agent_that_takes_pastes_as_one_paste` holds "A prompt past one read", and the tests of "Rex's send leaves nothing typed" still pass. Check: `devenv shell -- cargo test -p flume --features tools --test tools terminal_rex::`.

## 2. The site

- [x] 2.1 The guide's section on places under Rex says that a prompt goes into a block as one paste where its program takes pastes. Check: `sluice exec <base> -- moon run site:build`.

## 3. The spec

- [x] 3.1 The change's deltas validate and archive cleanly. Check: `sluice exec <base> -- moon run root:changes`.
