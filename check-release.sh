#!/bin/sh
# shellcheck disable=SC2016 # jq's own $v, read as its filter's text.
# check-release.sh [<root>]: what timber releases of flume and the
# workflows that release it, held to the spec versioning's requirements
# "timber's policy declares flume and its site", "timber's policy gives
# flume's bump", "timber's policy lists timber.yml as its signer main and
# sluice.yml as its signer forge", "The workflows are the pool's and
# timber's alone" and "main reaches the last tag of flume's own release
# job", in the tree at <root>, the repository by default
# (a-version-belongs-to-a-declared-component,
# a-site-is-a-component-that-timber-publishes-and-applies,
# the-flakes-set-is-each-tool-at-a-release-tag,
# a-version-is-timbers-name-for-a-landing-and-beta-and-stable-share-it,
# timber-signs-in-a-ci-job-by-its-workflow-identity,
# every-merge-and-each-deploy-runs-one-timber-workflow,
# a-versions-tag-names-the-commit-that-main-landed). It fails with one
# line `release: <file>: <what>` for each finding:
#
# - .config/timber.toml declares two components, flume and site; flume
#   packs no output, has no projection and carries the prefix `v`; site
#   packs the one output flume-site.tar.gz, projected as a `file`, carries the
#   prefix `site-v`, and [build.outputs] builds flume-site.tar.gz by
#   site:release and nothing else;
# - each input that nix/moon.yml declares for nix:build, the build of
#   flume's package, and the plugins and the marketplace that Boomdrive's
#   set takes at a tag, `plugins/**` and `.claude-plugin/**`, lies under a
#   path of flume, and each input that site/moon.yml declares for
#   site:release lies under a path of site;
# - its [version] gives features_always_bump_minor = true and
#   breaking_always_bump_major = false, the bump cliff.toml's [bump] gave;
# - [signers.main] lists the workflow timber on refs/heads/main, of the
#   kinds provenance and promotion, and [signers.forge] the workflow
#   sluice on refs/heads/main, of the kind verdict, its checks naming
#   site:release; [acceptance] requires a provenance claim of main and a
#   verdict of site:release by forge; and <root> holds each workflow file
#   a listing names;
# - .github/workflows holds sluice.yml, sluice-pr.yml and timber.yml and
#   no other file; timber.yml holds one job of one step, which uses
#   boomdrivedev/timber-action and runs no command; and no workflow line
#   installs Nix or takes a Nix cache, since no job builds a Nix package
#   (nix-is-installed-on-a-github-hosted-runner-only-to-build-nix-packages);
# - HEAD reaches v0.55.0, the last tag of flume's own release job, so
#   timber's first publish counts from it.
#
# The policy is read as JSON by the nix devenv.nix pins, offline and
# read-only against a dummy store, as nix/check.sh reads the flake, with
# a scratch folder for nix's configuration and caches. The tasks' inputs
# are those `moon query tasks --project <project>` gives in the
# repository where this script lies; moon's own configuration, the
# `/.moon/` glob moon adds to every task, is skipped, and so is each
# negated input. An input `/<x>` or `/<x>/**/*` is held by a path `<x>`,
# for a file, or by a path `<d>/**` where <x> is <d> or lies under `<d>/`.
# A workflow is read line by line, as yamlfmt lays it out. The history is
# <root>'s, read by git. jq is devenv's.
set -u
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "${1:-$here}" && pwd) || exit 2
policy=.config/timber.toml
workflows=.github/workflows
tag=v0.55.0
repository=https://github.com/boomdrivedev/flume
main_signer=$repository/$workflows/timber.yml@refs/heads/main
forge_signer=$repository/$workflows/sluice.yml@refs/heads/main

found=0
# The finding $1, of the file or the ref $2, said; the check fails.
fail() {
  echo "release: $2: $1" >&2
  found=1
}

