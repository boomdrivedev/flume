# Proposal

## Why

CI's job `fast` runs `moon run ':#check-fast' --query 'taskTag!=devenv'`, and it still runs the tasks tagged `devenv`. In moon 2.6.1, `--query` on `moon run` picks projects, not tasks: a project that holds a task the query names runs each of its tasks the target names. boomdrive-design ran it over a workspace of two projects, and a task tagged `[check-fast, devenv]` ran. A scratch workspace of this change does the same. So on GitHub the job runs `root:format` and the other tasks that need the devenv shell, with no Nix. `a-workflow-runs-the-repositorys-tasks-with-the-tools-the-tree-pins@964c93b173ac` has the job take its targets from `moon query tasks`.

## What Changes

- `fast-targets.sh` picks the job's targets: `moon query tasks 'taskTag=check-fast && taskTag!=devenv'`, one target a line, read from moon's JSON by jq. It fails where moon fails or picks no task.
- The job `fast` runs `sh try-again.sh sh fast-targets.sh "$RUNNER_TEMP/fast-targets"`, then `xargs sh try-again.sh moon run <"$RUNNER_TEMP/fast-targets"`.
- A new task, `root:fast-targets`, tagged `check-fast`, runs `check-fast-targets.sh`. Over a scratch workspace of two projects, it shows that the pick leaves out a task tagged `devenv` that shares its project with a task the pick takes. Over the tree, it shows that the pick holds every check-fast task but those tagged `devenv`, and no other task.
- `nix:test` fails where the job `fast` runs `moon run` with `--query`. A planted copy of the workflow shows that it fails.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `the-gate`: CI's fast job runs the targets that `moon query tasks` picks, never `moon run`'s `--query`. `root:fast-targets` holds the pick to each task's tags, and `nix:test` holds the workflow to the pick. Both of the fast job's moon steps run through `try-again.sh`.

## Impact

- `.github/workflows/ci.yml`: the job `fast`'s last step becomes two, and the comments say why.
- `fast-targets.sh` and `check-fast-targets.sh`: new, at the root.
- `moon.yml`: the task `fast-targets`.
- `nix/tests/workflow.nix`: the fast job's two steps, and the cases of `moon run`'s `--query`.
- `.moon/workspace.yml` and `CLAUDE.md`: the root's check-fast tasks name the fast job's targets.
- Unchanged: each task's tags, `check-layers.sh`, `.config/sluice.toml` and the gate, and the jobs `flake` and `conventional`.
