# Tasks

The group is a heading for reading. Each task names the narrowest check
that shows it done, run as written.

## 1. The carried-on run

- [x] 1.1 The open-sessions scenario "carried on: a code agent answered in its session through its deliver part, then working five minutes and quiet with nothing delivered, …" settles a fix's code run carried on after its answer with the watch's settles, and reads it ended short at its 30-minute limit from its first quiet reading. Check: `sluice exec main -- moon run conformance:test`.

## 2. An agent flume cannot read

- [x] 2.1 `StartHeld::unread_since`, left out of the JSON while none, reads back, and a start written before reads none (`a_start_read_unread_reads_back`). Check: `sluice exec main -- moon run seams:test`.
- [x] 2.2 The settle records `unread_since` at its first reading of a begun stage's agent neither quiet nor working, asking or waiting on own work, logs it once, and clears it at any other reading and at an answer handed to the session; the line reads `agent unread` while it stands (stage-runs scenario "end: an agent flume cannot read is not quiet: …"). Check: `sluice exec main -- moon run conformance:test`.
- [x] 2.3 Under the printed command, which reads no agent's state, `flume hook status-line` in a begun code agent's session prints its line ending `agent unread` (`hooks::the_status_line_of_a_code_agent`). Check: `sluice exec main -- moon run flume:test-files -- --test profiles hooks::`.
- [x] 2.4 The site's held-state reference and the Claude Code guide's table of line states name `unread_since` and `agent unread`. Check: `sluice exec main -- moon run site:build`.