scratch=$(mktemp -d "${SLUICE_TMP:-${TMPDIR:-/tmp}}/flume-release.XXXXXX")
trap 'rm -rf "$scratch"' EXIT
mkdir "$scratch/conf"
unset NIX_CONFIG NIX_PATH
NIX_CONF_DIR="$scratch/conf"
NIX_USER_CONF_FILES="$scratch/conf/nix.conf"
XDG_CACHE_HOME="$scratch/cache"
XDG_CONFIG_HOME="$scratch/config"
XDG_DATA_HOME="$scratch/data"
XDG_STATE_HOME="$scratch/state"
export NIX_CONF_DIR NIX_USER_CONF_FILES XDG_CACHE_HOME XDG_CONFIG_HOME \
  XDG_DATA_HOME XDG_STATE_HOME

# jq's answer of the JSON $1 to the filter $2, with `$v` the text $3.
of() {
  printf '%s' "$1" | jq -r --arg v "${3:-}" "$2"
}

# The inputs that moon gives the task $1:$2 into the file $3, each a file
# or a glob, one a line; the finding names $4, the task's moon.yml, where
# moon cannot answer or the project has no such task.
inputs_of() {
  if (cd "$here" && moon query tasks --project "$1") >"$scratch/tasks" 2>"$scratch/moon"; then
    if [ "$(jq -r --arg p "$1" --arg t "$2" '.tasks[$p][$t] != null' "$scratch/tasks")" != true ]; then
      fail "declares no task $2" "$4"
    else
      jq -r --arg p "$1" --arg t "$2" '.tasks[$p][$t].inputs[] | (.file // .glob // empty)' "$scratch/tasks" >"$3"
    fi
  else
    fail "moon query tasks --project $1 failed: $(tr '\n' ' ' <"$scratch/moon")" "$4"
  fi
}

