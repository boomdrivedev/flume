# Tasks

Each task names the narrowest check that shows it done.

## 1. The seam

- [x] 1.1 In `crates/flume-seams/src/held.rs`, `StageEnd` keeps `idle_since`, left out where none. An end that writes one reads it back, and an end written before reads none. Check: `devenv shell -- cargo test -p flume-seams an_end_flume_ended_short_keeps_since_when_its_agent_was_quiet`.

## 2. The core

- [x] 2.1 In `crates/flume-core/src/end.rs`, the settle that reads a stage stuck ends it short, needing an answer, in flume's words, with `idle_since`, the agent's last words and the commits since the start. The agent is kept open as for an agent's own stop-short, and no agent is ended. Check: `devenv shell -- cargo test -p flume-conformance --test engine`.
- [x] 2.2 In `crates/flume-core/src/ends.rs`, the end's words name the agent, the time it was quiet and `flume retry <place>`, with `--stage` in a statechart place. Its notice adds `clear:` and that command, and every other notice is as before. Check: `devenv shell -- cargo test -p flume-conformance --test engine`.

## 3. The conformance suite

- [x] 3.1 In `crates/flume-conformance/src/engine/end_delivery.rs`, the scenario "An idle agent's stage ends short with one notice" holds: code ends short at its limit, `ops` gets one notice that names the retry, no agent is ended, the place waits on code's answer, and the retry starts code afresh. Check: `devenv shell -- cargo test -p flume-conformance --test engine`.
- [x] 3.2 The scenarios that read a stage stuck read it ended short: `s17_stuck` in `stage_runs.rs`, and each other scenario that the engine suite shows failing on a stuck stage. Check: `devenv shell -- cargo test -p flume-conformance --test engine`.

## 4. The site

- [x] 4.1 The guides and references say that flume ends a stuck stage short with one notice that names `flume retry <place>`, and the state reference names `idle_since`. Check: `sluice exec <base> -- moon run site:build`.
