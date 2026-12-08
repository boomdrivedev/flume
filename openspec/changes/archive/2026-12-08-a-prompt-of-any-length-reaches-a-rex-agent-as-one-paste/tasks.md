# Tasks

The group is a heading for reading. Each task names the narrowest check
that shows it done, run as written.

## 1. The Rex profile

- [x] 1.1 `pieces` cuts a text into pieces of at most `PIECE` bytes as Rex's request writes them, each character counted by `encoded_len`, for a paste, a typed text and the relay alike. The unit test `a_piece_is_what_one_rex_request_holds_and_a_paste_spaces_rexs_controls` holds "A piece that one request holds". Check: `devenv shell -- cargo test -p flume --lib profiles::terminal::rex::tests::a_piece`.
- [x] 1.2 Where bracketed paste is on, the send and send_to write `PASTE_START`, `pasted_text` of the text and `PASTE_END` by `send` in `pieces`, the start in the first and the end in the last, and write `PASTE_END` alone where a later piece is refused. The unit test `a_prompt_goes_as_one_paste_where_the_program_takes_pastes` holds "The calls of a paste", "A text past what one request holds" and "A piece refused inside a paste". Check: `devenv shell -- cargo test -p flume --lib profiles::terminal::rex::tests::a_prompt_goes`.
- [x] 1.3 The tools test's stand-in splits a paste at the escapes in one pass. The tools tests `a_prompt_past_sixty_thousand_bytes_reaches_an_agent_that_takes_pastes_as_one_paste` and `flumes_paste_writes_each_control_as_rexs_own_paste_writes_it` hold "A prompt past what one request holds" and "Rex's paste and flume's write the same", and the other tests of the Rex profile still pass. Check: `devenv shell -- cargo test -p flume --features tools --test tools terminal_rex::`.

## 2. The site

- [x] 2.1 The guide's section on places under Rex says that a prompt of any length goes into a block as one paste where its program takes pastes. Check: `sluice exec main -- moon run site:build`.

## 3. The spec

- [x] 3.1 The change's deltas validate and archive cleanly. Check: `sluice exec main -- moon run root:changes`.
