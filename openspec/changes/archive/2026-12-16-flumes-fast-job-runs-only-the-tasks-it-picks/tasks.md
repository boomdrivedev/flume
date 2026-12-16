# Tasks

## 1. The pick

- [x] 1.1 `fast-targets.sh` prints each target that `moon query tasks 'taskTag=check-fast && taskTag!=devenv'` gives, one a line, read by jq, in the workspace of the folder it runs in. Given a file, it writes the targets there and prints one line that names how many and which. It fails, saying why after moon's own words, where moon fails, where jq reads no tasks, or where moon picks no task. Its head comment says why `moon run`'s `--query` is not the pick (design decisions 1 and 2). True when `sluice exec bolt/flumes-checks-outside-the-gate-run-without-nix -- moon run root:fast-targets` passes.
- [x] 1.2 `check-fast-targets.sh` holds the pick to the scenarios of the requirement "CI's fast job runs the tasks moon query tasks picks": over the scratch workspace of two projects, with and without a file, over one whose one check-fast task carries `devenv`, and over the tree against the tags that `moon query tasks` gives, each scratch pick run without `MOON_WORKSPACE_ROOT`. `moon.yml` runs it as `root:fast-targets`, tagged `check-fast`, with a comment above it, its inputs the workspace's `moon.yml` files, both scripts, `.prototools`, `devenv.nix` and `devenv.lock`. `.moon/workspace.yml`'s comment on the check-fast layer and the `check-fast` row of `CLAUDE.md`'s table name the fast job's targets among the root's tasks (design decision 3). True when `sluice exec bolt/flumes-checks-outside-the-gate-run-without-nix -- moon run root:fast-targets root:layers` passes.

## 2. The workflow

- [x] 2.1 The job `fast` of `.github/workflows/ci.yml` runs `sh try-again.sh sh fast-targets.sh "$RUNNER_TEMP/fast-targets"`, then `xargs sh try-again.sh moon run <"$RUNNER_TEMP/fast-targets"`, in place of `moon run ':#check-fast' --query 'taskTag!=devenv'`. Its comments say why, and that moon fetches its toolchain plugins from GitHub (design decision 2). True when `sluice exec bolt/flumes-checks-outside-the-gate-run-without-nix -- moon run root:format root:versions` passes.
- [x] 2.2 `nix/tests/workflow.nix` holds the fast job's steps in order with the pick before the run, holds both through `try-again.sh`, fails "The workflow's fast job" where a line of the job's shell runs `moon run` with `--query`, and finds the old step in a planted copy, in the case "A fast job that picks its tasks with moon run's --query" (design decision 4). True when `sluice exec bolt/flumes-checks-outside-the-gate-run-without-nix -- moon run nix:format nix:lint nix:test` passes.

## 3. The spec

- [x] 3.1 The delta spec `the-gate` archives cleanly. True when `sluice exec bolt/flumes-checks-outside-the-gate-run-without-nix -- moon run root:changes` passes.
