# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The tests

- [x] 1.1 The conformance scenarios "a retry of a code stage that waits for room ends its wait before its fresh run waits again" and "a statechart session that waits for room once its stage passed" in `crates/flume-conformance/src/engine/drive_store.rs`, "a retry naming a session that waits for room ends its wait" in `statecharts.rs`, "a place left with a second stage waiting for room beside its current one" in `stage_runs.rs`, and "a retry of a stage whose agent is live, kept open and quiet" in `caller_acts.rs` hold the scenarios of the deltas. The first, third and fourth fail before 2.1 and 2.2; the second and fifth hold before and after. Check: `sluice exec <base> -- cargo test -p flume-conformance --test engine -- the_engine_passes_its_scenarios the_drive_store_agrees_with_status`.

## 2. The runs

- [x] 2.1 The retry in `crates/flume-core/src/acts.rs` ends, in its first write, the wait for room of each stage of a simple kind's place, or of the session it names in a statechart place, through `end_wait` in `crates/flume-core/src/start.rs` (design 1). Check: as 1.1.
- [x] 2.2 `holding` in `crates/flume-core/src/start.rs` names the run that holds the place, and `claim` and `claim_run` refuse with `Start::Holds`, which replaces `Start::AgentLive`, ending the refused stage's wait where another stage holds the place; the retry and the resume in `crates/flume-core/src/hibernate.rs` answer its words (design 2). Check: as 1.1.
- [x] 2.3 `end_over_agents` in `crates/flume-core/src/chart.rs` ends the wait for room of each session whose entry is over (design 3). Check: as 1.1.

## 3. The guide and the spec

- [x] 3.1 The retrying section of `site/src/content/docs/guides/callers-and-holds.md` says that a place runs one stage at a time and that a retry of a stage that waits for room ends the wait. Check: `sluice exec <base> -- moon run site:build`.
- [x] 3.2 The `stage-runs` delta adds "A place of a simple kind runs one stage at a time", the `caller-acts` delta "A retry replaces the place's run", the `drive-stores` delta "A retry ends a wait before its fresh run", and the `statechart-kinds` delta modifies "A session of an entry that is over starts no agent". Check: `sluice exec <base> -- moon run root:changes`.
- [x] 3.3 A new version of `each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one` is proposed to Boom, the brief its provenance. Check: `boom show each-start-runs-exactly-one-fresh-agent-and-a-place-has-at-most-one` gives it proposed.
