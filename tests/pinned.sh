#!/bin/sh
# Fails where a program named in the arguments is not the one that the
# devenv shell gives from the tree's pins (devenv.nix, devenv.lock), so a
# test of the real programs never runs one that a computer has of its own
# (tools-at-their-pinned-versions):
#
#   sh tests/pinned.sh herdr sluice && <the tests>
set -eu
: "${1:?usage: pinned.sh <program>...}"
: "${DEVENV_PROFILE:?is not set: run this in the devenv shell, which pins the programs}"
bad=0
for program in "$@"; do
  pinned=$(realpath "$DEVENV_PROFILE/bin/$program" 2>/dev/null) || pinned=
  found=$(command -v "$program") && found=$(realpath "$found") || found=
  if [ -z "$pinned" ]; then
    echo "$program: the devenv shell gives none on this platform" >&2
    bad=1
  elif [ "$found" != "$pinned" ]; then
    echo "$program: PATH gives ${found:-none}, and the tree pins $pinned" >&2
    bad=1
  fi
done
exit "$bad"
