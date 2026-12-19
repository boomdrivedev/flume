#!/bin/sh
# check-commits.sh: each commit since the newest v* tag that HEAD reaches
# is conventional (root:commits), by the convco the commit-msg hook runs,
# devenv's, under .versionrc, as the hook reads it. A session can skip the
# hook, and timber's publish names each version from the messages under
# cliff.toml. Merge commits are not checked, nor a commit `git revert`
# wrote, which the hook takes too and git-cliff leaves out of a version's
# notes (--ignore-reverts). Where HEAD reaches no v* tag, it checks every
# commit HEAD reaches. convco names each commit it refuses and exits
# non-zero.
set -eu

last=$(git describe --tags --abbrev=0 --match 'v[0-9]*' HEAD 2>/dev/null || true)
if [ -n "$last" ]; then
  convco check --config .versionrc --ignore-reverts "$last..HEAD"
else
  convco check --config .versionrc --ignore-reverts
fi
echo "commits: each commit since ${last:-the first} is conventional"
