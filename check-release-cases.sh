#!/bin/sh
# The cases of check-release.sh (a-version-belongs-to-a-declared-component,
# timber-signs-in-a-ci-job-by-its-workflow-identity,
# a-versions-tag-names-the-commit-that-main-landed), which
# root:release-cases runs: each is a scratch folder of its own that holds
# a copy of the tree's .config/timber.toml and .github/workflows/release.yml
# and is a git repository whose HEAD reaches a commit tagged v0.55.0. A case plants one break of the spec
# versioning's scenarios in it, runs sh check-release.sh over it, and reads
# its exit and its words, which name the file and the break. The two
# history cases tag v0.55.0 on a commit off HEAD, and tag nothing.
# nix:build's inputs are this repository's, as moon gives them. It prints
# each failure as one line, release-cases: <case>: <what>, exits non-zero
# where any case fails, and says every case holds otherwise.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/flume-release-cases.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
policy=.config/timber.toml
workflow=.github/workflows/release.yml
cases=0
failed=0

# git with none of the host's or the person's configuration.
git_() {
  GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 git -C "$tree" \
    -c user.name=cases -c user.email=cases@flume.invalid \
    -c init.defaultBranch=main -c commit.gpgsign=false -c tag.gpgsign=false "$@"
}

# A case's tree: the tree's policy and the workflow release, in a
# repository whose HEAD reaches a
# commit tagged v0.55.0, or, as $1 says, one whose v0.55.0 names a commit
# off HEAD (`off`) or that holds no v0.55.0 (`untagged`).
fresh() {
  cases=$((cases + 1))
  tree=$scratch/$cases
  mkdir -p "$tree/.config" "$tree/.github/workflows"
  cp "$here/$policy" "$tree/$policy"
  cp "$here/$workflow" "$tree/$workflow"
  git_ init -q
  git_ commit -q --allow-empty -m "chore(release): v0.55.0's parent"
  case ${1:-reaches} in
  reaches) git_ tag v0.55.0 ;;
  off) git_ tag v0.55.0 "$(git_ commit-tree -p HEAD -m 'chore(release): v0.55.0' 'HEAD^{tree}')" ;;
  untagged) ;;
  esac
  git_ commit -q --allow-empty -m "feat: a landing since"
}

# The policy of the case's tree, as the sed script $1 gives it; a case
# whose script changes nothing fails, since it plants no break.
edit() {
  cp "$tree/$policy" "$tree/policy.was"
  sed "$1" "$tree/policy.was" >"$tree/$policy"
  if cmp -s "$tree/policy.was" "$tree/$policy"; then
    planted=no
  fi
}

# The case's policy, the line $2 put after its line $1.
after() {
  cp "$tree/$policy" "$tree/policy.was"
  awk -v at="$1" -v line="$2" '{ print } $0 == at { print line }' "$tree/policy.was" >"$tree/$policy"
}

# The lines $@ put at the end of the case's policy.
append() {
  printf '%s\n' "$@" >>"$tree/$policy"
}

# check-release.sh run over the case's tree: its exit and its words.
check() {
  status=0
  sh "$here/check-release.sh" "$tree" >"$tree.out" 2>&1 </dev/null || status=$?
  out=$(cat "$tree.out")
}

# A failure of the case `$1`, saying `$2`, where the test after them fails.
expect() {
  named=$1
  what=$2
  shift 2
  if ! "$@"; then
    echo "release-cases: $named: $what"
    failed=1
  fi
}

# `$1` holds `$2`.
says() {
  case $1 in *"$2"*) ;; *) return 1 ;; esac
}

# The case `$1`, whose break is planted: check-release.sh fails, and its
# words hold each of the rest, the file first.
fails() {
  named=$1
  shift
  expect "$named" "its break was not planted: the policy is the tree's" [ "${planted:-yes}" = yes ]
  planted=yes
  check
  expect "$named" "check-release.sh passed: $out" [ "$status" -ne 0 ]
  for word in "$@"; do
    expect "$named" "its words name not $word: $out" says "$out" "$word"
  done
}

