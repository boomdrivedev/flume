# Proposal

## Why

flume's CI on main failed at f5722ecf (run 48593300932, fast on ubuntu-latest). The host test `a_processs_environment_is_read` read no environment for a `sleep` it had just started. The same test passed on the runs before and after. On Linux a start returns once the child's exec cannot turn back, before the exec has laid out the child's environment. The exec gives the child its new memory first, and `/proc/<pid>/environ` reads empty until the environment is there, so the read answered none for a living process. A Linux container with every core busy showed it on 47 of 3000 starts.

The real host meets the same race. Its end of a start's hold reads each process's environment for the start's mark, and ends at the first listing that finds none (`every-process-of-a-stages-agent-ends-with-the-agent`). A marked process caught in its exec at that listing reads as unmarked, so the end can answer ended while the process runs on.

## What Changes

- **The read waits out an exec.** On Linux, the real host's read of a process's environment reads its `stat`, then its `environ`. While `environ` is empty and the `stat` shows the process caught in its exec, with memory but no code yet, it reads both again each millisecond, for up to one second. A process with an empty environment, one with no memory and one it may not read are read as none at once, as before.
- **The test waits for its child's own memory.** Before a start returns on Linux, the child can still run in its parent's memory, whose environment its table gives. The host test `a_processs_environment_is_read` waits until its child runs a program other than the test's, then reads.

## Capabilities

### New Capabilities

### Modified Capabilities

- `agent-processes`: the real host reads a process caught in its exec once the exec has laid out its environment.

## Impact

- `crates/flume/src/host/process.rs`: Linux's `environment`, and the read it calls with `/proc` and a pause under the bound.
- `crates/flume/tests/host.rs`: `a_processs_environment_is_read` waits for its child's own program.
- macOS's read is unchanged.
- No seam, no core and no profile changes.
