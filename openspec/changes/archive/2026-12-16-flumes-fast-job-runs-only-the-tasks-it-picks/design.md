# Design

## Context

The job `fast` of `.github/workflows/ci.yml` runs on Linux and macOS with no Nix. It runs the check-fast layer, less the 21 tasks tagged `devenv`, which need a tool or a variable that only the devenv shell gives. Its last step is `sh try-again.sh moon run ':#check-fast' --query 'taskTag!=devenv'`.

In moon 2.6.1, `moon run`'s `--query` picks projects. Take a scratch workspace whose project `one` holds `shell`, tagged `[check-fast, devenv]`, and `plain`, tagged `[check-fast]`, and whose project `two` holds `plain`, tagged `[check-fast]`. There `moon run ':#check-fast' --query 'taskTag!=devenv'` runs `one:plain`, `two:plain` and `one:shell`. `moon query tasks 'taskTag=check-fast && taskTag!=devenv'` gives `one:plain` and `two:plain`. In the tree, the query gives 36 tasks before this change and 37 after it, and none is tagged `devenv`.

`moon query tasks` prints JSON when its output is no terminal. Each task carries its `target` and its `tags`. `check-release.sh` reads the query's JSON with jq too.

The claims this change relies on:

- `a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins@964c93b173ac` (proposed): a job picks a tier's tasks by their tags, takes its targets from `moon query tasks`, and never uses `moon run --query`.
- `nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages@0d6f717edaec`: the fast job still installs no Nix.
- `tools-at-their-pinned-versions@274efe1244ff`: moon is `.prototools`' on the runner and on a host. jq is devenv's on a host and the runner's in CI, as for the layer's other tasks that read JSON.
- `one-task-per-check` and `each-part-is-a-moon-project`: the new check is one root task.
- `a-code-comment-says-its-point-or-names-a-claim`: each new comment says its point.

## Decisions

1. **One script picks the targets.** `fast-targets.sh` runs `moon query tasks 'taskTag=check-fast && taskTag!=devenv'` in the workspace of the folder it runs in, and jq gives each task's `target`, one a line. It fails, after moon's own words, where moon fails, where jq reads no tasks, or where moon picks no task. CI runs it, and `root:fast-targets` runs the same script, so the check holds what CI runs. A pick that is written in the workflow alone is one that no check runs.

2. **The targets go through a file.** The job runs `sh try-again.sh sh fast-targets.sh "$RUNNER_TEMP/fast-targets"`. Given a file, the script writes the targets into it and prints one line that names how many it picked, and which. `try-again.sh` writes its own words to its output, so the targets are never read from that output. The next step runs `xargs sh try-again.sh moon run <"$RUNNER_TEMP/fast-targets"`. xargs passes each target to `moon run` as one word. `moon run $(cat …)` would do the same, but shellcheck, which actionlint runs, refuses it (SC2046). The pick never writes an empty file, so xargs runs `moon run` once, on GNU and on BSD alike. Both steps run through `try-again.sh`. moon fetches its toolchain plugins from GitHub at its first command in the job, which is now the pick, and cargo fetches weir's crates in the run.

3. **`root:fast-targets` holds the pick to the tags.** `check-fast-targets.sh` runs the pick over two scratch workspaces and over the tree:
   - Over the workspace of the context above, the pick gives `one:plain` and `two:plain`. Given a file, it writes them there and says so.
   - Over a workspace whose one check-fast task carries `devenv`, the pick fails and says that it picks no task.
   - Over the tree, the pick equals the tasks that `moon query tasks`, with no query, gives with the tag `check-fast` and without `devenv`. jq selects them by each task's `tags`, not by moon's query language. The check names each task tagged `devenv` that the pick holds, each task it holds with no `check-fast`, and each check-fast task it leaves out.

   `moon run` gives its task `MOON_WORKSPACE_ROOT`. A moon that runs inside the task takes that workspace, whatever folder it runs in, so the scratch picks run without the variable. The task carries `check-fast` alone, since it needs moon and jq, which the runner gives, and no tool of the shell.

4. **`nix:test` refuses `moon run`'s `--query`.** `workflow.nix` reads each line of the job `fast`'s shell, with its comments left out. A line that runs `moon run` with `--query` fails "The workflow's fast job", which names the line. "A fast job that picks its tasks with moon run's --query" plants the old step in a copy of the workflow and expects the function to find it. The fast job's steps are held in order: rustup, moon's setup action, Node.js, OpenSpec, the pick, the run. The downloads case holds both moon steps to `try-again.sh`.
