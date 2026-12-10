# Tasks

Each task names the narrowest check that shows it done, run as written; `<base>` is the branch the place running it was cut from and lands on. The verify stage runs the repository's whole checks once.

## 1. The real host's read

- [ ] 1.1 The unit test `a_process_caught_in_its_exec_is_read_once_its_exec_lays_out_its_environment` in `crates/flume/src/host/process.rs` holds the `agent-processes` scenario "A process caught in its exec": a process of a scratch table caught in its exec until the read's first pause is read with its environment after one pause, and a process whose environment is empty, one with no memory, one not in the table and one still caught when the pause answers that the bound passed are read as none. It fails before 1.2 with "the child's environment". Check: `sluice exec <base> -- devenv shell -- cargo test -p flume --lib host::process::tests::a_process_caught_in_its_exec_is_read_once_its_exec_lays_out_its_environment`.
- [ ] 1.2 Linux's `environment` in `crates/flume/src/host/process.rs` reads through `environment_in`, which reads the process's `stat`, then its `environ`, and pauses and reads both again while `environ` is empty and the `stat` shows memory and no code, until a pause answers that one second has passed (design 1). Check: as 1.1.
- [ ] 1.3 The host test `a_processs_environment_is_read` in `crates/flume/tests/host.rs` holds the `agent-processes` scenario "A child's environment read": it waits until its child runs a program other than the test's, then reads (design 2). Check: `sluice exec <base> -- moon run flume:test-files -- --test host a_processs_environment_is_read`.
