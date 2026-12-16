#!/bin/sh
# What CI's fast job runs, which root:fast-targets holds: the targets
# fast-targets.sh picks. Over a scratch workspace of two projects, the
# shape in which moon run's own --query, which picks projects, runs a
# task tagged devenv, the first holding a task tagged check-fast and
# devenv and one tagged check-fast alone, the second one tagged
# check-fast and one tagged check-tools, it picks the two tagged
# check-fast alone, and writes them into a file it is given; over a
# scratch workspace whose one check-fast task carries devenv it fails,
# saying it picks no task; and over this workspace it picks each task
# that `moon query tasks` gives tagged check-fast, less each tagged
# devenv, and no other. It prints each failure as one line,
# check-fast-targets: <what>, exits non-zero where any holds, and says
# what it picked otherwise.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/check-fast-targets.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
failed=0

fail() {
  echo "check-fast-targets: $*"
  failed=1
}

# The lines of the file $1, sorted and joined by spaces.
words() {
  LC_ALL=C sort "$1" | tr '\n' ' ' | sed 's/ $//'
}

# A scratch workspace at $1 of the projects one and two, one/moon.yml's
# tasks $2 and two/moon.yml's $3, each a command that does nothing. The
# tree's .prototools names the moon that proto runs there.
workspace() {
  mkdir -p "$1/.moon" "$1/one" "$1/two"
  cp "$here/.prototools" "$1/.prototools"
  printf 'projects:\n  one: "one"\n  two: "two"\n' >"$1/.moon/workspace.yml"
  printf 'tasks:\n%s\n' "$2" >"$1/one/moon.yml"
  printf 'tasks:\n%s\n' "$3" >"$1/two/moon.yml"
}

# fast-targets.sh run in the scratch workspace $1, with the rest of the
# arguments. moon run gives its task MOON_WORKSPACE_ROOT, which a moon
# run within the task takes as its workspace whatever folder it runs in,
# so the pick runs without it.
pick() {
  (
    cd "$1" && shift && env -u MOON_WORKSPACE_ROOT sh "$here/fast-targets.sh" "$@"
  )
}

# Two projects, a task tagged devenv beside one that is not.
two=$scratch/two
workspace "$two" "  shell:
    command: 'true'
    tags: [check-fast, devenv]
  plain:
    command: 'true'
    tags: [check-fast]" "  plain:
    command: 'true'
    tags: [check-fast]
  tools:
    command: 'true'
    tags: [check-tools]"
if pick "$two" >"$scratch/two.out" 2>"$scratch/two.err"; then
  picked=$(words "$scratch/two.out")
  [ "$picked" = "one:plain two:plain" ] ||
    fail "over two projects, a task tagged check-fast and devenv in the first, it picks $picked, not one:plain two:plain"
else
  fail "over two projects it fails: $(tr '\n' ' ' <"$scratch/two.err")"
fi
if pick "$two" "$scratch/two.targets" >"$scratch/two.said" 2>"$scratch/two.err"; then
  picked=$(words "$scratch/two.targets")
  said=$(cat "$scratch/two.said")
  [ "$picked" = "one:plain two:plain" ] ||
    fail "over two projects, given a file, it writes $picked there, not one:plain two:plain"
  case $said in
  "fast-targets: 2 targets into $scratch/two.targets: "*) ;;
  *) fail "over two projects, given a file, it says: $said" ;;
  esac
else
  fail "over two projects, given a file, it fails: $(tr '\n' ' ' <"$scratch/two.err")"
fi

# One check-fast task, which carries devenv.
none=$scratch/none
workspace "$none" "  shell:
    command: 'true'
    tags: [check-fast, devenv]" "  tools:
    command: 'true'
    tags: [check-tools]"
if pick "$none" >"$scratch/none.out" 2>"$scratch/none.err"; then
  fail "over a workspace whose one check-fast task carries devenv it passes, picking: $(words "$scratch/none.out")"
else
  grep -q "picks no task" "$scratch/none.err" ||
    fail "over a workspace whose one check-fast task carries devenv it fails saying: $(tr '\n' ' ' <"$scratch/none.err")"
fi

# This workspace: the pick against each task's tags as moon gives them.
if ! (cd "$here" && sh fast-targets.sh) >"$scratch/picked" 2>"$scratch/picked.err"; then
  fail "over this workspace it fails: $(tr '\n' ' ' <"$scratch/picked.err")"
elif ! (cd "$here" && moon query tasks) >"$scratch/all" 2>"$scratch/all.err"; then
  fail "moon query tasks failed: $(tr '\n' ' ' <"$scratch/all.err")"
else
  jq -r '.tasks[][] | select(.tags | index("check-fast")) | select(.tags | index("devenv") | not) | .target' "$scratch/all" |
    LC_ALL=C sort >"$scratch/want"
  jq -r '.tasks[][] | select(.tags | index("devenv")) | .target' "$scratch/all" | LC_ALL=C sort >"$scratch/devenv"
  LC_ALL=C sort "$scratch/picked" >"$scratch/got"
  shell=$(LC_ALL=C comm -12 "$scratch/got" "$scratch/devenv" | tr '\n' ' ' | sed 's/ $//')
  other=$(LC_ALL=C comm -23 "$scratch/got" "$scratch/want" | LC_ALL=C comm -23 - "$scratch/devenv" | tr '\n' ' ' | sed 's/ $//')
  left=$(LC_ALL=C comm -13 "$scratch/got" "$scratch/want" | tr '\n' ' ' | sed 's/ $//')
  [ -s "$scratch/want" ] || fail "moon query tasks gives no task tagged check-fast and not devenv"
  [ -z "$shell" ] || fail "over this workspace it picks tasks tagged devenv: $shell"
  [ -z "$other" ] || fail "over this workspace it picks tasks tagged no check-fast: $other"
  [ -z "$left" ] || fail "over this workspace it leaves out tasks tagged check-fast and not devenv: $left"
fi

[ "$failed" -eq 0 ] || exit 1
echo "check-fast-targets: over two projects, one:plain and two:plain, the task tagged devenv left out; over this workspace, $(wc -l <"$scratch/got" | tr -d ' ') targets, every task tagged check-fast but the $(wc -l <"$scratch/devenv" | tr -d ' ') tagged devenv"
