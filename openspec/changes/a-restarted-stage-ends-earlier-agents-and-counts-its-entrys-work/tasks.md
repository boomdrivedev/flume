# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The tests

- [ ] 1.1 The conformance scenarios "a retry naming a session of a stage's entry that is over is refused", "an agent of a passed stage's session working on holds the next stage's session waiting", "a session entered while the host has no room counts what the place commits while it waits" and "a session's second start ... delivers on the first start's commit" in `crates/flume-conformance/src/engine/statecharts.rs` hold the scenarios of the `stage-runs` and `statechart-kinds` deltas. The first three fail before 2.1 to 2.3; the fourth holds before and after. Check: `devenv shell -- cargo test -p flume-conformance --test engine the_engine_passes_its_scenarios`.

## 2. The starts

- [ ] 2.1 `chart::over` gives the refusal of a session whose stage no longer works at its entry, naming the sessions of the entry that works; `claim` in `crates/flume-core/src/start.rs` returns `Start::Over` for it, and the retry act in `crates/flume-core/src/acts.rs` refuses it before it ends or answers anything (design 1). Check: as 1.1.
- [ ] 2.2 `end_over_agents` in `crates/flume-core/src/chart.rs` ends, before a statechart session's claim, each live agent of a session whose stage no longer works, once quiet or stopped; `claim` holds the session waiting for room, its count not begun, while one stays live (design 2). Check: as 1.1.
- [ ] 2.3 `entered` in `crates/flume-core/src/start.rs` begins a stage's count where `claim` writes it waiting with no count, and the start made later carries it (design 3). Check: as 1.1.

## 3. The spec

- [ ] 3.1 The `stage-runs` delta adds "A stage that waits for room counts from its entry", and the `statechart-kinds` delta adds "A session of an entry that is over starts no agent" and a scenario of "A session's deliverables are its stage's". Check: `sluice exec <base> -- moon run root:changes`.
