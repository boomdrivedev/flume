# How herdr 0.9.5 lets go of a pane's agent, and where it holds on

Read on deneb on 2026-12-01, against the pinned herdr 0.9.5 and its source at
the tag `v0.9.5` (`src/terminal/state.rs`, `src/pane.rs`,
`src/app/actions.rs`, `src/detect/manifests/claude.toml`). It explains why
`stand_in::the_stand_in_under_herdr_takes_its_later_prompt_and_reports_its_state`
waits for ever, under the gate's load, for herdr to list no agent in its pane
once the stand-in's session has ended: main's `flume:tools` failed on it in
the runs `c32`, `c37` and `c46`, and timed out on it in `c59` (#194).

## What the stand-in does

The stand-in runs as `claude`, so herdr finds its process as it finds
Claude Code's. It also reports its state with
`pane report-agent <pane> --source flume-stand-in --agent claude --state <state>`,
as `working` when a turn starts and `idle` when it ends. It reports `idle`
at its last turn's end and exits a few milliseconds later. The pinned
Claude Code reports no state: herdr reads its state from its screen.

## How herdr ends the agent

- **A process exit clears a reported agent, with one exception.** When
  herdr's detector finds the `claude` process gone, it clears the
  reporter's hold on the pane. It keeps that hold when the report is
  newer than the exit (`newer_custom_authority`,
  `set_detected_state_with_screen_signals_at`). The detector stamps a tick
  with the time before it probes the foreground process. So a report that
  herdr applies after a tick starts, from a process that has gone by the
  time that tick probes, counts as newer than the exit. Nothing then
  clears the hold: the process is gone, and herdr drops later reports from
  the same source (`recent_agent_process_exit`). The stand-in's last
  report comes just before its exit, which is that window. The gate's
  load makes the window wide. At light load it did not show in 72 runs.
- **A report that reaches a pane at its prompt sticks.** With no agent
  process in the pane, a report of `claude idle` holds for good: herdr
  watches the shell's return only for an agent it cannot name
  (`self_reported_agent_active`), and it names `claude`.
- **A release while the process still runs sticks too.**
  `pane release-agent` while the `claude` process is in front keeps the
  agent that herdr found by its process (`process_owns_agent`). It then
  resets detection and suppresses that agent (`begin_graceful_release`),
  so its exit is never seen. The pane lists `claude` with state `unknown`
  for good. Releasing at the stand-in's exit hung this test on its first
  run in `flume:tools`, with all 151 other tests passing.
- **A release after herdr has seen the exit clears everything.** With
  `recent_agent_process_exit` set, a release clears the agent, its state
  and the hold. Before herdr's next probe sees the exit, a release resets
  detection as above and sticks.
- **herdr does not always find the process by itself.** Started by
  `pane run` through a launcher that `exec`s it, the process keeps the
  launcher's group. Under load, herdr's window for finding it (8 seconds)
  passed in 13 of 40 runs with no agent found. So herdr's reading of the
  stand-in's terminal title alone (`✳ ` for idle and a half circle for
  working, as the pinned release writes it and the `claude` manifest
  reads it) never read `idle` in those runs.

## Experiments

| Sequence in a pane of a scratch herdr server | What `pane get` gave after |
|---|---|
| `report-agent idle` with no agent process | `claude idle` for good |
| then `release-agent --seq 100` | no agent |
| then `report-agent idle --seq 99` | no agent: the lower number is ignored |
| `claude` runs, no reports, exits | no agent within 2 s |
| `claude` runs, reports `idle`, exits | no agent within 2 s |
| `claude` runs, reports `idle`, is released while running, exits | `claude unknown` for good |
| `claude` runs, reports `idle`, exits, is released after | no agent |

## What follows for flume

- **The stand-in cannot both report by `report-agent` and leave reliably.**
  With herdr 0.9.5, a report just before the exit can hold the pane for
  good, a release before herdr sees the exit holds it for good, and the
  stand-in cannot see when herdr has seen its exit.
- **The pinned Claude Code avoids this** because herdr reads it by its
  process and its screen, and it reports nothing. The stand-in reports
  because herdr does not always find its process by itself.
- **Not confirmed:** whether a later herdr fixes either hold. The race was
  not reproduced outside the gate's load, so no fix can be shown to pass
  by a single run.
