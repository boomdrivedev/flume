#!/bin/sh
# The commit hooks run in a worktree whose devenv shell never ran. A
# scratch clone laid out as flume's, a bare repository with the
# worktree `main` beside it holding the hook config the shell links, takes
# the hooks devenv.nix installs ($FLUME_HOOKS, $FLUME_HOOKS_CONFIG); a
# fresh worktree beside it, with no config of its own, commits a Rust file;
# convco, treefmt and clippy must each run and pass, with no
# PREK_ALLOW_NO_CONFIG. A revert committed as after a conflict passes
# convco, as root:commits' `convco check --ignore-reverts` takes it, and a message
# that is not a conventional commit is refused. Every git call is the
# scratch clone's alone: no system config, no global one but the fence of
# the tests' git (tests/git-fence.sh), no credential helper, no prompt. The
# checkout sends its head into the scratch clone, which reaches no remote
# it did not make (a-host-fetches-only-for-an-act-even-under-load).
set -eu

fail() {
  echo "check-hooks: $*" >&2
  exit 1
}

[ -n "${FLUME_HOOKS:-}" ] || fail "FLUME_HOOKS is unset: run it in the devenv shell"
[ -n "${FLUME_HOOKS_CONFIG:-}" ] || fail "FLUME_HOOKS_CONFIG is unset: run it in the devenv shell"

root=$(git rev-parse --show-toplevel)
head=$(git rev-parse HEAD)
proto_home=$(git rev-parse --path-format=absolute --git-common-dir)/proto

scratch=$(mktemp -d "${TMPDIR:-/tmp}/flume-hooks.XXXXXX")
trap 'rm -rf "$scratch"' EXIT

unset PREK_ALLOW_NO_CONFIG GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_ALLOW_PROTOCOL
sh "$root/tests/git-fence.sh" "$scratch" >"$scratch/gitconfig"
GIT_CONFIG_GLOBAL=$scratch/gitconfig
GIT_CONFIG_NOSYSTEM=1
GIT_TERMINAL_PROMPT=0
export GIT_CONFIG_GLOBAL GIT_CONFIG_NOSYSTEM GIT_TERMINAL_PROMPT

bare="$scratch/flume.git"
git init -q --bare "$bare"
git -C "$bare" config credential.helper ''
git -C "$bare" config user.name 'flume hooks check'
git -C "$bare" config user.email 'hooks@flume.invalid'
git -C "$root" push -q --no-verify "$bare" "$head:refs/heads/main"
git -C "$bare" worktree add -q "$scratch/main" main
ln -s "$FLUME_HOOKS_CONFIG" "$scratch/main/.pre-commit-config.yaml"
git -C "$bare" worktree add -q -b fresh "$scratch/fresh" main

# The hooks devenv installs into the common hooks directory.
hooks=$(git -C "$scratch/fresh" rev-parse --path-format=absolute --git-path hooks)
mkdir -p "$hooks"
for type in pre-commit commit-msg; do
  install -m 755 "$FLUME_HOOKS/$type" "$hooks/$type"
done

# The clone's proto home is this repository's installs, and its cargo
# builds under this checkout's target/, kept between runs.
ln -s "$proto_home" "$(git -C "$bare" rev-parse --path-format=absolute --git-common-dir)/proto"
CARGO_TARGET_DIR="$root/target/check-hooks"
export CARGO_TARGET_DIR

[ ! -e "$scratch/fresh/.pre-commit-config.yaml" ] || fail "the fresh worktree holds a hook config"

file=crates/flume-seams/src/lib.rs
printf '\n// A line the hooks check commits.\n' >>"$scratch/fresh/$file"
git -C "$scratch/fresh" add -- "$file"
if ! out=$(cd "$scratch/fresh" && git commit -m 'test(hooks): a commit in a fresh worktree' -- "$file" 2>&1); then
  printf '%s\n' "$out" >&2
  fail "the commit in a fresh worktree failed"
fi
printf '%s\n' "$out"

printf '%s\n' "$out" | grep -F "/main/.pre-commit-config.yaml" >/dev/null ||
  fail "the hooks did not read the main checkout's config"
for hook in convco treefmt 'clippy (-D warnings)'; do
  printf '%s\n' "$out" | grep -E "^$(printf '%s' "$hook" | sed 's/[()]/\\&/g')\.+Passed" >/dev/null ||
    fail "$hook did not run and pass in the fresh worktree"
done
[ "$(git -C "$scratch/fresh" rev-list --count main..fresh)" = 1 ] || fail "no commit was made"

# git runs the commit-msg hook on a revert committed after a conflict or
# `--no-commit`, not on one `git revert` commits itself.
doc=README.md
printf '\nA line the hooks check reverts.\n' >>"$scratch/fresh/$doc"
git -C "$scratch/fresh" add -- "$doc"
if ! out=$(cd "$scratch/fresh" && git commit -m 'docs: a line the hooks check reverts' -- "$doc" 2>&1); then
  printf '%s\n' "$out" >&2
  fail "the commit to revert failed"
fi
git -C "$scratch/fresh" revert --no-commit HEAD
if ! out=$(cd "$scratch/fresh" && git commit --no-edit 2>&1); then
  printf '%s\n' "$out" >&2
  fail "the hooks refused a commit git revert wrote"
fi
printf '%s\n' "$out"
printf '%s\n' "$out" | grep -E '^convco\.+Passed' >/dev/null ||
  fail "convco did not run and pass on a commit git revert wrote"

if out=$(cd "$scratch/fresh" && git commit --allow-empty -m 'a message with no type' 2>&1); then
  fail "the hooks took a message that is not a conventional commit"
fi
printf '%s\n' "$out" | grep -E '^convco\.+Failed' >/dev/null || {
  printf '%s\n' "$out" >&2
  fail "convco did not refuse a message that is not a conventional commit"
}
[ "$(git -C "$scratch/fresh" rev-list --count main..fresh)" = 3 ] || fail "the revert was not committed"
echo "check-hooks: convco, treefmt and clippy ran in a fresh worktree on the main checkout's config, convco taking a revert and refusing a message with no type"
