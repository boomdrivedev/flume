# Tasks

Each task names the narrowest check that shows it done, run as written. The verify stage runs the repository's whole checks once.

## 1. The start's record in a file

- [x] 1.1 `crates/flume-core/src/start_record.rs` holds `RECORD_VARIABLE` (`FLUME_RECORD`), the path `ran/<identity>/record.json` under a place's own folder, and the reader that gives the place's own folder and the record only where the record's digest of `FLUME_AGENT` is the one a given identity and secret make (design 1 and 2). The unit test `a_record_file_is_read_only_by_its_own_start` reads a file back under its start's identity and secret, and is refused under another secret, under another identity, with no file and with a file that is no record. Check: `sluice exec <base> -- cargo test -p flume-core --lib a_record_file_is_read_only_by_its_own_start`.
- [x] 1.2 `Engine::open` in `crates/flume-core/src/start.rs` lists the file in the command and names it in the command's environment, where the agent's profile builds started, from the record `AgentClaim` carries (design 1). Scenarios in `crates/flume-conformance/src/engine/start_integrity.rs`: `start integrity: a start's record stands in its own file when its agent opens, with no value and no secret`, `start integrity: a resumed start's record stands in a file of its own` and `start integrity: a start through the launcher and a command's run have no record file`. Every scenario that compares a command's whole environment or files takes the new entry, and the two of `own_settings.rs` that read no file listed read no file but the record, as the own-settings delta gives. Check: `sluice exec <base> -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.
- [x] 1.3 The scenario `stage runs: an agent waiting at its empty prompt is sent its prompt once, at the settle after its word is written` stands in the engine's scenarios. Check: `sluice exec <base> -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.

## 2. The hooks

- [x] 2.1 `ack_started` and `ack_received` in `crates/flume/src/profiles/agent/claude/hook.rs` take the record from one function, which reads `FLUME_RECORD`'s file and builds no core, and builds the core only where the variable is not set (design 2). The test hosts of `crates/flume/tests/profiles/hooks.rs` and `hooks_claude.rs` give their hooks `FLUME_RECORD` as the printed environment gives it. The test `the_acks_build_no_core_where_the_record_file_stands` in `hooks.rs` runs both hooks with a build that panics, and finds both acks. Check: `sluice exec <base> -- cargo test -p flume --test profiles the_acks_build_no_core_where_the_record_file_stands`.
- [x] 2.2 An ack under another secret, with another start's `FLUME_RECORD`, or for a place whose own folder is gone writes nothing and makes no folder. Check: `sluice exec <base> -- cargo test -p flume --test profiles an_ack_is_taken_only_from_the_start_its_record_names`.
- [x] 2.3 With no `FLUME_RECORD`, both acks are taken through the core as before. Check: `sluice exec <base> -- cargo test -p flume --test profiles an_agent_with_no_record_file_acks_through_the_core`.
- [x] 2.4 The other tests of the hooks over the fakes pass with the record file in their environment, each comparison of a variable, a program, a session and a mode among them. Check: `sluice exec <base> -- cargo test -p flume --test profiles hooks::`.
- [x] 2.5 `began_otherwise` asks for the settle through an ask of `crates/flume/src/served.rs` bounded at 5 seconds in all, after it wrote what differed (design 3). The unit test `a_hooks_settle_ask_ends_at_its_moment` asks a socket that accepts and answers nothing, and is refused, naming the bound, once that moment comes. Check: `sluice exec <base> -- cargo test -p flume --lib a_hooks_settle_ask_ends_at_its_moment`.

## 3. A flume host that is slow or away

These tests stand in `crates/flume/tests/profiles/hooks_claude.rs` (design 4). Its `Host` gains a watch's bound of the test's own, and a hold on flume host's process: SIGSTOP when made, SIGCONT when dropped.

- [x] 3.1 With flume host stopped by SIGSTOP once the start's command is printed, both hooks exit 0 within 20 seconds with an empty error stream, and `started.json` and `received` stand before flume host runs again. flume host stays stopped for 21 seconds from the first hook's start. Once it runs again, the code stage reads begun with no settle, retry or other act asked. Check: `sluice exec <base> -- cargo test -p flume --test profiles a_start_goes_on_by_itself_after_flume_host_was_silent`.
- [x] 3.2 With flume host ended, the SessionStart hook exits 0 with an empty error stream and `started.json` stands. Once flume host is served again over the same state, the code stage reads started with no act asked, and is not never begun. Check: `sluice exec <base> -- cargo test -p flume --test profiles a_start_goes_on_by_itself_after_flume_host_was_away`.
- [x] 3.3 With flume host stopped by SIGSTOP, the UserPromptSubmit hook at a first prompt in another mode answers the block naming both modes within 20 seconds, and writes no received ack. Check: `sluice exec <base> -- cargo test -p flume --test profiles a_prompt_in_another_mode_is_blocked_while_flume_host_is_silent`.
- [x] 3.4 The crate's code and tests pass its lint. Check: `sluice exec <base> -- moon run flume:lint`.

## 4. The site

- [x] 4.1 `guides/claude-code.mdx` gives `FLUME_RECORD` among the agent's variables and says that both acks need no answer from flume host, `reference/state.md` gives `ran/<identity>/record.json`, `reference/configuration.md` gives the variable, and `reference/commands.md` says where `flume ack started` and `flume ack received` read the start's record. Check: `sluice exec <base> -- moon run site:build`.