# Each line `<from> <input>` of the file $1 that no path of the file $2
# holds, said as `<from> <input>` into the file $3.
unheld() {
  while read -r from input; do
    case $input in
    '!'* | /.moon/*) continue ;;
    esac
    x=${input#/}
    whole=no
    case $x in
    */'**/*')
      x=${x%/\*\*/\*}
      whole=yes
      ;;
    *'*'* | *'?'* | *'['* | *'{'*)
      # Another glob: held where its folder before the first wildcard is.
      x=$(printf '%s\n' "$x" | sed 's/[*?[{].*//; s:/[^/]*$::')
      whole=yes
      ;;
    esac
    held=no
    while read -r path; do
      case $path in
      */'**')
        d=${path%/\*\*}
        case $x in "$d" | "$d"/*) held=yes ;; esac
        ;;
      *) [ "$whole" = no ] && [ "$path" = "$x" ] && held=yes ;;
      esac
      [ "$held" = yes ] && break
    done <"$2"
    [ "$held" = yes ] || echo "$from $input"
  done <"$1" >"$3"
}

# The policy, as JSON; empty where it cannot be read.
timber=
if [ ! -f "$root/$policy" ]; then
  fail "there is none, so timber would take the whole tree as one component, repository, under its given rule" "$policy"
elif ! timber=$(RELEASE_POLICY="$root/$policy" nix eval --raw --offline --read-only --impure \
  --store 'dummy://?store=/flume-check/store' \
  --extra-experimental-features nix-command \
  --expr 'builtins.toJSON (builtins.fromTOML (builtins.readFile (builtins.getEnv "RELEASE_POLICY")))' \
  2>"$scratch/nix"); then
  fail "could not be read as TOML: $(tr '\n' ' ' <"$scratch/nix")" "$policy"
  timber=
fi

if [ -n "$timber" ]; then
  # The components: flume and site, by name.
  names=$(of "$timber" '[.component[]?.name] | join(", ")')
  [ "$names" = "flume, site" ] ||
    fail "declares the components ${names:-none}, where it declares flume and site" "$policy"
  flume='[.component[]? | select(.name == "flume")][0] // {}'
  site='[.component[]? | select(.name == "site")][0] // {}'

  outputs=$(of "$timber" "$flume | .outputs // [] | join(\", \")")
  [ -z "$outputs" ] ||
    fail "flume packs $outputs, where it packs no output: a host takes flume through the flake at its tag" "$policy"
  projections=$(of "$timber" "$flume | .projections // {} | keys | join(\", \")")
  [ -z "$projections" ] ||
    fail "flume projects $projections, where it projects nothing" "$policy"
  prefix=$(of "$timber" "$flume | .prefix // \"none\"")
  [ "$prefix" = v ] ||
    fail "flume's prefix is $prefix, where it is v, as each of flume's tags has been" "$policy"

  outputs=$(of "$timber" "$site | .outputs // [] | join(\", \")")
  [ "$outputs" = flume-site.tar.gz ] ||
    fail "site packs ${outputs:-no output}, where it packs flume-site.tar.gz alone" "$policy"
  projection=$(of "$timber" "$site | .projections // {} | .[\"flume-site.tar.gz\"] // \"none\"")
  [ "$projection" = file ] ||
    fail "site projects flume-site.tar.gz as $projection, where it projects it as a file" "$policy"
  prefix=$(of "$timber" "$site | .prefix // \"none\"")
  [ "$prefix" = site-v ] ||
    fail "site's prefix is $prefix, where it is site-v" "$policy"
  built=$(of "$timber" '.build.outputs // {} | to_entries | map("\(.key) by \(.value.task // "no task")") | join(", ")')
  [ "$built" = "flume-site.tar.gz by site:release" ] ||
    fail "[build.outputs] builds ${built:-nothing}, where it builds flume-site.tar.gz by site:release alone" "$policy"

  # What each version is made from, each held by a path of its component.
  of "$timber" "$flume | .paths // [] | .[]" >"$scratch/flume-paths"
  of "$timber" "$site | .paths // [] | .[]" >"$scratch/site-paths"
  inputs_of nix build "$scratch/nix-build" nix/moon.yml
  {
    [ -f "$scratch/nix-build" ] && sed 's/^/build /' "$scratch/nix-build"
    printf 'set %s\n' '/plugins/**/*' '/.claude-plugin/**/*'
  } >"$scratch/flume-made"
  inputs_of site release "$scratch/site-release" site/moon.yml
  [ -f "$scratch/site-release" ] && sed 's/^/release /' "$scratch/site-release" >"$scratch/site-made"
  unheld "$scratch/flume-made" "$scratch/flume-paths" "$scratch/flume-unheld"
  [ -f "$scratch/site-made" ] && unheld "$scratch/site-made" "$scratch/site-paths" "$scratch/site-unheld"
  while read -r from input; do
    if [ "$from" = build ]; then
      fail "nix:build reads $input, which no path of flume holds" "$policy"
    else
      shown=${input#/}
      fail "Boomdrive's set takes ${shown%/\*} at a tag, which no path of flume holds" "$policy"
    fi
  done <"$scratch/flume-unheld"
  if [ -f "$scratch/site-unheld" ]; then
    while read -r _ input; do
      fail "site:release reads $input, which no path of site holds" "$policy"
    done <"$scratch/site-unheld"
  fi

  # The bump.
  for want in features_always_bump_minor=true breaking_always_bump_major=false; do
    key=${want%=*}
    given=$(of "$timber" '.version // {} | if has($v) then .[$v] | tojson else "nothing" end' "$key")
    [ "$given" = "${want#*=}" ] ||
      fail "[version] gives $key = $given, where it gives ${want#*=}, the bump cliff.toml's [bump] gave" "$policy"
  done

  # The signers, each a workflow on main, and the acceptance.
  listing=$(of "$timber" '.signers.main.workflow // "nothing"')
  [ "$listing" = "$main_signer" ] ||
    fail "[signers.main] lists $listing, where it lists the workflow timber on main, $main_signer" "$policy"
  for kind in provenance promotion; do
    [ "$(of "$timber" '.signers.main.kinds // [] | any(.[]; . == $v)' "$kind")" = true ] ||
      fail "[signers.main]'s kinds leave out $kind" "$policy"
  done
  forge=$(of "$timber" '.signers.forge.workflow // "nothing"')
  [ "$forge" = "$forge_signer" ] ||
    fail "[signers.forge] lists $forge, where it lists the workflow sluice on main, $forge_signer" "$policy"
  [ "$(of "$timber" '.signers.forge.kinds // [] | any(.[]; . == "verdict")')" = true ] ||
    fail "[signers.forge]'s kinds leave out verdict" "$policy"
  [ "$(of "$timber" '.signers.forge.checks // [] | any(.[]; . == "site:release")')" = true ] ||
    fail "[signers.forge]'s checks leave out site:release" "$policy"
  [ "$(of "$timber" '[.acceptance.require[]? | select(.kind == "provenance" and any((.signers // [])[]; . == "main"))] | length > 0')" = true ] ||
    fail "[acceptance] requires no provenance of main" "$policy"
  [ "$(of "$timber" '[.acceptance.require[]? | select(.kind == "verdict" and .check == "site:release" and any((.signers // [])[]; . == "forge"))] | length > 0')" = true ] ||
    fail "[acceptance] requires no verdict of site:release by forge" "$policy"
  for listed in "$listing" "$forge"; do
    case $listed in
    "$repository"/*@*)
      workflow=${listed#"$repository"/}
      workflow=${workflow%@*}
      [ -f "$root/$workflow" ] ||
        fail "there is none, where $policy lists it as a signer" "$workflow"
      ;;
    esac
  done
fi

# The workflows: the pool's two and timber's one, and no other.
if [ -d "$root/$workflows" ]; then
  for file in "$root/$workflows"/* "$root/$workflows"/.[!.]*; do
    [ -e "$file" ] || continue
    name=${file##*/}
    case $name in
    sluice.yml | sluice-pr.yml | timber.yml) ;;
    *) fail "is a workflow beside sluice.yml, sluice-pr.yml and timber.yml, which alone run flume's pool and timber" "$workflows/$name" ;;
    esac
  done
