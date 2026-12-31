#!/bin/sh
# check-pins.sh: what root:pins needs to hold each commit that flume takes of
# another repository of the family to that repository's main. It asks nothing
# outside the tree, and fails with one line `pins: <file>: <what>` for each
# finding:
#
# - each repository of boomdrivedev that Cargo.lock, devenv.lock or flake.lock
#   records is named in .config/headwater.toml, since `headwater check` asks
#   nothing about one that no entry names;
# - each tracked lock, manifest and workflow is an input of root:pins, since
#   moon replays a pass where no input changed.
set -eu
cd "$(dirname "$0")"
binding=.config/headwater.toml

scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/flume-pins.XXXXXX")
trap 'rm -rf "$scratch"' EXIT

{
  sed -n 's|^source = "git+https://github.com/boomdrivedev/\([^?"#]*\).*|Cargo.lock \1|p' Cargo.lock
  for lock in devenv.lock flake.lock; do
    jq -r --arg lock "$lock" '.nodes[].locked // empty
      | select((.owner // "" | ascii_downcase) == "boomdrivedev")
      | "\($lock) \(.repo)"' "$lock"
  done
} | sort -u >"$scratch/taken"

while read -r lock repo; do
  grep -qF "\"pkg:github/boomdrivedev/${repo%.git}\"" "$binding" ||
    echo "pins: $binding: names no branch for $repo, which $lock takes by a commit"
done <"$scratch/taken" >"$scratch/found"

git ls-files -- '*Cargo.toml' '*Cargo.lock' '*devenv.yaml' '*devenv.lock' \
  '*flake.nix' '*flake.lock' '*package.json' '*bun.lock' '.github/workflows/*' \
  nix/packages/git-crates.nix "$binding" >"$scratch/files"
moon query tasks --project root >"$scratch/tasks"
jq -r '.tasks.root.pins.inputs[] | (.file // .glob // empty)' "$scratch/tasks" |
  sed 's:^/::; s:/\*\*/\*$:/*:' >"$scratch/inputs"

while read -r file; do
  held=no
  while read -r input; do
    # shellcheck disable=SC2254 # A glob of moon's, read as a pattern.
    case $file in $input) held=yes && break ;; esac
  done <"$scratch/inputs"
  [ "$held" = yes ] || echo "pins: moon.yml: root:pins declares no input that holds $file"
done <"$scratch/files" >>"$scratch/found"

if [ -s "$scratch/found" ]; then
  cat "$scratch/found" >&2
  exit 1
fi
echo "pins: root:pins reads each lock, and each repository of the family has its branch"
