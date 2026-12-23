#!/bin/sh
# The cases of check-release.sh (a-version-belongs-to-a-declared-component,
# timber-signs-in-a-ci-job-by-its-workflow-identity,
# every-merge-and-each-deploy-runs-one-timber-workflow,
# a-versions-tag-names-the-commit-that-main-landed), which
# root:release-cases runs: each is a scratch folder of its own that holds
# a copy of the tree's .config/timber.toml and .github/workflows and is a
# git repository whose HEAD reaches a commit tagged v0.55.0. A case
# plants one break of the spec versioning's scenarios in it, runs sh
# check-release.sh over it, and reads its exit and its words, which name
# the file and the break. The two history cases tag v0.55.0 on a commit
# off HEAD, and tag nothing. nix:build's and site:release's inputs are
# this repository's, as moon gives them. It prints each failure as one
# line, release-cases: <case>: <what>, exits non-zero where any case
# fails, and says every case holds otherwise.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/flume-release-cases.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
policy=.config/timber.toml
workflows=.github/workflows
cases=0
failed=0

# git with none of the host's or the person's configuration.
git_() {
  GIT_CONFIG_GLOBAL=/dev/null GIT_CONFIG_NOSYSTEM=1 git -C "$tree" \
    -c user.name=cases -c user.email=cases@flume.invalid \
    -c init.defaultBranch=main -c commit.gpgsign=false -c tag.gpgsign=false "$@"
}

