# Verify

The verify of `each-agents-processes-end-with-the-agent` on
`change/each-agents-processes-end-with-the-agent` at `6a87a1eca`, cut
from `bolt/each-agents-processes-end-with-the-agent` at `d4c6f0d37`, on
2026-12-09, on a macOS host.

The verdict: the whole checks pass, every task is done, the change
validates, and the work meets each requirement and scenario of its
specs. The change is archived.

## The whole checks

`sluice exec bolt/each-agents-processes-end-with-the-agent` ran the
gate's checks, `check-static`, once on the branch as it stands. The run
checked the projects that the branch's 20 commits since `d4c6f0d` affect.
It passed all 12 tasks and recorded them under their keys for `6a87a1e`:

- `conformance:format`, `conformance:lint`
- `core:format`, `core:lint`
- `fakes:format`, `fakes:lint`
- `flume:format`, `flume:lint`
- `nix:typecheck`
- `root:format`
- `seams:format`, `seams:lint`

## OpenSpec

- `openspec instructions apply --change each-agents-processes-end-with-the-agent --json`
  gives `state: all_done`, with all 17 tasks done (1.1 to 1.4, 2.1 to
  2.4, 3.1 to 3.4, 4.1 to 4.4 and 5.1).
- `openspec validate each-agents-processes-end-with-the-agent --strict`
  gives "Change 'each-agents-processes-end-with-the-agent' is valid".
- `openspec status --change each-agents-processes-end-with-the-agent`
  gives 4 of 4 artifacts complete: the proposal, the specs, the design
  and the tasks.

## The requirements and their scenarios

Each scenario's test was read against the scenario's words and the code
it covers, and each was run once, as its task names it, through
`devenv shell -- cargo test …`. All 13 passed, none failed. Task 5.1's
check, `sluice exec bolt/each-agents-processes-end-with-the-agent -- moon run site:build`,
passed, every internal link valid.

### agent-processes

The engine's scenarios run over the fakes in
`crates/flume-conformance/src/engine/agent_processes.rs`, through
`each_agents_processes_end_with_the_agent` in
`crates/flume-conformance/tests/engine.rs`, which passed with its 11
scenarios. `suite.rs` adds them to the cited scenarios.

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| Each start asks the host for its hold | A host with a scope | engine `a_host_with_a_scope`, cites 16 | passes. One `hold <secret>` logged; the opened command's `hold` is `/host/bin/hold <secret> --`; the place records the hold with `hold-<secret>`, `ended_at` none. `start.rs` asks `host.hold` and pushes the `HoldHeld` in the write that records the start, before `open` |
| Each start asks the host for its hold | A host with none | engine `a_host_with_none`, cites 16 | passes. The opened command carries no hold words; the hold is recorded with no scope, not ended |
| Each start asks the host for its hold | A run's hold | engine `a_runs_hold`, cites 16 | passes. update@1's move's run command carries the hold words for the run's secret; the run's hold is recorded with its scope |
| A closed agent's hold ends at once | A delivered stage's agent closed | engine `a_delivered_stages_agent_closed`, cites 40 | passes. One close; the first end asked names the start's secret, and the close was logged before that end ran. `AgentOn::close` ends the hold only on `Closed` |
| A closed agent's hold ends at once | A close refused | engine `a_close_refused`, cites 31 | passes. No end asked; a failure names the start's identity |
| A closed agent's hold ends at once | A drop | engine `a_drop`, cites 52 | passes. The drop closes the agent and the start's hold is ended |
| A start no longer live has its hold ended once | An agent that stopped by itself; The next settle | engine `an_agent_that_stopped_by_itself`, cites 45 | passes. The stage is lost, one end asked, `ended_at` the fake clock's time; the next settle asks none. `settle.rs` runs `end_live_holds` after `read_waiting` and after each step |
| A start no longer live has its hold ended once | A start written before | engine `a_start_written_before`, cites 45 | passes. With `start_holds` cleared, the settle ends the start's secret and records it ended with no scope, though the fake has a scope |
| A hold that leaves a process is named and ended again | A process left, then ended | engine `a_process_left_then_ended`, cites 45 | passes. Ends asked at the first and second settles and none at the third; `ended_at` the second settle's time; one failure names `41 sleep` |
| A tidy ends every hold before the place goes | A dropped place | engine `a_dropped_place`, cites 16 and 64 | passes. The location stands while the hold ends; the tidy removes the place. `tidy.rs` runs `end_holds` before the teardown and removal |
| A tidy ends every hold before the place goes | A process left at the tidy | engine `a_process_left_at_the_tidy`, cites 16 and 64 | passes. The place is kept as `Kept::Teardown` at "the end of its agents' processes", its words holding `41 sleep`; the next tidy removes it. `keep_for_ends` clears `start_holds` |
| The real host holds a start in a scope where it has one | A shell held in its scope | `flume` `host::the_real_host_holds_a_start_in_its_scope_where_it_has_one` | passes on this host, which has no scope: the hold has no words and no scope. The scope's branch, both sleeps in `flume-agent-<digest>.scope` and neither after the end, runs only on Linux with cgroup v2 and a user manager, and did not run here. `hold.rs` names the scope for 16 hex digits of the secret's SHA-256, never the secret |
| The real host ends every process that carries a start's mark | Every process of the mark, and no other | `flume` `host::a_hold_ends_every_process_that_carries_its_mark` | passes, in 5.6 seconds: the end answers ended; the process in its own session, the orphan and the one that ignores SIGTERM all ended by a signal; the other secret's process ran on until its own end. `end_marked` skips its own process and reads each environment again before each signal |
| The real host reads a process's environment | A child's environment read | `flume` `host::a_processs_environment_is_read` | passes. The child's environment holds `FLUME_TEST_MARK=here`; process 99999999 reads none |
| The login environment carries the user's runtime folder | The runtime folder kept | `flume` lib `host::tests::the_login_shell_starts_with_the_runtime_folder` | passes. `LOGIN_NAMES` holds `XDG_RUNTIME_DIR`, and `login_environment_of` keeps `/run/user/1000` through a shell that sets nothing |

