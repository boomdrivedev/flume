#!/bin/sh
# fast-targets.sh [<file>]: the targets CI's fast job runs
# (.github/workflows/ci.yml), each task tagged check-fast and not devenv,
# as `moon query tasks 'taskTag=check-fast && taskTag!=devenv'` picks
# them in the workspace of the folder it runs in. moon run's own --query
# picks projects, not tasks: `moon run ':#check-fast' --query
# 'taskTag!=devenv'` runs a project's task tagged devenv where another
# task of the project is not, so the job runs moon run over these
# targets instead. It prints the targets, one a line; with <file>, it
# writes them there and prints one line naming how many it picked and
# which, so the words of try-again.sh, which runs it in CI, never join
# them. It fails, saying why after moon's own words, where moon fails or
# picks no task. jq reads moon's JSON: devenv's on a host, the runner's
# in CI (root:fast-targets holds the pick to each task's tags).
set -u

query='taskTag=check-fast && taskTag!=devenv'
scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/fast-targets.XXXXXX")
trap 'rm -rf "$scratch"' EXIT

if ! moon query tasks "$query" >"$scratch/tasks"; then
  echo "fast-targets: moon query tasks '$query' failed" >&2
  exit 1
fi
if ! jq -r '.tasks[][] | .target' "$scratch/tasks" >"$scratch/targets"; then
  echo "fast-targets: jq read no tasks in what moon query tasks '$query' gave" >&2
  exit 1
fi
if [ ! -s "$scratch/targets" ]; then
  echo "fast-targets: moon query tasks '$query' picks no task" >&2
  exit 1
fi

if [ "$#" -eq 0 ]; then
  cat "$scratch/targets"
else
  cp "$scratch/targets" "$1"
  echo "fast-targets: $(wc -l <"$scratch/targets" | tr -d ' ') targets into $1: $(tr '\n' ' ' <"$scratch/targets")"
fi
