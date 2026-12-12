# Why a change@6 apply stage begun under plugin 0.51.1 did not end after the 0.52.0 deploy

Read on deneb on 2026-12-12, from the stage's record in the place's own
folder, its agent's transcript, the plugin folders flume wrote under
`$XDG_DATA_HOME/flume/plugins/claude/`, the 0.51.1 binary still in the
Nix store, and flume's tags v0.51.1, v0.51.4 and v0.52.0 and main at
0e0e1f0bd. Nothing was installed or changed.

The place is boomdrive/4036, `change--the-page-and-the-site-wear-boomdrives-mark`,
kind `flume/change@6`. Its agent is
`flume:4ec8d8100660:change--the-page-and-the-site-wear-boomdrives-mark:main.apply#1/1:1`.

## The 0.52.0 host takes the 0.51.1 plugin's quiet end

- The agent's Stop hook is `flume hook stop`. It asks the core for the
  stop check, and where the check gives no words, it asks flume host to
  settle the place: the hello `{"hello":"flume/<version>"}`, then
  `{"ask":"settle","place":<location>,"on_quiet":true}`.
- From v0.51.1 to main, nothing changed in `plugins/claude/hooks`, in
  `crates/flume/src/profiles/agent` or in the socket's settle ask.
  flume host answers any hello and reads the ask as before. So a 0.51.1
  hook's quiet end is the same act as a 0.52.0 hook's, and 0.52.0 takes it.
- This agent's hooks did not even run 0.51.1. Its plugin is
  `0.51.1-0c9dbff18544`, which names the binary
  `/Library/Application Support/Boomdrive/flume`
  (each-hook-calls-the-binary-that-started-the-agent-and-never-holds-it-up).
  The deploy replaced that file in place at 14:30Z, and flume host has
  run from it as 0.52.0 since 14:31Z. So the Stop hook at 15:41:58Z ran
  0.52.0. The transcript shows it ran in 241 ms, with no error and no block.
- The 0.51.1 binary in the Nix store reads the place through the 0.52.0
  host's socket without error.
- v0.52.0's store version 5 (`LaunchDeclined`, `SPOKEN = [1, 2, 4]`)
  holds a host's decline of a launch's offer. No hook and no stage's end
  reads or writes it.

So neither case of the brief applies: no act of 0.51.1's is refused or
unread. The note "the agent runs flume's plugin version 0.51.1, and this
flume is version 0.52.0" is true, but it is not why the stage stayed begun.

## What held the stage: the agent's own work

- At 23:42:03Z on 12-11, the agent ran a Bash call, "Pin resvg and add
  export". Claude Code 2.1.327 stopped waiting on it at its two-minute
  bound. At 23:44:05Z the tool's result carries
  `timedOutAfterMs: 120000` and `backgroundTaskId: bxkqrt10o`: Claude
  Code moved the command into the background and let it run.
- The command never finished. The transcript holds no
  `<task-notification>` for `bxkqrt10o` until 15:52:08Z on 12-12. That
  notification says `killed`, and the task's output file ends `[killed]`.
- The agent ticked 9 of 9 tasks and went quiet at 23:54:57Z on 12-11,
  under the 0.51.4 host, and again at 15:41:58Z on 12-12. Each time its
  own work still ran.
- flume reads the agent's own work from the transcript: a
  `backgroundTaskId` with no `<task-notification>`, `KillShell` or
  `TaskStop` for it is work that still runs (`own_work` reads yes). An
  agent whose own work runs is not quiet
  (the-stop-check-sends-back-an-agent-that-would-go-quiet-with-nothing-done-and-nothing-said:
  "Waiting on its own work, or on a person's answer, is not going quiet").
  So `read_end` never ended the delivered stage. The 0.51.4 host would
  not have ended it either, so the deploy is not the cause.

## What flume says of such a stage today

- The settle reads the stage delivered and the agent not quiet. It
  clears the stage's quiet count and does nothing else. A delivered
  stage is never read stuck. Only an agent read `working` can work past
  its limit. An agent read `waiting` with its own work running is not
  "unread". So nothing is logged, and no place's recipient is told.
- `flume status` prints the agent's state alone, `waiting`, and the
  plugin version note. `own_work` appears only in `flume --json status`.
  The person saw a waiting agent with nothing left to do and a version
  note, so they read the version as the cause.
- `flume settle` changes nothing while the work runs. `flume retry` is
  refused while the agent is live. So the ways on are to end the
  background task in the agent's pane, after which the next settle ends
  the stage delivered, or to end the agent with `flume stop`, after
  which `flume retry` starts the stage over.

## What follows for flume

- A host takes the acts of an earlier plugin's hooks because those acts
  have not changed since 0.51.1. No claim says a host must, and no test
  holds it.
- The stage was stranded by its agent's own work, which flume reported
  nowhere a person reads. A fix is in what status and the place's
  recipients are told: the agent line names the agent's own work and
  the task that runs, and a delivered stage held by its agent's own work
  past the stage's limit is reported to the place's recipients once, as
  an agent working past its limit is
  (a-quiet-stage-is-reported-stuck-and-a-long-one-working-past-its-limit-and-neither-is-ended).
