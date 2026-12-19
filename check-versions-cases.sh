#!/bin/sh
# The cases of check-versions.sh (no-file-of-a-tree-carries-a-version),
# which root:versions-cases runs: each copies the files root:versions reads
# into a scratch tree of its own, plants one break of the spec
# versioning's cases in it, runs sh check-versions.sh over it, and reads its
# exit and its words, which name the file and the version or the line. It
# prints each failure as one line, versions-cases: <case>: <what>, exits
# non-zero where any case fails, and says every case holds otherwise.
# The lines it plants are words that check-versions.sh reads, never
# expanded here.
# shellcheck disable=SC2016
set -eu

here=$(cd "$(dirname "$0")" && pwd)
scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/flume-versions-cases.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
cases=0
failed=0

# A case's tree: a copy of each file root:versions reads, as the tree
# holds it.
fresh() {
  cases=$((cases + 1))
  tree=$scratch/$cases
  mkdir -p "$tree"
  (cd "$here" && for file in Cargo.toml crates/*/Cargo.toml \
    .claude-plugin/marketplace.json plugins/claude/.claude-plugin/plugin.json \
    plugins/herdr/herdr-plugin.toml cliff.toml .github/workflows/*; do
    mkdir -p "$tree/$(dirname "$file")"
    cp "$file" "$tree/$file"
  done)
}

# The file $1 of the case's tree, the line $3 put after its line $2.
after() {
  awk -v at="$2" -v line="$3" '{ print } $0 == at { print line }' "$tree/$1" >"$tree/$1.new"
  mv "$tree/$1.new" "$tree/$1"
}

# The file $1 of the case's tree, the line $2 put at its end.
append() {
  printf '%s\n' "$2" >>"$tree/$1"
}

# The JSON file $1 of the case's tree, as jq's filter $2 gives it.
json() {
  jq "$2" "$tree/$1" >"$tree/$1.new"
  mv "$tree/$1.new" "$tree/$1"
}

# check-versions.sh run over the case's tree: its exit and its words.
check() {
  status=0
  sh "$here/check-versions.sh" "$tree" >"$tree.out" 2>&1 </dev/null || status=$?
  out=$(cat "$tree.out")
}

# A failure of the case `$1`, saying `$2`, where the test after them fails.
expect() {
  named=$1
  what=$2
  shift 2
  if ! "$@"; then
    echo "versions-cases: $named: $what"
    failed=1
  fi
}

# `$1` holds `$2`.
says() {
  case $1 in *"$2"*) ;; *) return 1 ;; esac
}

# The case `$1`, whose break is planted: check-versions.sh fails, and its
# words hold each of the rest, the file first.
fails() {
  named=$1
  shift
  check
  expect "$named" "check-versions.sh passed: $out" [ "$status" -ne 0 ]
  for word in "$@"; do
    expect "$named" "its words name not $word: $out" says "$out" "$word"
  done
}

named="The tree as it lands"
fresh
check
expect "$named" "check-versions.sh exits $status: $out" [ "$status" -eq 0 ]
expect "$named" "it says not that no file carries flume's version: $out" \
  says "$out" "no file of the tree carries flume's version"

fresh
json plugins/claude/.claude-plugin/plugin.json '. + {version: "0.1.0"}'
fails "The plugin's manifest gives a version" \
  "plugins/claude/.claude-plugin/plugin.json" '"0.1.0"'

fresh
json .claude-plugin/marketplace.json '.plugins[0].version = "0.1.0"'
fails "The marketplace's entry gives a version" \
  ".claude-plugin/marketplace.json" '"0.1.0"'

fresh
after crates/flume/Cargo.toml 'name = "flume"' 'version = "0.0.0"'
fails "A crate's [package] gives a version" \
  "crates/flume/Cargo.toml" 'version = "0.0.0"'

fresh
after Cargo.toml '[workspace.package]' 'version = "0.0.0"'
fails "The workspace's [workspace.package] gives a version" \
  "Cargo.toml" 'version = "0.0.0"'

fresh
awk '/^version = / && !done { print "version = \"0.1.0\""; done = 1; next } { print }' \
  "$tree/plugins/herdr/herdr-plugin.toml" >"$tree/herdr.new"
mv "$tree/herdr.new" "$tree/plugins/herdr/herdr-plugin.toml"
fails "The herdr manifest gives a version" \
  "plugins/herdr/herdr-plugin.toml" '"0.1.0"'

fresh
append .github/workflows/sluice.yml '          git tag "$TAG"'
fails "A workflow that tags" \
  ".github/workflows/sluice.yml" 'git tag "$TAG"'

fresh
append .github/workflows/sluice.yml '          git push origin "refs/tags/$TAG"'
fails "A workflow that pushes a tag" \
  ".github/workflows/sluice.yml" 'git push origin "refs/tags/$TAG"'

fresh
append .github/workflows/sluice.yml '          git push origin "+HEAD:refs/heads/release"'
fails "A workflow that pushes the release branch" \
  ".github/workflows/sluice.yml" 'git push origin "+HEAD:refs/heads/release"'

fresh
append .github/workflows/sluice.yml '          gh release create "$TAG" --notes-file notes.md'
fails "A workflow that makes a GitHub release" \
  ".github/workflows/sluice.yml" 'gh release create "$TAG"'

fresh
append .github/workflows/sluice.yml '          sh set-version.sh "${TAG#v}"'
fails "A workflow that writes a version" \
  ".github/workflows/sluice.yml" 'sh set-version.sh'

fresh
after cliff.toml '[changelog]' 'output = "CHANGELOG.md"'
fails "A changelog for git-cliff to write" \
  "cliff.toml" 'output = "CHANGELOG.md"'

fresh
append cliff.toml '[bump]'
append cliff.toml 'initial_tag = "v0.1.0"'
fails "A bump for git-cliff to reckon" \
  "cliff.toml" '[bump]'

if [ "$failed" -ne 0 ]; then
  exit 1
fi
echo "versions-cases: each of $cases cases holds"