# A case's tree: the tree's policy and workflows, in a repository whose
# HEAD reaches a commit tagged v0.55.0, or, as $1 says, one whose v0.55.0
# names a commit off HEAD (`off`) or that holds no v0.55.0 (`untagged`).
fresh() {
  cases=$((cases + 1))
  tree=$scratch/$cases
  mkdir -p "$tree/.config" "$tree/.github"
  cp "$here/$policy" "$tree/$policy"
  cp -R "$here/$workflows" "$tree/$workflows"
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

# The case's workflow $1, as the sed script $2 gives it; a case whose
# script changes nothing fails, since it plants no break.
workflow() {
  cp "$tree/$workflows/$1" "$tree/workflow.was"
  sed "$2" "$tree/workflow.was" >"$tree/$workflows/$1"
  if cmp -s "$tree/workflow.was" "$tree/$workflows/$1"; then
    planted=no
  fi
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
expect "$named" "it says not that flume and site are its components: $out" \
  says "$out" "declares flume, of no output"

# A policy that is not flume, of no output, and its site.
fresh
rm "${tree:?}/$policy"
fails "No .config/timber.toml" "$policy" "there is none"

fresh
append '' '[[component]]' 'name = "docs"' 'outputs = []' 'paths = ["docs/**"]' 'prefix = "docs-v"'
fails "A third [[component]]" "$policy" "declares the components flume, site, docs"

fresh
edit 's/^name = "flume"$/name = "cli"/'
fails "The component flume named cli" "$policy" "declares the components cli, site"

fresh
edit 's/^outputs = \[\]$/outputs = ["flume.tar.gz"]/'
fails "An output of flume" "$policy" "flume packs flume.tar.gz"

fresh
after 'prefix = "v"' 'projections = { "flume.tar.gz" = "file" }'
fails "A projection of flume" "$policy" "flume projects flume.tar.gz"

fresh
append '' '[build.outputs."flume.tar.gz"]' 'task = "nix:build"'
fails "A build output beside the site's" "$policy" "[build.outputs] builds"

fresh
edit 's/^prefix = "v"$/prefix = "flume-v"/'
fails "The prefix flume-v" "$policy" "flume's prefix is flume-v"

fresh
edit 's/^outputs = \["flume-site.tar.gz"\]$/outputs = ["pages.tar.gz"]/'
fails "The site's output named pages.tar.gz" "$policy" "site packs pages.tar.gz"

fresh
edit 's/^projections = { "flume-site.tar.gz" = "file" }$/projections = { "flume-site.tar.gz" = "oci" }/'
fails "The site's archive projected as oci" "$policy" "projects flume-site.tar.gz as oci"

fresh
edit 's/^prefix = "site-v"$/prefix = "v"/'
fails "The site's prefix v" "$policy" "site's prefix is v"

fresh
edit 's/^task = "site:release"$/task = "site:build"/'
fails "The site's archive built by site:build" "$policy" "[build.outputs] builds flume-site.tar.gz by site:build"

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

fresh
edit 's/^paths = \["site\/\*\*", "\.prototools"\]$/paths = [".prototools"]/'
fails "The site's paths without site/**" "$policy" "site:release reads /site/**/*"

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
edit 's|/\.github/workflows/timber\.yml@|/.github/workflows/release.yml@|'
fails "The signer main lists release.yml" "$policy" "[signers.main] lists https://github.com/boomdrivedev/flume/.github/workflows/release.yml@refs/heads/main"

fresh
edit 's|timber\.yml@refs/heads/main"$|timber.yml@refs/heads/release"|'
fails "The signer main lists the workflow on refs/heads/release" "$policy" "timber.yml@refs/heads/release, where it lists the workflow timber on main"

fresh
edit 's/^kinds = \["provenance", "promotion"\]$/kinds = ["provenance"]/'
fails "The signer main's kinds leave out promotion" "$policy" "[signers.main]'s kinds leave out promotion"

fresh
edit '/^\[signers\.forge\]$/,/^checks = /d'
fails "No [signers.forge]" "$policy" \
  "[signers.forge] lists nothing" \
  "[signers.forge]'s kinds leave out verdict" \
  "[signers.forge]'s checks leave out site:release"

fresh
edit 's/^checks = \["site:release"\]$/checks = ["site:build"]/'
fails "The signer forge's checks leave out site:release" "$policy" "[signers.forge]'s checks leave out site:release"

fresh
edit '/^\[acceptance\]$/,/^\]$/d'
fails "No [acceptance]" "$policy" \
  "[acceptance] requires no provenance of main" \
  "[acceptance] requires no verdict of site:release by forge"

# The workflows: sluice's two and timber's one, and no other.
fresh
rm "${tree:?}/$workflows/timber.yml"
fails "No timber.yml" "$workflows/timber.yml" "there is none, where $policy lists it"

fresh
rm "${tree:?}/$workflows/sluice-pr.yml"
fails "No sluice-pr.yml" "$workflows/sluice-pr.yml" "there is none, where flume's workflows are"

fresh
printf 'name: ci\non: push\n' >"$tree/$workflows/ci.yml"
fails "A fourth workflow" "$workflows/ci.yml" "is a workflow beside sluice.yml, sluice-pr.yml and timber.yml"

fresh
printf '  publish:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: boomdrivedev/timber-action@v1\n' >>"$tree/$workflows/timber.yml"
fails "A second job in timber.yml" "$workflows/timber.yml" "holds the jobs timber publish, where it holds one job" "holds 2 steps"

fresh
workflow timber.yml 's|^      - uses: boomdrivedev/timber-action@\(.*\)$|      - uses: actions/checkout@v5\
      - uses: boomdrivedev/timber-action@\1|'
fails "A second step in timber.yml" "$workflows/timber.yml" "holds 2 steps, where its one job holds one step"

fresh
workflow timber.yml 's|^      - uses: boomdrivedev/timber-action@.*$|      - run: timber publish|'
fails "A step of its own in place of timber's action" "$workflows/timber.yml" \
  "its step uses no boomdrivedev/timber-action" "a step runs a command of its own"

fresh
workflow sluice-pr.yml 's|^    steps:$|    steps:\
      - uses: cachix/install-nix-action@v31|'
fails "A workflow that installs Nix" "$workflows/sluice-pr.yml" "installs Nix or takes a Nix cache"

# A history that does not reach the tag.
fresh off
fails "v0.55.0 on a commit off HEAD" "HEAD" "does not reach v0.55.0"

fresh untagged
fails "No v0.55.0" "HEAD" "no tag v0.55.0"

if [ "$failed" -ne 0 ]; then
  exit 1
fi
echo "release-cases: each of $cases cases holds"