fi
for name in sluice.yml sluice-pr.yml timber.yml; do
  [ -f "$root/$workflows/$name" ] ||
    fail "there is none, where flume's workflows are sluice.yml, sluice-pr.yml and timber.yml" "$workflows/$name"
done
if [ -f "$root/$workflows/timber.yml" ]; then
  file=$workflows/timber.yml
  # The jobs, each a key two spaces in under `jobs:`, and the steps, each
  # an item of a job's `steps:`.
  jobs=$(awk '/^jobs:/ { on = 1; next } on && /^[^ #]/ { on = 0 } on && /^  [A-Za-z0-9_-]+:/ { print $1 }' "$root/$file" | tr -d ':' | tr '\n' ' ')
  jobs=${jobs% }
  [ "$(printf '%s\n' "$jobs" | wc -w | tr -d ' ')" = 1 ] ||
    fail "holds the jobs ${jobs:-none}, where it holds one job" "$file"
  steps=$(grep -c '^      - ' "$root/$file" || true)
  [ "$steps" = 1 ] ||
    fail "holds $steps steps, where its one job holds one step" "$file"
  grep -q '^      - uses: boomdrivedev/timber-action@' "$root/$file" ||
    fail "its step uses no boomdrivedev/timber-action" "$file"
  if grep -q '^ *\(- \)\{0,1\}run:' "$root/$file"; then
    fail "a step runs a command of its own, where its one step is timber's action" "$file"
  fi
fi
for file in "$root/$workflows"/*.yml; do
  [ -f "$file" ] || continue
  if grep -v '^ *#' "$file" | grep -q -e 'install-nix' -e 'cachix/'; then
    fail "installs Nix or takes a Nix cache, where no job of flume's builds a Nix package" "$workflows/${file##*/}"
  fi
done

# The history.
if ! git -C "$root" rev-parse -q --verify "refs/tags/$tag^{commit}" >/dev/null 2>&1; then
  fail "the checkout holds no tag $tag, the last of flume's own release job, which timber's first publish counts from" HEAD
elif ! git -C "$root" merge-base --is-ancestor "refs/tags/$tag^{commit}" HEAD 2>/dev/null; then
  fail "does not reach $tag, the last tag of flume's own release job, so timber's first publish would count from an older tag" HEAD
fi

[ "$found" -eq 0 ] || exit 1
echo "release: $policy declares flume, of no output, whose paths hold each input of nix:build, the plugins and the marketplace, and site, of flume-site.tar.gz, whose paths hold each input of site:release, with flume's bump, timber.yml as its signer main and sluice.yml as its signer forge; $workflows holds sluice.yml, sluice-pr.yml and timber.yml alone, timber.yml one job of one step; and HEAD reaches $tag"