named="The policy and the history as they land"
fresh
check
expect "$named" "check-release.sh exits $status: $out" [ "$status" -eq 0 ]
expect "$named" "it says not that flume is one component: $out" \
  says "$out" "declares flume as one component of no output"

# A policy that is not one component of no output.
fresh
rm "$tree/$policy"
fails "No .config/timber.toml" "$policy" "there is none"

fresh
append '' '[[component]]' 'name = "site"' 'outputs = []' 'paths = ["site/**"]' 'prefix = "site-v"'
fails "A second [[component]]" "$policy" "declares 2 components"

fresh
edit 's/^name = "flume"$/name = "cli"/'
fails "The component named cli" "$policy" "named cli"

fresh
edit 's/^outputs = \[\]$/outputs = ["flume.tar.gz"]/'
fails "An output" "$policy" "flume.tar.gz"

fresh
after 'prefix = "v"' 'projections = { "flume.tar.gz" = "file" }'
fails "A projection" "$policy" "projects flume.tar.gz"

fresh
append '' '[build.outputs."flume.tar.gz"]' 'task = "nix:build"'
fails "A build output" "$policy" "[build.outputs] builds flume.tar.gz"

fresh
edit 's/^prefix = "v"$/prefix = "flume-v"/'
fails "The prefix flume-v" "$policy" "prefix is flume-v"

# Paths that leave out what a version is made from.
fresh
edit '/^  "crates\/\*\*",$/d'
fails "The paths without crates/**" "$policy" "nix:build reads /crates/**/*"

fresh
edit '/^  "plugins\/\*\*",$/d'
fails "The paths without plugins/**" "$policy" \
  "nix:build reads /plugins/claude/**/*" "takes plugins/**"

fresh
edit '/^  "\.claude-plugin\/\*\*",$/d'
fails "The paths without .claude-plugin/**" "$policy" "takes .claude-plugin/**"

# Another bump.
fresh
edit '/^\[version\]$/d; /^features_always_bump_minor = /d; /^breaking_always_bump_major = /d'
fails "No [version]" "$policy" \
  "[version] gives features_always_bump_minor = nothing" \
  "[version] gives breaking_always_bump_major = nothing"

fresh
edit 's/^breaking_always_bump_major = false$/breaking_always_bump_major = true/'
fails "A breaking change bumps the major version" "$policy" \
  "[version] gives breaking_always_bump_major = true"

fresh
edit 's/^features_always_bump_minor = true$/features_always_bump_minor = false/'
fails "A feature bumps no minor version" "$policy" \
  "[version] gives features_always_bump_minor = false"

# Another signer, or no acceptance.
fresh
edit '/^\[signers\.main\]$/,/^kinds = /d'
fails "No [signers.main]" "$policy" \
  "[signers.main] lists nothing" \
  "[signers.main]'s kinds leave out provenance" \
  "[signers.main]'s kinds leave out promotion"

fresh
edit 's|/\.github/workflows/release\.yml@|/.github/workflows/ci.yml@|'
fails "The signer lists ci.yml" "$policy" "[signers.main] lists https://github.com/boomdrivedev/flume/.github/workflows/ci.yml@refs/heads/main"

fresh
edit 's|release\.yml@refs/heads/main"$|release.yml@refs/heads/release"|'
fails "The signer lists the workflow on refs/heads/release" "$policy" "release.yml@refs/heads/release, where it lists the workflow release on main"

fresh
edit 's/^kinds = \["provenance", "promotion"\]$/kinds = ["provenance"]/'
fails "The signer's kinds leave out promotion" "$policy" "[signers.main]'s kinds leave out promotion"

fresh
edit '/^\[acceptance\]$/d; /^require = /d'
fails "No [acceptance]" "$policy" "[acceptance] requires no provenance of main"

# No workflow at the signer's listing.
fresh
rm "$tree/$workflow"
fails "No release.yml" "$workflow" "there is none, where [signers.main]"

# A history that does not reach the tag.
fresh off
fails "v0.55.0 on a commit off HEAD" "HEAD" "does not reach v0.55.0"

fresh untagged
fails "No v0.55.0" "HEAD" "no tag v0.55.0"

if [ "$failed" -ne 0 ]; then
  exit 1
fi
echo "release-cases: each of $cases cases holds"