### seam-contracts

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| The host gives a start's hold and ends it | The types of a hold | `flume-seams` `round_trip::a_hold_round_trips` | passes. Both holds and both ends read back; the empty hold writes `{}`. The `Host` defaults give no hold and answer left in `ENDS_NO_HOLD` |
| An agent's command carries its hold's words | A command with its hold's words and one without | `round_trip::a_command_carries_its_holds_words` | passes. The bare command's JSON has no `hold`; one written before reads with none |
| A place records its starts' holds | Round trips of a place's holds | `round_trip::a_places_holds_round_trip` | passes. The unended, unscoped hold writes neither field; a place written before reads with no hold and writes back unchanged |

### seam-fakes

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| The fake host scripts a hold and its end | A scope, an end that leaves a process, and what runs during an end | `flume-fakes` `fakes::the_fake_host_scripts_a_hold_and_its_end` | passes. `s1` has no hold, `s2` has `/host/bin/hold s2 --` and `hold-s2`; the first end left `41 sleep` and ran what was given once, the second answered ended and ran nothing; the log holds the four calls in order |

### terminal-profiles

| Requirement | Scenario | Test | Outcome |
|---|---|---|---|
| herdr starts a program in its hold | A program started in its hold | `flume` tools `terminal_herdr::herdr_starts_a_program_in_its_hold`, under the pinned herdr | passes. The kind's link leads to the scratch hold, which is given `--`, `amp`'s absolute path, `x` and `y`; `amp` runs in the hold's process; the open is taken |
| herdr runs a command in its hold | A run's line led by its hold | `flume` lib `herdr::tests::a_runs_line_leads_with_its_holds_words` | passes. The line quotes the hold's four words, then `/bin/sh`, then the path, each whole |
| Rex starts a program in its hold | A start script led by its hold | `flume` lib `rex::tests::the_start_script_runs_the_program_in_its_hold` | passes. The script execs `/usr/bin/env -i`, its variable, then the hold's words, the link and `--flag`, each quoted whole |
| The printed command prints the hold's words first | A line led by its hold | `flume` profiles `terminal_printed::the_printed_command_prints_the_holds_words_first` | passes. The agent's line ends `/usr/bin/systemd-run --user --scope -- /opt/flume/bin/flume ack launched -- amp` in the place; the run's line ends with the hold's words before `/bin/sh` and its script |

### The site

Task 5.1: the architecture overview, under "What flume never does",
says flume leaves no process of an agent running. The install page's
"Ending an agent's processes" names cgroup v2, a running user manager
with `systemd-run` and `systemctl` on the login `PATH`, and
`XDG_RUNTIME_DIR`, and says every other host ends an agent's processes
by its secret. Neither page names a cloud's product.

## Observations

None of these stops the change.

- On this macOS host, the scope test ran only its branch for a host
  with no scope. The scope's branch runs only where a Linux runner has
  cgroup v2 and a user manager for its user (design 9).
- Design 8 lists clause 51 among the clauses the engine's scenarios
  cite. No scenario cites it, and no task asks one to.
- `a_process_left_at_the_tidy`'s failure message prints the host's hold
  calls and the place's held state beside why the place was kept. That
  is extra diagnosis and changes no outcome.
