# Design

## Context

After its point of no return, Linux's exec does these steps in order:

1. It releases a parent that waits on a vfork child.
2. It gives the process its new memory, named for the new program.
3. It maps the program and lays out the arguments and the environment on the new stack (`create_elf_tables`).
4. It sets the process's code (`load_elf_binary`).

Rust's `Command::spawn` returns at step 1 through glibc's `posix_spawn`. Through fork and exec, it returns once the exec closes the child's descriptors, between steps 2 and 3. `/proc/<pid>/environ` reads the environment's span of the process's memory, and nothing while that span is unset.

So after a start returns, a child passes through three states:

- **In its parent's memory**, before step 2: `environ` reads the parent's environment.
- **Caught in its exec**, from step 2 to step 4: `environ` reads empty, and the `stat` shows a `vsize` above 0 and a `startcode` of 0.
- **Through**: the `stat` shows its code, and `environ` reads its environment.

A probe in a Linux container with every core busy read a child caught in its exec on 47 of 3000 starts, and a child in its parent's memory on 7 of 8000. The `startstack` field is no sign, because `setup_arg_pages` sets it before step 3. Linux's sources set the code after step 3 from 6.8 to the main line.

## Decisions

### 1. The read waits while the `stat` shows a process caught in its exec

`environment` reads the process's `stat`, then its `environ`. Where `environ` holds words, it answers them. Where it is empty and the `stat` showed memory with no code, it pauses a millisecond and reads both again, until one second has passed. Otherwise it answers none.

The `stat` is read first because the exec sets the code after the environment. So an `environ` read after a `stat` that shows the code holds the environment. Read the other way round, an exec that ends between the two reads leaves an empty `environ` beside a `stat` that shows the exec through.

- A process with no memory, a kernel's own or one that ended, shows 0 for both, and is read as none at once.
- A process of another user's shows 1 for its code, and its `environ` does not open.
- A process whose environment is empty, as `env -i` starts one, shows its code, and is read as none at once.

The bound is one second. An exec lays out its environment within milliseconds: the longest the probe waited was 21. An exec held longer is held on its program's file. The read answers none for that process, as for a process it may not read, so a listing of the host never waits long on it. The end of a hold reads it again at its next listing.

The path not taken: wait while `environ` is empty, up to the bound, and read no `stat`. Then each process with an empty environment costs the whole bound, and so does each kernel thread when the reader is root.

### 2. A child in its parent's memory reads its parent's environment, and the test waits past it

A process in its parent's memory has its parent's environment then, and the read answers it. For the end of a hold that is right: a marked process's child carries the mark until its exec. The host test asks for the environment that its child's start gave, which the child holds only from step 2 on. So the test waits until the child's program, as the table names it, is no longer the test's own. The table names the program from the process's memory, so it names `sleep` from step 2 on, and on a loaded host the read that follows still meets a child caught in its exec.

### 3. The forced order

The unit test `a_process_caught_in_its_exec_is_read_once_its_exec_lays_out_its_environment` reads a scratch table laid out as `/proc`. Its process shows memory and no code, with an empty `environ`, until the read's first pause, and its code and environment after the pause (`code-behaves-correctly-under-load`). Before this change the read answered none, and the test failed with CI's words, "the child's environment". The read takes the table's folder and its pause as parameters. `environment` gives it `/proc` and a sleep under the bound, and the test gives it a scratch folder and a pause that ends the exec.

## Risks

- A kernel that sets the code before it lays out the environment hides the state the read waits on, and the read answers none as before.
- A process that sets its own code to 0 with `prctl(PR_SET_MM)` costs one second each time it is read.
